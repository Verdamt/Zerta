use serde::{Deserialize, Serialize};
use std::fmt;
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

/// All 13 canonical UI sound effect cues matching eDEX-UI's `AudioManager`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AudioCue {
    Alarm,
    Denied,
    Error,
    Expand,
    Folder,
    Granted,
    Info,
    Keyboard,
    Panels,
    Scan,
    Stdin,
    Stdout,
    Theme,
}

impl AudioCue {
    /// All 13 cues in canonical order.
    pub const ALL: [Self; 13] = [
        Self::Alarm,
        Self::Denied,
        Self::Error,
        Self::Expand,
        Self::Folder,
        Self::Granted,
        Self::Info,
        Self::Keyboard,
        Self::Panels,
        Self::Scan,
        Self::Stdin,
        Self::Stdout,
        Self::Theme,
    ];

    /// Expected WAV asset filename under `assets/audio/`.
    #[must_use]
    pub const fn asset_filename(self) -> &'static str {
        match self {
            Self::Alarm => "alarm.wav",
            Self::Denied => "denied.wav",
            Self::Error => "error.wav",
            Self::Expand => "expand.wav",
            Self::Folder => "folder.wav",
            Self::Granted => "granted.wav",
            Self::Info => "info.wav",
            Self::Keyboard => "keyboard.wav",
            Self::Panels => "panels.wav",
            Self::Scan => "scan.wav",
            Self::Stdin => "stdin.wav",
            Self::Stdout => "stdout.wav",
            Self::Theme => "theme.wav",
        }
    }

    /// Embedded GPL-3.0 WAV audio bytes for each UI sound cue (IceWolf / eDEX-UI).
    #[must_use]
    pub const fn embedded_wav_bytes(self) -> &'static [u8] {
        match self {
            Self::Alarm => include_bytes!("../../../assets/audio/alarm.wav"),
            Self::Denied => include_bytes!("../../../assets/audio/denied.wav"),
            Self::Error => include_bytes!("../../../assets/audio/error.wav"),
            Self::Expand => include_bytes!("../../../assets/audio/expand.wav"),
            Self::Folder => include_bytes!("../../../assets/audio/folder.wav"),
            Self::Granted => include_bytes!("../../../assets/audio/granted.wav"),
            Self::Info => include_bytes!("../../../assets/audio/info.wav"),
            Self::Keyboard => include_bytes!("../../../assets/audio/keyboard.wav"),
            Self::Panels => include_bytes!("../../../assets/audio/panels.wav"),
            Self::Scan => include_bytes!("../../../assets/audio/scan.wav"),
            Self::Stdin => include_bytes!("../../../assets/audio/stdin.wav"),
            Self::Stdout => include_bytes!("../../../assets/audio/stdout.wav"),
            Self::Theme => include_bytes!("../../../assets/audio/theme.wav"),
        }
    }

    /// Returns `true` for recurring feedback cues suppressed when `disable_feedback_audio = true`.
    #[must_use]
    pub const fn is_feedback(self) -> bool {
        matches!(
            self,
            Self::Stdin | Self::Stdout | Self::Folder | Self::Granted
        )
    }

    /// Default per-cue volume multiplier matching `audiofx.class.js`.
    #[must_use]
    pub const fn default_gain(self) -> f32 {
        match self {
            Self::Stdin | Self::Stdout => 0.4,
            _ => 1.0,
        }
    }
}

/// Runtime audio settings.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AudioConfig {
    /// Master switch for UI sound effects.
    pub enabled: bool,
    /// Master volume in `0.0..=1.0`.
    pub volume: f32,
    /// Suppresses recurring feedback cues (`stdin`, `stdout`, `folder`, `granted`).
    pub disable_feedback_audio: bool,
}

impl Default for AudioConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            volume: 1.0,
            disable_feedback_audio: false,
        }
    }
}

/// Platform-independent audio output backend contract.
///
/// The default build uses [`NullAudioBackend`] so Linux builds do not require
/// `libasound2-dev`. Enabling `--features audio` activates [`RodioAudioBackend`]
/// backed by `rodio` + `symphonia` on a dedicated non-blocking mixer thread.
pub trait AudioBackend: Send + Sync + fmt::Debug {
    /// Plays a sound effect cue at the effective gain (`0.0..=1.0`).
    fn play(&self, cue: AudioCue, effective_gain: f32);

    /// Updates the master output volume (`0.0..=1.0`).
    fn set_master_volume(&self, volume: f32);

