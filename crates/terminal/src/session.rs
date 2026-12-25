//! In-process `portable-pty` + `alacritty_terminal` session engine and 5-tab [`TerminalManager`].

use crate::input::{
    encode_key, encode_mouse_event, encode_paste, TermKey, TermModifiers, TermMouseButton,
    TermMouseKind,
};
use crate::proc_tracker::{inspect_process, ProcSnapshot};
use crate::snapshot::{
    format_tab_label, map_cursor_shape, CursorSnapshot, RenderCell, TermCellFlags, TermColor,
    TerminalModeFlags, TerminalPalette, TerminalRenderSnapshot,
};
use crate::{
    SessionSpec, TabStatus, TerminalBackend, TerminalError, DEFAULT_SCROLLBACK_LINES,
    MAX_TERMINAL_TABS,
};
use alacritty_terminal::event::{Event as AlacEvent, EventListener, WindowSize};
use alacritty_terminal::grid::{Dimensions, Scroll};
use alacritty_terminal::index::{Column, Line, Point, Side};
use alacritty_terminal::selection::{Selection, SelectionType};
use alacritty_terminal::term::{
    point_to_viewport, viewport_to_point, Config as TermConfig, Osc52, TermMode,
};
use alacritty_terminal::vte::ansi::{Processor as VteProcessor, Rgb as AlacRgb};
use alacritty_terminal::Term;
use parking_lot::Mutex;
use portable_pty::{native_pty_system, Child, ChildKiller, CommandBuilder, MasterPty, PtySize};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU16, AtomicU64, Ordering};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};
use zerta_core::{CursorStyle, PRODUCT_NAME, VERSION};
use zerta_security::{validate_shell_binary, SecurityError};

/// Minimum refresh interval for Linux `/proc` CWD & foreground process inspection.
const PROC_POLL_INTERVAL: Duration = Duration::from_millis(750);

/// Upper bound on queued terminal query replies (`PtyWrite` / `ColorRequest` / `TextAreaSizeRequest`)
/// buffered while `Term` lock is held, preventing unbounded growth under hostile ANSI floods.
const MAX_PENDING_PTY_WRITES: usize = 64;
const MAX_PENDING_PTY_WRITE_BYTES: usize = 16 * 1024;

/// Conservative fallback physical cell dimensions before the first UI font measurement runs.
const DEFAULT_CELL_WIDTH_PX: u16 = 9;
const DEFAULT_CELL_HEIGHT_PX: u16 = 18;

/// Coalesced repaint callback invoked from PTY reader threads when new terminal output arrives.
#[derive(Clone)]
pub struct RepaintCallback {
    pending: Arc<AtomicBool>,
    notify: Arc<dyn Fn() + Send + Sync>,
}

impl std::fmt::Debug for RepaintCallback {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RepaintCallback")
            .field("pending", &self.pending.load(Ordering::Relaxed))
            .finish()
    }
}

impl RepaintCallback {
    /// Creates a new coalescing repaint notifier wrapping `notify`.
    #[must_use]
    pub fn new(notify: impl Fn() + Send + Sync + 'static) -> Self {
        Self {
            pending: Arc::new(AtomicBool::new(false)),
            notify: Arc::new(notify),
        }
    }

    /// Creates a no-op repaint callback (for headless tests and benchmarks).
    #[must_use]
    pub fn noop() -> Self {
        Self::new(|| {})
    }

    /// Triggers the underlying repaint callback at most once until [`Self::acknowledge`] runs.
    pub fn request(&self) {
        if !self.pending.swap(true, Ordering::AcqRel) {
            (self.notify)();
        }
    }

    /// Clears the coalescing latch on the UI frame boundary.
    pub fn acknowledge(&self) {
        self.pending.store(false, Ordering::Release);
    }
}

/// Horizontal half of a cell clicked during text selection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectionSide {
    Left,
    Right,
}

impl From<SelectionSide> for Side {
    fn from(value: SelectionSide) -> Self {
        match value {
            SelectionSide::Left => Self::Left,
            SelectionSide::Right => Self::Right,
        }
    }
}

/// Mouse selection granularity matching standard terminal emulators.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SelectionKind {
    Simple,
    Semantic,
    Lines,
    Block,
}

impl From<SelectionKind> for SelectionType {
    fn from(value: SelectionKind) -> Self {
        match value {
            SelectionKind::Simple => Self::Simple,
            SelectionKind::Semantic => Self::Semantic,
            SelectionKind::Lines => Self::Lines,
            SelectionKind::Block => Self::Block,
        }
    }
}

/// Lifecycle notifications emitted by [`TerminalManager::poll_lifecycle_and_proc`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TerminalLifecycleEvent {
    /// Primary Tab 0 exited; eDEX-UI / ZERTA exits cleanly.
    PrimaryExited,
    /// Secondary Tab `1..=4` exited and was reset back to `Empty`.
    TabClosed(usize),
    /// Active tab's CWD changed (used to synchronize the Filesystem panel).
    ActiveCwdChanged(Option<PathBuf>),
    /// Terminal bell rang (ready for Phase 7 audio cue).
    Bell(usize),
}

/// Internal dimensions adapter implementing `alacritty_terminal::grid::Dimensions`.
#[derive(Debug, Clone, Copy)]
struct GridDimensions {
    cols: usize,
    rows: usize,
}

impl Dimensions for GridDimensions {
    fn total_lines(&self) -> usize {
        self.rows
    }

    fn screen_lines(&self) -> usize {
        self.rows
    }

    fn columns(&self) -> usize {
        self.cols
    }
}

/// Shared event bridge passed into `alacritty_terminal::Term`.
///
/// Crucially, this listener NEVER performs blocking PTY I/O inside `send_event` (which runs
/// while `Term`'s mutex is locked). All outgoing terminal query replies (`PtyWrite`, OSC 10/11/12
/// `ColorRequest`, and CSI 14t `TextAreaSizeRequest`) are enqueued in a bounded buffer and flushed
/// by the caller strictly AFTER releasing `Term`'s lock.
#[derive(Clone)]
struct ZertaEventProxy {
    pending_writes: Arc<Mutex<Vec<String>>>,
    palette: Arc<Mutex<TerminalPalette>>,
    cols: Arc<AtomicU16>,
    rows: Arc<AtomicU16>,
    cell_width_px: Arc<AtomicU16>,
    cell_height_px: Arc<AtomicU16>,
    title: Arc<Mutex<Option<String>>>,
    clipboard_store: Arc<Mutex<Option<String>>>,
    bell_flag: Arc<AtomicBool>,
    repaint: RepaintCallback,
}

impl ZertaEventProxy {
    fn enqueue_pty_write(&self, reply: String) {
        if reply.is_empty() || reply.len() > MAX_PENDING_PTY_WRITE_BYTES {
            return;
        }
        let mut queue = self.pending_writes.lock();
        if queue.len() >= MAX_PENDING_PTY_WRITES {
            return;
        }
        let queued_bytes: usize = queue.iter().map(String::len).sum();
        if queued_bytes.saturating_add(reply.len()) <= MAX_PENDING_PTY_WRITE_BYTES {
            queue.push(reply);
        }
    }
}

