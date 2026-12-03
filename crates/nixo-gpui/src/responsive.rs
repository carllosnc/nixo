//! Estratégia responsiva de layout e escala fluida do OSD.
//!
//! Combina dois mecanismos complementares:
//! 1. **Escala fluida contínua** (`lerp` com pixel-snapping): dimensiona ícones, hitboxes,
//!    espaçamentos, seekbar e tipografia suavemente conforme a largura da viewport e fullscreen,
//!    sem saltos visuais bruscos durante o redimensionamento.
//! 2. **Degradação progressiva em 4 níveis (`OsdTier`)**: oculta controles secundários de forma
//!    gradual (`Full` -> `Medium` -> `Compact` -> `Mini`), garantindo zero colisão mesmo em
//!    janelas estreitas.

use gpui::Window;

/// Nível de densidade de controles visíveis na barra inferior (espelha a estratégia do `nixo-app`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OsdTier {
    /// >= 840px: todos os controles, volume inline e contador de playlist.
    Full,
    /// 660px..840px: oculta atalhos de baixa frequência (Screenshot, Aspect Fit) e contador inline.
    Medium,
    /// 480px..660px: oculta Repeat, Home e slider de volume (mantém botão Mute).
    Compact,
    /// < 480px: modo minimalista (Play, Mute, Tempo atual, Settings, Fullscreen).
    Mini,
}

impl OsdTier {
    pub fn from_width(width: f32) -> Self {
        if width >= 840.0 {
            Self::Full
        } else if width >= 660.0 {
            Self::Medium
        } else if width >= 480.0 {
            Self::Compact
        } else {
            Self::Mini
        }
    }
}

/// Métricas responsivas completas da barra OSD, seekbar e overlays ancorados.
#[derive(Debug, Clone, Copy)]
pub struct OsdLayout {
    #[allow(dead_code)]
    pub tier: OsdTier,
    pub viewport_w: f32,
    pub viewport_h: f32,
    // ── Botões e ícones (escala fluida) ──
    pub button_size: f32,
    pub icon_size: f32,
    pub icon_play_size: f32,
    pub icon_skip_size: f32,
    pub button_gap: f32,
    pub badge_dot_size: f32,
    pub badge_inset_top: f32,
    pub badge_inset_right: f32,
    pub repeat_badge_font: f32,
    // ── Barra inferior e superior ──
    pub row_height: f32,
    pub bar_px: f32,
    pub bar_pb: f32,
    pub bar_pt: f32,
    pub bar_gap: f32,
    pub top_bar_h: f32,
    pub top_bar_pt: f32,
    pub top_title_size: f32,
    // ── Volume e tipografia ──
    pub volume_width: f32,
    pub volume_track_h: f32,
    pub volume_knob_size: f32,
    pub time_font_size: f32,
    pub playlist_font_size: f32,
    // ── Seekbar e preview ──
    pub seekbar_hit_h: f32,
    pub seekbar_track_h: f32,
    pub seekbar_track_active_h: f32,
    pub seekbar_knob_size: f32,
    pub preview_w: f32,
    pub preview_h: f32,
    // ── Visibilidade progressiva (`OsdTier`) ──
    pub show_skip_buttons: bool,
    pub show_volume_slider: bool,
    pub show_total_duration: bool,
    pub show_playlist_counter: bool,
    pub show_home_and_repeat: bool,
    pub show_aspect_and_screenshot: bool,
    pub show_subtitles: bool,
    pub show_pip: bool,
}

#[inline]
fn lerp_round(a: f32, b: f32, t: f32) -> f32 {
    (a + (b - a) * t).round()
}

impl OsdLayout {
    /// Calcula o layout responsivo a partir da janela atual do GPUI.
    pub fn from_window(window: &Window) -> Self {
        let size = window.viewport_size();
        Self::from_dimensions(
            f32::from(size.width),
            f32::from(size.height),
            window.is_fullscreen(),
        )
    }

