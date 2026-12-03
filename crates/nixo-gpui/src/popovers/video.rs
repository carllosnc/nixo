//! Abas de Vídeo (enquadramento/proporção) e Equalizador de Imagem do popover.

use gpui::{
    Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px, rgb,
};
use nixo_core::{PlayerCommand, VideoAspect, VideoEqualizer, VideoFit};

use super::SettingsTab;
use super::components::{
    ChoiceLeading, ROW_FOCUS_BORDER, ROW_HOVER_BG, STEPPER_BG, STEPPER_BORDER, choice_row,
    menu_divider, section_label, segmented_stepper, stepper_segment,
};
use crate::player::NixoGpuiPlayer;
use crate::theme;
use crate::toast::ToastIcon;

impl NixoGpuiPlayer {
    pub(super) fn select_video_fit(&mut self, fit: VideoFit, cx: &mut Context<Self>) {
        let t = self.t();
        let val = match fit {
            VideoFit::Fit => t.video_fit_screen,
            VideoFit::Fill => t.video_fill_screen,
        };
        let msg = format!("{}: {val}", t.menu_video);
        self.dispatch(PlayerCommand::SetVideoFit(fit), cx);
        self.show_toast(ToastIcon::Video, msg, cx);
    }

    pub(super) fn select_aspect_ratio(&mut self, aspect: VideoAspect, cx: &mut Context<Self>) {
        let t = self.t();
        let val = match aspect {
            VideoAspect::Auto => t.video_aspect_auto,
            VideoAspect::Ratio16_9 => t.video_aspect_16_9,
            VideoAspect::Ratio4_3 => t.video_aspect_4_3,
            VideoAspect::Ratio235_1 => t.video_aspect_235_1,
        };
        let msg = format!("{}: {val}", t.video_aspect_ratio);
        self.dispatch(PlayerCommand::SetAspectRatio(aspect), cx);
        self.show_toast(ToastIcon::Video, msg, cx);
    }

    pub(super) fn render_tab_video(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.t();
        let mut col = div()
            .flex()
            .flex_col()
            .gap(px(2.0))
            .child(self.popover_header(t.menu_video, SettingsTab::Main, cx))
            .child(section_label(t.video_framing));

        for (idx, fit) in VideoFit::ALL.into_iter().enumerate() {
            let label = match fit {
                VideoFit::Fit => t.video_fit_screen,
                VideoFit::Fill => t.video_fill_screen,
            };
            let selected = self.status.video_fit == fit;
            col = col.child(
                choice_row(
                    ("fit", idx),
                    ChoiceLeading::None,
                    label,
                    selected,
                    self.settings_is_focused(idx),
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.select_video_fit(fit, cx);
                })),
            );
        }

        col = col
            .child(menu_divider())
            .child(section_label(t.video_aspect_ratio));

        let offset = VideoFit::ALL.len();
        for (idx, aspect) in VideoAspect::ALL.into_iter().enumerate() {
            let label = match aspect {
                VideoAspect::Auto => t.video_aspect_auto,
                VideoAspect::Ratio16_9 => t.video_aspect_16_9,
                VideoAspect::Ratio4_3 => t.video_aspect_4_3,
                VideoAspect::Ratio235_1 => t.video_aspect_235_1,
            };
            let selected = self.status.aspect_ratio == aspect;
            col = col.child(
                choice_row(
                    ("aspect", idx),
                    ChoiceLeading::None,
                    label,
                    selected,
                    self.settings_is_focused(offset + idx),
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.select_aspect_ratio(aspect, cx);
                })),
            );
        }

        col
    }

    pub(super) fn render_tab_equalizer(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.t();
        let eq = self.status.video_equalizer;
        let reset_focused = self.settings_is_focused(4);

        div()
            .flex()
            .flex_col()
            .gap(px(2.0))
            .child(self.popover_header(t.video_equalizer_title, SettingsTab::Main, cx))
            .child(self.eq_row(
                "eq-b",
                0,
                t.video_brightness,
                eq.brightness,
                |e, d| {
                    e.brightness = (e.brightness + d).clamp(-100, 100);
                },
                cx,
            ))
            .child(self.eq_row(
                "eq-c",
                1,
                t.video_contrast,
                eq.contrast,
                |e, d| {
                    e.contrast = (e.contrast + d).clamp(-100, 100);
                },
                cx,
            ))
            .child(self.eq_row(
                "eq-s",
                2,
                t.video_saturation,
                eq.saturation,
                |e, d| {
                    e.saturation = (e.saturation + d).clamp(-100, 100);
                },
                cx,
            ))
            .child(self.eq_row(
                "eq-g",
                3,
                t.video_gamma,
                eq.gamma,
                |e, d| {
                    e.gamma = (e.gamma + d).clamp(-100, 100);
                },
                cx,
            ))
            .child(menu_divider())
            .child(
                div()
                    .id("eq-reset")
                    .w_full()
                    .h(px(36.0))
                    .rounded(px(10.0))
                    .bg(rgb(if reset_focused {
                        ROW_HOVER_BG
                    } else {
                        STEPPER_BG
                    }))
                    .border_1()
                    .border_color(rgb(if reset_focused {
                        ROW_FOCUS_BORDER
                    } else {
                        STEPPER_BORDER
                    }))
                    .hover(|s| s.bg(rgb(ROW_HOVER_BG)))
                    .font_weight(FontWeight::MEDIUM)
                    .text_size(px(13.0))
                    .text_color(rgb(theme::ZINC_100_HEX))
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.dispatch(
                            PlayerCommand::SetVideoEqualizer(VideoEqualizer::default()),
                            cx,
                        );
                    }))
                    .child(t.video_reset_eq),
            )
    }

    fn eq_row(
        &self,
        id: &'static str,
        focus_idx: usize,
        label: &'static str,
        value: i32,
        mutator: fn(&mut VideoEqualizer, i32),
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        segmented_stepper(
            label,
            self.settings_is_focused(focus_idx),
            stepper_segment((id, 0usize), "-", false).on_click(cx.listener(
                move |this, _, _, cx| {
                    let mut next = this.status.video_equalizer;
                    mutator(&mut next, -5);
                    this.dispatch(PlayerCommand::SetVideoEqualizer(next), cx);
                },
            )),
            stepper_segment((id, 1usize), format!("{value:+}"), value != 0).on_click(cx.listener(
                move |this, _, _, cx| {
                    let mut next = this.status.video_equalizer;
                    mutator(&mut next, -value);
                    this.dispatch(PlayerCommand::SetVideoEqualizer(next), cx);
                },
            )),
            stepper_segment((id, 2usize), "+", false).on_click(cx.listener(
                move |this, _, _, cx| {
                    let mut next = this.status.video_equalizer;
                    mutator(&mut next, 5);
                    this.dispatch(PlayerCommand::SetVideoEqualizer(next), cx);
                },
            )),
        )
    }
}
