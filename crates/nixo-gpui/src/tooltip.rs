//! Componente de Tooltip nativo do Nixo GPUI com suporte opcional a badge de atalho.

use gpui::{
    AnyView, App, Context, IntoElement, ParentElement, Render, SharedString, Styled, Window, div,
    prelude::*, px, rgb,
};

use crate::assets;
use crate::theme;

/// Tooltip flutuante seguindo o Nixo Neutral Design System.
pub struct NixoTooltip {
    label: SharedString,
    shortcut: Option<&'static str>,
}

impl Render for NixoTooltip {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .items_center()
            .gap(px(8.0))
            .px(px(10.0))
            .py(px(5.0))
            .rounded(px(8.0))
            .bg(rgb(theme::ZINC_900_HEX))
            .border_1()
            .border_color(rgb(theme::ZINC_800_HEX))
            .shadow_md()
            .child(
                div()
                    .whitespace_nowrap()
                    .text_size(px(12.0))
                    .text_color(rgb(theme::ZINC_100_HEX))
                    .child(self.label.clone()),
            )
            .when_some(self.shortcut, |el, key| {
                el.child(
                    div()
                        .px(px(5.0))
                        .py(px(1.5))
                        .rounded(px(4.0))
                        .bg(rgb(theme::ZINC_850_HEX))
                        .border_1()
                        .border_color(rgb(theme::ZINC_700_HEX))
                        .font_family(assets::MONO_FONT_FAMILY)
                        .text_size(px(10.0))
                        .text_color(rgb(theme::ZINC_400_HEX))
                        .child(key),
                )
            })
    }
}

/// Constrói o closure esperado por `StatefulInteractiveElement::tooltip`.
pub fn nixo_tooltip(
    label: impl Into<SharedString>,
    shortcut: Option<&'static str>,
) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let label = label.into();
    move |_window: &mut Window, cx: &mut App| {
        let label = label.clone();
        cx.new(|_| NixoTooltip { label, shortcut }).into()
    }
}
