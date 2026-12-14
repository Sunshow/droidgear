//! Shared Antigravity MCP server configuration (`~/.gemini/config/mcp_config.json`).
//!
//! Shared across Antigravity CLI (`agy`), Antigravity App (Desktop), and IDE extensions.
//! Reference: <https://antigravity.google/docs/mcp#mcp-configuration-structure>
//!
//! Unlike Factory Droid's `mcp.json`, Antigravity does NOT require a `"type"` field:
//! - Stdio transport is identified by `command` (plus optional `args`, `env`, `cwd`)
//! - Remote Streamable HTTP transport is identified by `serverUrl` (canonical; `url` also accepted)
//!   plus optional `headers`
//! - Both transports support `disabled` (bool) and `timeoutSeconds` (signed integer; `-1` disables)
//! - Unknown fields (`oauth`, `authProviderType`, `enabledTools`, `disabledTools`, `tools`, etc.)
//!   are preserved verbatim on edit and toggle.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use specta::Type;
use std::collections::HashMap;
use std::path::Path;

use crate::{antigravity, paths, storage};

// ============================================================================
// Types
// ============================================================================

#[derive(Debug, Clone, Serialize, Deserialize, Type, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum AntigravityMcpTransport {
    Stdio,
    Http,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AntigravityMcpServerConfig {
    pub transport: AntigravityMcpTransport,
    #[serde(default)]
    pub disabled: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub command: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub args: Option<Vec<String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub env: Option<HashMap<String, String>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cwd: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub headers: Option<HashMap<String, String>>,
    /// Timeout in seconds (`-1` disables timeouts, `0` / unset uses Antigravity defaults).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timeout_seconds: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Type, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AntigravityMcpServer {
    pub name: String,
    pub config: AntigravityMcpServerConfig,
}

// ============================================================================
// Helpers
// ============================================================================

fn read_mcp_root(home_dir: &Path) -> Result<Map<String, Value>, String> {
    let path = antigravity::mcp_config_path_for_home(home_dir);
    if !path.exists() {
        let mut root = Map::new();
        root.insert("mcpServers".to_string(), Value::Object(Map::new()));
        return Ok(root);
    }
    let content = std::fs::read_to_string(&path)
        .map_err(|e| format!("Failed to read Antigravity MCP config: {e}"))?;
    if content.trim().is_empty() {
        let mut root = Map::new();
        root.insert("mcpServers".to_string(), Value::Object(Map::new()));
        return Ok(root);
    }
    let parsed: Value = serde_json::from_str(&content)
        .map_err(|e| format!("Failed to parse Antigravity MCP config JSON: {e}"))?;
    match parsed {
        Value::Object(map) => Ok(map),
        _ => Err("Antigravity MCP config must be a JSON object".to_string()),
    }
}

fn write_mcp_root(home_dir: &Path, root: &Map<String, Value>) -> Result<(), String> {
    let path = antigravity::mcp_config_path_for_home(home_dir);
    let actual_path = if path.is_symlink() {
        std::fs::canonicalize(&path).map_err(|e| format!("Failed to resolve symlink: {e}"))?
    } else {
        path
    };
    let content = serde_json::to_string_pretty(&Value::Object(root.clone()))
        .map_err(|e| format!("Failed to serialize Antigravity MCP config: {e}"))?;
    storage::atomic_write_private(&actual_path, content.as_bytes())
        .map_err(|e| format!("Failed to write Antigravity MCP config: {e}"))
}

fn parse_string_map(value: Option<&Value>) -> Option<HashMap<String, String>> {
    let obj = value?.as_object()?;
    let mut map = HashMap::new();
    for (k, v) in obj {
        if let Some(s) = v.as_str() {
            map.insert(k.clone(), s.to_string());
        }
    }
    if map.is_empty() {
        None
    } else {
        Some(map)
    }
}

