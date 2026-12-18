//! Playground audio models and Seed Audio 1.5 protocol client.
//!
//! Seed Audio 1.5 accepts text, reference audio, reference video and a
//! reference image, and returns a complete generated audio track (or labeled
//! stems for separation). The same model also performs video dubbing through
//! its `dubbing_config` mode. Requests are synchronous: the upstream answers
//! once with the result tracks, so a task only stays `running` while the HTTP
//! request is in flight.
//!
//! The wire is Ark's content generation endpoint at
//! `/api/v3/contents/generations`. New API relays Ark/Seed Audio under
//! `/doubao`, so a New API channel gets that prefix automatically. Models,
//! task history and custom-endpoint secrets live next to the video/image files
//! under `~/.droidgear/playground/`.

use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use specta::Type;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use crate::channel::ChannelType;
use crate::playground::{self, authorized, format_api_error, send_json, snippet, ResolvedSource};

const AUDIO_MODELS_FILE: &str = "audio_models.json";
const AUDIO_TASKS_FILE: &str = "audio_tasks.json";
const AUDIO_SECRETS_FILE: &str = "audio_secrets.json";
const AUDIO_MEDIA_DIR: &str = "audio";
const GENERATION_TIMEOUT: Duration = Duration::from_secs(600);
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(300);
const MAX_AUDIO_BYTES: usize = 256 * 1024 * 1024;
const MAX_REFERENCE_AUDIOS: usize = 6;

/// Output formats accepted by Seed Audio 1.5.
pub const AUDIO_FORMATS: [&str; 4] = ["wav", "mp3", "pcm", "ogg_opus"];
/// Sample rates accepted by Seed Audio 1.5.
pub const AUDIO_SAMPLE_RATES: [u32; 6] = [8000, 16000, 24000, 32000, 44100, 48000];

// ============================================================================
// Types
// ============================================================================

/// Audio wire protocol used by a playground model.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, Type, PartialEq, Eq, Default)]
#[serde(rename_all = "kebab-case")]
pub enum AudioProtocol {
    /// Ark Seed Audio 1.5 (`/api/v3/contents/generations`).
    #[default]
    SeedAudio,
}

/// Where an audio model gets its endpoint and credentials.
#[derive(Debug, Clone, Serialize, Deserialize, Type, PartialEq)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum AudioSource {
    /// Reuse an existing channel. `token_id` is the token selected when the
    /// model was imported; `None` lets the resolver pick the first active one.
    Channel {
        #[serde(rename = "channelId")]
        channel_id: String,
        #[serde(rename = "tokenId")]
        token_id: Option<f64>,
    },
    /// A standalone endpoint with its own API key.
    Custom {
        #[serde(rename = "baseUrl")]
        base_url: String,
        #[serde(rename = "apiKey")]
        api_key: String,
    },
}

/// An audio model configured for the playground.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AudioModel {
    pub id: String,
    pub name: String,
    pub model_id: String,
    pub source: AudioSource,
    pub protocol: AudioProtocol,
    /// Editable suggestion lists. Older files may predate them; defaulting
    /// keeps the rest of the file loadable instead of failing the whole list.
    #[serde(default)]
    pub output_formats: Vec<String>,
    #[serde(default)]
    pub sample_rates: Vec<u32>,
    #[serde(default)]
    pub target_languages: Vec<String>,
}

/// Lifecycle of one playground audio task. Generation is a single request, so
/// a task only stays `running` while the request is in flight.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, Type, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum AudioTaskStatus {
    Running,
    Completed,
    Failed,
}

/// Which Seed Audio 1.5 module the form is using.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, Type, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum AudioMode {
    /// Text-to-audio with optional reference audio/video/image.
    #[default]
    Generate,
    /// Split one source audio into labeled stems.
    Separate,
    /// Dub a source video into a target language.
    Dub,
}

/// One generated audio track, surfaced to the UI and stored with the task.
#[derive(Debug, Clone, Serialize, Deserialize, Type, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AudioAsset {
    /// Absolute path of the downloaded file under the playground media
    /// directory. Absent when the upstream only returned a link that could not
    /// be saved.
    pub local_path: Option<String>,
    /// Remote URL, kept so the audio can still be played or re-downloaded.
    pub url: Option<String>,
    pub mime_type: String,
    /// Label returned by the upstream for separation stems, e.g. `vocals`.
    pub track_type: Option<String>,
    pub description: Option<String>,
}

/// Form values captured when an audio task was submitted.
#[derive(Debug, Clone, Serialize, Deserialize, Type, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AudioTaskParams {
    pub mode: AudioMode,
    pub prompt: String,
    /// One reference audio per line (URLs or `speaker://` IDs), up to six.
    pub reference_audios: String,
    pub reference_video: String,
    pub reference_image: String,
    pub separate_audio: String,
    pub dub_video: String,
    pub target_language: String,
    pub output_format: String,
    pub sample_rate: String,
    pub speech_rate: String,
    pub loudness_rate: String,
    pub pitch_rate: String,
    pub include: String,
    /// Empty means default, otherwise `true` or `false`.
    pub watermark: String,
    pub extra_json: String,
}

/// A playground audio task persisted under
/// `~/.droidgear/playground/audio_tasks.json`.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AudioTaskRecord {
    pub id: String,
    pub model_id: String,
    pub model_name: String,
    /// Snapshot of the model at submit time. Custom API keys are stripped on
    /// disk and merged back from `audio_secrets.json` on load.
    pub model: AudioModel,
    pub params: AudioTaskParams,
    pub status: AudioTaskStatus,
    pub tracks: Vec<AudioAsset>,
    /// Text returned with the audio, e.g. a translation note or warning.
    pub response_text: Option<String>,
    pub created_at: i64,
    pub completed_at: Option<i64>,
    pub error: Option<String>,
}

