//! Máquina de navegação por teclado e transições horizontais do popover de configurações.

use std::time::Instant;

use gpui::Context;
use nixo_core::{
    PlayerCommand, SubtitleBackgroundStyle, SubtitleBorderStyle, SubtitleShadowStyle,
    SubtitleStyle, VideoAspect, VideoEqualizer, VideoFit,
};
use nixo_shared::i18n::Language;

use super::track_picker::TRACK_INLINE_THRESHOLD;
use super::{SPEED_CHOICES, SettingsTab};
use crate::player::NixoGpuiPlayer;

impl NixoGpuiPlayer {
    pub(crate) fn navigate_settings_tab(
        &mut self,
        target: SettingsTab,
        forward: bool,
        cx: &mut Context<Self>,
    ) {
        if forward {
            self.settings_focus_stack.push(self.settings_focus);
            self.settings_focus = 0;
            self.settings_nav_dir = 1.0;
        } else {
            self.settings_focus = self.settings_focus_stack.pop().unwrap_or(0);
            self.settings_nav_dir = -1.0;
        }
        self.settings_tab = target;
        self.settings_nav_at = Instant::now();
        cx.notify();
    }

    pub(crate) fn settings_go_back(&mut self, cx: &mut Context<Self>) -> bool {
        let parent = match self.settings_tab {
            SettingsTab::Main => return false,
            SettingsTab::AudioTracks => SettingsTab::Audio,
            SettingsTab::SubtitleTracks => SettingsTab::Subtitles,
            SettingsTab::Video
            | SettingsTab::VideoEqualizer
            | SettingsTab::Speed
            | SettingsTab::Audio
            | SettingsTab::Subtitles
            | SettingsTab::SubtitleStyle
            | SettingsTab::Language => SettingsTab::Main,
        };
        self.navigate_settings_tab(parent, false, cx);
        true
    }

    pub(crate) fn settings_is_focused(&self, index: usize) -> bool {
        self.settings_kbd_active && self.settings_focus == index
    }

    pub(crate) fn settings_item_count(&self) -> usize {
        match self.settings_tab {
            SettingsTab::Main => 7,
            SettingsTab::Video => VideoFit::ALL.len() + VideoAspect::ALL.len(),
            SettingsTab::VideoEqualizer => 5,
            SettingsTab::Speed => SPEED_CHOICES.len(),
            SettingsTab::Audio => {
                let len = self.status.audio_tracks.len();
                if len == 0 {
                    0
                } else if len > TRACK_INLINE_THRESHOLD {
                    2
                } else {
                    len + 2
                }
            }
            SettingsTab::AudioTracks => self.status.audio_tracks.len() + 1,
            SettingsTab::Subtitles => {
                let len = self.status.subtitle_tracks.len();
                if len > TRACK_INLINE_THRESHOLD {
                    3
                } else {
                    len + 3
                }
            }
            SettingsTab::SubtitleTracks => self.status.subtitle_tracks.len() + 1,
            SettingsTab::SubtitleStyle => 8,
            SettingsTab::Language => Language::ALL.len(),
        }
    }

    pub(crate) fn settings_move_focus(&mut self, delta: isize, cx: &mut Context<Self>) {
        let count = self.settings_item_count();
        if count == 0 {
            return;
        }
        if !self.settings_kbd_active {
            self.settings_kbd_active = true;
            self.settings_focus = self.settings_focus.min(count - 1);
        } else {
            let next = (self.settings_focus as isize + delta).rem_euclid(count as isize) as usize;
            self.settings_focus = next;
        }
        if matches!(
            self.settings_tab,
            SettingsTab::AudioTracks | SettingsTab::SubtitleTracks
        ) {
            self.track_picker_scroll_handle
                .scroll_to_item(self.settings_focus);
        }
        cx.notify();
    }

    pub(crate) fn settings_handle_right(&mut self, cx: &mut Context<Self>) {
        self.settings_kbd_active = true;
        if self.settings_adjust_stepper(1, cx) {
            return;
        }
        match self.settings_tab {
            SettingsTab::Main => self.settings_activate_focused(cx),
            SettingsTab::Audio
                if self.status.audio_tracks.len() > TRACK_INLINE_THRESHOLD
                    && self.settings_focus == 0 =>
            {
                self.navigate_settings_tab(SettingsTab::AudioTracks, true, cx);
            }
            SettingsTab::Subtitles
                if self.status.subtitle_tracks.len() > TRACK_INLINE_THRESHOLD
                    && self.settings_focus == 0 =>
            {
                self.navigate_settings_tab(SettingsTab::SubtitleTracks, true, cx);
            }
            _ => {}
        }
    }

