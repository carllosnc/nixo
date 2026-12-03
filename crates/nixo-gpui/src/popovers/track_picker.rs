//! Seletor compacto (`Track Select`) e sub-view dedicada (`Track Picker`) com bandeiras coloridas
//! para arquivos com muitas faixas de legenda ou áudio (`> TRACK_INLINE_THRESHOLD`).

use gpui::{
    Context, FontWeight, InteractiveElement, IntoElement, ParentElement, SharedString,
    StatefulInteractiveElement, Styled, div, prelude::*, px, rgb,
};
use nixo_core::{TrackInfo, detect_flag_code};

use super::SettingsTab;
use super::components::{
    ChoiceLeading, DIVIDER_HEX, ROW_FOCUS_BORDER, ROW_HOVER_BG, STEPPER_BORDER, choice_row, keycap,
};
use crate::assets;
use crate::player::NixoGpuiPlayer;
use crate::theme;

/// Acima deste limite de faixas, a aba exibe o Select compacto + sub-view dedicada.
pub(super) const TRACK_INLINE_THRESHOLD: usize = 4;

/// Extrai código curto de idioma (2 letras maiúsculas) de uma faixa, ignorando `"und"`.
pub(super) fn track_lang_code(track: &TrackInfo) -> Option<String> {
    track
        .lang
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("und"))
        .map(|code| code.chars().take(2).collect::<String>().to_uppercase())
}

/// Botão Select estilizado exibido quando há mais de `TRACK_INLINE_THRESHOLD` faixas.
pub(super) fn track_select_trigger(
    id: &'static str,
    active: bool,
    lang_badge: Option<SharedString>,
    label: impl Into<SharedString>,
    total_count: usize,
    focused: bool,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .w_full()
        .h(px(42.0))
        .flex_shrink_0()
        .px(px(12.0))
        .rounded(px(10.0))
        .bg(rgb(0x1c1c1f))
        .border_1()
        .border_color(if focused {
            theme::accent_green()
        } else if active {
            rgb(0x2e3b2d).into()
        } else {
            rgb(STEPPER_BORDER).into()
        })
        .hover(|s| s.bg(rgb(ROW_HOVER_BG)))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .cursor_pointer()
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .items_center()
                .gap(px(8.0))
                .when(active, |el| {
                    el.child(
                        div()
                            .size(px(7.0))
                            .rounded(theme::radius_full())
                            .bg(theme::accent_green())
                            .flex_shrink_0(),
                    )
                })
                .when_some(lang_badge, |el, code| {
                    el.child(
                        div()
                            .px(px(5.0))
                            .py(px(1.5))
                            .rounded(px(4.0))
                            .bg(rgb(theme::ZINC_800_HEX))
                            .font_family(assets::MONO_FONT_FAMILY)
                            .text_size(px(10.0))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(theme::ZINC_200_HEX))
                            .flex_shrink_0()
                            .child(code),
                    )
                })
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .overflow_hidden()
                        .text_ellipsis()
                        .whitespace_nowrap()
                        .text_size(px(13.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(theme::ZINC_100_HEX))
                        .child(label.into()),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(6.0))
                .flex_shrink_0()
                .child(
                    div()
                        .px(px(6.0))
                        .py(px(1.5))
                        .rounded(theme::radius_full())
                        .bg(rgb(0x232327))
                        .border_1()
                        .border_color(rgb(ROW_FOCUS_BORDER))
                        .font_family(assets::MONO_FONT_FAMILY)
                        .text_size(px(10.0))
                        .text_color(rgb(theme::ZINC_400_HEX))
                        .child(total_count.to_string()),
                )
                .child(assets::icon(
                    assets::ICON_CHEVRON_RIGHT,
                    14.0,
                    rgb(theme::ZINC_400_HEX).into(),
                )),
        )
}

