//! Seekbar interativa com arraste suave, throttle de seek e card de thumbnail preview.

use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui::{
    Bounds, Context, InteractiveElement, IntoElement, MouseButton, MouseDownEvent, MouseMoveEvent,
    MouseUpEvent, ObjectFit, ParentElement, Pixels, RenderImage, Styled, Window, canvas, div, img,
    prelude::*, px, relative,
};
use image::{Frame, RgbaImage};
use nixo_core::{PlaybackState, PlayerCommand};
use smallvec::smallvec;

use crate::osd::format_time;
use crate::player::NixoGpuiPlayer;
use crate::responsive::OsdLayout;
use crate::theme;

const SEEK_DISPATCH_THROTTLE: Duration = Duration::from_millis(50);
const PREVIEW_COOLDOWN_AFTER_SEEK: Duration = Duration::from_millis(150);

#[derive(Default)]
pub struct SeekbarState {
    pub bounds: Bounds<Pixels>,
    pub dragging: bool,
    pub hovered: bool,
    pub hover_fraction: Option<f32>,
    pub hover_x: f32,
    pub seek_override: Option<(f64, Instant)>,
    pub last_seek_dispatch: Option<Instant>,
    pub last_dispatched_target: Option<f64>,
    pub preview_frame: Option<Arc<RenderImage>>,
    pub last_preview_frame_id: u64,
}

impl SeekbarState {
    pub fn reset(&mut self, window: &mut Window, cx: &mut gpui::App) {
        self.dragging = false;
        self.hovered = false;
        self.hover_fraction = None;
        self.seek_override = None;
        self.last_dispatched_target = None;
        self.last_preview_frame_id = 0;
        if let Some(prev) = self.preview_frame.take() {
            cx.drop_image(prev, Some(window));
        }
    }

    pub fn fraction_for_x(&self, x: Pixels) -> Option<f32> {
        let width = f32::from(self.bounds.size.width);
        if width <= 1.0 {
            return None;
        }
        let rel = (f32::from(x) - f32::from(self.bounds.origin.x)) / width;
        Some(rel.clamp(0.0, 1.0))
    }
}

impl NixoGpuiPlayer {
    pub(crate) fn effective_position_secs(&self) -> f64 {
        if let Some((override_secs, at)) = self.seekbar.seek_override
            && (self.seekbar.dragging || at.elapsed() < Duration::from_millis(400))
        {
            return override_secs;
        }
        self.status.position.as_secs_f64()
    }

    pub(crate) fn update_preview_frame(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.status.state == PlaybackState::Stopped {
            return;
        }
        let dur_secs = self.status.duration.as_secs_f64();
        let Some(frac) = self.seekbar.hover_fraction else {
            return;
        };
        if dur_secs <= 0.0 || (!self.seekbar.hovered && !self.seekbar.dragging) {
            return;
        }
        if !self.seekbar.dragging
            && self
                .seekbar
                .last_seek_dispatch
                .is_some_and(|t| t.elapsed() < PREVIEW_COOLDOWN_AFTER_SEEK)
        {
            return;
        }

        let target_secs = (frac as f64 * dur_secs).clamp(0.0, dur_secs);
        let Some(mut frame) = self
            .backend
            .poll_preview_frame(Duration::from_secs_f64(target_secs))
        else {
            return;
        };

        if frame.frame_id == self.seekbar.last_preview_frame_id
            && self.seekbar.preview_frame.is_some()
        {
            return;
        }

        for pixel in frame.rgba.as_chunks_mut::<4>().0 {
            pixel.swap(0, 2);
        }

        let Some(rgba_image) = RgbaImage::from_raw(frame.width, frame.height, frame.rgba) else {
            return;
        };

        let render_image = Arc::new(RenderImage::new(smallvec![Frame::new(rgba_image)]));
        if let Some(prev) = self.seekbar.preview_frame.replace(render_image) {
            cx.drop_image(prev, Some(window));
        }
        self.seekbar.last_preview_frame_id = frame.frame_id;
    }

    pub(crate) fn apply_seek_at_x(&mut self, x: Pixels, force: bool, cx: &mut Context<Self>) {
        let dur_secs = self.status.duration.as_secs_f64();
        if dur_secs <= 0.0 {
            return;
        }
        let Some(frac) = self.seekbar.fraction_for_x(x) else {
            return;
        };
        let target = (frac as f64 * dur_secs).clamp(0.0, dur_secs);
        self.seekbar.hover_fraction = Some(frac);
        self.seekbar.hover_x = f32::from(x);
        self.seekbar.seek_override = Some((target, Instant::now()));

        let should_dispatch = force
            || self
                .seekbar
                .last_seek_dispatch
                .is_none_or(|t| t.elapsed() >= SEEK_DISPATCH_THROTTLE);
        if should_dispatch {
            self.seekbar.last_seek_dispatch = Some(Instant::now());
            self.seekbar.last_dispatched_target = Some(target);
            self.dispatch(PlayerCommand::Seek(Duration::from_secs_f64(target)), cx);
        } else {
            cx.notify();
        }
    }

    pub(crate) fn on_seekbar_mouse_down(
        &mut self,
        event: &MouseDownEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        cx.stop_propagation();
        self.last_mouse_move = Instant::now();
        self.seekbar.dragging = true;
        self.apply_seek_at_x(event.position.x, true, cx);
    }

