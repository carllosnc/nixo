//! AssetSource com ícones SVG vetoriais embarcados para o GPUI.
//!
//! Substitui os desenhos procedurais manuais do `egui` por SVGs Lucide/bandeiras
//! renderizados nativamente pela GPU do GPUI sem arquivos externos em tempo de execução.

#![allow(dead_code)]

use std::borrow::Cow;

use gpui::{AssetSource, Hsla, Result, SharedString, Styled, Svg, px, svg};
use nixo_core::FlagCode;

pub const IMG_LOGO: &str = "images/logo.png";
pub const IMG_FOLDER_3D: &str = "images/folder_3d.png";
pub const IMG_VIDEO_CLAPPER: &str = "images/video_clapper.png";

const LOGO_PNG: &[u8] = include_bytes!("../../../assets/logo.png");
const FOLDER_3D_PNG: &[u8] = include_bytes!("../../../assets/folder_3d.png");
const VIDEO_CLAPPER_PNG: &[u8] = include_bytes!("../../../assets/video_clapper.png");

const INTER_REGULAR: &[u8] = include_bytes!("../../../assets/fonts/Inter-Regular.ttf");
const INTER_BOLD: &[u8] = include_bytes!("../../../assets/fonts/Inter-Bold.ttf");
const JETBRAINS_MONO_REGULAR: &[u8] =
    include_bytes!("../../../assets/fonts/JetBrainsMono-Regular.ttf");
const JETBRAINS_MONO_BOLD: &[u8] = include_bytes!("../../../assets/fonts/JetBrainsMono-Bold.ttf");

pub const UI_FONT_FAMILY: &str = "Inter";
pub const MONO_FONT_FAMILY: &str = "JetBrains Mono";

/// Registra as fontes embutidas do Nixo (Inter e JetBrains Mono) no `text_system` do GPUI.
pub fn register_fonts(cx: &mut gpui::App) {
    if let Err(err) = cx.text_system().add_fonts(vec![
        Cow::Borrowed(INTER_REGULAR),
        Cow::Borrowed(INTER_BOLD),
        Cow::Borrowed(JETBRAINS_MONO_REGULAR),
        Cow::Borrowed(JETBRAINS_MONO_BOLD),
    ]) {
        tracing::warn!("Falha ao registrar fontes embutidas do Nixo: {err}");
    }
}

pub const ICON_PLAY: &str = "icons/play.svg";
pub const ICON_PAUSE: &str = "icons/pause.svg";
pub const ICON_VOLUME: &str = "icons/volume.svg";
pub const ICON_VOLUME_MUTE: &str = "icons/volume-mute.svg";
pub const ICON_MAXIMIZE: &str = "icons/maximize.svg";
pub const ICON_MINIMIZE: &str = "icons/minimize.svg";
pub const ICON_FOLDER_OPEN: &str = "icons/folder-open.svg";
pub const ICON_FOLDER_PLUS: &str = "icons/folder-plus.svg";
pub const ICON_FILE: &str = "icons/file.svg";
pub const ICON_LANGUAGES: &str = "icons/languages.svg";
pub const ICON_ARROW_LEFT: &str = "icons/arrow-left.svg";
pub const ICON_X: &str = "icons/x.svg";
pub const ICON_SUBTITLES: &str = "icons/subtitles.svg";
pub const ICON_CAMERA: &str = "icons/camera.svg";
pub const ICON_TRASH: &str = "icons/trash.svg";
pub const ICON_LIST: &str = "icons/list.svg";
pub const ICON_SETTINGS: &str = "icons/settings.svg";
pub const ICON_SKIP_BACK: &str = "icons/skip-back.svg";
pub const ICON_SKIP_FORWARD: &str = "icons/skip-forward.svg";
pub const ICON_HOME: &str = "icons/home.svg";
pub const ICON_AUDIO: &str = "icons/audio.svg";
pub const ICON_REPEAT: &str = "icons/repeat.svg";
pub const ICON_ASPECT_FIT: &str = "icons/aspect-fit.svg";
pub const ICON_PIP: &str = "icons/pip.svg";
pub const ICON_CHECK: &str = "icons/check.svg";
pub const ICON_CHEVRON_LEFT: &str = "icons/chevron-left.svg";
pub const ICON_CHEVRON_RIGHT: &str = "icons/chevron-right.svg";
pub const ICON_MONITOR: &str = "icons/monitor.svg";
pub const ICON_SLIDERS: &str = "icons/sliders.svg";
pub const ICON_GAUGE: &str = "icons/gauge.svg";
pub const ICON_GLOBE: &str = "icons/globe.svg";
pub const ICON_BAN: &str = "icons/ban.svg";
pub const ICON_UPLOAD: &str = "icons/upload.svg";
pub const ICON_SPARKLES: &str = "icons/sparkles.svg";

