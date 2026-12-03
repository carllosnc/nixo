//! Abas de Velocidade, Áudio e Idioma do popover de configurações.

use gpui::{Context, IntoElement, ParentElement, StatefulInteractiveElement, Styled, div, px};
use nixo_core::{PlayerCommand, detect_flag_code};
use nixo_shared::i18n::Language;

use super::components::{
    ChoiceLeading, choice_row, menu_divider, section_label, segmented_stepper, stepper_segment,
};
use super::track_picker::{TRACK_INLINE_THRESHOLD, track_lang_code, track_select_trigger};
use super::{SPEED_CHOICES, SettingsTab, is_normal_speed};
use crate::assets;
use crate::player::NixoGpuiPlayer;
use crate::theme;
use crate::toast::ToastIcon;

impl NixoGpuiPlayer {
    pub(super) fn select_speed(&mut self, speed: f32, cx: &mut Context<Self>) {
        let t = self.t();
        let val = if is_normal_speed(speed) {
            format!("{} (1.0x)", t.speed_normal)
        } else {
            format!("{speed}x")
        };
        let msg = format!("{}: {val}", t.menu_speed);
        self.dispatch(PlayerCommand::SetSpeed(speed), cx);
        self.show_toast(ToastIcon::Speed, msg, cx);
    }

    pub(super) fn select_audio_track(&mut self, track_id: Option<i64>, cx: &mut Context<Self>) {
        let t = self.t();
        let detail = match track_id {
            Some(id) => self
                .status
                .audio_tracks
                .iter()
                .find(|tr| tr.id == id)
                .map(|tr| tr.localized_display_name(t.audio_track_prefix))
                .unwrap_or_else(|| format!("{} {id}", t.audio_track_prefix)),
            None => t.audio_disable.to_string(),
        };
        let msg = format!("{}: {detail}", t.menu_audio);
        self.dispatch(PlayerCommand::SetAudioTrack(track_id), cx);
        self.show_toast(ToastIcon::Audio, msg, cx);
    }

    pub(super) fn select_language(&mut self, lang: Language, cx: &mut Context<Self>) {
        self.language = lang;
        self.persist_settings();
        let msg = format!("{}: {}", self.t().menu_language, lang.display_name());
        self.show_toast(ToastIcon::Language, msg, cx);
    }

    pub(super) fn render_tab_speed(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.t();
        let mut col = div()
            .flex()
            .flex_col()
            .gap(px(2.0))
            .child(self.popover_header(t.speed_title, SettingsTab::Main, cx));

        for (idx, speed) in SPEED_CHOICES.into_iter().enumerate() {
            let selected = (self.status.speed - speed).abs() < 0.01;
            let label = if is_normal_speed(speed) {
                format!("{} (1.0x)", t.speed_normal)
            } else {
                format!("{speed}x")
            };
            col = col.child(
                choice_row(
                    ("speed", idx),
                    ChoiceLeading::None,
                    label,
                    selected,
                    self.settings_is_focused(idx),
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.select_speed(speed, cx);
                })),
            );
        }

        col
    }

    pub(super) fn render_tab_audio(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.t();
        let mut col = div()
            .flex()
            .flex_col()
            .gap(px(2.0))
            .child(self.popover_header(t.audio_track_title, SettingsTab::Main, cx));

        let tracks = &self.status.audio_tracks;
        if tracks.is_empty() {
            return col.child(
                div()
                    .px(px(12.0))
                    .py(px(10.0))
                    .text_size(theme::text_xs())
                    .text_color(theme::text_muted())
                    .child(t.audio_no_tracks),
            );
        }

        let none_selected = !tracks.iter().any(|tr| tr.selected);
        let sync_idx = if tracks.len() > TRACK_INLINE_THRESHOLD {
            let active_track = tracks.iter().find(|tr| tr.selected);
            let badge = active_track
                .and_then(track_lang_code)
                .map(gpui::SharedString::from);
            let active_label = active_track
                .map(|tr| tr.localized_display_name(t.audio_track_prefix))
                .unwrap_or_else(|| t.audio_disabled.to_string());
            col = col.child(section_label(t.audio_track_title)).child(
                track_select_trigger(
                    "aud-track-select",
                    !none_selected,
                    badge,
                    active_label,
                    tracks.len(),
                    self.settings_is_focused(0),
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.settings_focus = 0;
                    this.navigate_settings_tab(SettingsTab::AudioTracks, true, cx);
                })),
            );
            1
        } else {
            for (idx, track) in tracks.iter().enumerate() {
                let id = track.id;
                let flag = detect_flag_code(track.lang.as_deref(), track.title.as_deref());
                let label = track.localized_display_name(t.audio_track_prefix);
                col = col.child(
                    choice_row(
                        ("audio-tr", idx),
                        ChoiceLeading::Flag(flag),
                        label,
                        track.selected,
                        self.settings_is_focused(idx),
                    )
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.select_audio_track(Some(id), cx);
                    })),
                );
            }

            let off_idx = tracks.len();
            col = col.child(
                choice_row(
                    "audio-off",
                    ChoiceLeading::Icon(assets::ICON_BAN),
                    t.audio_disable,
                    none_selected,
                    self.settings_is_focused(off_idx),
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.select_audio_track(None, cx);
                })),
            );
            tracks.len() + 1
        };

        let delay = self.status.audio_delay;
        col.child(menu_divider()).child(segmented_stepper(
            t.audio_sync,
            self.settings_is_focused(sync_idx),
            stepper_segment("aud-delay-minus", "-0.1s", false).on_click(cx.listener(
                |this, _, _, cx| {
                    let next = ((this.status.audio_delay - 0.1) * 10.0).round() / 10.0;
                    this.dispatch(PlayerCommand::SetAudioDelay(next), cx);
                },
            )),
            stepper_segment("aud-delay-reset", format!("{delay:+.1}s"), true).on_click(
                cx.listener(|this, _, _, cx| {
                    this.dispatch(PlayerCommand::SetAudioDelay(0.0), cx);
                }),
            ),
            stepper_segment("aud-delay-plus", "+0.1s", false).on_click(cx.listener(
                |this, _, _, cx| {
                    let next = ((this.status.audio_delay + 0.1) * 10.0).round() / 10.0;
                    this.dispatch(PlayerCommand::SetAudioDelay(next), cx);
                },
            )),
        ))
    }

    pub(super) fn render_tab_language(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let t = self.t();
        let mut col = div()
            .flex()
            .flex_col()
            .gap(px(2.0))
            .child(self.popover_header(t.menu_language, SettingsTab::Main, cx));

        for (idx, lang) in Language::ALL.into_iter().enumerate() {
            let selected = self.language == lang;
            let flag = lang.flag();
            col = col.child(
                choice_row(
                    ("lang", idx),
                    ChoiceLeading::Flag(flag),
                    lang.display_name(),
                    selected,
                    self.settings_is_focused(idx),
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.select_language(lang, cx);
                })),
            );
        }

        col
    }
}
