# DroidGear

[中文](README.md)

A desktop enhancement tool for [Factory Droid](https://factory.ai) / [Claude](https://claude.ai) / [OpenClaw](https://openclaw.ai) / [Codex](https://github.com/openai/codex) / [OpenCode](https://opencode.ai) / [Hermes Agent](https://hermes-agent.nousresearch.com) / [Pi](https://pi.dev) / [Dsh (DeepSeek Harness)](https://deepseek.ai) / [MiniMax Code](https://code.minimax.cn) / [Antigravity](https://antigravity.google).

Supports custom AI models (BYOK), embedded terminal, session & specs management, MCP server configuration, and more.

## Installation

### macOS

Downloaded apps may be blocked by Gatekeeper since they are not signed by Apple. Run this command to fix:

```bash
xattr -cr /Applications/DroidGear.app
```

### Windows

Run the installer directly.

### Linux (x86_64 / ARM64)

Available as `.deb` (recommended for Ubuntu / Debian) and `.AppImage`:

```bash
# Ubuntu / Debian (_amd64.deb for x64, _arm64.deb for ARM64)
sudo apt install ./DroidGear_*_arm64.deb
```

## Features

### Custom Model Management

- **Multi-Provider Support** - Configure models from Anthropic, OpenAI, or any Generic Chat Completion API
- **Visual Model Management** - Add, edit, delete, and reorder custom models with drag-and-drop
- **Model Favorites** - Favorite frequently used Droid models; the manager limits built-in models and preserves dialog order
- **Batch Operations** - Copy models, filter and batch delete, set default model
- **Model Registry** - Browse and search available AI models from a built-in registry in Preferences
- **API Model Discovery** - Fetch available models directly from provider APIs with auto-generated IDs and display names
- **Import/Export** - Support configuration import/export and batch management
- **Multi-Platform Support** - Support sub2api, antigravity, DeepSeek and other API proxy platforms
- **Ollama & LM Studio Support** - Ollama and LM Studio local channel support with automatic channel type detection
- **Provider Templates** - Built-in OpenAI, Gemini provider templates for quick setup

### Embedded Terminal

- **Built-in Terminal** - Integrated terminal with state save and restore
- **Custom Configuration** - Custom font, force dark mode
- **Convenient Operations** - Copy-on-select, OSC 9 notifications, derived sub-windows
- **External Terminal Launch** - Launch CLI tools via Ghostty or iTerm2 on macOS
- **Keyboard Shortcuts** - Cmd/Ctrl+1~0 to switch terminals, Cmd/Ctrl+W to close tabs, Cmd/Ctrl+Shift+[ to switch tabs
- **Code Snippets** - Snippets support on terminal pages

### Droid Session Management

- **Session Viewer** - View and manage Droid sessions with delete support
- **Multiple Views** - Toggle between list/grouped view, hide empty sessions
- **Follow Mode** - Session follow mode with thinking expansion toggle
- **Cloud Sync** - Cloud session sync toggle
- **Markdown Export** - Export sessions to Markdown for all supported clients (GUI + TUI): single-session export with message filtering, content toggles and live preview, plus batch export of filtered sessions to separate `.md` files

### Droid Configuration Management

- **Multi-Settings Files** - Manage and switch between multiple Factory Droid configuration files (settings.json)
- **Link Local Settings** - Link a local JSON file as a launch settings profile (`--settings`); the file stays at its original location (GUI and TUI)
- **Trusted Folders** - View and manage Droid trusted folders in GUI and TUI
- **Terminal Preferences** - Set terminal preferences independently for each configuration file
- **Panel Refresh** - Automatically refresh relevant panels when switching configuration files

### Missions Management

- **Model Configuration** - Configure Worker model and Validation Worker model for Missions
- **Reasoning Effort** - Set reasoning effort independently for each model (none/low/medium/high/max), displays 1M context badge on model cards

### Specs File Management

- **File Browser** - View spec files in `~/.factory/specs` directory
- **Markdown Rendering** - Support Markdown format rendering
- **File Operations** - Rename, delete, save as, copy full path
- **Edit Mode** - Support spec selection and edit mode
- **Export** - Export spec items

### MCP Server Management

- **Presets** - Built-in MCP presets (including exa, etc.)
- **Server Management** - MCP server configuration management

#### Baizhi MCP tool bundle

The GUI MCP Quick Add card or `b` on the TUI MCP list opens a Baizhi confirmation. Selecting or cancelling does not save configuration or connect. Confirming saves a disabled HTTP entry with the fixed URL `https://agent-toolkit.app.baizhi.cloud/mcp` and the literal header `Authorization: Bearer ${BAIZHI_API_KEY}`. This preset flow does not accept a key, query BAIZHI_API_KEY or expand its value; saving reads the existing configuration to preserve other records.

Use the [Baizhi toolkit entry](https://agent-toolkit.app.baizhi.cloud/) for the separate account and fees. Set `BAIZHI_API_KEY` independently in the **environment that launches Factory**, then explicitly enable the server. Do not put a real key into the preset or URL. [Factory's MCP documentation](https://docs.factory.com/harness/mcp) says header environment references expand at connection time, an unset variable fails connection, and expanded values are not written back. These are documented behavior, not verification of a real Factory connection, model call, or GUI/shell environment inheritance.

Configuration remains ordinary `~/.factory/mcp.json`: this preset stores a nonsecret reference, not encrypted/keychain storage. The Baizhi writer includes `oauth: false` in the new raw JSON entry, as Factory recommends for header authentication. Enable/disable toggles preserve it. Saving through the existing generic editor may omit the unmodeled `oauth` field; inspect the configuration after edits. Actual Factory OAuth behavior has not been verified. When enabled, tool arguments go to Baizhi and returned content may enter your selected AI model. Disabling/deleting the local entry does not revoke a key, remote task, or charges.

### OpenCode Support

- **AI Development Integration** - OpenCode tool integration
- **Configuration Management** - Load and save provider/auth configurations

### OpenClaw Support

- **AI Development Integration** - OpenClaw tool integration
- **Configuration Management** - Load and save provider configurations
- **Installation Helper** - Built-in installation commands for macOS/Linux/Windows

### Claude Support

- **Claude Settings File Management** - Switch and edit multiple settings files (Global + custom) with structured Provider / Model / Reasoning / Thinking / General / Permissions sections
- **Settings File Actions** - Create, delete, duplicate, load from live config, merge to global, preview changes, and run once temporarily
- **Set Active & Dirty Tracking** - Set a settings file as the active one, with unsaved-change dirty tracking (TUI)
- **Merge Apply** - Shallow-merge env and permissions from a settings file into the global settings
- **Import from Channel** - One-click import of provider configuration (base URL, API key, default model) from configured channels
- **Fetch Models** - Load model IDs from the configured provider with the bearer token and pick the main or small model from the list, while still allowing a manual ID (GUI + TUI)
- **Auto-compact Window** - Set the root `autoCompactWindow` (100,000–1,000,000 tokens) in the GUI and TUI. Leave it unset and Claude Code picks a window per model; a per-model window saved with `/autocompact`, or `CLAUDE_CODE_AUTO_COMPACT_WINDOW` in the environment, still takes precedence
- **Runtime Core** - Settings loaded via a runtime overlay at launch so the live configuration is never mutated
- **GUI/TUI Parity** - Desktop and TUI versions share the same Claude settings features and semantics (an empty small model uses Claude's default Haiku 5.5; mirroring the main model is explicit)

### Codex Support

- **Codex CLI Integration** - Manage Codex configuration profiles
- **Auth Profiles** - Save and switch between official login and BYOK auth profiles with conflict detection
- **Instant Apply** - Edits to the currently active profile (including provider switches) apply immediately, no explicit apply needed
- **Model Catalog Sync** - Applying DeepSeek V4 / MiMo models automatically syncs per-family catalogs under `~/.codex/model-catalogs/` (with `model_catalog_json` switched per family)

- **Configuration Management** - Load and save auth/config.toml (`~/.codex`)
- **Management Pages** - MCP servers / sessions / terminal subpages under Codex (sessions page supports project-grouped browsing, thinking streams with Markdown rendering, deletion and provider reassignment)

### Hermes Agent Support

- **Configuration Management** - Hermes Agent YAML profile management
- **Reasoning Effort** - Set reasoning effort independently for each Hermes profile (none/minimal/low/medium/high/xhigh/max/ultra)
- **Channel Import** - Import Hermes Agent configuration from channels
- **Session History** - Read-only browser for the sessions Hermes records in `~/.hermes/state.db` (CLI / TUI / Desktop / gateway platforms), with thinking streams, tool calls, token/cache stats, and a per-task usage split (conversation / approval / title generation / vision / background review / compression); the same widget renders OMP's auxiliary calls; the database is only ever opened read-only, so deleting and renaming stay in `hermes sessions`

### Pi Support

- **Pi Coding Agent Integration** - Pi (pi.dev) custom model configuration management
- **Provider/Model Management** - Support configuring multiple providers and their models (baseUrl, api, apiKey, headers, compat, etc.)
- **Connection Test** - Test Pi provider connectivity
- **Profile Management** - Multi-profile support with one-click apply to `~/.pi/agent/models.json`
- **Live Config Reading** - Load existing configuration from Pi's live config
- **Registry-Driven Models** - Enrich Pi provider models from the built-in model registry, with provider-neutral thinking level mapping. Models whose Anthropic profile is `anthropic-adaptive` (such as `claude-opus-5-5`) get `compat.forceAdaptiveThinking`; an explicit opt-out already stored on the model is kept
- **Upstream Field Alignment** - Model `type`, `baseUrl`, `inputLimits`, `promptCache`, `samplingParams` (including per thinking level), provider `name`, and every `compat` flag are editable; applying a profile merges over the live file, so unknown keys and `$schema` survive
- **Startup Model** - A default-model card (GUI) and the TUI `D` / `M` / `T` / `x` keys read and write `defaultProvider` / `defaultModel` / `defaultThinkingLevel` in `~/.pi/agent/settings.json`; an apply that strands the startup model re-points it at the first available model and says why
- **Subscriptions & Google AI Ultra** - Manage the full Pi subscriptions catalog in `~/.pi/agent/auth.json` (10 plans / 18 provider IDs): OAuth account sign-in (Google AI Ultra with PKCE + DPoP, OpenAI Codex, OpenAI, GitHub Copilot, Kimi, Meta, xAI) and plan API keys (OpenCode Go, Z.ai, Qwen/Xiaomi token plans, and more). Login / check / logout / model listing delegate to the installed `pi` CLI; connection tests copy only the target auth entry and redact secrets. GUI embeds this in the Providers page; TUI opens it from the Pi screen with `S`/`u`

### Dsh (DeepSeek Harness) Support

- **Provider Configuration** - Manage `llm-pi-ai.providers` in the modern multi-profile DSH `cordis.patch.yml` (displayName, baseURL, apiKeyEnv, api, compat, model list): supports the official `desktop` / `web` runtime profiles (default `desktop`), preserves other patch entries and `!!js` expressions on write; falls back to the legacy `~/.dsh/settings.yaml` without a profile, and merges legacy → profile patch → home patch on read
- **API Key Values** - Configure API key values in `~/.dsh/.credentials.yaml` (0600 permissions). A provider's credential reference defaults to `<PROVIDER_ID>_API_KEY` and can be overridden to reuse an existing environment variable; the stored value wins over the environment and `.env`
- **Official DeepSeek API Key** - On the Models tab and in the TUI (`o`), set the official key for users who do not sign in through DSH. The value is stored for `llm-deepseek.apiKeyEnv` (default `DEEPSEEK_API_KEY`); clearing it falls back to the environment
- **Visual Configuration** - The composed desktop / web profile is edited across seven tabs: overview, models, general, agent, network, advanced, and diagnostics. In the TUI, `c` inspects and edits fields and toggles an entry's disabled state. Writes go to the profile `cordis.patch.yml`, keep comments and `!!js`, redact secrets, and use a revision hash so a concurrent edit is not overwritten
- **DSH 0.4 Alignment** - The schema snapshot is generated from DSH 0.4.0-rc.1 (231 entries / 595 fields), adding auxiliary model configuration (`auxiliary-model` plus the session-title, timeline-report, translation, and auto-review task slots across both the GUI Agent tab and TUI), `session-search-sqlite`, the new `ui-cua.blockSystemInput` default notice, POSIX credential ref validation, and `~deleting-` session residue skipping; migration warnings cover `session-title-llm` model migration, deprecated `ptc-runtime` mode keys, `compactionRetries`, workflow/Ralph removal, `forge-panel.worktreePrefix`, `newFilePreview`, `session-query-sqlite.openAt`, and retired bundles
- **Default Reasoning and Default Model** - A pi-ai route can set a default thinking level (`off` through `max`, suggested as High when every model on the route supports it). Marking a model as the default writes `agent-default-model` (TUI: `g`)
- **Model Input Modality** - Show and edit per-model text / image input. Until pinned, image follows the registry suggestion, so a custom route is not treated as text-only by DSH
- **Channel Import** - Import providers from channels (auto-fills ID, base URL, key, and API type)
- **Model Fetching** - Fetch the model list from the provider API after configuring the URL and key, with multi-select before adding
- **Session History** - Browse `~/.dsh/sessions` logs (GUI + TUI): list or project-grouped views, thinking blocks, live follow, hide-empty and delete; consecutive reasoning-only steps collapse into one expandable "Thinking process" block
- **Registry Auto-Adaptation** - Auto-fill model name, context window, max tokens, and reasoning efforts from the registry by model ID

### GitHub Copilot Support

- **BYOK Profile Management** - Manage GitHub Copilot BYOK profiles (OpenAI / Anthropic providers, model, and token limits) with create, duplicate, delete, apply, and load-applied operations
- **Channel Import** - Import providers and models from channels, normalizing base URLs automatically (add `/v1` for OpenAI, strip `/v1` for Anthropic)
- **Official Subscription Mode** - Clear BYOK overrides and use the Copilot CLI's existing login or auth token
- **Temporary Run** - Launch Copilot with the selected profile in one click (process-scoped environment variables plus an explicit `--model` argument)
- **Standalone Launcher** - Ships `copilot-local.sh` / `copilot-local.cmd` launchers to run Copilot with an exported profile without the GUI

### OMP (Oh My Pi) Support

- **Custom Providers** - Read and write custom providers and models in the official `~/.omp/agent/models.yml` (GUI and TUI CRUD), update models and providers from a channel, and preserve unrelated providers and unknown fields
- **Model Roles** - Manage all 15 model roles in `~/.omp/agent/config.yml` (including `vision`, `memory`, `image`, `judge` …), `defaultThinkingLevel`, and `modelPresets`, and load them from the live config; deleting a provider or shrinking a model list repairs roles that would dangle
- **Channel Import** - Create or update a provider from a channel in three steps (channel, token, models); protocol, base URL and model specs are inferred by the same core routine the TUI uses
- **Model Fields** - Edit `maxContextWindow`, `imageInputDecoder`, `omitMaxOutputTokens` and `preferWebsockets` per model, plus the provider `transport`
- **Session History** - Browse `~/.omp/agent/sessions` JSONL logs (GUI): list or project-grouped views, active-branch rendering with thinking blocks, follow new messages, hide empty sessions, and delete. The list loads in batches as you scroll. The detail header also shows OMP's auxiliary `model_usage` calls (judges, completion probes, auto-thinking) that are billed to the session but never appear in the transcript

### MiniMax Code Support

- **BYOK custom providers** - Read and write `custom_provider` in `<dataDir>/config.yaml`: provider key, `name` / `kind` / `enabled`, `api` protocol, `options.baseURL` / `options.apiKey` / `options.headers`, and `models` keyed by the exact model id (`limit.context` / `limit.output`, `modalities`, `reasoning`, `thinking.effortOptions`, `tool_call`, model-level `headers`)
- **Runtime settings** - Read and write the top-level `defaultModel`, `defaultModelVariant`, `permissionMode` and `minimaxModelSource`; the managed `provider:` tree stays read-only and is only listed so a default model can be picked
- **Lossless writes** - Only the managed blocks are rewritten and every untouched key is verified before and after; the managed model tree, `minimax_api`, unknown keys, comments and YAML anchors/aliases survive. Flow-style blocks, multi-line values and document markers are refused with an explanation instead of being rewritten
- **Connectivity test** - Sends a real generation request built from the saved protocol, base URL, key, headers and `limit.output`; only an assistant reply counts as connected, and the result reports HTTP status, whether the prompt was answered and whether the output was truncated
- **Channel import** - Import a provider from a channel; protocol, base URL and model fields are inferred by core logic shared with the TUI
- **Data directory** - Defaults to `~/.minimax`, honors `MINIMAX_DATA_DIR` (`MAVIS_DATA_DIR` as compatibility fallback), and can be overridden in Preferences -> Paths
- **Session browser (read-only)** - Browse sessions under `<dataDir>/v2/sessions`: title, model, messages, thinking, tool calls and token usage. No delete or rename
- **mcode CLI** - Detects installation and version, shows the official install commands when it is missing, and launches `mcode` in an external or the embedded terminal

### Google Antigravity Support

- **CLI Settings** - Losslessly read and write `~/.gemini/antigravity-cli/settings.json` (`0600`, omitting default values and preserving unknown keys): default model & Orchestrator (`planner` / `executor`), `agentMode`, `toolPermission`, `artifactReviewPolicy`, terminal sandbox, non-workspace access, fine-grained `permissions` (`allow` / `ask` / `deny`), `trustedWorkspaces`, and display/usage indicator preferences
- **Desktop & Shared Config** - Losslessly read and write `userSettings` in `~/.gemini/config/config.json` (permission preset, command auto-execution, non-workspace access, sandbox, ADC, remote control hostname) alongside a read-only list of recorded `plugins`
- **Shared MCP Servers** - Manage `~/.gemini/config/mcp_config.json` shared across CLI and Desktop (Stdio & Streamable HTTP, `serverUrl`/`url`, env vars, headers, signed `timeoutSeconds`, and enable/disable toggle while preserving unknown fields)
- **Read-only Session History** - Merge and deduplicate CLI (`~/.gemini/antigravity-cli/conversation_summaries.db`) and Desktop (`~/.gemini/antigravity/conversation_summaries.db`) conversations plus full transcripts (`transcript_full.jsonl` with `transcript.jsonl` fallback), with source filtering, workspace grouping, thinking / tool call / interactive `ask_question` / subagent rendering, intermediate tool-step toggle, token/cache stats, live watching, and `agy --resume <id>` launch for CLI sessions
- **CLI Status & Quota** - Detect `agy` version and Desktop installation, fetch available models (`agy models`), inspect quota usage (`agy usage --json`), and launch `agy` from the built-in/external terminal or TUI (`droidgear-tui run antigravity`)

### Playground

- **Video Generation** - A top-level view that sends one real request per model and previews the result, supporting New API Sora / OpenAI Videos, New API native and Doubao / Ark protocols with a per-model choice
- **Image Generation** - A second page in the same view with OpenAI ChatCompletions, OpenAI Images (`/v1/images/generations`) and Google Gemini (`generateContent` / `imagen: predict`); generation is one synchronous request, multiple results switch through thumbnails, and decoded images are stored locally. Models saved on the removed Responses protocol load as Images
- **Chat** - A third page in the same view with ChatCompletions, OpenAI Responses, Anthropic Messages and Google Gemini streaming protocols; multiple conversations, reasoning blocks, token usage, stop generation, and per-conversation system prompt / advanced parameters
- **Audio Generation** - An Audio page in the same view with the Seed Audio (Ark) protocol for audio generation, stem separation and video dubbing; reference audio / video / image, output format, sample rate, speech / loudness / pitch rate, included artifacts, watermark and advanced parameters, with multi-track results that can be saved, re-run and loaded back into the form
- **Model Sources** - Import models from a channel in three steps (channel, token, models), or enter a model ID with a custom base URL and API key; entries keep only the channel and token ids so rotating either needs no re-import, and secrets live in their own owner-only file
- **Task Management** - Video tasks can be created, queried, cancelled and re-run; image tasks can be re-run or loaded back into the form. Both lists filter by status, videos auto-refresh, and results render in an HTML5 player or an image preview
- **Reference Images** - A thumbnail grid that takes pasted URLs and local files (20 MB per image); videos map them to `image` / `images` / Ark `reference_image`, images send chat image blocks or Gemini `inlineData`. OpenAI Images does not accept reference images
- **Persistence** - Models, secrets, task records, chat conversations and audio tasks live under `~/.droidgear/playground/`, so a restart restores the task list, conversations and ongoing video tasks keep polling; generated images go to `media/images/`
- **Read-Only** - Only reads channels and never writes a tool config; not available in the TUI

### Other Features

- **Coding Agent Switcher** - Quickly switch between coding agents from the sidebar, with pinned Favorites synced across GUI and TUI plus instant search filtering
- **Auto Update** - Version check, auto update notification and download progress
- **Window State** - Save and restore window state
- **Exit Protection** - Warns before closing with unsaved changes
- **Cross-Platform** - Works on macOS, Windows, and Linux

## TUI Version (Headless Terminal)

DroidGear TUI is a terminal interface version designed for SSH and headless environments, sharing the same configuration files and core functionality with the desktop version.

### Installation

Download the `droidgear-tui` binary for your platform from [Releases](https://github.com/Sunshow/droidgear/releases):

- macOS (Apple Silicon): `droidgear-tui-*-aarch64-apple-darwin.tar.gz`
- macOS (Intel): `droidgear-tui-*-x86_64-apple-darwin.tar.gz`
- Linux (ARM64): `droidgear-tui-*-aarch64-unknown-linux-gnu.tar.gz`
- Linux (x64): `droidgear-tui-*-x86_64-unknown-linux-gnu.tar.gz`
- Windows: `droidgear-tui-*-x86_64-pc-windows-msvc.zip`

Extract and place the binary in your PATH (e.g., `/usr/local/bin`).

### Running

```bash
# Use default configuration (reads from ~/.factory and ~/.droidgear)
droidgear-tui

# Specify custom HOME path (for containers/testing)
droidgear-tui --home /path/to/custom/home

# Run a Codex profile once (hands off execution to the current terminal)
droidgear-tui run codex <profile-id>
```

### Supported Features

The TUI version supports the following configuration management features:

- **Grouped Navigation**: Two-level navigation mirroring the GUI sidebar, with feature-list screens, breadcrumb titles, and module picker labels
- **Factory Configuration**: Custom model management, default model settings
- **MCP Servers**: CRUD operations, enable/disable, import/export
- **Claude Settings Files**: Multi-settings-file management, structured field editing, merge apply, set active, skip-permissions run, dirty tracking, one-off temporary run, model fetching, auto-compact window
- **Codex Profiles**: Configuration file management, change preview, one-click apply
- **OpenCode Profiles**: Provider/Auth configuration management
- **OpenClaw Profiles**: Configuration management and apply (with Subagents/Helpers nav entries)
- **Hermes Profiles**: Configuration management and apply, including a read-only session browser (`state.db`)
- **Pi Profiles**: Provider/Model configuration management and apply, with `D` / `M` / `T` / `x` for the startup model and `S`/`u` for subscriptions / Google AI Ultra
- **Dsh**: Visual profile configuration (`c`), plus `llm-pi-ai.providers` and credential management (channel import, model fetching, the official DeepSeek API key, default reasoning, and the default model)
- **Copilot Profiles**: BYOK profile configuration and apply (with channel import and temporary run)
- **OMP**: Custom provider CRUD, channel import and model JSON editing (`models.yml`), plus the 15 `config.yml` roles, default thinking level and model presets
- **Sessions**: Session browsing and management
- **Paths**: Path override configuration (for server environments)
- **Channels**: Proxy platform and credential management

### Basic Operations

- `↑/↓` or `j/k`: Move up/down
- `Enter`: Enter/Confirm
- `Esc`: Back/Cancel
- `Tab`: Switch focus area
- `Ctrl+S`: Preview changes (edit page)
- `y/N`: Confirm apply changes
- `q`: Quit (main screen)

### Configuration Files

The TUI version shares configuration files with the desktop version:

- Factory config: `~/.factory/settings.json`
- MCP config: `~/.factory/mcp.json`
- DroidGear config: `~/.droidgear/`
- Codex config: `~/.codex/`
- OpenCode config: `~/.config/opencode/`
- OpenClaw config: `~/.openclaw/`
- Hermes config: `~/.hermes/`
- Pi config: `~/.pi/agent/`

For detailed design documentation, see [docs/developer/tui-design.md](docs/developer/tui-design.md)

## Configuration

DroidGear reads and writes to `~/.factory/settings.json`:

```json
{
  "customModels": [
    {
      "model": "your-model-id",
      "displayName": "My Custom Model",
      "baseUrl": "https://api.provider.com/v1",
      "apiKey": "YOUR_API_KEY",
      "provider": "generic-chat-completion-api",
      "maxOutputTokens": 16384
    }
  ]
}
```

### Supported Providers

| Provider    | Value                         |
| ----------- | ----------------------------- |
| Anthropic   | `anthropic`                   |
| OpenAI      | `openai`                      |
| Generic API | `generic-chat-completion-api` |

## Development

### Prerequisites

- Node.js 20.11+
- Rust (latest stable)
- Platform-specific dependencies: https://tauri.app/start/prerequisites/

### Setup

```bash
npm install
npm run tauri dev
```

### Build

```bash
npm run tauri build
```

## Tech Stack

- **Frontend**: React 19, TypeScript, Vite, Tailwind CSS, shadcn/ui
- **Backend**: Tauri v2, Rust
- **State**: Zustand

## Privacy

DroidGear values your privacy. Your username, password, API keys, and other sensitive data are stored locally on your device only and are never uploaded to any server.

## Changelog

See full changelog at [CHANGELOG.md](CHANGELOG.md)

## Acknowledgements

This project is based on [tauri-template](https://github.com/dannysmith/tauri-template) by Danny Smith. Thanks for the excellent template!

## License

[MIT](LICENSE.md)
