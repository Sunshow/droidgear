//! mcode (MiniMax Code CLI) detection.
//!
//! The CLI is a Node.js program installed as mcode, either through the official
//! installer or with npm install -g @minimax-ai/code. DroidGear only probes it
//! (mcode --version) and never installs or updates anything on its own.

use serde::{Deserialize, Serialize};
use specta::Type;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// Executable name of the MiniMax Code CLI.
pub const MCODE_PROGRAM: &str = "mcode";

const PROBE_TIMEOUT: Duration = Duration::from_secs(10);
const MAX_OUTPUT_CHARS: usize = 200;

/// CREATE_NO_WINDOW - keeps the probe from flashing a console window.
#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Candidate executables, in probe order. npm installs a .cmd shim on Windows,
/// which std::process::Command does not resolve from a bare name.
#[cfg(target_os = "windows")]
const CANDIDATES: [&str; 3] = ["mcode.cmd", "mcode.exe", "mcode"];

#[cfg(not(target_os = "windows"))]
const CANDIDATES: [&str; 1] = ["mcode"];

/// Result of probing the CLI.
#[derive(Debug, Clone, Default, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct MinimaxCliStatus {
    pub installed: bool,
    /// The executable that answered, when one did.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub program: Option<String>,
    /// First output line of mcode --version.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

/// One install command DroidGear shows for the user to run.
#[derive(Debug, Clone, Default, Serialize, Deserialize, Type)]
#[serde(rename_all = "camelCase")]
pub struct MinimaxInstallCommand {
    pub id: String,
    pub label: String,
    pub command: String,
}

/// Install commands from the official quick-start, one per platform.
pub fn mcode_install_commands() -> Vec<MinimaxInstallCommand> {
    vec![
        MinimaxInstallCommand {
            id: "unix".to_string(),
            label: "macOS / Linux / WSL".to_string(),
            command: "curl -fsSL https://filecdn.minimax.chat/public/install.sh | bash".to_string(),
        },
        MinimaxInstallCommand {
            id: "windows".to_string(),
            label: "Windows (PowerShell)".to_string(),
            command: "irm https://filecdn.minimax.chat/public/install.ps1 | iex".to_string(),
        },
        MinimaxInstallCommand {
            id: "npm".to_string(),
            label: "npm".to_string(),
            command: "npm install -g @minimax-ai/code".to_string(),
        },
    ]
}

fn first_line(text: &str) -> Option<String> {
    text.lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(|line| {
            if line.chars().count() > MAX_OUTPUT_CHARS {
                line.chars().take(MAX_OUTPUT_CHARS).collect()
            } else {
                line.to_string()
            }
        })
}

fn run_version(program: &str) -> Result<String, String> {
    let mut command = Command::new(program);
    command.arg("--version");
    command.stdin(Stdio::null());
    command.stdout(Stdio::piped());
    command.stderr(Stdio::piped());
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(CREATE_NO_WINDOW);
    }

    let mut child = command
        .spawn()
        .map_err(|error| format!("无法启动 {program}：{error}"))?;
    let deadline = Instant::now() + PROBE_TIMEOUT;
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) => {
                if Instant::now() >= deadline {
                    let _ = child.kill();
                    break;
                }
                std::thread::sleep(Duration::from_millis(100));
            }
            Err(error) => return Err(format!("等待 {program} 失败：{error}")),
        }
    }
    let output = child
        .wait_with_output()
        .map_err(|error| format!("读取 {program} 输出失败：{error}"))?;
    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();
    if !output.status.success() {
        return Err(format!(
            "{program} --version 退出码 {:?}：{}",
            output.status.code(),
            first_line(&stderr).unwrap_or_default()
        ));
    }
    first_line(&stdout)
        .or_else(|| first_line(&stderr))
        .ok_or_else(|| format!("{program} --version 没有输出"))
}

/// Probe whether the mcode CLI is available. Never fails: an unavailable CLI
/// is reported as installed = false.
pub fn detect_mcode_cli() -> MinimaxCliStatus {
    let mut last_error = String::from("未找到 mcode 可执行文件");
    for program in CANDIDATES {
        match run_version(program) {
            Ok(version) => {
                return MinimaxCliStatus {
                    installed: true,
                    program: Some(program.to_string()),
                    version: Some(version),
                    error: None,
                }
            }
            Err(error) => {
                if error.contains("无法启动") {
                    last_error = error;
                    continue;
                }
                // The program exists but failed: report it instead of probing
                // the remaining candidates.
                return MinimaxCliStatus {
                    installed: false,
                    program: Some(program.to_string()),
                    version: None,
                    error: Some(error),
                };
            }
        }
    }
    MinimaxCliStatus {
        installed: false,
        program: None,
        version: None,
        error: Some(last_error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn install_commands_cover_all_platforms() {
        let commands = mcode_install_commands();
        let ids: Vec<&str> = commands.iter().map(|command| command.id.as_str()).collect();
        assert_eq!(ids, vec!["unix", "windows", "npm"]);
        assert!(commands
            .iter()
            .any(|command| command.command.contains("@minimax-ai/code")));
    }

    #[test]
    fn first_line_trims_and_skips_blanks() {
        assert_eq!(first_line("\n  1.2.3  \nsecond"), Some("1.2.3".to_string()));
        assert_eq!(first_line("   \n"), None);
    }

    #[test]
    fn detection_never_panics() {
        // The CLI may or may not exist on the machine running the tests; the
        // contract is only that probing returns a status.
        let status = detect_mcode_cli();
        if !status.installed {
            assert!(status.error.is_some());
        }
    }
}