/// One protocol result, normalized for the playground UI.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct AudioTaskSnapshot {
    pub tracks: Vec<AudioAsset>,
    pub response_text: Option<String>,
    /// Milliseconds since the Unix epoch.
    pub completed_at: i64,
}

// ============================================================================
// Paths and persistence
// ============================================================================

pub fn audio_models_path_for_home(home: &Path) -> PathBuf {
    playground::playground_dir(home).join(AUDIO_MODELS_FILE)
}

pub fn audio_tasks_path_for_home(home: &Path) -> PathBuf {
    playground::playground_dir(home).join(AUDIO_TASKS_FILE)
}

pub fn audio_secrets_path_for_home(home: &Path) -> PathBuf {
    playground::playground_dir(home).join(AUDIO_SECRETS_FILE)
}

pub fn audio_media_dir_for_home(home: &Path) -> PathBuf {
    playground::media_dir(home).join(AUDIO_MEDIA_DIR)
}

/// Loads playground audio models, merging custom-endpoint API keys back in.
pub fn load_audio_models() -> Result<Vec<AudioModel>, String> {
    load_audio_models_for_home(&crate::paths::get_home_dir()?)
}

pub fn load_audio_models_for_home(home: &Path) -> Result<Vec<AudioModel>, String> {
    let path = audio_models_path_for_home(home);
    if !path.exists() {
        return Ok(Vec::new());
    }
    let content =
        fs::read_to_string(&path).map_err(|e| format!("Failed to read audio models file: {e}"))?;
    if content.trim().is_empty() {
        return Ok(Vec::new());
    }
    let mut models: Vec<AudioModel> = serde_json::from_str(&content)
        .map_err(|e| format!("Failed to parse audio models file: {e}"))?;
    let secrets = load_secrets_for_home(home);
    for model in &mut models {
        if let AudioSource::Custom { api_key, .. } = &mut model.source {
            if let Some(secret) = secrets.get(&model.id) {
                *api_key = secret.clone();
            }
        }
    }
    Ok(models)
}

/// Saves playground audio models. Custom-endpoint API keys are stripped from
/// the model file and written to an owner-only secrets file instead.
pub fn save_audio_models(models: &[AudioModel]) -> Result<(), String> {
    save_audio_models_for_home(&crate::paths::get_home_dir()?, models)
}

pub fn save_audio_models_for_home(home: &Path, models: &[AudioModel]) -> Result<(), String> {
    let mut sanitized = models.to_vec();
    let mut secrets = HashMap::new();
    for model in &mut sanitized {
        if let AudioSource::Custom { api_key, .. } = &mut model.source {
            let trimmed = api_key.trim();
            if !trimmed.is_empty() {
                secrets.insert(model.id.clone(), trimmed.to_string());
            }
            api_key.clear();
        }
    }

    let dir = playground::playground_dir(home);
    fs::create_dir_all(&dir).map_err(|e| format!("Failed to create playground directory: {e}"))?;

    playground::write_secrets(&audio_secrets_path_for_home(home), &secrets, "audio")?;
    playground::write_json(
        &audio_models_path_for_home(home),
        &sanitized,
        "audio models",
    )
}

/// Loads persisted playground tasks and reattaches custom-endpoint API keys.
pub fn load_audio_tasks() -> Result<Vec<AudioTaskRecord>, String> {
    load_audio_tasks_for_home(&crate::paths::get_home_dir()?)
}

pub fn load_audio_tasks_for_home(home: &Path) -> Result<Vec<AudioTaskRecord>, String> {
    let path = audio_tasks_path_for_home(home);
    if !path.exists() {
        return Ok(Vec::new());
    }
    let content = fs::read_to_string(&path)
        .map_err(|error| format!("Failed to read audio tasks file: {error}"))?;
    if content.trim().is_empty() {
        return Ok(Vec::new());
    }
    let mut tasks: Vec<AudioTaskRecord> = serde_json::from_str(&content)
        .map_err(|error| format!("Failed to parse audio tasks file: {error}"))?;
    // A task id becomes a media file name; drop corrupt records rather than
    // letting them reach the file writer.
    tasks.retain(|task| validate_task_id(&task.id).is_ok());

    let secrets = load_secrets_for_home(home);
    for task in &mut tasks {
        if let AudioSource::Custom { api_key, .. } = &mut task.model.source {
            if let Some(secret) = secrets.get(&task.model.id) {
                *api_key = secret.clone();
            }
        }
    }
    Ok(tasks)
}

/// Persists playground tasks. Custom-endpoint API keys are stripped from the
/// task file; they are read back from `audio_secrets.json` by model id.
pub fn save_audio_tasks(tasks: &[AudioTaskRecord]) -> Result<(), String> {
    save_audio_tasks_for_home(&crate::paths::get_home_dir()?, tasks)
}

pub fn save_audio_tasks_for_home(home: &Path, tasks: &[AudioTaskRecord]) -> Result<(), String> {
    let mut sanitized = tasks.to_vec();
    for task in &mut sanitized {
        if let AudioSource::Custom { api_key, .. } = &mut task.model.source {
            api_key.clear();
        }
    }

    let dir = playground::playground_dir(home);
    fs::create_dir_all(&dir)
        .map_err(|error| format!("Failed to create playground directory: {error}"))?;
    playground::write_json(&audio_tasks_path_for_home(home), &sanitized, "audio tasks")
}

fn load_secrets_for_home(home: &Path) -> HashMap<String, String> {
    playground::read_secrets(&audio_secrets_path_for_home(home), "Audio")
}

