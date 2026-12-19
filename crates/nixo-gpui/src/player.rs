use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui::{
    Bounds, Context, CursorStyle, FocusHandle, Focusable, InteractiveElement, IntoElement,
    MouseButton, ObjectFit, ParentElement, Pixels, Render, RenderImage, ScrollHandle, Size, Styled,
    Window, div, img, prelude::*, px,
};
use image::{Frame, RgbaImage};
use nixo_core::{MediaBackend, PlaybackState, PlayerCommand, PlayerStatus, Playlist, VideoFit};
use nixo_shared::i18n::{Language, Translations};
use nixo_shared::settings::{SettingsStore, WatchHistoryEntry};
use smallvec::smallvec;
use tracing::error;

use crate::home::HomeState;
use crate::popovers::SettingsTab;
use crate::responsive::OsdLayout;
use crate::seekbar::SeekbarState;
use crate::theme;
use crate::toast::{ToastIcon, ToastNotification, render_toast};

const OSD_IDLE_TIMEOUT: Duration = Duration::from_secs(2);
const OSD_FADE_DURATION_SECS: f32 = 0.28;
const FRAME_INTERVAL: Duration = Duration::from_millis(16);

pub struct NixoGpuiPlayer {
    pub(crate) backend: Box<dyn MediaBackend>,
    pub(crate) status: PlayerStatus,
    current_frame: Option<Arc<RenderImage>>,
    last_frame_id: u64,
    pub(crate) last_frame_dims: (u32, u32),
    frames_in_window: u32,
    fps_window_start: Instant,
    pub(crate) measured_fps: f32,
    pub(crate) last_mouse_move: Instant,
    osd_alpha: f32,
    last_tick: Instant,
    pub(crate) seekbar: SeekbarState,
    pub(crate) volume_bounds: Bounds<Pixels>,
    pub(crate) volume_dragging: bool,
    pub(crate) is_mini_player: bool,
    pub(crate) saved_window_size: Option<Size<Pixels>>,
    pub(crate) settings_open: bool,
    pub(crate) settings_tab: SettingsTab,
    pub(crate) settings_opened_at: Instant,
    pub(crate) settings_nav_at: Instant,
    pub(crate) settings_nav_dir: f32,
    pub(crate) settings_focus: usize,
    pub(crate) settings_focus_stack: Vec<usize>,
    pub(crate) settings_kbd_active: bool,
    pub(crate) track_picker_scroll_handle: ScrollHandle,
    pub(crate) playlist_drawer_open: bool,
    pub(crate) playlist_drawer_alpha: f32,
    pub(crate) playlist_drawer_opened_at: Instant,
    pub(crate) playlist_focused_index: usize,
    pub(crate) playlist_scroll_handle: ScrollHandle,
    pub(crate) home_state: HomeState,
    pub(crate) error_banner: Option<String>,
    toast: Option<ToastNotification>,
    pub(crate) settings_store: SettingsStore,
    pub(crate) language: Language,
    pub(crate) always_on_top: bool,
    pub(crate) media_folders: Vec<PathBuf>,
    pub(crate) watch_history: HashMap<PathBuf, WatchHistoryEntry>,
    pub(crate) playlist: Playlist,
    pub(crate) current_file: Option<PathBuf>,
    pub(crate) pending_resume: Option<Duration>,
    pub(crate) last_history_record: Instant,
    ended_handled: bool,
    pub(crate) titlebar_configured: bool,
    focus_handle: FocusHandle,
}

