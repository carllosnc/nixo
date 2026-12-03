//! Bandeiras vetoriais coloridas nativas em GPUI (`20x14px`) para faixas de áudio,
//! legendas e seletor de idioma.

use gpui::{IntoElement, ParentElement, Styled, div, px, relative, rgb, rgba};
use nixo_core::FlagCode;

use crate::assets;
use crate::theme;

/// Renderiza uma bandeira colorida nítida (20×14px) correspondente ao `FlagCode`.
pub fn render_flag(code: FlagCode) -> impl IntoElement {
    let base = div()
        .w(px(20.0))
        .h(px(14.0))
        .rounded(px(3.0))
        .overflow_hidden()
        .border_1()
        .border_color(rgba(0xffffff24))
        .relative()
        .flex()
        .flex_shrink_0();

    match code {
        FlagCode::Brazil => base
            .bg(rgb(0x009c3b))
            .items_center()
            .justify_center()
            .child(
                div()
                    .w(px(12.0))
                    .h(px(8.0))
                    .rounded(px(2.0))
                    .bg(rgb(0xffdf00))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        div()
                            .size(px(5.5))
                            .rounded(theme::radius_full())
                            .bg(rgb(0x002776)),
                    ),
            ),
        FlagCode::Portugal => base
            .flex_row()
            .child(div().w(relative(0.42)).h_full().bg(rgb(0x046a38)))
            .child(div().flex_1().h_full().bg(rgb(0xda291c)))
            .child(
                div()
                    .absolute()
                    .left(px(5.5))
                    .top(px(4.0))
                    .size(px(5.0))
                    .rounded(theme::radius_full())
                    .bg(rgb(0xffdf00)),
            ),
        FlagCode::USA => base
            .flex_col()
            .bg(rgb(0xffffff))
            .child(div().w_full().h(px(2.0)).bg(rgb(0xb22234)))
            .child(div().w_full().h(px(2.0)).bg(rgb(0xffffff)))
            .child(div().w_full().h(px(2.0)).bg(rgb(0xb22234)))
            .child(div().w_full().h(px(2.0)).bg(rgb(0xffffff)))
            .child(div().w_full().h(px(2.0)).bg(rgb(0xb22234)))
            .child(div().w_full().h(px(2.0)).bg(rgb(0xffffff)))
            .child(div().w_full().h(px(2.0)).bg(rgb(0xb22234)))
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .w(px(9.0))
                    .h(px(7.0))
                    .bg(rgb(0x3c3b6e)),
            ),
        FlagCode::UK => base
            .bg(rgb(0x012169))
            .child(
                div()
                    .absolute()
                    .left(px(7.5))
                    .top_0()
                    .w(px(5.0))
                    .h_full()
                    .bg(rgb(0xffffff)),
            )
            .child(
                div()
                    .absolute()
                    .top(px(4.5))
                    .left_0()
                    .w_full()
                    .h(px(5.0))
                    .bg(rgb(0xffffff)),
            )
            .child(
                div()
                    .absolute()
                    .left(px(8.5))
                    .top_0()
                    .w(px(3.0))
                    .h_full()
                    .bg(rgb(0xc8102e)),
            )
            .child(
                div()
                    .absolute()
                    .top(px(5.5))
                    .left_0()
                    .w_full()
                    .h(px(3.0))
                    .bg(rgb(0xc8102e)),
            ),
        FlagCode::Spain => base
            .flex_col()
            .child(div().w_full().h(relative(0.25)).bg(rgb(0xaa151b)))
            .child(div().w_full().h(relative(0.50)).bg(rgb(0xf1bf00)))
            .child(div().w_full().h(relative(0.25)).bg(rgb(0xaa151b))),
        FlagCode::Japan => base
            .bg(rgb(0xffffff))
            .items_center()
            .justify_center()
            .child(
                div()
                    .size(px(6.5))
                    .rounded(theme::radius_full())
                    .bg(rgb(0xbc002d)),
            ),
        FlagCode::France => base
            .flex_row()
            .child(div().flex_1().h_full().bg(rgb(0x0055a4)))
            .child(div().flex_1().h_full().bg(rgb(0xffffff)))
            .child(div().flex_1().h_full().bg(rgb(0xef4135))),
        FlagCode::Germany => base
            .flex_col()
            .child(div().w_full().flex_1().bg(rgb(0x111111)))
            .child(div().w_full().flex_1().bg(rgb(0xdd0000)))
            .child(div().w_full().flex_1().bg(rgb(0xffce00))),
        FlagCode::Italy => base
            .flex_row()
            .child(div().flex_1().h_full().bg(rgb(0x009246)))
            .child(div().flex_1().h_full().bg(rgb(0xffffff)))
            .child(div().flex_1().h_full().bg(rgb(0xce2b37))),
        FlagCode::SouthKorea => base
            .bg(rgb(0xffffff))
            .items_center()
            .justify_center()
            .child(
                div()
                    .size(px(6.5))
                    .rounded(theme::radius_full())
                    .overflow_hidden()
                    .flex()
                    .flex_col()
                    .child(div().w_full().flex_1().bg(rgb(0xcd2e3a)))
                    .child(div().w_full().flex_1().bg(rgb(0x0047a0))),
            ),
        FlagCode::China => base.bg(rgb(0xde2910)).child(
            div()
                .absolute()
                .top(px(3.0))
                .left(px(3.5))
                .size(px(4.5))
                .rounded(theme::radius_full())
                .bg(rgb(0xffde00)),
        ),
        FlagCode::Russia => base
            .flex_col()
            .child(div().w_full().flex_1().bg(rgb(0xffffff)))
            .child(div().w_full().flex_1().bg(rgb(0x0039a6)))
            .child(div().w_full().flex_1().bg(rgb(0xd52b1e))),
        FlagCode::Generic => base
            .bg(rgb(0x27272a))
            .items_center()
            .justify_center()
            .child(assets::icon(
                assets::ICON_GLOBE,
                10.0,
                rgb(theme::ZINC_400_HEX).into(),
            )),
    }
}
