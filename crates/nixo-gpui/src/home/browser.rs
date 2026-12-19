//! Navegador de subpastas e arquivos de mídia no padrão visual original do Nixo.

use std::path::Path;

use gpui::{
    Context, InteractiveElement, IntoElement, ObjectFit, ParentElement, StatefulInteractiveElement,
    Styled, div, img, prelude::*, px, relative, rgba,
};
use nixo_core::PlayerCommand;
use nixo_shared::scanner::{MediaItem, MediaKind};

use super::thumbnails::parse_resolution_from_name;
use crate::assets;
use crate::player::NixoGpuiPlayer;
use crate::theme;

impl NixoGpuiPlayer {
    pub(super) fn render_browser_view(
        &mut self,
        current: &Path,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let content = self.home_state.scanner.get_or_request(current);
        let selected = self.home_state.selected_index;
        let kb_active = self.home_state.keyboard_nav_active;
        let t = self.t();

        if content.is_loading {
            return div()
                .w_full()
                .py_12()
                .flex()
                .justify_center()
                .text_size(theme::text_body())
                .text_color(theme::text_secondary())
                .child(t.loading_folder);
        }

        let mut col = div().w_full().flex().flex_col().gap(px(8.0));

        let scroll_y = (-f32::from(self.home_state.scroll_handle.offset().y)).max(0.0);
        let raw_vp_h = f32::from(self.home_state.scroll_handle.bounds().size.height);
        let viewport_h = if raw_vp_h <= 1.0 { 1200.0 } else { raw_vp_h };
        let overscan = 432.0;
        let vis_top = (scroll_y - overscan).max(0.0);
        let vis_bottom = scroll_y + viewport_h + overscan;

        if content.subdirs.is_empty() && content.files.is_empty() {
            return col.child(
                div()
                    .py_12()
                    .flex()
                    .justify_center()
                    .text_size(theme::text_body())
                    .text_color(theme::text_muted())
                    .child("Nenhum arquivo de mídia encontrado nesta pasta."),
            );
        }

        if !content.subdirs.is_empty() {
            col = col.child(
                div()
                    .pt(px(16.0))
                    .pb(px(6.0))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .text_size(theme::text_section())
                    .text_color(gpui::rgb(0xffffff))
                    .child(t.subfolders_count(content.subdirs.len())),
            );

            let subdirs_y_start = 46.0_f32;
            let first_sub = ((vis_top - subdirs_y_start).max(0.0) / 72.0).floor() as usize;
            let last_sub = (((vis_bottom - subdirs_y_start).max(0.0) / 72.0).ceil() as usize)
                .min(content.subdirs.len());
            let first_sub = first_sub.min(last_sub);

            if first_sub > 0 {
                col = col.child(div().h(px((first_sub as f32 * 72.0 - 8.0).max(0.0))));
            }

            for (idx, sub) in content
                .subdirs
                .iter()
                .enumerate()
                .take(last_sub)
                .skip(first_sub)
            {
                let is_selected = kb_active && selected == idx;
                let target = sub.path.clone();
                col = col.child(
                    div()
                        .id(("subdir-row", idx))
                        .group("subdir-row")
                        .w_full()
                        .h(px(64.0))
                        .px_4()
                        .rounded(theme::radius_md())
                        .bg(if is_selected {
                            theme::surface_card_hover()
                        } else {
                            theme::surface_low()
                        })
                        .hover(|s| s.bg(theme::surface_card_hover()))
                        .when(is_selected, |el| {
                            el.border_1().border_color(theme::accent_green())
                        })
                        .flex()
                        .items_center()
                        .justify_between()
                        .cursor_pointer()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.home_state.keyboard_nav_active = false;
                            this.home_state.navigate_to(target.clone());
                            cx.notify();
                        }))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .overflow_hidden()
                                .flex()
                                .items_center()
                                .gap_4()
                                .child(
                                    img(assets::IMG_FOLDER_3D)
                                        .w(px(46.0))
                                        .h(px(40.0))
                                        .object_fit(ObjectFit::Contain)
                                        .flex_shrink_0(),
                                )
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .overflow_hidden()
                                        .text_ellipsis()
                                        .whitespace_nowrap()
                                        .text_size(px(16.0))
                                        .text_color(if is_selected {
                                            theme::text_primary()
                                        } else {
                                            theme::text_secondary()
                                        })
                                        .group_hover("subdir-row", |s| {
                                            s.text_color(theme::text_primary())
                                        })
                                        .child(sub.name.clone()),
                                ),
                        )
                        .child(assets::icon(
                            assets::ICON_CHEVRON_RIGHT,
                            16.0,
                            theme::text_muted(),
                        )),
                );
            }

            let bottom_subs = content.subdirs.len() - last_sub;
            if bottom_subs > 0 {
                col = col.child(div().h(px((bottom_subs as f32 * 72.0 - 8.0).max(0.0))));
            }
        }

        if !content.files.is_empty() {
            if !content.subdirs.is_empty() {
                col = col.child(
                    div()
                        .pt_4()
                        .pb(px(8.0))
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_size(px(21.0))
                        .text_color(gpui::rgb(0xffffff))
                        .child(format!("Arquivos ({})", content.files.len())),
                );
            }

            let offset = content.subdirs.len();
            let files_y_start = if content.subdirs.is_empty() {
                0.0
            } else {
                46.0 + content.subdirs.len() as f32 * 72.0 + 48.0
            };
            let first_file = ((vis_top - files_y_start).max(0.0) / 108.0).floor() as usize;
            let last_file = (((vis_bottom - files_y_start).max(0.0) / 108.0).ceil() as usize)
                .min(content.files.len());
            let first_file = first_file.min(last_file);

            if first_file > 0 {
                col = col.child(div().h(px((first_file as f32 * 108.0 - 8.0).max(0.0))));
            }

            for (i, item) in content
                .files
                .iter()
                .enumerate()
                .take(last_file)
                .skip(first_file)
            {
                if item.kind == MediaKind::Video {
                    self.home_state.thumbnails.request(&item.path);
                }
                let is_selected = kb_active && selected == offset + i;
                col = col.child(self.render_media_row(offset + i, item, is_selected, cx));
            }

            let bottom_files = content.files.len() - last_file;
            if bottom_files > 0 {
                col = col.child(div().h(px((bottom_files as f32 * 108.0 - 8.0).max(0.0))));
            }
        }

        col
    }

    fn render_media_row(
        &self,
        row_idx: usize,
        item: &MediaItem,
        is_selected: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let history = self.watch_history.get(&item.path);
        let progress = history.map(|h| h.progress()).unwrap_or(0.0);
        let completed = history.is_some_and(|h| h.is_completed());
        let stopped_label = history
            .filter(|h| h.position_secs > 5.0 && !h.is_completed())
            .map(|h| {
                let pct = (h.progress() * 100.0).round() as u32;
                let pos =
                    nixo_core::format_duration(std::time::Duration::from_secs_f64(h.position_secs));
                format!("Parou em {pos} ({pct}%)")
            });
        let ext_badge = item.extension.to_ascii_uppercase();
        let file_path = item.path.clone();

        let thumb_img = self.home_state.thumbnails.get(&item.path);
        let details = self.home_state.thumbnails.get_details(&item.path);
        let duration_label = details.and_then(|d| d.duration_formatted());
        let resolution_label = details
            .and_then(|d| d.resolution_formatted())
            .or_else(|| parse_resolution_from_name(&item.name).map(str::to_string));

        let thumb_box = div()
            .w(px(138.0))
            .h(px(78.0))
            .rounded(theme::radius_sm())
            .bg(theme::surface_med())
            .overflow_hidden()
            .relative()
            .flex_shrink_0()
            .flex()
            .items_center()
            .justify_center()
            .child(if let Some(frame) = thumb_img {
                img(frame)
                    .size_full()
                    .object_fit(ObjectFit::Cover)
                    .into_any_element()
            } else {
                match item.kind {
                    MediaKind::Audio => {
                        assets::icon(assets::ICON_AUDIO, 28.0, theme::text_secondary())
                            .into_any_element()
                    }
                    MediaKind::Video | MediaKind::Directory => img(assets::IMG_VIDEO_CLAPPER)
                        .w(px(40.0))
                        .h(px(40.0))
                        .object_fit(ObjectFit::Contain)
                        .opacity(0.85)
                        .into_any_element(),
                }
            })
            .when(progress > 0.01 && !completed, |box_el| {
                box_el.child(
                    div()
                        .absolute()
                        .left_0()
                        .right_0()
                        .bottom_0()
                        .h(px(3.5))
                        .bg(rgba(0x00000099))
                        .child(
                            div()
                                .h_full()
                                .w(relative(progress))
                                .bg(theme::accent_green()),
                        ),
                )
            });

        div()
            .id(("media-row", row_idx))
            .group("media-row")
            .w_full()
            .h(px(100.0))
            .px_4()
            .rounded(theme::radius_md())
            .bg(if is_selected {
                theme::surface_card_hover()
            } else {
                theme::surface_low()
            })
            .hover(|s| s.bg(theme::surface_card_hover()))
            .when(is_selected, |el| {
                el.border_1().border_color(theme::accent_green())
            })
            .flex()
            .items_center()
            .justify_between()
            .gap_4()
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| {
                this.home_state.keyboard_nav_active = false;
                this.dispatch(PlayerCommand::LoadFile(file_path.clone()), cx);
            }))
            .child(thumb_box)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .child(
                        div()
                            .w_full()
                            .overflow_hidden()
                            .text_ellipsis()
                            .whitespace_nowrap()
                            .text_size(px(16.0))
                            .text_color(if is_selected {
                                theme::text_primary()
                            } else {
                                theme::text_secondary()
                            })
                            .group_hover("media-row", |s| s.text_color(theme::text_primary()))
                            .child(item.name.clone()),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_2()
                            .when(!ext_badge.is_empty(), |el| {
                                el.child(
                                    div()
                                        .px_2()
                                        .py(px(1.5))
                                        .rounded(px(4.0))
                                        .bg(theme::surface_med())
                                        .font_weight(gpui::FontWeight::SEMIBOLD)
                                        .text_size(px(11.5))
                                        .text_color(theme::text_secondary())
                                        .child(ext_badge),
                                )
                            })
                            .when_some(duration_label, |el, dur| {
                                el.child(
                                    div()
                                        .text_size(px(13.5))
                                        .text_color(theme::text_muted())
                                        .child(format!("•  {dur}")),
                                )
                            })
                            .when_some(stopped_label, |el, stopped| {
                                el.child(
                                    div()
                                        .text_size(px(13.5))
                                        .text_color(theme::accent_green())
                                        .child(format!("•  {stopped}")),
                                )
                            })
                            .when(completed, |el| {
                                el.child(
                                    div()
                                        .text_size(px(13.5))
                                        .text_color(theme::accent_green())
                                        .child("•  Assistido"),
                                )
                            })
                            .when_some(resolution_label, |el, res| {
                                el.child(
                                    div()
                                        .text_size(px(13.5))
                                        .text_color(theme::text_muted())
                                        .child(format!("•  {res}")),
                                )
                            }),
                    ),
            )
            .child(
                div()
                    .flex_shrink_0()
                    .text_size(px(14.0))
                    .text_color(theme::text_muted())
                    .child(item.size_formatted.clone()),
            )
    }
}
