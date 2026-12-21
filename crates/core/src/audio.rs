use serde::{Deserialize, Serialize};
use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};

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
/// `libasound2-dev`. Enabling `--features audio` in Phase 7 binds a native
/// `rodio`/`symphonia` implementation behind this exact trait.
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

    /// Constructs a silent default service backed by [`NullAudioBackend`].
    #[must_use]
    pub fn silent(config: AudioConfig) -> Self {
        Self::new(config, Box::new(NullAudioBackend))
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
        let service = AudioService::new(
            AudioConfig {
                enabled: true,
                volume: 0.5,
                disable_feedback_audio: false,
            },
            Box::new(backend),
        );

        assert!(service.trigger(AudioCue::Stdout, false, 100));
        // Within 30ms -> throttled
        assert!(!service.trigger(AudioCue::Stdout, false, 120));
        // After 30ms -> allowed
        assert!(service.trigger(AudioCue::Stdout, false, 131));
        // Password mode suppresses stdin/stdout/granted, but allows error/info
        assert!(!service.trigger(AudioCue::Stdin, true, 200));
        assert!(service.trigger(AudioCue::Error, true, 210));

        let recorded = log.lock().unwrap();
        assert_eq!(recorded.len(), 3);
        assert_eq!(recorded[0].0, AudioCue::Stdout);
        assert!((recorded[0].1 - 0.2).abs() < 1e-6);
        assert_eq!(recorded[2].0, AudioCue::Error);
        assert!((recorded[2].1 - 0.5).abs() < 1e-6);
    }

    #[test]
    fn audio_feature_is_disabled_by_default() {
        #[cfg(not(feature = "audio"))]
        assert!(!is_audio_feature_compiled());
        #[cfg(feature = "audio")]
        assert!(is_audio_feature_compiled());
    }
}
