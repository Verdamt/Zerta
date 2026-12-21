# ZERTA — Security Audit of Reference Implementation & Security Architecture

**Document Status:** Initial Baseline (Phase 2/3 — Security Audit & Threat Model)  
**Audited Baseline:** `edex-ui-reference` (`v2.2.8`, commit `04a00c4`)  
**Target Standard:** Defense-in-depth native Rust desktop security with zero unauthenticated network listeners, zero HTML/script injection surfaces, strict input/process boundaries, and verifiable auditability.

---

## 1. Security Audit of Original eDEX-UI v2.2.8

Direct source-code inspection of `edex-ui-reference/src/` uncovered **10 concrete security weaknesses**, including **two Critical Remote/Local Code Execution vulnerabilities** and **two High command-injection vulnerabilities** that ZERTA MUST NOT reproduce.

### 1.1 Critical & High Findings Matrix

| ID | Severity | Location in `edex-ui-reference` | Vulnerability Description | Exploitability / Impact |
|---|---|---|---|---|
| `SEC-REF-01` | **CRITICAL** | `src/classes/terminal.class.js:409-419` | **Unauthenticated PTY WebSocket bound to `0.0.0.0` with broken `verifyClient` check.** `new this.Websocket({ port: this.port, ... })` omits `host: "127.0.0.1"`, binding TCP ports `3000` and `3002..3005` on all network interfaces (`0.0.0.0` / `::`). Furthermore, `verifyClient` checks `if (this.wss.clients.length >= 1)` — but in `ws` v7.5.5 `this.wss.clients` is a JavaScript `Set` whose `.length` property is `undefined`, so `undefined >= 1` is **always `false`**! There is no auth token, no TLS, and no `Origin` header check. | Any host on the local network (if host firewall permits) or any browser tab via cross-site WebSocket hijacking (`ws://127.0.0.1:3000`) can connect directly to the live PTY and execute arbitrary shell commands as the user — even while eDEX-UI is actively connected! |
| `SEC-REF-02` | **CRITICAL** | `src/_boot.js:179-189`, `src/classes/filesystem.class.js:583-591`, `toplist.class.js:48,176`, `updateChecker.class.js:55`, `_renderer.js:659,802,914` | **Electron `nodeIntegration: true`, `contextIsolation: false`, `enableRemoteModule: true` combined with pervasive `innerHTML` / inline `onclick` XSS.** Specific confirmed sinks: (1) `filesystem.class.js:587` injects raw file contents `${data}` into `<textarea id="fileEdit">${data}</textarea>` without escaping `</textarea>`; (2) `filesystem.class.js:590` injects unescaped `${block.path}` into `onclick="window.writeFile('${block.path}')"` (single quote breaks out to JS); (3) `toplist.class.js:48,176` injects unescaped `proc.name` and `proc.user` into `<tr>` `innerHTML`; (4) `updateChecker.class.js:55` injects unescaped GitHub API `release.tag_name` and `release.html_url` into `onclick="require('electron').shell.openExternal('${release.html_url}')"`! (5) `_renderer.js:659..802` interpolates settings/shortcuts values unescaped into HTML inputs & button `onclick` handlers. | Opening any untrusted text file containing `</textarea><img src=x onerror="require('child_process').exec(...)">`, having a file with `'` in its name, or a process with HTML in its name achieves **immediate arbitrary Node.js code execution**. |
| `SEC-REF-03` | **HIGH** | `src/classes/filesystem.class.js:353,360,362`, `src/classes/fuzzyFinder.class.js:126` | **Shell Command Injection via Double/Single-Quoted Path Interpolation.** Clicking a directory sends `cd "${fsDisp.cwd[i].name}"\r` straight to the active shell PTY (`filesystem.class.js:353`). Double-quoted strings in `bash`/`zsh` evaluate `$(...)`, `` `...` ``, and `$VAR`, and `"` breaks out of the quotes entirely. Clicking a match in `FuzzyFinder` sends `'${filePath}'` without escaping single quotes (`'`). | Clicking a maliciously named folder (e.g., from an extracted tarball or git clone: `test$(id)` or `a";whoami;#`) executes arbitrary shell commands in the user's terminal. |
| `SEC-REF-04` | **HIGH** | `src/package.json` & root `package.json` | **End-of-Life Runtime & Unpatched Dependencies.** Ships Electron `12.1.0` (Chromium 89, Node.js 14 — EOL since 2021), `ws 7.5.5`, `pdfjs-dist 2.11.338`, `systeminformation 5.9.7` (historical OS command injection CVEs), `minimist`/transitive deps, and archived upstream repo receiving zero security updates. | Hundreds of known Chromium/V8/Node/PDF.js CVEs; untrusted PDFs or media files parsed inside Chromium 89 with `nodeIntegration: true` expose full system compromise. |
| `SEC-REF-05` | **MEDIUM** | `src/classes/terminal.class.js:337,351` | **Repeated `child_process.exec()` Shell Invocation for CWD/Process Tracking.** Executes `ps -o comm --no-headers --sort=+pid -g ${pid} | tail -1` and `lsof ...` via `/bin/sh` every second after terminal output. | Unnecessary shell spawning, fragile to `PATH` hijacking and PID reuse, and significant CPU overhead. |
| `SEC-REF-06` | **MEDIUM** | `src/classes/netstat.class.js:50,104,137`, `src/classes/updateChecker.class.js:16` | **Unsolicited Outbound Network Calls & Auto-Downloads.** Automatically queries `https://myexternalip.com/json` every 20s, hits `https://api.github.com` at startup, auto-downloads GeoLite2 databases via `geolite2-redist` over the network, and opens TCP port-80 sockets to `1.1.1.1` every 2s — with no opt-out or privacy notice. | Leaks user presence/IP/usage to third parties; breaks air-gapped or OPSEC-sensitive workflows; silently fetches external files into `userData`. |
| `SEC-REF-07` | **MEDIUM** | `src/_renderer.js:2,20-26,53-77` | **Security Theater (`eval` override) & Incomplete CSS Sanitizer (`_purifyCSS`).** Disabling `window.eval` does not block `Function`, `require`, or `innerHTML` event handlers. `_purifyCSS` only strips `<`, allowing arbitrary CSS `@import url(...)` exfiltration or UI spoofing in imported themes. Also uses Node `require()` on user-writable JSON files. | Malicious community themes can exfiltrate data or spoof UI dialogs. |
| `SEC-REF-08` | **MEDIUM** | `src/classes/filesystem.class.js:574-580` | **Unbounded File Read & Special-File Hazard in Built-In Editor.** `fs.readFile(block.path, 'utf-8')` does not verify file type (`isFile()`), symlink target, or byte size before loading into memory. | Clicking a multi-GB log file or FIFO/device node can OOM-crash or hang the UI. |
| `SEC-REF-09` | **LOW** | `src/_boot.js:121-147` | **Unconditional Startup Overwrite of User Config Subdirectories.** Overwrites all matching files in `userData/themes`, `keyboards`, and `fonts` on every launch without integrity checks or user warning. | Silent data loss if users edit built-in themes/keyboards in place. |
| `SEC-REF-10` | **LOW** | `src/classes/modal.class.js:8`, `src/_renderer.js:169` | **Weak Random IDs (`nanoid/non-secure`) & Missing Log Secret Redaction.** Exception dialogs and terminal/IPC error messages are logged verbatim via `signale`. | Potential leakage of sensitive paths/env vars in log files. |