fn validate_task_id(task_id: &str) -> Result<(), String> {
    if task_id.is_empty() {
        return Err("Task ID is empty.".to_string());
    }
    if task_id.len() > 200
        || !task_id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    {
        return Err("Task ID contains unsupported characters.".to_string());
    }
    Ok(())
}

// ============================================================================
// Source resolution and URLs
// ============================================================================

async fn resolve_source(model: &AudioModel) -> Result<ResolvedSource, String> {
    match &model.source {
        AudioSource::Custom { base_url, api_key } => {
            playground::resolve_custom_source(base_url, api_key)
        }
        AudioSource::Channel {
            channel_id,
            token_id,
        } => playground::resolve_channel_source(channel_id, *token_id).await,
    }
}

fn trimmed(base: &str) -> &str {
    base.trim().trim_end_matches('/')
}

/// Base URL that ends at Ark's content generation endpoint.
///
/// New API serves the doubao plugin's native wire under `/doubao`, so a New
/// API channel gets that prefix unless its base URL already carries it. A
/// custom endpoint is used as-is, which lets the user include `/doubao`
/// themselves when they point at a New API-compatible gateway.
fn audio_generations_url(base: &str, channel_type: Option<&ChannelType>) -> String {
    let mut base = trimmed(base).to_string();
    for suffix in [
        "/api/v3/contents/generations/tasks",
        "/api/v3/contents/generations",
    ] {
        if let Some(stripped) = base.strip_suffix(suffix) {
            base = stripped.trim_end_matches('/').to_string();
            break;
        }
    }
    if matches!(channel_type, Some(ChannelType::NewApi)) && !base.ends_with("/doubao") {
        base.push_str("/doubao");
    }
    format!("{}/api/v3/contents/generations", base.trim_end_matches('/'))
}

// ============================================================================
// Request parsing and body building
// ============================================================================

fn parse_extra(extra_json: &str) -> Result<Map<String, Value>, String> {
    if extra_json.trim().is_empty() {
        return Ok(Map::new());
    }
    match serde_json::from_str::<Value>(extra_json) {
        Ok(Value::Object(map)) => Ok(map),
        Ok(_) => Err("Advanced parameters must be a JSON object.".to_string()),
        Err(error) => Err(format!("Advanced parameters are not valid JSON: {error}")),
    }
}

/// Splits a list typed by the user on commas or any whitespace.
fn parse_list(value: &str) -> Vec<String> {
    value
        .split(|character: char| character.is_whitespace() || character == ',' || character == '，')
        .map(str::trim)
        .filter(|item| !item.is_empty())
        .map(str::to_string)
        .collect()
}

fn parse_optional_rate(value: &str, label: &str) -> Result<Option<u32>, String> {
    let value = value.trim();
    if value.is_empty() {
        return Ok(None);
    }
    let parsed = value
        .parse::<u32>()
        .map_err(|_| format!("{label} must be a whole number."))?;
    if !AUDIO_SAMPLE_RATES.contains(&parsed) {
        return Err(format!(
            "Sample rate must be one of {AUDIO_SAMPLE_RATES:?}."
        ));
    }
    Ok(Some(parsed))
}

fn parse_optional_i32(value: &str, label: &str) -> Result<Option<i32>, String> {
    let value = value.trim();
    if value.is_empty() {
        return Ok(None);
    }
    let parsed = value
        .parse::<i32>()
        .map_err(|_| format!("{label} must be a whole number."))?;
    Ok(Some(parsed))
}

fn parse_optional_bool(value: &str, label: &str) -> Result<Option<bool>, String> {
    match value.trim().to_ascii_lowercase().as_str() {
        "" => Ok(None),
        "true" | "1" => Ok(Some(true)),
        "false" | "0" => Ok(Some(false)),
        _ => Err(format!("{label} must be true or false.")),
    }
}

fn validate_output_format(value: &str) -> Result<String, String> {
    let value = value.trim();
    let format = if value.is_empty() { "wav" } else { value };
    if !AUDIO_FORMATS.contains(&format) {
        return Err(format!("Output format must be one of {AUDIO_FORMATS:?}."));
    }
    Ok(format.to_string())
}

#[derive(Debug)]
struct AudioRequest {
    model: String,
    mode: AudioMode,
    prompt: String,
    reference_audios: Vec<String>,
    reference_video: Option<String>,
    reference_image: Option<String>,
    separate_audio: Option<String>,
    dub_video: Option<String>,
    target_language: Option<String>,
    output_format: String,
    sample_rate: Option<u32>,
    speech_rate: Option<i32>,
    loudness_rate: Option<i32>,
    pitch_rate: Option<i32>,
    include: Vec<String>,
    watermark: Option<bool>,
    extra: Map<String, Value>,
}

fn non_empty(value: &str) -> Option<String> {
    let value = value.trim();
    (!value.is_empty()).then(|| value.to_string())
}

