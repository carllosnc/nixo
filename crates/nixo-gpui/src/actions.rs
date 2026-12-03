//! Handlers de ações de teclado, mouse e drag-and-drop do `NixoGpuiPlayer`.

use std::path::Path;
use std::time::Instant;

use gpui::{Context, ExternalPaths, MouseDownEvent, MouseMoveEvent, Window};
use nixo_core::{PlaybackState, PlayerCommand, VideoFit};
use tracing::info;

use crate::keybindings::{
    AudioDelayDown, AudioDelayUp, BackspaceAction, ConfirmAction, CycleAudioTrack, CycleRepeatMode,
    CycleSubtitleTrack, EscapeAction, GoHome, NextTrack, OpenFile, PrevTrack, QuitApp, SeekBack,
    SeekForward, SubDelayDown, SubDelayUp, TakeScreenshot, ToggleFullscreen, ToggleMiniPlayer,
    ToggleMute, TogglePlayPause, TogglePlaylistDrawer, ToggleSubtitles, ToggleVideoFit, VolumeDown,
    VolumeUp,
};
use crate::player::NixoGpuiPlayer;
use crate::toast::{ToastIcon, prepare_screenshot_path};

impl NixoGpuiPlayer {
    pub(crate) fn on_toggle_play_pause(
        &mut self,
        _: &TogglePlayPause,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.dispatch(PlayerCommand::TogglePlayPause, cx);
    }

    pub(crate) fn on_seek_back(&mut self, _: &SeekBack, _: &mut Window, cx: &mut Context<Self>) {
        if self.settings_open {
            self.settings_handle_left(cx);
            return;
        }
        if self.status.state == PlaybackState::Stopped {
            if self.home_state.go_back() {
                cx.notify();
            }
            return;
        }
        self.dispatch(PlayerCommand::SeekRelative(-5.0), cx);
    }

    pub(crate) fn on_seek_forward(
        &mut self,
        _: &SeekForward,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.settings_open {
            self.settings_handle_right(cx);
            return;
        }
        if self.status.state == PlaybackState::Stopped {
            self.activate_home_folder_only(cx);
            return;
        }
        self.dispatch(PlayerCommand::SeekRelative(5.0), cx);
    }

    pub(crate) fn on_volume_up(&mut self, _: &VolumeUp, _: &mut Window, cx: &mut Context<Self>) {
        if self.settings_open {
            self.settings_move_focus(-1, cx);
            return;
        }
        if self.status.state == PlaybackState::Stopped {
            self.home_state.keyboard_nav_active = true;
            self.home_state.selected_index = self.home_state.selected_index.saturating_sub(1);
            self.home_state.ensure_selected_visible(&self.media_folders);
            cx.notify();
            return;
        }
        if self.playlist_drawer_open {
            self.playlist_focused_index = self.playlist_focused_index.saturating_sub(1);
            self.ensure_playlist_focused_visible();
            cx.notify();
            return;
        }
        let next = (self.status.volume + 5.0).clamp(0.0, 100.0);
        self.dispatch(PlayerCommand::SetVolume(next), cx);
    }

    pub(crate) fn on_volume_down(
        &mut self,
        _: &VolumeDown,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.settings_open {
            self.settings_move_focus(1, cx);
            return;
        }
        if self.status.state == PlaybackState::Stopped {
            self.home_state.keyboard_nav_active = true;
            let total = self.home_state.total_items(&self.media_folders);
            if total > 0 {
                self.home_state.selected_index =
                    (self.home_state.selected_index + 1).min(total - 1);
                self.home_state.ensure_selected_visible(&self.media_folders);
                cx.notify();
            }
            return;
        }
        if self.playlist_drawer_open {
            let max_idx = self.playlist.len().saturating_sub(1);
            self.playlist_focused_index = (self.playlist_focused_index + 1).min(max_idx);
            self.ensure_playlist_focused_visible();
            cx.notify();
            return;
        }
        let next = (self.status.volume - 5.0).clamp(0.0, 100.0);
        self.dispatch(PlayerCommand::SetVolume(next), cx);
    }

    pub(crate) fn on_toggle_mute(
        &mut self,
        _: &ToggleMute,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.dispatch(PlayerCommand::ToggleMute, cx);
    }

    pub(crate) fn on_toggle_subtitles(
        &mut self,
        _: &ToggleSubtitles,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.dispatch(PlayerCommand::ToggleSubtitleVisibility, cx);
    }

