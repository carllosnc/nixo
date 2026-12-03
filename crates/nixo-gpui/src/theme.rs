//! Design tokens do Nixo Neutral Design System para GPUI.
//!
//! Espelha a paleta oficial Tailwind CSS Zinc (50 a 950), preto OLED (`#000000`)
//! e o verde elétrico da marca Nixo (`#2fe50b`) utilizados no `nixo-app`.

#![allow(dead_code)]

use gpui::{Hsla, Pixels, px, rgb, rgba};

// ── Marca & Fundo de Vídeo ──
pub const ACCENT_GREEN_HEX: u32 = 0x2fe50b;
pub const BG_OLED_BLACK_HEX: u32 = 0x000000;

// ── Paleta Tailwind CSS Zinc Oficial ──
pub const ZINC_50_HEX: u32 = 0xfafafa;
pub const ZINC_100_HEX: u32 = 0xf4f4f5;
pub const ZINC_200_HEX: u32 = 0xe4e4e7;
pub const ZINC_300_HEX: u32 = 0xd4d4d8;
pub const ZINC_400_HEX: u32 = 0xa1a1aa;
pub const ZINC_500_HEX: u32 = 0x71717a;
pub const ZINC_600_HEX: u32 = 0x52525b;
pub const ZINC_700_HEX: u32 = 0x3f3f46;
pub const ZINC_800_HEX: u32 = 0x27272a;
pub const ZINC_850_HEX: u32 = 0x202023;
pub const ZINC_900_HEX: u32 = 0x18181b;
pub const ZINC_950_HEX: u32 = 0x09090b;

// ── Cores Semânticas ──
pub fn accent_green() -> Hsla {
    rgb(ACCENT_GREEN_HEX).into()
}

pub fn bg_oled_black() -> Hsla {
    rgb(BG_OLED_BLACK_HEX).into()
}

pub fn bg_base() -> Hsla {
    rgb(ZINC_950_HEX).into()
}

pub fn surface_low() -> Hsla {
    rgb(ZINC_900_HEX).into()
}

pub fn surface_med() -> Hsla {
    rgb(ZINC_800_HEX).into()
}

pub fn surface_high() -> Hsla {
    rgb(ZINC_700_HEX).into()
}

pub fn surface_card_hover() -> Hsla {
    rgb(ZINC_850_HEX).into()
}

pub fn surface_active() -> Hsla {
    rgb(ZINC_600_HEX).into()
}

pub fn text_primary() -> Hsla {
    rgb(ZINC_100_HEX).into()
}

pub fn text_secondary() -> Hsla {
    rgb(ZINC_400_HEX).into()
}

pub fn text_muted() -> Hsla {
    rgb(ZINC_500_HEX).into()
}

pub fn border_subtle() -> Hsla {
    rgba(0xffffff1a).into()
}

pub fn border_accent_subtle() -> Hsla {
    rgba(0x37a72166).into()
}

pub fn danger_surface() -> Hsla {
    rgb(0x2b1416).into()
}

pub fn danger_hover() -> Hsla {
    rgb(0x3d1a1e).into()
}

pub fn danger_text() -> Hsla {
    rgb(0xf87171).into()
}

pub fn osd_scrim_top() -> Hsla {
    rgba(0x000000b8).into()
}

pub fn osd_scrim_bottom() -> Hsla {
    rgba(0x000000cc).into()
}

pub fn ghost_hover() -> Hsla {
    rgba(0xffffff1f).into()
}

pub fn ghost_active() -> Hsla {
    rgba(0xffffff33).into()
}

// ── Raios de Curvatura ──
pub fn radius_sm() -> Pixels {
    px(6.0)
}

pub fn radius_md() -> Pixels {
    px(9.0)
}

pub fn radius_lg() -> Pixels {
    px(14.0)
}

pub fn radius_full() -> Pixels {
    px(999.0)
}

// ── Escala Tipográfica ──
pub fn text_display() -> Pixels {
    px(28.0)
}

pub fn text_section() -> Pixels {
    px(18.0)
}

pub fn text_card_title() -> Pixels {
    px(17.0)
}

pub fn text_body() -> Pixels {
    px(15.0)
}

pub fn text_sm() -> Pixels {
    px(13.5)
}

pub fn text_xs() -> Pixels {
    px(12.0)
}