fn parse_audio_request(model_id: &str, params: &AudioTaskParams) -> Result<AudioRequest, String> {
    let model = model_id.trim();
    if model.is_empty() {
        return Err("This model has no model ID. Edit it in Manage models.".to_string());
    }

    let prompt = params.prompt.trim().to_string();
    let reference_audios = parse_list(&params.reference_audios);
    let reference_video = non_empty(&params.reference_video);
    let reference_image = non_empty(&params.reference_image);
    let separate_audio = non_empty(&params.separate_audio);
    let dub_video = non_empty(&params.dub_video);
    let target_language = non_empty(&params.target_language);
    let output_format = validate_output_format(&params.output_format)?;
    let sample_rate = parse_optional_rate(&params.sample_rate, "Sample rate")?;
    let speech_rate = parse_optional_i32(&params.speech_rate, "Speech rate")?;
    let loudness_rate = parse_optional_i32(&params.loudness_rate, "Loudness rate")?;
    let pitch_rate = parse_optional_i32(&params.pitch_rate, "Pitch rate")?;
    let include = parse_list(&params.include);
    let watermark = parse_optional_bool(&params.watermark, "Watermark")?;
    let extra = parse_extra(&params.extra_json)?;

    match params.mode {
        AudioMode::Generate => {
            if prompt.is_empty() {
                return Err(
                    "Generation needs a prompt describing the dialogue or sound.".to_string(),
                );
            }
            if separate_audio.is_some() || dub_video.is_some() || target_language.is_some() {
                return Err(
                    "Generation cannot be combined with separation or dubbing inputs.".to_string(),
                );
            }
            if reference_audios.len() > MAX_REFERENCE_AUDIOS {
                return Err(format!(
                    "At most {MAX_REFERENCE_AUDIOS} reference audio clips are supported."
                ));
            }
            if reference_image.is_some()
                && (!reference_audios.is_empty() || reference_video.is_some())
            {
                return Err(
                    "A reference image cannot be combined with reference audio or video."
                        .to_string(),
                );
            }
        }
        AudioMode::Separate => {
            if separate_audio.is_none() {
                return Err("Separation needs a source audio URL.".to_string());
            }
            if prompt.is_empty() {
                return Err("Separation needs a prompt describing the stems.".to_string());
            }
            if !reference_audios.is_empty()
                || reference_video.is_some()
                || reference_image.is_some()
                || dub_video.is_some()
                || target_language.is_some()
            {
                return Err(
                    "Separation only accepts one source audio and no other references.".to_string(),
                );
            }
            if speech_rate.is_some() || loudness_rate.is_some() || pitch_rate.is_some() {
                return Err(
                    "Separation does not support speech, loudness or pitch rate controls."
                        .to_string(),
                );
            }
            if !include.is_empty() {
                return Err("Separation does not support include artifacts.".to_string());
            }
        }
        AudioMode::Dub => {
            if dub_video.is_none() {
                return Err("Dubbing needs a source video URL.".to_string());
            }
            if target_language.is_none() {
                return Err("Dubbing needs a target language.".to_string());
            }
            if !prompt.is_empty()
                || !reference_audios.is_empty()
                || reference_video.is_some()
                || reference_image.is_some()
                || separate_audio.is_some()
            {
                return Err(
                    "Dubbing only accepts one source video and a target language.".to_string(),
                );
            }
            if speech_rate.is_some() || loudness_rate.is_some() || pitch_rate.is_some() {
                return Err(
                    "Dubbing does not support speech, loudness or pitch rate controls.".to_string(),
                );
            }
        }
    }

    Ok(AudioRequest {
        model: model.to_string(),
        mode: params.mode,
        prompt,
        reference_audios,
        reference_video,
        reference_image,
        separate_audio,
        dub_video,
        target_language,
        output_format,
        sample_rate,
        speech_rate,
        loudness_rate,
        pitch_rate,
        include,
        watermark,
        extra,
    })
}

fn audio_item(kind: &str, url: &str, role: &str) -> Value {
    let mut item = Map::new();
    item.insert("type".to_string(), json!(kind));
    item.insert("role".to_string(), json!(role));
    item.insert(kind.to_string(), json!({ "url": url }));
    Value::Object(item)
}

fn build_audio_config(request: &AudioRequest) -> Value {
    let mut config = Map::new();
    if let Some(sample_rate) = request.sample_rate {
        config.insert("sample_rate".to_string(), json!(sample_rate));
    }
    if request.mode == AudioMode::Generate {
        if let Some(speech_rate) = request.speech_rate {
            config.insert("speech_rate".to_string(), json!(speech_rate));
        }
        if let Some(loudness_rate) = request.loudness_rate {
            config.insert("loudness_rate".to_string(), json!(loudness_rate));
        }
        if let Some(pitch_rate) = request.pitch_rate {
            config.insert("pitch_rate".to_string(), json!(pitch_rate));
        }
    }
    Value::Object(config)
}

fn build_audio_body(request: &AudioRequest) -> Value {
    let mut body = request.extra.clone();
    for key in [
        "model",
        "content",
        "output_format",
        "audio_config",
        "dubbing_config",
        "include",
        "watermark",
    ] {
        body.remove(key);
    }

    body.insert("model".to_string(), json!(request.model));
    body.insert("output_format".to_string(), json!(request.output_format));

    match request.mode {
        AudioMode::Generate => {
            let mut content = vec![json!({ "type": "text", "text": request.prompt })];
            if let Some(image) = &request.reference_image {
                content.push(audio_item("image_url", image, "reference_image"));
            }
            for audio in &request.reference_audios {
                content.push(audio_item("audio_url", audio, "reference_audio"));
            }
            if let Some(video) = &request.reference_video {
                content.push(audio_item("video_url", video, "reference_video"));
            }
            body.insert("content".to_string(), Value::Array(content));
        }
        AudioMode::Separate => {
            let source = request.separate_audio.as_deref().unwrap_or_default();
            let content = vec![
                json!({ "type": "text", "text": request.prompt }),
                audio_item("audio_url", source, "separate_audio"),
            ];
            body.insert("content".to_string(), Value::Array(content));
        }
        AudioMode::Dub => {
            let source = request.dub_video.as_deref().unwrap_or_default();
            let content = vec![audio_item("video_url", source, "dubbing_video")];
            body.insert("content".to_string(), Value::Array(content));
            if let Some(language) = &request.target_language {
                body.insert(
                    "dubbing_config".to_string(),
                    json!({ "target_language": language }),
                );
            }
        }
    }

    let audio_config = build_audio_config(request);
    if audio_config
        .as_object()
        .map(|map| !map.is_empty())
        .unwrap_or(false)
    {
        body.insert("audio_config".to_string(), audio_config);
    }
    if request.mode != AudioMode::Separate && !request.include.is_empty() {
        body.insert("include".to_string(), json!(request.include));
    }
    if request.mode != AudioMode::Separate {
        if let Some(watermark) = request.watermark {
            body.insert("watermark".to_string(), json!(watermark));
        }
    }

    Value::Object(body)
}