impl NixoGpuiPlayer {
    pub fn new(initial_file: Option<PathBuf>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let (settings_store, settings) = SettingsStore::load_default();
        let mut backend = nixo_engine::create_default_backend();
        backend.set_prefer_bgra(true);
        Self::apply_settings(backend.as_mut(), &settings);

        let mut playlist = Playlist::new();
        playlist.set_repeat_mode(settings.playback.repeat_mode);
        let mut pending_resume = None;
        let mut error_banner = None;

        if let Some(path) = initial_file.as_ref() {
            if let Some(dir) = path.parent() {
                playlist = Playlist::from_folder_with_active(dir, path);
                playlist.set_repeat_mode(settings.playback.repeat_mode);
            }
            if let Some(entry) = settings.watch_history.get(path)
                && entry.position_secs > 5.0
                && !entry.is_completed()
            {
                pending_resume = Some(Duration::from_secs_f64(entry.position_secs));
            }
            if let Err(err) = backend.execute(PlayerCommand::LoadFile(path.clone())) {
                error!("Erro ao carregar arquivo inicial: {err}");
                error_banner = Some(err.to_string());
            }
        }

        let status = backend.status();
        let focus_handle = cx.focus_handle();
        window.focus(&focus_handle);

        cx.spawn(async move |this, cx| {
            let mut interval = FRAME_INTERVAL;
            loop {
                cx.background_executor().timer(interval).await;
                let next_interval = this.update(cx, |player, cx| player.tick_state(cx));
                match next_interval {
                    Ok(next) => interval = next,
                    Err(_) => break,
                }
            }
        })
        .detach();

        Self {
            backend,
            status,
            current_frame: None,
            last_frame_id: 0,
            last_frame_dims: (0, 0),
            frames_in_window: 0,
            fps_window_start: Instant::now(),
            measured_fps: 0.0,
            last_mouse_move: Instant::now(),
            osd_alpha: 1.0,
            last_tick: Instant::now(),
            seekbar: SeekbarState::default(),
            volume_bounds: Bounds::default(),
            volume_dragging: false,
            is_mini_player: false,
            saved_window_size: None,
            settings_open: false,
            settings_tab: SettingsTab::Main,
            settings_opened_at: Instant::now(),
            settings_nav_at: Instant::now(),
            settings_nav_dir: 0.0,
            settings_focus: 0,
            settings_focus_stack: Vec::new(),
            settings_kbd_active: false,
            track_picker_scroll_handle: ScrollHandle::new(),
            playlist_drawer_open: false,
            playlist_drawer_alpha: 0.0,
            playlist_drawer_opened_at: Instant::now(),
            playlist_focused_index: 0,
            playlist_scroll_handle: ScrollHandle::new(),
            home_state: HomeState::new(),
            error_banner,
            toast: None,
            settings_store,
            language: settings.language,
            always_on_top: settings.window.always_on_top,
            media_folders: settings.library.folders,
            watch_history: settings.watch_history,
            playlist,
            current_file: initial_file,
            pending_resume,
            last_history_record: Instant::now(),
            ended_handled: false,
            titlebar_configured: false,
            focus_handle,
        }
    }

