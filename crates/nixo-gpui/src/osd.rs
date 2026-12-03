//! Barra OSD flutuante (topo, controles inferiores, slider de volume e replay) do Nixo GPUI.

use std::time::Instant;

use gpui::{
    Context, InteractiveElement, IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent,
    ParentElement, Pixels, StatefulInteractiveElement, Styled, Window, canvas, div,
    linear_color_stop, linear_gradient, prelude::*, px, relative, rgba, transparent_black,
};
use nixo_core::{PlaybackState, PlayerCommand, RepeatMode, VideoFit};

use crate::assets;
use crate::keybindings::{
    CycleRepeatMode, NextTrack, PrevTrack, TakeScreenshot, ToggleFullscreen, TogglePlaylistDrawer,
    ToggleVideoFit,
};
use crate::player::NixoGpuiPlayer;
use crate::responsive::OsdLayout;
use crate::theme;
use crate::tooltip::nixo_tooltip;

impl NixoGpuiPlayer {
    pub(crate) fn apply_volume_at_x(&mut self, x: Pixels, cx: &mut Context<Self>) {
        let width = f32::from(self.volume_bounds.size.width);
        if width <= 1.0 {
            return;
        }
        let frac =
            ((f32::from(x) - f32::from(self.volume_bounds.origin.x)) / width).clamp(0.0, 1.0);
        let next_vol = (frac * 100.0).round();
        if self.status.muted && next_vol > 0.0 {
            self.dispatch(PlayerCommand::ToggleMute, cx);
        }
        self.dispatch(PlayerCommand::SetVolume(next_vol), cx);
    }

    fn on_volume_mouse_down(
        &mut self,
        event: &MouseDownEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        cx.stop_propagation();
        self.last_mouse_move = Instant::now();
        self.volume_dragging = true;
        self.apply_volume_at_x(event.position.x, cx);
    }

    fn on_volume_mouse_move(
        &mut self,
        event: &MouseMoveEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.volume_dragging {
            self.last_mouse_move = Instant::now();
            self.apply_volume_at_x(event.position.x, cx);
        }
    }