---

## 2. ZERTA Threat Model

### Assets to Protect
1. **User's shell & OS account** (code execution integrity — ZERTA runs strictly unprivileged as the current desktop user).
2. **User's credentials & keystrokes** (especially during `sudo`/SSH prompts and Password Mode).
3. **Filesystem confidentiality & integrity** (preventing unintended overwrites, symlink escapes, or malicious filename execution).
4. **Network privacy / OPSEC** (no unsolicited phone-home traffic).

### Adversary / Untrusted Input Surfaces
1. **Untrusted directory trees & filenames** (e.g., cloned Git repos, downloaded archives containing shell metacharacters, ANSI escape sequences, HTML tags, single/double quotes, null bytes, or symlink loops).
2. **Untrusted terminal output** (remote SSH hosts or CLI tools emitting crafted ANSI/OSC/DCS sequences, malicious IP strings, or huge data floods).
3. **Untrusted files opened in built-in viewers** (crafted UTF-8 text, images, PDFs, audio/video files, or third-party `.toml`/`.json` themes and keyboard layouts).
4. **Local unprivileged processes & browser tabs** (attempting to hijack IPC/sockets or inject crafted process names into `Toplist`).

---

## 3. ZERTA Security Architecture (`crates/security` & System-Wide Controls)

### 3.1 Privilege & Process Boundaries
- **Zero Privilege Escalation**: ZERTA NEVER requests `sudo`, `pkexec`, SUID bits, or Linux capabilities (`CAP_NET_RAW`, etc.). All monitoring reads standard unprivileged `/proc`, `/sys`, and user-owned sockets/files.
- **Zero Local Network Listeners**: Eliminating the WebSocket bridge entirely means ZERTA opens **zero listening TCP or UDP ports**. An automated integration test will assert `/proc/self/net/tcp` shows no sockets owned by the `zerta` process.
- **Controlled Shell Spawning (`zerta-security::shell`)**:
  - Shell executable must resolve to an existing regular executable file (`is_file()` + execute permission).
  - Arguments are passed strictly via `argv` array (`CommandBuilder::arg`), NEVER concatenated into `sh -c "..."`.
  - No automatic execution of arbitrary commands from themes, filesystem entries, or network responses.
  - Custom shell shortcuts (`shortcuts.toml` `type = "shell"`) are **disabled by default** and require explicit user opt-in inside the user-owned config file (`0600`/`0644` owned by current UID).

