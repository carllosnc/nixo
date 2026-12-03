//! Persistência de configurações, histórico de reprodução e abertura de arquivos do `NixoGpuiPlayer`.

use std::time::{Duration, Instant};

use gpui::Context;
use nixo_core::{MediaBackend, PlayerCommand, Playlist, RepeatMode};
use nixo_shared::settings::{
    AppSettings, LibrarySettings, PlaybackSettings, SubtitleSettings, WatchHistoryEntry,
    WindowSettings,
};
use tracing::{error, info, warn};

use crate::player::NixoGpuiPlayer;

impl NixoGpuiPlayer {
    pub(crate) fn apply_settings(backend: &mut dyn MediaBackend, settings: &AppSettings) {
        fn run(backend: &mut dyn MediaBackend, cmd: PlayerCommand) {
            if let Err(err) = backend.execute(cmd) {
                warn!("Falha ao aplicar configuração salva: {err}");
            }
        }
        run(backend, PlayerCommand::SetVolume(settings.playback.volume));
        run(
            backend,
            PlayerCommand::SetSubtitleStyle(settings.subtitles.style.clone()),
        );
        let status = backend.status();
        if status.muted != settings.playback.muted {
            run(backend, PlayerCommand::ToggleMute);
        }
        if status.subtitles_visible != settings.subtitles.visible {
            run(backend, PlayerCommand::ToggleSubtitleVisibility);
        }
    }

    pub(crate) fn current_settings(&self) -> AppSettings {
        AppSettings {
            language: self.language,
            playback: PlaybackSettings {
                volume: self.status.volume,
                muted: self.status.muted,
                repeat_mode: self.playlist.repeat_mode(),
                autoplay: true,
            },
            subtitles: SubtitleSettings {
                visible: self.status.subtitles_visible,
                style: self.status.subtitle_style.clone(),
            },
            window: WindowSettings {
                always_on_top: self.always_on_top,
                aspect_ratio_fit: false,
            },
            library: LibrarySettings {
                folders: self.media_folders.clone(),
            },
            watch_history: self.watch_history.clone(),
        }
    }

    pub(crate) fn record_current_playback(&mut self) {
        if let Some(file) = &self.current_file {
            let pos = self.status.position.as_secs_f64();
            let dur = self.status.duration.as_secs_f64();
            if dur > 1.0 && pos > 0.0 {
                let entry = WatchHistoryEntry {
                    position_secs: pos,
                    duration_secs: dur,
                    last_watched_unix: std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map(|d| d.as_secs())
                        .unwrap_or(0),
                };
                self.watch_history.insert(file.clone(), entry);
                self.persist_settings();
                self.last_history_record = Instant::now();
            }
        }
    }

    pub(crate) fn persist_settings(&mut self) {
        self.settings_store.observe(self.current_settings());
    }

    pub(crate) fn flush_settings(&mut self) {
        self.settings_store.observe(self.current_settings());
        self.settings_store.flush();
    }

    pub(crate) fn handle_playback_ended(&mut self, cx: &mut Context<Self>) {
        self.record_current_playback();
        match self.playlist.repeat_mode() {
            RepeatMode::One => {
                self.dispatch(PlayerCommand::Seek(Duration::ZERO), cx);
                self.dispatch(PlayerCommand::Play, cx);
            }
            RepeatMode::All | RepeatMode::Off => {
                if let Some(next_path) = self.playlist.advance_next() {
                    self.dispatch(PlayerCommand::LoadFile(next_path), cx);
                }
            }
        }
    }

    pub(crate) fn dispatch(&mut self, cmd: PlayerCommand, cx: &mut Context<Self>) {
        let persists = matches!(
            cmd,
            PlayerCommand::SetVolume(_)
                | PlayerCommand::ToggleMute
                | PlayerCommand::SetSubtitleStyle(_)
                | PlayerCommand::ToggleSubtitleVisibility
        );

        if let PlayerCommand::LoadFile(ref path) = cmd {
            self.record_current_playback();
            self.current_file = Some(path.clone());
            self.pending_resume = self
                .watch_history
                .get(path)
                .filter(|e| e.position_secs > 5.0 && !e.is_completed())
                .map(|e| Duration::from_secs_f64(e.position_secs));
            if let Some(dir) = path.parent() {
                let repeat = self.playlist.repeat_mode();
                self.playlist = Playlist::from_folder_with_active(dir, path);
                self.playlist.set_repeat_mode(repeat);
            }
        } else if matches!(cmd, PlayerCommand::Stop) {
            self.record_current_playback();
            self.current_file = None;
            self.pending_resume = None;
        }

        match self.backend.execute(cmd) {
            Ok(()) => self.error_banner = None,
            Err(err) => {
                error!("Comando falhou: {err}");
                self.error_banner = Some(err.to_string());
            }
        }
        self.status = self.backend.status();

        if persists {
            self.persist_settings();
        }
        cx.notify();
    }

    pub(crate) fn open_file_dialog(&mut self, cx: &mut Context<Self>) {
        let title = self.t().dialog_open_video;
        let rx = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(title.into()),
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = rx.await
                && let Some(path) = paths.into_iter().next()
            {
                let _ = this.update(cx, |player, cx| {
                    info!("Abrindo arquivo selecionado: {}", path.display());
                    player.dispatch(PlayerCommand::LoadFile(path), cx);
                });
            }
        })
        .detach();
    }
}