    fn render_volume_slider(&self, layout: &OsdLayout, cx: &mut Context<Self>) -> impl IntoElement {
        let level = if self.status.muted {
            0.0
        } else {
            (self.status.volume / 100.0).clamp(0.0, 1.0)
        };
        let knob = layout.volume_knob_size;
        let track_h = layout.volume_track_h;
        let knob_top = (track_h - knob) * 0.5;
        let vol_tip = if self.status.muted || self.status.volume <= 0.1 {
            self.t().volume_muted_tooltip.to_string()
        } else {
            self.t().volume_level(self.status.volume)
        };
        let entity = cx.entity().clone();

        div()
            .id("nixo-volume-slider")
            .w(px(layout.volume_width))
            .h(px(layout.button_size * 0.6))
            .relative()
            .flex()
            .items_center()
            .cursor_pointer()
            .tooltip(nixo_tooltip(vol_tip, None))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_volume_mouse_down))
            .on_mouse_move(cx.listener(Self::on_volume_mouse_move))
            .child(
                canvas(
                    move |bounds, _window, cx| {
                        entity.update(cx, |this, _| {
                            this.volume_bounds = bounds;
                        });
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0(),
            )
            .child(
                div()
                    .w_full()
                    .h(px(track_h))
                    .rounded(theme::radius_full())
                    .bg(theme::ghost_active())
                    .relative()
                    .child(
                        div()
                            .h_full()
                            .w(relative(level))
                            .rounded(theme::radius_full())
                            .bg(theme::accent_green()),
                    )
                    .child(
                        div()
                            .absolute()
                            .top(px(knob_top))
                            .left(relative(level))
                            .ml(px(-knob * 0.5))
                            .size(px(knob))
                            .rounded(theme::radius_full())
                            .bg(theme::text_primary()),
                    ),
            )
    }

    pub(crate) fn render_top_bar(
        &self,
        layout: &OsdLayout,
        _cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let title = self
            .status
            .metadata
            .as_deref()
            .map(|m| m.title.as_str())
            .unwrap_or("Nixo Media Player");

        div()
            .w_full()
            .h(px(layout.top_bar_h))
            .pt(px(layout.top_bar_pt))
            .px(px(layout.bar_px))
            .bg(linear_gradient(
                180.0,
                linear_color_stop(rgba(0x000000b0), 0.0),
                linear_color_stop(transparent_black(), 1.0),
            ))
            .flex()
            .items_start()
            .justify_center()
            .child(
                div()
                    .max_w(px(layout.top_title_max_width()))
                    .overflow_hidden()
                    .text_ellipsis()
                    .whitespace_nowrap()
                    .text_size(px(layout.top_title_size))
                    .text_color(theme::text_primary())
                    .child(title.to_string()),
            )
    }

    pub(crate) fn render_bottom_bar(
        &self,
        layout: &OsdLayout,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        div()
            .w_full()
            .pt(px(layout.bar_pt))
            .pb(px(layout.bar_pb))
            .px(px(layout.bar_px))
            .flex()
            .flex_col()
            .gap(px(layout.bar_gap))
            .bg(linear_gradient(
                180.0,
                linear_color_stop(transparent_black(), 0.0),
                linear_color_stop(rgba(0x000000d8), 1.0),
            ))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(self.render_seekbar(layout, cx))
            .child(
                div()
                    .w_full()
                    .h(px(layout.row_height))
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(self.render_left_controls(layout, cx))
                    .child(self.render_right_controls(layout, window, cx)),
            )
    }

    fn render_left_controls(&self, layout: &OsdLayout, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.t();
        let (play_icon, play_tip) = match self.status.state {
            PlaybackState::Playing => (assets::ICON_PAUSE, t.pause_tooltip),
            PlaybackState::Ended => (assets::ICON_PLAY, t.replay_tooltip),
            _ => (assets::ICON_PLAY, t.play_tooltip),
        };
        let (vol_icon, mute_tip) = if self.status.muted || self.status.volume <= 0.1 {
            (assets::ICON_VOLUME_MUTE, t.unmute_tooltip)
        } else {
            (assets::ICON_VOLUME, t.mute_tooltip)
        };
        let time_label = if layout.show_total_duration {
            format!(
                "{} / {}",
                format_time(self.effective_position_secs()),
                format_time(self.status.duration.as_secs_f64())
            )
        } else {
            format_time(self.effective_position_secs())
        };
        let btn = layout.button_size;

        div()
            .flex()
            .items_center()
            .min_w_0()
            .overflow_hidden()
            .gap(px(layout.button_gap))
            .when(layout.show_skip_buttons, |row| {
                row.child(
                    osd_icon_button(
                        "btn-prev",
                        assets::ICON_SKIP_BACK,
                        btn,
                        layout.icon_skip_size,
                    )
                    .tooltip(nixo_tooltip(t.previous_track_tooltip, Some("Shift+P")))
                    .on_click(cx.listener(|this, _, w, cx| {
                        this.on_prev_track(&PrevTrack, w, cx);
                    })),
                )
            })
            .child(
                osd_icon_button("btn-play", play_icon, btn, layout.icon_play_size)
                    .tooltip(nixo_tooltip(play_tip, Some("Space")))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.dispatch(PlayerCommand::TogglePlayPause, cx);
                    })),
            )
            .when(layout.show_skip_buttons, |row| {
                row.child(
                    osd_icon_button(
                        "btn-next",
                        assets::ICON_SKIP_FORWARD,
                        btn,
                        layout.icon_skip_size,
                    )
                    .tooltip(nixo_tooltip(t.next_track_tooltip, Some("Shift+N")))
                    .on_click(cx.listener(|this, _, w, cx| {
                        this.on_next_track(&NextTrack, w, cx);
                    })),
                )
            })
            .child(
                osd_icon_button("btn-mute", vol_icon, btn, layout.icon_size)
                    .tooltip(nixo_tooltip(mute_tip, Some("M")))
                    .on_click(
                        cx.listener(|this, _, _, cx| this.dispatch(PlayerCommand::ToggleMute, cx)),
                    ),
            )
            .when(layout.show_volume_slider, |row| {
                row.child(self.render_volume_slider(layout, cx))
            })
            .child(
                div()
                    .ml_3()
                    .whitespace_nowrap()
                    .font_family(assets::MONO_FONT_FAMILY)
                    .text_size(px(layout.time_font_size))
                    .text_color(theme::text_primary())
                    .child(time_label),
            )
            .when(
                layout.show_playlist_counter && self.playlist.len() > 1,
                |row| {
                    let cur = self.playlist.current_index().map(|i| i + 1).unwrap_or(1);
                    let total = self.playlist.len();
                    row.child(
                        div()
                            .id("btn-playlist-counter")
                            .ml_2()
                            .px_2()
                            .py_1()
                            .whitespace_nowrap()
                            .rounded(theme::radius_sm())
                            .hover(|s| s.bg(theme::ghost_hover()))
                            .cursor_pointer()
                            .font_family(assets::MONO_FONT_FAMILY)
                            .text_size(px(layout.playlist_font_size))
                            .text_color(if self.playlist_drawer_open {
                                theme::accent_green()
                            } else {
                                theme::text_secondary()
                            })
                            .tooltip(nixo_tooltip(t.playlist_drawer_tooltip, Some("P")))
                            .on_click(cx.listener(|this, _, w, cx| {
                                this.on_toggle_playlist(&TogglePlaylistDrawer, w, cx);
                            }))
                            .child(format!("•  {cur} / {total}")),
                    )
                },
            )
    }

    fn render_right_controls(
        &self,
        layout: &OsdLayout,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let t = self.t();
        let (fs_icon, fs_tip) = if window.is_fullscreen() {
            (assets::ICON_MINIMIZE, t.fullscreen_exit_tooltip)
        } else {
            (assets::ICON_MAXIMIZE, t.fullscreen_enter_tooltip)
        };
        let sub_active = self.status.subtitles_visible
            && self.status.subtitle_tracks.iter().any(|tr| tr.selected);
        let sub_tip = if sub_active {
            t.subtitles_disable_tooltip
        } else {
            t.subtitles_enable_tooltip
        };
        let repeat_tip = match self.playlist.repeat_mode() {
            RepeatMode::Off => t.repeat_off_tooltip,
            RepeatMode::All => t.repeat_all_tooltip,
            RepeatMode::One => t.repeat_one_tooltip,
        };
        let aspect_tip = if self.status.video_fit == VideoFit::Fill {
            t.aspect_fit_disable_tooltip
        } else {
            t.aspect_fit_enable_tooltip
        };
        let btn = layout.button_size;
        let icon = layout.icon_size;

        div()
            .flex()
            .items_center()
            .flex_shrink_0()
            .gap(px(layout.button_gap))
            .when(layout.show_home_and_repeat, |row| {
                row.child(
                    osd_icon_button("btn-home", assets::ICON_HOME, btn, icon)
                        .tooltip(nixo_tooltip(t.home_tooltip, Some("H")))
                        .on_click(cx.listener(|this, _, w, cx| {
                            this.clear_video_surface(w, cx);
                            this.dispatch(PlayerCommand::Stop, cx);
                        })),
                )
            })
            .when(layout.show_subtitles, |row| {
                row.child(
                    osd_icon_button_colored(
                        "btn-sub",
                        assets::ICON_SUBTITLES,
                        btn,
                        icon,
                        accent_if(sub_active),
                    )
                    .relative()
                    .tooltip(nixo_tooltip(sub_tip, Some("C")))
                    .when(self.status.subtitle_health.is_warning(), |b| {
                        b.child(
                            div()
                                .absolute()
                                .top(px(layout.badge_inset_top))
                                .right(px(layout.badge_inset_right))
                                .size(px(layout.badge_dot_size))
                                .rounded(theme::radius_full())
                                .bg(gpui::rgb(0xef4444)),
                        )
                    })
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.dispatch(PlayerCommand::ToggleSubtitleVisibility, cx);
                    })),
                )
            })
            .child(
                osd_icon_button_colored(
                    "btn-settings",
                    assets::ICON_SETTINGS,
                    btn,
                    icon,
                    accent_if(self.settings_open),
                )
                .tooltip(nixo_tooltip(t.settings_title, None))
                .on_click(cx.listener(|this, _, _, cx| this.toggle_settings_popover(cx))),
            )
            .when(layout.show_home_and_repeat, |row| {
                let repeat_active = self.playlist.repeat_mode() != RepeatMode::Off;
                row.child(
                    osd_icon_button_colored(
                        "btn-repeat",
                        assets::ICON_REPEAT,
                        btn,
                        icon,
                        accent_if(repeat_active),
                    )
                    .relative()
                    .tooltip(nixo_tooltip(repeat_tip, Some("R")))
                    .when(self.playlist.repeat_mode() == RepeatMode::One, |b| {
                        b.child(
                            div()
                                .absolute()
                                .top(px(layout.badge_inset_top - 2.0))
                                .right(px(layout.badge_inset_right - 1.0))
                                .text_size(px(layout.repeat_badge_font))
                                .font_weight(gpui::FontWeight::BOLD)
                                .text_color(theme::accent_green())
                                .child("1"),
                        )
                    })
                    .on_click(cx.listener(|this, _, w, cx| {
                        this.on_cycle_repeat(&CycleRepeatMode, w, cx);
                    })),
                )
            })
            .when(layout.show_aspect_and_screenshot, |row| {
                row.child(
                    osd_icon_button("btn-shot", assets::ICON_CAMERA, btn, icon)
                        .tooltip(nixo_tooltip(t.screenshot_tooltip, Some("S")))
                        .on_click(cx.listener(|this, _, w, cx| {
                            this.on_take_screenshot(&TakeScreenshot, w, cx);
                        })),
                )
                .child(
                    osd_icon_button_colored(
                        "btn-aspect",
                        assets::ICON_ASPECT_FIT,
                        btn,
                        icon,
                        accent_if(self.status.video_fit == VideoFit::Fill),
                    )
                    .tooltip(nixo_tooltip(aspect_tip, Some("A")))
                    .on_click(cx.listener(|this, _, w, cx| {
                        this.on_toggle_video_fit(&ToggleVideoFit, w, cx);
                    })),
                )
            })
            .when(layout.show_pip, |row| {
                row.child(
                    osd_icon_button("btn-pip", assets::ICON_PIP, btn, icon)
                        .tooltip(nixo_tooltip(t.mini_player_tooltip, Some("I")))
                        .on_click(cx.listener(|this, _, w, cx| this.toggle_mini_player(w, cx))),
                )
            })
            .child(
                osd_icon_button("btn-fs", fs_icon, btn, icon)
                    .tooltip(nixo_tooltip(fs_tip, Some("F")))
                    .on_click(cx.listener(|this, _, w, cx| {
                        this.on_toggle_fullscreen(&ToggleFullscreen, w, cx)
                    })),
            )
    }

    pub(crate) fn render_ended_replay_overlay(&self, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .id("btn-replay-center")
                    .size(px(68.0))
                    .rounded(theme::radius_full())
                    .bg(theme::osd_scrim_bottom())
                    .hover(|s| s.bg(theme::surface_high()))
                    .border_1()
                    .border_color(theme::border_subtle())
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .tooltip(nixo_tooltip(self.t().replay_tooltip, Some("Space")))
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.dispatch(PlayerCommand::TogglePlayPause, cx);
                    }))
                    .child(assets::icon(
                        assets::ICON_REPEAT,
                        28.0,
                        theme::text_primary(),
                    )),
            )
    }
}

