//! Tela inicial (Home) e navegador de biblioteca de pastas no padrão visual original do Nixo.

mod browser;
mod header;
mod thumbnails;

use std::path::{Path, PathBuf};
use std::time::Instant;

use gpui::{
    Context, InteractiveElement, IntoElement, MouseButton, ObjectFit, ParentElement, ScrollHandle,
    StatefulInteractiveElement, Styled, Window, div, img, point, prelude::*, px,
};
use nixo_core::PlayerCommand;
use nixo_shared::scanner::BackgroundScanner;

use self::thumbnails::ThumbnailManager;

use crate::assets;
use crate::player::NixoGpuiPlayer;
use crate::theme;
use crate::toast::ToastIcon;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NavDirection {
    Forward,
    Backward,
}

#[derive(Clone, Copy, Debug)]
pub struct NavTransition {
    start: Instant,
    direction: NavDirection,
    duration_secs: f32,
}

impl NavTransition {
    pub fn forward() -> Self {
        Self {
            start: Instant::now(),
            direction: NavDirection::Forward,
            duration_secs: 0.20,
        }
    }

    pub fn backward() -> Self {
        Self {
            start: Instant::now(),
            direction: NavDirection::Backward,
            duration_secs: 0.20,
        }
    }

    /// Retorna `(offset_x, opacity, finished)` com a curva cúbica ease-out original do Nixo.
    pub fn sample(&self) -> (f32, f32, bool) {
        let elapsed = self.start.elapsed().as_secs_f32();
        if elapsed >= self.duration_secs {
            return (0.0, 1.0, true);
        }
        let progress = (elapsed / self.duration_secs).clamp(0.0, 1.0);
        let ease = 1.0 - (1.0 - progress).powi(3);
        let sign = match self.direction {
            NavDirection::Forward => 1.0,
            NavDirection::Backward => -1.0,
        };
        let offset_x = (1.0 - ease) * 36.0 * sign;
        let opacity = 0.35 + 0.65 * ease;
        (offset_x, opacity, false)
    }
}

pub struct HomeState {
    pub scanner: BackgroundScanner,
    pub thumbnails: ThumbnailManager,
    pub current_path: Option<PathBuf>,
    pub history: Vec<PathBuf>,
    pub selected_index: usize,
    pub keyboard_nav_active: bool,
    pub lang_dropdown_open: bool,
    pub lang_dropdown_opened_at: Instant,
    pub transition: Option<NavTransition>,
    pub scroll_handle: ScrollHandle,
    pub scroll_target_y: Option<f32>,
}

impl HomeState {
    pub fn new() -> Self {
        Self {
            scanner: BackgroundScanner::new(),
            thumbnails: ThumbnailManager::new(),
            current_path: None,
            history: Vec::new(),
            selected_index: 0,
            keyboard_nav_active: false,
            lang_dropdown_open: false,
            lang_dropdown_opened_at: Instant::now(),
            transition: None,
            scroll_handle: ScrollHandle::new(),
            scroll_target_y: None,
        }
    }

    pub fn navigate_to(&mut self, path: PathBuf) {
        if let Some(curr) = self.current_path.take() {
            self.history.push(curr);
        }
        self.current_path = Some(path);
        self.selected_index = 0;
        self.lang_dropdown_open = false;
        self.transition = Some(NavTransition::forward());
        self.scroll_target_y = None;
        self.scroll_handle.set_offset(point(px(0.0), px(0.0)));
    }

    pub fn go_back(&mut self) -> bool {
        self.lang_dropdown_open = false;
        if let Some(prev) = self.history.pop() {
            self.current_path = Some(prev);
            self.selected_index = 0;
            self.transition = Some(NavTransition::backward());
            self.scroll_target_y = None;
            self.scroll_handle.set_offset(point(px(0.0), px(0.0)));
            true
        } else if self.current_path.is_some() {
            self.current_path = None;
            self.selected_index = 0;
            self.transition = Some(NavTransition::backward());
            self.scroll_target_y = None;
            self.scroll_handle.set_offset(point(px(0.0), px(0.0)));
            true
        } else {
            false
        }
    }

    pub fn go_root(&mut self) {
        if self.current_path.is_some() {
            self.transition = Some(NavTransition::backward());
        }
        self.current_path = None;
        self.history.clear();
        self.selected_index = 0;
        self.lang_dropdown_open = false;
        self.scroll_target_y = None;
        self.scroll_handle.set_offset(point(px(0.0), px(0.0)));
    }