    /// Returns `true` if a hardware audio output stream is active.
    fn is_available(&self) -> bool;

    /// Human-readable backend name for diagnostics.
    fn backend_name(&self) -> &'static str;
}

/// Zero-dependency silent audio backend used when the `audio` feature is disabled
/// or when no audio hardware is present.
#[derive(Debug, Default)]
pub struct NullAudioBackend;

impl AudioBackend for NullAudioBackend {
    fn play(&self, _cue: AudioCue, _effective_gain: f32) {}

    fn set_master_volume(&self, _volume: f32) {}

    fn is_available(&self) -> bool {
        false
    }

    fn backend_name(&self) -> &'static str {
        "null (audio feature disabled)"
    }
}

/// Reports whether this binary was compiled with `--features audio`.
#[must_use]
pub const fn is_audio_feature_compiled() -> bool {
    cfg!(feature = "audio")
}

#[cfg(feature = "audio")]
mod native_audio {
    use super::*;
    use rodio::source::Source;
    use std::fs::File;
    use std::io::{BufReader, Cursor};
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{mpsc, Arc, Mutex};
    use std::thread;

    enum SfxCmd {
        Play { cue: AudioCue, gain: f32 },
        Shutdown,
    }

    /// Native polyphonic SFX backend powered by `rodio 0.23` on a dedicated worker thread.
    pub struct RodioAudioBackend {
        tx: Mutex<mpsc::Sender<SfxCmd>>,
        available: Arc<AtomicBool>,
        worker: Option<thread::JoinHandle<()>>,
    }