impl EventListener for ZertaEventProxy {
    fn send_event(&self, event: AlacEvent) {
        match event {
            AlacEvent::Wakeup => self.repaint.request(),
            AlacEvent::Title(new_title) => {
                *self.title.lock() = Some(new_title);
                self.repaint.request();
            }
            AlacEvent::ResetTitle => {
                *self.title.lock() = None;
                self.repaint.request();
            }
            AlacEvent::PtyWrite(reply) => {
                // Deferred reply to terminal queries (DSR cursor position, DA1, etc.).
                self.enqueue_pty_write(reply);
            }
            AlacEvent::ColorRequest(index, formatter) => {
                // Answer OSC 4/10/11/12 color queries so TUI apps & AI CLIs detect ZERTA's dark
                // theme immediately without stalling on startup timeout.
                let rgb = self.palette.lock().resolve_alacritty_index(index);
                let reply = formatter(AlacRgb {
                    r: rgb.r,
                    g: rgb.g,
                    b: rgb.b,
                });
                self.enqueue_pty_write(reply);
            }
            AlacEvent::TextAreaSizeRequest(formatter) => {
                let ws = WindowSize {
                    num_lines: self.rows.load(Ordering::Relaxed).max(1),
                    num_cols: self.cols.load(Ordering::Relaxed).max(2),
                    cell_width: self.cell_width_px.load(Ordering::Relaxed).max(1),
                    cell_height: self.cell_height_px.load(Ordering::Relaxed).max(1),
                };
                self.enqueue_pty_write(formatter(ws));
            }
            AlacEvent::ClipboardStore(_, text) => {
                // Bounded to 1 MiB to prevent unbounded memory growth from hostile OSC 52 output.
                if text.len() <= 1024 * 1024 {
                    *self.clipboard_store.lock() = Some(text);
                }
            }
            AlacEvent::Bell => {
                self.bell_flag.store(true, Ordering::Release);
                self.repaint.request();
            }
            AlacEvent::MouseCursorDirty
            | AlacEvent::CursorBlinkingChange
            | AlacEvent::ClipboardLoad(_, _)
            | AlacEvent::Exit
            | AlacEvent::ChildExit(_) => {}
        }
    }
}

/// Drains buffered PTY query replies and writes them to the PTY master strictly outside `Term` lock.
fn flush_pending_pty_writes(
    pending_writes: &Mutex<Vec<String>>,
    writer: &Mutex<Option<Box<dyn Write + Send>>>,
) {
    let batch: Vec<String> = {
        let mut queue = pending_writes.lock();
        if queue.is_empty() {
            return;
        }
        std::mem::take(&mut *queue)
    };
    let total_len: usize = batch.iter().map(String::len).sum();
    let mut combined = Vec::with_capacity(total_len);
    for reply in batch {
        combined.extend_from_slice(reply.as_bytes());
    }
    if let Some(ref mut w) = *writer.lock() {
        if w.write_all(&combined).is_ok() {
            let _ = w.flush();
        }
    }
}

/// Resolves a shell name (`"bash"`, `"zsh"`) via `$PATH` or validates an explicit path
/// through [`zerta_security::validate_shell_binary`].
pub fn resolve_shell_binary(shell: &Path) -> Result<PathBuf, TerminalError> {
    if shell.as_os_str().is_empty() {
        return Err(TerminalError::Security(SecurityError::InvalidShellBinary {
            path: shell.to_path_buf(),
            reason: "shell path is empty",
        }));
    }

    let has_path_sep = shell.is_absolute() || shell.components().count() > 1;
    if has_path_sep {
        return Ok(validate_shell_binary(shell)?);
    }

    if let Some(path_env) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path_env) {
            let candidate = dir.join(shell);
            if candidate.is_file() {
                if let Ok(validated) = validate_shell_binary(&candidate) {
                    return Ok(validated);
                }
            }
        }
    }

    Err(TerminalError::Security(SecurityError::InvalidShellBinary {
        path: shell.to_path_buf(),
        reason: "shell binary could not be found in PATH or is not executable",
    }))
}

/// Active in-process PTY session paired with an `alacritty_terminal::Term` state machine.
struct TerminalSession {
    slot: usize,
    term: Arc<Mutex<Term<ZertaEventProxy>>>,
    master: Mutex<Option<Box<dyn MasterPty + Send>>>,
    writer: Arc<Mutex<Option<Box<dyn Write + Send>>>>,
    pending_writes: Arc<Mutex<Vec<String>>>,
    child: Mutex<Box<dyn Child + Send + Sync>>,
    killer: Mutex<Box<dyn ChildKiller + Send + Sync>>,
    child_pid: Option<u32>,
    cols: Arc<AtomicU16>,
    rows: Arc<AtomicU16>,
    cell_width_px: Arc<AtomicU16>,
    cell_height_px: Arc<AtomicU16>,
    title: Arc<Mutex<Option<String>>>,
    clipboard_store: Arc<Mutex<Option<String>>>,
    bell_flag: Arc<AtomicBool>,
    exited: Arc<AtomicBool>,
    generation: Arc<AtomicU64>,
    input_dirty: AtomicBool,
    proc_snapshot: ProcSnapshot,
    reader_thread: Option<JoinHandle<()>>,
}

impl std::fmt::Debug for TerminalSession {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TerminalSession")
            .field("slot", &self.slot)
            .field("child_pid", &self.child_pid)
            .field("cols", &self.cols.load(Ordering::Relaxed))
            .field("rows", &self.rows.load(Ordering::Relaxed))
            .field("exited", &self.exited.load(Ordering::Relaxed))
            .field("proc_snapshot", &self.proc_snapshot)
            .finish()
    }
}

impl TerminalSession {
    fn spawn(
        slot: usize,
        spec: SessionSpec,
        palette: Arc<Mutex<TerminalPalette>>,
        repaint: RepaintCallback,
    ) -> Result<Self, TerminalError> {
        let validated_shell = resolve_shell_binary(&spec.shell)?;
        let cols = spec.cols.max(2);
        let rows = spec.rows.max(1);

        let pty_system = native_pty_system();
        let pair = pty_system
            .openpty(PtySize {
                rows,
                cols,
                pixel_width: cols.saturating_mul(DEFAULT_CELL_WIDTH_PX),
                pixel_height: rows.saturating_mul(DEFAULT_CELL_HEIGHT_PX),
            })
            .map_err(|err| TerminalError::Backend(format!("openpty failed: {err}")))?;

        let mut cmd = CommandBuilder::new(&validated_shell);
        if spec.args.is_empty() {
            if should_default_login_flag(&validated_shell) {
                cmd.arg("--login");
            }
        } else {
            for arg in &spec.args {
                cmd.arg(arg);
            }
        }

        if spec.cwd.is_dir() {
            cmd.cwd(&spec.cwd);
        } else if let Some(home) = std::env::var_os("HOME") {
            let home_path = PathBuf::from(home);
            if home_path.is_dir() {
                cmd.cwd(home_path);
            }
        }

        cmd.env("TERM", "xterm-256color");
        cmd.env("COLORTERM", "truecolor");
        cmd.env("TERM_PROGRAM", PRODUCT_NAME);
        cmd.env("TERM_PROGRAM_VERSION", VERSION);
        for (k, v) in &spec.env {
            cmd.env(k, v);
        }

        let child = pair
            .slave
            .spawn_command(cmd)
            .map_err(|err| TerminalError::Backend(format!("failed to spawn shell: {err}")))?;
        // CRITICAL: drop slave handle in parent so EOF fires promptly when the shell exits.
        drop(pair.slave);

        let child_pid = child.process_id();
        let killer = child.clone_killer();
        let mut reader = pair
            .master
            .try_clone_reader()
            .map_err(|err| TerminalError::Backend(format!("try_clone_reader failed: {err}")))?;
        let writer_box = pair
            .master
            .take_writer()
            .map_err(|err| TerminalError::Backend(format!("take_writer failed: {err}")))?;

        let writer = Arc::new(Mutex::new(Some(writer_box)));
        let pending_writes = Arc::new(Mutex::new(Vec::new()));
        let cols_atomic = Arc::new(AtomicU16::new(cols));
        let rows_atomic = Arc::new(AtomicU16::new(rows));
        let cell_width_px = Arc::new(AtomicU16::new(DEFAULT_CELL_WIDTH_PX));
        let cell_height_px = Arc::new(AtomicU16::new(DEFAULT_CELL_HEIGHT_PX));
        let title = Arc::new(Mutex::new(None));
        let clipboard_store = Arc::new(Mutex::new(None));
        let bell_flag = Arc::new(AtomicBool::new(false));
        let exited = Arc::new(AtomicBool::new(false));
        let generation = Arc::new(AtomicU64::new(1));

        let proxy = ZertaEventProxy {
            pending_writes: Arc::clone(&pending_writes),
            palette,
            cols: Arc::clone(&cols_atomic),
            rows: Arc::clone(&rows_atomic),
            cell_width_px: Arc::clone(&cell_width_px),
            cell_height_px: Arc::clone(&cell_height_px),
            title: Arc::clone(&title),
            clipboard_store: Arc::clone(&clipboard_store),
            bell_flag: Arc::clone(&bell_flag),
            repaint: repaint.clone(),
        };

        let term_config = TermConfig {
            scrolling_history: DEFAULT_SCROLLBACK_LINES,
            osc52: Osc52::OnlyCopy,
            ..TermConfig::default()
        };
        let dims = GridDimensions {
            cols: usize::from(cols),
            rows: usize::from(rows),
        };
        let mut term_instance = Term::new(term_config, &dims, proxy);
        term_instance.is_focused = true;

        // Render Tab 0 welcome banner cleanly before live PTY output streams in (`TERM-13`).
        if let Some(ref banner) = spec.welcome_banner {
            let mut banner_proc: VteProcessor = VteProcessor::new();
            banner_proc.advance(&mut term_instance, banner.as_bytes());
        }
        // Discard any accidental queries embedded in local banner text before live PTY I/O starts.
        pending_writes.lock().clear();

        let term = Arc::new(Mutex::new(term_instance));
        let reader_term = Arc::clone(&term);
        let reader_pending_writes = Arc::clone(&pending_writes);
        let reader_writer = Arc::clone(&writer);
        let reader_exited = Arc::clone(&exited);
        let reader_gen = Arc::clone(&generation);
        let reader_repaint = repaint;

        let reader_thread = std::thread::Builder::new()
            .name(format!("zerta-pty-{slot}"))
            .spawn(move || {
                let mut processor: VteProcessor = VteProcessor::new();
                let mut buf = [0_u8; 8192];
                loop {
                    match reader.read(&mut buf) {
                        Ok(0) => break,
                        Ok(n) => {
                            {
                                let mut guard = reader_term.lock();
                                processor.advance(&mut *guard, &buf[..n]);
                            }
                            // Flush DSR/DA/OSC 10/11/CSI 14t replies strictly outside `Term` lock.
                            flush_pending_pty_writes(&reader_pending_writes, &reader_writer);
                            reader_gen.fetch_add(1, Ordering::Relaxed);
                            reader_repaint.request();
                        }
                        Err(err) if err.kind() == std::io::ErrorKind::Interrupted => continue,
                        Err(_) => break,
                    }
                }
                reader_exited.store(true, Ordering::Release);
                reader_gen.fetch_add(1, Ordering::Relaxed);
                reader_repaint.request();
            })
            .map_err(|err| {
                TerminalError::Backend(format!("failed to spawn PTY reader thread: {err}"))
            })?;

        let initial_proc = ProcSnapshot {
            cwd: spec.cwd.is_dir().then_some(spec.cwd),
            foreground_process: validated_shell
                .file_name()
                .and_then(|n| n.to_str())
                .map(str::to_owned),
            detached_cwd_fallback: false,
        };

        tracing::info!(
            slot,
            shell = %validated_shell.display(),
            pid = ?child_pid,
            cols,
            rows,
            "Spawned in-process ZERTA PTY session"
        );

        Ok(Self {
            slot,
            term,
            master: Mutex::new(Some(pair.master)),
            writer,
            pending_writes,
            child: Mutex::new(child),
            killer: Mutex::new(killer),
            child_pid,
            cols: cols_atomic,
            rows: rows_atomic,
            cell_width_px,
            cell_height_px,
            title,
            clipboard_store,
            bell_flag,
            exited,
            generation,
            input_dirty: AtomicBool::new(false),
            proc_snapshot: initial_proc,
            reader_thread: Some(reader_thread),
        })
    }