// ============================================================================
// Response parsing and media persistence
// ============================================================================

fn string_field(object: &Map<String, Value>, keys: &[&str]) -> Option<String> {
    for key in keys {
        if let Some(value) = object.get(*key).and_then(Value::as_str) {
            let value = value.trim();
            if !value.is_empty() {
                return Some(value.to_string());
            }
        }
    }
    None
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct RawTrack {
    url: String,
    track_type: Option<String>,
    description: Option<String>,
}

fn push_track(
    found: &mut Vec<RawTrack>,
    url: &str,
    track_type: Option<String>,
    description: Option<String>,
) {
    let url = url.trim();
    if url.is_empty() || found.iter().any(|track| track.url == url) {
        return;
    }
    found.push(RawTrack {
        url: url.to_string(),
        track_type,
        description,
    });
}

fn collect_tracks(value: &Value, found: &mut Vec<RawTrack>) {
    match value {
        Value::String(text) => {
            let text = text.trim();
            if text.starts_with("http://") || text.starts_with("https://") {
                push_track(found, text, None, None);
            }
        }
        Value::Array(items) => {
            for item in items {
                collect_tracks(item, found);
            }
        }
        Value::Object(object) => {
            if let Some(url) = object.get("url").and_then(Value::as_str) {
                push_track(
                    found,
                    url,
                    string_field(object, &["type"]),
                    string_field(object, &["description"]),
                );
                return;
            }
            if let Some(nested) = object.get("audio_url") {
                let url = match nested {
                    Value::String(url) => Some(url.as_str()),
                    Value::Object(inner) => inner.get("url").and_then(Value::as_str),
                    _ => None,
                };
                if let Some(url) = url {
                    push_track(
                        found,
                        url,
                        string_field(object, &["type"]),
                        string_field(object, &["description"]),
                    );
                    return;
                }
            }
            for key in ["audios", "audio", "results", "data", "content"] {
                if let Some(child) = object.get(key) {
                    collect_tracks(child, found);
                }
            }
        }
        _ => {}
    }
}

fn extract_tracks(value: &Value) -> Vec<RawTrack> {
    let mut found = Vec::new();
    if let Some(object) = value.as_object() {
        for key in ["content", "audios", "audio", "data", "results"] {
            if let Some(child) = object.get(key) {
                collect_tracks(child, &mut found);
            }
        }
    }
    found
}

fn collect_text(value: &Value, texts: &mut Vec<String>) {
    match value {
        Value::String(text) => {
            let text = text.trim();
            if !text.is_empty() {
                texts.push(text.to_string());
            }
        }
        Value::Array(items) => {
            for item in items {
                collect_text(item, texts);
            }
        }
        Value::Object(object) => {
            if let Some(text) = object.get("text").and_then(Value::as_str) {
                let text = text.trim();
                if !text.is_empty() {
                    texts.push(text.to_string());
                }
                return;
            }
            if let Some(content) = object.get("content") {
                collect_text(content, texts);
            }
            if let Some(choices) = object.get("choices").and_then(Value::as_array) {
                for choice in choices {
                    if let Some(message) = choice.get("message") {
                        if let Some(content) = message.get("content") {
                            collect_text(content, texts);
                        }
                    }
                }
            }
        }
        _ => {}
    }
}

fn extract_response_text(value: &Value) -> Option<String> {
    let mut texts = Vec::new();
    if let Some(object) = value.as_object() {
        if let Some(content) = object.get("content") {
            collect_text(content, &mut texts);
        }
        if let Some(choices) = object.get("choices") {
            collect_text(choices, &mut texts);
        }
    }
    let joined = texts
        .into_iter()
        .filter(|text| !text.trim().is_empty())
        .collect::<Vec<_>>()
        .join("\n\n");
    let joined = joined.trim();
    (!joined.is_empty()).then(|| joined.to_string())
}

fn body_error(value: &Value) -> Option<String> {
    value.get("error").and_then(playground::value_message)
}

fn now_millis() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as i64)
        .unwrap_or_default()
}

fn sniff_audio_format(bytes: &[u8]) -> Option<(&'static str, &'static str)> {
    if bytes.len() >= 12 && &bytes[0..4] == b"RIFF" && &bytes[8..12] == b"WAVE" {
        return Some(("wav", "audio/wav"));
    }
    if bytes.len() >= 3 && &bytes[0..3] == b"ID3" {
        return Some(("mp3", "audio/mpeg"));
    }
    if bytes.len() >= 2 && bytes[0] == 0xFF && (bytes[1] & 0xE0) == 0xE0 {
        return Some(("mp3", "audio/mpeg"));
    }
    if bytes.len() >= 4 && &bytes[0..4] == b"OggS" {
        return Some(("ogg", "audio/ogg"));
    }
    None
}

fn format_for_mime(content_type: &str) -> Option<(&'static str, &'static str)> {
    let content_type = content_type.to_ascii_lowercase();
    if content_type.contains("wav") {
        Some(("wav", "audio/wav"))
    } else if content_type.contains("mpeg") || content_type.contains("mp3") {
        Some(("mp3", "audio/mpeg"))
    } else if content_type.contains("ogg") || content_type.contains("opus") {
        Some(("ogg", "audio/ogg"))
    } else if content_type.contains("pcm") || content_type.contains("raw") {
        Some(("pcm", "audio/pcm"))
    } else {
        None
    }
}