pub struct NixoAssets;

impl AssetSource for NixoAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        let bytes = match path {
            IMG_LOGO => Some(LOGO_PNG),
            IMG_FOLDER_3D => Some(FOLDER_3D_PNG),
            IMG_VIDEO_CLAPPER => Some(VIDEO_CLAPPER_PNG),
            _ => embedded_svg(path).map(str::as_bytes),
        };
        Ok(bytes.map(Cow::Borrowed))
    }

    fn list(&self, _path: &str) -> Result<Vec<SharedString>> {
        Ok(ALL_ICON_PATHS
            .iter()
            .map(|p| SharedString::from(*p))
            .collect())
    }
}

/// Helper para renderizar um ícone SVG embutido com tamanho e cor explícitos.
pub fn icon(path: &'static str, size_px: f32, color: Hsla) -> Svg {
    svg()
        .path(path)
        .size(px(size_px))
        .text_color(color)
        .flex_shrink_0()
}

/// Retorna o caminho do SVG de bandeira correspondente ao `FlagCode`.
pub fn flag_path(code: FlagCode) -> &'static str {
    match code {
        FlagCode::Brazil => "flags/br.svg",
        FlagCode::Portugal => "flags/pt.svg",
        FlagCode::USA => "flags/us.svg",
        FlagCode::UK => "flags/gb.svg",
        FlagCode::Spain => "flags/es.svg",
        FlagCode::Japan => "flags/jp.svg",
        FlagCode::France => "flags/fr.svg",
        FlagCode::Germany => "flags/de.svg",
        FlagCode::Italy => "flags/it.svg",
        FlagCode::SouthKorea => "flags/kr.svg",
        FlagCode::China => "flags/cn.svg",
        FlagCode::Russia => "flags/ru.svg",
        FlagCode::Generic => "flags/generic.svg",
    }
}

const ALL_ICON_PATHS: &[&str] = &[
    ICON_PLAY,
    ICON_PAUSE,
    ICON_VOLUME,
    ICON_VOLUME_MUTE,
    ICON_MAXIMIZE,
    ICON_MINIMIZE,
    ICON_FOLDER_OPEN,
    ICON_SUBTITLES,
    ICON_CAMERA,
    ICON_TRASH,
    ICON_LIST,
    ICON_SETTINGS,
    ICON_SKIP_BACK,
    ICON_SKIP_FORWARD,
    ICON_HOME,
    ICON_AUDIO,
    ICON_REPEAT,
    ICON_PIP,
    ICON_CHECK,
    ICON_CHEVRON_LEFT,
    ICON_CHEVRON_RIGHT,
];