    fn write_bytes(&self, bytes: &[u8]) -> Result<(), TerminalError> {
        if bytes.is_empty() {
            return Ok(());
        }
        let mut guard = self.writer.lock();
        let Some(ref mut writer) = *guard else {
            return Err(TerminalError::TabNotActive(self.slot));
        };
        writer
            .write_all(bytes)
            .and_then(|()| writer.flush())
            .map_err(|err| TerminalError::Backend(format!("PTY write failed: {err}")))
    }

    fn resize(&self, cols: u16, rows: u16) -> Result<(), TerminalError> {
        let cell_w = self.cell_width_px.load(Ordering::Relaxed);
        let cell_h = self.cell_height_px.load(Ordering::Relaxed);
        self.resize_with_cell_px(cols, rows, cell_w, cell_h)
    }

    fn resize_with_cell_px(
        &self,
        cols: u16,
        rows: u16,
        cell_w_px: u16,
        cell_h_px: u16,
    ) -> Result<(), TerminalError> {
        let cols = cols.max(2);
        let rows = rows.max(1);
        let cell_w_px = cell_w_px.max(1);
        let cell_h_px = cell_h_px.max(1);
        let grid_changed =
            self.cols.load(Ordering::Relaxed) != cols || self.rows.load(Ordering::Relaxed) != rows;
        let cell_changed = self.cell_width_px.load(Ordering::Relaxed) != cell_w_px
            || self.cell_height_px.load(Ordering::Relaxed) != cell_h_px;
        if !grid_changed && !cell_changed {
            return Ok(());
        }

        if let Some(ref master) = *self.master.lock() {
            master
                .resize(PtySize {
                    rows,
                    cols,
                    pixel_width: cols.saturating_mul(cell_w_px),
                    pixel_height: rows.saturating_mul(cell_h_px),
                })
                .map_err(|err| TerminalError::Backend(format!("PTY resize failed: {err}")))?;
        }
        if grid_changed {
            let mut term = self.term.lock();
            term.resize(GridDimensions {
                cols: usize::from(cols),
                rows: usize::from(rows),
            });
        }
        self.cols.store(cols, Ordering::Relaxed);
        self.rows.store(rows, Ordering::Relaxed);
        self.cell_width_px.store(cell_w_px, Ordering::Relaxed);
        self.cell_height_px.store(cell_h_px, Ordering::Relaxed);
        if grid_changed {
            self.generation.fetch_add(1, Ordering::Relaxed);
        }
        Ok(())
    }

    fn has_exited(&self) -> bool {
        if self.exited.load(Ordering::Acquire) {
            return true;
        }
        if let Ok(Some(_)) = self.child.lock().try_wait() {
            self.exited.store(true, Ordering::Release);
            return true;
        }
        false
    }

    fn refresh_proc(&mut self) {
        let Some(pid) = self.child_pid else {
            self.proc_snapshot.detached_cwd_fallback = true;
            return;
        };

        #[cfg(unix)]
        let pgrp_hint = self
            .master
            .lock()
            .as_ref()
            .and_then(|m| m.process_group_leader())
            .and_then(|pgid| u32::try_from(pgid).ok())
            .filter(|&pgid| pgid > 0);
        #[cfg(not(unix))]
        let pgrp_hint: Option<u32> = None;

        self.proc_snapshot = inspect_process(pid, pgrp_hint);
    }

    fn status(&self) -> TabStatus {
        TabStatus::Active {
            cwd: self.proc_snapshot.cwd.clone(),
            foreground_process: self.proc_snapshot.foreground_process.clone(),
            detached_cwd_fallback: self.proc_snapshot.detached_cwd_fallback,
        }
    }

    fn snapshot(&self, fallback_cursor_style: CursorStyle) -> TerminalRenderSnapshot {
        let term = self.term.lock();
        let content = term.renderable_content();
        let cols = term.columns() as u16;
        let rows = term.screen_lines() as u16;
        let display_offset = content.display_offset;
        let history_size = term.history_size();
        let mode = TerminalModeFlags::from_alacritty(content.mode);

        let total = usize::from(rows) * usize::from(cols);
        let mut cells = vec![RenderCell::default(); total];

        for indexed in content.display_iter {
            if let Some(vp) = point_to_viewport(display_offset, indexed.point) {
                if vp.line < usize::from(rows) && vp.column.0 < usize::from(cols) {
                    let selected = content.selection.is_some_and(|sel| {
                        sel.contains_cell(&indexed, content.cursor.point, content.cursor.shape)
                    });
                    let cell = indexed.cell;
                    let zerowidth = cell
                        .zerowidth()
                        .filter(|zw| !zw.is_empty())
                        .map(|zw| zw.iter().collect());
                    let idx = vp.line * usize::from(cols) + vp.column.0;
                    cells[idx] = RenderCell {
                        c: cell.c,
                        zerowidth,
                        fg: TermColor::from(cell.fg),
                        bg: TermColor::from(cell.bg),
                        flags: TermCellFlags::from_alacritty(cell.flags, selected),
                    };
                }
            }
        }

        let (shape, hollow) = map_cursor_shape(content.cursor.shape, fallback_cursor_style);
        let cursor_vp = point_to_viewport(display_offset, content.cursor.point);
        let cursor_visible = mode.show_cursor
            && cursor_vp.is_some()
            && !matches!(
                content.cursor.shape,
                alacritty_terminal::vte::ansi::CursorShape::Hidden
            );
        let (cursor_row, cursor_col) = cursor_vp.map_or((0, 0), |p| (p.line, p.column.0));

        let has_selection = content.selection.is_some();
        drop(term);

        TerminalRenderSnapshot {
            cols,
            rows,
            display_offset,
            history_size,
            cells,
            cursor: CursorSnapshot {
                row: cursor_row,
                col: cursor_col,
                visible: cursor_visible,
                shape,
                hollow,
            },
            mode,
            has_selection,
            title: self.title.lock().clone(),
            generation: self.generation.load(Ordering::Relaxed),
        }
    }

