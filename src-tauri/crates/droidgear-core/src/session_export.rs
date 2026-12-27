//! Unified session Markdown export engine across all 8 coding agents.
//!
//! Shared by Tauri commands (GUI batch export) and `droidgear-tui` (interactive
//! single-session and multi-session batch export).

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use chrono::{DateTime, Local, TimeZone, Utc};
use serde::{Deserialize, Serialize};
use specta::Type;

use crate::{
    antigravity_sessions::{self, AntigravitySessionDetail},
    codex_sessions::{self, CodexSessionDetail},
    dsh_sessions::{self, DshSessionDetail},
    hermes_sessions::{self, HermesSessionDetail},
    minimax_sessions::{self, MinimaxSessionDetail},
    omp_sessions::{self, OmpSessionDetail},
    pi_sessions::{self, PiSessionDetail},
    sessions::{self, ContentBlock, SessionDetail, SessionUsageBreakdown, TokenUsage},
};

/// Coding agent client whose session is being exported.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Type)]
#[serde(rename_all = "kebab-case")]
pub enum SessionExportTool {
    Droid,
    Codex,
    Pi,
    Dsh,
    Omp,
    Hermes,
    Minimax,
    Antigravity,
}

impl SessionExportTool {
    pub fn display_name(self) -> &'static str {
        match self {
            Self::Droid => "Droid",
            Self::Codex => "Codex",
            Self::Pi => "Pi",
            Self::Dsh => "DSH",
            Self::Omp => "OMP",
            Self::Hermes => "Hermes",
            Self::Minimax => "MiniMax",
            Self::Antigravity => "Antigravity",
        }
    }

    pub fn slug(self) -> &'static str {
        match self {
            Self::Droid => "droid",
            Self::Codex => "codex",
            Self::Pi => "pi",
            Self::Dsh => "dsh",
            Self::Omp => "omp",
            Self::Hermes => "hermes",
            Self::Minimax => "minimax",
            Self::Antigravity => "antigravity",
        }
    }
}

/// Message ordering in exported Markdown.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
#[serde(rename_all = "lowercase")]
pub enum SessionExportSortOrder {
    #[default]
    Asc,
    Desc,
}

/// Normalized role category used for role filtering across clients.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Type)]
#[serde(rename_all = "lowercase")]
pub enum SessionExportRole {
    User,
    Assistant,
    Tool,
    System,
}

impl SessionExportRole {
    pub fn from_raw(raw: &str) -> Self {
        match raw.trim() {
            "user" => Self::User,
            "assistant" => Self::Assistant,
            "tool" | "toolResult" | "tool_result" => Self::Tool,
            _ => Self::System,
        }
    }

    pub fn label(self, raw_role: &str) -> &'static str {
        match self {
            Self::User => "User",
            Self::Assistant => "Assistant",
            Self::Tool => "Tool Result",
            Self::System => match raw_role.trim() {
                "error" => "Error",
                "checkpoint" => "Checkpoint",
                "subagent" => "Subagent",
                _ => "System",
            },
        }
    }
}

fn default_true() -> bool {
    true
}

/// Options controlling message filtering, selection, sorting, and rendered sections.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct SessionExportOptions {
    /// Explicit 0-based message indices selected by the user.
    /// When `None`, messages are chosen dynamically using the filter and recent-limit fields.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selected_indices: Option<Vec<u32>>,
    #[serde(default)]
    pub sort_order: SessionExportSortOrder,
    #[serde(default)]
    pub include_metadata: bool,
    #[serde(default)]
    pub include_thinking: bool,
    #[serde(default)]
    pub include_tools: bool,
    #[serde(default = "default_true")]
    pub include_timestamps: bool,
    #[serde(default = "default_true")]
    pub only_active: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub roles: Option<Vec<SessionExportRole>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keyword: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recent_turns: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recent_messages: Option<u32>,
}

impl Default for SessionExportOptions {
    fn default() -> Self {
        Self {
            selected_indices: None,
            sort_order: SessionExportSortOrder::Asc,
            include_metadata: false,
            include_thinking: false,
            include_tools: false,
            include_timestamps: true,
            only_active: true,
            roles: None,
            keyword: None,
            recent_turns: None,
            recent_messages: None,
        }
    }
}

/// One session reference in a batch export request.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct BatchSessionExportTarget {
    /// Session file/dir path (Droid, Codex, Pi, DSH, OMP, MiniMax) or session ID (Hermes, Antigravity).
    pub key: String,
    /// Required for Antigravity (`"cli"` or `"desktop"`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// Optional title override from the list summary (e.g. Codex renamed session title).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title_override: Option<String>,
}