    impl fmt::Debug for RodioAudioBackend {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.debug_struct("RodioAudioBackend")
                .field("available", &self.available.load(Ordering::Relaxed))
                .finish()
        }
    }

    impl RodioAudioBackend {
        /// Starts the background `rodio` mixer thread; degrades gracefully to silent if no
        /// OS audio device is accessible (e.g. headless CI/container).
        #[must_use]
        pub fn try_new() -> Self {
            let (tx, rx) = mpsc::channel::<SfxCmd>();
            let available = Arc::new(AtomicBool::new(false));
            let avail_flag = Arc::clone(&available);
            let (ready_tx, ready_rx) = mpsc::sync_channel::<bool>(1);

            let worker = thread::Builder::new()
                .name("zerta-audio-sfx".to_owned())
                .spawn(move || {
                    let sink = match rodio::DeviceSinkBuilder::open_default_sink() {
                        Ok(s) => {
                            avail_flag.store(true, Ordering::Release);
                            let _ = ready_tx.send(true);
                            Some(s)
                        }
                        Err(err) => {
                            tracing::warn!(
                                error = %err,
                                "Audio device unavailable; ZERTA SFX running in silent fallback"
                            );
                            let _ = ready_tx.send(false);
                            None
                        }
                    };

                    while let Ok(cmd) = rx.recv() {
                        match cmd {
                            SfxCmd::Play { cue, gain } => {
                                if let Some(ref device_sink) = sink {
                                    let cursor = Cursor::new(cue.embedded_wav_bytes());
                                    if let Ok(decoded) = rodio::Decoder::new(cursor) {
                                        let scaled = decoded.amplify(gain.clamp(0.0, 1.0));
                                        device_sink.mixer().add(scaled);
                                    }
                                }
                            }
                            SfxCmd::Shutdown => break,
                        }
                    }
                })
                .ok();

            let _ = ready_rx.recv_timeout(Duration::from_millis(500));

            Self {
                tx: Mutex::new(tx),
                available,
                worker,
            }
        }
    }

    impl AudioBackend for RodioAudioBackend {
        fn play(&self, cue: AudioCue, effective_gain: f32) {
            if !self.available.load(Ordering::Relaxed) {
                return;
            }
            if let Ok(tx) = self.tx.lock() {
                let _ = tx.send(SfxCmd::Play {
                    cue,
                    gain: effective_gain,
                });
            }
        }

        fn set_master_volume(&self, _volume: f32) {}

        fn is_available(&self) -> bool {
            self.available.load(Ordering::Relaxed)
        }

        fn backend_name(&self) -> &'static str {
            if self.available.load(Ordering::Relaxed) {
                "rodio (native ALSA/Pulse/PipeWire)"
            } else {
                "rodio (no audio device — silent fallback)"
            }
        }
    }

    impl Drop for RodioAudioBackend {
        fn drop(&mut self) {
            if let Ok(tx) = self.tx.lock() {
                let _ = tx.send(SfxCmd::Shutdown);
            }
            if let Some(handle) = self.worker.take() {
                let _ = handle.join();
            }
        }
    }

    enum MediaCmd {
        TogglePlayPause,
        SetVolume(f32),
        ToggleMute,
        Seek(Duration),
        Stop,
    }

    /// Native in-app audio track player for the Media Player modal (`FS-13`).
    pub struct AudioMediaPlayer {
        tx: Mutex<mpsc::Sender<MediaCmd>>,
        state: Arc<Mutex<MediaPlaybackState>>,
        worker: Option<thread::JoinHandle<()>>,
    }

    impl fmt::Debug for AudioMediaPlayer {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.debug_struct("AudioMediaPlayer")
                .field("state", &self.snapshot())
                .finish()
        }
    }

    impl AudioMediaPlayer {
        /// Opens and starts decoding an audio file on a dedicated `rodio::Player` thread.
        pub fn open(path: &Path) -> Self {
            let (tx, rx) = mpsc::channel::<MediaCmd>();
            let initial = MediaPlaybackState {
                native_available: true,
                playing: false,
                muted: false,
                volume: 0.85,
                position_secs: 0.0,
                duration_secs: None,
                status_message: None,
            };
            let state = Arc::new(Mutex::new(initial));
            let state_bg = Arc::clone(&state);
            let path_buf: PathBuf = path.to_path_buf();

            let worker = thread::Builder::new()
                .name("zerta-media-player".to_owned())
                .spawn(move || {
                    let sink = match rodio::DeviceSinkBuilder::open_default_sink() {
                        Ok(s) => s,
                        Err(err) => {
                            if let Ok(mut st) = state_bg.lock() {
                                st.native_available = false;
                                st.status_message = Some(format!("Audio device error: {err}"));
                            }
                            return;
                        }
                    };

                    let file = match File::open(&path_buf) {
                        Ok(f) => f,
                        Err(err) => {
                            if let Ok(mut st) = state_bg.lock() {
                                st.status_message = Some(format!("Failed to open audio: {err}"));
                            }
                            return;
                        }
                    };

                    let decoder = match rodio::Decoder::try_from(BufReader::new(file)) {
                        Ok(d) => d,
                        Err(err) => {
                            if let Ok(mut st) = state_bg.lock() {
                                st.status_message =
                                    Some(format!("Unsupported audio format: {err}"));
                            }
                            return;
                        }
                    };

                    let total_dur = decoder.total_duration().map(|d| d.as_secs_f64());
                    let player = rodio::Player::connect_new(sink.mixer());
                    let mut vol = 0.85_f32;
                    let mut muted = false;
                    player.set_volume(vol);
                    player.append(decoder);
                    player.play();

                    if let Ok(mut st) = state_bg.lock() {
                        st.playing = true;
                        st.duration_secs = total_dur;
                    }

                    loop {
                        match rx.recv_timeout(Duration::from_millis(80)) {
                            Ok(MediaCmd::TogglePlayPause) => {
                                if player.is_paused() {
                                    player.play();
                                } else {
                                    player.pause();
                                }
                            }
                            Ok(MediaCmd::SetVolume(v)) => {
                                vol = v.clamp(0.0, 1.0);
                                muted = vol <= 0.001;
                                player.set_volume(if muted { 0.0 } else { vol });
                            }
                            Ok(MediaCmd::ToggleMute) => {
                                muted = !muted;
                                player.set_volume(if muted { 0.0 } else { vol });
                            }
                            Ok(MediaCmd::Seek(target)) => {
                                let _ = player.try_seek(target);
                            }
                            Ok(MediaCmd::Stop) => {
                                player.stop();
                                break;
                            }
                            Err(mpsc::RecvTimeoutError::Timeout) => {}
                            Err(mpsc::RecvTimeoutError::Disconnected) => {
                                player.stop();
                                break;
                            }
                        }

                        if let Ok(mut st) = state_bg.lock() {
                            st.playing = !player.is_paused() && !player.empty();
                            st.muted = muted;
                            st.volume = vol;
                            st.position_secs = player.get_pos().as_secs_f64();
                        }
                    }
                })
                .ok();

            Self {
                tx: Mutex::new(tx),
                state,
                worker,
            }
        }

        /// Returns a non-blocking snapshot of current playback position, duration, and volume.
        #[must_use]
        pub fn snapshot(&self) -> MediaPlaybackState {
            self.state.lock().map(|g| g.clone()).unwrap_or_default()
        }

        pub fn toggle_play_pause(&self) {
            if let Ok(tx) = self.tx.lock() {
                let _ = tx.send(MediaCmd::TogglePlayPause);
            }
        }

        pub fn set_volume(&self, volume: f32) {
            if let Ok(tx) = self.tx.lock() {
                let _ = tx.send(MediaCmd::SetVolume(volume));
            }
        }

        pub fn toggle_mute(&self) {
            if let Ok(tx) = self.tx.lock() {
                let _ = tx.send(MediaCmd::ToggleMute);
            }
        }

        pub fn seek(&self, target: Duration) {
            if let Ok(tx) = self.tx.lock() {
                let _ = tx.send(MediaCmd::Seek(target));
            }
        }

        pub fn stop(&mut self) {
            if let Ok(tx) = self.tx.lock() {
                let _ = tx.send(MediaCmd::Stop);
            }
            if let Some(handle) = self.worker.take() {
                let _ = handle.join();
            }
        }
    }

    impl Drop for AudioMediaPlayer {
        fn drop(&mut self) {
            self.stop();
        }
    }
}