    /// Define o alvo de rolagem suave centralizando o item selecionado na viewport (como no `Align::Center` original).
    pub fn ensure_selected_visible(&mut self, media_folders: &[PathBuf]) {
        let viewport_h = f32::from(self.scroll_handle.bounds().size.height);
        if viewport_h <= 1.0 {
            return;
        }
        let max_scroll = f32::from(self.scroll_handle.max_offset().height).max(0.0);

        let (item_top, item_bottom) = if let Some(path) = self.current_path.clone() {
            let content = self.scanner.get_or_request(&path);
            let subdirs_len = content.subdirs.len();
            if self.selected_index < subdirs_len {
                let header_h = 46.0;
                let top = header_h + self.selected_index as f32 * 72.0;
                (top, top + 64.0)
            } else {
                let subdirs_block = if subdirs_len > 0 {
                    46.0 + subdirs_len as f32 * 72.0 + 48.0
                } else {
                    0.0
                };
                let file_idx = self.selected_index - subdirs_len;
                let top = subdirs_block + file_idx as f32 * 108.0;
                (top, top + 100.0)
            }
        } else if !media_folders.is_empty() {
            let header_h = 46.0;
            let top = header_h + self.selected_index as f32 * 86.0;
            (top, top + 76.0)
        } else {
            return;
        };

        let item_center = (item_top + item_bottom) * 0.5;
        let target_scroll = (item_center - viewport_h * 0.5).clamp(0.0, max_scroll);
        self.scroll_target_y = Some(target_scroll);
    }

    /// Avança a interpolação suave do scroll (chamado no tick de 60 FPS).
    /// Retorna `true` se houve alteração na posição do scroll.
    pub fn tick_smooth_scroll(&mut self, dt: f32) -> bool {
        let Some(target) = self.scroll_target_y else {
            return false;
        };
        let max_scroll = f32::from(self.scroll_handle.max_offset().height).max(0.0);
        let clamped_target = target.clamp(0.0, max_scroll);
        let current = (-f32::from(self.scroll_handle.offset().y)).max(0.0);
        let diff = clamped_target - current;

        if diff.abs() < 0.5 {
            self.scroll_handle
                .set_offset(point(px(0.0), px(-clamped_target)));
            self.scroll_target_y = None;
        } else {
            let factor = 1.0 - (-14.0 * dt).exp();
            let next = (current + diff * factor).clamp(0.0, max_scroll);
            self.scroll_handle.set_offset(point(px(0.0), px(-next)));
        }
        true
    }

    pub fn breadcrumbs(&self) -> Vec<PathBuf> {
        let mut crumbs = self.history.clone();
        if let Some(curr) = &self.current_path {
            crumbs.push(curr.clone());
        }
        crumbs
    }

    pub fn total_items(&mut self, media_folders: &[PathBuf]) -> usize {
        if let Some(path) = self.current_path.clone() {
            let content = self.scanner.get_or_request(&path);
            content.subdirs.len() + content.files.len()
        } else {
            media_folders.len()
        }
    }
}