/// Request payload for multi-session batch export to a directory.
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct BatchSessionExportRequest {
    pub tool: SessionExportTool,
    pub targets: Vec<BatchSessionExportTarget>,
    pub output_dir: String,
    pub options: SessionExportOptions,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct BatchSessionExportError {
    pub key: String,
    pub title: String,
    pub error: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct BatchSessionExportResult {
    pub output_dir: String,
    pub exported_count: u32,
    pub failed_count: u32,
    pub files: Vec<String>,
    pub errors: Vec<BatchSessionExportError>,
}

/// Normalized content block inside an exportable message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ExportableBlock {
    Text(String),
    Thinking(String),
    ToolCall {
        name: String,
        call_id: Option<String>,
        args: Option<String>,
        is_error: bool,
        truncated: bool,
    },
    ToolResult {
        text: String,
        exit_code: Option<i32>,
        is_error: bool,
        truncated: bool,
    },
    Image(String),
}

/// Normalized message across all 8 session formats.
#[derive(Debug, Clone)]
pub struct ExportableMessage {
    pub index: usize,
    pub turn_index: usize,
    pub id: String,
    pub role: SessionExportRole,
    pub raw_role: String,
    pub timestamp: String,
    pub model: Option<String>,
    pub tool_name: Option<String>,
    pub exit_code: Option<i32>,
    pub is_error: bool,
    pub is_active: bool,
    pub blocks: Vec<ExportableBlock>,
}

impl ExportableMessage {
    /// Whether this message has at least one visible block given `include_thinking` and `include_tools`.
    pub fn has_visible_content(&self, include_thinking: bool, include_tools: bool) -> bool {
        if self.role == SessionExportRole::Tool && !include_tools {
            return false;
        }
        self.blocks.iter().any(|block| match block {
            ExportableBlock::Text(t) => !t.trim().is_empty(),
            ExportableBlock::Thinking(t) => include_thinking && !t.trim().is_empty(),
            ExportableBlock::ToolCall { .. } | ExportableBlock::ToolResult { .. } => include_tools,
            ExportableBlock::Image(_) => true,
        })
    }

    pub fn has_thinking(&self) -> bool {
        self.blocks
            .iter()
            .any(|b| matches!(b, ExportableBlock::Thinking(t) if !t.trim().is_empty()))
    }

    pub fn has_tools(&self) -> bool {
        self.role == SessionExportRole::Tool
            || self.blocks.iter().any(|b| {
                matches!(
                    b,
                    ExportableBlock::ToolCall { .. } | ExportableBlock::ToolResult { .. }
                )
            })
    }

    /// Single-line compact preview suitable for interactive checklists.
    pub fn preview_line(&self, max_chars: usize) -> String {
        let mut snippet = String::new();
        for block in &self.blocks {
            let candidate = match block {
                ExportableBlock::Text(t) => t.trim(),
                ExportableBlock::ToolCall { name, args, .. } => {
                    if let Some(args) = args.as_deref().filter(|s| !s.trim().is_empty()) {
                        snippet = format!("[tool: {name}] {}", args.trim());
                        break;
                    }
                    snippet = format!("[tool: {name}]");
                    break;
                }
                ExportableBlock::ToolResult { text, .. } => text.trim(),
                ExportableBlock::Thinking(t) => {
                    if snippet.is_empty() {
                        snippet = format!("[thinking] {}", t.trim());
                    }
                    continue;
                }
                ExportableBlock::Image(label) => label.trim(),
            };
            if !candidate.is_empty() {
                snippet = candidate.to_string();
                break;
            }
        }
        let collapsed = snippet.split_whitespace().collect::<Vec<_>>().join(" ");
        truncate_chars(&collapsed, max_chars)
    }

    fn matches_keyword(
        &self,
        needle_lower: &str,
        include_thinking: bool,
        include_tools: bool,
    ) -> bool {
        if let Some(model) = self.model.as_deref() {
            if model.to_lowercase().contains(needle_lower) {
                return true;
            }
        }
        if include_tools {
            if let Some(tool) = self.tool_name.as_deref() {
                if tool.to_lowercase().contains(needle_lower) {
                    return true;
                }
            }
        }
        for block in &self.blocks {
            match block {
                ExportableBlock::Text(t) | ExportableBlock::Image(t)
                    if t.to_lowercase().contains(needle_lower) =>
                {
                    return true;
                }
                ExportableBlock::Thinking(t)
                    if include_thinking && t.to_lowercase().contains(needle_lower) =>
                {
                    return true;
                }
                ExportableBlock::ToolCall {
                    name,
                    call_id,
                    args,
                    ..
                } if include_tools
                    && (name.to_lowercase().contains(needle_lower)
                        || call_id
                            .as_deref()
                            .is_some_and(|id| id.to_lowercase().contains(needle_lower))
                        || args
                            .as_deref()
                            .is_some_and(|a| a.to_lowercase().contains(needle_lower))) =>
                {
                    return true;
                }
                ExportableBlock::ToolResult { text, .. }
                    if include_tools && text.to_lowercase().contains(needle_lower) =>
                {
                    return true;
                }
                _ => {}
            }
        }
        false
    }

    /// Checks whether this message passes active/role/content/keyword filters.
    pub fn matches_filter(&self, options: &SessionExportOptions) -> bool {
        if options.only_active && !self.is_active {
            return false;
        }
        if !self.has_visible_content(options.include_thinking, options.include_tools) {
            return false;
        }
        if let Some(roles) = options.roles.as_ref().filter(|r| !r.is_empty()) {
            if !roles.contains(&self.role) {
                return false;
            }
        }
        if let Some(kw) = options
            .keyword
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            let needle = kw.to_lowercase();
            if !self.matches_keyword(&needle, options.include_thinking, options.include_tools) {
                return false;
            }
        }
        true
    }
}

/// Normalized session across all 8 coding agents.
#[derive(Debug, Clone)]
pub struct ExportableSession {
    pub tool: SessionExportTool,
    pub id: String,
    pub title: String,
    pub project: String,
    pub model: String,
    pub model_provider: String,
    pub source: String,
    pub modified_at: f64,
    pub token_usage: TokenUsage,
    pub inclusive_token_usage: Option<TokenUsage>,
    pub cost: Option<f64>,
    pub usage_breakdown: Vec<SessionUsageBreakdown>,
    pub messages: Vec<ExportableMessage>,
    pub total_turns: usize,
}

impl ExportableSession {
    /// Returns 0-based indices of all messages matching `options` filters (before recent-N slicing).
    pub fn filtered_indices(&self, options: &SessionExportOptions) -> Vec<usize> {
        self.messages
            .iter()
            .filter(|m| m.matches_filter(options))
            .map(|m| m.index)
            .collect()
    }

    /// Returns 0-based indices of messages belonging to the last `turn_count` turns,
    /// evaluated against messages that pass `options` filters.
    pub fn indices_for_recent_turns(
        &self,
        turn_count: usize,
        options: &SessionExportOptions,
    ) -> Vec<usize> {
        if turn_count == 0 {
            return Vec::new();
        }
        let filtered = self.filtered_indices(options);
        if filtered.is_empty() {
            return Vec::new();
        }
        // Collect distinct turn indices in chronological order among the filtered messages
        // (or across the whole session so "last 3 turns" always refers to the latest 3 turns
        // of the session). Using the session's total_turns threshold keeps turn semantics stable!
        let min_turn = self.total_turns.saturating_sub(turn_count) + 1;
        filtered
            .into_iter()
            .filter(|&idx| self.messages[idx].turn_index >= min_turn)
            .collect()
    }

    /// Returns 0-based indices of the latest `message_count` messages matching `options` filters.
    pub fn indices_for_recent_messages(
        &self,
        message_count: usize,
        options: &SessionExportOptions,
    ) -> Vec<usize> {
        if message_count == 0 {
            return Vec::new();
        }
        let filtered = self.filtered_indices(options);
        let skip = filtered.len().saturating_sub(message_count);
        filtered.into_iter().skip(skip).collect()
    }

    /// Resolves the final ordered sequence of messages to render into Markdown.
    pub fn resolve_export_messages<'a>(
        &'a self,
        options: &SessionExportOptions,
    ) -> Vec<&'a ExportableMessage> {
        let mut chosen: Vec<&'a ExportableMessage> = if let Some(ref explicit) =
            options.selected_indices
        {
            let selected_set: HashSet<usize> = explicit.iter().map(|&i| i as usize).collect();
            self.messages
                .iter()
                .filter(|m| {
                    selected_set.contains(&m.index)
                        && m.has_visible_content(options.include_thinking, options.include_tools)
                })
                .collect()
        } else {
            let mut indices = self.filtered_indices(options);
            if let Some(turns) = options.recent_turns.filter(|&n| n > 0) {
                let min_turn = self.total_turns.saturating_sub(turns as usize) + 1;
                indices.retain(|&idx| self.messages[idx].turn_index >= min_turn);
            }
            if let Some(msgs) = options.recent_messages.filter(|&n| n > 0) {
                let skip = indices.len().saturating_sub(msgs as usize);
                indices = indices.into_iter().skip(skip).collect();
            }
            indices.into_iter().map(|idx| &self.messages[idx]).collect()
        };

        if options.sort_order == SessionExportSortOrder::Desc {
            chosen.reverse();
        }
        chosen
    }
}