    /// Calcula o layout responsivo a partir de largura/altura lógicas e estado de fullscreen.
    pub fn from_dimensions(viewport_w: f32, viewport_h: f32, is_fullscreen: bool) -> Self {
        let tier = OsdTier::from_width(viewport_w);

        // Fator contínuo t ∈ [0.0, 1.0] de 600px até 1920px lógicos, com leve boost em fullscreen
        // para compensar DPI scaling (125%/150%) em monitores 1080p.
        let raw_t = ((viewport_w - 600.0) / (1920.0 - 600.0)).clamp(0.0, 1.0);
        let t = if is_fullscreen {
            (raw_t + 0.18).min(1.0)
        } else {
            raw_t
        };

        let icon_size = lerp_round(20.0, 26.0, t);
        let icon_play_size = lerp_round(23.0, 29.0, t);
        let icon_skip_size = lerp_round(19.0, 25.0, t);
        let button_size = lerp_round(36.0, 46.0, t);
        let button_gap = lerp_round(2.0, 6.0, t);

        let badge_dot_size = lerp_round(6.0, 8.0, t);
        let badge_inset_top = ((button_size - icon_size) * 0.5 - 2.0).max(3.0).round();
        let badge_inset_right = ((button_size - icon_size) * 0.5 - 3.0).max(3.0).round();

        let preview_w = lerp_round(152.0, 224.0, t);
        let preview_h = (preview_w * 9.0 / 16.0).round();

        Self {
            tier,
            viewport_w,
            viewport_h,
            button_size,
            icon_size,
            icon_play_size,
            icon_skip_size,
            button_gap,
            badge_dot_size,
            badge_inset_top,
            badge_inset_right,
            repeat_badge_font: lerp_round(9.0, 11.0, t),
            row_height: button_size + 4.0,
            bar_px: lerp_round(12.0, 24.0, t),
            bar_pb: lerp_round(8.0, 14.0, t),
            bar_pt: lerp_round(36.0, 60.0, t),
            bar_gap: lerp_round(3.0, 5.0, t),
            top_bar_h: lerp_round(72.0, 104.0, t),
            top_bar_pt: lerp_round(14.0, 22.0, t),
            top_title_size: lerp_round(13.0, 16.0, t),
            volume_width: lerp_round(76.0, 110.0, t),
            volume_track_h: if t > 0.6 { 5.0 } else { 4.0 },
            volume_knob_size: lerp_round(11.0, 14.0, t),
            time_font_size: lerp_round(12.0, 15.0, t),
            playlist_font_size: lerp_round(11.0, 13.0, t),
            seekbar_hit_h: lerp_round(16.0, 22.0, t),
            seekbar_track_h: if t > 0.65 { 5.0 } else { 4.0 },
            seekbar_track_active_h: lerp_round(6.0, 8.0, t),
            seekbar_knob_size: lerp_round(13.0, 17.0, t),
            preview_w,
            preview_h,
            show_skip_buttons: !matches!(tier, OsdTier::Mini),
            show_volume_slider: matches!(tier, OsdTier::Full | OsdTier::Medium),
            show_total_duration: !matches!(tier, OsdTier::Mini),
            show_playlist_counter: matches!(tier, OsdTier::Full),
            show_home_and_repeat: matches!(tier, OsdTier::Full | OsdTier::Medium),
            show_aspect_and_screenshot: matches!(tier, OsdTier::Full),
            show_subtitles: !matches!(tier, OsdTier::Mini),
            show_pip: !matches!(tier, OsdTier::Mini),
        }
    }

    /// Altura útil ocupada pelos controles inferiores + seekbar (usada para ancorar overlays).
    pub fn bottom_controls_height(&self) -> f32 {
        self.bar_pb + self.row_height + self.bar_gap + self.seekbar_hit_h
    }

    /// Distância inferior ideal para o card de thumbnail preview da seekbar.
    pub fn seek_preview_bottom(&self) -> f32 {
        self.bottom_controls_height() + 14.0
    }

    /// Distância inferior ideal para o popover de Configurações.
    pub fn settings_popover_bottom(&self) -> f32 {
        self.bottom_controls_height() + 10.0
    }

    /// Largura do popover de Configurações adaptada a janelas estreitas.
    pub fn settings_popover_width(&self) -> f32 {
        (self.viewport_w - 24.0).clamp(280.0, 344.0)
    }

    /// Margem direita do popover alinhada com o padding lateral da barra inferior.
    pub fn settings_popover_right(&self) -> f32 {
        self.bar_px.max(12.0)
    }

    /// Largura máxima do título na barra superior proporcional à viewport.
    pub fn top_title_max_width(&self) -> f32 {
        (self.viewport_w * 0.62).clamp(220.0, 960.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scale_grows_smoothly_with_viewport() {
        let small = OsdLayout::from_dimensions(600.0, 400.0, false);
        let mid = OsdLayout::from_dimensions(1120.0, 680.0, false);
        let large = OsdLayout::from_dimensions(1920.0, 1080.0, false);

        assert!(small.icon_size < mid.icon_size);
        assert!(mid.icon_size < large.icon_size);
        assert!(small.button_size < mid.button_size);
        assert!(mid.button_size < large.button_size);
        assert!(large.icon_size >= 25.0);
    }

    #[test]
    fn fullscreen_gives_gentle_scale_boost() {
        let windowed = OsdLayout::from_dimensions(1280.0, 720.0, false);
        let fullscreen = OsdLayout::from_dimensions(1280.0, 720.0, true);
        assert!(fullscreen.icon_size >= windowed.icon_size);
        assert!(fullscreen.button_size >= windowed.button_size);
    }

    #[test]
    fn progressive_tiers_degrade_gracefully() {
        let full = OsdLayout::from_dimensions(960.0, 600.0, false);
        assert_eq!(full.tier, OsdTier::Full);
        assert!(full.show_aspect_and_screenshot);
        assert!(full.show_playlist_counter);
        assert!(full.show_home_and_repeat);
        assert!(full.show_volume_slider);

        let medium = OsdLayout::from_dimensions(720.0, 480.0, false);
        assert_eq!(medium.tier, OsdTier::Medium);
        assert!(!medium.show_aspect_and_screenshot);
        assert!(!medium.show_playlist_counter);
        assert!(medium.show_home_and_repeat);
        assert!(medium.show_volume_slider);

        let compact = OsdLayout::from_dimensions(540.0, 380.0, false);
        assert_eq!(compact.tier, OsdTier::Compact);
        assert!(!compact.show_home_and_repeat);
        assert!(!compact.show_volume_slider);
        assert!(compact.show_subtitles);
        assert!(compact.show_pip);
        assert!(compact.show_total_duration);

        let mini = OsdLayout::from_dimensions(420.0, 300.0, false);
        assert_eq!(mini.tier, OsdTier::Mini);
        assert!(!mini.show_skip_buttons);
        assert!(!mini.show_subtitles);
        assert!(!mini.show_pip);
        assert!(!mini.show_total_duration);
    }
}
