//! Abas de Legendas e Estilo de Legendas do popover de configurações.

use gpui::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, px, rgb, rgba,
};
use nixo_core::{
    PlayerCommand, SubtitleBackgroundStyle, SubtitleBorderStyle, SubtitleShadowStyle,
    SubtitleStyle, detect_flag_code,
};

use super::SettingsTab;
use super::components::{
    ChoiceLeading, MenuRowProps, ROW_HOVER_BG, ROW_SELECTED_BG, STEPPER_BG, STEPPER_BORDER,
    choice_row, menu_divider, menu_row, section_label, segmented_stepper, stepper_segment,
};
use super::track_picker::{TRACK_INLINE_THRESHOLD, track_lang_code, track_select_trigger};
use crate::assets;
use crate::player::NixoGpuiPlayer;
use crate::theme;
use crate::toast::ToastIcon;

impl NixoGpuiPlayer {
    pub(super) fn select_subtitle_track(&mut self, track_id: Option<i64>, cx: &mut Context<Self>) {
        let t = self.t();
        let detail = match track_id {
            Some(id) => self
                .status
                .subtitle_tracks
                .iter()
                .find(|tr| tr.id == id)
                .map(|tr| tr.localized_display_name(t.audio_track_prefix))
                .unwrap_or_else(|| format!("{} {id}", t.audio_track_prefix)),
            None => t.subtitles_disabled.to_string(),
        };
        let msg = format!("{}: {detail}", t.menu_subtitles);
        self.dispatch(PlayerCommand::SetSubtitleTrack(track_id), cx);
        self.show_toast(ToastIcon::Subtitles, msg, cx);
    }