fn assign_turns(messages: &mut [ExportableMessage]) -> usize {
    if messages.is_empty() {
        return 0;
    }
    let has_any_user = messages.iter().any(|m| m.role == SessionExportRole::User);
    if !has_any_user {
        for (i, msg) in messages.iter_mut().enumerate() {
            msg.turn_index = i + 1;
        }
        return messages.len();
    }

    let mut current_turn = 1usize;
    let mut seen_first_user = false;
    for msg in messages.iter_mut() {
        if msg.role == SessionExportRole::User {
            if seen_first_user {
                current_turn += 1;
            } else {
                seen_first_user = true;
            }
        }
        msg.turn_index = current_turn;
    }
    current_turn
}

fn convert_shared_blocks(
    raw_role: &str,
    content: &[ContentBlock],
    exit_code: Option<i32>,
) -> Vec<ExportableBlock> {
    let norm_role = SessionExportRole::from_raw(raw_role);
    let mut out = Vec::with_capacity(content.len());
    for block in content {
        match block.content_type.as_str() {
            "thinking" => {
                if let Some(thinking) = block.thinking.as_deref().filter(|s| !s.trim().is_empty()) {
                    out.push(ExportableBlock::Thinking(thinking.to_string()));
                }
            }
            "toolCall" | "tool_use" => {
                if let Some(text) = block.text.as_deref().filter(|s| !s.trim().is_empty()) {
                    out.push(ExportableBlock::ToolCall {
                        name: text.to_string(),
                        call_id: None,
                        args: None,
                        is_error: false,
                        truncated: false,
                    });
                }
            }
            "tool_result" => {
                if let Some(text) = block.text.as_deref() {
                    out.push(ExportableBlock::ToolResult {
                        text: text.to_string(),
                        exit_code,
                        is_error: exit_code.is_some_and(|c| c != 0),
                        truncated: false,
                    });
                }
            }
            "image" => {
                let label = block
                    .text
                    .as_deref()
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or("[Image]");
                out.push(ExportableBlock::Image(label.to_string()));
            }
            _ => {
                if let Some(text) = block.text.as_deref().filter(|s| !s.is_empty()) {
                    if norm_role == SessionExportRole::Tool {
                        out.push(ExportableBlock::ToolResult {
                            text: text.to_string(),
                            exit_code,
                            is_error: exit_code.is_some_and(|c| c != 0),
                            truncated: false,
                        });
                    } else {
                        out.push(ExportableBlock::Text(text.to_string()));
                    }
                }
            }
        }
    }
    out
}

impl From<&SessionDetail> for ExportableSession {
    fn from(detail: &SessionDetail) -> Self {
        let mut messages: Vec<ExportableMessage> = detail
            .messages
            .iter()
            .enumerate()
            .map(|(index, m)| ExportableMessage {
                index,
                turn_index: 1,
                id: m.id.clone(),
                role: SessionExportRole::from_raw(&m.role),
                raw_role: m.role.clone(),
                timestamp: m.timestamp.clone(),
                model: None,
                tool_name: None,
                exit_code: None,
                is_error: false,
                is_active: true,
                blocks: convert_shared_blocks(&m.role, &m.content, None),
            })
            .collect();
        let total_turns = assign_turns(&mut messages);
        let project = if !detail.cwd.is_empty() {
            detail.cwd.clone()
        } else {
            detail.project.clone()
        };
        Self {
            tool: SessionExportTool::Droid,
            id: detail.id.clone(),
            title: detail.title.clone(),
            project,
            model: detail.model.clone(),
            model_provider: String::new(),
            source: String::new(),
            modified_at: detail.modified_at,
            token_usage: detail.token_usage.clone(),
            inclusive_token_usage: detail.inclusive_token_usage.clone(),
            cost: None,
            usage_breakdown: Vec::new(),
            messages,
            total_turns,
        }
    }
}

impl From<&CodexSessionDetail> for ExportableSession {
    fn from(detail: &CodexSessionDetail) -> Self {
        let mut messages: Vec<ExportableMessage> = detail
            .messages
            .iter()
            .enumerate()
            .map(|(index, m)| {
                let mut blocks = Vec::with_capacity(m.content.len());
                for b in &m.content {
                    if b.content_type == "thinking" {
                        if let Some(t) = b.thinking.as_deref().filter(|s| !s.trim().is_empty()) {
                            blocks.push(ExportableBlock::Thinking(t.to_string()));
                        }
                    } else if let Some(t) = b.text.as_deref().filter(|s| !s.is_empty()) {
                        blocks.push(ExportableBlock::Text(t.to_string()));
                    }
                }
                ExportableMessage {
                    index,
                    turn_index: 1,
                    id: m.id.clone(),
                    role: SessionExportRole::from_raw(&m.role),
                    raw_role: m.role.clone(),
                    timestamp: m.timestamp.clone(),
                    model: None,
                    tool_name: None,
                    exit_code: None,
                    is_error: false,
                    is_active: true,
                    blocks,
                }
            })
            .collect();
        let total_turns = assign_turns(&mut messages);
        Self {
            tool: SessionExportTool::Codex,
            id: detail.id.clone(),
            title: detail.title.clone(),
            project: detail.cwd.clone(),
            model: detail.model.clone(),
            model_provider: detail.model_provider.clone(),
            source: String::new(),
            modified_at: detail.modified_at,
            token_usage: detail.token_usage.to_token_usage(),
            inclusive_token_usage: None,
            cost: None,
            usage_breakdown: Vec::new(),
            messages,
            total_turns,
        }
    }
}

impl From<&PiSessionDetail> for ExportableSession {
    fn from(detail: &PiSessionDetail) -> Self {
        let mut messages: Vec<ExportableMessage> = detail
            .messages
            .iter()
            .enumerate()
            .map(|(index, m)| ExportableMessage {
                index,
                turn_index: 1,
                id: m.id.clone(),
                role: SessionExportRole::from_raw(&m.role),
                raw_role: m.role.clone(),
                timestamp: m.timestamp.clone(),
                model: None,
                tool_name: None,
                exit_code: None,
                is_error: false,
                is_active: m.is_active_branch,
                blocks: convert_shared_blocks(&m.role, &m.content, None),
            })
            .collect();
        let total_turns = assign_turns(&mut messages);
        let summary = &detail.summary;
        Self {
            tool: SessionExportTool::Pi,
            id: summary.id.clone(),
            title: summary.title.clone(),
            project: summary.project.clone(),
            model: summary.model.clone(),
            model_provider: summary.model_provider.clone(),
            source: String::new(),
            modified_at: summary.modified_at,
            token_usage: summary.token_usage.to_token_usage(),
            inclusive_token_usage: None,
            cost: (summary.token_usage.cost > 0.0).then_some(summary.token_usage.cost),
            usage_breakdown: Vec::new(),
            messages,
            total_turns,
        }
    }
}