    pub(crate) fn settings_handle_left(&mut self, cx: &mut Context<Self>) {
        self.settings_kbd_active = true;
        if self.settings_adjust_stepper(-1, cx) {
            return;
        }
        self.settings_go_back(cx);
    }

    fn settings_adjust_stepper(&mut self, dir: i32, cx: &mut Context<Self>) -> bool {
        match self.settings_tab {
            SettingsTab::VideoEqualizer if self.settings_focus < 4 => {
                let mut next = self.status.video_equalizer;
                let step = dir * 5;
                match self.settings_focus {
                    0 => next.brightness = (next.brightness + step).clamp(-100, 100),
                    1 => next.contrast = (next.contrast + step).clamp(-100, 100),
                    2 => next.saturation = (next.saturation + step).clamp(-100, 100),
                    _ => next.gamma = (next.gamma + step).clamp(-100, 100),
                }
                self.dispatch(PlayerCommand::SetVideoEqualizer(next), cx);
                true
            }
            SettingsTab::Audio if !self.status.audio_tracks.is_empty() => {
                let sync_idx = if self.status.audio_tracks.len() > TRACK_INLINE_THRESHOLD {
                    1
                } else {
                    self.status.audio_tracks.len() + 1
                };
                if self.settings_focus == sync_idx {
                    let next = ((self.status.audio_delay + dir as f64 * 0.1) * 10.0).round() / 10.0;
                    self.dispatch(PlayerCommand::SetAudioDelay(next), cx);
                    true
                } else {
                    false
                }
            }
            SettingsTab::Subtitles => {
                let sync_idx = if self.status.subtitle_tracks.len() > TRACK_INLINE_THRESHOLD {
                    1
                } else {
                    self.status.subtitle_tracks.len() + 1
                };
                if self.settings_focus == sync_idx {
                    let next = ((self.status.sub_delay + dir as f64 * 0.1) * 10.0).round() / 10.0;
                    self.dispatch(PlayerCommand::SetSubDelay(next), cx);
                    true
                } else {
                    false
                }
            }
            SettingsTab::SubtitleStyle if self.settings_focus == 0 => {
                let mut next = self.status.subtitle_style.clone();
                if dir > 0 {
                    next.scale_percent = (next.scale_percent + 10).min(300);
                } else {
                    next.scale_percent = next.scale_percent.saturating_sub(10).max(50);
                }
                self.dispatch(PlayerCommand::SetSubtitleStyle(next), cx);
                true
            }
            SettingsTab::SubtitleStyle if self.settings_focus == 1 => {
                let mut next = self.status.subtitle_style.clone();
                if dir > 0 {
                    next.bottom_offset_percent = (next.bottom_offset_percent + 2).min(30);
                } else {
                    next.bottom_offset_percent = next.bottom_offset_percent.saturating_sub(2);
                }
                self.dispatch(PlayerCommand::SetSubtitleStyle(next), cx);
                true
            }
            _ => false,
        }
    }