    pub(super) fn render_tab_subtitles(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.t();
        let mut col = div()
            .flex()
            .flex_col()
            .gap(px(2.0))
            .child(self.popover_header(t.subtitles_title, SettingsTab::Main, cx));

        let warning = match &self.status.subtitle_health {
            nixo_core::SubtitleHealth::Ok => None,
            nixo_core::SubtitleHealth::ImageBased { codec } => {
                Some(t.health_image_based_desc(codec))
            }
            nixo_core::SubtitleHealth::InactiveTrack => Some(t.health_inactive_desc.to_string()),
        };
        if let Some(warn_msg) = warning {
            col = col.child(
                div()
                    .px(px(10.0))
                    .py(px(8.0))
                    .mb(px(2.0))
                    .rounded(px(8.0))
                    .bg(theme::danger_surface())
                    .text_size(px(11.5))
                    .text_color(theme::danger_text())
                    .child(warn_msg),
            );
        }

        let visible = self.status.subtitles_visible;
        let tracks = &self.status.subtitle_tracks;
        let is_off = !visible || !tracks.iter().any(|tr| tr.selected);
        let use_picker = tracks.len() > TRACK_INLINE_THRESHOLD;

        let (sync_idx, load_idx) = if use_picker {
            let active_track = if visible {
                tracks.iter().find(|tr| tr.selected)
            } else {
                None
            };
            let badge = active_track
                .and_then(track_lang_code)
                .map(gpui::SharedString::from);
            let active_label = active_track
                .map(|tr| tr.localized_display_name(t.audio_track_prefix))
                .unwrap_or_else(|| t.subtitles_disabled.to_string());
            col = col.child(section_label(t.subtitles_title)).child(
                track_select_trigger(
                    "sub-track-select",
                    !is_off,
                    badge,
                    active_label,
                    tracks.len(),
                    self.settings_is_focused(0),
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.settings_focus = 0;
                    this.navigate_settings_tab(SettingsTab::SubtitleTracks, true, cx);
                })),
            );
            (1, 2)
        } else {
            col = col.child(
                choice_row(
                    "sub-off",
                    ChoiceLeading::Icon(assets::ICON_BAN),
                    t.subtitles_disabled,
                    is_off,
                    self.settings_is_focused(0),
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.select_subtitle_track(None, cx);
                })),
            );

            for (idx, track) in tracks.iter().enumerate() {
                let id = track.id;
                let flag = detect_flag_code(track.lang.as_deref(), track.title.as_deref());
                let label = track.localized_display_name(t.audio_track_prefix);
                col = col.child(
                    choice_row(
                        ("sub-tr", idx),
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
            (tracks.len() + 1, tracks.len() + 2)
        };
        let delay = self.status.sub_delay;

        col.child(menu_divider())
            .child(segmented_stepper(
                t.audio_sync,
                self.settings_is_focused(sync_idx),
                stepper_segment("sub-delay-minus", "-0.1s", false).on_click(cx.listener(
                    |this, _, _, cx| {
                        let next = ((this.status.sub_delay - 0.1) * 10.0).round() / 10.0;
                        this.dispatch(PlayerCommand::SetSubDelay(next), cx);
                    },
                )),
                stepper_segment("sub-delay-reset", format!("{delay:+.1}s"), true).on_click(
                    cx.listener(|this, _, _, cx| {
                        this.dispatch(PlayerCommand::SetSubDelay(0.0), cx);
                    }),
                ),
                stepper_segment("sub-delay-plus", "+0.1s", false).on_click(cx.listener(
                    |this, _, _, cx| {
                        let next = ((this.status.sub_delay + 0.1) * 10.0).round() / 10.0;
                        this.dispatch(PlayerCommand::SetSubDelay(next), cx);
                    },
                )),
            ))
            .child(menu_divider())
            .child(
                menu_row(
                    "sub-load-file",
                    MenuRowProps {
                        icon: assets::ICON_UPLOAD,
                        label: t.subtitles_load_external.into(),
                        badge: None,
                        active_dot: false,
                        value: None,
                        value_mono: false,
                        chevron: false,
                        focused: self.settings_is_focused(load_idx),
                    },
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.open_subtitle_dialog(cx);
                })),
            )
    }

    pub(super) fn render_tab_subtitle_style(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.t();
        let style = &self.status.subtitle_style;
        let presets: [(&'static str, SubtitleStyle); 4] = [
            (t.video_equalizer_default, SubtitleStyle::preset_default()),
            ("Cinema", SubtitleStyle::preset_cinema()),
            ("High", SubtitleStyle::preset_high_contrast()),
            (t.color_yellow, SubtitleStyle::preset_classic_yellow()),
        ];

        let mut preset_row = div()
            .flex()
            .flex_wrap()
            .gap(px(6.0))
            .px(px(8.0))
            .py(px(2.0));
        for (idx, (name, preset)) in presets.into_iter().enumerate() {
            let active = style.matches_preset(&preset);
            preset_row = preset_row.child(
                div()
                    .id(("sub-preset", idx))
                    .px(px(10.0))
                    .py(px(4.0))
                    .rounded(px(8.0))
                    .bg(rgb(if active { ROW_SELECTED_BG } else { STEPPER_BG }))
                    .border_1()
                    .border_color(if active {
                        theme::accent_green()
                    } else {
                        rgb(STEPPER_BORDER).into()
                    })
                    .hover(|s| s.bg(rgb(ROW_HOVER_BG)))
                    .text_size(px(12.0))
                    .text_color(if active {
                        theme::accent_green()
                    } else {
                        rgb(theme::ZINC_200_HEX).into()
                    })
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let mut next = preset.clone();
                        next.override_ass = this.status.subtitle_style.override_ass;
                        this.dispatch(PlayerCommand::SetSubtitleStyle(next), cx);
                    }))
                    .child(name),
            );
        }

        let mut swatch_row = div()
            .flex()
            .items_center()
            .gap(px(8.0))
            .px(px(10.0))
            .py(px(4.0));
        for (idx, (_, [r, g, b, _])) in SubtitleStyle::COLOR_SWATCHES.into_iter().enumerate() {
            let hex = ((r as u32) << 24) | ((g as u32) << 16) | ((b as u32) << 8) | 0xff;
            let active = style.text_color[0..3] == [r, g, b];
            swatch_row = swatch_row.child(
                div()
                    .id(("sub-color", idx))
                    .size(px(20.0))
                    .rounded(theme::radius_full())
                    .bg(rgba(hex))
                    .border_2()
                    .border_color(if active {
                        theme::accent_green()
                    } else {
                        rgb(STEPPER_BORDER).into()
                    })
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let mut next = this.status.subtitle_style.clone();
                        next.text_color = [r, g, b, 255];
                        this.dispatch(PlayerCommand::SetSubtitleStyle(next), cx);
                    })),
            );
        }

        let scale = style.scale_percent;
        let bottom_pos = style.bottom_offset_percent;
        let font_family = style.font_family.clone();
        let bold_label = if style.bold {
            t.style_weight_bold
        } else {
            t.style_weight_normal
        };
        let border_label = match style.border {
            SubtitleBorderStyle::None => t.style_border_none,
            SubtitleBorderStyle::Thin => t.style_border_thin,
            SubtitleBorderStyle::Medium => t.style_border_medium,
            SubtitleBorderStyle::Thick => t.style_border_thick,
        };
        let shadow_label = match style.shadow {
            SubtitleShadowStyle::None => t.style_shadow_none,
            SubtitleShadowStyle::Light => t.style_shadow_light,
            SubtitleShadowStyle::Strong => t.style_shadow_strong,
        };
        let bg_label = match style.background {
            SubtitleBackgroundStyle::None => t.style_bg_none,
            _ if style.background_opacity <= 60 => t.style_bg_box_50,
            _ if style.background_opacity <= 85 => t.style_bg_box_75,
            _ => t.style_bg_box_solid,
        };
        let override_label = if style.override_ass { "ON" } else { "OFF" };

        div()
            .flex()
            .flex_col()
            .gap(px(2.0))
            .child(self.popover_header(t.style_title, SettingsTab::Main, cx))
            .child(section_label("Presets"))
            .child(preset_row)
            .child(section_label(t.style_text_color))
            .child(swatch_row)
            .child(menu_divider())
            .child(segmented_stepper(
                t.style_size,
                self.settings_is_focused(0),
                stepper_segment("sub-sz-minus", "-10%", false).on_click(cx.listener(
                    |this, _, _, cx| {
                        let mut next = this.status.subtitle_style.clone();
                        next.scale_percent = next.scale_percent.saturating_sub(10).max(50);
                        this.dispatch(PlayerCommand::SetSubtitleStyle(next), cx);
                    },
                )),
                stepper_segment("sub-sz-reset", format!("{scale}%"), true).on_click(cx.listener(
                    |this, _, _, cx| {
                        let mut next = this.status.subtitle_style.clone();
                        next.scale_percent = 100;
                        this.dispatch(PlayerCommand::SetSubtitleStyle(next), cx);
                    },
                )),
                stepper_segment("sub-sz-plus", "+10%", false).on_click(cx.listener(
                    |this, _, _, cx| {
                        let mut next = this.status.subtitle_style.clone();
                        next.scale_percent = (next.scale_percent + 10).min(300);
                        this.dispatch(PlayerCommand::SetSubtitleStyle(next), cx);
                    },
                )),
            ))
            .child(segmented_stepper(
                t.style_position,
                self.settings_is_focused(1),
                stepper_segment("sub-pos-minus", "-2%", false).on_click(cx.listener(
                    |this, _, _, cx| {
                        let mut next = this.status.subtitle_style.clone();
                        next.bottom_offset_percent = next.bottom_offset_percent.saturating_sub(2);
                        this.dispatch(PlayerCommand::SetSubtitleStyle(next), cx);
                    },
                )),
                stepper_segment("sub-pos-reset", format!("{bottom_pos}%"), true).on_click(
                    cx.listener(|this, _, _, cx| {
                        let mut next = this.status.subtitle_style.clone();
                        next.bottom_offset_percent = 8;
                        this.dispatch(PlayerCommand::SetSubtitleStyle(next), cx);
                    }),
                ),
                stepper_segment("sub-pos-plus", "+2%", false).on_click(cx.listener(
                    |this, _, _, cx| {
                        let mut next = this.status.subtitle_style.clone();
                        next.bottom_offset_percent = (next.bottom_offset_percent + 2).min(30);
                        this.dispatch(PlayerCommand::SetSubtitleStyle(next), cx);
                    },
                )),
            ))
            .child(self.style_cycle_row("sub-font", 2, t.style_font, font_family.into(), cx))
            .child(self.style_cycle_row("sub-bold", 3, t.style_font_weight, bold_label.into(), cx))
            .child(self.style_cycle_row("sub-border", 4, t.style_border, border_label.into(), cx))
            .child(self.style_cycle_row("sub-shadow", 5, t.style_shadow, shadow_label.into(), cx))
            .child(self.style_cycle_row("sub-bg", 6, t.style_background, bg_label.into(), cx))
            .child(self.style_cycle_row(
                "sub-override",
                7,
                "ASS Override",
                override_label.into(),
                cx,
            ))
    }

    fn style_cycle_row(
        &self,
        id: &'static str,
        idx: usize,
        label: &'static str,
        value: gpui::SharedString,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        menu_row(
            id,
            MenuRowProps {
                icon: assets::ICON_SPARKLES,
                label: label.into(),
                badge: None,
                active_dot: false,
                value: Some(value),
                value_mono: false,
                chevron: true,
                focused: self.settings_is_focused(idx),
            },
        )
        .on_click(cx.listener(move |this, _, _, cx| {
            this.settings_focus = idx;
            this.settings_activate_focused(cx);
        }))
    }

    pub(super) fn open_subtitle_dialog(&mut self, cx: &mut Context<Self>) {
        let rx = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(self.t().subtitles_dialog_title.into()),
        });
        cx.spawn(async move |this, cx| {
            if let Ok(Ok(Some(paths))) = rx.await
                && let Some(path) = paths.into_iter().next()
            {
                let _ = this.update(cx, |player, cx| {
                    let name = path
                        .file_name()
                        .unwrap_or_default()
                        .to_string_lossy()
                        .to_string();
                    let msg = player.t().subtitle_loaded(&name);
                    player.dispatch(PlayerCommand::LoadSubtitleFile(path), cx);
                    player.show_toast(ToastIcon::Subtitles, msg, cx);
                });
            }
        })
        .detach();
    }
}
