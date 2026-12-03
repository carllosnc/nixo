//! Sistema de notificações flutuantes (Toasts) e captura de tela para o Nixo GPUI.

#![allow(dead_code)]

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use gpui::{
    Hsla, InteractiveElement, IntoElement, MouseButton, ParentElement, StatefulInteractiveElement,
    Styled, div, px,
};

use crate::assets;
use crate::theme;

const TOAST_DURATION: Duration = Duration::from_millis(2800);
const FADE_IN_SECS: f32 = 0.18;
const FADE_OUT_SECS: f32 = 0.30;

/// Ícone exibido à esquerda na notificação Toast.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastIcon {
    Camera,
    Trash,
    Play,
    Subtitles,
    Audio,
    Folder,
    Repeat,
    Speed,
    Video,
    Language,
}

impl ToastIcon {
    fn svg_path(self) -> &'static str {
        match self {
            Self::Camera => assets::ICON_CAMERA,
            Self::Trash => assets::ICON_TRASH,
            Self::Play => assets::ICON_PLAY,
            Self::Subtitles => assets::ICON_SUBTITLES,
            Self::Audio => assets::ICON_AUDIO,
            Self::Folder => assets::ICON_FOLDER_OPEN,
            Self::Repeat => assets::ICON_REPEAT,
            Self::Speed => assets::ICON_GAUGE,
            Self::Video => assets::ICON_MONITOR,
            Self::Language => assets::ICON_GLOBE,
        }
    }

    fn color(self) -> Hsla {
        match self {
            Self::Camera
            | Self::Play
            | Self::Subtitles
            | Self::Audio
            | Self::Repeat
            | Self::Speed
            | Self::Video
            | Self::Language => theme::accent_green(),
            Self::Trash => theme::danger_text(),
            Self::Folder => theme::text_primary(),
        }
    }
}

/// Estado de uma notificação temporária flutuante no topo do player.
#[derive(Debug, Clone)]
pub struct ToastNotification {
    pub icon: ToastIcon,
    pub message: String,
    pub path: Option<PathBuf>,
    pub created_at: Instant,
    pub duration: Duration,
}

impl ToastNotification {
    pub fn new(icon: ToastIcon, message: impl Into<String>) -> Self {
        Self {
            icon,
            message: message.into(),
            path: None,
            created_at: Instant::now(),
            duration: TOAST_DURATION,
        }
    }

    pub fn with_path(icon: ToastIcon, message: impl Into<String>, path: PathBuf) -> Self {
        Self {
            icon,
            message: message.into(),
            path: Some(path),
            created_at: Instant::now(),
            duration: TOAST_DURATION,
        }
    }

    pub fn is_expired(&self) -> bool {
        self.created_at.elapsed() >= self.duration
    }

    pub fn alpha(&self) -> f32 {
        let total = self.duration.as_secs_f32();
        let elapsed = self.created_at.elapsed().as_secs_f32();
        let fade_in = (elapsed / FADE_IN_SECS).clamp(0.0, 1.0);
        let fade_out = ((total - elapsed) / FADE_OUT_SECS).clamp(0.0, 1.0);
        fade_in.min(fade_out)
    }
}

/// Renderiza o Toast flutuante centralizado no topo da janela.
pub fn render_toast(toast: &ToastNotification) -> impl IntoElement {
    let alpha = toast.alpha();
    let slide_y = 20.0 + (1.0 - alpha) * -10.0;
    let path_for_click = toast.path.clone();

    let mut pill = div()
        .id("nixo-toast-pill")
        .max_w(px(520.0))
        .flex()
        .items_center()
        .gap_2p5()
        .px_4()
        .py_2()
        .rounded(theme::radius_full())
        .bg(theme::surface_med())
        .border_1()
        .border_color(theme::border_subtle())
        .shadow_lg()
        .opacity(alpha)
        .on_mouse_down(MouseButton::Left, |_, _, cx| {
            cx.stop_propagation();
        })
        .child(assets::icon(
            toast.icon.svg_path(),
            16.0,
            toast.icon.color(),
        ))
        .child(
            div()
                .max_w(px(460.0))
                .overflow_hidden()
                .text_ellipsis()
                .whitespace_nowrap()
                .text_size(theme::text_sm())
                .text_color(theme::text_primary())
                .child(toast.message.clone()),
        );

    if let Some(path) = path_for_click {
        pill = pill
            .cursor_pointer()
            .hover(|s| s.bg(theme::surface_high()))
            .on_click(move |_, _, _| {
                reveal_in_file_manager(&path);
            });
    }

    div()
        .absolute()
        .top(px(slide_y))
        .left_0()
        .right_0()
        .flex()
        .justify_center()
        .child(pill)
}

/// Gera o caminho padrão de captura de tela na pasta Imagens/Nixo.
pub fn prepare_screenshot_path() -> PathBuf {
    let dir = dirs::picture_dir()
        .or_else(dirs::home_dir)
        .unwrap_or_else(|| PathBuf::from("."))
        .join("Nixo");
    let _ = std::fs::create_dir_all(&dir);
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    dir.join(format!("nixo_screenshot_{ts}.png"))
}

/// Revela o arquivo no gerenciador de arquivos nativo do sistema operacional.
pub fn reveal_in_file_manager(path: &Path) {
    #[cfg(target_os = "windows")]
    {
        let _ = std::process::Command::new("explorer")
            .arg(format!("/select,{}", path.display()))
            .spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open")
            .arg("-R")
            .arg(path)
            .spawn();
    }
    #[cfg(all(not(target_os = "windows"), not(target_os = "macos")))]
    {
        if let Some(parent) = path.parent() {
            let _ = std::process::Command::new("xdg-open").arg(parent).spawn();
        }
    }
}
