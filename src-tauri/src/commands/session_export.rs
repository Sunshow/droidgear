//! Tauri commands for session Markdown batch export.

use droidgear_core::session_export::{self, BatchSessionExportRequest, BatchSessionExportResult};

/// Batch-export multiple sessions of a given client into separate `.md` files in `output_dir`.
#[tauri::command]
#[specta::specta]
pub async fn batch_export_sessions(
    request: BatchSessionExportRequest,
) -> Result<BatchSessionExportResult, String> {
    tauri::async_runtime::spawn_blocking(move || session_export::batch_export_sessions(&request))
        .await
        .map_err(|e| format!("Session export task failed: {e}"))?
}
