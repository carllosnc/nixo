//! Ações e atalhos de teclado globais do Nixo GPUI.
//!
//! Mantém paridade direta com o mapeamento de atalhos de `nixo-app/src/input.rs`.

use gpui::{App, KeyBinding, actions};

actions!(
    nixo_player,
    [
        TogglePlayPause,
        SeekBack,
        SeekForward,
        VolumeUp,
        VolumeDown,
        ToggleMute,
        ToggleSubtitles,
        CycleSubtitleTrack,
        CycleAudioTrack,
        SubDelayDown,
        SubDelayUp,
        AudioDelayDown,
        AudioDelayUp,
        ToggleVideoFit,
        ToggleFullscreen,
        ToggleMiniPlayer,
        TakeScreenshot,
        OpenFile,
        GoHome,
        EscapeAction,
        ConfirmAction,
        BackspaceAction,
        TogglePlaylistDrawer,
        CycleRepeatMode,
        NextTrack,
        PrevTrack,
        QuitApp,
    ]
);

pub fn register_keybindings(cx: &mut App) {
    cx.bind_keys([
        // Reprodução & Navegação temporal
        KeyBinding::new("space", TogglePlayPause, None),
        KeyBinding::new("left", SeekBack, None),
        KeyBinding::new("right", SeekForward, None),
        // Áudio & Volume
        KeyBinding::new("up", VolumeUp, None),
        KeyBinding::new("down", VolumeDown, None),
        KeyBinding::new("m", ToggleMute, None),
        KeyBinding::new("b", CycleAudioTrack, None),
        KeyBinding::new("j", AudioDelayDown, None),
        KeyBinding::new("k", AudioDelayUp, None),
        // Legendas
        KeyBinding::new("v", ToggleSubtitles, None),
        KeyBinding::new("s", CycleSubtitleTrack, None),
        KeyBinding::new("z", SubDelayDown, None),
        KeyBinding::new("x", SubDelayUp, None),
        // Vídeo, Tela Cheia & Captura
        KeyBinding::new("a", ToggleVideoFit, None),
        KeyBinding::new("f", ToggleFullscreen, None),
        KeyBinding::new("f11", ToggleFullscreen, None),
        KeyBinding::new("i", ToggleMiniPlayer, None),
        KeyBinding::new("ctrl-s", TakeScreenshot, None),
        KeyBinding::new("p", TakeScreenshot, None),
        // Arquivos, Playlist & Janela
        KeyBinding::new("ctrl-o", OpenFile, None),
        KeyBinding::new("o", OpenFile, None),
        KeyBinding::new("home", GoHome, None),
        KeyBinding::new("escape", EscapeAction, None),
        KeyBinding::new("enter", ConfirmAction, None),
        KeyBinding::new("backspace", BackspaceAction, None),
        KeyBinding::new("l", TogglePlaylistDrawer, None),
        KeyBinding::new("r", CycleRepeatMode, None),
        KeyBinding::new("shift-n", NextTrack, None),
        KeyBinding::new("pagedown", NextTrack, None),
        KeyBinding::new("shift-p", PrevTrack, None),
        KeyBinding::new("pageup", PrevTrack, None),
        KeyBinding::new("ctrl-q", QuitApp, None),
    ]);
}
