//! Componentes padronizados do menu flutuante de configurações (Nixo GPUI).
//!
//! Define 6 primitivas coesas usadas por todas as abas e submenus:
//! - `root_header` / `keycap`
//! - `menu_divider` / `section_label`
//! - `menu_row` (drill-down e ações)
//! - `choice_row` (seleção com ícone ou bandeira)
//! - `segmented_stepper` (controles numéricos unificados)

use gpui::{
    ElementId, FontWeight, InteractiveElement, IntoElement, ParentElement, SharedString, Stateful,
    Styled, div, prelude::*, px, rgb,
};
use nixo_core::FlagCode;

use crate::assets;
use crate::flags::render_flag;
use crate::theme;

pub(crate) const POPOVER_BG: u32 = 0x141416;
pub(crate) const POPOVER_BORDER: u32 = 0x27272A;
pub(crate) const DIVIDER_HEX: u32 = 0x232326;
pub(crate) const ROW_HOVER_BG: u32 = 0x242428;
pub(crate) const ROW_FOCUS_BORDER: u32 = 0x3F3F46;
pub(crate) const ROW_SELECTED_BG: u32 = 0x1F241E;
pub(crate) const STEPPER_BG: u32 = 0x1E1E22;
pub(crate) const STEPPER_BORDER: u32 = 0x2D2D32;
pub(crate) const BADGE_BG: u32 = 0x27272A;

pub(crate) fn keycap(text: &'static str) -> impl IntoElement {
    div()
        .px(px(6.0))
        .py(px(2.0))
        .rounded(px(5.0))
        .bg(rgb(STEPPER_BG))
        .border_1()
        .border_color(rgb(STEPPER_BORDER))
        .font_family(assets::MONO_FONT_FAMILY)
        .text_size(px(10.0))
        .text_color(theme::text_muted())
        .child(text)
}

pub(crate) fn root_header(title: &'static str) -> impl IntoElement {
    div()
        .w_full()
        .px(px(10.0))
        .pt(px(2.0))
        .pb(px(6.0))
        .flex()
        .items_center()
        .justify_between()
        .child(
            div()
                .font_weight(FontWeight::SEMIBOLD)
                .text_size(px(14.0))
                .text_color(rgb(theme::ZINC_100_HEX))
                .child(title),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(4.0))
                .child(keycap("↑↓"))
                .child(keycap("←→")),
        )
}

pub(crate) fn menu_divider() -> impl IntoElement {
    div()
        .w_full()
        .px(px(4.0))
        .py(px(4.0))
        .child(div().w_full().h(px(1.0)).bg(rgb(DIVIDER_HEX)))
}

pub(crate) fn section_label(label: &'static str) -> impl IntoElement {
    div()
        .px(px(10.0))
        .pt(px(4.0))
        .pb(px(2.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_size(px(11.0))
        .text_color(theme::text_muted())
        .child(label.to_uppercase())
}

pub(crate) struct MenuRowProps {
    pub icon: &'static str,
    pub label: SharedString,
    pub badge: Option<SharedString>,
    pub active_dot: bool,
    pub value: Option<SharedString>,
    pub value_mono: bool,
    pub chevron: bool,
    pub focused: bool,
}

pub(crate) fn menu_row(id: impl Into<ElementId>, props: MenuRowProps) -> Stateful<gpui::Div> {
    let focused = props.focused;
    let icon_color = if focused {
        rgb(theme::ZINC_50_HEX).into()
    } else {
        theme::text_secondary()
    };
    let value_color = if focused {
        rgb(theme::ZINC_100_HEX).into()
    } else {
        theme::text_secondary()
    };

    div()
        .id(id)
        .group("menu-row")
        .w_full()
        .min_w_0()
        .h(px(38.0))
        .px(px(10.0))
        .gap(px(10.0))
        .rounded(px(10.0))
        .border_1()
        .border_color(if focused {
            rgb(ROW_FOCUS_BORDER).into()
        } else {
            gpui::transparent_black()
        })
        .bg(if focused {
            rgb(ROW_HOVER_BG).into()
        } else {
            gpui::transparent_black()
        })
        .hover(|s| s.bg(rgb(ROW_HOVER_BG)))
        .flex()
        .items_center()
        .justify_between()
        .cursor_pointer()
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(10.0))
                .flex_shrink_0()
                .child(assets::icon(props.icon, 16.0, icon_color))
                .child(
                    div()
                        .whitespace_nowrap()
                        .font_weight(FontWeight::MEDIUM)
                        .text_size(px(13.5))
                        .text_color(rgb(theme::ZINC_100_HEX))
                        .group_hover("menu-row", |s| s.text_color(rgb(theme::ZINC_50_HEX)))
                        .child(props.label),
                ),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .items_center()
                .justify_end()
                .gap(px(6.0))
                .when(props.active_dot, |el| {
                    el.child(
                        div()
                            .size(px(6.0))
                            .flex_shrink_0()
                            .rounded(theme::radius_full())
                            .bg(theme::accent_green()),
                    )
                })
                .when_some(props.badge, |el, badge| {
                    el.child(
                        div()
                            .px(px(5.0))
                            .py(px(1.0))
                            .flex_shrink_0()
                            .rounded(px(4.0))
                            .bg(rgb(BADGE_BG))
                            .font_family(assets::MONO_FONT_FAMILY)
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_size(px(10.5))
                            .text_color(rgb(theme::ZINC_200_HEX))
                            .child(badge),
                    )
                })
                .when_some(props.value, |el, val| {
                    let mut txt = div()
                        .min_w_0()
                        .overflow_hidden()
                        .text_ellipsis()
                        .whitespace_nowrap()
                        .text_size(px(13.0))
                        .text_color(value_color)
                        .group_hover("menu-row", |s| s.text_color(rgb(theme::ZINC_100_HEX)));
                    if props.value_mono {
                        txt = txt.font_family(assets::MONO_FONT_FAMILY);
                    }
                    el.child(txt.child(val))
                })
                .when(props.chevron, |el| {
                    el.child(assets::icon(
                        assets::ICON_CHEVRON_RIGHT,
                        14.0,
                        theme::text_muted(),
                    ))
                }),
        )
}

