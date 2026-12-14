//! Bounded SD-card catalog for the PCM WAV music player.

use std::{fs, path::Path};

use anyhow::{Context, Result};

use crate::buttons::ButtonEvent;

pub const MUSIC_ROOT: &str = "/sdcard/RUSTMIX/MUSIC";
pub const MAX_MUSIC_TRACKS: usize = 128;
pub const MUSIC_VISIBLE_ROWS: usize = 6;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MusicTrack {
    pub file_name: String,
    pub size_bytes: u64,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum MusicUiRequest {
    StartPlayback(String),
    StopPlayback,
}

#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct MusicUiState {
    pub tracks: Vec<MusicTrack>,
    pub selected: usize,
    pub playing_file: Option<String>,
    pub played_pcm_bytes: u32,
    pub total_pcm_bytes: u32,
    pub error: Option<String>,
    request: Option<MusicUiRequest>,
}

impl MusicUiState {
    /// Create the music directory when needed, then refresh its bounded catalog.
    pub fn refresh_catalog(&mut self) {
        let root = Path::new(MUSIC_ROOT);
        if let Err(error) = fs::create_dir_all(root) {
            self.error = Some(format!("音乐目录不可用：{error}"));
            self.tracks.clear();
            self.selected = 0;
            return;
        }
        if let Err(error) = self.refresh_catalog_from(root) {
            self.error = Some(format!("音乐目录扫描失败：{error:#}"));
            self.tracks.clear();
            self.selected = 0;
        }
    }

    pub fn refresh_catalog_from(&mut self, root: &Path) -> Result<()> {
        let mut tracks = Vec::new();
        for entry in fs::read_dir(root)
            .with_context(|| format!("scan music directory {}", root.display()))?
            .take(MAX_MUSIC_TRACKS)
        {
            let entry = entry?;
            let file_type = entry.file_type()?;
            if file_type.is_symlink() || !file_type.is_file() {
                continue;
            }
            let path = entry.path();
            if !path
                .extension()
                .is_some_and(|extension| extension.eq_ignore_ascii_case("wav"))
            {
                continue;
            }
            let file_name = entry.file_name().to_string_lossy().into_owned();
            if !safe_music_name(&file_name) {
                continue;
            }
            tracks.push(MusicTrack {
                file_name,
                size_bytes: entry.metadata()?.len(),
            });
        }
        tracks.sort_by_key(|track| track.file_name.to_ascii_lowercase());
        self.tracks = tracks;
        self.selected = self.selected.min(self.tracks.len().saturating_sub(1));
        self.error = None;
        Ok(())
    }

    pub fn apply_button(&mut self, event: ButtonEvent) {
        match event {
            ButtonEvent::Up if !self.tracks.is_empty() => {
                self.selected = self
                    .selected
                    .checked_sub(1)
                    .unwrap_or(self.tracks.len() - 1);
            }
            ButtonEvent::Down if !self.tracks.is_empty() => {
                self.selected = (self.selected + 1) % self.tracks.len();
            }
            ButtonEvent::Select => {
                if let Some(track) = self.tracks.get(self.selected) {
                    self.request =
                        Some(if self.playing_file.as_deref() == Some(&track.file_name) {
                            MusicUiRequest::StopPlayback
                        } else {
                            MusicUiRequest::StartPlayback(track.file_name.clone())
                        });
                }
            }
            _ => {}
        }
    }

    #[must_use]
    pub fn take_request(&mut self) -> Option<MusicUiRequest> {
        self.request.take()
    }

    pub fn begin_playback(&mut self, file_name: String, total_pcm_bytes: u32) {
        self.playing_file = Some(file_name);
        self.played_pcm_bytes = 0;
        self.total_pcm_bytes = total_pcm_bytes;
        self.error = None;
    }

    pub fn update_playback_progress(&mut self, played_pcm_bytes: u32, total_pcm_bytes: u32) {
        self.played_pcm_bytes = played_pcm_bytes.min(total_pcm_bytes);
        self.total_pcm_bytes = total_pcm_bytes;
    }

    pub fn stop_playback(&mut self) {
        self.playing_file = None;
        self.played_pcm_bytes = 0;
        self.total_pcm_bytes = 0;
    }

    pub fn fail(&mut self, error: impl Into<String>) {
        self.stop_playback();
        self.error = Some(error.into());
    }

    #[must_use]
    pub fn visible_range(&self) -> std::ops::Range<usize> {
        let start = (self.selected / MUSIC_VISIBLE_ROWS) * MUSIC_VISIBLE_ROWS;
        start..(start + MUSIC_VISIBLE_ROWS).min(self.tracks.len())
    }

    #[must_use]
    pub fn progress_percent(&self) -> u8 {
        if self.total_pcm_bytes == 0 {
            return 0;
        }
        ((u64::from(self.played_pcm_bytes) * 100) / u64::from(self.total_pcm_bytes)) as u8
    }
}

#[must_use]
pub fn safe_music_name(file_name: &str) -> bool {
    !file_name.is_empty()
        && file_name != "."
        && file_name != ".."
        && !file_name.contains('/')
        && !file_name.contains('\\')
        && file_name
            .rsplit_once('.')
            .is_some_and(|(_, extension)| extension.eq_ignore_ascii_case("wav"))
}

#[cfg(test)]
mod tests {
    use std::{
        fs,
        time::{SystemTime, UNIX_EPOCH},
    };

    use super::{safe_music_name, MusicUiState, MUSIC_VISIBLE_ROWS};
    use crate::{buttons::ButtonEvent, music::MusicUiRequest};

    fn unique_temp_dir() -> std::path::PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("moonlight-music-{nonce}"));
        fs::create_dir_all(&path).unwrap();
        path
    }

    #[test]
    fn catalog_lists_only_safe_wav_files_and_wraps_selection() {
        let root = unique_temp_dir();
        fs::write(root.join("b.WAV"), [0_u8; 10]).unwrap();
        fs::write(root.join("a.wav"), [0_u8; 20]).unwrap();
        fs::write(root.join("note.txt"), b"ignore").unwrap();
        let mut state = MusicUiState::default();
        state.refresh_catalog_from(&root).unwrap();
        assert_eq!(state.tracks.len(), 2);
        assert_eq!(state.tracks[0].file_name, "a.wav");
        assert_eq!(state.tracks[0].size_bytes, 20);
        state.apply_button(ButtonEvent::Up);
        assert_eq!(state.selected, 1);
        state.apply_button(ButtonEvent::Select);
        assert_eq!(
            state.take_request(),
            Some(MusicUiRequest::StartPlayback("b.WAV".into()))
        );
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn names_reject_path_traversal_and_non_wav_extensions() {
        assert!(safe_music_name("voice 1.wav"));
        assert!(!safe_music_name("../voice.wav"));
        assert!(!safe_music_name("music.mp3"));
    }

    #[test]
    fn catalog_pages_are_bounded_to_the_visible_rows() {
        let state = MusicUiState {
            tracks: (0..MUSIC_VISIBLE_ROWS + 2)
                .map(|index| super::MusicTrack {
                    file_name: format!("{index}.wav"),
                    size_bytes: 0,
                })
                .collect(),
            selected: MUSIC_VISIBLE_ROWS,
            ..MusicUiState::default()
        };
        assert_eq!(
            state.visible_range(),
            MUSIC_VISIBLE_ROWS..MUSIC_VISIBLE_ROWS + 2
        );
    }
}