#[cfg(feature = "audio")]
pub use native_audio::{AudioMediaPlayer, RodioAudioBackend};

/// Non-blocking snapshot of in-app audio playback progress for the Media Player modal (`FS-13`).
#[derive(Debug, Clone, Default)]
pub struct MediaPlaybackState {
    pub native_available: bool,
    pub playing: bool,
    pub muted: bool,
    pub volume: f32,
    pub position_secs: f64,
    pub duration_secs: Option<f64>,
    pub status_message: Option<String>,
}

/// Stub in-app audio player compiled when `--features audio` is disabled.
#[cfg(not(feature = "audio"))]
#[derive(Debug)]
pub struct AudioMediaPlayer {
    volume: f32,
    muted: bool,
}

#[cfg(not(feature = "audio"))]
impl AudioMediaPlayer {
    #[must_use]
    pub fn open(_path: &Path) -> Self {
        Self {
            volume: 0.85,
            muted: false,
        }
    }

    #[must_use]
    pub fn snapshot(&self) -> MediaPlaybackState {
        MediaPlaybackState {
            native_available: false,
            playing: false,
            muted: self.muted,
            volume: self.volume,
            position_secs: 0.0,
            duration_secs: None,
            status_message: Some(
                "Native audio disabled in default build (compile with `--features audio` or open externally)."
                    .to_owned(),
            ),
        }
    }

    pub fn toggle_play_pause(&self) {}

    pub fn set_volume(&self, _volume: f32) {}

    pub fn toggle_mute(&self) {}

    pub fn seek(&self, _target: Duration) {}

    pub fn stop(&mut self) {}
}

/// Coordinates sound effect playback policy (master mute, feedback toggle,
/// password mode suppression, and 30ms stdout rate-limiting).
#[derive(Debug)]
pub struct AudioService {
    config: AudioConfig,
    backend: Box<dyn AudioBackend>,
    last_stdout_ms: AtomicU64,
}

impl AudioService {
    /// Minimum interval in milliseconds between consecutive `Stdout` cues (matches `terminal.class.js:189`).
    pub const STDOUT_THROTTLE_MS: u64 = 30;

    /// Constructs a new `AudioService` with the given config and backend.
    #[must_use]
    pub fn new(config: AudioConfig, backend: Box<dyn AudioBackend>) -> Self {
        let vol = config.volume.clamp(0.0, 1.0);
        backend.set_master_volume(if config.enabled { vol } else { 0.0 });
        Self {
            config: AudioConfig {
                volume: vol,
                ..config
            },
            backend,
            last_stdout_ms: AtomicU64::new(0),
        }
    }

    /// Constructs the best audio backend compiled into this binary (`RodioAudioBackend` under
    /// `--features audio`, or `NullAudioBackend` by default).
    #[must_use]
    pub fn default_for_build(config: AudioConfig) -> Self {
        #[cfg(feature = "audio")]
        {
            Self::new(config, Box::new(RodioAudioBackend::try_new()))
        }
        #[cfg(not(feature = "audio"))]
        {
            Self::silent(config)
        }
    }

    /// Constructs a silent default service backed by [`NullAudioBackend`].
    #[must_use]
    pub fn silent(config: AudioConfig) -> Self {
        Self::new(config, Box::new(NullAudioBackend))
    }