fn expected_audio_format(output_format: &str) -> (&'static str, &'static str) {
    match output_format {
        "mp3" => ("mp3", "audio/mpeg"),
        "pcm" => ("pcm", "audio/pcm"),
        "ogg_opus" | "ogg" => ("ogg", "audio/ogg"),
        _ => ("wav", "audio/wav"),
    }
}

async fn download_track(
    client: &reqwest::Client,
    url: &str,
    output_format: &str,
) -> Result<(Vec<u8>, String, &'static str), String> {
    let response = client
        .get(url)
        .timeout(DOWNLOAD_TIMEOUT)
        .send()
        .await
        .map_err(|error| format!("Failed to download the generated audio: {error}"))?;
    let status = response.status();
    if !status.is_success() {
        let body = response.text().await.unwrap_or_default();
        return Err(format_api_error(status, &body));
    }
    let header_type = response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default()
        .to_string();
    let bytes = response
        .bytes()
        .await
        .map_err(|error| format!("Failed to read the generated audio: {error}"))?
        .to_vec();
    if bytes.is_empty() {
        return Err("The audio URL returned an empty body.".to_string());
    }
    if bytes.len() > MAX_AUDIO_BYTES {
        return Err(format!(
            "The generated audio is larger than {} MB.",
            MAX_AUDIO_BYTES / 1024 / 1024
        ));
    }
    let (extension, mime_type) = sniff_audio_format(&bytes)
        .or_else(|| format_for_mime(&header_type))
        .unwrap_or_else(|| expected_audio_format(output_format));
    Ok((bytes, mime_type.to_string(), extension))
}

async fn persist_tracks(
    client: &reqwest::Client,
    task_id: &str,
    tracks: Vec<RawTrack>,
    output_format: &str,
) -> Result<Vec<AudioAsset>, String> {
    let home = crate::paths::get_home_dir()?;
    let dir = audio_media_dir_for_home(&home);
    fs::create_dir_all(&dir)
        .map_err(|error| format!("Failed to create audio media directory: {error}"))?;

    let mut assets = Vec::new();
    for (index, track) in tracks.into_iter().enumerate() {
        match download_track(client, &track.url, output_format).await {
            Ok((bytes, mime_type, extension)) => {
                let path = dir.join(format!("{task_id}-{index}.{extension}"));
                crate::storage::atomic_write(&path, &bytes)
                    .map_err(|error| format!("Failed to save the generated audio: {error}"))?;
                assets.push(AudioAsset {
                    local_path: Some(path.to_string_lossy().to_string()),
                    url: Some(track.url),
                    mime_type,
                    track_type: track.track_type,
                    description: track.description,
                });
            }
            Err(error) => {
                log::warn!("Audio: failed to cache generated audio: {error}");
                assets.push(AudioAsset {
                    local_path: None,
                    url: Some(track.url),
                    mime_type: String::new(),
                    track_type: track.track_type,
                    description: track.description,
                });
            }
        }
    }
    Ok(assets)
}

// ============================================================================
// Public protocol operation
// ============================================================================