    fn tick_state(&mut self, cx: &mut Context<Self>) -> Duration {
        let dt = self.last_tick.elapsed().as_secs_f32().clamp(0.0, 0.1);
        self.last_tick = Instant::now();

        let prev_state = self.status.state;
        let prev_pos = self.status.position;
        let prev_dur = self.status.duration;
        self.status = self.backend.status();
        let status_changed = self.status.state != prev_state
            || self.status.position != prev_pos
            || self.status.duration != prev_dur;

        let scroll_moved = self.home_state.tick_smooth_scroll(dt);
        let nav_animating = self.home_state.transition.is_some();

        let prev_osd_alpha = self.osd_alpha;
        let target_alpha = if self.should_show_osd() { 1.0 } else { 0.0 };
        let step = dt / OSD_FADE_DURATION_SECS;
        if self.osd_alpha < target_alpha {
            self.osd_alpha = (self.osd_alpha + step).min(target_alpha);
        } else if self.osd_alpha > target_alpha {
            self.osd_alpha = (self.osd_alpha - step).max(target_alpha);
        }
        let osd_changed = (self.osd_alpha - prev_osd_alpha).abs() > f32::EPSILON;

        let prev_pl_alpha = self.playlist_drawer_alpha;
        let pl_target = if self.playlist_drawer_open && !self.is_mini_player {
            1.0
        } else {
            0.0
        };
        if self.playlist_drawer_alpha < pl_target {
            self.playlist_drawer_alpha = (self.playlist_drawer_alpha + dt / 0.19).min(pl_target);
        } else if self.playlist_drawer_alpha > pl_target {
            self.playlist_drawer_alpha = (self.playlist_drawer_alpha - dt / 0.15).max(pl_target);
        }
        let pl_changed = (self.playlist_drawer_alpha - prev_pl_alpha).abs() > f32::EPSILON;

        if let Some(target) = self.pending_resume
            && self.status.state != PlaybackState::Stopped
            && self.status.duration >= Duration::from_secs(3)
        {
            self.pending_resume = None;
            self.dispatch(PlayerCommand::Seek(target), cx);
            let secs = target.as_secs();
            self.show_toast(
                ToastIcon::Play,
                format!("Retomando de {:02}:{:02}", secs / 60, secs % 60),
                cx,
            );
        }

        if self.status.state == PlaybackState::Playing
            && self.last_history_record.elapsed() >= Duration::from_secs(5)
        {
            self.record_current_playback();
        }

        if self.status.state == PlaybackState::Ended {
            if !self.ended_handled {
                self.ended_handled = true;
                self.handle_playback_ended(cx);
            }
        } else {
            self.ended_handled = false;
        }

        let mut toast_expired = false;
        if self
            .toast
            .as_ref()
            .is_some_and(ToastNotification::is_expired)
        {
            self.toast = None;
            toast_expired = true;
        }

        let is_playing = self.status.state == PlaybackState::Playing;
        let is_animating = scroll_moved || nav_animating || osd_changed || pl_changed;
        let home_pending = self.status.state == PlaybackState::Stopped
            && (self.home_state.thumbnails.has_pending()
                || self
                    .home_state
                    .current_path
                    .as_ref()
                    .is_some_and(|p| self.home_state.scanner.get_or_request(p).is_loading));

        if is_playing || is_animating || status_changed || toast_expired || home_pending {
            cx.notify();
        }

        if is_playing || is_animating {
            FRAME_INTERVAL
        } else if home_pending {
            Duration::from_millis(50)
        } else if self.status.state == PlaybackState::Stopped {
            Duration::from_millis(250)
        } else {
            Duration::from_millis(100)
        }
    }