impl From<&DshSessionDetail> for ExportableSession {
    fn from(detail: &DshSessionDetail) -> Self {
        let mut messages: Vec<ExportableMessage> = detail
            .messages
            .iter()
            .enumerate()
            .map(|(index, m)| ExportableMessage {
                index,
                turn_index: 1,
                id: m.id.clone(),
                role: SessionExportRole::from_raw(&m.role),
                raw_role: m.role.clone(),
                timestamp: m.timestamp.clone(),
                model: None,
                tool_name: None,
                exit_code: None,
                is_error: false,
                is_active: true,
                blocks: convert_shared_blocks(&m.role, &m.content, None),
            })
            .collect();
        let total_turns = assign_turns(&mut messages);
        let summary = &detail.summary;
        Self {
            tool: SessionExportTool::Dsh,
            id: summary.id.clone(),
            title: summary.title.clone(),
            project: summary.project.clone(),
            model: summary.model.clone(),
            model_provider: summary.model_provider.clone(),
            source: String::new(),
            modified_at: summary.modified_at,
            token_usage: summary.token_usage.to_token_usage(),
            inclusive_token_usage: None,
            cost: None,
            usage_breakdown: Vec::new(),
            messages,
            total_turns,
        }
    }
}

impl From<&OmpSessionDetail> for ExportableSession {
    fn from(detail: &OmpSessionDetail) -> Self {
        let mut messages: Vec<ExportableMessage> = detail
            .messages
            .iter()
            .enumerate()
            .map(|(index, m)| ExportableMessage {
                index,
                turn_index: 1,
                id: m.id.clone(),
                role: SessionExportRole::from_raw(&m.role),
                raw_role: m.role.clone(),
                timestamp: m.timestamp.clone(),
                model: None,
                tool_name: None,
                exit_code: None,
                is_error: false,
                is_active: m.is_active_branch,
                blocks: convert_shared_blocks(&m.role, &m.content, None),
            })
            .collect();
        let total_turns = assign_turns(&mut messages);
        let summary = &detail.summary;
        Self {
            tool: SessionExportTool::Omp,
            id: summary.id.clone(),
            title: summary.title.clone(),
            project: summary.project.clone(),
            model: summary.model.clone(),
            model_provider: summary.model_provider.clone(),
            source: String::new(),
            modified_at: summary.modified_at,
            token_usage: summary.token_usage.to_token_usage(),
            inclusive_token_usage: None,
            cost: (summary.token_usage.cost > 0.0).then_some(summary.token_usage.cost),
            usage_breakdown: detail.usage_breakdown.clone(),
            messages,
            total_turns,
        }
    }
}

impl From<&HermesSessionDetail> for ExportableSession {
    fn from(detail: &HermesSessionDetail) -> Self {
        let mut messages: Vec<ExportableMessage> = detail
            .messages
            .iter()
            .enumerate()
            .map(|(index, m)| ExportableMessage {
                index,
                turn_index: 1,
                id: m.id.clone(),
                role: SessionExportRole::from_raw(&m.role),
                raw_role: m.role.clone(),
                timestamp: m.timestamp.clone(),
                model: None,
                tool_name: m.tool_name.clone(),
                exit_code: None,
                is_error: false,
                is_active: m.is_active,
                blocks: convert_shared_blocks(&m.role, &m.content, None),
            })
            .collect();
        let total_turns = assign_turns(&mut messages);
        let summary = &detail.summary;
        Self {
            tool: SessionExportTool::Hermes,
            id: summary.id.clone(),
            title: summary.title.clone(),
            project: summary.project.clone(),
            model: summary.model.clone(),
            model_provider: summary.model_provider.clone(),
            source: summary.source.clone(),
            modified_at: summary.modified_at,
            token_usage: summary.token_usage.to_token_usage(),
            inclusive_token_usage: None,
            cost: (summary.token_usage.cost > 0.0).then_some(summary.token_usage.cost),
            usage_breakdown: detail.usage_breakdown.clone(),
            messages,
            total_turns,
        }
    }
}

impl From<&MinimaxSessionDetail> for ExportableSession {
    fn from(detail: &MinimaxSessionDetail) -> Self {
        let mut messages: Vec<ExportableMessage> = detail
            .messages
            .iter()
            .enumerate()
            .map(|(index, m)| {
                let role = SessionExportRole::from_raw(&m.role);
                let msg_error = m.is_error.unwrap_or(false);
                let mut blocks = Vec::with_capacity(m.content.len());
                for b in &m.content {
                    match b.content_type.as_str() {
                        "thinking" => {
                            if let Some(t) = b.thinking.as_deref().filter(|s| !s.trim().is_empty())
                            {
                                blocks.push(ExportableBlock::Thinking(t.to_string()));
                            }
                        }
                        "toolCall" => {
                            blocks.push(ExportableBlock::ToolCall {
                                name: b.tool_name.clone().unwrap_or_else(|| "tool".to_string()),
                                call_id: b.tool_call_id.clone(),
                                args: b.arguments_preview.clone(),
                                is_error: b.is_error.unwrap_or(false),
                                truncated: b.truncated,
                            });
                        }
                        _ => {
                            if let Some(t) = b.text.as_deref().filter(|s| !s.is_empty()) {
                                if role == SessionExportRole::Tool {
                                    blocks.push(ExportableBlock::ToolResult {
                                        text: t.to_string(),
                                        exit_code: None,
                                        is_error: b.is_error.unwrap_or(msg_error),
                                        truncated: b.truncated,
                                    });
                                } else {
                                    blocks.push(ExportableBlock::Text(t.to_string()));
                                }
                            }
                        }
                    }
                }
                ExportableMessage {
                    index,
                    turn_index: 1,
                    id: m.id.clone(),
                    role,
                    raw_role: m.role.clone(),
                    timestamp: m.timestamp.clone(),
                    model: None,
                    tool_name: m.tool_name.clone(),
                    exit_code: None,
                    is_error: msg_error,
                    is_active: true,
                    blocks,
                }
            })
            .collect();
        let total_turns = assign_turns(&mut messages);
        let summary = &detail.summary;
        Self {
            tool: SessionExportTool::Minimax,
            id: summary.id.clone(),
            title: summary.title.clone(),
            project: String::new(),
            model: summary.model.clone(),
            model_provider: String::new(),
            source: String::new(),
            modified_at: summary.modified_at,
            token_usage: summary.token_usage.clone(),
            inclusive_token_usage: None,
            cost: (summary.cost > 0.0).then_some(summary.cost),
            usage_breakdown: Vec::new(),
            messages,
            total_turns,
        }
    }
}