    pub(crate) fn on_cycle_subtitle(
        &mut self,
        _: &CycleSubtitleTrack,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.dispatch(PlayerCommand::CycleSubtitleTrack, cx);
    }

    pub(crate) fn on_cycle_audio(
        &mut self,
        _: &CycleAudioTrack,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.dispatch(PlayerCommand::CycleAudioTrack, cx);
    }

    pub(crate) fn on_sub_delay_down(
        &mut self,
        _: &SubDelayDown,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let next = ((self.status.sub_delay - 0.1) * 10.0).round() / 10.0;
        self.dispatch(PlayerCommand::SetSubDelay(next), cx);
        self.show_toast(ToastIcon::Subtitles, format!("Legenda: {next:+.1}s"), cx);
    }

    pub(crate) fn on_sub_delay_up(
        &mut self,
        _: &SubDelayUp,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let next = ((self.status.sub_delay + 0.1) * 10.0).round() / 10.0;
        self.dispatch(PlayerCommand::SetSubDelay(next), cx);
        self.show_toast(ToastIcon::Subtitles, format!("Legenda: {next:+.1}s"), cx);
    }

    pub(crate) fn on_audio_delay_down(
        &mut self,
        _: &AudioDelayDown,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let next = ((self.status.audio_delay - 0.1) * 10.0).round() / 10.0;
        self.dispatch(PlayerCommand::SetAudioDelay(next), cx);
        self.show_toast(ToastIcon::Audio, format!("Áudio: {next:+.1}s"), cx);
    }

    pub(crate) fn on_audio_delay_up(
        &mut self,
        _: &AudioDelayUp,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let next = ((self.status.audio_delay + 0.1) * 10.0).round() / 10.0;
        self.dispatch(PlayerCommand::SetAudioDelay(next), cx);
        self.show_toast(ToastIcon::Audio, format!("Áudio: {next:+.1}s"), cx);
    }

    pub(crate) fn on_toggle_video_fit(
        &mut self,
        _: &ToggleVideoFit,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let next = match self.status.video_fit {
            VideoFit::Fit => VideoFit::Fill,
            VideoFit::Fill => VideoFit::Fit,
        };
        self.dispatch(PlayerCommand::SetVideoFit(next), cx);
    }

    pub(crate) fn on_toggle_fullscreen(
        &mut self,
        _: &ToggleFullscreen,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.is_mini_player {
            self.toggle_mini_player(window, cx);
        }
        window.toggle_fullscreen();
        self.titlebar_configured = false;
        cx.notify();
    }

    pub(crate) fn on_toggle_mini_player(
        &mut self,
        _: &ToggleMiniPlayer,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.toggle_mini_player(window, cx);
    }

    pub(crate) fn on_take_screenshot(
        &mut self,
        _: &TakeScreenshot,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.status.state == PlaybackState::Stopped {
            return;
        }
        let path = prepare_screenshot_path();
        let filename = path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .to_string();
        self.dispatch(PlayerCommand::TakeScreenshot(path.clone()), cx);
        let msg = self.t().screenshot_saved(&filename);
        self.show_toast_with_path(ToastIcon::Camera, msg, path, cx);
    }

    pub(crate) fn on_open_file(&mut self, _: &OpenFile, _: &mut Window, cx: &mut Context<Self>) {
        self.open_file_dialog(cx);
    }

    pub(crate) fn on_go_home(&mut self, _: &GoHome, window: &mut Window, cx: &mut Context<Self>) {
        self.home_state.go_root();
        self.clear_video_surface(window, cx);
        self.dispatch(PlayerCommand::Stop, cx);
    }

    pub(crate) fn on_escape(
        &mut self,
        _: &EscapeAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.settings_open {
            self.close_settings_popover(cx);
        } else if self.playlist_drawer_open {
            self.playlist_drawer_open = false;
            cx.notify();
        } else if window.is_fullscreen() {
            window.toggle_fullscreen();
            self.titlebar_configured = false;
            cx.notify();
        } else if self.is_mini_player {
            self.toggle_mini_player(window, cx);
        } else if self.status.state != PlaybackState::Stopped {
            self.clear_video_surface(window, cx);
            self.dispatch(PlayerCommand::Stop, cx);
        } else if self.home_state.go_back() {
            cx.notify();
        }
    }