    /// Begins non-blocking teardown: signals the PTY process group(s), closes master/writer,
    /// kills the child process, and returns the reader thread handle for bounded joining (`M4`/`M5`).
    fn begin_shutdown(&mut self) -> Option<std::thread::JoinHandle<()>> {
        self.exited.store(true, Ordering::Release);

        #[cfg(unix)]
        let pgrp_hint = self
            .master
            .lock()
            .as_ref()
            .and_then(|m| m.process_group_leader())
            .and_then(|pgid| u32::try_from(pgid).ok())
            .filter(|&pgid| pgid > 1);
        #[cfg(not(unix))]
        let pgrp_hint: Option<u32> = None;

        // Close writer first so shells reading stdin observe EOF immediately.
        let _ = self.writer.lock().take();

        // Signal foreground process group and child session group before dropping master (`M5`).
        signal_pty_process_groups(pgrp_hint, self.child_pid, false);

        let _ = self.killer.lock().kill();
        signal_pty_process_groups(pgrp_hint, self.child_pid, true);

        let _ = self.master.lock().take();
        let _ = self.child.lock().try_wait();

        self.reader_thread.take()
    }

    fn shutdown(&mut self) {
        if let Some(handle) = self.begin_shutdown() {
            join_reader_handles(vec![handle], Duration::from_millis(80));
        }
    }
}

/// Sends safe Unix process-group termination signals (`SIGHUP`/`SIGTERM` or `SIGKILL`) to
/// active PTY foreground/session groups without ever touching `PID 0`, `PID 1`, or ZERTA itself.
#[cfg(unix)]
fn signal_pty_process_groups(pgrp_hint: Option<u32>, child_pid: Option<u32>, force_kill: bool) {
    let self_pid = std::process::id();
    let mut targets = [0_u32; 2];
    let mut count = 0usize;
    for candidate in [pgrp_hint, child_pid].into_iter().flatten() {
        if candidate > 1 && candidate != self_pid && !targets[..count].contains(&candidate) {
            targets[count] = candidate;
            count += 1;
        }
    }
    for &pgid in &targets[..count] {
        let Ok(raw) = i32::try_from(pgid) else {
            continue;
        };
        let Some(pid) = rustix::process::Pid::from_raw(raw) else {
            continue;
        };
        if force_kill {
            let _ = rustix::process::kill_process_group(pid, rustix::process::Signal::KILL);
        } else {
            let _ = rustix::process::kill_process_group(pid, rustix::process::Signal::HUP);
            let _ = rustix::process::kill_process_group(pid, rustix::process::Signal::TERM);
        }
    }
}

#[cfg(not(unix))]
fn signal_pty_process_groups(_pgrp_hint: Option<u32>, _child_pid: Option<u32>, _force_kill: bool) {}

/// Concurrently waits for PTY reader threads within a single shared timeout budget (`M4`).
fn join_reader_handles(mut handles: Vec<std::thread::JoinHandle<()>>, budget: Duration) {
    if handles.is_empty() {
        return;
    }
    let start = Instant::now();
    loop {
        let mut idx = 0;
        while idx < handles.len() {
            if handles[idx].is_finished() {
                let handle = handles.swap_remove(idx);
                let _ = handle.join();
            } else {
                idx += 1;
            }
        }
        if handles.is_empty() || start.elapsed() >= budget {
            break;
        }
        std::thread::sleep(Duration::from_millis(4));
    }
}

impl Drop for TerminalSession {
    fn drop(&mut self) {
        self.shutdown();
    }
}

/// Pure fail-closed check deciding whether injecting `cd -- ...` into a shell PTY line is safe.
#[must_use]
pub fn is_cursor_line_safe_for_cd(
    left_of_cursor: &str,
    right_of_cursor: &str,
    alt_screen: bool,
    display_offset: usize,
    input_dirty: bool,
) -> bool {
    if input_dirty || alt_screen || display_offset > 0 {
        return false;
    }
    if !right_of_cursor.trim().is_empty() {
        return false;
    }
    let left = left_of_cursor.trim_end();
    if left.is_empty() || left.trim_start() == ">" {
        return false;
    }
    matches!(
        left.chars().last(),
        Some('$' | '#' | '%' | '❯' | 'λ' | '➜' | '>')
    )
}

fn should_default_login_flag(validated_shell: &Path) -> bool {
    #[cfg(unix)]
    {
        let name = validated_shell
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or_default()
            .to_ascii_lowercase();
        matches!(name.as_str(), "bash" | "zsh" | "fish")
    }
    #[cfg(not(unix))]
    {
        let _ = validated_shell;
        false
    }
}

/// Manages ZERTA's 5 in-process terminal tab slots (`0..5`) with zero localhost WebSockets.
#[derive(Debug)]
pub struct TerminalManager {
    sessions: [Option<TerminalSession>; MAX_TERMINAL_TABS],
    active_tab: usize,
    previous_tab: usize,
    primary_exited: bool,
    palette: Arc<Mutex<TerminalPalette>>,
    repaint: RepaintCallback,
    last_proc_poll: Instant,
    last_reported_cwd: Option<PathBuf>,
}

impl TerminalManager {
    /// Creates an empty 5-slot terminal manager bound to `repaint`.
    #[must_use]
    pub fn new(repaint: RepaintCallback) -> Self {
        Self {
            sessions: std::array::from_fn(|_| None),
            active_tab: 0,
            previous_tab: 0,
            primary_exited: false,
            palette: Arc::new(Mutex::new(TerminalPalette::default())),
            repaint,
            last_proc_poll: Instant::now()
                .checked_sub(PROC_POLL_INTERVAL)
                .unwrap_or_else(Instant::now),
            last_reported_cwd: None,
        }
    }

    /// Updates the live RGB palette reported to terminal apps querying OSC 4/10/11/12.
    pub fn set_palette(&self, palette: TerminalPalette) {
        *self.palette.lock() = palette;
    }

    /// Acknowledges a UI frame so future PTY bursts can request fresh repaints.
    pub fn acknowledge_repaint(&self) {
        self.repaint.acknowledge();
    }

    /// Currently active tab index (`0..MAX_TERMINAL_TABS`).
    #[must_use]
    pub const fn active_tab(&self) -> usize {
        self.active_tab
    }

    /// Returns `true` if primary Tab 0 has exited.
    #[must_use]
    pub const fn primary_exited(&self) -> bool {
        self.primary_exited
    }

    /// Returns `true` if `slot` holds a live session.
    #[must_use]
    pub fn is_slot_active(&self, slot: usize) -> bool {
        self.sessions.get(slot).is_some_and(Option::is_some)
    }

    /// Switches focus to an already-active tab slot.
    pub fn focus_tab(&mut self, slot: usize) -> Result<(), TerminalError> {
        if slot >= MAX_TERMINAL_TABS {
            return Err(TerminalError::InvalidTabIndex(slot));
        }
        if self.sessions[slot].is_none() {
            return Err(TerminalError::TabNotActive(slot));
        }
        if slot != self.active_tab {
            self.previous_tab = self.active_tab;
            self.active_tab = slot;
            if let Some(ref mut session) = self.sessions[slot] {
                session.refresh_proc();
            }
        }
        Ok(())
    }

