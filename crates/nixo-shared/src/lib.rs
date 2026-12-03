//! Módulos compartilhados agnósticos de interface gráfica do Nixo.
//!
//! Centraliza internacionalização (`i18n`), persistência de configurações (`settings`)
//! e varredura assíncrona de pastas de mídia (`scanner`) para uso tanto pelo frontend
//! `egui` (`nixo-app`) quanto pelo frontend `gpui` (`nixo-gpui`).

pub mod i18n;
pub mod scanner;
pub mod settings;