impl NixoGpuiPlayer {
    pub(crate) fn open_add_folder_dialog(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: false,
            directories: true,
            multiple: true,
            prompt: Some("Selecionar pasta de mídia".into()),
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(folders))) = rx.await {
                let _ = this.update(cx, |player, cx| {
                    let mut added = false;
                    for folder in folders {
                        if !player.media_folders.contains(&folder) {
                            player.media_folders.push(folder.clone());
                            player.home_state.scanner.invalidate(&folder);
                            added = true;
                        }
                    }
                    if added {
                        player.persist_settings();
                        cx.notify();
                    }
                });
            }
        })
        .detach();
    }

    pub(crate) fn remove_media_folder(&mut self, folder: &Path, cx: &mut Context<Self>) {
        let name = folder
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("Pasta")
            .to_string();
        self.media_folders.retain(|f| f != folder);
        if self.home_state.selected_index >= self.media_folders.len() {
            self.home_state.selected_index = self.media_folders.len().saturating_sub(1);
        }
        self.persist_settings();
        let msg = format!("{}: {}", self.t().toast_folder_removed, name);
        self.show_toast(ToastIcon::Trash, msg, cx);
    }

    pub(crate) fn activate_home_folder_only(&mut self, cx: &mut Context<Self>) {
        let idx = self.home_state.selected_index;
        if let Some(path) = self.home_state.current_path.clone() {
            let content = self.home_state.scanner.get_or_request(&path);
            if idx < content.subdirs.len() {
                let target = content.subdirs[idx].path.clone();
                self.home_state.navigate_to(target);
                cx.notify();
            }
        } else if let Some(folder) = self.media_folders.get(idx).cloned() {
            self.home_state.navigate_to(folder);
            cx.notify();
        }
    }

    pub(crate) fn activate_home_selection(&mut self, cx: &mut Context<Self>) {
        let idx = self.home_state.selected_index;
        if let Some(path) = self.home_state.current_path.clone() {
            let content = self.home_state.scanner.get_or_request(&path);
            if idx < content.subdirs.len() {
                let target = content.subdirs[idx].path.clone();
                self.home_state.navigate_to(target);
                cx.notify();
            } else {
                let file_idx = idx - content.subdirs.len();
                if let Some(item) = content.files.get(file_idx) {
                    self.dispatch(PlayerCommand::LoadFile(item.path.clone()), cx);
                }
            }
        } else if let Some(folder) = self.media_folders.get(idx).cloned() {
            self.home_state.navigate_to(folder);
            cx.notify();
        }
    }

    pub(crate) fn render_home_view(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        self.home_state.scanner.poll();
        self.home_state.thumbnails.poll(window, cx);

        let (offset_x, opacity) = if let Some(tr) = self.home_state.transition {
            let (ox, op, done) = tr.sample();
            if done {
                self.home_state.transition = None;
            }
            (ox, op)
        } else {
            (0.0, 1.0)
        };

        let body = if let Some(current) = self.home_state.current_path.clone() {
            self.render_browser_view(&current, cx).into_any_element()
        } else {
            self.render_folders_view(cx).into_any_element()
        };

        let animated_body = div()
            .w_full()
            .relative()
            .left(px(offset_x))
            .opacity(opacity)
            .child(body);

        div()
            .size_full()
            .relative()
            .bg(theme::bg_base())
            .flex()
            .flex_col()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    if this.home_state.lang_dropdown_open {
                        this.home_state.lang_dropdown_open = false;
                        cx.notify();
                    }
                }),
            )
            .child(self.render_home_header(cx))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .relative()
                    .child(
                        div()
                            .id("home-scroll-area")
                            .size_full()
                            .overflow_y_scroll()
                            .track_scroll(&self.home_state.scroll_handle)
                            .on_scroll_wheel(cx.listener(|this, _, _, cx| {
                                this.home_state.scroll_target_y = None;
                                if this.home_state.keyboard_nav_active {
                                    this.home_state.keyboard_nav_active = false;
                                    cx.notify();
                                }
                            }))
                            .px(px(28.0))
                            .pt(px(14.0))
                            .pb(px(28.0))
                            .child(animated_body),
                    )
                    .when_some(
                        render_scrollbar(&self.home_state.scroll_handle),
                        |el, bar| el.child(bar),
                    ),
            )
            .when(
                self.home_state.lang_dropdown_open && self.home_state.current_path.is_none(),
                |root| root.child(self.render_language_dropdown(cx)),
            )
    }

    fn render_folders_view(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.t();
        if self.media_folders.is_empty() {
            return div()
                .w_full()
                .pt(px(88.0))
                .flex()
                .flex_col()
                .items_center()
                .justify_center()
                .gap_3()
                .child(
                    img(assets::IMG_FOLDER_3D)
                        .w(px(76.0))
                        .h(px(68.0))
                        .object_fit(ObjectFit::Contain),
                )
                .child(
                    div()
                        .mt_2()
                        .text_size(theme::text_section())
                        .text_color(theme::text_primary())
                        .child(t.empty_hero_title),
                )
                .child(
                    div()
                        .max_w(px(480.0))
                        .text_center()
                        .text_size(theme::text_body())
                        .text_color(theme::text_secondary())
                        .child(t.empty_hero_subtitle),
                )
                .child(
                    div()
                        .id("hero-add-folder")
                        .mt_3()
                        .px_4()
                        .py_2()
                        .rounded(theme::radius_md())
                        .bg(theme::surface_med())
                        .hover(|s| s.bg(theme::surface_high()))
                        .flex()
                        .items_center()
                        .gap_2()
                        .text_size(theme::text_sm())
                        .text_color(theme::text_primary())
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.open_add_folder_dialog(cx);
                        }))
                        .child(assets::icon(
                            assets::ICON_FOLDER_PLUS,
                            16.0,
                            theme::text_primary(),
                        ))
                        .child(t.empty_folders_action),
                );
        }

        let folders = self.media_folders.clone();
        let selected = self.home_state.selected_index;
        let kb_active = self.home_state.keyboard_nav_active;

        let mut list = div().w_full().flex().flex_col().gap(px(10.0)).child(
            div()
                .pt(px(16.0))
                .pb(px(8.0))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_size(px(21.0))
                .text_color(gpui::rgb(0xffffff))
                .child(t.folders_title),
        );

        for (idx, folder) in folders.into_iter().enumerate() {
            let count = self.home_state.scanner.get_folder_count(&folder);
            let count_label = t.folder_items_count(count.as_ref());
            let title = folder
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| t.header_folder_fallback.to_string());
            let display_path = format_folder_display_path(&folder);
            let is_selected = kb_active && selected == idx;
            let folder_open = folder.clone();
            let folder_rm = folder;

            list = list.child(
                div()
                    .id(("folder-row", idx))
                    .group("folder-row")
                    .w_full()
                    .h(px(76.0))
                    .px(px(18.0))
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
                        this.home_state.navigate_to(folder_open.clone());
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
                                    .w(px(50.0))
                                    .h(px(44.0))
                                    .object_fit(ObjectFit::Contain)
                                    .flex_shrink_0(),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .overflow_hidden()
                                    .flex()
                                    .flex_col()
                                    .gap_0p5()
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
                                            .group_hover("folder-row", |s| {
                                                s.text_color(theme::text_primary())
                                            })
                                            .child(title),
                                    )
                                    .child(
                                        div()
                                            .w_full()
                                            .overflow_hidden()
                                            .text_ellipsis()
                                            .whitespace_nowrap()
                                            .text_size(px(13.5))
                                            .text_color(theme::text_muted())
                                            .child(display_path),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_4()
                            .child(
                                div()
                                    .text_size(px(14.0))
                                    .text_color(theme::text_muted())
                                    .child(count_label),
                            )
                            .child(
                                div()
                                    .id(("folder-rm", idx))
                                    .size(px(28.0))
                                    .rounded(theme::radius_sm())
                                    .hover(|s| s.bg(theme::danger_surface()))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .cursor_pointer()
                                    .on_mouse_down(MouseButton::Left, |_, _, cx| {
                                        cx.stop_propagation();
                                    })
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.remove_media_folder(&folder_rm, cx);
                                    }))
                                    .child(assets::icon(assets::ICON_X, 15.0, theme::text_muted())),
                            ),
                    ),
            );
        }

        list
    }
}