    pub(crate) fn settings_activate_focused(&mut self, cx: &mut Context<Self>) {
        self.settings_kbd_active = true;
        let idx = self.settings_focus;
        match self.settings_tab {
            SettingsTab::Main => {
                let target = match idx {
                    0 => SettingsTab::Video,
                    1 => SettingsTab::VideoEqualizer,
                    2 => SettingsTab::Speed,
                    3 => SettingsTab::Audio,
                    4 => SettingsTab::Subtitles,
                    5 => SettingsTab::SubtitleStyle,
                    _ => SettingsTab::Language,
                };
                self.navigate_settings_tab(target, true, cx);
            }
            SettingsTab::Video => {
                if idx < VideoFit::ALL.len() {
                    self.select_video_fit(VideoFit::ALL[idx], cx);
                } else if let Some(&aspect) = VideoAspect::ALL.get(idx - VideoFit::ALL.len()) {
                    self.select_aspect_ratio(aspect, cx);
                }
            }
            SettingsTab::VideoEqualizer => {
                if idx == 4 {
                    self.dispatch(
                        PlayerCommand::SetVideoEqualizer(VideoEqualizer::default()),
                        cx,
                    );
                }
            }
            SettingsTab::Speed => {
                if let Some(&speed) = SPEED_CHOICES.get(idx) {
                    self.select_speed(speed, cx);
                }
            }
            SettingsTab::Audio => {
                let len = self.status.audio_tracks.len();
                if len > TRACK_INLINE_THRESHOLD {
                    match idx {
                        0 => self.navigate_settings_tab(SettingsTab::AudioTracks, true, cx),
                        1 => self.dispatch(PlayerCommand::SetAudioDelay(0.0), cx),
                        _ => {}
                    }
                } else if idx < len {
                    let id = self.status.audio_tracks[idx].id;
                    self.select_audio_track(Some(id), cx);
                } else if idx == len && len > 0 {
                    self.select_audio_track(None, cx);
                } else if idx == len + 1 {
                    self.dispatch(PlayerCommand::SetAudioDelay(0.0), cx);
                }
            }
            SettingsTab::AudioTracks => {
                if idx == 0 {
                    self.select_audio_track(None, cx);
                } else if let Some(track) = self.status.audio_tracks.get(idx - 1) {
                    self.select_audio_track(Some(track.id), cx);
                }
            }
            SettingsTab::Subtitles => {
                let len = self.status.subtitle_tracks.len();
                if len > TRACK_INLINE_THRESHOLD {
                    match idx {
                        0 => self.navigate_settings_tab(SettingsTab::SubtitleTracks, true, cx),
                        1 => self.dispatch(PlayerCommand::SetSubDelay(0.0), cx),
                        2 => self.open_subtitle_dialog(cx),
                        _ => {}
                    }
                } else if idx == 0 {
                    self.select_subtitle_track(None, cx);
                } else if idx <= len {
                    let id = self.status.subtitle_tracks[idx - 1].id;
                    self.select_subtitle_track(Some(id), cx);
                } else if idx == len + 1 {
                    self.dispatch(PlayerCommand::SetSubDelay(0.0), cx);
                } else if idx == len + 2 {
                    self.open_subtitle_dialog(cx);
                }
            }
            SettingsTab::SubtitleTracks => {
                if idx == 0 {
                    self.select_subtitle_track(None, cx);
                } else if let Some(track) = self.status.subtitle_tracks.get(idx - 1) {
                    self.select_subtitle_track(Some(track.id), cx);
                }
            }
            SettingsTab::SubtitleStyle => self.activate_subtitle_style_row(idx, cx),
            SettingsTab::Language => {
                if let Some(&lang) = Language::ALL.get(idx) {
                    self.select_language(lang, cx);
                }
            }
        }
    }

    fn activate_subtitle_style_row(&mut self, idx: usize, cx: &mut Context<Self>) {
        let mut next = self.status.subtitle_style.clone();
        match idx {
            0 => next.scale_percent = 100,
            1 => next.bottom_offset_percent = 8,
            2 => {
                let pos = SubtitleStyle::FONT_CHOICES
                    .iter()
                    .position(|f| *f == next.font_family)
                    .unwrap_or(0);
                next.font_family = SubtitleStyle::FONT_CHOICES
                    [(pos + 1) % SubtitleStyle::FONT_CHOICES.len()]
                .to_string();
            }
            3 => next.bold = !next.bold,
            4 => {
                let pos = SubtitleBorderStyle::ALL
                    .iter()
                    .position(|b| *b == next.border)
                    .unwrap_or(0);
                next.border = SubtitleBorderStyle::ALL[(pos + 1) % SubtitleBorderStyle::ALL.len()];
            }
            5 => {
                let pos = SubtitleShadowStyle::ALL
                    .iter()
                    .position(|s| *s == next.shadow)
                    .unwrap_or(0);
                next.shadow = SubtitleShadowStyle::ALL[(pos + 1) % SubtitleShadowStyle::ALL.len()];
            }
            6 => {
                let pos = SubtitleBackgroundStyle::ALL
                    .iter()
                    .position(|b| *b == next.background)
                    .unwrap_or(0);
                next.background =
                    SubtitleBackgroundStyle::ALL[(pos + 1) % SubtitleBackgroundStyle::ALL.len()];
            }
            7 => next.override_ass = !next.override_ass,
            _ => return,
        }
        self.dispatch(PlayerCommand::SetSubtitleStyle(next), cx);
    }
}