impl From<&AntigravitySessionDetail> for ExportableSession {
    fn from(detail: &AntigravitySessionDetail) -> Self {
        let mut messages: Vec<ExportableMessage> = detail
            .messages
            .iter()
            .enumerate()
            .map(|(index, m)| ExportableMessage {
                index,
                turn_index: 1,
                id: m.id.clone(),
                role: SessionExportRole::from_raw(&m.role),
                raw_role: m.role.clone(),
                timestamp: m.timestamp.clone(),
                model: m.model.clone(),
                tool_name: None,
                exit_code: m.exit_code,
                is_error: m.role == "error" || m.exit_code.is_some_and(|c| c != 0),
                is_active: true,
                blocks: convert_shared_blocks(&m.role, &m.content, m.exit_code),
            })
            .collect();
        let total_turns = assign_turns(&mut messages);
        let summary = &detail.summary;
        Self {
            tool: SessionExportTool::Antigravity,
            id: summary.id.clone(),
            title: summary.title.clone(),
            project: summary.project.clone(),
            model: summary.model.clone(),
            model_provider: String::new(),
            source: summary.source.clone(),
            modified_at: summary.modified_at,
            token_usage: summary.token_usage.clone(),
            inclusive_token_usage: None,
            cost: None,
            usage_breakdown: Vec::new(),
            messages,
            total_turns,
        }
    }
}

/// Loads a normalized [`ExportableSession`] using the real user home directory.
pub fn load_exportable_session(
    tool: SessionExportTool,
    key: &str,
    source: Option<&str>,
    title_override: Option<&str>,
) -> Result<ExportableSession, String> {
    let home = dirs::home_dir().ok_or_else(|| "Failed to get home directory".to_string())?;
    load_exportable_session_for_home(&home, tool, key, source, title_override)
}

/// Loads a normalized [`ExportableSession`] for a specific home directory.
pub fn load_exportable_session_for_home(
    home_dir: &Path,
    tool: SessionExportTool,
    key: &str,
    source: Option<&str>,
    title_override: Option<&str>,
) -> Result<ExportableSession, String> {
    let mut session = match tool {
        SessionExportTool::Droid => {
            let detail = sessions::get_session_detail_for_home(home_dir, key)?;
            ExportableSession::from(&detail)
        }
        SessionExportTool::Codex => {
            let detail = codex_sessions::get_codex_session_detail_for_home(home_dir, key)?;
            ExportableSession::from(&detail)
        }
        SessionExportTool::Pi => {
            let detail = pi_sessions::get_pi_session_detail_for_home(home_dir, key)?;
            ExportableSession::from(&detail)
        }
        SessionExportTool::Dsh => {
            let detail = dsh_sessions::get_dsh_session_detail_for_home(home_dir, key)?;
            ExportableSession::from(&detail)
        }
        SessionExportTool::Omp => {
            let detail = omp_sessions::get_omp_session_detail_for_home(home_dir, key)?;
            ExportableSession::from(&detail)
        }
        SessionExportTool::Hermes => {
            let detail = hermes_sessions::get_hermes_session_detail_for_home(home_dir, key)?;
            ExportableSession::from(&detail)
        }
        SessionExportTool::Minimax => {
            let detail = minimax_sessions::get_minimax_session_detail_for_home(home_dir, key)?;
            ExportableSession::from(&detail)
        }
        SessionExportTool::Antigravity => {
            let src = source.unwrap_or("cli");
            let detail =
                antigravity_sessions::get_antigravity_session_detail_for_home(home_dir, key, src)?;
            ExportableSession::from(&detail)
        }
    };

    if let Some(title) = title_override.map(str::trim).filter(|s| !s.is_empty()) {
        session.title = title.to_string();
    }
    Ok(session)
}

fn format_compact_tokens(tokens: f64) -> String {
    let value = if tokens.is_finite() && tokens > 0.0 {
        tokens
    } else {
        0.0
    };
    if value >= 1_000_000.0 {
        format!("{:.1}M", value / 1_000_000.0)
    } else if value >= 1_000.0 {
        format!("{:.1}K", value / 1_000.0)
    } else {
        format!("{value:.0}")
    }
}

fn format_cost(cost: f64) -> String {
    if cost >= 0.01 {
        format!("${cost:.2}")
    } else {
        format!("${cost:.4}")
    }
}

fn format_token_line(usage: &TokenUsage, cost: Option<f64>) -> Option<String> {
    if !usage.has_usage() && cost.filter(|c| c.is_finite() && *c > 0.0).is_none() {
        return None;
    }
    let total = format_compact_tokens(usage.total_tokens());
    let input = format_compact_tokens(usage.total_input_tokens());
    let output = format_compact_tokens(usage.output_tokens);
    let mut parts = vec![format!("{total} total (Input: {input}, Output: {output}")];
    if usage.thinking_tokens > 0.0 {
        parts[0].push_str(&format!(
            ", Thinking: {}",
            format_compact_tokens(usage.thinking_tokens)
        ));
    }
    parts[0].push(')');
    if let Some(hit) = usage.cache_hit_rate() {
        parts.push(format!("Cache Hit: {hit:.1}%"));
    }
    if let Some(c) = cost.filter(|c| c.is_finite() && *c > 0.0) {
        parts.push(format!("Cost: {}", format_cost(c)));
    }
    Some(parts.join(" · "))
}

fn format_epoch_ms(ms: f64) -> Option<String> {
    if !ms.is_finite() || ms <= 0.0 {
        return None;
    }
    let secs = (ms / 1000.0).floor() as i64;
    let nanos = (((ms % 1000.0).max(0.0)) as u32) * 1_000_000;
    let utc = Utc.timestamp_opt(secs, nanos).single()?;
    let local: DateTime<Local> = DateTime::from(utc);
    Some(local.format("%Y-%m-%d %H:%M:%S").to_string())
}

fn format_date_prefix(ms: f64) -> Option<String> {
    if !ms.is_finite() || ms <= 0.0 {
        return None;
    }
    let secs = (ms / 1000.0).floor() as i64;
    let utc = Utc.timestamp_opt(secs, 0).single()?;
    let local: DateTime<Local> = DateTime::from(utc);
    Some(local.format("%Y-%m-%d").to_string())
}

fn format_message_timestamp(ts: &str) -> String {
    let trimmed = ts.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if let Ok(parsed) = DateTime::parse_from_rfc3339(trimmed) {
        let local: DateTime<Local> = DateTime::from(parsed);
        return local.format("%Y-%m-%d %H:%M:%S").to_string();
    }
    trimmed.to_string()
}

/// Computes a safe Markdown code fence length so embedded triple-backticks never break fencing.
fn make_code_fence(content: &str) -> String {
    let mut max_run = 0usize;
    let mut current_run = 0usize;
    for ch in content.chars() {
        if ch == '`' {
            current_run += 1;
            if current_run > max_run {
                max_run = current_run;
            }
        } else {
            current_run = 0;
        }
    }
    "`".repeat(max_run.max(2) + 1)
}