    /// Cycles to the next open tab (wrapping across active slots only).
    pub fn focus_next_open_tab(&mut self) -> usize {
        for offset in 1..=MAX_TERMINAL_TABS {
            let candidate = (self.active_tab + offset) % MAX_TERMINAL_TABS;
            if self.sessions[candidate].is_some() {
                let _ = self.focus_tab(candidate);
                break;
            }
        }
        self.active_tab
    }

    /// Cycles to the previous open tab (wrapping across active slots only).
    pub fn focus_prev_open_tab(&mut self) -> usize {
        for offset in 1..=MAX_TERMINAL_TABS {
            let candidate = (self.active_tab + MAX_TERMINAL_TABS - offset) % MAX_TERMINAL_TABS;
            if self.sessions[candidate].is_some() {
                let _ = self.focus_tab(candidate);
                break;
            }
        }
        self.active_tab
    }

    /// Returns the active tab's live CWD (used by Filesystem panel and spawning new tabs).
    #[must_use]
    pub fn active_cwd(&self) -> Option<PathBuf> {
        self.sessions[self.active_tab]
            .as_ref()
            .and_then(|s| s.proc_snapshot.cwd.clone())
    }

    /// Returns the active tab's live foreground process name (from `/proc/<fg_pid>/comm`).
    #[must_use]
    pub fn active_foreground_process(&self) -> Option<String> {
        self.sessions[self.active_tab]
            .as_ref()
            .and_then(|s| s.proc_snapshot.foreground_process.clone())
    }

    /// Formats all 5 `#main_shell_tabs` labels from live tab state.
    #[must_use]
    pub fn tab_labels(&self) -> [String; MAX_TERMINAL_TABS] {
        std::array::from_fn(|slot| {
            let status = self.sessions[slot]
                .as_ref()
                .map_or(TabStatus::Empty, TerminalSession::status);
            format_tab_label(slot, &status)
        })
    }

    /// Polls exited child shells and throttled `/proc` CWD + foreground process updates.
    pub fn poll_lifecycle_and_proc(&mut self) -> Vec<TerminalLifecycleEvent> {
        let mut events = Vec::new();

        for slot in 0..MAX_TERMINAL_TABS {
            let exited = self.sessions[slot]
                .as_ref()
                .is_some_and(TerminalSession::has_exited);
            if exited {
                if let Some(mut session) = self.sessions[slot].take() {
                    session.shutdown();
                }
                if slot == 0 {
                    self.primary_exited = true;
                    events.push(TerminalLifecycleEvent::PrimaryExited);
                } else {
                    events.push(TerminalLifecycleEvent::TabClosed(slot));
                    if self.active_tab == slot {
                        if self.sessions[self.previous_tab].is_some() {
                            self.active_tab = self.previous_tab;
                        } else if let Some(first_alive) =
                            self.sessions.iter().position(Option::is_some)
                        {
                            self.active_tab = first_alive;
                        } else {
                            self.active_tab = 0;
                        }
                    }
                }
            }
        }

        for (slot, maybe_session) in self.sessions.iter().enumerate() {
            if let Some(session) = maybe_session {
                if session.bell_flag.swap(false, Ordering::AcqRel) {
                    events.push(TerminalLifecycleEvent::Bell(slot));
                }
            }
        }

        if self.last_proc_poll.elapsed() >= PROC_POLL_INTERVAL {
            self.last_proc_poll = Instant::now();
            for session in self.sessions.iter_mut().flatten() {
                session.refresh_proc();
            }
            let current_cwd = self.active_cwd();
            if current_cwd != self.last_reported_cwd {
                self.last_reported_cwd = current_cwd.clone();
                events.push(TerminalLifecycleEvent::ActiveCwdChanged(current_cwd));
            }
        }

        events
    }

    /// Returns the lock-free monotonic render generation counter for `slot`, if active.
    #[must_use]
    pub fn active_generation(&self, slot: usize) -> Option<u64> {
        let session = self.sessions.get(slot)?.as_ref()?;
        Some(session.generation.load(Ordering::Acquire))
    }

    /// Captures a render snapshot of `slot` (or `None` when empty).
    #[must_use]
    pub fn snapshot(
        &self,
        slot: usize,
        fallback_cursor_style: CursorStyle,
    ) -> Option<TerminalRenderSnapshot> {
        self.sessions
            .get(slot)?
            .as_ref()
            .map(|s| s.snapshot(fallback_cursor_style))
    }

    /// Returns the active terminal modes for `slot`.
    #[must_use]
    pub fn mode_flags(&self, slot: usize) -> Option<TerminalModeFlags> {
        let session = self.sessions.get(slot)?.as_ref()?;
        let term = session.term.lock();
        Some(TerminalModeFlags::from_alacritty(*term.mode()))
    }

    /// Scrolls the viewport display offset by `delta_lines` (positive = scroll up into history).
    pub fn scroll_display(&self, slot: usize, delta_lines: i32) {
        if delta_lines == 0 {
            return;
        }
        if let Some(Some(session)) = self.sessions.get(slot) {
            let mut term = session.term.lock();
            term.scroll_display(Scroll::Delta(delta_lines));
            session.generation.fetch_add(1, Ordering::Relaxed);
        }
    }

    /// Resets viewport scrollback to the live bottom line.
    pub fn scroll_to_bottom(&self, slot: usize) {
        if let Some(Some(session)) = self.sessions.get(slot) {
            let mut term = session.term.lock();
            if term.grid().display_offset() > 0 {
                term.scroll_display(Scroll::Bottom);
                session.generation.fetch_add(1, Ordering::Relaxed);
            }
        }
    }

    /// Starts a mouse selection at 0-based viewport `(row, col)`.
    pub fn start_selection(
        &self,
        slot: usize,
        row: usize,
        col: usize,
        side: SelectionSide,
        kind: SelectionKind,
    ) {
        if let Some(Some(session)) = self.sessions.get(slot) {
            let mut term = session.term.lock();
            let display_offset = term.grid().display_offset();
            let clamped_row = row.min(term.screen_lines().saturating_sub(1));
            let clamped_col = col.min(term.columns().saturating_sub(1));
            let point =
                viewport_to_point(display_offset, Point::new(clamped_row, Column(clamped_col)));
            term.selection = Some(Selection::new(kind.into(), point, side.into()));
            session.generation.fetch_add(1, Ordering::Relaxed);
        }
    }

    /// Extends the active mouse selection to 0-based viewport `(row, col)`.
    pub fn update_selection(&self, slot: usize, row: usize, col: usize, side: SelectionSide) {
        if let Some(Some(session)) = self.sessions.get(slot) {
            let mut term = session.term.lock();
            let display_offset = term.grid().display_offset();
            let clamped_row = row.min(term.screen_lines().saturating_sub(1));
            let clamped_col = col.min(term.columns().saturating_sub(1));
            let point =
                viewport_to_point(display_offset, Point::new(clamped_row, Column(clamped_col)));
            if let Some(ref mut sel) = term.selection {
                sel.update(point, side.into());
                session.generation.fetch_add(1, Ordering::Relaxed);
            }
        }
    }

    /// Clears any active selection on `slot`.
    pub fn clear_selection(&self, slot: usize) {
        if let Some(Some(session)) = self.sessions.get(slot) {
            let mut term = session.term.lock();
            if term.selection.take().is_some() {
                session.generation.fetch_add(1, Ordering::Relaxed);
            }
        }
    }

    /// Returns the currently selected text on `slot`, if non-empty.
    #[must_use]
    pub fn selection_text(&self, slot: usize) -> Option<String> {
        let session = self.sessions.get(slot)?.as_ref()?;
        let term = session.term.lock();
        term.selection_to_string().filter(|s| !s.is_empty())
    }

    /// Takes any pending OSC 52 clipboard copy payload emitted by `slot`.
    #[must_use]
    pub fn take_clipboard_store(&self, slot: usize) -> Option<String> {
        self.sessions
            .get(slot)?
            .as_ref()?
            .clipboard_store
            .lock()
            .take()
    }