fn parse_server_entry(name: &str, value: &Value) -> Option<AntigravityMcpServer> {
    let obj = value.as_object()?;
    let command = obj
        .get("command")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string);
    let url = obj
        .get("serverUrl")
        .or_else(|| obj.get("url"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string);

    let transport = if command.is_some() {
        AntigravityMcpTransport::Stdio
    } else if url.is_some() {
        AntigravityMcpTransport::Http
    } else {
        return None;
    };

    let args = obj
        .get("args")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .map(ToString::to_string)
                .collect::<Vec<_>>()
        })
        .filter(|a| !a.is_empty());

    let cwd = obj
        .get("cwd")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string);

    let env = parse_string_map(obj.get("env"));
    let headers = parse_string_map(obj.get("headers"));
    let disabled = obj
        .get("disabled")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let timeout_seconds = obj
        .get("timeoutSeconds")
        .and_then(Value::as_i64)
        .and_then(|v| i32::try_from(v).ok());

    Some(AntigravityMcpServer {
        name: name.to_string(),
        config: AntigravityMcpServerConfig {
            transport,
            disabled,
            command,
            args,
            env,
            cwd,
            url,
            headers,
            timeout_seconds,
        },
    })
}

fn validate_server(server: &AntigravityMcpServer) -> Result<(), String> {
    let name = server.name.trim();
    if name.is_empty() {
        return Err("MCP server name cannot be empty".to_string());
    }
    match server.config.transport {
        AntigravityMcpTransport::Stdio => {
            if server
                .config
                .command
                .as_deref()
                .map(str::trim)
                .is_none_or(str::is_empty)
            {
                return Err("Stdio MCP server requires a command".to_string());
            }
        }
        AntigravityMcpTransport::Http => {
            let url = server.config.url.as_deref().map(str::trim).unwrap_or("");
            if url.is_empty() {
                return Err("HTTP MCP server requires a URL".to_string());
            }
            if !url.starts_with("http://") && !url.starts_with("https://") {
                return Err("HTTP MCP server URL must start with http:// or https://".to_string());
            }
        }
    }
    Ok(())
}

fn string_map_to_value(map: &HashMap<String, String>) -> Value {
    let mut keys: Vec<&String> = map.keys().collect();
    keys.sort();
    let mut out = Map::new();
    for key in keys {
        if let Some(val) = map.get(key) {
            out.insert(key.clone(), Value::String(val.clone()));
        }
    }
    Value::Object(out)
}

fn apply_server_config(entry: &mut Map<String, Value>, config: &AntigravityMcpServerConfig) {
    match config.transport {
        AntigravityMcpTransport::Stdio => {
            // Remove HTTP-only keys when switching to stdio.
            entry.remove("serverUrl");
            entry.remove("url");
            entry.remove("headers");

            if let Some(command) = config.command.as_deref().map(str::trim) {
                entry.insert("command".to_string(), Value::String(command.to_string()));
            }
            match config.args.as_ref().filter(|a| !a.is_empty()) {
                Some(args) => {
                    entry.insert(
                        "args".to_string(),
                        Value::Array(args.iter().cloned().map(Value::String).collect()),
                    );
                }
                None => {
                    entry.remove("args");
                }
            }
            match config.env.as_ref().filter(|e| !e.is_empty()) {
                Some(env) => {
                    entry.insert("env".to_string(), string_map_to_value(env));
                }
                None => {
                    entry.remove("env");
                }
            }
            match config
                .cwd
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
            {
                Some(cwd) => {
                    entry.insert("cwd".to_string(), Value::String(cwd.to_string()));
                }
                None => {
                    entry.remove("cwd");
                }
            }
        }
        AntigravityMcpTransport::Http => {
            // Remove stdio-only keys when switching to HTTP.
            entry.remove("command");
            entry.remove("args");
            entry.remove("env");
            entry.remove("cwd");

            // Preserve `url` if the existing record explicitly used `url` without `serverUrl`;
            // otherwise write canonical `serverUrl`.
            let use_url_key = entry.contains_key("url") && !entry.contains_key("serverUrl");
            if let Some(url) = config.url.as_deref().map(str::trim) {
                if use_url_key {
                    entry.insert("url".to_string(), Value::String(url.to_string()));
                } else {
                    entry.remove("url");
                    entry.insert("serverUrl".to_string(), Value::String(url.to_string()));
                }
            }
            match config.headers.as_ref().filter(|h| !h.is_empty()) {
                Some(headers) => {
                    entry.insert("headers".to_string(), string_map_to_value(headers));
                }
                None => {
                    entry.remove("headers");
                }
            }
        }
    }

    if config.disabled {
        entry.insert("disabled".to_string(), Value::Bool(true));
    } else {
        entry.remove("disabled");
    }

    match config.timeout_seconds.filter(|&v| v != 0) {
        Some(seconds) => {
            entry.insert("timeoutSeconds".to_string(), Value::Number(seconds.into()));
        }
        None => {
            entry.remove("timeoutSeconds");
        }
    }
}