fn push_fenced_block(out: &mut String, content: &str, lang: &str) {
    let fence = make_code_fence(content);
    out.push_str(&fence);
    out.push_str(lang);
    out.push('\n');
    out.push_str(content);
    if !content.ends_with('\n') {
        out.push('\n');
    }
    out.push_str(&fence);
    out.push('\n');
}

/// Renders an [`ExportableSession`] to GitHub-Flavored Markdown according to `options`.
pub fn render_session_markdown(
    session: &ExportableSession,
    options: &SessionExportOptions,
) -> String {
    let chosen = session.resolve_export_messages(options);
    let mut out = String::new();

    let title = if session.title.trim().is_empty() {
        "Untitled Session"
    } else {
        session.title.trim()
    };
    out.push_str("# ");
    out.push_str(title);
    out.push_str("\n\n");

    if options.include_metadata {
        out.push_str(&format!("- **Client**: {}\n", session.tool.display_name()));
        if !session.id.trim().is_empty() {
            out.push_str(&format!("- **Session ID**: `{}`\n", session.id.trim()));
        }
        if let Some(updated) = format_epoch_ms(session.modified_at) {
            out.push_str(&format!("- **Updated**: {updated}\n"));
        }
        if !session.project.trim().is_empty() {
            out.push_str(&format!("- **Project**: `{}`\n", session.project.trim()));
        }
        if !session.model.trim().is_empty() || !session.model_provider.trim().is_empty() {
            let model_str =
                if !session.model_provider.trim().is_empty() && !session.model.trim().is_empty() {
                    format!("{}/{}", session.model_provider.trim(), session.model.trim())
                } else if !session.model.trim().is_empty() {
                    session.model.trim().to_string()
                } else {
                    session.model_provider.trim().to_string()
                };
            out.push_str(&format!("- **Model**: `{model_str}`\n"));
        }
        if !session.source.trim().is_empty() {
            out.push_str(&format!("- **Source**: `{}`\n", session.source.trim()));
        }
        if let Some(token_line) = format_token_line(&session.token_usage, session.cost) {
            out.push_str(&format!("- **Tokens**: {token_line}\n"));
        }
        if let Some(ref inclusive) = session.inclusive_token_usage {
            if let Some(inc_line) = format_token_line(inclusive, None) {
                out.push_str(&format!("- **Incl. Subagents**: {inc_line}\n"));
            }
        }
        if SessionUsageBreakdown::is_informative(&session.usage_breakdown) {
            out.push_str("- **Usage Breakdown**:\n");
            for row in &session.usage_breakdown {
                let task = if row.label.is_empty() {
                    "conversation"
                } else {
                    row.label.as_str()
                };
                let model = if row.model_provider.is_empty() {
                    row.model.clone()
                } else {
                    format!("{}/{}", row.model_provider, row.model)
                };
                let calls = row
                    .call_count
                    .map(|c| format!(", {c} calls"))
                    .unwrap_or_default();
                let cost = if row.cost > 0.0 {
                    format!(", {}", format_cost(row.cost))
                } else {
                    String::new()
                };
                out.push_str(&format!(
                    "  - `{task}`: `{model}` ({} tokens{calls}{cost})\n",
                    format_compact_tokens(row.token_usage.total_tokens())
                ));
            }
        }
        let sort_label = match options.sort_order {
            SessionExportSortOrder::Asc => "Oldest → Newest",
            SessionExportSortOrder::Desc => "Newest → Oldest",
        };
        if chosen.len() != session.messages.len()
            || options.sort_order == SessionExportSortOrder::Desc
        {
            out.push_str(&format!(
                "- **Exported Messages**: {} / {} ({sort_label})\n",
                chosen.len(),
                session.messages.len()
            ));
        } else {
            out.push_str(&format!("- **Messages**: {}\n", chosen.len()));
        }
        out.push('\n');
    }

    for (pos, msg) in chosen.iter().enumerate() {
        if pos > 0 || options.include_metadata {
            out.push_str("---\n\n");
        }

        let role_label = msg.role.label(&msg.raw_role);
        let mut heading = format!("## #{} · {role_label}", msg.index + 1);
        if let Some(tool_name) = msg.tool_name.as_deref().filter(|s| !s.trim().is_empty()) {
            heading.push_str(&format!(" · `{}`", tool_name.trim()));
        }
        if let Some(model) = msg.model.as_deref().filter(|s| !s.trim().is_empty()) {
            heading.push_str(&format!(" · `{}`", model.trim()));
        }
        if !msg.is_active {
            heading.push_str(" *(inactive)*");
        }
        if options.include_timestamps {
            let formatted_ts = format_message_timestamp(&msg.timestamp);
            if !formatted_ts.is_empty() {
                heading.push_str(&format!(" ({formatted_ts})"));
            }
        }
        out.push_str(&heading);
        out.push_str("\n\n");

        let mut first_block = true;
        for block in &msg.blocks {
            match block {
                ExportableBlock::Thinking(thinking) => {
                    if !options.include_thinking || thinking.trim().is_empty() {
                        continue;
                    }
                    if !first_block {
                        out.push('\n');
                    }
                    first_block = false;
                    out.push_str("<details>\n<summary>Thinking</summary>\n\n");
                    out.push_str(thinking.trim_end());
                    out.push_str("\n\n</details>\n");
                }
                ExportableBlock::Text(text) => {
                    if text.trim().is_empty() {
                        continue;
                    }
                    if !first_block {
                        out.push('\n');
                    }
                    first_block = false;
                    out.push_str(text.trim_end());
                    out.push('\n');
                }
                ExportableBlock::ToolCall {
                    name,
                    call_id,
                    args,
                    is_error,
                    truncated,
                } => {
                    if !options.include_tools {
                        continue;
                    }
                    if !first_block {
                        out.push('\n');
                    }
                    first_block = false;
                    let mut meta = format!("**Tool Call**: `{}`", name.trim());
                    if let Some(id) = call_id.as_deref().filter(|s| !s.trim().is_empty()) {
                        meta.push_str(&format!(" (`{}`)", id.trim()));
                    }
                    if *is_error {
                        meta.push_str(" *(error)*");
                    }
                    if *truncated {
                        meta.push_str(" *(truncated)*");
                    }
                    out.push_str(&meta);
                    out.push('\n');
                    if let Some(args_text) = args.as_deref().filter(|s| !s.trim().is_empty()) {
                        out.push('\n');
                        push_fenced_block(&mut out, args_text.trim_end(), "json");
                    }
                }
                ExportableBlock::ToolResult {
                    text,
                    exit_code,
                    is_error,
                    truncated,
                } => {
                    if !options.include_tools {
                        continue;
                    }
                    if !first_block {
                        out.push('\n');
                    }
                    first_block = false;
                    let mut summary = String::from("Tool Output");
                    if let Some(code) = exit_code {
                        summary.push_str(&format!(" (exit {code})"));
                    } else if *is_error {
                        summary.push_str(" (error)");
                    }
                    if *truncated {
                        summary.push_str(" [truncated]");
                    }
                    out.push_str(&format!("<details>\n<summary>{summary}</summary>\n\n"));
                    if !text.trim().is_empty() {
                        push_fenced_block(&mut out, text.trim_end(), "text");
                    }
                    out.push_str("\n</details>\n");
                }
                ExportableBlock::Image(label) => {
                    if !first_block {
                        out.push('\n');
                    }
                    first_block = false;
                    out.push_str(&format!("*{}*\n", label.trim()));
                }
            }
        }
        out.push('\n');
    }

    out.trim_end().to_string() + "\n"
}