    #[inline]
    pub(crate) fn t(&self) -> &'static Translations {
        self.language.t()
    }

    pub(crate) fn show_toast(
        &mut self,
        icon: ToastIcon,
        message: impl Into<String>,
        cx: &mut Context<Self>,
    ) {
        self.toast = Some(ToastNotification::new(icon, message));
        cx.notify();
    }

    pub(crate) fn show_toast_with_path(
        &mut self,
        icon: ToastIcon,
        message: impl Into<String>,
        path: PathBuf,
        cx: &mut Context<Self>,
    ) {
        self.toast = Some(ToastNotification::with_path(icon, message, path));
        cx.notify();
    }

    fn poll_video_frame(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let viewport = window.viewport_size();
        let scale = window.scale_factor().max(1.0);
        let target_w = ((f32::from(viewport.width) * scale).round() as u32).clamp(640, 2560);
        let target_h = ((f32::from(viewport.height) * scale).round() as u32).clamp(360, 1440);

        let Some(frame) = self.backend.poll_video_frame((target_w, target_h)) else {
            return;
        };

        if frame.frame_id == self.last_frame_id && self.current_frame.is_some() {
            self.backend.recycle_video_buffer(frame.rgba);
            return;
        }

        let Some(rgba_image) = RgbaImage::from_raw(frame.width, frame.height, frame.rgba) else {
            return;
        };

        let render_image = Arc::new(RenderImage::new(smallvec![Frame::new(rgba_image)]));
        if let Some(prev) = self.current_frame.replace(render_image) {
            cx.drop_image(prev, Some(window));
        }

        self.last_frame_id = frame.frame_id;
        self.last_frame_dims = (frame.width, frame.height);
        self.frames_in_window += 1;

        let elapsed = self.fps_window_start.elapsed().as_secs_f32();
        if elapsed >= 0.5 {
            self.measured_fps = self.frames_in_window as f32 / elapsed;
            self.frames_in_window = 0;
            self.fps_window_start = Instant::now();
        }
    }

    pub(crate) fn clear_video_surface(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(prev) = self.current_frame.take() {
            cx.drop_image(prev, Some(window));
        }
        self.seekbar.reset(window, cx);
        self.last_frame_id = 0;
        self.last_frame_dims = (0, 0);
        if self.is_mini_player {
            self.is_mini_player = false;
            if let Some(prev) = self.saved_window_size.take() {
                window.resize(prev);
            }
        }
    }

    fn should_show_osd(&self) -> bool {
        self.status.state != PlaybackState::Playing
            || self.settings_open
            || self.playlist_drawer_open
            || self.seekbar.dragging
            || self.seekbar.hovered
            || self.volume_dragging
            || self.last_mouse_move.elapsed() <= OSD_IDLE_TIMEOUT
    }

    fn render_video_canvas(&self, window: &Window) -> impl IntoElement {
        if let Some(frame) = self.current_frame.clone() {
            let vp = window.viewport_size();
            let vp_w = f32::from(vp.width).max(1.0);
            let vp_h = f32::from(vp.height).max(1.0);
            let (fw, fh) = self.last_frame_dims;
            let natural_aspect = if fw > 0 && fh > 0 {
                fw as f32 / fh as f32
            } else {
                16.0 / 9.0
            };
            let aspect = self
                .status
                .aspect_ratio
                .ratio_f64()
                .map(|r| r as f32)
                .unwrap_or(natural_aspect);

            let (mut draw_w, mut draw_h) = (vp_w, vp_w / aspect);
            let needs_h_clamp = match self.status.video_fit {
                VideoFit::Fit => draw_h > vp_h,
                VideoFit::Fill => draw_h < vp_h,
            };
            if needs_h_clamp {
                draw_h = vp_h;
                draw_w = draw_h * aspect;
            }

            div()
                .size_full()
                .overflow_hidden()
                .flex()
                .items_center()
                .justify_center()
                .child(
                    img(frame)
                        .w(px(draw_w.round()))
                        .h(px(draw_h.round()))
                        .object_fit(ObjectFit::Fill),
                )
        } else {
            div().size_full().bg(theme::bg_oled_black())
        }
    }
}