fn embedded_svg(path: &str) -> Option<&'static str> {
    match path {
        ICON_PLAY => Some(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="currentColor"><polygon points="6 4 20 12 6 20 6 4"/></svg>"#,
        ),
        ICON_PAUSE => Some(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="currentColor"><rect x="6" y="4" width="4" height="16" rx="1"/><rect x="14" y="4" width="4" height="16" rx="1"/></svg>"#,
        ),
        ICON_VOLUME => Some(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5"/><path d="M15.54 8.46a5 5 0 0 1 0 7.07"/><path d="M19.07 4.93a10 10 0 0 1 0 14.14"/></svg>"#,
        ),
        ICON_VOLUME_MUTE => Some(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5"/><line x1="22" y1="9" x2="16" y2="15"/><line x1="16" y1="9" x2="22" y2="15"/></svg>"#,
        ),
        ICON_MAXIMIZE => Some(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M8.5 3.5H5.5a2 2 0 0 0-2 2v3"/><path d="M20.5 8.5v-3a2 2 0 0 0-2-2h-3"/><path d="M3.5 15.5v3a2 2 0 0 0 2 2h3"/><path d="M15.5 20.5h3a2 2 0 0 0 2-2v-3"/></svg>"#,
        ),
        ICON_MINIMIZE => Some(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M8.5 3.5v3a2 2 0 0 1-2 2h-3"/><path d="M20.5 8.5h-3a2 2 0 0 1-2-2v-3"/><path d="M3.5 15.5h3a2 2 0 0 1 2 2v3"/><path d="M15.5 20.5v-3a2 2 0 0 1 2-2h3"/></svg>"#,
        ),
        ICON_FOLDER_OPEN => Some(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M2 6a2 2 0 0 1 2-2h5l2 2h9a2 2 0 0 1 2 2v10a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V6z"/></svg>"#,
        ),
        ICON_FOLDER_PLUS => Some(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 10v6"/><path d="M9 13h6"/><path d="M20 20a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.9a2 2 0 0 1-1.69-.9L9.6 3.9A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13a2 2 0 0 0 2 2Z"/></svg>"#,
        ),
        ICON_FILE => Some(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M15 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7Z"/><path d="M14 2v4a2 2 0 0 0 2 2h4"/></svg>"#,
        ),
        ICON_LANGUAGES => Some(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m5 8 6 6"/><path d="m4 14 6-6 2-3"/><path d="M2 5h12"/><path d="M7 2h1"/><path d="m22 22-5-10-5 10"/><path d="M14 18h6"/></svg>"#,
        ),
        ICON_ARROW_LEFT => Some(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m12 19-7-7 7-7"/><path d="M19 12H5"/></svg>"#,
        ),
        ICON_X => Some(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M18 6 6 18"/><path d="m6 6 12 12"/></svg>"#,
        ),
        ICON_SUBTITLES => Some(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="2" y="4" width="20" height="16" rx="2"/><path d="M7 15h4"/><path d="M15 15h2"/><path d="M7 11h2"/><path d="M13 11h4"/></svg>"#,
        ),
        ICON_CAMERA => Some(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M22 18a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V9a2 2 0 0 1 2-2h3.5L9.5 4h5l2 3H20a2 2 0 0 1 2 2z"/><circle cx="12" cy="13.5" r="3.5"/></svg>"#,
        ),
        ICON_TRASH => Some(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="3 6 5 6 21 6"/><path d="M19 6l-1 14a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2L5 6"/><path d="M10 11v6"/><path d="M14 11v6"/></svg>"#,
        ),
        ICON_LIST => Some(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><line x1="8" y1="6" x2="21" y2="6"/><line x1="8" y1="12" x2="21" y2="12"/><line x1="8" y1="18" x2="21" y2="18"/><circle cx="4" cy="6" r="1"/><circle cx="4" cy="12" r="1"/><circle cx="4" cy="18" r="1"/></svg>"#,
        ),
        ICON_SETTINGS => Some(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="-1 -1 26 26" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09a1.65 1.65 0 0 0-1-1.51 1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09a1.65 1.65 0 0 0 1.51-1 1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33H9a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82V9a1.65 1.65 0 0 0 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z"/></svg>"#,
        ),
        ICON_SKIP_BACK => Some(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polygon points="19 20 9 12 19 4 19 20"/><line x1="5" y1="19" x2="5" y2="5"/></svg>"#,
        ),
        ICON_SKIP_FORWARD => Some(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polygon points="5 4 15 12 5 20 5 4"/><line x1="19" y1="5" x2="19" y2="19"/></svg>"#,
        ),
        ICON_HOME => Some(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M3 10.5 12 3.5l9 7V19a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/><polyline points="9 21 9 13 15 13 15 21"/></svg>"#,
        ),
        ICON_AUDIO => Some(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M9 18V5l12-2v13"/><circle cx="6" cy="18" r="3"/><circle cx="18" cy="16" r="3"/></svg>"#,
        ),
        ICON_REPEAT => Some(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="17 3 20 6 17 9"/><path d="M4 11V9a3 3 0 0 1 3-3h13"/><polyline points="7 21 4 18 7 15"/><path d="M20 13v2a3 3 0 0 1-3 3H4"/></svg>"#,
        ),
        ICON_ASPECT_FIT => Some(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="2" y="4" width="20" height="16" rx="2"/><line x1="6" y1="8" x2="6" y2="16"/><line x1="18" y1="8" x2="18" y2="16"/></svg>"#,
        ),
        ICON_PIP => Some(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="2" y="4" width="20" height="16" rx="2"/><rect x="11.5" y="10.5" width="7.5" height="6" rx="1" fill="currentColor" stroke="none"/></svg>"#,
        ),
        ICON_CHECK => Some(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5" stroke-linecap="round" stroke-linejoin="round"><polyline points="20 6 9 17 4 12"/></svg>"#,
        ),
        ICON_CHEVRON_LEFT => Some(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="15 18 9 12 15 6"/></svg>"#,
        ),
        ICON_CHEVRON_RIGHT => Some(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polyline points="9 18 15 12 9 6"/></svg>"#,
        ),
        ICON_MONITOR => Some(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="2" y="3" width="20" height="14" rx="2"/><line x1="8" y1="21" x2="16" y2="21"/><line x1="12" y1="17" x2="12" y2="21"/></svg>"#,
        ),
        ICON_SLIDERS => Some(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><line x1="21" y1="4" x2="14" y2="4"/><line x1="10" y1="4" x2="3" y2="4"/><line x1="21" y1="12" x2="12" y2="12"/><line x1="8" y1="12" x2="3" y2="12"/><line x1="21" y1="20" x2="16" y2="20"/><line x1="12" y1="20" x2="3" y2="20"/><circle cx="12" cy="4" r="2"/><circle cx="10" cy="12" r="2"/><circle cx="14" cy="20" r="2"/></svg>"#,
        ),
        ICON_GAUGE => Some(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="m12 14 4-4"/><path d="M3.34 19a10 10 0 1 1 17.32 0"/></svg>"#,
        ),
        ICON_GLOBE => Some(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><path d="M12 2a14.5 14.5 0 0 0 0 20 14.5 14.5 0 0 0 0-20"/><path d="M2 12h20"/></svg>"#,
        ),
        ICON_BAN => Some(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><path d="m4.9 4.9 14.2 14.2"/></svg>"#,
        ),
        ICON_UPLOAD => Some(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><polyline points="17 8 12 3 7 8"/><line x1="12" y1="3" x2="12" y2="15"/></svg>"#,
        ),
        ICON_SPARKLES => Some(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><path d="m12 3-1.912 5.813a2 2 0 0 1-1.275 1.275L3 12l5.813 1.912a2 2 0 0 1 1.275 1.275L12 21l1.912-5.813a2 2 0 0 1 1.275-1.275L21 12l-5.813-1.912a2 2 0 0 1-1.275-1.275L12 3Z"/></svg>"#,
        ),
        "flags/br.svg" => Some(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 16"><rect width="24" height="16" rx="2" fill="#009c3b"/><polygon points="12,2 22,8 12,14 2,8" fill="#ffdf00"/><circle cx="12" cy="8" r="3.4" fill="#002776"/></svg>"##,
        ),
        "flags/pt.svg" => Some(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 16"><rect width="24" height="16" rx="2" fill="#da291c"/><rect width="9" height="16" rx="2" fill="#046a38"/><circle cx="9" cy="8" r="3" fill="#ffdf00"/></svg>"##,
        ),
        "flags/us.svg" => Some(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 16"><rect width="24" height="16" rx="2" fill="#ffffff"/><rect y="0" width="24" height="2.3" fill="#b22234"/><rect y="4.6" width="24" height="2.3" fill="#b22234"/><rect y="9.2" width="24" height="2.3" fill="#b22234"/><rect y="13.7" width="24" height="2.3" fill="#b22234"/><rect width="10" height="8.5" fill="#3c3b6e"/></svg>"##,
        ),
        "flags/gb.svg" => Some(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 16"><rect width="24" height="16" rx="2" fill="#012169"/><path d="M0,0 L24,16 M24,0 L0,16" stroke="#ffffff" stroke-width="3"/><path d="M12,0 V16 M0,8 H24" stroke="#ffffff" stroke-width="4.5"/><path d="M12,0 V16 M0,8 H24" stroke="#c8102e" stroke-width="2.5"/></svg>"##,
        ),
        "flags/es.svg" => Some(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 16"><rect width="24" height="16" rx="2" fill="#aa151b"/><rect y="4" width="24" height="8" fill="#f1bf00"/></svg>"##,
        ),
        "flags/jp.svg" => Some(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 16"><rect width="24" height="16" rx="2" fill="#ffffff"/><circle cx="12" cy="8" r="4.5" fill="#bc002d"/></svg>"##,
        ),
        "flags/fr.svg" => Some(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 16"><rect width="8" height="16" fill="#0055a4"/><rect x="8" width="8" height="16" fill="#ffffff"/><rect x="16" width="8" height="16" fill="#ef4135"/></svg>"##,
        ),
        "flags/de.svg" => Some(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 16"><rect width="24" height="5.3" fill="#000000"/><rect y="5.3" width="24" height="5.4" fill="#dd0000"/><rect y="10.7" width="24" height="5.3" fill="#ffce00"/></svg>"##,
        ),
        "flags/it.svg" => Some(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 16"><rect width="8" height="16" fill="#009246"/><rect x="8" width="8" height="16" fill="#ffffff"/><rect x="16" width="8" height="16" fill="#ce2b37"/></svg>"##,
        ),
        "flags/kr.svg" => Some(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 16"><rect width="24" height="16" rx="2" fill="#ffffff"/><circle cx="12" cy="8" r="4" fill="#cd2e3a"/><path d="M8,8 A4,4 0 0,0 16,8 Z" fill="#0047a0"/></svg>"##,
        ),
        "flags/cn.svg" => Some(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 16"><rect width="24" height="16" rx="2" fill="#de2910"/><circle cx="6" cy="5.5" r="2.2" fill="#ffde00"/></svg>"##,
        ),
        "flags/ru.svg" => Some(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 16"><rect width="24" height="5.3" fill="#ffffff"/><rect y="5.3" width="24" height="5.4" fill="#0039a6"/><rect y="10.7" width="24" height="5.3" fill="#d52b1e"/></svg>"##,
        ),
        "flags/generic.svg" => Some(
            r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 16"><rect width="24" height="16" rx="2" fill="#3f3f46"/><circle cx="12" cy="8" r="4.5" fill="none" stroke="#a1a1aa" stroke-width="1.5"/></svg>"##,
        ),
        _ => None,
    }
}
