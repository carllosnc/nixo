//! Cabeçalho da Home (logo, breadcrumbs e dropdown de idioma) no padrão visual original do Nixo.

use gpui::{
    Context, InteractiveElement, IntoElement, MouseButton, ObjectFit, ParentElement,
    StatefulInteractiveElement, Styled, div, img, prelude::*, px,
};
use nixo_shared::i18n::Language;

use crate::assets;
use crate::player::NixoGpuiPlayer;
use crate::theme;

impl NixoGpuiPlayer {
    pub(super) fn render_home_header(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.t();
        let left_nav = if let Some(curr) = &self.home_state.current_path {
            let crumbs = self.home_state.breadcrumbs();
            let mut row = div()
                .flex()
                .items_center()
                .gap_2()
                .child(
                    header_icon_btn("home-btn-back", assets::ICON_ARROW_LEFT).on_click(
                        cx.listener(|this, _, _, cx| {
                            this.home_state.go_back();
                            cx.notify();
                        }),
                    ),
                )
                .child(
                    div()
                        .id("crumb-root")
                        .ml_1()
                        .text_size(theme::text_body())
                        .text_color(theme::text_secondary())
                        .hover(|s| s.text_color(theme::text_primary()))
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.home_state.go_root();
                            cx.notify();
                        }))
                        .child(t.header_home),
                );

            for (idx, crumb) in crumbs.into_iter().enumerate() {
                let is_current = curr == &crumb;
                let raw_name = crumb
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or(t.header_folder_fallback);
                let name = truncate_breadcrumb(raw_name, 22);
                let target = crumb.clone();
                row = row
                    .child(assets::icon(
                        assets::ICON_CHEVRON_RIGHT,
                        13.0,
                        theme::text_muted(),
                    ))
                    .child(
                        div()
                            .id(("crumb", idx))
                            .text_size(theme::text_body())
                            .text_color(if is_current {
                                theme::text_primary()
                            } else {
                                theme::text_secondary()
                            })
                            .hover(|s| s.text_color(theme::text_primary()))
                            .cursor_pointer()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if !is_current {
                                    this.home_state.navigate_to(target.clone());
                                    cx.notify();
                                }
                            }))
                            .child(name),
                    );
            }
            row.into_any_element()
        } else {
            div()
                .id("home-brand-logo")
                .h(px(38.0))
                .flex()
                .items_center()
                .opacity(0.75)
                .hover(|s| s.opacity(1.0))
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.home_state.go_root();
                    cx.notify();
                }))
                .child(
                    img(assets::IMG_LOGO)
                        .h(px(24.0))
                        .object_fit(ObjectFit::Contain),
                )
                .into_any_element()
        };

        let right_actions = if self.home_state.current_path.is_none() {
            div()
                .flex()
                .items_center()
                .gap(px(6.0))
                .child(
                    header_icon_btn("home-lang-btn", assets::ICON_LANGUAGES)
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.home_state.lang_dropdown_open =
                                !this.home_state.lang_dropdown_open;
                            if this.home_state.lang_dropdown_open {
                                this.home_state.lang_dropdown_opened_at = std::time::Instant::now();
                            }
                            cx.notify();
                        })),
                )
                .child(
                    header_icon_btn("home-add-folder", assets::ICON_FOLDER_PLUS)
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.open_add_folder_dialog(cx);
                        })),
                )
                .child(
                    header_icon_btn("home-open-file", assets::ICON_FILE)
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.open_file_dialog(cx);
                        })),
                )
        } else {
            div()
        };

        div()
            .w_full()
            .px(px(28.0))
            .pt(px(18.0))
            .flex()
            .flex_col()
            .child(
                div()
                    .w_full()
                    .pb(px(14.0))
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(left_nav)
                    .child(right_actions),
            )
            .child(div().w_full().h(px(1.0)).bg(gpui::rgba(0xffffff14)))
    }

    pub(super) fn render_language_dropdown(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let p = (self
            .home_state
            .lang_dropdown_opened_at
            .elapsed()
            .as_secs_f32()
            / 0.14)
            .clamp(0.0, 1.0);
        let ease = 1.0 - (1.0 - p).powi(3);
        let top_y = 64.0 - (1.0 - ease) * 8.0;

        let mut col = div()
            .id("home-lang-dropdown")
            .absolute()
            .top(px(top_y))
            .right(px(116.0))
            .w(px(172.0))
            .p_1p5()
            .rounded(theme::radius_md())
            .bg(theme::surface_med())
            .shadow_lg()
            .opacity(ease)
            .flex()
            .flex_col()
            .gap_1()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation());

        for (idx, lang) in Language::ALL.into_iter().enumerate() {
            let active = self.language == lang;
            col = col.child(
                div()
                    .id(("lang-opt", idx))
                    .px_2p5()
                    .py_1p5()
                    .rounded(theme::radius_sm())
                    .bg(if active {
                        theme::surface_high()
                    } else {
                        gpui::transparent_black()
                    })
                    .hover(|s| s.bg(theme::surface_high()))
                    .flex()
                    .items_center()
                    .justify_between()
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.language = lang;
                        this.home_state.lang_dropdown_open = false;
                        this.persist_settings();
                        cx.notify();
                    }))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .child(
                                gpui::svg()
                                    .path(assets::flag_path(lang.flag()))
                                    .w(px(18.0))
                                    .h(px(12.0)),
                            )
                            .child(
                                div()
                                    .text_size(theme::text_sm())
                                    .text_color(theme::text_primary())
                                    .child(lang.display_name()),
                            ),
                    )
                    .when(active, |el| {
                        el.child(assets::icon(
                            assets::ICON_CHECK,
                            14.0,
                            theme::accent_green(),
                        ))
                    }),
            );
        }

        col
    }
}

fn header_icon_btn(id: &'static str, icon_path: &'static str) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .size(px(38.0))
        .rounded(theme::radius_full())
        .bg(theme::surface_med())
        .hover(|s| s.bg(theme::surface_high()))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .child(assets::icon(icon_path, 17.0, theme::text_secondary()))
}

fn truncate_breadcrumb(name: &str, max_chars: usize) -> String {
    let mut chars = name.chars();
    let prefix: String = chars.by_ref().take(max_chars).collect();
    if chars.next().is_some() {
        format!("{prefix}…")
    } else {
        prefix
    }
}