#[derive(Clone, Copy)]
pub(crate) enum ChoiceLeading {
    None,
    Icon(&'static str),
    Flag(FlagCode),
}

pub(crate) fn choice_row(
    id: impl Into<ElementId>,
    leading: ChoiceLeading,
    label: impl Into<SharedString>,
    selected: bool,
    focused: bool,
) -> Stateful<gpui::Div> {
    let bg = if selected {
        rgb(ROW_SELECTED_BG).into()
    } else if focused {
        rgb(ROW_HOVER_BG).into()
    } else {
        gpui::transparent_black()
    };

    div()
        .id(id)
        .w_full()
        .min_w_0()
        .h(px(40.0))
        .flex_shrink_0()
        .px(px(10.0))
        .gap(px(8.0))
        .rounded(px(10.0))
        .border_1()
        .border_color(if focused {
            rgb(ROW_FOCUS_BORDER).into()
        } else {
            gpui::transparent_black()
        })
        .bg(bg)
        .hover(|s| {
            s.bg(if selected {
                rgb(ROW_SELECTED_BG)
            } else {
                rgb(ROW_HOVER_BG)
            })
        })
        .flex()
        .items_center()
        .justify_between()
        .cursor_pointer()
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .items_center()
                .gap(px(10.0))
                .map(|el| match leading {
                    ChoiceLeading::None => el,
                    ChoiceLeading::Icon(path) => el.child(assets::icon(
                        path,
                        16.0,
                        if selected {
                            rgb(theme::ZINC_50_HEX).into()
                        } else {
                            theme::text_secondary()
                        },
                    )),
                    ChoiceLeading::Flag(code) => el.child(render_flag(code)),
                })
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .overflow_hidden()
                        .text_ellipsis()
                        .whitespace_nowrap()
                        .font_weight(if selected {
                            FontWeight::MEDIUM
                        } else {
                            FontWeight::NORMAL
                        })
                        .text_size(px(13.5))
                        .text_color(if selected {
                            rgb(theme::ZINC_50_HEX)
                        } else {
                            rgb(theme::ZINC_200_HEX)
                        })
                        .child(label.into()),
                ),
        )
        .when(selected, |row| {
            row.child(assets::icon(
                assets::ICON_CHECK,
                15.0,
                theme::accent_green(),
            ))
        })
}

pub(crate) fn segmented_stepper(
    label: &'static str,
    focused: bool,
    minus_btn: Stateful<gpui::Div>,
    center_btn: Stateful<gpui::Div>,
    plus_btn: Stateful<gpui::Div>,
) -> impl IntoElement {
    div()
        .w_full()
        .h(px(40.0))
        .px(px(10.0))
        .rounded(px(10.0))
        .border_1()
        .border_color(if focused {
            rgb(ROW_FOCUS_BORDER).into()
        } else {
            gpui::transparent_black()
        })
        .bg(if focused {
            rgb(ROW_HOVER_BG).into()
        } else {
            gpui::transparent_black()
        })
        .flex()
        .items_center()
        .justify_between()
        .child(
            div()
                .font_weight(FontWeight::MEDIUM)
                .text_size(px(13.5))
                .text_color(rgb(theme::ZINC_100_HEX))
                .child(label),
        )
        .child(
            div()
                .flex()
                .items_center()
                .rounded(px(8.0))
                .bg(rgb(STEPPER_BG))
                .border_1()
                .border_color(rgb(STEPPER_BORDER))
                .overflow_hidden()
                .child(minus_btn)
                .child(div().w(px(1.0)).h(px(28.0)).bg(rgb(STEPPER_BORDER)))
                .child(center_btn)
                .child(div().w(px(1.0)).h(px(28.0)).bg(rgb(STEPPER_BORDER)))
                .child(plus_btn),
        )
}

pub(crate) fn stepper_segment(
    id: impl Into<ElementId>,
    text: impl Into<SharedString>,
    highlight: bool,
) -> Stateful<gpui::Div> {
    div()
        .id(id)
        .px(px(10.0))
        .h(px(28.0))
        .flex()
        .items_center()
        .justify_center()
        .hover(|s| s.bg(rgb(ROW_HOVER_BG)))
        .cursor_pointer()
        .font_family(assets::MONO_FONT_FAMILY)
        .text_size(px(12.0))
        .text_color(if highlight {
            theme::accent_green()
        } else {
            rgb(theme::ZINC_200_HEX).into()
        })
        .child(text.into())
}