    pub(crate) fn on_confirm(&mut self, _: &ConfirmAction, _: &mut Window, cx: &mut Context<Self>) {
        if self.settings_open {
            self.settings_activate_focused(cx);
            return;
        }
        if self.status.state == PlaybackState::Stopped {
            self.activate_home_selection(cx);
        } else if self.playlist_drawer_open {
            let idx = self.playlist_focused_index;
            self.play_playlist_index(idx, cx);
        }
    }

    pub(crate) fn on_backspace(
        &mut self,
        _: &BackspaceAction,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.settings_open {
            if !self.settings_go_back(cx) {
                self.close_settings_popover(cx);
            }
            return;
        }
        if self.status.state == PlaybackState::Stopped && self.home_state.go_back() {
            cx.notify();
        }
    }

    pub(crate) fn on_toggle_playlist(
        &mut self,
        _: &TogglePlaylistDrawer,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.toggle_playlist_drawer(cx);
    }

    pub(crate) fn on_cycle_repeat(
        &mut self,
        _: &CycleRepeatMode,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mode = self.playlist.cycle_repeat_mode();
        self.persist_settings();
        self.show_toast(ToastIcon::Repeat, format!("Repetir: {mode:?}"), cx);
    }

    pub(crate) fn on_next_track(&mut self, _: &NextTrack, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(path) = self.playlist.advance_next() {
            self.dispatch(PlayerCommand::LoadFile(path), cx);
        }
    }

    pub(crate) fn on_prev_track(&mut self, _: &PrevTrack, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(path) = self.playlist.advance_previous() {
            self.dispatch(PlayerCommand::LoadFile(path), cx);
        }
    }

    pub(crate) fn on_quit(&mut self, _: &QuitApp, _: &mut Window, cx: &mut Context<Self>) {
        self.record_current_playback();
        self.flush_settings();
        cx.quit();
    }

    pub(crate) fn on_external_drop(
        &mut self,
        paths: &ExternalPaths,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mut added_folders = false;
        for path in paths.paths() {
            if path.is_dir() {
                if !self.media_folders.contains(path) {
                    self.media_folders.push(path.clone());
                    self.home_state.scanner.invalidate(path);
                    added_folders = true;
                }
            } else if is_sub_ext(path) {
                if self.status.state != PlaybackState::Stopped {
                    let name = path
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .to_string();
                    let msg = self.t().subtitle_loaded(&name);
                    self.dispatch(PlayerCommand::LoadSubtitleFile(path.clone()), cx);
                    self.show_toast(ToastIcon::Subtitles, msg, cx);
                } else {
                    let msg = self.t().subtitle_open_video_first;
                    self.show_toast(ToastIcon::Subtitles, msg, cx);
                }
                break;
            } else {
                info!("Arquivo solto na janela GPUI: {}", path.display());
                self.dispatch(PlayerCommand::LoadFile(path.clone()), cx);
                break;
            }
        }
        if added_folders {
            self.persist_settings();
        }
    }

    pub(crate) fn on_mouse_move(
        &mut self,
        event: &MouseMoveEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.last_mouse_move = Instant::now();
        if self.settings_open && self.settings_kbd_active {
            self.settings_kbd_active = false;
        }
        if self.status.state == PlaybackState::Stopped && self.home_state.keyboard_nav_active {
            self.home_state.keyboard_nav_active = false;
        }
        if self.seekbar.dragging {
            self.apply_seek_at_x(event.position.x, false, cx);
        } else if self.volume_dragging {
            self.apply_volume_at_x(event.position.x, cx);
        } else {
            cx.notify();
        }
    }

    pub(crate) fn on_video_click(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.last_mouse_move = Instant::now();
        if self.settings_open {
            self.close_settings_popover(cx);
            return;
        }
        if self.playlist_drawer_open {
            self.playlist_drawer_open = false;
            cx.notify();
            return;
        }
        if self.status.state == PlaybackState::Stopped {
            return;
        }
        if event.click_count >= 2 {
            window.toggle_fullscreen();
            cx.notify();
        } else {
            self.dispatch(PlayerCommand::TogglePlayPause, cx);
        }
    }
}

fn is_sub_ext(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|ext| {
            matches!(
                ext.to_ascii_lowercase().as_str(),
                "srt" | "ass" | "ssa" | "vtt" | "sub"
            )
        })
}