fn truncate_chars(input: &str, max_chars: usize) -> String {
    if input.chars().count() <= max_chars {
        return input.to_string();
    }
    let truncated: String = input.chars().take(max_chars.saturating_sub(1)).collect();
    format!("{truncated}…")
}

fn sanitize_filename_part(input: &str, max_chars: usize) -> String {
    let mut cleaned = String::new();
    let mut prev_dash = false;
    for ch in input.chars() {
        let invalid = matches!(
            ch,
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' | '\0'
        ) || ch.is_control();
        if invalid || ch.is_whitespace() {
            if !prev_dash && !cleaned.is_empty() {
                cleaned.push('-');
                prev_dash = true;
            }
        } else {
            cleaned.push(ch);
            prev_dash = false;
        }
        if cleaned.chars().count() >= max_chars {
            break;
        }
    }
    cleaned
        .trim_matches(|c: char| c == '-' || c == '.')
        .to_string()
}

/// Generates a filesystem-safe `.md` filename for a session.
pub fn suggest_session_filename(session: &ExportableSession) -> String {
    let date_prefix = format_date_prefix(session.modified_at);
    let title_part = sanitize_filename_part(&session.title, 48);
    let id_clean = sanitize_filename_part(&session.id, 12);
    let short_id: String = id_clean.chars().take(8).collect();

    let base = if !title_part.is_empty() {
        title_part
    } else {
        format!("{}-session", session.tool.slug())
    };

    let mut stem = String::new();
    if let Some(date) = date_prefix {
        stem.push_str(&date);
        stem.push('_');
    }
    stem.push_str(&base);
    if !short_id.is_empty() {
        stem.push('_');
        stem.push_str(&short_id);
    }
    format!("{stem}.md")
}

/// Expands a leading `~` or `~/` against `home_dir`.
pub fn expand_output_path(home_dir: &Path, raw_path: &str) -> PathBuf {
    let trimmed = raw_path.trim();
    if trimmed == "~" {
        return home_dir.to_path_buf();
    }
    if let Some(rest) = trimmed
        .strip_prefix("~/")
        .or_else(|| trimmed.strip_prefix("~\\"))
    {
        return home_dir.join(rest);
    }
    PathBuf::from(trimmed)
}

/// Exports multiple sessions into separate `.md` files inside `request.output_dir`.
pub fn batch_export_sessions(
    request: &BatchSessionExportRequest,
) -> Result<BatchSessionExportResult, String> {
    let home = dirs::home_dir().ok_or_else(|| "Failed to get home directory".to_string())?;
    batch_export_sessions_for_home(&home, request)
}

