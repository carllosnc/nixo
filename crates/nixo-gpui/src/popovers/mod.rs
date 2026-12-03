//! Menu flutuante de configurações (popover da engrenagem) do Nixo GPUI.

mod components;
mod media;
mod navigation;
mod subtitles;
mod track_picker;
mod video;

use std::time::Instant;

use gpui::{
    Context, FontWeight, InteractiveElement, IntoElement, MouseButton, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, px, rgb,
};
use nixo_core::{SubtitleStyle, TrackInfo, VideoAspect, VideoFit};

use self::components::{
    DIVIDER_HEX, MenuRowProps, POPOVER_BG, POPOVER_BORDER, ROW_HOVER_BG, keycap, menu_divider,
    menu_row, root_header,
};
use crate::assets;
use crate::player::NixoGpuiPlayer;
use crate::theme;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SettingsTab {
    #[default]
    Main,
    Video,
    VideoEqualizer,
    Speed,
    Audio,
    AudioTracks,
    Subtitles,
    SubtitleTracks,
    SubtitleStyle,
    Language,
}

pub(super) const SPEED_CHOICES: [f32; 8] = [0.25, 0.5, 0.75, 1.0, 1.25, 1.5, 1.75, 2.0];

pub(super) fn is_normal_speed(speed: f32) -> bool {
    (speed - 1.0).abs() < 0.01
}

/// Extrai código curto de idioma (ex.: `"JA"`, `"EN"`) e rótulo compacto (`"Track 1"`) para badges.
fn split_track_summary(track: &TrackInfo, prefix: &str) -> (Option<SharedString>, SharedString) {
    let lang_badge = track
        .lang
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("und"))
        .map(|code| {
            let short: String = code.chars().take(2).collect::<String>().to_uppercase();
            SharedString::from(short)
        });
    let label = format!("{prefix} {}", track.id);
    (lang_badge, SharedString::from(label))
}

impl NixoGpuiPlayer {
    pub(crate) fn toggle_settings_popover(&mut self, cx: &mut Context<Self>) {
        if self.settings_open {
            self.close_settings_popover(cx);
        } else {
            self.settings_open = true;
            self.settings_tab = SettingsTab::Main;
            self.settings_opened_at = Instant::now();
            self.settings_nav_at = Instant::now();
            self.settings_nav_dir = 0.0;
            self.settings_focus = 0;
            self.settings_focus_stack.clear();
            self.settings_kbd_active = false;
            self.playlist_drawer_open = false;
            cx.notify();
        }
    }

    pub(crate) fn close_settings_popover(&mut self, cx: &mut Context<Self>) {
        if self.settings_open {
            self.settings_open = false;
            self.settings_tab = SettingsTab::Main;
            self.settings_focus = 0;
            self.settings_focus_stack.clear();
            self.settings_kbd_active = false;
            cx.notify();
        }
    }