fn render_scrollbar(handle: &ScrollHandle) -> Option<impl IntoElement> {
    let viewport_h = f32::from(handle.bounds().size.height);
    let max_scroll = f32::from(handle.max_offset().height);
    if viewport_h <= 1.0 || max_scroll <= 1.0 {
        return None;
    }
    let content_h = viewport_h + max_scroll;
    let thumb_h = ((viewport_h / content_h) * viewport_h).clamp(32.0, viewport_h - 12.0);
    let scroll_y = (-f32::from(handle.offset().y)).clamp(0.0, max_scroll);
    let ratio = scroll_y / max_scroll;
    let track_travel = (viewport_h - thumb_h - 12.0).max(0.0);
    let thumb_top = 6.0 + ratio * track_travel;

    Some(
        div()
            .absolute()
            .top(px(thumb_top))
            .right_0()
            .w(px(5.0))
            .h(px(thumb_h))
            .rounded(theme::radius_full())
            .bg(theme::surface_high())
            .opacity(0.8),
    )
}

fn format_folder_display_path(folder: &Path) -> String {
    let path_str = folder.to_string_lossy();
    if let Some(parent) = folder.parent() {
        let p_str = parent.to_string_lossy();
        if p_str.ends_with(":\\") || p_str == "/" || p_str.is_empty() {
            path_str.to_string()
        } else {
            p_str.to_string()
        }
    } else {
        path_str.to_string()
    }
}
