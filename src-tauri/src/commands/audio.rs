//! Playground audio commands (Tauri wrappers).
//!
//! Core logic lives in `droidgear-core`.

use droidgear_core::audio::{
    self, AudioModel, AudioTaskParams, AudioTaskRecord, AudioTaskSnapshot,
};
use tauri::command;

/// Loads the audio models configured for the Playground.
#[command]
#[specta::specta]
pub fn load_audio_models() -> Result<Vec<AudioModel>, String> {
    audio::load_audio_models()
}

/// Persists the audio models configured for the Playground.
#[command]
#[specta::specta]
pub fn save_audio_models(models: Vec<AudioModel>) -> Result<(), String> {
    audio::save_audio_models(&models)
}

/// Loads persisted Playground audio tasks.
#[command]
#[specta::specta]
pub fn load_audio_tasks() -> Result<Vec<AudioTaskRecord>, String> {
    audio::load_audio_tasks()
}

/// Persists Playground audio tasks.
#[command]
#[specta::specta]
pub fn save_audio_tasks(tasks: Vec<AudioTaskRecord>) -> Result<(), String> {
    audio::save_audio_tasks(&tasks)
}

/// Generates, separates or dubs audio with Seed Audio 1.5.
#[command]
#[specta::specta]
pub async fn create_audio_task(
    model: AudioModel,
    task_id: String,
    params: AudioTaskParams,
) -> Result<AudioTaskSnapshot, String> {
    audio::create_audio_task(&model, &task_id, &params).await
}
