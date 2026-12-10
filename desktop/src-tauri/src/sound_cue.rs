//! Short system sounds that confirm a take started, ended or was thrown
//! away, the way dictation apps chime when they start and stop listening.
//!
//! Every call returns at once: the sound plays on its own thread, so a cue
//! can never hold up a key watcher, a capture start or a paste. A sound that
//! cannot be played is skipped silently.
//!
//! macOS plays the system alert sounds; Windows plays the cues of its own
//! voice typing (`Speech On.wav` and friends in `%WINDIR%\Media`). Linux has
//! no cue yet.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Cue {
    /// A talk or dictation take is listening.
    Start,
    /// A take ended and its words are on their way.
    Stop,
    /// A take was thrown away (Esc, or too short to keep).
    Cancel,
}

#[cfg(target_os = "macos")]
fn mac_sound(cue: Cue) -> &'static str {
    match cue {
        Cue::Start => "/System/Library/Sounds/Tink.aiff",
        Cue::Stop => "/System/Library/Sounds/Pop.aiff",
        Cue::Cancel => "/System/Library/Sounds/Bottle.aiff",
    }
}

#[cfg(target_os = "windows")]
fn windows_sound(cue: Cue) -> &'static str {
    match cue {
        Cue::Start => "Speech On.wav",
        Cue::Stop => "Speech Off.wav",
        Cue::Cancel => "Speech Misrecognition.wav",
    }
}

/// Plays `cue` quietly, so it confirms without startling.
pub(crate) fn play(cue: Cue) {
    #[cfg(target_os = "macos")]
    play_mac(mac_sound(cue), 0.5);
    #[cfg(target_os = "windows")]
    play_windows(windows_sound(cue));
    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    let _ = cue;
}

/// The sound a full recording makes when it stops: macOS only, at full
/// volume, as it always has been.
pub(crate) fn play_recording_stop() {
    #[cfg(target_os = "macos")]
    play_mac(mac_sound(Cue::Stop), 1.0);
}

#[cfg(target_os = "macos")]
fn play_mac(path: &'static str, volume: f32) {
    std::thread::spawn(move || {
        let _ = std::process::Command::new("/usr/bin/afplay")
            .arg("-v")
            .arg(volume.to_string())
            .arg(path)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
    });
}

#[cfg(target_os = "windows")]
fn play_windows(file: &'static str) {
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::HMODULE;
    use windows::Win32::Media::Audio::{PlaySoundW, SND_FILENAME, SND_NODEFAULT};

    std::thread::spawn(move || {
        let windir = std::env::var_os("WINDIR").unwrap_or_else(|| "C:\\Windows".into());
        let path = std::path::Path::new(&windir).join("Media").join(file);
        if !path.is_file() {
            return;
        }
        let wide: Vec<u16> = std::os::windows::ffi::OsStrExt::encode_wide(path.as_os_str())
            .chain(std::iter::once(0))
            .collect();
        // Synchronous on this thread, so `wide` outlives the playback.
        // SND_NODEFAULT: a missing file plays nothing, not the default beep.
        unsafe {
            let _ = PlaySoundW(PCWSTR(wide.as_ptr()), HMODULE::default(), SND_FILENAME | SND_NODEFAULT);
        }
    });
}