    /// Updates cursor focus indicator on `slot` (hollow cursor when unfocused) and emits
    /// `DECSET 1004` (`\x1b[I` / `\x1b[O`) focus notifications when requested by the foreground app.
    pub fn set_focused(&self, slot: usize, focused: bool) {
        if let Some(Some(session)) = self.sessions.get(slot) {
            let mut emit_focus_seq: Option<&'static [u8]> = None;
            {
                let mut term = session.term.lock();
                if term.is_focused != focused {
                    term.is_focused = focused;
                    if term.mode().contains(TermMode::FOCUS_IN_OUT) {
                        emit_focus_seq = Some(if focused { b"\x1b[I" } else { b"\x1b[O" });
                    }
                    session.generation.fetch_add(1, Ordering::Relaxed);
                }
            }
            if let Some(seq) = emit_focus_seq {
                let _ = session.write_bytes(seq);
            }
        }
    }

    /// Encodes and sends a key press to `slot`, returning `Ok(true)` if bytes were written.
    pub fn send_key(
        &self,
        slot: usize,
        key: TermKey,
        mods: TermModifiers,
    ) -> Result<bool, TerminalError> {
        let mode = self
            .mode_flags(slot)
            .ok_or(TerminalError::TabNotActive(slot))?;
        let Some(bytes) = encode_key(key, mods, &mode) else {
            return Ok(false);
        };
        self.scroll_to_bottom(slot);
        self.write_input(slot, &bytes)?;
        if let Some(session) = self.sessions.get(slot).and_then(Option::as_ref) {
            let resets_line = matches!(key, TermKey::Enter)
                || (mods.ctrl && matches!(key, TermKey::Char('c' | 'C')));
            session.input_dirty.store(!resets_line, Ordering::Release);
        }
        Ok(true)
    }

    /// Sends composed UTF-8 text input to `slot` and snaps scrollback to bottom.
    pub fn send_text(&self, slot: usize, text: &str) -> Result<(), TerminalError> {
        if text.is_empty() {
            return Ok(());
        }
        self.scroll_to_bottom(slot);
        self.write_input(slot, text.as_bytes())?;
        if let Some(session) = self.sessions.get(slot).and_then(Option::as_ref) {
            let submits_line = text.ends_with('\r') || text.ends_with('\n');
            session.input_dirty.store(!submits_line, Ordering::Release);
        }
        Ok(())
    }

    /// Safely pastes clipboard text into `slot` (using bracketed paste if enabled by the app).
    pub fn send_paste(&self, slot: usize, text: &str) -> Result<(), TerminalError> {
        if text.is_empty() {
            return Ok(());
        }
        let mode = self
            .mode_flags(slot)
            .ok_or(TerminalError::TabNotActive(slot))?;
        let encoded = encode_paste(text, mode.bracketed_paste);
        self.scroll_to_bottom(slot);
        self.write_input(slot, &encoded)?;
        if let Some(session) = self.sessions.get(slot).and_then(Option::as_ref) {
            // Even pasted newlines do not reliably submit when bracketed paste is active.
            session.input_dirty.store(true, Ordering::Release);
        }
        Ok(())
    }

    /// Returns `true` only when `slot` appears to be sitting cleanly at an empty shell prompt.
    ///
    /// This is a conservative fail-closed heuristic used until OSC 133 shell integration lands:
    /// if there is unsubmitted user input, alt-screen mode, scrollback offset, text after the
    /// cursor (including right-aligned prompts), a continuation prompt (`>`), or an unrecognized
    /// prompt terminator, it returns `false` so callers never accidentally execute half-typed input.
    #[must_use]
    pub fn is_safe_for_shell_cd(&self, slot: usize) -> bool {
        let Some(session) = self.sessions.get(slot).and_then(Option::as_ref) else {
            return false;
        };
        if session.has_exited() || session.input_dirty.load(Ordering::Acquire) {
            return false;
        }
        let term = session.term.lock();
        let mode = TerminalModeFlags::from_alacritty(*term.mode());
        let display_offset = term.grid().display_offset();
        let cursor = term.grid().cursor.point;
        let cols = term.columns();
        let cur_col = cursor.column.0.min(cols);
        let mut left = String::with_capacity(cur_col);
        let mut right = String::with_capacity(cols.saturating_sub(cur_col));
        for col in 0..cols {
            let c = term.grid()[cursor.line][Column(col)].c;
            if col < cur_col {
                left.push(c);
            } else {
                right.push(c);
            }
        }
        drop(term);
        is_cursor_line_safe_for_cd(&left, &right, mode.alt_screen, display_offset, false)
    }

    /// Encodes and sends a mouse event to `slot` when mouse reporting is active.
    pub fn send_mouse(
        &self,
        slot: usize,
        button: TermMouseButton,
        kind: TermMouseKind,
        col: u16,
        row: u16,
        mods: TermModifiers,
    ) -> Result<bool, TerminalError> {
        let mode = self
            .mode_flags(slot)
            .ok_or(TerminalError::TabNotActive(slot))?;
        let Some(bytes) = encode_mouse_event(button, kind, col, row, mods, &mode) else {
            return Ok(false);
        };
        self.write_input(slot, &bytes)?;
        Ok(true)
    }

    /// Feeds raw bytes directly into a tab's VT emulator (useful for headless testing or banners).
    pub fn feed_local_output(&self, slot: usize, bytes: &[u8]) -> Result<(), TerminalError> {
        let session = self
            .sessions
            .get(slot)
            .ok_or(TerminalError::InvalidTabIndex(slot))?
            .as_ref()
            .ok_or(TerminalError::TabNotActive(slot))?;
        {
            let mut term = session.term.lock();
            let mut proc: VteProcessor = VteProcessor::new();
            proc.advance(&mut *term, bytes);
        }
        flush_pending_pty_writes(&session.pending_writes, &session.writer);
        session.generation.fetch_add(1, Ordering::Relaxed);
        Ok(())
    }

    /// Extracts plain visible text lines from `slot` (handy for diagnostics & tests).
    #[must_use]
    pub fn visible_text(&self, slot: usize) -> Option<String> {
        let session = self.sessions.get(slot)?.as_ref()?;
        let term = session.term.lock();
        let rows = term.screen_lines();
        let cols = term.columns();
        if rows == 0 || cols == 0 {
            return Some(String::new());
        }
        let offset = term.grid().display_offset() as i32;
        let start = Point::new(Line(-offset), Column(0));
        let end = Point::new(Line(rows as i32 - 1 - offset), Column(cols - 1));
        Some(term.bounds_to_string(start, end))
    }

    /// Terminates all open PTY sessions in parallel within a single bounded timeout budget (`M4`).
    pub fn close_all(&mut self) {
        let mut reader_handles = Vec::with_capacity(MAX_TERMINAL_TABS);
        for slot in &mut self.sessions {
            if let Some(mut session) = slot.take() {
                if let Some(handle) = session.begin_shutdown() {
                    reader_handles.push(handle);
                }
            }
        }
        join_reader_handles(reader_handles, Duration::from_millis(120));
    }
}

impl Drop for TerminalManager {
    fn drop(&mut self) {
        self.close_all();
    }
}

impl TerminalBackend for TerminalManager {
    fn spawn_tab(&mut self, slot: usize, spec: SessionSpec) -> Result<(), TerminalError> {
        if slot >= MAX_TERMINAL_TABS {
            return Err(TerminalError::InvalidTabIndex(slot));
        }
        if let Some(mut existing) = self.sessions[slot].take() {
            existing.shutdown();
        }
        let session =
            TerminalSession::spawn(slot, spec, Arc::clone(&self.palette), self.repaint.clone())?;
        self.sessions[slot] = Some(session);
        self.previous_tab = self.active_tab;
        self.active_tab = slot;
        Ok(())
    }

    fn write_input(&self, slot: usize, bytes: &[u8]) -> Result<(), TerminalError> {
        let session = self
            .sessions
            .get(slot)
            .ok_or(TerminalError::InvalidTabIndex(slot))?
            .as_ref()
            .ok_or(TerminalError::TabNotActive(slot))?;
        session.write_bytes(bytes)
    }