fn accent_if(active: bool) -> gpui::Hsla {
    if active {
        theme::accent_green()
    } else {
        theme::text_primary()
    }
}

pub(crate) fn icon_button(
    id: &'static str,
    icon_path: &'static str,
    size_px: f32,
) -> gpui::Stateful<gpui::Div> {
    osd_icon_button_colored(id, icon_path, 36.0, size_px, theme::text_primary())
}

pub(crate) fn osd_icon_button(
    id: &'static str,
    icon_path: &'static str,
    button_size: f32,
    icon_size: f32,
) -> gpui::Stateful<gpui::Div> {
    osd_icon_button_colored(id, icon_path, button_size, icon_size, theme::text_primary())
}

pub(crate) fn osd_icon_button_colored(
    id: &'static str,
    icon_path: &'static str,
    button_size: f32,
    icon_size: f32,
    color: gpui::Hsla,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .size(px(button_size))
        .rounded(theme::radius_full())
        .flex()
        .items_center()
        .justify_center()
        .hover(|s| s.bg(theme::ghost_hover()))
        .active(|s| s.bg(theme::ghost_active()))
        .cursor_pointer()
        .child(assets::icon(icon_path, icon_size, color))
}

pub(crate) fn format_time(secs: f64) -> String {
    let total = secs.max(0.0).floor() as u64;
    let h = total / 3600;
    let m = (total % 3600) / 60;
    let s = total % 60;
    if h > 0 {
        format!("{h:02}:{m:02}:{s:02}")
    } else {
        format!("{m:02}:{s:02}")
    }
}
