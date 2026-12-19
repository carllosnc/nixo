//! Gerenciador de miniaturas assíncronas da biblioteca de mídia para o Nixo GPUI.
//!
//! Consome `nixo_engine::ThumbnailService`, converte RGBA -> BGRA *in-place* para
//! `gpui::RenderImage` e realiza evicção LRU com `cx.drop_image` (zero vazamento de VRAM).

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;

use gpui::{App, RenderImage, Window};
use image::{Frame, RgbaImage};
use nixo_engine::{ThumbnailResult, ThumbnailService};
use smallvec::smallvec;

const MAX_CACHED_VIDEOS: usize = 256;
const MAX_UPLOADS_PER_FRAME: usize = 3;

#[derive(Debug, Clone, Default)]
pub struct MediaDetails {
    pub duration: Option<Duration>,
    pub width: Option<u32>,
    pub height: Option<u32>,
}

impl MediaDetails {
    pub fn duration_formatted(&self) -> Option<String> {
        self.duration.map(nixo_core::format_duration)
    }

    pub fn resolution_formatted(&self) -> Option<String> {
        let w = self.width.unwrap_or(0);
        let h = self.height.unwrap_or(0);
        if w == 0 && h == 0 {
            return None;
        }
        let label = match h {
            2160.. => "4K",
            1440..=2159 => "1440p",
            1080..=1439 => "1080p",
            720..=1079 => "720p",
            480..=719 => "480p",
            360..=479 => "360p",
            _ if w >= 3840 => "4K",
            _ if w >= 2560 => "1440p",
            _ if w >= 1920 => "1080p",
            _ if w >= 1280 => "720p",
            _ => return Some(format!("{w}×{h}")),
        };
        Some(label.to_string())
    }
}

pub fn parse_resolution_from_name(name: &str) -> Option<&'static str> {
    let lower = name.to_ascii_lowercase();
    if lower.contains("2160p") || lower.contains("4k") || lower.contains("uhd") {
        Some("4K")
    } else if lower.contains("1440p") || lower.contains("2k") {
        Some("1440p")
    } else if lower.contains("1080p") || lower.contains("fhd") {
        Some("1080p")
    } else if lower.contains("720p") || (lower.contains("hd") && !lower.contains("hdtv")) {
        Some("720p")
    } else if lower.contains("480p") || lower.contains("sd") {
        Some("480p")
    } else {
        None
    }
}

pub struct ThumbnailManager {
    service: Option<ThumbnailService>,
    images: HashMap<PathBuf, Arc<RenderImage>>,
    details: HashMap<PathBuf, MediaDetails>,
    requested: HashSet<PathBuf>,
    pending_uploads: Vec<ThumbnailResult>,
    access_order: Vec<PathBuf>,
    in_flight: usize,
}

impl ThumbnailManager {
    pub fn new() -> Self {
        Self {
            service: ThumbnailService::new(),
            images: HashMap::new(),
            details: HashMap::new(),
            requested: HashSet::new(),
            pending_uploads: Vec::new(),
            access_order: Vec::new(),
            in_flight: 0,
        }
    }

    pub fn has_pending(&self) -> bool {
        self.in_flight > 0 || !self.pending_uploads.is_empty()
    }

    pub fn get(&self, path: &Path) -> Option<Arc<RenderImage>> {
        self.images.get(path).cloned()
    }

    pub fn get_details(&self, path: &Path) -> Option<&MediaDetails> {
        self.details.get(path)
    }

    pub fn request(&mut self, path: &Path) {
        if self.requested.insert(path.to_path_buf())
            && let Some(service) = &self.service
        {
            self.in_flight += 1;
            service.request(path.to_path_buf());
        }
    }

    pub fn poll(&mut self, window: &mut Window, cx: &mut App) {
        let Some(service) = &self.service else {
            return;
        };

        while let Some(res) = service.try_recv() {
            self.in_flight = self.in_flight.saturating_sub(1);
            if res.duration_secs.is_some() || res.width.is_some() || res.height.is_some() {
                self.details.insert(
                    res.path.clone(),
                    MediaDetails {
                        duration: res.duration_secs.map(Duration::from_secs_f64),
                        width: res.width,
                        height: res.height,
                    },
                );
            }
            if !res.frames.is_empty() {
                self.pending_uploads.push(res);
            }
        }

        let count = self.pending_uploads.len().min(MAX_UPLOADS_PER_FRAME);
        for mut res in self.pending_uploads.drain(..count) {
            let Some(mut first) = res.frames.drain(..1).next() else {
                continue;
            };
            for px_chunk in first.rgba.as_chunks_mut::<4>().0 {
                px_chunk.swap(0, 2);
            }
            let Some(rgba_img) = RgbaImage::from_raw(first.width, first.height, first.rgba) else {
                continue;
            };
            let render_img = Arc::new(RenderImage::new(smallvec![Frame::new(rgba_img)]));
            if let Some(prev) = self.images.insert(res.path.clone(), render_img) {
                cx.drop_image(prev, Some(window));
            }
            self.access_order.retain(|p| p != &res.path);
            self.access_order.push(res.path);
        }

        while self.access_order.len() > MAX_CACHED_VIDEOS {
            let oldest = self.access_order.remove(0);
            if let Some(evicted) = self.images.remove(&oldest) {
                cx.drop_image(evicted, Some(window));
            }
            self.requested.remove(&oldest);
        }
    }
}
