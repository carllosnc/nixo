//! Gaveta lateral flutuante de Playlist (Playlist Drawer) do Nixo GPUI.
//!
//! Combina o painel flutuante com micro-animação de entrada/saída com o header compacto
//! e itens em pílula arredondada do estilo clássico do Nixo.

use std::path::Path;

use gpui::{
    Context, FontWeight, InteractiveElement, IntoElement, MouseButton, ParentElement,
    StatefulInteractiveElement, Styled, div, point, prelude::*, px, rgb,
};
use nixo_core::{PlayerCommand, RepeatMode};

use crate::assets;
use crate::player::NixoGpuiPlayer;
use crate::responsive::OsdLayout;
use crate::theme;
use crate::toast::ToastIcon;
use crate::tooltip::nixo_tooltip;

const DRAWER_BG: u32 = 0x141416;
const DRAWER_BORDER: u32 = 0x27272a;
const DIVIDER_HEX: u32 = 0x232327;
const ROW_HOVER_BG: u32 = 0x2a2a2f;
const ROW_FOCUS_BG: u32 = 0x45454b;
const ROW_PLAYING_BG: u32 = 0x194d14;
const REPEAT_ACTIVE_BG: u32 = 0x1a5a14;
const ROW_HEIGHT: f32 = 42.0;
const ROW_GAP: f32 = 6.0;
const ROW_STRIDE: f32 = ROW_HEIGHT + ROW_GAP;

fn display_stem(path: &Path) -> String {
    path.file_stem()
        .or_else(|| path.file_name())
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "Media".to_string())
}

impl NixoGpuiPlayer {
    pub(crate) fn toggle_playlist_drawer(&mut self, cx: &mut Context<Self>) {
        self.playlist_drawer_open = !self.playlist_drawer_open;
        if self.playlist_drawer_open {
            self.settings_open = false;
            self.playlist_drawer_opened_at = std::time::Instant::now();
            self.playlist_focused_index = self.playlist.current_index().unwrap_or(0);
            self.ensure_playlist_focused_visible();
        }
        cx.notify();
    }

    pub(crate) fn ensure_playlist_focused_visible(&self) {
        let viewport_h = f32::from(self.playlist_scroll_handle.bounds().size.height);
        if viewport_h <= 1.0 {
            self.playlist_scroll_handle
                .scroll_to_item(self.playlist_focused_index);
            return;
        }

        let max_scroll = f32::from(self.playlist_scroll_handle.max_offset().height).max(0.0);
        let cur_scroll = (-f32::from(self.playlist_scroll_handle.offset().y)).max(0.0);
        let item_top = self.playlist_focused_index as f32 * ROW_STRIDE;
        let item_bottom = item_top + ROW_HEIGHT;
        let margin = 12.0;

        let next_scroll = if item_top < cur_scroll + margin {
            (item_top - margin).clamp(0.0, max_scroll)
        } else if item_bottom > cur_scroll + viewport_h - margin {
            (item_bottom - viewport_h + margin).clamp(0.0, max_scroll)
        } else {
            return;
        };

        self.playlist_scroll_handle
            .set_offset(point(px(0.0), px(-next_scroll)));
    }

    pub(crate) fn play_playlist_index(&mut self, index: usize, cx: &mut Context<Self>) {
        if let Some(path) = self.playlist.set_current_by_index(index) {
            self.playlist_focused_index = index;
            self.dispatch(PlayerCommand::LoadFile(path), cx);
        }
    }

    pub(crate) fn render_playlist_drawer(
        &self,
        layout: &OsdLayout,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let t = self.t();
        let total = self.playlist.len();
        let current_idx = self.playlist.current_index();
        let repeat_mode = self.playlist.repeat_mode();
        let repeat_active = repeat_mode != RepeatMode::Off;
        let repeat_tip = match repeat_mode {
            RepeatMode::Off => t.repeat_off_tooltip,
            RepeatMode::All => t.repeat_all_tooltip,
            RepeatMode::One => t.repeat_one_tooltip,
        };

        let a = self.playlist_drawer_alpha.clamp(0.0, 1.0);
        let ease = 1.0 - (1.0 - a).powi(3);
        let drawer_w = (layout.viewport_w - 24.0).clamp(280.0, 360.0);
        let inner_w = drawer_w - 24.0;
        let right_margin = layout.bar_px.clamp(12.0, 20.0);
        let right_x = right_margin - (1.0 - ease) * 44.0;
        let bottom_y = layout.settings_popover_bottom();

        div()
            .id("nixo-playlist-drawer")
            .absolute()
            .top(px(14.0))
            .right(px(right_x))
            .bottom(px(bottom_y))
            .w(px(drawer_w))
            .opacity(ease)
            .rounded(px(16.0))
            .bg(rgb(DRAWER_BG))
            .border_1()
            .border_color(rgb(DRAWER_BORDER))
            .shadow_lg()
            .p(px(12.0))
            .flex()
            .flex_col()
            .gap(px(10.0))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(self.render_playlist_header(total, repeat_mode, repeat_active, repeat_tip, cx))
            .child(self.render_playlist_list(current_idx, inner_w, cx))
    }