/// Aplica a cor oficial da barra de título do Nixo (`#18181b` Zinc-900 + texto branco) via Win32 DWM.
#[cfg(target_os = "windows")]
pub fn apply_windows_titlebar_color() -> bool {
    type FindWindowW = unsafe extern "system" fn(*const u16, *const u16) -> *mut std::ffi::c_void;
    type GetWindowThreadProcessId =
        unsafe extern "system" fn(*mut std::ffi::c_void, *mut u32) -> u32;
    type SetWindowPos = unsafe extern "system" fn(
        *mut std::ffi::c_void,
        *mut std::ffi::c_void,
        i32,
        i32,
        i32,
        i32,
        u32,
    ) -> i32;
    type DwmSetWindowAttribute =
        unsafe extern "system" fn(*mut std::ffi::c_void, u32, *const std::ffi::c_void, u32) -> i32;

    // SAFETY: Carregamento dinâmico de bibliotecas padrão do sistema Windows (user32.dll e dwmapi.dll)
    // para estilizar exclusivamente a janela pertencente ao processo atual (validada via PID).
    unsafe {
        let Ok(user32) = libloading::Library::new("user32.dll") else {
            return false;
        };
        let Ok(dwmapi) = libloading::Library::new("dwmapi.dll") else {
            return false;
        };

        let find_window = user32.get::<FindWindowW>(b"FindWindowW\0");
        let get_pid = user32.get::<GetWindowThreadProcessId>(b"GetWindowThreadProcessId\0");
        let set_window_pos = user32.get::<SetWindowPos>(b"SetWindowPos\0");
        let set_attrib = dwmapi.get::<DwmSetWindowAttribute>(b"DwmSetWindowAttribute\0");

        let (Ok(find_window), Ok(get_pid), Ok(set_window_pos), Ok(set_attrib)) =
            (find_window, get_pid, set_window_pos, set_attrib)
        else {
            return false;
        };

        let title: Vec<u16> = "Nixo Media Player\0".encode_utf16().collect();
        let hwnd = find_window(std::ptr::null(), title.as_ptr());
        if hwnd.is_null() {
            return false;
        }

        let mut proc_id = 0u32;
        get_pid(hwnd, &raw mut proc_id);
        if proc_id != std::process::id() {
            return false;
        }

        // 1. DWMWA_USE_IMMERSIVE_DARK_MODE (20 e 19)
        let dark: u32 = 1;
        let _ = set_attrib(hwnd, 20, (&raw const dark).cast::<std::ffi::c_void>(), 4);
        let _ = set_attrib(hwnd, 19, (&raw const dark).cast::<std::ffi::c_void>(), 4);

        // 2. DWMWA_CAPTION_COLOR (35): Zinc-900 (#18181b) em formato COLORREF (0x00BBGGRR = 0x001B1818)
        let bg_caption: u32 = 0x001B_1818;
        let _ = set_attrib(
            hwnd,
            35,
            (&raw const bg_caption).cast::<std::ffi::c_void>(),
            4,
        );

        // 3. DWMWA_TEXT_COLOR (36): Branco Puro (#FFFFFF)
        let white_text: u32 = 0x00FF_FFFF;
        let _ = set_attrib(
            hwnd,
            36,
            (&raw const white_text).cast::<std::ffi::c_void>(),
            4,
        );

        // 4. DWMWA_BORDER_COLOR (34): Zinc-900 (#18181b)
        let _ = set_attrib(
            hwnd,
            34,
            (&raw const bg_caption).cast::<std::ffi::c_void>(),
            4,
        );

        // 5. DWMWA_SYSTEMBACKDROP_TYPE (38) = 1 (DWMSBT_NONE)
        let none_backdrop: u32 = 1;
        let _ = set_attrib(
            hwnd,
            38,
            (&raw const none_backdrop).cast::<std::ffi::c_void>(),
            4,
        );

        // 6. Redesenha a moldura imediatamente (SWP_FRAMECHANGED)
        const SWP_FRAMECHANGED: u32 = 0x0020;
        const SWP_NOMOVE: u32 = 0x0002;
        const SWP_NOSIZE: u32 = 0x0001;
        const SWP_NOZORDER: u32 = 0x0004;
        const SWP_NOACTIVATE: u32 = 0x0010;
        let _ = set_window_pos(
            hwnd,
            std::ptr::null_mut(),
            0,
            0,
            0,
            0,
            SWP_FRAMECHANGED | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE,
        );

        true
    }
}

#[cfg(not(target_os = "windows"))]
pub fn apply_windows_titlebar_color() -> bool {
    true
}