// ============================================================================
// Public API
// ============================================================================

pub fn load_antigravity_mcp_servers_for_home(
    home_dir: &Path,
) -> Result<Vec<AntigravityMcpServer>, String> {
    let root = read_mcp_root(home_dir)?;
    let servers = root
        .get("mcpServers")
        .and_then(Value::as_object)
        .map(|obj| {
            obj.iter()
                .filter_map(|(name, value)| parse_server_entry(name, value))
                .collect()
        })
        .unwrap_or_default();
    Ok(servers)
}

pub fn load_antigravity_mcp_servers() -> Result<Vec<AntigravityMcpServer>, String> {
    load_antigravity_mcp_servers_for_home(&paths::get_home_dir()?)
}

pub fn save_antigravity_mcp_server_for_home(
    home_dir: &Path,
    server: AntigravityMcpServer,
) -> Result<(), String> {
    validate_server(&server)?;
    let name = server.name.trim().to_string();
    let mut root = read_mcp_root(home_dir)?;
    let servers = root
        .entry("mcpServers".to_string())
        .or_insert_with(|| Value::Object(Map::new()))
        .as_object_mut()
        .ok_or_else(|| "mcpServers must be a JSON object".to_string())?;

    let mut entry = servers
        .get(&name)
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    apply_server_config(&mut entry, &server.config);
    servers.insert(name, Value::Object(entry));

    write_mcp_root(home_dir, &root)
}

pub fn save_antigravity_mcp_server(server: AntigravityMcpServer) -> Result<(), String> {
    save_antigravity_mcp_server_for_home(&paths::get_home_dir()?, server)
}

pub fn toggle_antigravity_mcp_server_for_home(
    home_dir: &Path,
    name: &str,
    disabled: bool,
) -> Result<(), String> {
    let mut root = read_mcp_root(home_dir)?;
    let servers = root
        .get_mut("mcpServers")
        .and_then(Value::as_object_mut)
        .ok_or_else(|| format!("MCP server '{name}' not found"))?;
    let entry = servers
        .get_mut(name)
        .and_then(Value::as_object_mut)
        .ok_or_else(|| format!("MCP server '{name}' not found"))?;

    if disabled {
        entry.insert("disabled".to_string(), Value::Bool(true));
    } else {
        entry.remove("disabled");
    }

    write_mcp_root(home_dir, &root)
}

pub fn toggle_antigravity_mcp_server(name: &str, disabled: bool) -> Result<(), String> {
    toggle_antigravity_mcp_server_for_home(&paths::get_home_dir()?, name, disabled)
}

pub fn delete_antigravity_mcp_server_for_home(home_dir: &Path, name: &str) -> Result<(), String> {
    let mut root = read_mcp_root(home_dir)?;
    if let Some(servers) = root.get_mut("mcpServers").and_then(Value::as_object_mut) {
        servers.remove(name);
    }
    write_mcp_root(home_dir, &root)
}