    fn resize(&self, slot: usize, cols: u16, rows: u16) -> Result<(), TerminalError> {
        self.resize_tab(slot, cols, rows)
    }

    fn close_tab(&mut self, slot: usize) -> Result<(), TerminalError> {
        if slot >= MAX_TERMINAL_TABS {
            return Err(TerminalError::InvalidTabIndex(slot));
        }
        if let Some(mut session) = self.sessions[slot].take() {
            session.shutdown();
            if slot == 0 {
                self.primary_exited = true;
            } else if self.active_tab == slot {
                self.active_tab = self.sessions.iter().position(Option::is_some).unwrap_or(0);
            }
            Ok(())
        } else {
            Err(TerminalError::TabNotActive(slot))
        }
    }

    fn tab_status(&self, slot: usize) -> Result<TabStatus, TerminalError> {
        if slot >= MAX_TERMINAL_TABS {
            return Err(TerminalError::InvalidTabIndex(slot));
        }
        Ok(self.sessions[slot]
            .as_ref()
            .map_or(TabStatus::Empty, TerminalSession::status))
    }
}

impl TerminalManager {
    /// Resizes `slot` (both kernel PTY `TIOCSWINSZ` and `alacritty_terminal` grid).
    pub fn resize_tab(&self, slot: usize, cols: u16, rows: u16) -> Result<(), TerminalError> {
        let session = self
            .sessions
            .get(slot)
            .ok_or(TerminalError::InvalidTabIndex(slot))?
            .as_ref()
            .ok_or(TerminalError::TabNotActive(slot))?;
        session.resize(cols, rows)
    }