/// Generates audio with Seed Audio 1.5 and stores the returned tracks locally.
pub async fn create_audio_task(
    model: &AudioModel,
    task_id: &str,
    params: &AudioTaskParams,
) -> Result<AudioTaskSnapshot, String> {
    validate_task_id(task_id)?;
    let request = parse_audio_request(&model.model_id, params)?;
    let body = build_audio_body(&request);

    let source = resolve_source(model).await?;
    let client = playground::build_client(GENERATION_TIMEOUT)?;
    let url = audio_generations_url(&source.base_url, source.channel_type.as_ref());
    let http_request =
        authorized(client.post(url).json(&body), &source.api_key).timeout(GENERATION_TIMEOUT);
    let value = send_json(http_request).await?;
    if let Some(error) = body_error(&value) {
        return Err(error);
    }

    let raw_tracks = extract_tracks(&value);
    if raw_tracks.is_empty() {
        return Err(format!(
            "The upstream returned no audio: {}",
            snippet(&value.to_string())
        ));
    }
    let tracks = persist_tracks(&client, task_id, raw_tracks, &request.output_format).await?;
    Ok(AudioTaskSnapshot {
        tracks,
        response_text: extract_response_text(&value),
        completed_at: now_millis(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_model(source: AudioSource) -> AudioModel {
        AudioModel {
            id: "am_1".to_string(),
            name: "Seed Audio".to_string(),
            model_id: "seed-audio-1-5".to_string(),
            source,
            protocol: AudioProtocol::SeedAudio,
            output_formats: AUDIO_FORMATS.iter().map(|item| item.to_string()).collect(),
            sample_rates: AUDIO_SAMPLE_RATES.to_vec(),
            target_languages: vec!["zh".to_string(), "en".to_string(), "ja".to_string()],
        }
    }

    fn base_params(mode: AudioMode) -> AudioTaskParams {
        AudioTaskParams {
            mode,
            prompt: String::new(),
            reference_audios: String::new(),
            reference_video: String::new(),
            reference_image: String::new(),
            separate_audio: String::new(),
            dub_video: String::new(),
            target_language: String::new(),
            output_format: String::new(),
            sample_rate: String::new(),
            speech_rate: String::new(),
            loudness_rate: String::new(),
            pitch_rate: String::new(),
            include: String::new(),
            watermark: String::new(),
            extra_json: String::new(),
        }
    }

    fn body_for(params: &AudioTaskParams) -> Value {
        let request = parse_audio_request("seed-audio-1-5", params).expect("valid audio request");
        build_audio_body(&request)
    }

    #[test]
    fn urls_normalize_roots_endpoints_and_new_api_prefixes() {
        assert_eq!(
            audio_generations_url("https://ark.cn-beijing.volces.com", None),
            "https://ark.cn-beijing.volces.com/api/v3/contents/generations"
        );
        assert_eq!(
            audio_generations_url("https://ark.example/api/v3/contents/generations", None),
            "https://ark.example/api/v3/contents/generations"
        );
        assert_eq!(
            audio_generations_url("https://gateway.example", Some(&ChannelType::NewApi)),
            "https://gateway.example/doubao/api/v3/contents/generations"
        );
        assert_eq!(
            audio_generations_url("https://gateway.example/doubao", Some(&ChannelType::NewApi)),
            "https://gateway.example/doubao/api/v3/contents/generations"
        );
    }

    #[test]
    fn generates_a_text_request_with_default_wav() {
        let mut params = base_params(AudioMode::Generate);
        params.prompt = "用温柔的女声朗读：今天的海面很平静。".to_string();
        let body = body_for(&params);
        assert_eq!(body["model"], "seed-audio-1-5");
        assert_eq!(body["output_format"], "wav");
        assert_eq!(body["content"][0]["type"], "text");
        assert!(body.get("audio_config").is_none());
        assert!(body.get("dubbing_config").is_none());
    }

    #[test]
    fn builds_reference_content_and_audio_controls() {
        let mut params = base_params(AudioMode::Generate);
        params.prompt = "复现视频台词和节奏".to_string();
        params.reference_audios = "https://example.com/voice.wav\nspeaker://voice_1".to_string();
        params.reference_video = "https://example.com/clip.mp4".to_string();
        params.output_format = "mp3".to_string();
        params.sample_rate = "24000".to_string();
        params.speech_rate = "10".to_string();
        params.loudness_rate = "-5".to_string();
        params.pitch_rate = "0".to_string();
        params.include = "subtitles.srt".to_string();
        params.watermark = "false".to_string();

        let body = body_for(&params);
        let content = body["content"].as_array().expect("content array");
        assert_eq!(content.len(), 4);
        assert_eq!(content[0]["type"], "text");
        assert_eq!(content[1]["type"], "audio_url");
        assert_eq!(content[1]["role"], "reference_audio");
        assert_eq!(
            content[1]["audio_url"]["url"],
            "https://example.com/voice.wav"
        );
        assert_eq!(content[2]["audio_url"]["url"], "speaker://voice_1");
        assert_eq!(content[3]["type"], "video_url");
        assert_eq!(content[3]["role"], "reference_video");
        assert_eq!(body["output_format"], "mp3");
        assert_eq!(body["audio_config"]["sample_rate"], 24000);
        assert_eq!(body["audio_config"]["speech_rate"], 10);
        assert_eq!(body["audio_config"]["loudness_rate"], -5);
        assert_eq!(body["audio_config"]["pitch_rate"], 0);
        assert_eq!(body["include"], json!(["subtitles.srt"]));
        assert_eq!(body["watermark"], false);
    }

    #[test]
    fn builds_image_reference_and_rejects_conflicts() {
        let mut params = base_params(AudioMode::Generate);
        params.prompt = "配乐".to_string();
        params.reference_image = "https://example.com/stage.png".to_string();
        let body = body_for(&params);
        assert_eq!(body["content"][1]["type"], "image_url");
        assert_eq!(body["content"][1]["role"], "reference_image");

        params.reference_audios = "https://example.com/voice.wav".to_string();
        let error = parse_audio_request("seed-audio-1-5", &params).expect_err("conflict");
        assert!(error.contains("reference image"));

        let mut too_many = base_params(AudioMode::Generate);
        too_many.prompt = "hello".to_string();
        too_many.reference_audios = (0..7)
            .map(|index| format!("https://example.com/{index}.wav"))
            .collect::<Vec<_>>()
            .join("\n");
        let error =
            parse_audio_request("seed-audio-1-5", &too_many).expect_err("too many references");
        assert!(error.contains("At most 6"));
    }

    #[test]
    fn builds_separation_and_dubbing_requests() {
        let mut separate = base_params(AudioMode::Separate);
        separate.prompt = "按人声、音效、背景音乐分轨".to_string();
        separate.separate_audio = "https://example.com/mix.wav".to_string();
        separate.sample_rate = "44100".to_string();
        let body = body_for(&separate);
        assert_eq!(body["content"][0]["type"], "text");
        assert_eq!(body["content"][1]["role"], "separate_audio");
        assert_eq!(body["audio_config"]["sample_rate"], 44100);
        assert!(body.get("include").is_none());
        assert!(body.get("watermark").is_none());

        separate.include = "subtitles.srt".to_string();
        let error = parse_audio_request("seed-audio-1-5", &separate).expect_err("include");
        assert!(error.contains("include"));

        let mut dub = base_params(AudioMode::Dub);
        dub.dub_video = "https://example.com/source.mp4".to_string();
        dub.target_language = "ja".to_string();
        dub.include = "subtitles.srt".to_string();
        dub.sample_rate = "16000".to_string();
        let body = body_for(&dub);
        assert_eq!(body["content"].as_array().expect("content").len(), 1);
        assert_eq!(body["content"][0]["type"], "video_url");
        assert_eq!(body["content"][0]["role"], "dubbing_video");
        assert_eq!(body["dubbing_config"]["target_language"], "ja");
        assert_eq!(body["audio_config"]["sample_rate"], 16000);
        assert_eq!(body["include"], json!(["subtitles.srt"]));

        dub.speech_rate = "5".to_string();
        let error = parse_audio_request("seed-audio-1-5", &dub).expect_err("rate");
        assert!(error.contains("Dubbing"));
    }

    #[test]
    fn validates_format_sample_rate_and_watermark() {
        let mut params = base_params(AudioMode::Generate);
        params.prompt = "hello".to_string();
        params.output_format = "flac".to_string();
        assert!(parse_audio_request("seed-audio-1-5", &params)
            .expect_err("format")
            .contains("Output format"));

        params.output_format = "wav".to_string();
        params.sample_rate = "12345".to_string();
        assert!(parse_audio_request("seed-audio-1-5", &params)
            .expect_err("rate")
            .contains("Sample rate"));

        params.sample_rate = String::new();
        params.watermark = "maybe".to_string();
        assert!(parse_audio_request("seed-audio-1-5", &params)
            .expect_err("watermark")
            .contains("Watermark"));
    }

    #[test]
    fn merges_advanced_json_but_form_fields_win() {
        let mut params = base_params(AudioMode::Generate);
        params.prompt = "hello".to_string();
        params.extra_json = r#"{"seed":42,"model":"ignored","output_format":"mp3"}"#.to_string();
        let body = body_for(&params);
        assert_eq!(body["seed"], 42);
        assert_eq!(body["model"], "seed-audio-1-5");
        assert_eq!(body["output_format"], "wav");
    }

    #[test]
    fn extracts_tracks_and_text_from_nested_responses() {
        let payload = json!({
            "id": "cgt-audio",
            "content": [
                { "type": "text", "text": "done" },
                { "type": "audio_url", "audio_url": { "url": "https://cdn.example/a.wav" } }
            ],
            "data": {
                "audios": [
                    {
                        "url": "https://cdn.example/a.wav",
                        "type": "vocals",
                        "description": "lead"
                    },
                    {
                        "audio_url": { "url": "https://cdn.example/b.wav" },
                        "type": "music"
                    }
                ]
            }
        });
        let tracks = extract_tracks(&payload);
        assert_eq!(tracks.len(), 2);
        assert_eq!(tracks[0].url, "https://cdn.example/a.wav");
        assert_eq!(tracks[0].track_type.as_deref(), Some("audio_url"));
        assert_eq!(tracks[1].url, "https://cdn.example/b.wav");
        assert_eq!(tracks[1].track_type.as_deref(), Some("music"));
        assert_eq!(extract_response_text(&payload).as_deref(), Some("done"));
    }

    #[test]
    fn persistence_round_trips_and_keeps_api_keys_out_of_files() {
        let dir = tempfile::TempDir::new().expect("temp home");
        let home = dir.path();
        let model = sample_model(AudioSource::Custom {
            base_url: "https://ark.example".to_string(),
            api_key: "sk-secret".to_string(),
        });

        save_audio_models_for_home(home, std::slice::from_ref(&model)).expect("save models");
        let raw = fs::read_to_string(audio_models_path_for_home(home)).expect("models file");
        assert!(!raw.contains("sk-secret"));

        let loaded = load_audio_models_for_home(home).expect("load models");
        assert_eq!(loaded.len(), 1);
        match &loaded[0].source {
            AudioSource::Custom { api_key, .. } => assert_eq!(api_key, "sk-secret"),
            other => panic!("unexpected source: {other:?}"),
        }

        let mut params = base_params(AudioMode::Generate);
        params.prompt = "hello".to_string();
        let task = AudioTaskRecord {
            id: "aud_1".to_string(),
            model_id: model.id.clone(),
            model_name: model.name.clone(),
            model: model.clone(),
            params,
            status: AudioTaskStatus::Completed,
            tracks: vec![AudioAsset {
                local_path: Some("/tmp/a.wav".to_string()),
                url: Some("https://cdn.example/a.wav".to_string()),
                mime_type: "audio/wav".to_string(),
                track_type: None,
                description: None,
            }],
            response_text: None,
            created_at: 1,
            completed_at: Some(2),
            error: None,
        };
        save_audio_tasks_for_home(home, std::slice::from_ref(&task)).expect("save tasks");
        let raw = fs::read_to_string(audio_tasks_path_for_home(home)).expect("tasks file");
        assert!(!raw.contains("sk-secret"));
        let loaded = load_audio_tasks_for_home(home).expect("load tasks");
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].tracks[0].mime_type, "audio/wav");

        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(audio_secrets_path_for_home(home))
                .expect("secrets file")
                .permissions()
                .mode();
            assert_eq!(mode & 0o777, 0o600);
        }
    }

    #[test]
    fn loads_models_saved_without_optional_presets() {
        let dir = tempfile::TempDir::new().expect("temp home");
        let home = dir.path();
        let path = audio_models_path_for_home(home);
        fs::create_dir_all(path.parent().expect("models dir")).expect("models dir");
        fs::write(
            &path,
            r#"[{"id":"am_1","name":"Seed Audio","modelId":"seed-audio-1-5",
                "source":{"kind":"channel","channelId":"channel-1","tokenId":null},
                "protocol":"seed-audio"}]"#,
        )
        .expect("models file");

        let loaded = load_audio_models_for_home(home).expect("load");
        assert_eq!(loaded.len(), 1);
        assert!(loaded[0].output_formats.is_empty());
        assert!(loaded[0].sample_rates.is_empty());
        assert!(loaded[0].target_languages.is_empty());
    }

    #[test]
    fn task_ids_are_confined_to_safe_characters() {
        assert!(validate_task_id("aud_abc-123.wav").is_ok());
        assert!(validate_task_id("../etc/passwd").is_err());
        assert!(validate_task_id("").is_err());
    }
}