impl Focusable for NixoGpuiPlayer {
    fn focus_handle(&self, _: &gpui::App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for NixoGpuiPlayer {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if !self.titlebar_configured {
            self.titlebar_configured = theme::apply_windows_titlebar_color();
        }
        if self.status.state != PlaybackState::Stopped {
            self.poll_video_frame(window, cx);
            self.update_preview_frame(window, cx);
        }

        let is_playing_view = self.status.state != PlaybackState::Stopped;
        let show_osd = is_playing_view && self.osd_alpha > 0.01;
        let osd_layout = OsdLayout::from_window(window);
        let cursor = if !is_playing_view || self.osd_alpha > 0.05 {
            CursorStyle::Arrow
        } else {
            CursorStyle::None
        };

        div()
            .id("nixo-gpui-root")
            .track_focus(&self.focus_handle)
            .size_full()
            .relative()
            .font_family(crate::assets::UI_FONT_FAMILY)
            .bg(theme::bg_oled_black())
            .cursor(cursor)
            .on_action(cx.listener(Self::on_toggle_play_pause))
            .on_action(cx.listener(Self::on_seek_back))
            .on_action(cx.listener(Self::on_seek_forward))
            .on_action(cx.listener(Self::on_volume_up))
            .on_action(cx.listener(Self::on_volume_down))
            .on_action(cx.listener(Self::on_toggle_mute))
            .on_action(cx.listener(Self::on_toggle_subtitles))
            .on_action(cx.listener(Self::on_cycle_subtitle))
            .on_action(cx.listener(Self::on_cycle_audio))
            .on_action(cx.listener(Self::on_sub_delay_down))
            .on_action(cx.listener(Self::on_sub_delay_up))
            .on_action(cx.listener(Self::on_audio_delay_down))
            .on_action(cx.listener(Self::on_audio_delay_up))
            .on_action(cx.listener(Self::on_toggle_video_fit))
            .on_action(cx.listener(Self::on_toggle_fullscreen))
            .on_action(cx.listener(Self::on_toggle_mini_player))
            .on_action(cx.listener(Self::on_take_screenshot))
            .on_action(cx.listener(Self::on_open_file))
            .on_action(cx.listener(Self::on_go_home))
            .on_action(cx.listener(Self::on_escape))
            .on_action(cx.listener(Self::on_confirm))
            .on_action(cx.listener(Self::on_backspace))
            .on_action(cx.listener(Self::on_toggle_playlist))
            .on_action(cx.listener(Self::on_cycle_repeat))
            .on_action(cx.listener(Self::on_next_track))
            .on_action(cx.listener(Self::on_prev_track))
            .on_action(cx.listener(Self::on_quit))
            .on_drop(cx.listener(Self::on_external_drop))
            .on_mouse_move(cx.listener(Self::on_mouse_move))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_video_click))
            .on_mouse_up(MouseButton::Left, cx.listener(Self::on_global_mouse_up))
            .child(if is_playing_view {
                self.render_video_canvas(window).into_any_element()
            } else {
                self.render_home_view(window, cx).into_any_element()
            })
            .when(show_osd && self.is_mini_player, |root| {
                root.child(self.render_mini_player_overlay(self.osd_alpha, cx))
            })
            .when(show_osd && !self.is_mini_player, |root| {
                root.child(
                    div()
                        .absolute()
                        .inset_0()
                        .flex()
                        .flex_col()
                        .justify_between()
                        .opacity(self.osd_alpha)
                        .child(self.render_top_bar(&osd_layout, cx))
                        .child(self.render_bottom_bar(&osd_layout, window, cx)),
                )
            })
            .when(show_osd && !self.is_mini_player, |root| {
                root.when_some(self.render_seek_preview_card(&osd_layout), |r, card| {
                    r.child(card)
                })
            })
            .when(
                is_playing_view
                    && !self.is_mini_player
                    && !self.settings_open
                    && !self.playlist_drawer_open
                    && self.status.state == PlaybackState::Ended,
                |root| root.child(self.render_ended_replay_overlay(cx)),
            )
            .when(self.settings_open && !self.is_mini_player, |root| {
                root.child(self.render_settings_popover(&osd_layout, cx))
            })
            .when(
                self.playlist_drawer_alpha > 0.005 && !self.is_mini_player,
                |root| root.child(self.render_playlist_drawer(&osd_layout, cx)),
            )
            .when_some(self.toast.as_ref(), |root, toast| {
                root.child(render_toast(toast))
            })
            .when_some(self.error_banner.clone(), |root, err| {
                root.child(
                    div()
                        .absolute()
                        .top(px(56.0))
                        .left_0()
                        .right_0()
                        .flex()
                        .justify_center()
                        .child(
                            div()
                                .px_3()
                                .py_2()
                                .rounded(theme::radius_sm())
                                .bg(theme::danger_surface())
                                .border_1()
                                .border_color(theme::danger_text())
                                .text_size(theme::text_xs())
                                .text_color(theme::danger_text())
                                .child(format!("Erro: {err}")),
                        ),
                )
            })
    }
}