    /// Resizes `slot` with concrete physical cell pixel dimensions so `TIOCGWINSZ` pixel fields
    /// and CSI 14t (`TextAreaSizeRequest`) report accurate viewport geometry.
    pub fn resize_tab_with_cell_px(
        &self,
        slot: usize,
        cols: u16,
        rows: u16,
        cell_w_px: u16,
        cell_h_px: u16,
    ) -> Result<(), TerminalError> {
        let session = self
            .sessions
            .get(slot)
            .ok_or(TerminalError::InvalidTabIndex(slot))?
            .as_ref()
            .ok_or(TerminalError::TabNotActive(slot))?;
        session.resize_with_cell_px(cols, rows, cell_w_px, cell_h_px)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    use tempfile::tempdir;

    fn wait_for_text(
        mgr: &TerminalManager,
        slot: usize,
        needle: &str,
        timeout: Duration,
    ) -> String {
        let start = Instant::now();
        loop {
            let text = mgr.visible_text(slot).unwrap_or_default();
            if text.contains(needle) || start.elapsed() >= timeout {
                return text;
            }
            std::thread::sleep(Duration::from_millis(25));
        }
    }

    #[cfg(unix)]
    #[test]
    fn spawns_real_pty_executes_commands_tracks_resize_and_cwd_and_cleans_up() {
        let dir = tempdir().unwrap();
        let sub = dir.path().join("zerta_sub_dir");
        std::fs::create_dir(&sub).unwrap();

        let repaint_hits = Arc::new(AtomicU64::new(0));
        let hits_clone = Arc::clone(&repaint_hits);
        let repaint = RepaintCallback::new(move || {
            hits_clone.fetch_add(1, Ordering::Relaxed);
        });

        let mut mgr = TerminalManager::new(repaint);
        mgr.spawn_tab(
            0,
            SessionSpec {
                shell: PathBuf::from("/bin/sh"),
                args: Vec::new(),
                cwd: dir.path().to_path_buf(),
                env: BTreeMap::new(),
                cols: 80,
                rows: 24,
                welcome_banner: Some(format!(
                    "\x1b[1mWelcome to {PRODUCT_NAME} v{VERSION} - Rust Native\x1b[0m\r\n"
                )),
            },
        )
        .unwrap();

        // Welcome banner renders immediately on Tab 0
        let initial = wait_for_text(&mgr, 0, "Welcome to ZERTA", Duration::from_secs(2));
        assert!(initial.contains("Welcome to ZERTA"), "got: {initial:?}");

        // Send interactive command, verify TERM/COLORTERM/TERM_PROGRAM + ANSI color + output
        mgr.send_text(
            0,
            "printf '\\033[31mZERTA_OK_%s_%s\\033[0m\\n' \"$TERM\" \"$TERM_PROGRAM\"\r",
        )
        .unwrap();
        let out = wait_for_text(
            &mgr,
            0,
            "ZERTA_OK_xterm-256color_ZERTA",
            Duration::from_secs(3),
        );
        assert!(
            out.contains("ZERTA_OK_xterm-256color_ZERTA"),
            "missing expected output, got: {out:?}"
        );
        assert!(repaint_hits.load(Ordering::Relaxed) >= 1);

        // Resize PTY and confirm `stty size` observes updated ROWS/COLS
        mgr.resize_tab(0, 100, 30).unwrap();
        mgr.send_text(0, "stty size\r").unwrap();
        let resized = wait_for_text(&mgr, 0, "30 100", Duration::from_secs(3));
        assert!(
            resized.contains("30 100"),
            "resize not propagated: {resized:?}"
        );

        // Change directory and verify Linux `/proc/<pid>/cwd` tracking picks it up cleanly
        mgr.send_text(0, &format!("cd -- '{}'\r", sub.display()))
            .unwrap();
        mgr.send_text(0, "echo CD_DONE\r").unwrap();
        let _ = wait_for_text(&mgr, 0, "CD_DONE", Duration::from_secs(3));

        #[cfg(target_os = "linux")]
        {
            let expected_sub = std::fs::canonicalize(&sub).unwrap();
            let mut matched = false;
            for _ in 0..20 {
                // Force poll
                mgr.last_proc_poll = Instant::now() - PROC_POLL_INTERVAL;
                let _ = mgr.poll_lifecycle_and_proc();
                if mgr.active_cwd().as_deref() == Some(expected_sub.as_path()) {
                    matched = true;
                    break;
                }
                std::thread::sleep(Duration::from_millis(50));
            }
            assert!(
                matched,
                "expected active CWD {}, got {:?}",
                expected_sub.display(),
                mgr.active_cwd()
            );
        }

        // Spawn Tab 1, exit it cleanly, and confirm lifecycle resets slot 1 to Empty
        mgr.spawn_tab(
            1,
            SessionSpec {
                shell: PathBuf::from("/bin/sh"),
                args: vec!["-c".to_owned(), "echo TAB2_BYE".to_owned()],
                cwd: dir.path().to_path_buf(),
                env: BTreeMap::new(),
                cols: 80,
                rows: 24,
                welcome_banner: None,
            },
        )
        .unwrap();
        assert_eq!(mgr.active_tab(), 1);

        let mut tab1_closed = false;
        for _ in 0..60 {
            let events = mgr.poll_lifecycle_and_proc();
            if events.contains(&TerminalLifecycleEvent::TabClosed(1)) {
                tab1_closed = true;
                break;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        assert!(tab1_closed, "expected Tab 1 exit lifecycle event");
        assert_eq!(mgr.tab_status(1).unwrap(), TabStatus::Empty);
        assert_eq!(mgr.active_tab(), 0);

        mgr.close_all();
    }

    #[test]
    fn resolves_sh_binary_and_rejects_nonexistent_shell() {
        #[cfg(unix)]
        {
            let resolved = resolve_shell_binary(Path::new("sh")).unwrap();
            assert!(resolved.is_absolute());
        }
        assert!(resolve_shell_binary(Path::new("definitely_nonexistent_zerta_shell_999")).is_err());
    }

    #[test]
    fn cursor_line_cd_guard_handles_prompt_matrix_fail_closed() {
        // Safe empty prompts (bash default, root #, zsh %, Starship multi-line ❯, fish path>)
        assert!(is_cursor_line_safe_for_cd(
            "user@host:~$ ",
            "",
            false,
            0,
            false
        ));
        assert!(is_cursor_line_safe_for_cd(
            "root@host:/etc# ",
            "",
            false,
            0,
            false
        ));
        assert!(is_cursor_line_safe_for_cd("host% ", "", false, 0, false));
        assert!(is_cursor_line_safe_for_cd("❯ ", "", false, 0, false));
        assert!(is_cursor_line_safe_for_cd(
            "user@host ~/work> ",
            "",
            false,
            0,
            false
        ));

        // Half-typed commands / dirty input / cursor mid-line / RPROMPT / PS2 / ambiguous oh-my-zsh / alt / scrolled
        assert!(!is_cursor_line_safe_for_cd("➜  ~ ", "", false, 0, false));
        assert!(!is_cursor_line_safe_for_cd(
            "user@host:~$ rm -rf tmp",
            "",
            false,
            0,
            false
        ));
        assert!(!is_cursor_line_safe_for_cd(
            "user@host:~$ ",
            "",
            false,
            0,
            true
        ));
        assert!(!is_cursor_line_safe_for_cd(
            "user@host:~$ ",
            "foo",
            false,
            0,
            false
        ));
        assert!(!is_cursor_line_safe_for_cd(
            "user@host:~$ ",
            "   [12:00]",
            false,
            0,
            false
        ));
        assert!(!is_cursor_line_safe_for_cd("> ", "", false, 0, false));
        assert!(!is_cursor_line_safe_for_cd("", "", false, 0, false));
        assert!(!is_cursor_line_safe_for_cd(
            "user@host:~$ ",
            "",
            true,
            0,
            false
        ));
        assert!(!is_cursor_line_safe_for_cd(
            "user@host:~$ ",
            "",
            false,
            3,
            false
        ));
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn close_tab_terminates_grandchild_process_group_cleanly() {
        let dir = tempdir().unwrap();
        let mut mgr = TerminalManager::new(RepaintCallback::noop());
        mgr.spawn_tab(
            0,
            SessionSpec {
                shell: PathBuf::from("/bin/sh"),
                args: vec![
                    "-c".to_owned(),
                    "sleep 30 & echo GRANDCHILD_PID=$!; wait".to_owned(),
                ],
                cwd: dir.path().to_path_buf(),
                env: BTreeMap::new(),
                cols: 80,
                rows: 24,
                welcome_banner: None,
            },
        )
        .unwrap();

        let text = wait_for_text(&mgr, 0, "GRANDCHILD_PID=", Duration::from_secs(3));
        let pid: u32 = text
            .split("GRANDCHILD_PID=")
            .nth(1)
            .and_then(|rest| rest.split_whitespace().next())
            .and_then(|tok| tok.parse().ok())
            .expect("expected grandchild PID printed by PTY shell");

        mgr.close_tab(0).unwrap();

        // Wait briefly for kernel process reaping after process-group SIGKILL
        let proc_dir = PathBuf::from(format!("/proc/{pid}"));
        let deadline = Instant::now() + Duration::from_secs(2);
        while proc_dir.exists() && Instant::now() < deadline {
            // Check zombie state as well (reaped by init/subreaper)
            if let Ok(stat) = std::fs::read_to_string(proc_dir.join("stat")) {
                if stat.contains(") Z ") {
                    break;
                }
            }
            std::thread::sleep(Duration::from_millis(20));
        }
        let still_running = proc_dir.exists()
            && std::fs::read_to_string(proc_dir.join("stat"))
                .map(|s| !s.contains(") Z "))
                .unwrap_or(false);
        assert!(
            !still_running,
            "grandchild PID {pid} survived tab shutdown without process-group termination"
        );
    }

    #[test]
    fn close_all_five_tabs_finishes_within_parallel_budget() {
        let dir = tempdir().unwrap();
        let mut mgr = TerminalManager::new(RepaintCallback::noop());
        for slot in 0..MAX_TERMINAL_TABS {
            mgr.spawn_tab(
                slot,
                SessionSpec {
                    shell: PathBuf::from("/bin/sh"),
                    args: Vec::new(),
                    cwd: dir.path().to_path_buf(),
                    env: BTreeMap::new(),
                    cols: 80,
                    rows: 24,
                    welcome_banner: None,
                },
            )
            .unwrap();
        }
        let start = Instant::now();
        mgr.close_all();
        let elapsed = start.elapsed();
        assert!(
            elapsed < Duration::from_millis(450),
            "parallel 5-tab close_all took too long: {elapsed:?}"
        );
    }

    #[cfg(unix)]
    #[test]
    fn answers_osc_color_queries_csi_14t_and_decset_1004_focus_events() {
        let dir = tempdir().unwrap();
        let mut mgr = TerminalManager::new(RepaintCallback::noop());
        let pal = TerminalPalette {
            foreground: zerta_core::Rgb::new(0x11, 0x22, 0x33),
            background: zerta_core::Rgb::new(0x04, 0x05, 0x06),
            cursor: zerta_core::Rgb::new(0xaa, 0xbb, 0xcc),
            ..TerminalPalette::default()
        };
        mgr.set_palette(pal);

        mgr.spawn_tab(
            0,
            SessionSpec {
                shell: PathBuf::from("/bin/sh"),
                args: vec![
                    "-c".to_owned(),
                    "stty -echo raw min 60 time 10; \
                     printf '\\033]11;?\\007\\033]10;?\\007\\033[14t'; \
                     dd bs=128 count=1 2>/dev/null | od -An -tx1 | tr -d ' \\n'; \
                     printf '\\nOSC_DONE\\n'; \
                     sleep 2"
                        .to_owned(),
                ],
                cwd: dir.path().to_path_buf(),
                env: BTreeMap::new(),
                cols: 80,
                rows: 24,
                welcome_banner: None,
            },
        )
        .unwrap();

        let out = wait_for_text(&mgr, 0, "OSC_DONE", Duration::from_secs(3));
        assert!(
            out.contains("OSC_DONE"),
            "did not receive OSC reply: {out:?}"
        );
        // `rgb:0404/0505/0606` hex-encoded bytes for OSC 11 background (`0x04,0x05,0x06`):
        // "rgb:0404/0505/0606" in ASCII hex -> 7267623a303430342f303530352f30363036
        assert!(
            out.contains("7267623a303430342f303530352f30363036"),
            "missing OSC 11 background color reply in {out:?}"
        );
        // `rgb:1111/2222/3333` hex-encoded bytes for OSC 10 foreground (`0x11,0x22,0x33`):
        assert!(
            out.contains("7267623a313131312f323232322f33333333"),
            "missing OSC 10 foreground color reply in {out:?}"
        );
        // CSI 14t pixel size reply `\x1b[4;432;720t` (`24*18=432`, `80*9=720`) -> "343b3433323b37323074"
        assert!(
            out.contains("343b3433323b37323074"),
            "missing CSI 14t text area pixel size reply in {out:?}"
        );
        mgr.close_all();

        // Verify DECSET 1004 (`FOCUS_IN_OUT`) emits `\x1b[O` and `\x1b[I` on focus transitions
        let mut focus_mgr = TerminalManager::new(RepaintCallback::noop());
        focus_mgr
            .spawn_tab(
                0,
                SessionSpec {
                    shell: PathBuf::from("/bin/sh"),
                    args: vec![
                        "-c".to_owned(),
                        "stty -echo raw min 6 time 10; printf '\\033[?1004hFOCUS_READY\\n'; \
                         dd bs=6 count=1 2>/dev/null | od -An -tx1 | tr -d ' \\n'; \
                         printf '\\nFOCUS_DONE\\n'; sleep 2"
                            .to_owned(),
                    ],
                    cwd: dir.path().to_path_buf(),
                    env: BTreeMap::new(),
                    cols: 80,
                    rows: 24,
                    welcome_banner: None,
                },
            )
            .unwrap();

        let ready = wait_for_text(&focus_mgr, 0, "FOCUS_READY", Duration::from_secs(3));
        assert!(ready.contains("FOCUS_READY"), "got: {ready:?}");

        // Session starts focused -> unfocus emits `\x1b[O` (1b5b4f), refocus emits `\x1b[I` (1b5b49)
        focus_mgr.set_focused(0, false);
        focus_mgr.set_focused(0, true);
        let focus_out = wait_for_text(&focus_mgr, 0, "FOCUS_DONE", Duration::from_secs(3));
        assert!(
            focus_out.contains("1b5b4f1b5b49"),
            "expected ESC[O ESC[I focus sequence, got: {focus_out:?}"
        );
        focus_mgr.close_all();
    }
}