### 3.2 Safe Input, Filename & Terminal Handling
- **Elimination of XSS / Script Injection by Construction**: Native `egui` renders plain UTF-8 strings directly to GPU glyph quads — there is no DOM, no HTML parser, no JS runtime, and no `eval`.
- **Safe POSIX Shell Quoting (`shell_quote_posix`)**:
  - When clicking a directory in CWD-tracking mode or inserting a file path (`Shift+Click` / FuzzyFinder), paths are escaped using strict POSIX single-quoting: wrap in `'...'` and replace every internal `'` with `'\''`.
  - Control characters (`\r`, `\n`, `\x00`, `\x1b`) inside filenames are rejected or stripped before writing to PTY so a filename containing a newline cannot smuggle a second shell command!
  - Directory navigation sends `cd -- '<escaped_path>'\r` (using `--` so filenames starting with `-` cannot inject `cd` flags!).
- **Terminal Escape Sequence Hardening**:
  - `alacritty_terminal` disables dangerous legacy terminal queries/writes (e.g., no unrestricted OSC 52 clipboard read, no automatic external URL launching without explicit user click + scheme allowlist `http://`/`https://` only).
- **Direct `/proc` Inspection (No Subprocess Shells)**:
  - Linux CWD tracking uses `std::fs::read_link(format!("/proc/{pid}/cwd"))`.
  - Foreground process name reads `/proc/{pid}/stat` (field 8 `tpgid`) and `/proc/{tpgid}/comm` directly in Rust.

### 3.3 Filesystem & Viewer Guardrails
- **Strict File Validation before Reading**:
  - `metadata.file_type().is_file()` (or bounded symlink resolution with loop protection) — never blocks on FIFOs, named pipes, or `/dev/*` character devices.
  - Hard configurable size caps before buffering into memory (default: **10 MB** for built-in text editor, **50 MB** for image viewer, **100 MB** for PDF reader).
  - Text editor checks for binary / invalid UTF-8 cleanly instead of corrupting files; saves atomically (`write temp in same dir` → `fsync` → `rename`) with permission preservation.
  - External open (`Ctrl+Click`) uses OS launcher (`xdg-open` invoked directly with `--` + validated path, never via shell) and prompts confirmation for executable binaries/scripts (`.sh`, `.desktop`, ELF `+x`).

### 3.4 Network Privacy & Outbound Controls (Approved Strict Offline-First Defaults)
- **Strict Offline-First `PrivacyPolicy` Defaults**:
  - `allow_ping_probe = false` (no outbound TCP probe to `1.1.1.1:80` unless user explicitly opts in).
  - `allow_external_ip_lookup = false` (no third-party IP echo requests; `Netstat` displays local interface IPv4 until user opts in).
  - `allow_update_check = false` (never phones home to GitHub unless user enables it; strictly validates `https://` release URLs).
  - `geoip_db_path = None` (only loads user-provided local `.mmdb` databases; **never automatically downloads GeoIP databases or external assets**).
- **User Transparency**: Every enabled external network capability exposes a machine-readable `NetworkActivityDescriptor` (endpoint, protocol, cadence, purpose) surfaced directly in ZERTA's Settings UI and status indicators.
- All outbound HTTPS (when opted in) uses `rustls` with standard WebPKI certificate validation and strict connect/read timeouts (5s).

### 3.5 Memory Safety, Unsafe Policy & Dependency Auditing
- **Workspace Lint Policy**: `#![forbid(unsafe_code)]` at the crate root of all ZERTA workspace crates (`core`, `ui`, `terminal`, `system_monitor`, `network_monitor`, `filesystem`, `keyboard`, `configuration`, `security`, `app`). If a platform-specific Linux ioctl/flock ever requires `unsafe`, it must use a vetted safe wrapper crate (`rustix`, `fs2`, `nix`) rather than ad-hoc `unsafe` blocks.
- **Supply Chain Hygiene**:
  - Reproducible `Cargo.lock` committed to Git.
  - Automated `cargo audit` (RustSec Advisory DB) and `cargo deny check` (license, ban, source, and advisory policy) run in CI and before every release.
- **Secure Logging & Password Mode**:
  - Structured `tracing` logging with configurable level (`RUST_LOG`), written to user-only `0600` log file (`~/.local/share/zerta/logs/`).
  - Never logs keystrokes, PTY stdin/stdout bytes, clipboard contents, or environment variable values (`AWS_*`, `*_TOKEN`, `*_KEY`, `PASSWORD`, etc.).
  - Password Mode (`Ctrl+Shift+P`) disables visual key state, keystroke SFX, and stdout SFX consistently across both physical and virtual keyboard input.