    /// Updates audio configuration live (e.g. from Settings modal).
    pub fn update_config(&mut self, config: AudioConfig) {
        let vol = config.volume.clamp(0.0, 1.0);
        self.config = AudioConfig {
            volume: vol,
            ..config
        };
        self.backend
            .set_master_volume(if self.config.enabled { vol } else { 0.0 });
    }

    /// Current audio configuration.
    #[must_use]
    pub const fn config(&self) -> &AudioConfig {
        &self.config
    }

    /// Active audio backend name.
    #[must_use]
    pub fn backend_name(&self) -> &'static str {
        self.backend.backend_name()
    }

    /// Returns `true` if the active audio backend has a live hardware output stream.
    #[must_use]
    pub fn is_hardware_available(&self) -> bool {
        self.backend.is_available()
    }

    /// Plays `cue` if permitted by config, password mode, and throttle state.
    ///
    /// Returns `true` if dispatched to the backend, `false` if suppressed.
    pub fn trigger(&self, cue: AudioCue, password_mode: bool, now_ms: u64) -> bool {
        if !self.config.enabled || self.config.volume <= 0.0 {
            return false;
        }
        if self.config.disable_feedback_audio && cue.is_feedback() {
            return false;
        }
        if password_mode && matches!(cue, AudioCue::Stdin | AudioCue::Stdout | AudioCue::Granted) {
            return false;
        }
        if cue == AudioCue::Stdout {
            let prev = self.last_stdout_ms.load(Ordering::Relaxed);
            if prev > 0 && now_ms.saturating_sub(prev) <= Self::STDOUT_THROTTLE_MS {
                return false;
            }
            self.last_stdout_ms.store(now_ms, Ordering::Relaxed);
        }

        let gain = (cue.default_gain() * self.config.volume).clamp(0.0, 1.0);
        self.backend.play(cue, gain);
        true
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    #[derive(Debug, Default)]
    struct RecordingBackend {
        events: Arc<Mutex<Vec<(AudioCue, f32)>>>,
    }

    impl AudioBackend for RecordingBackend {
        fn play(&self, cue: AudioCue, effective_gain: f32) {
            self.events.lock().unwrap().push((cue, effective_gain));
        }

        fn set_master_volume(&self, _volume: f32) {}

        fn is_available(&self) -> bool {
            true
        }

        fn backend_name(&self) -> &'static str {
            "recording-test"
        }
    }

    #[test]
    fn enforces_password_mode_feedback_and_stdout_throttle() {
        let log = Arc::new(Mutex::new(Vec::new()));
        let backend = RecordingBackend {
            events: Arc::clone(&log),
        };
        let svc = AudioService::new(AudioConfig::default(), Box::new(backend));

        // Normal stdin cue plays at 0.4 gain
        assert!(svc.trigger(AudioCue::Stdin, false, 100));
        // Password mode suppresses stdin/stdout/granted
        assert!(!svc.trigger(AudioCue::Stdin, true, 110));
        assert!(!svc.trigger(AudioCue::Stdout, true, 120));
        assert!(!svc.trigger(AudioCue::Granted, true, 130));
        // Non-feedback cue still plays in password mode
        assert!(svc.trigger(AudioCue::Alarm, true, 140));

        // Stdout 30ms throttle
        assert!(svc.trigger(AudioCue::Stdout, false, 200));
        assert!(!svc.trigger(AudioCue::Stdout, false, 220));
        assert!(svc.trigger(AudioCue::Stdout, false, 231));

        let events = log.lock().unwrap();
        assert_eq!(events.len(), 4);
        assert_eq!(events[0].0, AudioCue::Stdin);
        assert!((events[0].1 - 0.4).abs() < 1e-6);
        assert_eq!(events[1].0, AudioCue::Alarm);
        assert_eq!(events[2].0, AudioCue::Stdout);
        assert_eq!(events[3].0, AudioCue::Stdout);
    }

    #[test]
    fn audio_feature_flag_and_embedded_wav_assets_are_valid() {
        assert_eq!(is_audio_feature_compiled(), cfg!(feature = "audio"));
        for cue in AudioCue::ALL {
            let bytes = cue.embedded_wav_bytes();
            assert!(bytes.len() > 44, "WAV too small for {cue:?}");
            assert_eq!(&bytes[..4], b"RIFF", "Invalid RIFF header for {cue:?}");
        }
        let silent = AudioService::silent(AudioConfig::default());
        assert_eq!(silent.backend_name(), "null (audio feature disabled)");
    }
}