    fn render_playlist_header(
        &self,
        total: usize,
        repeat_mode: RepeatMode,
        repeat_active: bool,
        repeat_tip: &'static str,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let t = self.t();
        div()
            .w_full()
            .pb(px(10.0))
            .px(px(4.0))
            .border_b_1()
            .border_color(rgb(DIVIDER_HEX))
            .flex()
            .items_center()
            .justify_between()
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .child(assets::icon(assets::ICON_LIST, 16.0, theme::accent_green()))
                    .child(
                        div()
                            .text_size(px(14.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(rgb(theme::ZINC_50_HEX))
                            .child(t.playlist_drawer_title),
                    )
                    .child(
                        div()
                            .min_w(px(22.0))
                            .h(px(20.0))
                            .px(px(6.0))
                            .rounded(theme::radius_full())
                            .bg(rgb(theme::ZINC_800_HEX))
                            .flex()
                            .items_center()
                            .justify_center()
                            .font_family(assets::MONO_FONT_FAMILY)
                            .text_size(px(11.0))
                            .text_color(rgb(theme::ZINC_300_HEX))
                            .child(total.to_string()),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .child(
                        div()
                            .id("pl-repeat-btn")
                            .relative()
                            .size(px(28.0))
                            .rounded(px(8.0))
                            .bg(rgb(if repeat_active {
                                REPEAT_ACTIVE_BG
                            } else {
                                theme::ZINC_850_HEX
                            }))
                            .hover(|s| s.bg(rgb(ROW_HOVER_BG)))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .tooltip(nixo_tooltip(repeat_tip, Some("R")))
                            .on_click(cx.listener(|this, _, _, cx| {
                                let mode = this.playlist.cycle_repeat_mode();
                                this.persist_settings();
                                let t = this.t();
                                let msg = match mode {
                                    RepeatMode::Off => t.repeat_off_tooltip,
                                    RepeatMode::All => t.repeat_all_tooltip,
                                    RepeatMode::One => t.repeat_one_tooltip,
                                };
                                this.show_toast(ToastIcon::Repeat, msg, cx);
                            }))
                            .child(assets::icon(
                                assets::ICON_REPEAT,
                                14.0,
                                if repeat_active {
                                    theme::accent_green()
                                } else {
                                    rgb(theme::ZINC_400_HEX).into()
                                },
                            ))
                            .when(repeat_mode == RepeatMode::One, |btn| {
                                btn.child(
                                    div()
                                        .absolute()
                                        .top(px(1.5))
                                        .right(px(3.0))
                                        .text_size(px(8.5))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(theme::accent_green())
                                        .child("1"),
                                )
                            }),
                    )
                    .child(
                        div()
                            .id("pl-close-btn")
                            .size(px(28.0))
                            .rounded(theme::radius_full())
                            .hover(|s| s.bg(rgb(ROW_HOVER_BG)))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .tooltip(nixo_tooltip(t.playlist_close_tooltip, Some("P")))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.playlist_drawer_open = false;
                                cx.notify();
                            }))
                            .child(assets::icon(
                                assets::ICON_X,
                                14.0,
                                rgb(theme::ZINC_400_HEX).into(),
                            )),
                    ),
            )
    }

    fn render_playlist_list(
        &self,
        current_idx: Option<usize>,
        inner_w: f32,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let t = self.t();
        let mut list = div()
            .id("playlist-scroll-list")
            .flex_1()
            .min_h_0()
            .w(px(inner_w))
            .overflow_y_scroll()
            .track_scroll(&self.playlist_scroll_handle)
            .flex()
            .flex_col()
            .gap(px(ROW_GAP));

        if self.playlist.is_empty() {
            return list.child(
                div()
                    .px_3()
                    .py_6()
                    .text_size(theme::text_xs())
                    .text_color(theme::text_muted())
                    .child(t.empty_folder_title),
            );
        }

        for (idx, item) in self.playlist.items().iter().enumerate() {
            let is_playing = current_idx == Some(idx);
            let is_focused = self.playlist_focused_index == idx;
            let title = display_stem(item);

            let row_bg = if is_playing {
                rgb(ROW_PLAYING_BG).into()
            } else if is_focused {
                rgb(ROW_FOCUS_BG).into()
            } else {
                gpui::transparent_black()
            };

            list = list.child(
                div()
                    .id(("pl-row", idx))
                    .w(px(inner_w))
                    .h(px(ROW_HEIGHT))
                    .flex_shrink_0()
                    .overflow_hidden()
                    .px(px(14.0))
                    .rounded(theme::radius_full())
                    .bg(row_bg)
                    .hover(|s| {
                        s.bg(if is_playing {
                            rgb(ROW_PLAYING_BG)
                        } else {
                            rgb(ROW_HOVER_BG)
                        })
                    })
                    .flex()
                    .items_center()
                    .gap(px(10.0))
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.play_playlist_index(idx, cx);
                    }))
                    .child(if is_playing {
                        div()
                            .w(px(22.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .flex_shrink_0()
                            .child(assets::icon(assets::ICON_PLAY, 12.0, theme::accent_green()))
                            .into_any_element()
                    } else {
                        div()
                            .w(px(22.0))
                            .flex_shrink_0()
                            .font_family(assets::MONO_FONT_FAMILY)
                            .text_size(px(12.5))
                            .text_color(if is_focused {
                                rgb(theme::ZINC_100_HEX)
                            } else {
                                rgb(theme::ZINC_500_HEX)
                            })
                            .child(format!("{:02}", idx + 1))
                            .into_any_element()
                    })
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .overflow_hidden()
                            .text_ellipsis()
                            .whitespace_nowrap()
                            .text_size(px(13.5))
                            .font_weight(if is_playing {
                                FontWeight::SEMIBOLD
                            } else {
                                FontWeight::NORMAL
                            })
                            .text_color(if is_playing || is_focused {
                                rgb(theme::ZINC_50_HEX)
                            } else {
                                rgb(theme::ZINC_300_HEX)
                            })
                            .child(title),
                    ),
            );
        }

        list
    }
}