impl NixoGpuiPlayer {
    pub(super) fn render_tab_subtitle_tracks(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.t();
        let all_tracks = &self.status.subtitle_tracks;
        let visible = self.status.subtitles_visible;
        let is_off = !visible || !all_tracks.iter().any(|tr| tr.selected);

        let mut list = div()
            .id("sub-picker-scroll")
            .w_full()
            .max_h(px(304.0))
            .overflow_y_scroll()
            .track_scroll(&self.track_picker_scroll_handle)
            .flex()
            .flex_col()
            .gap(px(4.0))
            .child(
                choice_row(
                    "sub-pk-off",
                    ChoiceLeading::Icon(assets::ICON_BAN),
                    t.subtitles_disabled,
                    is_off,
                    self.settings_is_focused(0),
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.select_subtitle_track(None, cx);
                })),
            );

        for (idx, track) in all_tracks.iter().enumerate() {
            let id = track.id;
            let flag = detect_flag_code(track.lang.as_deref(), track.title.as_deref());
            let label = track.localized_display_name(t.audio_track_prefix);
            list = list.child(
                choice_row(
                    ("sub-pk-tr", idx),
                    ChoiceLeading::Flag(flag),
                    label,
                    track.selected && visible,
                    self.settings_is_focused(idx + 1),
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.select_subtitle_track(Some(id), cx);
                })),
            );
        }

        self.render_track_picker_shell(
            t.subtitles_title,
            SettingsTab::Subtitles,
            all_tracks.len(),
            list,
            cx,
        )
    }

    pub(super) fn render_tab_audio_tracks(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.t();
        let all_tracks = &self.status.audio_tracks;
        let is_off = !all_tracks.iter().any(|tr| tr.selected);

        let mut list = div()
            .id("aud-picker-scroll")
            .w_full()
            .max_h(px(304.0))
            .overflow_y_scroll()
            .track_scroll(&self.track_picker_scroll_handle)
            .flex()
            .flex_col()
            .gap(px(4.0))
            .child(
                choice_row(
                    "aud-pk-off",
                    ChoiceLeading::Icon(assets::ICON_BAN),
                    t.audio_disable,
                    is_off,
                    self.settings_is_focused(0),
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.select_audio_track(None, cx);
                })),
            );

        for (idx, track) in all_tracks.iter().enumerate() {
            let id = track.id;
            let flag = detect_flag_code(track.lang.as_deref(), track.title.as_deref());
            let label = track.localized_display_name(t.audio_track_prefix);
            list = list.child(
                choice_row(
                    ("aud-pk-tr", idx),
                    ChoiceLeading::Flag(flag),
                    label,
                    track.selected,
                    self.settings_is_focused(idx + 1),
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.select_audio_track(Some(id), cx);
                })),
            );
        }

        self.render_track_picker_shell(
            t.audio_track_title,
            SettingsTab::Audio,
            all_tracks.len(),
            list,
            cx,
        )
    }

    fn render_track_picker_shell(
        &self,
        title: &'static str,
        back_to: SettingsTab,
        total: usize,
        list: impl IntoElement,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let header = div()
            .w_full()
            .pb(px(8.0))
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
                    .child(
                        div()
                            .id("pk-back-btn")
                            .size(px(26.0))
                            .rounded(theme::radius_full())
                            .bg(rgb(0x1f1f23))
                            .border_1()
                            .border_color(rgb(0x2e2e33))
                            .hover(|s| s.bg(rgb(ROW_HOVER_BG)))
                            .flex()
                            .items_center()
                            .justify_center()
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.navigate_settings_tab(back_to, false, cx);
                            }))
                            .child(assets::icon(
                                assets::ICON_CHEVRON_LEFT,
                                14.0,
                                rgb(theme::ZINC_200_HEX).into(),
                            )),
                    )
                    .child(
                        div()
                            .text_size(px(12.0))
                            .font_weight(FontWeight::BOLD)
                            .text_color(rgb(theme::ZINC_100_HEX))
                            .child(title.to_uppercase()),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.0))
                    .child(
                        div()
                            .px(px(6.0))
                            .py(px(1.5))
                            .rounded(theme::radius_full())
                            .bg(rgb(0x1f1f23))
                            .border_1()
                            .border_color(rgb(0x2e2e33))
                            .font_family(assets::MONO_FONT_FAMILY)
                            .text_size(px(10.0))
                            .text_color(rgb(theme::ZINC_400_HEX))
                            .child(total.to_string()),
                    )
                    .child(keycap("ESC")),
            );

        div()
            .flex()
            .flex_col()
            .gap(px(6.0))
            .child(header)
            .child(list)
            .child(
                div()
                    .w_full()
                    .pt(px(6.0))
                    .border_t_1()
                    .border_color(rgb(DIVIDER_HEX))
                    .px(px(4.0))
                    .flex()
                    .items_center()
                    .justify_between()
                    .text_size(px(10.5))
                    .text_color(rgb(theme::ZINC_500_HEX))
                    .child("↑↓ · Enter")
                    .child("← Back"),
            )
    }
}