    pub(crate) fn on_seekbar_mouse_move(
        &mut self,
        event: &MouseMoveEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.last_mouse_move = Instant::now();
        if let Some(frac) = self.seekbar.fraction_for_x(event.position.x) {
            self.seekbar.hover_fraction = Some(frac);
            self.seekbar.hover_x = f32::from(event.position.x);
        }
        if self.seekbar.dragging {
            self.apply_seek_at_x(event.position.x, false, cx);
        } else {
            cx.notify();
        }
    }

    pub(crate) fn on_global_mouse_up(
        &mut self,
        event: &MouseUpEvent,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.seekbar.dragging {
            self.seekbar.dragging = false;
            let dur_secs = self.status.duration.as_secs_f64();
            let needs_final_seek = self
                .seekbar
                .fraction_for_x(event.position.x)
                .is_some_and(|f| {
                    let target = (f as f64 * dur_secs).clamp(0.0, dur_secs);
                    self.seekbar
                        .last_dispatched_target
                        .is_none_or(|prev| (target - prev).abs() > 0.25)
                });
            if needs_final_seek {
                self.apply_seek_at_x(event.position.x, true, cx);
            } else {
                cx.notify();
            }
        }
        if self.volume_dragging {
            self.volume_dragging = false;
            cx.notify();
        }
    }

    pub(crate) fn render_seekbar(
        &self,
        layout: &OsdLayout,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let dur_secs = self.status.duration.as_secs_f64();
        let pos_secs = self.effective_position_secs();
        let progress = if dur_secs > 0.0 {
            (pos_secs / dur_secs).clamp(0.0, 1.0) as f32
        } else {
            0.0
        };
        let active = self.seekbar.hovered || self.seekbar.dragging;
        let bar_h = if active {
            layout.seekbar_track_active_h
        } else {
            layout.seekbar_track_h
        };
        let knob = layout.seekbar_knob_size;
        let knob_top = (bar_h - knob) * 0.5;
        let entity = cx.entity().clone();

        div()
            .id("nixo-seekbar-hit")
            .w_full()
            .h(px(layout.seekbar_hit_h))
            .relative()
            .flex()
            .items_center()
            .cursor_pointer()
            .on_hover(cx.listener(|this, hovered, _, cx| {
                this.seekbar.hovered = *hovered;
                if !*hovered && !this.seekbar.dragging {
                    this.seekbar.hover_fraction = None;
                }
                cx.notify();
            }))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::on_seekbar_mouse_down))
            .on_mouse_move(cx.listener(Self::on_seekbar_mouse_move))
            .child(
                canvas(
                    move |bounds, _window, cx| {
                        entity.update(cx, |this, _| {
                            this.seekbar.bounds = bounds;
                        });
                    },
                    |_, _, _, _| {},
                )
                .absolute()
                .inset_0(),
            )
            .child(
                div()
                    .w_full()
                    .h(px(bar_h))
                    .rounded(theme::radius_full())
                    .bg(theme::ghost_active())
                    .relative()
                    .child(
                        div()
                            .h_full()
                            .w(relative(progress))
                            .rounded(theme::radius_full())
                            .bg(theme::accent_green()),
                    )
                    .when(active, |track| {
                        track.child(
                            div()
                                .absolute()
                                .top(px(knob_top))
                                .left(relative(progress))
                                .ml(px(-knob * 0.5))
                                .size(px(knob))
                                .rounded(theme::radius_full())
                                .bg(theme::accent_green())
                                .border_2()
                                .border_color(theme::text_primary()),
                        )
                    }),
            )
    }

    pub(crate) fn render_seek_preview_card(&self, layout: &OsdLayout) -> Option<impl IntoElement> {
        let active = self.seekbar.hovered || self.seekbar.dragging;
        let frac = self.seekbar.hover_fraction?;
        let dur_secs = self.status.duration.as_secs_f64();
        if !active || dur_secs <= 0.0 {
            return None;
        }

        let target_secs = (frac as f64 * dur_secs).clamp(0.0, dur_secs);
        let preview_w = layout.preview_w;
        let preview_h = layout.preview_h;
        let half_w = preview_w * 0.5;
        let margin = layout.bar_px.min(16.0);
        let clamped_left = (self.seekbar.hover_x - half_w)
            .clamp(margin, (layout.viewport_w - preview_w - margin).max(margin));

        Some(
            div()
                .absolute()
                .bottom(px(layout.seek_preview_bottom()))
                .left(px(clamped_left))
                .w(px(preview_w))
                .flex()
                .flex_col()
                .items_center()
                .gap_1()
                .p_1()
                .rounded(theme::radius_md())
                .bg(theme::surface_low())
                .border_1()
                .border_color(theme::border_subtle())
                .child(
                    div()
                        .w(px(preview_w - 8.0))
                        .h(px(preview_h))
                        .rounded(theme::radius_sm())
                        .overflow_hidden()
                        .bg(theme::bg_oled_black())
                        .flex()
                        .items_center()
                        .justify_center()
                        .when_some(self.seekbar.preview_frame.clone(), |box_el, frame| {
                            box_el.child(img(frame).size_full().object_fit(ObjectFit::Cover))
                        }),
                )
                .child(
                    div()
                        .text_size(theme::text_xs())
                        .text_color(theme::text_primary())
                        .child(format_time(target_secs)),
                ),
        )
    }
}