/// Exports multiple sessions into separate `.md` files inside `request.output_dir` for a specific `home_dir`.
pub fn batch_export_sessions_for_home(
    home_dir: &Path,
    request: &BatchSessionExportRequest,
) -> Result<BatchSessionExportResult, String> {
    if request.output_dir.trim().is_empty() {
        return Err("Output directory cannot be empty".to_string());
    }
    let out_dir = expand_output_path(home_dir, &request.output_dir);
    fs::create_dir_all(&out_dir).map_err(|e| {
        format!(
            "Failed to create output directory {}: {e}",
            out_dir.display()
        )
    })?;
    if !out_dir.is_dir() {
        return Err(format!("{} is not a directory", out_dir.display()));
    }

    let mut used_names: HashSet<String> = HashSet::new();
    let mut files = Vec::new();
    let mut errors = Vec::new();

    for target in &request.targets {
        let fallback_title = target
            .title_override
            .clone()
            .unwrap_or_else(|| target.key.clone());
        let session = match load_exportable_session_for_home(
            home_dir,
            request.tool,
            &target.key,
            target.source.as_deref(),
            target.title_override.as_deref(),
        ) {
            Ok(s) => s,
            Err(err) => {
                errors.push(BatchSessionExportError {
                    key: target.key.clone(),
                    title: fallback_title,
                    error: err,
                });
                continue;
            }
        };

        let markdown = render_session_markdown(&session, &request.options);
        let suggested = suggest_session_filename(&session);
        let stem = suggested.strip_suffix(".md").unwrap_or(&suggested);

        let mut candidate = suggested.clone();
        let mut suffix = 2u32;
        while used_names.contains(&candidate.to_lowercase()) {
            candidate = format!("{stem}_{suffix}.md");
            suffix += 1;
        }
        used_names.insert(candidate.to_lowercase());

        let dest = out_dir.join(&candidate);
        match fs::write(&dest, markdown.as_bytes()) {
            Ok(()) => files.push(dest.to_string_lossy().to_string()),
            Err(e) => errors.push(BatchSessionExportError {
                key: target.key.clone(),
                title: session.title.clone(),
                error: format!("Failed to write {}: {e}", dest.display()),
            }),
        }
    }

    let exported_count = files.len() as u32;
    let failed_count = errors.len() as u32;

    Ok(BatchSessionExportResult {
        output_dir: out_dir.to_string_lossy().to_string(),
        exported_count,
        failed_count,
        files,
        errors,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sessions::SessionMessage;

    fn sample_droid_detail() -> SessionDetail {
        SessionDetail {
            id: "abcd1234-5678-90ef".to_string(),
            title: "Fix export / markdown: bug?".to_string(),
            project: "-Users-demo-project".to_string(),
            model: "claude-sonnet-4-5".to_string(),
            cwd: "/Users/demo/project".to_string(),
            modified_at: 1_766_630_400_000.0,
            token_usage: TokenUsage {
                input_tokens: 1200.0,
                output_tokens: 800.0,
                cache_creation_tokens: 300.0,
                cache_read_tokens: 2700.0,
                thinking_tokens: 150.0,
            },
            inclusive_token_usage: None,
            messages: vec![
                SessionMessage {
                    id: "m1".to_string(),
                    role: "user".to_string(),
                    content: vec![ContentBlock {
                        content_type: "text".to_string(),
                        text: Some("First question about auth".to_string()),
                        thinking: None,
                    }],
                    timestamp: "2026-12-25T02:00:00Z".to_string(),
                },
                SessionMessage {
                    id: "m2".to_string(),
                    role: "assistant".to_string(),
                    content: vec![
                        ContentBlock {
                            content_type: "thinking".to_string(),
                            text: None,
                            thinking: Some("Checking auth flow".to_string()),
                        },
                        ContentBlock {
                            content_type: "text".to_string(),
                            text: Some("Here is the auth answer.".to_string()),
                            thinking: None,
                        },
                    ],
                    timestamp: "2026-12-25T02:00:05Z".to_string(),
                },
                SessionMessage {
                    id: "m3".to_string(),
                    role: "user".to_string(),
                    content: vec![ContentBlock {
                        content_type: "text".to_string(),
                        text: Some("Second question about export".to_string()),
                        thinking: None,
                    }],
                    timestamp: "2026-12-25T02:01:00Z".to_string(),
                },
                SessionMessage {
                    id: "m4".to_string(),
                    role: "assistant".to_string(),
                    content: vec![ContentBlock {
                        content_type: "text".to_string(),
                        text: Some("Export supports markdown ```code``` blocks.".to_string()),
                        thinking: None,
                    }],
                    timestamp: "2026-12-25T02:01:10Z".to_string(),
                },
            ],
        }
    }

    #[test]
    fn turn_assignment_and_recent_turns_selection() {
        let detail = sample_droid_detail();
        let session = ExportableSession::from(&detail);
        assert_eq!(session.total_turns, 2);
        assert_eq!(session.messages[0].turn_index, 1);
        assert_eq!(session.messages[1].turn_index, 1);
        assert_eq!(session.messages[2].turn_index, 2);
        assert_eq!(session.messages[3].turn_index, 2);

        let opts = SessionExportOptions::default();
        assert_eq!(session.indices_for_recent_turns(1, &opts), vec![2, 3]);
        assert_eq!(session.indices_for_recent_turns(2, &opts), vec![0, 1, 2, 3]);
    }

    #[test]
    fn turn_assignment_without_user_messages_falls_back_per_message() {
        let mut detail = sample_droid_detail();
        for msg in &mut detail.messages {
            msg.role = "assistant".to_string();
        }
        let session = ExportableSession::from(&detail);
        assert_eq!(session.total_turns, 4);
        let opts = SessionExportOptions::default();
        assert_eq!(session.indices_for_recent_turns(2, &opts), vec![2, 3]);
    }

    #[test]
    fn filtering_sorting_and_markdown_rendering() {
        let detail = sample_droid_detail();
        let session = ExportableSession::from(&detail);

        // Keyword + reverse sort + include metadata + exclude thinking
        let opts = SessionExportOptions {
            sort_order: SessionExportSortOrder::Desc,
            include_metadata: true,
            include_thinking: false,
            keyword: Some("auth".to_string()),
            ..Default::default()
        };
        let md = render_session_markdown(&session, &opts);
        assert!(md.contains("# Fix export / markdown: bug?"));
        assert!(md.contains("- **Client**: Droid"));
        assert!(!md.contains("<summary>Thinking</summary>"));
        let pos_m2 = md.find("## #2 · Assistant").expect("m2 present");
        let pos_m1 = md.find("## #1 · User").expect("m1 present");
        assert!(pos_m2 < pos_m1, "Desc sort puts #2 before #1");
        assert!(!md.contains("## #3"));
    }

    #[test]
    fn dynamic_code_fence_escapes_embedded_backticks() {
        let fence = make_code_fence("hello ```rust\nfn main() {}\n``` world");
        assert_eq!(fence, "````");
    }

    #[test]
    fn suggest_filename_sanitizes_unsafe_chars() {
        let detail = sample_droid_detail();
        let session = ExportableSession::from(&detail);
        let filename = suggest_session_filename(&session);
        assert!(filename.ends_with("_Fix-export-markdown-bug_abcd1234.md"));
        assert!(!filename.contains('/'));
        assert!(!filename.contains(':'));
        assert!(!filename.contains('?'));
    }

    #[test]
    fn antigravity_export_includes_subagent_and_ask_question_without_tools_flag() {
        use crate::antigravity_sessions::{AntigravitySessionMessage, AntigravitySessionSummary};

        let detail = AntigravitySessionDetail {
            summary: AntigravitySessionSummary {
                id: "97a90273-b4ef-414f-9d57-3b6028e7ba96".to_string(),
                title: "AGY Deep Research".to_string(),
                preview: String::new(),
                source: "desktop".to_string(),
                project: "/Users/dev/project".to_string(),
                project_id: "proj-1".to_string(),
                status: "idle".to_string(),
                step_count: 4,
                model: "gemini-carbon-high".to_string(),
                modified_at: 1_766_630_400_000.0,
                last_user_input_at: 1_766_630_400_000.0,
                token_usage: TokenUsage::default(),
                parent_conversation_id: None,
                nesting_depth: 0,
                agent_name: None,
                has_transcript: true,
            },
            messages: vec![
                AntigravitySessionMessage {
                    id: "step-0".to_string(),
                    step_index: 0,
                    role: "user".to_string(),
                    model: None,
                    content: vec![ContentBlock {
                        content_type: "text".to_string(),
                        text: Some("Design new billing module".to_string()),
                        thinking: None,
                    }],
                    timestamp: "2026-12-25T02:00:00Z".to_string(),
                    exit_code: None,
                },
                AntigravitySessionMessage {
                    id: "step-1".to_string(),
                    step_index: 1,
                    role: "subagent".to_string(),
                    model: Some("a1b2c3d4".to_string()),
                    content: vec![ContentBlock {
                        content_type: "text".to_string(),
                        text: Some("Subagent found 3 billing tables.".to_string()),
                        thinking: None,
                    }],
                    timestamp: "2026-12-25T02:01:00Z".to_string(),
                    exit_code: None,
                },
                AntigravitySessionMessage {
                    id: "step-2".to_string(),
                    step_index: 2,
                    role: "assistant".to_string(),
                    model: Some("gemini-carbon-high".to_string()),
                    content: vec![ContentBlock {
                        content_type: "text".to_string(),
                        text: Some("Here is the complete billing architecture.".to_string()),
                        thinking: None,
                    }],
                    timestamp: "2026-12-25T02:02:00Z".to_string(),
                    exit_code: None,
                },
            ],
        };

        let session = ExportableSession::from(&detail);
        // Subagent report stays in Turn 1 rather than splitting into a separate user turn.
        assert_eq!(session.total_turns, 1);
        let md = render_session_markdown(&session, &SessionExportOptions::default());
        assert!(md.contains("## #2 · Subagent · `a1b2c3d4`"));
        assert!(md.contains("Subagent found 3 billing tables."));
        assert!(md.contains("Here is the complete billing architecture."));
    }
}