pub fn delete_antigravity_mcp_server(name: &str) -> Result<(), String> {
    delete_antigravity_mcp_server_for_home(&paths::get_home_dir()?, name)
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn handles_missing_and_empty_mcp_config() {
        let temp = TempDir::new().unwrap();
        assert!(load_antigravity_mcp_servers_for_home(temp.path())
            .unwrap()
            .is_empty());

        let path = antigravity::mcp_config_path_for_home(temp.path());
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, "").unwrap();
        assert!(load_antigravity_mcp_servers_for_home(temp.path())
            .unwrap()
            .is_empty());
    }

    #[test]
    fn saves_reads_and_preserves_unknown_mcp_fields() {
        let temp = TempDir::new().unwrap();
        let path = antigravity::mcp_config_path_for_home(temp.path());
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(
            &path,
            r#"{
  "mcpServers": {
    "remote-a": {
      "url": "https://example.com/mcp",
      "oauth": { "clientId": "abc" },
      "enabledTools": ["search"],
      "timeoutSeconds": -1
    }
  }
}"#,
        )
        .unwrap();

        let servers = load_antigravity_mcp_servers_for_home(temp.path()).unwrap();
        assert_eq!(servers.len(), 1);
        assert_eq!(servers[0].config.transport, AntigravityMcpTransport::Http);
        assert_eq!(
            servers[0].config.url.as_deref(),
            Some("https://example.com/mcp")
        );
        assert_eq!(servers[0].config.timeout_seconds, Some(-1));

        // Toggle disabled and ensure unknown fields survive.
        toggle_antigravity_mcp_server_for_home(temp.path(), "remote-a", true).unwrap();
        let raw: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(raw["mcpServers"]["remote-a"]["disabled"], true);
        assert_eq!(raw["mcpServers"]["remote-a"]["oauth"]["clientId"], "abc");
        assert_eq!(raw["mcpServers"]["remote-a"]["enabledTools"][0], "search");

        // Add a new stdio server and a new HTTP server (canonical serverUrl).
        save_antigravity_mcp_server_for_home(
            temp.path(),
            AntigravityMcpServer {
                name: "local-fs".to_string(),
                config: AntigravityMcpServerConfig {
                    transport: AntigravityMcpTransport::Stdio,
                    disabled: false,
                    command: Some("npx".to_string()),
                    args: Some(vec!["-y".to_string(), "@mcp/fs".to_string()]),
                    env: Some(HashMap::from([("MODE".to_string(), "ro".to_string())])),
                    cwd: Some("/tmp".to_string()),
                    url: None,
                    headers: None,
                    timeout_seconds: Some(600),
                },
            },
        )
        .unwrap();

        save_antigravity_mcp_server_for_home(
            temp.path(),
            AntigravityMcpServer {
                name: "remote-b".to_string(),
                config: AntigravityMcpServerConfig {
                    transport: AntigravityMcpTransport::Http,
                    disabled: false,
                    command: None,
                    args: None,
                    env: None,
                    cwd: None,
                    url: Some("https://mcp.example.org/mcp".to_string()),
                    headers: Some(HashMap::from([(
                        "Authorization".to_string(),
                        "Bearer tok".to_string(),
                    )])),
                    timeout_seconds: None,
                },
            },
        )
        .unwrap();

        let raw: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
        assert_eq!(raw["mcpServers"]["local-fs"]["command"], "npx");
        assert_eq!(raw["mcpServers"]["local-fs"]["cwd"], "/tmp");
        assert_eq!(raw["mcpServers"]["local-fs"]["timeoutSeconds"], 600);
        assert!(raw["mcpServers"]["local-fs"].get("type").is_none());
        assert_eq!(
            raw["mcpServers"]["remote-b"]["serverUrl"],
            "https://mcp.example.org/mcp"
        );

        delete_antigravity_mcp_server_for_home(temp.path(), "remote-b").unwrap();
        let servers = load_antigravity_mcp_servers_for_home(temp.path()).unwrap();
        assert_eq!(servers.len(), 2);
    }
}
