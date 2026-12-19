# Changelog

All notable changes to the **Nixo Media Player** project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

---

## [0.2.1] - 2026-12-19

### Changed
- **Direct BGRA Video Output (`nixo-engine` / `nixo-gpui`)**: `MediaBackend::set_prefer_bgra` lets `libmpv` render `bgra` directly for GPUI (with channel-aware `VideoEqualizer::apply_to_pixels`), eliminating the per-frame CPU `RGBA -> BGRA` byte swap.
- **Buffer Reuse & Zero-Fill (`nixo-engine`)**: Added `MediaBackend::recycle_video_buffer` and a spare pixel buffer in `MpvBackend`, and switched buffer resizing to `0` instead of `255`.
- **Browser List Virtualization (`nixo-gpui`)**: Added viewport + overscan culling in `render_browser_view` so only visible and nearby rows render and request thumbnails, and raised `MAX_CACHED_VIDEOS` from `64` to `256`.
- **Event-Driven Worker Wakeups (`nixo-engine`)**: Replaced `1–2 ms` busy-sleep loops in `ThumbnailService` and `PreviewWorker` with `thread::park_timeout` woken by libmpv's render update callback, and removed the `30 ms` post-stop delay.

### Fixed
- **Idle 60 FPS GPUI Repaints (`nixo-gpui`)**: `tick_state` now only calls `cx.notify()` during active playback, animations, state changes, or pending home loads, reducing idle polling to `250 ms` on Home and `100 ms` when paused.

## [0.2.0] - 2026-12-02

### Added
- **GPUI Native Frontend (`nixo-gpui`)**: Rewritten desktop UI powered by GPUI and Direct3D 11, reducing RAM usage by ~31%, VRAM by ~22% (with zero texture leaks), and CPU usage by ~54% on 4K HDR playback compared to the previous frontend.
- **Redesigned Settings Popover**: Standardized Nixo Neutral Design System (`#141416`, `#27272A`, `#2FE50B`), full keyboard navigation (`↑`/`↓`/`←`/`→`/`Enter`/`Backspace`/`Esc`), smooth horizontal slide transitions, persistent open state with confirmation Toasts, and direct top-level access to **Subtitle Style** (including vertical positioning).
- **Compact Track Select & Picker**: Files with more than 4 subtitle or audio tracks automatically switch to a clean Select trigger with a dedicated scrollable picker and colorful native language flags.
- **Fluid Responsive OSD & Native Tooltips**: Continuous viewport-aware scaling (`20px–26px` icons) with 4 progressive density tiers (`Full`, `Medium`, `Compact`, `Mini`), optically aligned SVG icons, and native tooltips with keyboard shortcut badges.
- **Floating Playlist Sidebar**: Elevated floating drawer with smooth 60 FPS enter/exit slide+fade animations, exact scroll tracking, and crisp text truncation.

### Changed
- **Instant Async Keyframe Seek**: Switched `libmpv` seeks to non-blocking `mpv_command_async` with keyframe seeking, eliminated duplicate seeks on mouse-up, and paused preview thumbnail contention during jumps.
- **1:1 Physical Viewport Rendering**: Video frames render at exact physical viewport pixels to keep `libass` subtitles razor-sharp without fractional downscale aliasing.

## [0.1.1] - 2026-11-15

### Added
- **End-of-Playback Replay**: Media now remains on the final frame when playback finishes (`PlaybackState::Ended`) instead of returning immediately to the folders screen, with a centered neutral Replay overlay button and a Replay icon/tooltip in the OSD bar and Mini-Player.

### Fixed
- **libmpv Replay State Sync**: Immediately reset cached playback position and request the first frame when restarting playback from `eof-reached`.
- **Landing Page Font & Icon Flicker**: Subset `Material Symbols Outlined` to the exact icons used with `display=block`, reserved icon bounding boxes to prevent layout shift, and gated initial reveal on `document.fonts.ready` (with a 350ms fallback) to eliminate FOUT/FOUC.

## [0.1.0] - 2026-10-26

### Added
- **100% Native Rust GUI**: High-performance desktop media player built with `eframe`, `egui`, and `wgpu`. Instant startup, zero webviews, and low memory footprint (< 35 MB RAM idle).
- **libmpv Video Engine**: Dynamic runtime linking via `libloading` with full hardware-accelerated decoding support (`D3D11VA`, `NVDEC`, `VAAPI`, `VideoToolbox`).
- **Synthetic Test Engine**: Built-in 60 FPS GPU fallback backend (`SyntheticBackend`) allowing complete UI and playback state testing without external video libraries.
- **Picture-in-Picture (PiP)**: Compact borderless mini-player with free screen dragging, aspect ratio preservation, and double-click instant restore.
- **Virtualized Playlist Drawer**: Smooth animated drawer capable of rendering 10,000+ media files with $O(1)$ memory usage, natural alphanumeric sorting, and edge scrolling.
- **Real-Time Video Equalizer**: Zero-latency Brightness, Contrast, Saturation, and Gamma adjustments operating in the 32-bit RGBA GPU rendering pipeline.
- **Subtitle & Caption Engine**: Full support for embedded and external subtitle formats (`.ass`, `.ssa`, `.srt`, `.vtt`, `.sub`) with custom font selection, styling, and real-time delay synchronization (`Z` / `X` shortcuts).
- **Procedural Vector UI**: Scalable GPU-rendered control icons, volume bars, seeking sliders, and country/language flags.
- **Seek Preview Thumbnail Cache**: Real-time thumbnail preview card upon seekbar hover with non-blocking background frame extraction.
- **Windows Packaging & Installer**: Automated scripts for generating standalone portable `.zip` bundles and Inno Setup `.exe` installers with file associations and Windows context menu integration.
- **CI/CD Automation**: GitHub Actions workflow generating cross-platform artifacts (Windows `.zip`/`.exe` and Linux `.tar.gz`) with SHA-256 checksums on tag creation.
- **Web Landing Page**: Modern showcase website in `docs/` with dual-source video hero streaming (WebM VP9 + MP4 H.264 faststart fallback) and balanced responsive layouts.

### Changed
- Reorganized section headers and grid breakpoints on the landing page to ensure fluid responsiveness on mobile and tablet viewports.
- Repositioned category icons above card titles in the Supported Media section for optimal visual alignment.

### Fixed
- Addressed awkward line breaks in badge pills (`Lossless Hi-Res`, `Styling & Sync`) and section titles across narrow and tablet screen sizes.
