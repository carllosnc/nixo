//! Modo Mini-Player (Picture-in-Picture compacto) do Nixo GPUI.

use gpui::{
    Context, InteractiveElement, IntoElement, MouseButton, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, px, relative, size,
};
use nixo_core::{PlaybackState, PlayerCommand};

use crate::assets;
use crate::osd::icon_button;
use crate::player::NixoGpuiPlayer;
use crate::theme;
use crate::tooltip::nixo_tooltip;

const MINI_W: f32 = 420.0;
const MINI_H: f32 = 236.0;

impl NixoGpuiPlayer {
    pub(crate) fn toggle_mini_player(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.status.state == PlaybackState::Stopped {
            return;
        }
        if self.is_mini_player {
            self.is_mini_player = false;
            if let Some(prev) = self.saved_window_size.take() {
                window.resize(prev);
            }
        } else {
            if window.is_fullscreen() {
                window.toggle_fullscreen();
            }
            self.saved_window_size = Some(window.viewport_size());
            self.is_mini_player = true;
            window.resize(size(px(MINI_W), px(MINI_H)));
        }
        cx.notify();
    }

    pub(crate) fn render_mini_player_overlay(
        &self,
        osd_alpha: f32,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let pos_secs = self.effective_position_secs();
        let dur_secs = self.status.duration.as_secs_f64();
        let progress = if dur_secs > 0.0 {
            (pos_secs / dur_secs).clamp(0.0, 1.0) as f32
        } else {
            0.0
        };
        let play_icon = if self.status.state == PlaybackState::Playing {
            assets::ICON_PAUSE
        } else {
            assets::ICON_PLAY
        };

        div()
            .absolute()
            .inset_0()
            .flex()
            .flex_col()
            .justify_between()
            .opacity(osd_alpha)
            .child(
                div()
                    .w_full()
                    .px_2()
                    .py_1p5()
                    .flex()
                    .items_center()
                    .justify_end()
                    .gap_1()
                    .bg(theme::osd_scrim_top())
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .child(
                        icon_button("mini-restore", assets::ICON_PIP, 15.0)
                            .tooltip(nixo_tooltip(self.t().mini_player_restore, Some("I")))
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.toggle_mini_player(window, cx);
                            })),
                    ),
            )
            .child(
                div().flex().items_center().justify_center().child(
                    div()
                        .id("mini-play-center")
                        .size(px(46.0))
                        .rounded(theme::radius_full())
                        .bg(theme::osd_scrim_bottom())
                        .hover(|s| s.bg(theme::surface_high()))
                        .flex()
                        .items_center()
                        .justify_center()
                        .cursor_pointer()
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.dispatch(PlayerCommand::TogglePlayPause, cx);
                        }))
                        .child(assets::icon(play_icon, 20.0, theme::text_primary())),
                ),
            )
            .child(
                div().w_full().h(px(4.0)).bg(theme::ghost_active()).child(
                    div()
                        .h_full()
                        .w(relative(progress))
                        .bg(theme::accent_green()),
                ),
            )
    }
}