    pub(crate) fn render_settings_popover(
        &self,
        layout: &crate::responsive::OsdLayout,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let open_p = (self.settings_opened_at.elapsed().as_secs_f32() / 0.15).clamp(0.0, 1.0);
        let open_ease = 1.0 - (1.0 - open_p).powi(3);
        let target_bottom = layout.settings_popover_bottom();
        let bottom_y = target_bottom - (1.0 - open_ease) * 10.0;
        let max_h = (layout.viewport_h - target_bottom - 24.0).clamp(240.0, 500.0);

        let nav_p = (self.settings_nav_at.elapsed().as_secs_f32() / 0.14).clamp(0.0, 1.0);
        let nav_ease = 1.0 - (1.0 - nav_p).powi(3);
        let slide_x = self.settings_nav_dir * (1.0 - nav_ease) * 18.0;

        div()
            .id("nixo-settings-popover")
            .absolute()
            .right(px(layout.settings_popover_right()))
            .bottom(px(bottom_y))
            .w(px(layout.settings_popover_width()))
            .max_h(px(max_h))
            .overflow_hidden()
            .opacity(open_ease)
            .flex()
            .flex_col()
            .px(px(10.0))
            .py(px(10.0))
            .rounded(px(16.0))
            .bg(rgb(POPOVER_BG))
            .border_1()
            .border_color(rgb(POPOVER_BORDER))
            .shadow_lg()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(
                div()
                    .id("nixo-settings-scroll")
                    .w_full()
                    .max_h(px((max_h - 22.0).max(200.0)))
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .relative()
                            .left(px(slide_x))
                            .w_full()
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .child(match self.settings_tab {
                                SettingsTab::Main => self.render_tab_main(cx).into_any_element(),
                                SettingsTab::Video => self.render_tab_video(cx).into_any_element(),
                                SettingsTab::VideoEqualizer => {
                                    self.render_tab_equalizer(cx).into_any_element()
                                }
                                SettingsTab::Speed => self.render_tab_speed(cx).into_any_element(),
                                SettingsTab::Audio => self.render_tab_audio(cx).into_any_element(),
                                SettingsTab::AudioTracks => {
                                    self.render_tab_audio_tracks(cx).into_any_element()
                                }
                                SettingsTab::Subtitles => {
                                    self.render_tab_subtitles(cx).into_any_element()
                                }
                                SettingsTab::SubtitleTracks => {
                                    self.render_tab_subtitle_tracks(cx).into_any_element()
                                }
                                SettingsTab::SubtitleStyle => {
                                    self.render_tab_subtitle_style(cx).into_any_element()
                                }
                                SettingsTab::Language => {
                                    self.render_tab_language(cx).into_any_element()
                                }
                            }),
                    ),
            )
    }

    fn render_tab_main(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.t();
        let (audio_badge, audio_val) = self.audio_summary_parts();
        let (sub_active, sub_val) = self.subtitle_summary_parts();
        let speed_val = if is_normal_speed(self.status.speed) {
            "1.0x".to_string()
        } else {
            format!("{:.2}x", self.status.speed)
        };
        let style_is_default = self
            .status
            .subtitle_style
            .matches_preset(&SubtitleStyle::preset_default());
        let style_val = if style_is_default {
            t.video_equalizer_default
        } else {
            t.video_equalizer_custom
        };

        div()
            .flex()
            .flex_col()
            .gap(px(2.0))
            .child(root_header(t.settings_title))
            .child(menu_divider())
            .child(
                menu_row(
                    "tab-video",
                    MenuRowProps {
                        icon: assets::ICON_MONITOR,
                        label: t.menu_video.into(),
                        badge: None,
                        active_dot: false,
                        value: Some(self.video_summary().into()),
                        value_mono: false,
                        chevron: true,
                        focused: self.settings_is_focused(0),
                    },
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.settings_focus = 0;
                    this.navigate_settings_tab(SettingsTab::Video, true, cx);
                })),
            )
            .child(
                menu_row(
                    "tab-eq",
                    MenuRowProps {
                        icon: assets::ICON_SLIDERS,
                        label: t.video_equalizer_title.into(),
                        badge: None,
                        active_dot: !self.status.video_equalizer.is_default(),
                        value: Some(self.equalizer_summary().into()),
                        value_mono: false,
                        chevron: true,
                        focused: self.settings_is_focused(1),
                    },
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.settings_focus = 1;
                    this.navigate_settings_tab(SettingsTab::VideoEqualizer, true, cx);
                })),
            )
            .child(
                menu_row(
                    "tab-speed",
                    MenuRowProps {
                        icon: assets::ICON_GAUGE,
                        label: t.menu_speed.into(),
                        badge: None,
                        active_dot: !is_normal_speed(self.status.speed),
                        value: Some(speed_val.into()),
                        value_mono: true,
                        chevron: true,
                        focused: self.settings_is_focused(2),
                    },
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.settings_focus = 2;
                    this.navigate_settings_tab(SettingsTab::Speed, true, cx);
                })),
            )
            .child(menu_divider())
            .child(
                menu_row(
                    "tab-audio",
                    MenuRowProps {
                        icon: assets::ICON_VOLUME,
                        label: t.menu_audio.into(),
                        badge: audio_badge,
                        active_dot: false,
                        value: Some(audio_val),
                        value_mono: false,
                        chevron: true,
                        focused: self.settings_is_focused(3),
                    },
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.settings_focus = 3;
                    this.navigate_settings_tab(SettingsTab::Audio, true, cx);
                })),
            )
            .child(
                menu_row(
                    "tab-sub",
                    MenuRowProps {
                        icon: assets::ICON_SUBTITLES,
                        label: t.menu_subtitles.into(),
                        badge: None,
                        active_dot: sub_active,
                        value: Some(sub_val),
                        value_mono: false,
                        chevron: true,
                        focused: self.settings_is_focused(4),
                    },
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.settings_focus = 4;
                    this.navigate_settings_tab(SettingsTab::Subtitles, true, cx);
                })),
            )
            .child(
                menu_row(
                    "tab-sub-style",
                    MenuRowProps {
                        icon: assets::ICON_SPARKLES,
                        label: t.style_title.into(),
                        badge: None,
                        active_dot: !style_is_default,
                        value: Some(style_val.into()),
                        value_mono: false,
                        chevron: true,
                        focused: self.settings_is_focused(5),
                    },
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.settings_focus = 5;
                    this.navigate_settings_tab(SettingsTab::SubtitleStyle, true, cx);
                })),
            )
            .child(menu_divider())
            .child(
                menu_row(
                    "tab-lang",
                    MenuRowProps {
                        icon: assets::ICON_GLOBE,
                        label: t.menu_language.into(),
                        badge: None,
                        active_dot: false,
                        value: Some(self.language.display_name().into()),
                        value_mono: false,
                        chevron: true,
                        focused: self.settings_is_focused(6),
                    },
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.settings_focus = 6;
                    this.navigate_settings_tab(SettingsTab::Language, true, cx);
                })),
            )
    }

    fn video_summary(&self) -> String {
        let t = self.t();
        match (self.status.video_fit, self.status.aspect_ratio) {
            (VideoFit::Fill, _) => t.video_fill_screen.to_string(),
            (VideoFit::Fit, VideoAspect::Auto) => t.video_summary_fit_auto.to_string(),
            (VideoFit::Fit, aspect) => match aspect {
                VideoAspect::Auto => t.video_aspect_auto.to_string(),
                VideoAspect::Ratio16_9 => t.video_aspect_16_9.to_string(),
                VideoAspect::Ratio4_3 => t.video_aspect_4_3.to_string(),
                VideoAspect::Ratio235_1 => t.video_aspect_235_1.to_string(),
            },
        }
    }

    fn equalizer_summary(&self) -> String {
        let t = self.t();
        if self.status.video_equalizer.is_default() {
            t.video_equalizer_default.to_string()
        } else {
            t.video_equalizer_custom.to_string()
        }
    }

    fn audio_summary_parts(&self) -> (Option<SharedString>, SharedString) {
        let tracks = &self.status.audio_tracks;
        let t = self.t();
        match tracks.iter().find(|tr| tr.selected) {
            Some(track) => split_track_summary(track, t.audio_track_prefix),
            None if tracks.is_empty() => (None, t.audio_none.into()),
            None => (None, t.audio_disabled.into()),
        }
    }

    fn subtitle_summary_parts(&self) -> (bool, SharedString) {
        let t = self.t();
        match self
            .status
            .subtitle_tracks
            .iter()
            .find(|tr| tr.selected && self.status.subtitles_visible)
        {
            Some(track) => {
                let (badge, label) = split_track_summary(track, t.audio_track_prefix);
                let text = match badge {
                    Some(code) => format!("{code} · {label}").into(),
                    None => label,
                };
                (true, text)
            }
            None => (false, t.subtitles_disabled.into()),
        }
    }

    pub(crate) fn popover_header(
        &self,
        title: &'static str,
        back_to: SettingsTab,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        div()
            .w_full()
            .pb(px(8.0))
            .mb(px(4.0))
            .border_b_1()
            .border_color(rgb(DIVIDER_HEX))
            .px(px(4.0))
            .flex()
            .items_center()
            .justify_between()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        div()
                            .id("popover-back")
                            .size(px(28.0))
                            .rounded(theme::radius_full())
                            .bg(rgb(ROW_HOVER_BG))
                            .hover(|s| s.bg(theme::surface_high()))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.navigate_settings_tab(back_to, false, cx);
                            }))
                            .child(assets::icon(
                                assets::ICON_CHEVRON_LEFT,
                                15.0,
                                rgb(theme::ZINC_100_HEX).into(),
                            )),
                    )
                    .child(
                        div()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_size(px(14.0))
                            .text_color(rgb(theme::ZINC_100_HEX))
                            .child(title),
                    ),
            )
            .child(keycap("ESC"))
    }
}
