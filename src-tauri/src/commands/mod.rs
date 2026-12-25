//! Tauri command handlers organized by domain.
//!
//! Each submodule contains related commands and their helper functions.
//! Import specific commands via their submodule (e.g., `commands::preferences::greet`).

pub mod antigravity;
pub mod antigravity_sessions;
pub mod audio;
pub mod channel;
pub mod channel_export;
pub mod chat;
pub mod claude;
pub mod claude_settings;
pub mod codex;
pub mod codex_auth_profiles;
pub mod codex_sessions;
pub mod config;
pub mod connectivity;
pub mod copilot;
pub mod droid_settings;
pub mod dsh;
pub mod dsh_config;
pub mod dsh_sessions;
pub mod env;
pub mod factory_auth_profiles;
pub mod hermes;
pub mod hermes_sessions;
pub mod image;
pub mod mcp;
pub mod minimax;
pub mod notifications;
pub mod omp;
pub mod omp_sessions;
pub mod openclaw;
pub mod opencode;
pub mod paths;
pub mod pi;
pub mod pi_sessions;
pub mod playground;
pub mod preferences;
pub mod recovery;
pub mod session_export;
pub mod sessions;
pub mod specs;
pub mod updater;
pub mod video;
pub mod window;
