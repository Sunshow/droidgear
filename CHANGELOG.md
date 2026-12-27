# Changelog

## v1.6.1

**New Features / 新功能**

- LM Studio channel support and hardened channel auto-detection (GUI + TUI): add `LM Studio` (`lm-studio`) across channel management, model discovery, channel import, and export templates (supporting optional API keys and `/v1` base URLs), and harden `detect_channel_type` with native server fingerprints (`LM Studio` `/api/v1/models`, `Sub2API` `/api/v1/settings/public`, `New API` `/api/status`, `Ollama`, `CLI Proxy API`, and `DeepSeek`), optional API key forwarding, `/v1` root-endpoint normalization, and duplicate/stale probe protection / LM Studio 渠道支持与渠道自动检测增强（GUI + TUI）：在渠道管理、模型拉取、从渠道导入与导出模板中新增 `LM Studio`（`lm-studio`）渠道类型（支持可选 API Key 与 `/v1` 结尾地址），并基于原生服务端指纹（`LM Studio` `/api/v1/models`、`Sub2API` `/api/v1/settings/public`、`New API` `/api/status`、`Ollama`、`CLI Proxy API` 与 `DeepSeek`）增强渠道类型自动检测，支持携带已填 API Key、`/v1` 根路径归一化以及重复/过期探测防护
- Coding agent switcher search filter (GUI): add an auto-focused search input with clear button to the sidebar coding agent switcher dropdown to filter agents by display name or ID across Favorites and All agents / 编码 Agent 切换器搜索过滤（GUI）：在侧边栏编码 Agent 切换下拉菜单中新增自动聚焦的搜索框与清空按钮，支持按显示名称或 ID 在「常用」与「全部」分组中实时筛选编码 Agent

**Bug Fixes / 问题修复**

- Antigravity full transcripts and interactive steps (GUI + TUI): prefer `transcript_full.jsonl` (falling back to `transcript.jsonl`) so long messages, thinking blocks, and tool outputs are no longer truncated; classify CLI vs. Desktop session sources via `app_data_dir` and `source` columns across shared summary databases; restore `ask_question` interactive prompts and user answers, user media attachment labels, and parent/subagent `[Message]` exchanges (`subagent` role, kept within the active turn in Markdown export); and hide intermediate tool-only assistant steps by default with a new GUI toggle (`Show intermediate tool-only steps`) plus TUI `V` full-trace and `s` subagent toggles / Antigravity 完整会话转录与交互步骤还原（GUI + TUI）：优先读取 `transcript_full.jsonl`（缺失时回退到 `transcript.jsonl`），避免长消息、思考过程与工具输出被截断；结合 `app_data_dir` 与 `source` 列准确区分共用数据库中的 CLI 与 Desktop 会话来源；还原 `ask_question` 交互提问与用户回答、用户媒体附件标记以及父子 Agent 间的 `[Message]` 通信（新增 `subagent` 角色，在 Markdown 导出中归入当前对话轮次）；默认隐藏纯工具调用中间步骤，并在 GUI 新增「显示纯工具调用中间步骤」开关、在 TUI 新增 `V` 完整轨迹与 `s` 子会话切换
- Dropdown menu misclick on mouse release (GUI): fire `ActionDropdownMenuItem` selection via Radix `onSelect` instead of `onMouseDown` (keeping `preventDefault()` on mousedown for IME safety) and disable pointer events on closing `DropdownMenuContent`, preventing mouse release from activating a shifted adjacent item in the coding agent switcher and other dropdown menus / 下拉菜单松开鼠标误触相邻项修复（GUI）：`ActionDropdownMenuItem` 改为通过 Radix `onSelect` 触发选择（仅在 `onMouseDown` 保留 `preventDefault()` 以兼容输入法），并在 `DropdownMenuContent` 关闭动画期间禁用指针事件，避免在编码 Agent 切换器等下拉菜单中松开鼠标时误选位移后的相邻项

## v1.6.0

**New Features / 新功能**

- Session Markdown export across all clients (GUI + TUI): export any supported client's session (Droid, Codex, Dsh, Pi, OMP, Hermes, MiniMax, Antigravity) as Markdown. Single-session export offers keyword/role filtering, oldest/newest ordering, message selection (all/none/invert/select filtered, last N turns or messages, Shift+Click range), content toggles (metadata & tokens, thinking, tool calls & outputs, timestamps), exclusion of inactive/compacted messages, and live Markdown preview (split/rendered/source) before copying to clipboard or saving a `.md` file. Batch export filters sessions by title, project, model, or ID (plus source and hide-empty for multi-source clients), applies a shared message scope (all matching / latest N turns / latest N messages) and keyword filter, and writes separate `.md` files to a chosen folder with per-session export results. TUI provides matching single and batch export dialogs / 全客户端会话 Markdown 导出（GUI + TUI）：支持将 Droid、Codex、Dsh、Pi、OMP、Hermes、MiniMax、Antigravity 等客户端的会话导出为 Markdown。单会话导出支持关键词/角色筛选、正序/倒序、消息选择（全选/全不选/反选/选择筛选结果、最近 N 轮或 N 条、Shift+点击范围选择）、内容开关（元数据与 Token、思考过程、工具调用与输出、时间戳）、排除未激活/已压缩消息，以及复制或保存 `.md` 前的实时 Markdown 预览（分栏/渲染/源码）。批量导出支持按标题、项目、模型或 ID 筛选会话（多来源客户端还支持来源与隐藏空会话）、统一的消息范围（全部匹配 / 最近 N 轮 / 最近 N 条）与关键词过滤，并将独立 `.md` 文件写入指定文件夹并展示每个会话的导出结果。TUI 提供对等的单会话与批量导出对话框

**Improvements / 改进**

- CI auto-publish: the release workflow now automatically publishes the GitHub release after all jobs succeed / CI 自动发布：发布流程在所有任务成功后自动发布 GitHub Release

## v1.5.3

**New Features / 新功能**

- Model registry: add Claude Opus 5.6 (`claude-opus-5-6`) and Claude Sonnet 5.6 (`claude-sonnet-5-6`) (1M context / 128K output, also added to Droid official model names), Gemini Helium (`gemini-helium`, 1M context / 64K output), MiniMax M4 Highspeed (`minimax-m4-highspeed`, 1M context / 256K output), and Mistral 5 Flash / Nano (`mistral-5-flash`, `mistral-5-nano`, 1M context / 256K output) / 模型注册表：新增 Claude Opus 5.6（`claude-opus-5-6`）与 Claude Sonnet 5.6（`claude-sonnet-5-6`）（1M 上下文 / 128K 输出，并加入 Droid 官方模型名列表）、Gemini Helium（`gemini-helium`，1M 上下文 / 64K 输出）、MiniMax M4 Highspeed（`minimax-m4-highspeed`，1M 上下文 / 256K 输出）与 Mistral 5 Flash / Nano（`mistral-5-flash`、`mistral-5-nano`，1M 上下文 / 256K 输出）
- Coding agent switcher (GUI + TUI): official brand icons for coding agents, favorites pinned in a dedicated top "Favorites" section with the rest grouped under "Others", persisted in `~/.droidgear/settings.json` (`favoriteAgents`) in FIFO order and shared between GUI and TUI (TUI: press `f` to toggle favorite on the selected group), plus tighter card padding for higher information density / 编码 Agent 切换器（GUI + TUI）：使用各编码 Agent 的官方品牌图标，收藏项置顶到独立的「常用」分组、其余归入「其他」分组，按首次添加顺序保存在 `~/.droidgear/settings.json`（`favoriteAgents`）并在 GUI 与 TUI 之间同步（TUI 在选中的分组按 `f` 切换收藏），并收紧卡片垂直内边距以提升信息密度
- Linux ARM64 desktop build and `.deb` bundle: the release workflow now also publishes Linux ARM64 desktop/TUI artifacts and `.deb` packages alongside the x86_64 `.deb` / `.AppImage`, with updated install docs in both READMEs / Linux ARM64 桌面构建与 `.deb` 安装包：发布流程在 x86_64 的 `.deb` / `.AppImage` 之外新增 Linux ARM64 桌面/TUI 产物与 `.deb` 包，并同步更新中英文 README 安装说明
- DSH 0.3.0-rc.4 support (GUI + TUI): regenerate the config schema snapshot for DSH 0.3.0-rc.4 (8 bundles / 221 entries / 552 fields / 220 desktop-darwin active; rc.4 only backports an optional `description` for `tool-bash` and a `ui-tool` terminal card fix with no config surface changes) and pin the embedded schema version so upgraded DSH desktops do not report a version mismatch / DSH 0.3.0-rc.4 支持（GUI + TUI）：按 DSH 0.3.0-rc.4 重新生成配置 Schema 快照（8 个 bundle / 221 条目 / 552 字段 / 220 个 desktop-darwin 生效项；rc.4 仅回移 `tool-bash` 可省略 `description` 与 `ui-tool` 终端卡片修复，无配置面变化），并固定内置 Schema 版本，避免已升级的 DSH 桌面端误报版本不匹配

## v1.5.2

**New Features / 新功能**

- Playground audio generation: new Audio page supporting Seed Audio (Ark) (`/api/v3/contents/generations`) in three modes — generation, stem separation, and video dubbing — with reference audio / video / image (image cannot be combined with audio or video references), output format, sample rate, speech / loudness / pitch rate, included artifacts, watermark, and advanced JSON parameters. Tasks run in a single request, can return multiple tracks, and can be saved, re-run, and loaded back into the form. Audio models can be imported from a channel or added manually with per-model protocol and suggestion lists; models, secrets, tasks, and generated media live under `~/.droidgear/playground/` / Playground 音频生成：新增音频页，支持 Seed Audio (Ark)（`/api/v3/contents/generations`）的生成、音轨分离与视频配音三种模式，支持参考音频 / 视频 / 图片（图片不能与音频或视频参考同时使用）、输出格式、采样率、语速 / 响度 / 音调、附带产物、水印与高级 JSON 参数。任务单次请求完成，可返回多条音轨，并支持保存、重跑与载入参数；音频模型可从渠道导入或手动添加，每个模型可设置协议与建议值；模型、密钥、任务与生成媒体保存在 `~/.droidgear/playground/`
- DSH 0.3.0-rc.3 support (GUI + TUI): regenerate the config schema snapshot from DSH 0.3.0-rc.3 (8 bundles / 221 entries / 552 fields / 220 desktop-darwin active). `ui-cua.enabled` now defaults to `true`, the General tab explains the new default, and migration warnings include `DSH_CONFIG_CUA_DEFAULT_ENABLED` when `ui-cua` is enabled implicitly. New `working-directory-context.required` and `tool-registry-native.allow` fields are included, and the embedded chat preset pins its root registry to `web_search` / `web_fetch` and omits the working-directory context / DSH 0.3.0-rc.3 支持（GUI + TUI）：按 DSH 0.3.0-rc.3 重新生成配置 Schema 快照（8 个 bundle / 221 条目 / 552 字段 / 220 个 desktop-darwin 生效项）。`ui-cua.enabled` 现默认 `true`，通用设置页说明新默认值，隐式启用 `ui-cua` 时迁移提示包含 `DSH_CONFIG_CUA_DEFAULT_ENABLED`。新增 `working-directory-context.required` 与 `tool-registry-native.allow` 字段，内置聊天预设将根注册表固定为 `web_search` / `web_fetch` 并省略工作目录上下文
- Playground chat: new Chat page with four streaming protocols — ChatCompletions (`/v1/chat/completions`), OpenAI Responses (`/v1/responses`), Anthropic Messages (`/v1/messages`), and Google Gemini (`streamGenerateContent`). Supports multiple conversations with per-conversation history, reasoning blocks, token usage, stop generation, and per-conversation system prompt / advanced JSON parameters. Chat models can be imported from a channel or added manually; models, secrets, and conversations persist under `~/.droidgear/playground/` / Playground 对话：新增对话页，支持 ChatCompletions（`/v1/chat/completions`）、OpenAI Responses（`/v1/responses`）、Anthropic Messages（`/v1/messages`）与 Google Gemini（`streamGenerateContent`）四种流式协议。支持多会话及独立历史、思考过程、用量回显、停止生成，以及会话级系统提示词与高级 JSON 参数。对话模型可从渠道导入或手动添加；模型、密钥与会话保存在 `~/.droidgear/playground/`

## v1.5.1

**New Features / 新功能**

- Pi Google AI Ultra and Subscriptions (GUI + TUI): manage the full Pi subscriptions catalog in `~/.pi/agent/auth.json` — all 10 upstream plans / 18 provider IDs — covering OAuth account sign-in (`google-ai-ultra` with PKCE + RFC 9449 DPoP, `openai-codex`, `openai`, `github-copilot`, `kimi-coding`, `meta`, `xai`) and plan API keys (`opencode-go`, `zai` / `zai-coding-cn`, `qwen-token-plan*`, `xiaomi-token-plan*`). Login, check/refresh, logout, and model listing delegate to the installed `pi` CLI under `PI_CODING_AGENT_DIR`; status reads validate Google's P-256 `dpopKey` and the 5-minute refresh window without returning raw tokens. Plan keys write atomically at `0600` while preserving other `auth.json` entries. Connection tests copy only the target auth entry into an isolated dir and redact secrets. Startup reconciliation keeps `google-ai-ultra` defaults when applying `models.json` profiles. GUI embeds subscriptions in the Pi Providers page (in-app / external terminal login, `--no-browser`, verify, connection test, set-as-default, overlay, sign-out); TUI adds `S`/`u` on the Pi screen for full parity / Pi Google AI Ultra 与订阅（GUI + TUI）：在 `~/.pi/agent/auth.json` 管理完整 Pi 订阅目录——上游全部 10 个计划 / 18 个 Provider ID——覆盖 OAuth 账号登录（`google-ai-ultra` 的 PKCE + RFC 9449 DPoP、`openai-codex`、`openai`、`github-copilot`、`kimi-coding`、`meta`、`xai`）与计划 API Key（`opencode-go`、`zai` / `zai-coding-cn`、`qwen-token-plan*`、`xiaomi-token-plan*`）。登录、检查/刷新、登出与模型列表委托给已安装的 `pi` CLI（`PI_CODING_AGENT_DIR`）；状态读取校验 Google 的 P-256 `dpopKey` 与 5 分钟刷新窗口，不返回原始令牌。计划 Key 以 `0600` 原子写入并保留 `auth.json` 其他条目。连通检测只复制目标认证条目到隔离目录并脱敏。应用 `models.json` Profile 时启动模型对账会保留 `google-ai-ultra` 默认项。GUI 将订阅嵌入 Pi Providers 页（内置/外部终端登录、`--no-browser`、校验、连通检测、设为默认、覆盖、登出）；TUI 在 Pi 屏按 `S`/`u` 提供对等能力
- DSH 0.3.0-rc.2 support (GUI + TUI): regenerate the config schema snapshot from DSH 0.3.0-rc.2 (8 bundles / 221 entries / 550 fields / 220 desktop-darwin active), including `dsh-desktop-host`, `plugin-market-bundle`, `forge-bundle`, `subagent-codex`, and `subagent-claude-code` (retired `agent-team-profile` removed). Migration warnings cover legacy `web-deepseek-api` fields, removed `action-cards.queuedMessageLimit` / `agent-loop.agents` / `tools.mode` / `tools.maxParallelSubCalls`, renamed `imageMaxBytes` → `imageTargetBytes`, and renamed/removed entries. UI adds `ui-cua` (Computer use), `action-cards`, `ui-chat.foldedReplies`, and the new `web-deepseek-api` billing / per-capability endpoint fields; model API protocol choices align with DSH 0.3's four supported protocols / DSH 0.3.0-rc.2 支持（GUI + TUI）：按 DSH 0.3.0-rc.2 重新生成配置 Schema 快照（8 个 bundle / 221 条目 / 550 字段 / 220 个 desktop-darwin 生效项），覆盖 `dsh-desktop-host`、`plugin-market-bundle`、`forge-bundle`、`subagent-codex` 与 `subagent-claude-code`（退役 `agent-team-profile` 已移除）。迁移提示覆盖旧版 `web-deepseek-api` 字段、已移除的 `action-cards.queuedMessageLimit` / `agent-loop.agents` / `tools.mode` / `tools.maxParallelSubCalls`、`imageMaxBytes` → `imageTargetBytes` 重命名，以及改名/移除的条目。UI 新增 `ui-cua`（Computer use）、`action-cards`、`ui-chat.foldedReplies` 与新的 `web-deepseek-api` 计费/分能力端点字段；模型 API 协议选项与 DSH 0.3 支持的四种协议对齐

## v1.5.0

**New Features / 新功能**

- Google Antigravity support (GUI + TUI): manage CLI settings in `~/.gemini/antigravity-cli/settings.json` (lossless `0600` writes that omit defaults and preserve unknown keys — default model & Orchestrator planner/executor, `agentMode`, `toolPermission`, `artifactReviewPolicy`, terminal sandbox, non-workspace access, fine-grained `permissions`, `trustedWorkspaces`, and display/usage indicators); edit Desktop-shared `userSettings` in `~/.gemini/config/config.json` with a read-only plugins list; manage shared MCP servers in `~/.gemini/config/mcp_config.json` (Stdio & Streamable HTTP); browse merged read-only CLI + Desktop session history with source filtering, workspace grouping, thinking/tool rendering, token/cache stats, live watching, and `agy --resume <id>`; detect `agy` / Desktop, fetch models and quota (`agy models` / `agy usage --json`), preview display settings, and launch from the built-in/external terminal or TUI (`droidgear-tui run antigravity`) / Google Antigravity 支持（GUI + TUI）：无损读写 `~/.gemini/antigravity-cli/settings.json`（`0600`，省略默认值并保留未知键——默认模型与 Orchestrator planner/executor、`agentMode`、`toolPermission`、`artifactReviewPolicy`、终端沙箱、非工作区访问、细粒度 `permissions`、`trustedWorkspaces` 以及外观/用量指示器）；编辑 Desktop 共享的 `~/.gemini/config/config.json` 中 `userSettings` 并只读展示 plugins；管理共用 MCP（`~/.gemini/config/mcp_config.json`，Stdio 与 Streamable HTTP）；合并浏览 CLI + Desktop 只读会话历史（来源筛选、按工作区分组、思考/工具展示、Token/缓存统计、实时监听、`agy --resume <id>`）；检测 `agy` / Desktop、拉取模型与配额、预览显示设置，并从内置/外部终端或 TUI 启动

**Improvements / 改进**

- Faster cross-tool session lists: shared file-fingerprint + bounded LRU cache (`(path, len, mtime)`) avoids re-parsing unchanged session files/DBs, and a coalesced session watcher reduces redundant reloads across Droid, Codex, Dsh, Pi, OMP, Hermes, MiniMax, and Antigravity / 跨工具会话列表提速：共享文件指纹与有界 LRU 缓存（`(path, len, mtime)`）避免重复解析未变更的会话文件/数据库，合并式会话监听减少 Droid、Codex、Dsh、Pi、OMP、Hermes、MiniMax 与 Antigravity 的冗余重载

## v1.4.5

**New Features / 新功能**

- MiniMax Code and `mcode` CLI support (GUI + TUI): manage BYOK `custom_provider` entries and runtime defaults (`defaultModel`, `defaultModelVariant`, `permissionMode`, `minimaxModelSource`) in `<dataDir>/config.yaml` with lossless block-level YAML writes, run real generation connectivity checks, import providers from channels with shared core protocol inference, browse read-only `<dataDir>/v2/sessions` history, customize data directory paths (`MINIMAX_DATA_DIR` / `MAVIS_DATA_DIR` / Preferences → Paths), and detect or launch the `mcode` CLI / MiniMax Code 与 `mcode` CLI 支持（GUI + TUI）：读写 `<dataDir>/config.yaml` 中的 BYOK `custom_provider` 与 Runtime 默认项（`defaultModel`、`defaultModelVariant`、`permissionMode`、`minimaxModelSource`），采用无损块级 YAML 写入保留注释与托管模型树；支持真实生成连通检测、与 TUI 共用协议推断的渠道导入、`<dataDir>/v2/sessions` 只读会话浏览、数据目录自定义（`MINIMAX_DATA_DIR` / `MAVIS_DATA_DIR` / 偏好设置 → Paths），以及 `mcode` CLI 检测与启动
- Read-only Hermes session history and shared per-task usage breakdown (GUI + TUI): browse `$HERMES_HOME/state.db` in read-only mode (with WAL-safe snapshot fallback and coalesced file watching) without mutating the gateway store, and display auxiliary per-task token usage (`SessionUsageBreakdown`) for both Hermes (`session_model_usage.task`) and OMP (`model_usage`) in the session header / Hermes 只读会话历史与共享按任务用量明细（GUI + TUI）：以只读方式浏览 `$HERMES_HOME/state.db`（支持 WAL 安全快照回退与防抖文件监听），不改动网关数据库；并在会话头部为 Hermes（`session_model_usage.task`）与 OMP（`model_usage`）统一展示旁路任务 Token 明细（`SessionUsageBreakdown`）
- Model registry: add GPT-6.3 Astra (`gpt-6.3-astra`), MiniMax M4 (`minimax-m4`, alias `MiniMax-M4`), GLM 5.4 (`glm-5.4`), and Qwen4 35B-A3B (`qwen4-35b-a3b`) from models.dev / 模型注册表：从 models.dev 新增 GPT-6.3 Astra（`gpt-6.3-astra`）、MiniMax M4（`minimax-m4`，别名 `MiniMax-M4`）、GLM 5.4（`glm-5.4`）与 Qwen4 35B-A3B（`qwen4-35b-a3b`）

**Bug Fixes / 问题修复**

- Rust security audit dependency bump: upgrade `serde_json` `1.0.150` → `1.0.157` to resolve `RUSTSEC-2026-0649`, `RUSTSEC-2026-0650`, and `RUSTSEC-2026-0659` / Rust 安全审计依赖升级：将 `serde_json` 从 `1.0.150` 升级至 `1.0.157`，修复 `RUSTSEC-2026-0649`、`RUSTSEC-2026-0650` 与 `RUSTSEC-2026-0659`

**Improvements / 改进**

- Faster local and CI checks: adopt released TypeScript 7 (`typescript-native`) with shared incremental `tsbuildinfo`, enable `eslint --cache`, and skip React Compiler babel transforms during Vitest runs (Node 20.11+) / 本地与 CI 校验提速：采用正式版 TypeScript 7（`typescript-native`）并复用增量 `tsbuildinfo`、开启 `eslint --cache`，以及在 Vitest 运行中跳过 React Compiler babel 转换（要求 Node 20.11+）

## v1.4.4

**New Features / 新功能**

- Unified session token and prompt cache hit rate stats across Droid, Codex, Dsh, Pi, and OMP (GUI + TUI): session lists show compact token totals and color-coded cache hit rate badges (`cacheRead / totalInput`), and detail headers display an input composition bar (cache read / cache write / uncached input) with tooltips, output and thinking tokens, cost where available, and Droid inclusive subagent totals when present. Codex inclusive `input_tokens` are normalized to the same uncached-input basis as Droid, Dsh, Pi, and OMP so totals and hit rates stay comparable across tools / 跨 Droid、Codex、Dsh、Pi 与 OMP 统一会话 Token 与缓存命中率统计（GUI + TUI）：会话列表展示紧凑的 Token 总量与按命中率着色的缓存徽章（`缓存读取 / 总输入`），详情页头部展示输入组成条（缓存读取 / 缓存写入 / 未缓存输入）与悬浮明细、输出与思考 Token、可用时的费用，以及 Droid 存在子会话时的含子会话汇总。Codex 包含缓存的 `input_tokens` 会归一化到与 Droid、Dsh、Pi、OMP 相同的未缓存输入口径，确保各工具间统计可比
- Model registry: add Gemini 4 Neon (`gemini-4-neon`), GLM 5.3 (`glm-5.3`), GLM 5.3 Flash (`glm-5.3-flash`), GLM 5.3 FlashX (`glm-5.3-flashx`), MiniMax M3 (`minimax-m3`), Mistral Large 4 (`mistral-large-4`), and Qwen4 Max (`qwen4-max`); update Mistral Large (`mistral-large-latest`) to 1M context with reasoning enabled; and sync `reasoningConfig.efforts` and `thinkingLevelMap` across existing entries / 模型注册表：新增 Gemini 4 Neon（`gemini-4-neon`）、GLM 5.3（`glm-5.3`）、GLM 5.3 Flash（`glm-5.3-flash`）、GLM 5.3 FlashX（`glm-5.3-flashx`）、MiniMax M3（`minimax-m3`）、Mistral Large 4（`mistral-large-4`）与 Qwen4 Max（`qwen4-max`）；将 Mistral Large（`mistral-large-latest`）更新为 1M 上下文并启用推理；同步既有条目的 `reasoningConfig.efforts` 与 `thinkingLevelMap`

## v1.4.3

**New Features / 新功能**

- Playground image generation replaces the OpenAI Responses wire with OpenAI Images (`POST /v1/images/generations`; results in `data[].url` or `data[].b64_json`). Chat Completions and Google Gemini stay. New API `image-generation` endpoints use Images, and a base URL ending in `/v1/responses` is stripped the same way as `/v1/images/generations`. Models and tasks saved as `responses` load as `images`. The Images endpoint does not take reference images and reports that instead of sending the request / Playground 图片生成用 OpenAI Images（`POST /v1/images/generations`，结果在 `data[].url` 或 `data[].b64_json`）替换 Responses。Chat Completions 与 Google Gemini 保留。New API 的 `image-generation` 端点走 Images，以 `/v1/responses` 结尾的 Base URL 会像 `/v1/images/generations` 一样被剥掉。已存为 `responses` 的模型与任务按 `images` 加载。Images 端点不接受参考图，会直接说明而不是发出请求
- Model registry: add GPT-6.2 Sol (`gpt-6.2-sol`) and GPT-6.2 Astra (`gpt-6.2-astra`). Both match GPT-6.1 Sol — OpenAI Responses, 1.05M context, 128K output, text and image input, strict sampling, reasoning efforts `low` / `medium` / `high` / `xhigh` / `max` (no `none`) / 模型注册表：新增 GPT-6.2 Sol（`gpt-6.2-sol`）与 GPT-6.2 Astra（`gpt-6.2-astra`）。规格与 GPT-6.1 Sol 一致：OpenAI Responses、1.05M 上下文、128K 输出、文本与图片输入、严格采样，推理强度为 `low` / `medium` / `high` / `xhigh` / `max`（无 `none`）

**Bug Fixes / 问题修复**

- Claude Code reasoning effort (GUI + TUI) persists the way Claude Code saves `/effort`: `low` / `medium` / `high` / `xhigh` go to `modelSettings.<model>.effortLevel` (or the top-level `effortLevel` when no model is known), and `max` is pinned with `CLAUDE_CODE_EFFORT_LEVEL` because Claude Code has no settings field for it. Model keys are normalized (`claude-fable-5.2` → `claude-fable-5-2`, `[1m]` stripped) so the saved entry matches the model Claude Code looks up. `xhigh` is now a choice / Claude Code 推理强度（GUI + TUI）按 Claude Code 保存 `/effort` 的方式写入：`low` / `medium` / `high` / `xhigh` 写到 `modelSettings.<model>.effortLevel`（没有已知模型时写根级 `effortLevel`），`max` 通过 `CLAUDE_CODE_EFFORT_LEVEL` 锁定，因为 Claude Code 没有对应的设置字段。模型键会规范化（`claude-fable-5.2` → `claude-fable-5-2`，去掉 `[1m]`），使保存的条目与 Claude Code 查找的模型一致。新增 `xhigh` 选项
- Playground video duration and resolution pickers stay usable when a model has no preset list, including models saved before those fields existed. Empty lists default on load so one old model no longer rejects the whole file, and the create form falls back to the shared suggestions / Playground 视频的时长与分辨率选择器在模型没有预设列表时仍然可用，包括这些字段出现之前保存的模型。空列表在读取时使用默认值，一个旧模型不再让整个模型文件加载失败，创建表单回退到共用建议值
- Security hardening backported from the Tauri v3 line: spec and settings file names go through `validate_child_name` / `canonicalize_within` on read as well as write, secret-bearing configs are written `0600` without clobbering existing permissions, and a channel id is validated before it is joined into a path. Failed response parsing no longer logs the token. The CSP drops `script-src 'unsafe-inline'` and adds `object-src` / `base-uri` / `frame-ancestors` / `form-action`. Unused env read/write commands are removed; only `get_shell_env` remains. Provider media URLs reject loopback, link-local and metadata addresses, and redirects are capped at two hops and rechecked. Dependencies: rusqlite 0.41 (libsqlite3-sys 0.39.1, RUSTSEC-2026-0459), `serde_yaml` replaced by `serde_norway`, zstd 0.14. CI runs `cargo audit`. The empty, unused right sidebar is removed / 从 Tauri v3 线回移植的安全加固：规格与设置文件名在读取路径上也走 `validate_child_name` / `canonicalize_within`，含密钥的配置以 `0600` 写入且不覆盖既有权限，渠道 ID 拼进路径前先校验。响应体解析失败时日志不再带 token。CSP 去掉 `script-src 'unsafe-inline'`，并补上 `object-src` / `base-uri` / `frame-ancestors` / `form-action`。无调用者的环境变量读写命令已删除，只保留 `get_shell_env`。供应商媒体 URL 拒绝 loopback、link-local 与元数据地址，重定向最多 2 跳并重新检查。依赖：rusqlite 0.41（libsqlite3-sys 0.39.1，RUSTSEC-2026-0459）、`serde_yaml` 换为 `serde_norway`、zstd 0.14。CI 增加 `cargo audit`。删除无内容且无调用者的右侧栏
- Security audit dependency bumps: `cookie` 0.18.1 → 0.18.3, `url` 2.5.8 → 2.5.9, and `i18next` 26.0.10 → 26.7.2 / 安全审计依赖升级：`cookie` 0.18.1 → 0.18.3、`url` 2.5.8 → 2.5.9、`i18next` 26.0.10 → 26.7.2

## v1.4.2

**New Features / 新功能**

- Playground image generation (GUI): a second page beside video that sends one real image request per model. Three upstream protocols are supported — OpenAI Chat Completions (`/v1/chat/completions` with image content), OpenAI Responses (`/v1/responses` with the `image_generation` tool) and Google Gemini native (`:predict` for Imagen / `generateContent`) — and each model stores its protocol and whether it takes reference images. Models, secrets and task history share the same `~/.droidgear/playground/` layout as video; decoded results land in `media/images/` and preview through the asset protocol. The reference-image grid, model form, channel import, manager and toolbar are shared with the video page; generation is synchronous, multiple outputs switch through thumbnails, and a task can be re-run or loaded back into the form. Covered by Rust protocol tests and Vitest page tests / Playground 图片生成（GUI）：与视频并列的第二页，按模型发一次真实图片请求。支持三种上游协议——OpenAI Chat Completions（`/v1/chat/completions` 图片内容）、OpenAI Responses（`/v1/responses` 的 `image_generation` 工具）与 Google Gemini 原生（Imagen 的 `:predict` / `generateContent`）——每个模型保存协议与是否支持参考图。模型、密钥与任务历史沿用 `~/.droidgear/playground/`；解码结果写入 `media/images/`，经 asset 协议预览。参考图宫格、模型表单、渠道导入、管理器与工具栏与视频页共用；生成同步完成，多图用缩略图切换，任务可重跑或回填表单。含 Rust 协议测试与 Vitest 页面测试
- Playground Save As (GUI): finished videos and images use a native save dialog (`save_playground_media_as`) that copies the cached file or downloads the provider URL, so no extra fs / opener scope is required. The previous open-path action is replaced on both detail pages; open and save failures surface in the UI. Task status wording is unified as Running across video and image, and badge / list widths stay fixed so polling no longer reflows the layout / Playground 另存为（GUI）：完成的视频与图片改用系统另存为对话框（`save_playground_media_as`），复制缓存文件或下载上游 URL，无需扩大 fs / opener 权限。视频与图片详情页原先的打开路径改为另存为；打开与保存失败会在界面提示。任务状态文案统一为 Running，徽章与列表宽度固定，轮询时不再触发布局抖动

## v1.4.1

**New Features / 新功能**

- Playground (GUI): a new top-level view that tests a model with real requests, starting with a video generation page. Three upstream protocols are supported — New API Sora / OpenAI Videos (`/v1/videos`), New API native (`/v1/video/generations`) and Doubao / Ark contents-generation tasks — and each model stores its own protocol, suggested durations and resolutions, and whether it takes reference images. Models come from a three-step channel import (channel, token, models) or from a hand-entered model ID with a custom base URL and API key; entries keep only the channel and token ids, so rotating a token or base URL needs no re-import. Models, secrets (owner-only file) and task records persist under `~/.droidgear/playground/`, so a restart restores the task list and ongoing tasks keep polling; queued / running / completed / failed / cancelled states render with progress, finished videos play in an HTML5 player, and a task can be re-run from its snapshot or loaded back into the form. Reference images are a thumbnail grid that accepts pasted URLs and local files up to 20 MB each. Playground only reads channels and never writes a tool config; the TUI has no Playground, a deliberate exception to GUI/TUI parity / Playground（GUI）：新增顶级视图，用真实请求测试模型，首个页面是视频生成。支持三种上游协议——New API Sora / OpenAI Videos（`/v1/videos`）、New API 原生（`/v1/video/generations`）与 Doubao / Ark 内容生成任务——每个模型保存自己的协议、可选时长与分辨率建议值以及是否支持参考图。模型可从渠道三步导入（渠道、令牌、模型），也可手填模型 ID 并配置自定义地址与 API Key；条目只保存渠道与令牌 ID，换令牌或改 Base URL 无需重新导入。模型、密钥（仅所有者可读写的文件）与任务记录都持久化在 `~/.droidgear/playground/`，重启后任务列表恢复、进行中的任务继续轮询；排队中 / 生成中 / 已完成 / 失败 / 已取消都带进度展示，完成后在 HTML5 播放器中预览，并可用快照重跑或把参数回填表单。参考图为宫格，支持批量粘贴 URL 与本地图片（单张上限 20 MB）。Playground 只读取渠道，不写任何工具配置；TUI 暂不支持，这是对 GUI/TUI 同步规则的有意例外
- Model registry: add Claude Fable 5.2 (`claude-fable-5-2`), Gemini 4 Carbon (`gemini-4-carbon`), Gemini 4 Hydrogen (`gemini-4-hydrogen`), GPT-6.1 Terra (`gpt-6.1-terra`), Kimi K3.1 Pro (`kimi-k3.1-pro`) and MiniMax M3.1 Flash (`minimax-m3.1-flash`) from models.dev. Fable 5.2 matches Fable 5.1 (1M context, 128K output, strict sampling, adaptive thinking), Carbon and Hydrogen complete the Gemini 4 series around the existing Argon entry, and Hydrogen plus M3.1 Flash are the first entries in their families to accept `xhigh`. Terra keeps sampling parameters (unlike Sol), while K3.1 Pro rejects them and skips `medium` / 模型注册表：从 models.dev 新增 Claude Fable 5.2（`claude-fable-5-2`）、Gemini 4 Carbon（`gemini-4-carbon`）、Gemini 4 Hydrogen（`gemini-4-hydrogen`）、GPT-6.1 Terra（`gpt-6.1-terra`）、Kimi K3.1 Pro（`kimi-k3.1-pro`）与 MiniMax M3.1 Flash（`minimax-m3.1-flash`）。Fable 5.2 与 5.1 规格一致（1M 上下文、128K 输出、严格采样、自适应思考），Carbon 与 Hydrogen 补齐既有 Argon 之外的 Gemini 4 系列，Hydrogen 与 M3.1 Flash 分别是 Gemini 4 与 MiniMax 首个支持 `xhigh` 的条目。Terra 保留采样参数（与 Sol 不同），K3.1 Pro 拒绝采样参数且没有 `medium`

**Bug Fixes / 问题修复**

- New API channel login works with both server generations: the client reads the login response and sends the session cookie with `New-Api-User` up to v1.0.0-rc.24, or `Authorization: Bearer <access_token>` from rc.25 / v1.0.0 on (sending both is harmless). Tokens returned masked (`abcd**********wxyz`) are resolved through `POST /api/token/batch/keys` in batches of up to 100, and only what the batch misses falls back to `POST /api/token/:id/key`, which sits behind the strict critical rate limit (20 requests / 20 minutes by default). Accounts that need second-step verification and servers with `PASSWORD_LOGIN_ENCRYPTION_ENABLED=true` now report what they require instead of a generic "Invalid parameters" / New API 渠道登录兼容两代服务端：客户端读取登录响应，≤ v1.0.0-rc.24 发送 session cookie 与 `New-Api-User`，rc.25 / v1.0.0 起发送 `Authorization: Bearer <access_token>`（两者同时发送也无害）。列表返回的脱敏 Token（`abcd**********wxyz`）改用 `POST /api/token/batch/keys` 批量解析（每次最多 100 个），只有批量未返回的才回落到受严格限流的 `POST /api/token/:id/key`（默认 20 请求 / 20 分钟）。需要二次验证的账号与开启 `PASSWORD_LOGIN_ENCRYPTION_ENABLED=true` 的站点会明确报出所需操作，而不是笼统的「参数错误」

## v1.4.0

**New Features / 新功能**

- DSH configuration covers the Codex subagent bundle: `@deepseek-ai/dsh-subagent-codex` — the `subagent-codex` provider and the `subagent_codex` tool entry — is part of the baked-in schema snapshot instead of being silently skipped by `compose_entries`, and both entries are curated as tier B so the advanced page renders them editable (tier C is read-only there and would leave `permissionMode` without a control). The snapshot is regenerated against DSH 0.2.2-rc.1, the installed version, with 178 entries / 392 fields / 177 desktop-darwin active / DSH 配置覆盖 Codex 子代理 bundle：`@deepseek-ai/dsh-subagent-codex`——`subagent-codex` Provider 与 `subagent_codex` 工具条目——进入内置 Schema 快照，不再被 `compose_entries` 静默跳过；两者编为 B 级以便高级页可编辑（C 级在该页只读，`permissionMode` 将没有控件）。快照按当前安装的 DSH 0.2.2-rc.1 重新生成，共 178 条目 / 392 字段 / 177 个 desktop-darwin 生效项

**Bug Fixes / 问题修复**

- Pi no longer crashes at startup when a provider has no models: an empty `models` list was serialized without the key while the binding declared `models: PiModel[]`, so restoring the Pi page made the provider card call `.some()` on undefined and took the whole app down through the root error boundary. The list is always written (as `[]`, which Pi treats exactly like an omitted key), the binding is regenerated as optional, and the card guards a missing list — with regression tests for API-key providers, OAuth providers, empty lists and blank model IDs / Pi 在 Provider 没有模型时不再启动崩溃：空 `models` 列表序列化时省略该键，而绑定声明为 `models: PiModel[]`，恢复 Pi 页时 Provider 卡片对 undefined 调用 `.some()`，经根错误边界拖垮整个应用。现在始终写入 `models`（`[]`，Pi 将其视同省略该键），绑定重新生成为可选，卡片也对缺失列表做了防御，并补充了 API Key 型、OAuth 型、空列表与空模型 ID 的回归测试
- A corrupt auth-profile manifest now fails the operation instead of being read as an empty list, so the next save, switch, delete or rename can no longer rewrite `profiles.json` without the existing profiles. A missing manifest still means "no profiles yet". Both the Factory and Codex stores are fixed / 认证 Profile 清单损坏时现在报错，而不是读成空清单，后续保存、切换、删除或重命名不再重写 `profiles.json` 丢掉已有 Profile。清单缺失仍表示「尚无 Profile」。Factory 与 Codex 两个存储均已修复
- Every config write goes through the shared atomic writer (unique temp name, cleanup on failure): Factory settings, MCP config, DroidGear settings, export templates, the Claude runtime overlay, the channel list, channel auth and spec updates. Two writers (GUI and TUI) can no longer clobber each other's `<name>.tmp`, and a stale `mcp.tmp` no longer blocks every save. Channel auth files hold API keys, so they are now written owner-only on Unix / 所有配置写入统一走共享原子写入器（唯一临时名、失败清理）：Factory 设置、MCP 配置、DroidGear 设置、导出模板、Claude 运行时覆盖、渠道列表、渠道认证与规格更新。GUI 与 TUI 两个写入者不再互相覆盖 `<name>.tmp`，遗留的 `mcp.tmp` 也不再阻塞保存。渠道认证文件存放 API Key，在 Unix 上改为仅所有者可读写
- Session deletion is confined to the tool's own sessions directory: Droid deleted whatever path it was given, and the Codex and Dsh guards compared path prefixes lexically, so `<sessions>/../other` passed the check — and Dsh then removed the whole parent directory. Both sides are canonicalized through a shared storage helper, as the Pi and OMP modules already did / 会话删除限定在工具自己的会话目录内：Droid 会删除传入的任意路径，Codex 与 Dsh 的校验只做字面前缀比较，`<sessions>/../other` 得以通过——Dsh 进而删除整个上级目录。现在两侧路径均通过共享存储助手规范化，与 Pi、OMP 模块保持一致

**Improvements / 改进**

- CI now runs `check:all` (typecheck, lint, ast-grep, format, Rust fmt/clippy/test, vitest and the production build) on every pull request and on main, so a change can no longer merge with failing tests / CI 在每次 Pull Request 与推送到 main 时运行 `check:all`（类型检查、Lint、ast-grep、格式、Rust fmt/clippy/test、vitest 与生产构建），测试失败的改动不再能被合并
- Test counts now reflect real coverage: 17 TUI tests that only bound enum variants to unused locals were removed (96 behavioural TUI tests remain), as was the placeholder `add()` test / 测试数量只反映真实覆盖：移除 17 个仅把枚举变体绑定到未使用局部变量的 TUI 测试（保留 96 个行为测试），以及 `add()` 占位测试

**Refactoring / 重构**

- Removed 45 public `droidgear-core` functions that nothing referenced (system-home path wrappers, the unused `*_for_home` profile and settings accessors, and similar). Some of those accessors had already drifted from the live code, and no behaviour changes / 移除 45 个无人引用的 `droidgear-core` 公有函数（系统 home 路径包装、未使用的 `*_for_home` Profile 与设置访问器等），其中部分已与实时代码产生偏差，无行为变化

**Documentation / 文档**

- Removed template leftovers that described features the app does not have: `USING_THIS_TEMPLATE.md` and the `/init` command that pointed at it, the quick-pane developer doc, and the Quick Pane sections of the user guide (`quick-pane.html` / `quick-pane.css` / `quick-pane-main.tsx` do not exist here). Developer docs that linked to them are fixed / 移除描述不存在功能的模板残留：`USING_THIS_TEMPLATE.md` 与指向它的 `/init` 命令、quick-pane 开发文档，以及用户指南中的 Quick Pane 章节（本仓库并不存在 `quick-pane.html` / `quick-pane.css` / `quick-pane-main.tsx`）。指向它们的开发文档已修正

## v1.3.10

**New Features / 新功能**

- Pi upstream alignment (GUI + TUI): model `type`, `baseUrl`, `inputLimits`, `promptCache`, `samplingParams` / `samplingParamsByThinkingLevel`, provider `name`, and the newer `compat` flags are modeled. The last three model fields share one advanced-JSON editor per model, and applying a profile now merges over the live `models.json`, so unknown keys and the optional `$schema` root key survive / Pi 上游对齐（GUI + TUI）：模型 `type`、`baseUrl`、`inputLimits`、`promptCache`、`samplingParams` / `samplingParamsByThinkingLevel`、Provider `name` 与新增 `compat` 字段均进入模型；后三个模型字段各有一个高级 JSON 编辑器；应用 Profile 改为合并写入 `models.json`，未知键与可选的 `$schema` 根键得以保留
- Pi startup model (GUI + TUI): a default-model card and the TUI `D` / `M` / `T` / `x` keys edit `defaultProvider`, `defaultModel` and `defaultThinkingLevel` in `~/.pi/agent/settings.json` as a read-modify-write that keeps every other key (`retry`, `theme`, `compaction`, `$schema` …); blank removes the key so Pi picks automatically, and the thinking level is validated against the upstream enum / Pi 启动模型（GUI + TUI）：默认模型卡片与 TUI 的 `D` / `M` / `T` / `x` 按键读写 `~/.pi/agent/settings.json` 的 `defaultProvider`、`defaultModel`、`defaultThinkingLevel`，采用读-改-写保留其余键（`retry`、`theme`、`compaction`、`$schema` 等）；留空即删除该键交回 Pi 自动选择，思考级别按上游枚举校验
- Pi no longer strands the startup model: applying a profile or writing the startup selection runs one reconcile pass that only repairs a value the write made unresolvable (providers known to Pi's own catalog are untouched), re-points it at the first available provider/model, clears it when nothing is left, drops a thinking level the new model cannot express, and says so in the apply receipt and the GUI toast / Pi 不再让启动模型悬空：应用 Profile 或写入启动选择时统一走一次修复，只修复本次写入导致失效的值（Pi 自身 catalog 已知的 Provider 一律不动），改指到第一个可用的 provider/model，无候选则清空，丢弃新模型无法表达的思考级别，并在回执与 GUI 提示中说明原因
- OMP upstream alignment (GUI + TUI): all 15 model roles, `defaultThinkingLevel`, `modelPresets` (JSON editor), model `maxContextWindow` / `imageInputDecoder` / `omitMaxOutputTokens` / `preferWebsockets`, and provider `transport`; role inputs and the TUI model editor list the combinations `models.yml` and OMP's cached catalog know / OMP 上游对齐（GUI + TUI）：完整 15 个模型角色、`defaultThinkingLevel`、`modelPresets`（JSON 编辑器）、模型 `maxContextWindow` / `imageInputDecoder` / `omitMaxOutputTokens` / `preferWebsockets`，以及 Provider `transport`；角色输入框与 TUI 模型编辑器列出 `models.yml` 与 OMP 缓存 catalog 已知的组合
- OMP role repair: saving or deleting a custom provider (or shrinking its model list) re-points roles the write made unresolvable — models.yml first, then OMP's cached catalog — clears a role with nothing left, resets an inexpressible `defaultThinkingLevel` to `auto`, and reports the repair in a GUI toast / TUI toast; applying a profile reports roles OMP will not be able to resolve instead of failing at the next OMP start / OMP 角色修复：保存或删除自定义 Provider（或缩减模型列表）时，把本次写入导致失效的角色改指到第一个可用组合（优先 models.yml，其次 OMP 缓存 catalog），无候选则清空，把无法表达的 `defaultThinkingLevel` 复位为 `auto`，并在 GUI / TUI 的提示中说明修复内容；应用 Profile 会报告 OMP 无法解析的角色，而不是等到下次启动才报错
- OMP provider-level channel import (GUI): a new three-step dialog picks a channel and one of its tokens, selects the models to import and writes the provider into `~/.omp/agent/models.yml`. Protocol, base URL and per-model specs are inferred by one shared core routine that the TUI's `i` action already used, so the two surfaces cannot drift / OMP Provider 级渠道导入（GUI）：新增三步对话框选择渠道与令牌、勾选模型后写入 `~/.omp/agent/models.yml`。协议、base URL 与模型参数由 TUI `i` 已使用的同一份核心逻辑推断，两个界面不会各自漂移
- Codex: `wire_api = "chat"` was removed upstream (Feb 2026) so the option is disabled with an explanation, and an apply that still ships it warns instead of letting Codex refuse to start / Codex：上游已移除 `wire_api = "chat"`（2026-02），该选项改为禁用并附说明；应用仍带该协议的 Profile 会给出告警，而不是让 Codex 启动失败
- Standalone TUI cross-build: `just tui-linux` produces a static musl binary with `cargo zigbuild` into `dist/tui/`, separate from the Tauri pipeline. HTTP uses rustls, so the cross-build does not need OpenSSL / 独立 TUI 交叉编译：`just tui-linux` 用 `cargo zigbuild` 生成静态 musl 二进制到 `dist/tui/`，与 Tauri 构建管线隔离；HTTP 改用 rustls，交叉编译不再依赖 OpenSSL

**Bug Fixes / 问题修复**

- Pi `models.json` writes no longer drop upstream fields or `$schema` (the apply used to rebuild the file from the profile alone) / Pi 写 `models.json` 不再丢失上游字段或 `$schema`（此前应用会按 Profile 整体重建文件）
- OMP `config.yml` applies merge the profile's known roles over the live map instead of replacing it, and `defaultThinkingLevel` / `modelPresets` are written only when the profile carries them, so older profiles keep the live values / OMP 应用 `config.yml` 改为把 Profile 已知角色合并进实时角色表，且仅在 Profile 带有值时才写 `defaultThinkingLevel` / `modelPresets`，旧 Profile 不会覆盖实时值
- Hermes config v12: custom providers are read and written as the `providers` map (`custom:<name>`). Applying a profile migrates a same-named legacy `custom_providers` entry into that map. Status and read commands no longer create or rewrite the config directory / Hermes 配置 v12：自定义供应商改为读写 `providers` 字典（`custom:<name>`）；应用 Profile 时把同名的遗留 `custom_providers` 条目迁入该字典。状态与读取命令不再创建或改写配置目录
- Light theme no longer flashes black on the first frame: the document background follows the saved theme before React mounts, and the window uses border-box sizing so height fills the frame / 浅色主题首帧不再闪黑：文档背景在 React 挂载前即跟随已保存的主题，窗口使用 border-box 使高度铺满
- Security updates for the desktop and the updater download path: rustls and webpki trust anchors, zstd stream and context fixes, tokio AsyncFd, quick-xml, the updater zip crate, and Tauri 2.12. `npm audit` reports no vulnerabilities / 桌面端与更新下载路径的安全更新：rustls 与 webpki 信任锚、zstd 流与上下文修复、tokio AsyncFd、quick-xml、更新器 zip crate，以及 Tauri 2.12。`npm audit` 无漏洞
- Windows `cargo test` and `npm run rust:bindings` run again: the application manifest is embedded for every linked target, so the lib test harness loads Common-Controls v6 / Windows 上 `cargo test` 与 `npm run rust:bindings` 恢复可运行：应用清单嵌入所有链接目标，库测试能加载 Common-Controls v6

## v1.3.9

**New Features / 新功能**

- Claude Code auto-compact window (GUI + TUI): set the root `autoCompactWindow` to a whole token count from 100,000 to 1,000,000, or leave it unset so Claude Code picks a window for the model. Clearing the value or entering one outside that range removes the key. A per-model window saved with `/autocompact`, or `CLAUDE_CODE_AUTO_COMPACT_WINDOW` in the environment, still takes precedence / Claude Code 自动压缩窗口（GUI + TUI）：将根级 `autoCompactWindow` 设为 100,000–1,000,000 的整数 token，或留空由 Claude Code 按模型选择窗口。清除或输入超出范围的值会删除该键。通过 `/autocompact` 按模型保存的窗口，以及环境变量 `CLAUDE_CODE_AUTO_COMPACT_WINDOW`，仍然优先
- OMP session history (GUI): browse `~/.omp/agent/sessions` JSONL logs in a list or grouped by project, render the active branch including thinking blocks, follow new messages, hide empty sessions, and delete a session. The list loads in batches as you scroll / OMP 会话历史（GUI）：浏览 `~/.omp/agent/sessions` 下的 JSONL 日志，支持列表或按项目分组、渲染当前分支（含思考内容）、跟随新消息、隐藏空会话与删除会话。列表在滚动时分批加载
- Pi adaptive thinking for Anthropic-adaptive models: when a model's registry profile is `anthropic-adaptive` (for example `claude-opus-5-5`), Pi model config gets `compat.forceAdaptiveThinking` so Pi sends `thinking.type: adaptive` and `output_config.effort`. An explicit `false` already stored on the model is left in place / Pi 为 Anthropic adaptive 模型启用自适应思考：注册表中 Anthropic 编码为 `anthropic-adaptive` 的模型（例如 `claude-opus-5-5`）会写入 `compat.forceAdaptiveThinking`，使 Pi 发送 `thinking.type: adaptive` 与 `output_config.effort`。模型上已经显式写为 `false` 的配置会保留

**Bug Fixes / 问题修复**

- Updater manual check and install always look up the latest release: a manual check drops cached release metadata and any snooze first, and install re-checks before downloading so a stale notification cannot install an older build / 更新器的手动检查与安装始终查询最新版本：手动检查会先丢弃缓存的发布信息与暂缓提示，安装前重新检查再下载，避免过期通知装上更旧的构建
- OpenClaw subagent dialog keeps the fallback-model and allowed-agent draft fields controlled, so typed text stays put across re-renders and clears after Enter adds a chip / OpenClaw 子代理对话框将后备模型与允许代理的草稿输入改为受控，重渲染时已输入的文字得以保留，按 Enter 添加芯片后会清空

## v1.3.8

**New Features / 新功能**

- DSH visual configuration (GUI + TUI): seven tabs over the composed desktop / web profile — overview, models, general, agent, network, advanced, and diagnostics. Writes go to the profile `cordis.patch.yml` with DSH's file lock, atomic write, comment and `!!js` preservation, secret redaction, and an optimistic revision hash. In the TUI, `c` opens the same config to inspect warnings, entries, and fields, edit values, and toggle an entry's disabled state / DSH 可视化配置（GUI + TUI）：在 desktop / web Profile 的合成配置上提供七个页签——概览、模型、通用设置、Agent、网络、高级与诊断。写入目标为 Profile 的 `cordis.patch.yml`，沿用 DSH 的文件锁、原子写、注释与 `!!js` 保留、密钥脱敏以及乐观修订哈希。TUI 按 `c` 查看警告、条目与字段，编辑值并切换条目的禁用状态
- Official DeepSeek API key (GUI + TUI): the Models tab and `o` on the TUI provider list store a key for users who do not sign in through DSH. The value is saved in `~/.dsh/.credentials.yaml` under `llm-deepseek.apiKeyEnv` (default `DEEPSEEK_API_KEY`); a custom reference updates that entry, and clearing the key removes the stored value. The credentials file wins over the environment and `.env` / 官方 DeepSeek API Key（GUI + TUI）：模型页与 TUI Provider 列表按 `o`，为不通过 DSH 登录的用户配置密钥。值写入 `~/.dsh/.credentials.yaml`，引用名为 `llm-deepseek.apiKeyEnv`（默认 `DEEPSEEK_API_KEY`）；自定义引用名会回写该条目，清除密钥则删除已存值。凭据文件优先于环境变量与 `.env`
- Provider API-key reference derived from the provider id as `<PROVIDER_ID>_API_KEY`, with a custom override for an existing environment variable. The TUI fills a blank `apiKeyEnv` the same way, so a provider cannot be saved with a key value and no credential reference / Provider 的 API Key 引用名默认由 Provider ID 推导为 `<PROVIDER_ID>_API_KEY`，需要复用已有环境变量时可自定义。TUI 在 `apiKeyEnv` 留空时同样自动填充，避免只保存了密钥值却没有凭据引用
- Per-model text / image input (GUI + TUI): each model row shows and edits input modality. Text stays on for chat models, and image follows the registry suggestion until it is pinned. Custom pi-ai routes persist `input`, so DSH does not treat an undeclared model as text-only / 按模型配置文本 / 图像输入（GUI + TUI）：模型行可查看并编辑输入类型。对话模型始终包含文本，图像在手动固定前跟随注册表建议。自定义 pi-ai 路由会持久化 `input`，避免 DSH 把未声明的模型当成仅文本
- Default reasoning and default model (GUI + TUI): a pi-ai route can set a default thinking level (`off` through `max`), suggested as High when every model on the route supports it. Marking a model as the default writes `agent-default-model` with that route's effort. The TUI edits the same fields, and `g` sets the default model / 默认思考强度与默认模型（GUI + TUI）：pi-ai 路由可设置默认思考级别（`off` 至 `max`），当该路由上的模型都支持时建议为 High。将某个模型标为默认会把该路由的力度写入 `agent-default-model`。TUI 编辑同一组字段，按 `g` 设为默认模型

## v1.3.7

**New Features / 新功能**

- Dsh session history (GUI + TUI): browse `~/.dsh/sessions` logs in list or project-grouped views, render the newest canonical generation (including concatenated Zstandard frames) with thinking blocks, follow live sessions, hide empty sessions and delete sessions. Consecutive reasoning-only steps collapse into one expandable "Thinking process (N)" block / 新增 Dsh 会话历史（GUI + TUI）：浏览 `~/.dsh/sessions` 会话日志，支持列表/按项目分组视图、读取最新一代规范日志（含拼接的 Zstandard 帧）并渲染思考内容、实时追踪、隐藏空会话与删除。连续的纯思考步骤合并为一个可展开的「思考过程 (N)」块
- Register Gemini 4 Argon (`gemini-4-argon`): 1M context, 64K output, image input, and reasoning efforts none / low / medium / high / 注册 Gemini 4 Argon（`gemini-4-argon`）：1M 上下文、64K 输出、图片输入，推理力度为 none / low / medium / high

**Bug Fixes / 问题修复**

- Embedded terminal: spawn the PTY only after the container has a real layout (a hidden mount no longer locks wrapping at a bogus ~10-column size), mark the Windows PTY as ConPTY so a resize cannot drop top lines, stop CJK glyphs and near-black ANSI colors from clipping or disappearing, and cancel pointer selection only during an active IME composition so Chinese input clicks no longer start accidental selections / 嵌入式终端：容器完成真实布局后再启动 PTY（隐藏挂载不再把折行锁死在错误的约 10 列宽度），将 Windows PTY 标记为 ConPTY 以免调整大小时丢失顶部行，修复 CJK 字形被裁切与近黑色 ANSI 前景不可见，并仅在 IME 组字期间取消指针选择，中文输入点击不再误触发选区
- Normalize returned session and config paths with the platform separator in droidgear-core (Codex, Dsh, and Pi sessions), including the newer dir and patch_path fields / droidgear-core 返回的会话与配置路径按平台分隔符规范化（Codex、Dsh 与 Pi 会话），覆盖新增的 dir 与 patch_path 字段
- Fix stale closures and redundant effect re-runs: macOS window-control key handlers see the current shortcut key, the Codex official-auth scan no longer re-runs on profile changes, and the terminal focus effect no longer depends on the selected derived id / 修复过期闭包与多余的 effect 重跑：macOS 窗口控制按键处理读取当前快捷键，Codex 官方认证扫描不再随 Profile 变化重跑，终端聚焦 effect 不再依赖选中的 derived id

## v1.3.6

**New Features / 新功能**

- OMP custom providers now read and write the official `~/.omp/agent/models.yml` format, with GUI and TUI CRUD plus channel-based model/provider updates that preserve unrelated providers and unknown fields / OMP 自定义 Provider 现按官方 `~/.omp/agent/models.yml` 格式读写，GUI 与 TUI 支持增删改及按渠道更新模型和 Provider，并保留其他 Provider 与未知字段
- Optional Baizhi MCP preset (GUI + TUI): Quick Add or `b` saves a disabled HTTP server at `https://agent-toolkit.app.baizhi.cloud/mcp` with the literal header `Authorization: Bearer ${BAIZHI_API_KEY}` and `oauth: false`. The flow does not accept or expand a key; set `BAIZHI_API_KEY` in the environment that launches Factory, then enable the server / 可选百智 MCP 预设（GUI + TUI）：「快速添加」或按 `b` 会保存一条默认停用的 HTTP 服务器，URL 固定为 `https://agent-toolkit.app.baizhi.cloud/mcp`，Header 为字面量 `Authorization: Bearer ${BAIZHI_API_KEY}`，并写入 `oauth: false`。该流程不接收、不展开 Key；请在启动 Factory 的环境中设置 `BAIZHI_API_KEY` 后再启用

## v1.3.5

**New Features / 新功能**

- Register the Claude 5.5 family and recent vendor models: `claude-opus-5-5`, `claude-sonnet-5-5`, and `claude-haiku-5-5` (1M context, 128K output), plus `gpt-6-luna`, `gpt-6-sol`, `gpt-6.1-sol`, `grok-4.7`, `mimo-v2.6-pro`, and `mimo-v2.6-flash`. Official Droid names gain Opus 5.5 and Sonnet 5.5, and registry metadata is synced (context windows, max output, reasoning efforts) / 注册 Claude 5.5 系列与近期厂商模型：`claude-opus-5-5`、`claude-sonnet-5-5`、`claude-haiku-5-5`（1M 上下文、128K 输出），以及 `gpt-6-luna`、`gpt-6-sol`、`gpt-6.1-sol`、`grok-4.7`、`mimo-v2.6-pro`、`mimo-v2.6-flash`。官方 Droid 模型名新增 Opus 5.5 与 Sonnet 5.5，并同步注册表中的上下文窗口、最大输出与推理力度
- Claude model picker (GUI + TUI): fetch model IDs from the configured provider with the bearer token and pick the main or small model, while still allowing a manual ID. Channel model discovery strips a duplicated `/v1`, sends Anthropic `x-api-key` headers, and keeps display names / Claude 模型选择（GUI + TUI）：用已配置 Provider 的 Bearer Token 拉取模型 ID，主模型与 Small 模型可从列表选择，仍可手动输入。渠道拉模型时去掉重复的 `/v1`，Anthropic 请求附带 `x-api-key`，并保留显示名称
- Claude small-model default: leaving the small model empty keeps `ANTHROPIC_DEFAULT_HAIKU_MODEL` unset so Claude Code uses its own default (Haiku 5.5). Mirroring the main model is now explicit / Claude Small 模型默认行为：留空时不再写入 `ANTHROPIC_DEFAULT_HAIKU_MODEL`，由 Claude Code 使用自身默认模型（Haiku 5.5）。跟随主模型改为显式开启

**Bug Fixes / 问题修复**

- Fix missing terminal glyphs in installed builds. Tauri's CSP nonce on inline styles was blocking the `<style>` tags xterm.js injects, so Nerd Font and Powerline glyphs rendered as boxes. Splash CSS now lives in `public/loader.css` / 修复安装版终端字形丢失：Tauri 给内联样式盖上 CSP nonce 后，xterm.js 运行时注入的 `<style>` 被拦截，Nerd Font / Powerline 字形显示为方框。启动画面样式改为外链 `public/loader.css`

## v1.3.4

**New Features / 新功能**

- Codex profiles can enable API key model discovery: a checkbox on the Codex config page and in the TUI writes `features.api_key_model_discovery` in `config.toml` without touching the other feature flags / Codex Profile 支持启用 API Key 模型发现：Codex 配置页与 TUI 新增复选框，向 `config.toml` 写入 `features.api_key_model_discovery`，不影响其他 feature 开关

**Bug Fixes / 问题修复**

- Fix GUI terminal text selection and add mouse copy/paste: canceling the wrapper pointer event no longer swallows the mousedown xterm.js uses to start a selection, left click copies the current selection and right click pastes the clipboard (both skipped while the running app has mouse tracking enabled) / 修复 GUI 终端文本选择并新增鼠标复制粘贴：取消终端容器的 pointer 事件不再吞掉 xterm.js 用于开始选择的 mousedown，左键点击复制当前选区、右键点击粘贴剪贴板（运行中的应用开启鼠标跟踪时两者均跳过）
- Fix Windows test startup: droidgear-core test path assertions are separator-agnostic, and the tauri-plugin-pty test binaries embed a Common-Controls v6 manifest so they start instead of failing on a missing TaskDialogIndirect / 修复 Windows 测试启动：droidgear-core 测试的路径断言不再依赖路径分隔符，tauri-plugin-pty 测试二进制内嵌 Common-Controls v6 清单，避免因缺少 TaskDialogIndirect 而无法启动

## v1.3.3

**New Features / 新功能**

- GitHub Copilot BYOK support: a new Copilot section in the sidebar and TUI manages BYOK profiles for OpenAI and Anthropic providers (with channel import and official subscription mode), plus a standalone `copilot-local` launcher that runs the GitHub Copilot CLI with a profile's environment and an explicit `--model` argument / 新增 GitHub Copilot BYOK 支持：侧边栏与 TUI 新增 Copilot 区块，管理 OpenAI / Anthropic 提供商的 BYOK 配置（支持渠道导入与官方订阅模式），并提供独立的 `copilot-local` 启动器，以配置的环境变量与显式 `--model` 参数启动 GitHub Copilot CLI

**Bug Fixes / 问题修复**

- Prevent terminal I/O from blocking window dragging: the bundled pty plugin now reports write-backpressure status instead of polling IO, and the titlebar drag region is marked `deep` so dragging works over the embedded terminal / 修复终端 IO 阻塞窗口拖拽：内置 pty 插件改为上报写入背压状态（不再轮询 IO），并将标题栏拖拽区域标记为 `deep`，使嵌入式终端上方可正常拖拽窗口

## v1.3.2

**New Features / 新功能**

- Dsh (DeepSeek Harness) multi-profile support: manage the official `desktop` / `web` runtime profiles, each as its own page in the sidebar and TUI menu instead of a profile switcher; providers are read from the profile's `cordis.patch.yml` merged with the legacy `settings.yaml` and the home-level `cordis.patch.yml`, and writes update only the `llm-pi-ai` entry while preserving every other patch entry and `!!js` expressions / Dsh（DeepSeek Harness）多 Profile 支持：管理官方 desktop / web 运行时 Profile，在侧边栏与 TUI 菜单中各自独立成页（不再有 Profile 切换器）；Provider 从 Profile 的 `cordis.patch.yml` 叠加旧版 `settings.yaml` 与 home 级 `cordis.patch.yml` 合并读取，写入时只更新 `llm-pi-ai` 条目并保留其余 patch 条目与 `!!js` 表达式
- Link local JSON files as Droid launch settings, passing the selected profile files directly to the native `--settings` flag / 支持将本地 JSON 文件关联为 Droid 启动设置，把选中的 Profile 文件直接传给原生 `--settings` 参数

**Bug Fixes / 问题修复**

- Fix the `/v1` suffix for sub2api channels on Chat Completions endpoints: the generic compatible protocol now requires `/v1` when adding models from a channel, and every client protocol that talks OpenAI Chat Completions (Dsh, Codex `chat` wire API, OpenCode `@ai-sdk/openai-compatible`, Pi, OpenClaw, Droid custom models) gets `/v1` on import, while Responses / Anthropic / Gemini protocols keep their own base URL / 修复 sub2api 渠道在 Chat Completions 端点上的 `/v1` 后缀：从渠道添加模型时通用兼容协议强制带 `/v1`；凡是走 OpenAI Chat Completions 的客户端导入协议（Dsh、Codex 的 `chat` wire API、OpenCode 的 `@ai-sdk/openai-compatible`、Pi、OpenClaw 与 Droid 自定义模型）都会补上 `/v1`，Responses / Anthropic / Gemini 协议保持各自的 Base URL
- Dsh channel imports fill model metadata again: context window and max tokens are taken from the built-in registry when importing from a channel, and the provider list reflects the saved values after saving / 修复 Dsh 从渠道导入模型不再填充元数据：从渠道导入时即按内置注册表补齐上下文窗口与最大 Token，保存后 Provider 列表展示已写入的配置

## v1.3.1

**New Features / 新功能**

- Add Pi session history page (GUI + TUI): browse recorded Pi sessions in list or project-grouped views, render messages with thinking blocks, follow live sessions, hide empty sessions and delete sessions / 新增 Pi 会话历史页（GUI + TUI）：浏览 Pi 会话记录，支持列表/按项目分组视图、思考内容渲染、实时追踪、隐藏空会话与删除会话
- Codex provider context window and auto-compact presets: set `model_context_window` and `model_auto_compact_token_limit` per provider with preset choices, shown on the provider card (GUI + TUI) / Codex Provider 上下文窗口与自动压缩预设：按 Provider 设置 `model_context_window` 与 `model_auto_compact_token_limit` 并提供预设选项，Provider 卡片同步展示（GUI + TUI）
- Support the sub2api DeepSeek platform: choose the OpenAI (default), Anthropic or generic compatible protocol when adding models from a channel or importing from a channel, and carry the choice into the Codex / OpenCode / Dsh / OpenClaw imports / 支持 sub2api 的 DeepSeek 平台：从渠道添加模型或从渠道导入时可选择 OpenAI（默认）、Anthropic、通用兼容协议，选择结果会带入 Codex / OpenCode / Dsh / OpenClaw 的导入
- Register deepseek-v4.1-flash with the deepseek-flash alias: 1M context, 384K output, image input, and the official thinking-mode effort encoding for the OpenAI and Anthropic formats, plus the matching DeepSeek Codex model catalog entry / 注册 deepseek-v4.1-flash（别名 deepseek-flash）：1M 上下文、384K 输出、图片输入，并按官方文档配置 OpenAI 与 Anthropic 两种格式的思考强度编码，同时补充对应的 Codex 模型目录条目

**Bug Fixes / 问题修复**

- Fix npm audit vulnerabilities / 修复 npm audit 安全漏洞

## v1.3.0

**New Features / 新功能**

- Add Codex Sessions page (GUI + TUI): browse `~/.codex/sessions` rollouts in list or project-grouped views, render messages with thinking streams and Markdown, follow live sessions, hide empty sessions and delete sessions / 新增 Codex 会话页（GUI + TUI）：浏览 `~/.codex/sessions` 会话记录，支持列表/按项目分组视图、思考内容与 Markdown 渲染、实时追踪、隐藏空会话与删除
- Codex session provider switching: show the owning provider in the session detail header and reassign sessions to any provider aggregated from all configured profiles, keeping the `~/.codex/state_*.sqlite` thread index in sync so `codex resume` lists the session under its new provider / Codex 会话 Provider 切换：会话详情标题显示所属 Provider，可切换为所有已配置 Profile 汇聚出的任一 Provider，并同步 `~/.codex/state_*.sqlite` 线程索引，使 `codex resume` 在新 Provider 下识别该会话

## v1.2.9

**New Features / 新功能**

- Add a terminal entry to all tool panels (Claude/Codex/Dsh/Hermes/Omp/OpenClaw/OpenCode/Pi) / 为所有工具面板（Claude/Codex/Dsh/Hermes/Omp/OpenClaw/OpenCode/Pi）新增终端入口
- Sync the model registry with models.dev latest: add claude-fable-5-1, deepseek-v4-flash-vision-exp, gemini-3.8-flash, gpt-6-astra, qwen3.8-max / 从 models.dev 同步模型注册表：新增 claude-fable-5-1、deepseek-v4-flash-vision-exp、gemini-3.8-flash、gpt-6-astra、qwen3.8-max

**Bug Fixes / 问题修复**

- Hermes apply now writes `model.default` and provider settings / Hermes apply 现在会写入 `model.default` 与 provider 设置
- Fix macOS WebKit terminal dropping the first IME character / 修复 macOS WebKit 终端丢失第一个输入法字符的问题

## v1.2.8

**New Features / 新功能**

- Add Dsh (DeepSeek Harness) support: manage `llm-pi-ai.providers` in `~/.dsh/settings.yaml` and API key values in `~/.dsh/.credentials.yaml` from GUI and TUI / 新增 Dsh（DeepSeek Harness）支持：在 GUI 与 TUI 中管理 `~/.dsh/settings.yaml` 的 `llm-pi-ai.providers` 与 `~/.dsh/.credentials.yaml` 的 API 密钥值
- Dsh provider dialog: fetch model lists from the provider API with multi-select, import providers from channels, and auto-adapt model metadata (name/contextWindow/maxTokens/reasoningEfforts) from the model registry / Dsh Provider 对话框：从服务商 API 拉取模型列表并多选添加、从渠道导入 Provider、按模型 ID 从注册表自动适配模型元数据（名称/上下文窗口/最大 Token/推理强度）
- Only write `compat.supportsDeveloperRole` for protocols that support it (openai-completions/openai-responses/azure-openai-responses/openai-codex-responses) / 仅对支持的协议（openai-completions/openai-responses/azure-openai-responses/openai-codex-responses）写入 `compat.supportsDeveloperRole`

**Bug Fixes / 问题修复**

- Droid image support now requires explicit configuration (`noImageSupport` defaults to `false` instead of being omitted) / Droid 图像支持要求明确配置（`noImageSupport` 默认写入 `false`，不再省略）
- Align label/input layout across config pages / 统一各配置页标签与输入框的布局对齐

## v1.2.7

**New Features / 新功能**

- Codex custom providers store their API key in `config.toml` as `experimental_bearer_token` instead of `auth.json` / Codex 自定义 Provider 的 API Key 改为写入 `config.toml` 的 `experimental_bearer_token`，不再写入 `auth.json`

**Bug Fixes / 问题修复**

- Codex custom providers no longer write `requires_openai_auth` into `config.toml` (it defaults to false and must not be combined with a bearer token) / Codex 自定义 Provider 不再向 `config.toml` 写入 `requires_openai_auth`（默认为 false，且不能与 bearer token 同时使用）

## v1.2.5

**New Features / 新功能**

- Manage Droid trusted folders in GUI and TUI / 在 GUI 与 TUI 中管理 Droid 信任文件夹
- Add Droid model favorites, with a manager that limits built-in models and preserves dialog order / 新增 Droid 模型收藏，收藏管理器限制内置模型并保持对话框顺序
- Add a connection test for Pi providers / 为 Pi Provider 新增连接测试
- Add reasoning effort support to Hermes profiles (none/minimal/low/medium/high/xhigh/max/ultra) in GUI and TUI / 为 Hermes Profile 新增推理强度配置（none/minimal/low/medium/high/xhigh/max/ultra），GUI 与 TUI 均可设置

## v1.2.4

**New Features / 新功能**

- Support a thinking parameter format for OpenAI-compatible models (`reasoning: { effort }` vs `thinking: { type }` + `reasoning_effort`), and preserve extra args at the `none` effort level / 为 OpenAI 兼容模型支持 thinking 参数格式（`reasoning: { effort }` 与 `thinking: { type }` + `reasoning_effort` 两种编码），并保留 `none` 推理级别的额外参数
- Register grok-4.6 and gemini 3.6/3.7 flash models / 注册 grok-4.6 与 gemini 3.6/3.7 flash 模型

## v1.2.3

**New Features / 新功能**

- Support the MiMo model catalog for Codex, with web_search disabled / 为 Codex 支持 MiMo 模型目录，并为 MiMo 模型禁用 web_search
- Add provider-neutral Pi thinking maps / 新增与 Provider 无关的 Pi 思考映射
- Enrich Pi provider models from the model registry / 从模型注册表丰富 Pi Provider 模型

## v1.2.2

**New Features / 新功能**

- Sync the model registry with models.dev: refresh specs for 25 models from official vendor data, align strictSampling with temperature:false models (GPT-5/o-series, Kimi), add Claude Sonnet 5 and Kimi K3, remove 14 deprecated models, and document the full sync workflow in the register-model skill / 从 models.dev 同步模型注册表：按官方厂商数据刷新 25 个模型的规格，对齐 temperature:false 模型的 strictSampling（GPT-5/o 系列、Kimi），新增 Claude Sonnet 5 与 Kimi K3，移除 14 个已下架模型，并在 register-model skill 中沉淀完整同步流程
- Register claude-opus-5 and drive model behavior from the registry, including strict sampling, adaptive thinking, and max effort support / 注册 claude-opus-5 并通过注册表驱动模型行为，包括严格采样、自适应思考与最大推理强度支持

**Bug Fixes / 问题修复**

- Prevent duplicate update installs when the updater is triggered concurrently / 防止更新器被并发触发时重复安装更新

## v1.2.1

**New Features / 新功能**

- Trim whitespace from user-entered API URLs, keys, and credential fields across GUI dialogs (channels, custom models, MCP servers, Hermes config, and codex/opencode/pi/openclaw providers) so stored configs match TUI behavior / 在所有 GUI 对话框中修剪用户输入的 API 地址、密钥及凭据字段的首尾空白（渠道、自定义模型、MCP 服务器、Hermes 配置及 Codex/OpenCode/Pi/OpenClaw Provider），使保存的配置与 TUI 行为一致
- Align deepseek-v4-flash model registry efforts with thinking-mode docs: support none/low/high/max with per-protocol thinking encodings / 对齐 deepseek-v4-flash 模型注册表的推理强度与思考模式文档：支持 none/low/high/max 级别，并为各协议配置对应的思考编码

## v1.2.0

**New Features / 新功能**

- Group TUI navigation into a two-level structure mirroring the GUI sidebar: feature-list screens, breadcrumb titles, and module picker labels / TUI 导航分组为两级结构以对应 GUI 侧边栏：新增功能列表界面、面包屑标题与模块选择器标签
- Align GUI and TUI Claude settings features and semantics: unify small-model mirroring; add duplicate / merge-to-global / load-from-live / preview on GUI, and set-active / skip-permissions run / dirty tracking / import-from-channel / copy-on-create on TUI / 对齐 GUI 与 TUI 的 Claude 设置功能与语义：统一小模型跟随主模型逻辑，GUI 新增复制 / 合并到全局 / 从实时配置加载 / 预览，TUI 新增设为活动 / 跳过权限运行 / 脏状态跟踪 / 从渠道导入 / 创建时复制
- Apply Codex profile edits immediately when the profile is the active one, so provider switches take effect without an explicit apply / Codex 活动配置的编辑立即生效，切换 Provider 无需再手动应用
- Sync the DeepSeek V4 model catalog (~/.codex/models.json) when applying DeepSeek V4 models for Codex / 应用 DeepSeek V4 模型时为 Codex 同步模型目录（~/.codex/models.json）

**Bug Fixes / 问题修复**

- Always write a non-empty Codex provider name, falling back to the provider id, so providers without a display name produce a loadable config / Codex Provider 名称始终写入非空值，缺省回退到 Provider id，避免无显示名称的 Provider 生成无法加载的配置

## v1.1.9

**New Features / 新功能**

- Unify Claude settings management: TUI migrates from profiles to settings files, with create / delete / duplicate / merge-apply / load-from-live and one-off temporary run / 统一 Claude 设置管理：TUI 从 Profile 模型迁移到设置文件模型，支持新建 / 删除 / 复制 / 合并应用 / 从实时配置加载及临时单次运行
- Expand Claude settings fields from 9 to 14 structured items, adding 1M context, general settings, and permissions (defaultMode, disableBypass, skipDangerous) / Claude 设置结构化字段从 9 项扩展到 14 项，新增 1M 上下文、通用设置与权限项（defaultMode、disableBypass、skipDangerous）
- Add merge-apply that shallow-merges env and permissions from a settings file into the global settings / 新增合并应用能力，将设置文件中的 env 与 permissions 浅合并到全局设置
- Expose the new settings-file APIs as Tauri commands for the GUI / 将新的设置文件 API 暴露为 Tauri 命令供 GUI 使用

**Bug Fixes / 问题修复**

- Fix Windows launch chain: use spawn+wait instead of orphaned spawn so the shell and session no longer compete for the console / 修复 Windows 启动链：改用 spawn+wait 代替孤立 spawn，避免 shell 与会话争抢控制台
- Fix TUI edit persistence: screen data refresh no longer overwrites unsaved in-memory JSON edits on modal confirmation / 修复 TUI 编辑持久化：确认弹窗时刷新屏幕数据不再覆盖内存中未保存的 JSON 编辑
- Fix TUI exiting cleanly after a temporary run without leaving a competing shell session / 修复 TUI 在临时运行后可干净退出，不再残留争抢的 shell 会话
- Add no_keep_open flag to LaunchSpec to avoid orphaned PowerShell windows when the launcher spawns Claude / 为 LaunchSpec 新增 no_keep_open 标记，避免启动 Claude 时残留孤立的 PowerShell 窗口
- Remove the raw Env Editor from the Claude settings page where it conflicted with the structured fields / 移除 Claude 设置页中与结构化字段冲突的原始 Env 编辑器

## v1.1.8

**Bug Fixes / 问题修复**

- Reduce Windows CLI terminal launch flash: hide PATH-probe helper consoles, skip temp wrappers for non-secret launches, and start PowerShell with cleaner flags / 减少 Windows CLI 终端启动闪烁：隐藏 PATH 探测辅助控制台，非密钥启动跳过临时包装脚本，并以更干净的参数启动 PowerShell
- Keep preferred_terminal=cmd launches detached and hidden with CREATE_NO_WINDOW so the shell survives GUI process cleanup / preferred_terminal=cmd 时保持隐藏的 detached cmd /c start 启动，确保 shell 在 GUI 进程清理后仍存活
- Harden CLI launch after flash regressions: restore clear-screen and env/cwd wrappers, resolve pwsh via WindowsApps, and prefer PATHEXT launchers over npm extensionless shims / 闪烁修复后加固 CLI 启动：恢复清屏与 env/cwd 包装，通过 WindowsApps 解析 pwsh，优先使用 PATHEXT 启动器而非 npm 无扩展名 shim

## v1.1.7

**Bug Fixes / 问题修复**

- Harden Codex external terminal launch on Windows: default to Windows Terminal + pwsh with cwd, PATH refresh, and secure wrappers; prefer pwsh over Windows PowerShell; remove duplicate Windows Terminal option from preferred-terminal UI / 加固 Windows 下 Codex 外部终端启动：默认使用 Windows Terminal + pwsh，并处理工作目录、PATH 刷新与安全包装；优先使用 pwsh 而非 Windows PowerShell；偏好终端 UI 移除重复的 Windows Terminal 选项

## v1.1.6

**New Features / 新功能**

- Improve Codex official subscription auth UX: use `model_provider=openai` in subscription mode with auth restore, snapshot model on save, support overwrite-save for auth profiles, and remove the auto-created fixed official Codex profile / 改进 Codex 官方订阅认证体验：订阅模式使用 `model_provider=openai` 并支持认证恢复，保存时快照模型，支持覆盖保存认证配置，并移除自动创建的固定官方 Codex 配置
- Default sub2api Grok platform to Anthropic protocol when adding models / 通过 sub2api 添加模型时，Grok 平台默认使用 Anthropic 协议

## v1.1.5

**New Features / 新功能**

- Add Grok 4.5 and GPT-5.6 series (Luna/Terra/Sol) model registry entries / 新增 Grok 4.5 与 GPT-5.6 系列（Luna/Terra/Sol）模型注册表条目
- Centralize reasoning effort levels and encoding profiles in the model registry / 将推理强度级别与编码配置统一到模型注册表
- Wire Droid default-model dialog and Codex provider UI to registry-backed effort options / Droid 默认模型设置与 Codex Provider 面板的推理强度选项改为从注册表读取

## v1.1.4

**New Features / 新功能**

- Add Codex auth profile management with official login (codex login) and BYOK switching / 新增 Codex 认证配置文件管理，支持官方登录与 BYOK 认证切换
- Auth profile switch auto-applies associated CodexProfile (config.toml + provider) / 切换认证配置时自动应用关联的 CodexProfile（config.toml 和 Provider）
- Add auth mode conflict detection on Profile Apply with save-current-auth prompt / 应用配置时新增认证模式冲突检测，提示保存当前认证
- Add Codex auth profiles TUI support (new "Codex Auth" screen with full key bindings) / 新增 Codex 认证配置 TUI 支持（新"Codex Auth"界面及完整按键绑定）

**Bug Fixes / 问题修复**

- Fix auto-update toast not being dismissible / 修复自动更新提示无法关闭的问题
- Fix auto-update toast rendering stability / 修复自动更新提示渲染不稳定的问题

## v1.1.3

**New Features / 新功能**

- Add GLM-5.2 model support with anthropic-messages platform, 1M context window, and high/max reasoning effort whitelist / 新增 GLM-5.2 模型支持，使用 anthropic-messages 协议，支持 1M 上下文窗口及 high/max 推理强度白名单
- Add Kimi K2.7 Code model support with 262k context window and output tokens / 新增 Kimi K2.7 Code 模型支持，支持 262k 上下文窗口和输出 token
- Add GLM-5.2, Kimi K2.7 Code, and DeepSeek V4 Pro to official model names whitelist to prevent display name conflicts / 将 GLM-5.2、Kimi K2.7 Code、DeepSeek V4 Pro 加入官方模型名白名单，防止显示名冲突

## v1.1.2

**New Features / 新功能**

- Add Interaction Mode and Autonomy Level session default settings to Droid Settings page / Droid 设置页面新增交互模式（自动/Spec）和自主级别（关闭/低/中/高）会话默认设置项

**Bug Fixes / 问题修复**

- Fix reasoningEffort not falling back to sessionDefaultSettings when top-level key is absent / 修复推理强度在顶层键缺失时未回退读取 sessionDefaultSettings 的问题
- Add missing "max" reasoning effort option to settings dropdown / 设置下拉框新增缺失的"最大"推理强度选项

## v1.1.1

**New Features / 新功能**

- Add 1M context window support toggle for models / 新增模型 1M 上下文窗口支持开关
- Add claude-fable-5 model support with strict sampling, adaptive thinking, and xhigh effort / 新增 claude-fable-5 模型支持，包含严格采样、自适应思考和 xhigh effort

**Bug Fixes / 问题修复**

- Handle model ID changes and persist session settings / 处理模型 ID 变更并持久化会话设置
- Make haiku mirroring checkbox uncheckable and default to off / 修复 haiku 镜像复选框无法取消勾选问题，并默认关闭
- Export usize bindings as number and make export template fields null-safe / 将 usize 绑定导出为 number 类型，并使导出模板字段支持空值

## v1.1.0

**New Features / 新功能**

- Add DeepSeek channel support / 新增 DeepSeek 渠道支持
- Add Ghostty terminal support for macOS / 新增 macOS 平台 Ghostty 终端支持

**Bug Fixes / 问题修复**

- Restrict DeepSeek to openai/anthropic protocols only / DeepSeek 渠道限制为仅支持 openai/anthropic 协议
- Add diagnostic logging and UI error display for release build channel loading / 为发布版本的渠道加载新增诊断日志和界面错误提示
- Fix iTerm2 cold-start launch failure and add fallback / 修复 iTerm2 冷启动失败问题并增加回退处理

## v1.0.5

**New Features / 新功能**

- Add Claude Opus 4.8 model with 1M context window, 128k max output, and max effort whitelist / 新增 Claude Opus 4.8 模型，支持 1M 上下文窗口、128k 最大输出，并加入最大 effort 白名单

## v1.0.4

**New Features / 新功能**

- Refactor Claude config into settings-file model with structured Provider, Model, and Reasoning/Thinking sections backed by `~/.droidgear/claude-settings/*.json` and a runtime overlay that never mutates live config / 将 Claude 配置重构为设置文件模型，新增 Provider、模型、Reasoning/Thinking 结构化分段，存储在 `~/.droidgear/claude-settings/*.json`，启动时通过运行时覆盖层避免改动实时配置
- Add "Import from Channel" for Claude provider with Anthropic-aware token filtering / Claude Provider 支持从渠道导入，并按 Anthropic 兼容性筛选 token
- Add claude-jupiter-v1-p model adapter / 新增 claude-jupiter-v1-p 模型适配器

**Bug Fixes / 问题修复**

- Disable auto-substitutions on Textarea so smart quotes and dashes are no longer rewritten / 关闭 Textarea 的自动替换，避免智能引号和连字符被改写
- Harden window state restoration against corrupt state files and missing monitors / 加固窗口状态恢复，防御损坏的状态文件和已下线的显示器

## v1.0.3

**New Features / 新功能**

- Align Codex/Claude launch with Droid panel: drop the pre-launch CLI probe and add a directory picker that sets the terminal cwd / 让 Codex/Claude 启动行为与 Droid 面板一致：去掉启动前的 CLI 探测，并在启动前弹出目录选择，将选定目录作为终端工作目录
- Add "Import from Channel" for Pi models in GUI and TUI / GUI 和 TUI 新增 Pi 模型的"从渠道导入"

**Bug Fixes / 问题修复**

- Suppress the flashing console window when querying WSL distributions and user info on Windows / 修复 Windows 上查询 WSL 分发和用户名时弹出命令行窗口闪烁的问题

**Improvements / 改进**

- Refactor OpenClaw config to update in place instead of rebuilding from scratch / 重构 OpenClaw 配置改为原地更新而非从零重建
- Reduce main bundle from 1606 kB to 500 kB via React.lazy code splitting / 通过 React.lazy 按需加载，主 bundle 从 1606 kB 降至 500 kB
- Upgrade tauri to 2.11.2 and @tauri-apps/cli to 2.11.2 / 升级 tauri 至 2.11.2、@tauri-apps/cli 至 2.11.2

## v1.0.2

**Bug Fixes / 问题修复**

- Fix OpenClaw profile apply race by passing full profile instead of id / 修复 OpenClaw 渠道应用时的竞态问题，改为传入完整 profile 而非 id
- Eliminate Windows dead_code warnings in terminal_launch / 消除 terminal_launch 中 Windows 平台的 dead_code 警告

**Improvements / 改进**

- Add 27 roundtrip tests covering OpenClaw config parse/build paths / 新增 27 个 OpenClaw 配置 parse/build 往返测试

## v1.0.1

**New Features / 新功能**

- Prompt directory selection before launching Droid / 启动 Droid 前提示选择目录

**Bug Fixes / 问题修复**

- Unify settings UI component alignment, spacing, and icon sizes; fix Windows path-related tests / 统一设置界面各组件对齐、间距和图标大小，修复 Windows 路径相关测试

**Improvements / 改进**

- Migrate to TypeScript 6 and refactor Tauri GUI / 迁移到 TypeScript 6 并重构 Tauri GUI

## v1.0.0

**New Features / 新功能**

- Add Claude profile GUI and TUI surfaces / 添加 Claude 配置的 GUI 和 TUI 界面
- Add Claude profile runtime core / 添加 Claude 配置运行时核心

**Bug Fixes / 问题修复**

- Share live session state in Codex temporary runs / 在 Codex 临时运行中共享实时会话状态
- Probe CLI tools in login shell context / 在登录 shell 上下文中探测 CLI 工具
- Harden Claude profile launch semantics / 加固 Claude 配置启动语义
- Fix Claude temp-run launcher and TUI integration / 修复 Claude 临时运行启动器和 TUI 集成

## v0.9.1

**New Features / 新功能**

- Droid official accounts switch and refactor TUI modules / Droid 官方账号切换及重构 TUI 模块

## v0.9.0

**New Features / 新功能**

- Launch Droid from temporary settings snapshot / 从临时设置快照启动 Droid
- Add listable TUI temporary runs for Droid / 为 Droid 添加可列出的 TUI 临时运行
- Launch Codex profiles from temporary runtime home / 从临时运行时目录启动 Codex 配置
- Reject 'OpenAI' as Codex provider name (case-insensitive) / 拒绝使用 'OpenAI' 作为 Codex 提供商名称（不区分大小写）

**Bug Fixes / 问题修复**

- Harden Codex temporary runs and selectors / 加固 Codex 临时运行和选择器

## v0.8.1

**Bug Fixes / 问题修复**

- Fix borrow string error while executing linux build action / 修复执行 Linux 构建动作时的 borrow string 错误

## v0.8.0

**New Features / 新功能**

- Multi-settings file support with terminal preference and panel refresh / 多配置文件支持，包含终端偏好设置和面板刷新
- Differentiate max effort and add 1M context badge to model cards / 区分 max effort 并在模型卡片中添加 1M 上下文徽章

**Bug Fixes / 问题修复**

- Make platform comparison case-insensitive in provider inference / 平台比较不区分大小写（provider 推断）
- Fix 1M context badge to use user config, restore models scroll, remove wrong toast / 修复 1M 上下文徽章使用用户配置，恢复模型滚动，移除错误提示

## v0.7.0

**New Features / 新功能**

- Add Pi (pi.dev) support with provider/model configuration management, multi-profile support, and TUI integration / 添加 Pi (pi.dev) 支持，包含 Provider/Model 配置管理、多 Profile 支持和 TUI 集成
- Auto-load max output tokens from model registry / 从模型注册表自动加载最大输出 Token
- Update official model name allowlist to current Factory offerings / 更新官方模型名称列表至当前 Factory 提供的模型

**Bug Fixes / 问题修复**

- Prevent effort encoding from re-populating cleared extraArgs / 防止 effort 编码重新填充已清空的 extraArgs
- Prevent live config loading from auto-saving and overwriting profile / 防止从 live config 加载时自动保存并覆盖 profile
- Update reasoning effort hint to remove GPT-series limitation / 更新推理 effort 提示，移除 GPT 系列限制
- Clarify Max Tokens → Max Output Tokens in UI labels / 明确 UI 标签中 Max Tokens → Max Output Tokens

## v0.6.3

**New Features / 新功能**

- Registry-driven reasoning effort whitelist with per-provider encoding / 注册表驱动的推理 effort 白名单，支持按服务商编码
- Open effort settings to all Anthropic provider models and fix encoding for non-Claude models / 向所有 Anthropic 服务商模型开放 effort 设置，并修复非 Claude 模型的编码

## v0.6.2

**New Features / 新功能**

- Add 15 new models to registry: GPT-5.3/5.4/5.5, GLM-5-Turbo/5.1, MiMo-V2 Omni/Pro, MiMo-V2.5/V2.5-Pro, MiniMax-M2.7 / 模型注册表新增 15 个模型：GPT-5.3/5.4/5.5、GLM-5-Turbo/5.1、MiMo-V2 Omni/Pro、MiMo-V2.5/V2.5-Pro、MiniMax-M2.7
- Add 1M context support toggle for Anthropic models / Anthropic 模型添加 1M 上下文支持开关
- Add Opus 4.7 BYOK support with effort-aware encoding / 添加 Opus 4.7 BYOK 支持，带有 effort 感知编码
- Refactor Windows portable update to use self-replace crate / 重构 Windows portable 更新使用 self-replace crate
- Disable automatic updater JSON generation in Tauri and implement custom workflow for latest.json creation / 禁用 Tauri 自动更新 JSON 生成，改用自定义工作流生成 latest.json

**Bug Fixes / 问题修复**

- Surface parse error and flag curly quotes in extraArgs validation / extraArgs 验证中显示解析错误并标记弯引号
- Keep extraArgs and effort dropdown in sync across model/provider switches / 切换模型/服务商时保持 extraArgs 和 effort 下拉框同步
- Align xhigh/max effort gating with Anthropic docs / 对齐 xhigh/max effort 限制与 Anthropic 文档
- Fix release actions and updater JSON generation / 修复发布流程和更新 JSON 生成

## v0.6.1

**New Features / 新功能**

- Add compaction settings and replace DroidHelpersPage with DroidSettingsPage / 添加压缩设置并将 DroidHelpersPage 替换为 DroidSettingsPage

**Bug Fixes / 问题修复**

- Filter OpenAI endpoint for Hermes / 过滤 Hermes 的 OpenAI 端点

## v0.6.0

**New Features / 新功能**

- Add Hermes Agent configuration support with YAML profile management, frontend UI, and TUI / 添加 Hermes Agent 配置支持，包含 YAML 配置管理、前端 UI 和 TUI
- Add export button to spec items in SpecsPage / Specs 页面规格项添加导出按钮

**Bug Fixes / 问题修复**

- Fix Hermes import from channel always uses custom provider / 修复 Hermes 从渠道导入时始终使用自定义服务商的问题

## v0.5.9

**Bug Fixes / 问题修复**

- Fix release workflow to use pwsh on GitHub Actions / 修复发布工作流在 GitHub Actions 上使用 pwsh

## v0.5.8

**Bug Fixes / 问题修复**

- Fix portable update signature manifest generation / 修正 portable 更新签名清单

## v0.5.7

**New Features / 新功能**

- Implement resizable panels for session list and detail view in SessionsPage / 会话页面的会话列表和详情视图支持可调整大小的面板

**Bug Fixes / 问题修复**

- Fix /v1 path duplication in Droid BYOK model fetching / 修复 Droid BYOK 获取模型列表时 /v1 路径重复拼接的问题
- Fix Windows portable update signature manifest generation / 修复 Windows portable 更新签名清单生成
- Fix text align center / 修复文本居中对齐

## v0.5.6

**New Features / 新功能**

- Add DefaultModelDialog for configuring session-wide model and reasoning settings / 添加默认模型对话框，用于配置会话级别的模型和推理设置
- Test connectivity for Droid BYOK models / 测试 Droid BYOK 模型的连通性
- Improve connectivity panel layout and integrate connection testing into model list UI / 改进连通性面板布局并将连接测试集成到模型列表 UI

**Other Changes / 其他变更**

- Remove skip login feature and associated UI components / 移除跳过登录功能及相关 UI 组件

## v0.5.5

**New Features / 新功能**

- Add case-insensitive model matching and support for OpenAI o-series models / 添加不区分大小写的模型匹配并支持 OpenAI o 系列模型
- Preserve official login auth and add official profile for Codex / Codex 保留官方登录认证并添加官方配置

**Bug Fixes / 问题修复**

- Update TAURI_PRIVATE_KEY_PASSWORD environment variable to use TAURI_SIGNING_PRIVATE_KEY_PASSWORD secret / 更新 TAURI_PRIVATE_KEY_PASSWORD 环境变量以使用 TAURI_SIGNING_PRIVATE_KEY_PASSWORD 密钥
- Relax pre-commit security audit threshold / 放宽 pre-commit 安全审计阈值

## v0.5.4

**New Features / 新功能**

- Support portable updates on Windows / 支持 Windows 便携版更新

**Bug Fixes / 问题修复**

- Fix TUI editable input modal / 修复 TUI 可编辑输入模态框
- Replace supportsImages with noImageSupport to default to image support enabled / 将 supportsImages 替换为 noImageSupport 以默认启用图片支持

## v0.5.3

**New Features / 新功能**

- Implement Missions feature with dedicated UI and configurable model settings / 实现 Missions 功能，包含专属 UI 和可配置的模型设置
- Add reasoning effort configuration for models in both GUI and TUI / 在 GUI 和 TUI 中添加模型推理力度配置

## v0.5.2

**New Features / 新功能**

- Add support for configuring extra arguments and headers for models in both GUI and TUI / 支持在 GUI 和 TUI 中配置模型的额外参数和请求头
- Add OpenClaw subagent management with list, detail, create, delete, toggle, and edit functionalities / 添加 OpenClaw 子智能体管理功能，支持列表、详情、创建、删除、启停和编辑操作

## v0.5.1

**New Features / 新功能**

- Add OpenClaw subagent management UI and backend integration / 添加 OpenClaw 子智能体管理界面和后端集成
- Support fetching unmasked API keys for NewApi channel type / 支持获取 NewApi 渠道类型的未脱敏 API 密钥
- Improve TUI layout and styling / 改进 TUI 布局和样式

**Bug Fixes / 问题修复**

- Clear TUI modal background / 修复 TUI 模态框背景清除问题
- Correct releases URL in READMEs and use gh CLI for TUI upload to avoid duplicate draft releases / 修正 README 中的 releases URL 并使用 gh CLI 上传 TUI 以避免重复草稿发布

## v0.5.0

**New Features / 新功能**

- Add TUI (Terminal User Interface) version for headless environments with SSH support / 添加 TUI（终端用户界面）版本，支持无桌面环境和 SSH 访问
- Extract droidgear-core library for shared business logic between desktop and TUI versions / 抽离 droidgear-core 库，桌面版和 TUI 版本共享核心业务逻辑
- Add themed colors and form-based editors for TUI / 为 TUI 添加主题颜色和基于表单的编辑器
- Add secret input component with visibility toggle for API keys and passwords / 添加密钥输入组件，支持切换 API 密钥和密码的可见性
- Publish droidgear-tui binaries in GitHub releases for all platforms / 在 GitHub releases 中发布所有平台的 droidgear-tui 二进制文件
- Add pre-commit hook for code quality checks / 添加 pre-commit 钩子进行代码质量检查
- Add configuration option to disable auto-update / 添加配置选项以禁用自动更新

## v0.4.4

**New Features / 新功能**

- Add model registry with preferences pane to list and search available AI models / 添加模型注册表和偏好设置面板，支持浏览和搜索可用 AI 模型
- Auto-append `/v1` to base URL for OpenAI Completions API when importing or changing API type / 导入或切换 API 类型时自动追加 `/v1` 到 OpenAI Completions API 的基础 URL
- Add warning message in channel dialog when API URL ends with `/v1` or `/v1beta` / 渠道对话框中当 API URL 以 `/v1` 或 `/v1beta` 结尾时显示警告信息
- Optimize WSL related configuration editing workflow / 优化 WSL 相关配置编辑流程

**Bug Fixes / 问题修复**

- Regenerate model id/index after edit to fix set-as-default / 编辑后重新生成模型 id/index，修复设置默认模型功能

## v0.4.3

**Bug Fixes / 问题修复**

- Import sonner CSS explicitly to fix toast styling in production build / 显式导入 sonner CSS 修复生产构建中的 toast 样式问题
- Rename failover to fallbacks and fix model config for OpenClaw / OpenClaw 重命名 failover 为 fallbacks 并修复模型配置

## v0.4.2

**New Features / 新功能**

- Model failover configuration support for OpenClaw / OpenClaw 实现模型 failover 配置支持

**Bug Fixes / 问题修复**

- Use sonner wrapper component to fix toast positioning and styling / 使用 sonner 包装组件修复 toast 定位和样式问题

## v0.4.1

**New Features / 新功能**

- Add legacy versions download page with auto-update disable hint / 添加历史版本下载页面，附带禁用自动更新提示
- Add disable auto-update helper to droid helpers page / 在 Droid 助手页面添加禁用自动更新辅助功能
- Add channel export and import with optional credentials / 添加渠道导出和导入功能，支持可选凭据

**Bug Fixes / 问题修复**

- Include model name in import duplicate detection to prevent overwrites / 导入去重检测中包含模型名称，防止覆盖
- Assign id to models on load so setDefaultModel works / 加载时为模型分配 id，修复设置默认模型功能

## v0.4.0

**New Features / 新功能**

- Add Ollama channel support with auto-detection / 添加 Ollama 频道支持，支持自动检测
- Add OpenAI/Gemini provider templates and fix channel import protocol inference / 添加 OpenAI/Gemini 服务商模板，修复频道导入协议推断

## v0.3.9

**New Features / 新功能**

- Add General channel type with API key auth / 添加通用频道类型，支持 API 密钥认证

## v0.3.8

**New Features / 新功能**

- Add OpenAI Responses message type support for OpenClaw / OpenClaw 添加 OpenAI Responses 消息类型支持

**Bug Fixes / 问题修复**

- Use bash instead of sh for OpenCode install command / OpenCode 安装命令使用 bash 替代 sh
- Fix ugly close button / 修复关闭按钮样式问题
- Reduce white splash screen / 减少白色闪屏
- Reduce UI jump glitch / 减少 UI 跳动问题
- Fix CSS build warning / 修复 CSS 构建警告

## v0.3.7

**New Features / 新功能**

- Add OpenClaw path configuration to system settings / 在系统设置中添加 OpenClaw 路径配置

**Bug Fixes / 问题修复**

- Auto-refresh UI after path save/reset / 路径保存/重置后自动刷新 UI

## v0.3.6

**Refactoring / 重构**

- Complete rewrite of Codex provider management with structured architecture / 完全重写 Codex 服务商管理，采用结构化架构
- Unify Codex Providers layout with OpenCode/OpenClaw / 统一 Codex 服务商布局与 OpenCode/OpenClaw 一致

**Documentation / 文档**

- Refactor AGENTS.md with progressive disclosure and split into docs/agents/ / 重构 AGENTS.md，采用渐进式披露并拆分到 docs/agents/

## v0.3.5

**New Features / 新功能**

- Auto-save providers like OpenClaw, remove Reset/Save buttons in OpenCode / OpenCode 中自动保存服务商（类似 OpenClaw），移除重置/保存按钮
- Add models support with multi-select channel import in OpenCode / OpenCode 中添加模型支持，支持多选频道导入
- Add Import from Channel with model protocol inference in OpenCode / OpenCode 中添加从频道导入功能，支持模型协议推断

**Bug Fixes / 问题修复**

- Correct baseURL field name and add /v1 for anthropic protocol in OpenCode / 修复 OpenCode 中 baseURL 字段名称并为 anthropic 协议添加 /v1

## v0.3.4

**New Features / 新功能**

- Validate default model before applying OpenClaw profile / 应用 OpenClaw 配置前验证默认模型
- Promote Import from Channel to provider-level operation in OpenClaw / OpenClaw 中将从频道导入提升为服务商级别操作
- Require at least one model when saving OpenClaw provider / 保存 OpenClaw 服务商时要求至少一个模型
- Add Exa and Context7 MCP presets with stdio/http variants / 添加 Exa 和 Context7 MCP 预设，支持 stdio/http 变体
- Auto-sync model display name when entering model ID in OpenClaw / OpenClaw 中输入模型 ID 时自动同步显示名称

**Bug Fixes / 问题修复**

- Isolate per-channel fetch state to fix infinite retry loop / 隔离每个频道的获取状态以修复无限重试循环

## v0.3.3

**New Features / 新功能**

- Add CLI Proxy API channel type support / 添加 CLI Proxy API 频道类型支持
- Add ChannelModelPicker for quick model import from channels / 添加 ChannelModelPicker 用于从频道快速导入模型

**Bug Fixes / 问题修复**

- Relax displayName validation to allow hyphen/underscore separators / 放宽 displayName 验证以允许连字符/下划线分隔符
- Fix specs page delete race condition and add error recovery / 修复 specs 页面删除竞态条件并添加错误恢复
- Fix OpenClaw profile apply policy / 修复 OpenClaw 配置应用策略

## v0.3.2

**New Features / 新功能**

- OpenClaw streaming settings support / OpenClaw 流式设置支持
- OpenClaw models providers more options / OpenClaw 模型服务商更多选项

**Bug Fixes / 问题修复**

- Fix OpenClaw apply mode / 修复 OpenClaw 应用模式

## v0.3.1

**New Features / 新功能**

- OpenClaw provider/model configuration support / OpenClaw 服务商/模型配置支持
- OpenClaw config improvements / OpenClaw 配置改进

## v0.3.0

**New Features / 新功能**

- Auto detect channel type / 自动检测频道类型
- Detect display name use droid official name as prefix / 检测显示名称时使用 Droid 官方名称作为前缀

**Bug Fixes / 问题修复**

- Add base url to dedup / 添加 baseUrl 到去重逻辑
- Fix isWindows detection / 修复 isWindows 检测

## v0.2.9

**Bug Fixes / 问题修复**

- Fix all platform tips for skipping login of droid / 修复所有平台跳过 Droid 登录的提示
- Fix i18n CN message of models.alreadyAddedForKey / 修复 models.alreadyAddedForKey 的中文翻译
- Fix fetch model action on copy/edit mode / 修复复制/编辑模式下获取模型的操作

## v0.2.8

**New Features / 新功能**

- Support custom config path for WSL / 支持 WSL 自定义配置路径 #10

## v0.2.7

**New Features / 新功能**

- Codex CLI config support / Codex CLI 配置支持
- [sub2api] Display remote group name for API keys / [sub2api] 显示远程分组名称

## v0.2.6

**New Features / 新功能**

- Universal multi models component for byok and channels / 通用多模型组件，支持 BYOK 和频道
- Add new preset mcp server exa to replace droid websearch / 添加新的预设 MCP 服务器 exa 替代 droid websearch

**Bug Fixes / 问题修复**

- Auto flush saveModels action #8 / 自动刷新 saveModels 操作 #8

## v0.2.5

**New Features / 新功能**

- Cmd/Ctrl + Shift + [ to switch to previous tab / Cmd/Ctrl + Shift + [ 切换到上一个标签页

**Bug Fixes / 问题修复**

- Fix session list not refreshing after deletion / 修复删除会话后列表不刷新的问题 #7

## v0.2.4

**New Features / 新功能**

- Support Cmd/Ctrl+1/2/3..0 to switch terminal / 支持 Cmd/Ctrl+1/2/3..0 切换终端
- Delete session / 删除会话
- Update check improvements and downloading progress / 更新检查改进和下载进度显示
- Use custom ActionButton and ActionDropdownMenuItem / 使用自定义 ActionButton 和 ActionDropdownMenuItem
- Allow Windows user specify custom terminal command / 允许 Windows 用户指定自定义终端命令

**Bug Fixes / 问题修复**

- Ensure locale is set for proper CJK character display / 确保设置区域以正确显示 CJK 字符
- Wrong selection active if IME active / 修复输入法激活时选择错误
- IME compatibility / 输入法兼容性修复

## v0.2.3

**New Features / 新功能**

- Ctrl/Cmd + W to close terminal tab / Ctrl/Cmd + W 关闭终端标签页
- Show toggle left sidebar button / 显示切换左侧边栏按钮
- Add Snippets on Terminal pages / 终端页面添加代码片段功能
- Default use directory name as Terminal name / 默认使用目录名作为终端名称

**Bug Fixes / 问题修复**

- Ctrl/Cmd+W only bind in Terminal page / Ctrl/Cmd+W 仅在终端页面绑定
- Allow empty derived terminal / 允许空的派生终端
- Big performance improvement for terminal loading / 终端加载性能大幅提升
- Update status checking / 更新状态检查
- Auto generate display name / 自动生成显示名称
- Rename terminal on Windows / 修复 Windows 下终端重命名
- Use windows custom config for github actions / GitHub Actions 使用 Windows 自定义配置

## v0.2.2

**Bug Fixes / 问题修复**

- Fix TERM/COLORTERM environment variable injection / 修复 TERM/COLORTERM 环境变量注入问题

## v0.2.1

**New Features / 新功能**

- Terminal support open derived sub window / 终端支持打开派生子窗口
- Support shift+enter on macOS and ctrl+shift+c/v on Windows/Linux / macOS 支持 shift+enter，Windows/Linux 支持 ctrl+shift+c/v

**Bug Fixes / 问题修复**

- Auto focus and selection while rename Terminal name / 重命名终端时自动聚焦和选中
- Allow use dot in model name / 允许模型名称中使用点号
- Terminal bottom style and model maxTokens step size / 修复终端底部样式和模型 maxTokens 步长
- Save and restore window state / 保存和恢复窗口状态
- Remove custom env to inherit system environment / 移除自定义环境变量以继承系统环境

## v0.2.0

**New Features / 新功能**

- Terminal support OSC 9 notifications / 终端支持 OSC 9 通知
- Use single button to toggle session list/grouped view / 使用单个按钮切换会话列表/分组视图
- Sessions hide empty groups / 会话隐藏空分组
- Use different indicators for Terminal active and notification / 终端活动和通知使用不同的指示器
- Terminal add copy-on-select / 终端添加选中即复制功能
- Fix left panel width / 修复左侧面板宽度

## v0.1.9

**New Features / 新功能**

- Terminal add reload and remove state control / 终端添加重新加载和移除状态控制
- Custom terminal font / 自定义终端字体
- Sessions support hiding empty / 会话支持隐藏空会话
- Terminal inject envs and add force dark mode / 终端注入环境变量并添加强制深色模式

## v0.1.8

**New Features / 新功能**

- Save and restore terminal status / 保存和恢复终端状态
- Embedded terminals support / 支持嵌入式终端
- More powerful session follow mode and toggle thinking expansion / 更强大的会话跟随模式，支持切换思考展开状态

## v0.1.7

**New Features / 新功能**

- Support droid sessions / 支持 Droid 会话

## v0.1.6

**New Features / 新功能**

- Copy spec full path / 复制规格完整路径
- Auto set displayName / 自动设置显示名称

## v0.1.5

**New Features / 新功能**

- Add tips about websearch tool-call issue if skip login / 添加跳过登录时 websearch 工具调用问题的提示
- Add environment variable conflict hinter / 添加环境变量冲突提示
- Use toast instead of confirm while check update / 检查更新时使用 toast 代替确认框

**Bug Fixes / 问题修复**

- Prevent the use of system model names / 禁止使用系统模型名称
- Add more special chars for droid display name / 为 Droid 显示名称添加更多特殊字符支持
- Fix scroll top if switch spec / 修复切换规格时滚动到顶部
- Fix wrong command in windows / 修复 Windows 下的错误命令
- Disable autoCorrect autoComplete autoCapitalize spellCheck / 禁用自动更正、自动完成、自动大写和拼写检查

## v0.1.4

**New Features / 新功能**

- Add OpenCode support for AI development / 添加 OpenCode 支持，用于 AI 开发
- Load and save OpenCode providers/auth to profiles / 加载和保存 OpenCode 服务商/认证到配置文件
- Click Spec title to rename / 点击规格标题可重命名
- Use resizable dialog for OpenCode provider / OpenCode 服务商使用可调整大小的对话框

**Bug Fixes / 问题修复**

- Fix window size and tab width issues / 修复窗口大小和标签宽度问题
- Fix spec render causing window overflow / 修复规格渲染导致窗口溢出
- Fix try skip login behavior changed / 修复尝试跳过登录行为变更

## v0.1.3

**New Features / 新功能**

- Support spec selection and edit mode / 支持规格选择和编辑模式
- Add hourly check update / 添加每小时检查更新
- Updater add release notes display / 更新器添加发布说明显示
- Support new-api OpenAI models detection / 支持 new-api OpenAI 模型检测

**Bug Fixes / 问题修复**

- Do not empty API URL if switch provider type / 切换服务商类型时不清空 API URL

## v0.1.2

**New Features / 新功能**

- Add MCP presets / 添加 MCP 预设
- MCP server management / MCP 服务器管理
- Add more Droid settings options / 添加更多 Droid 设置选项
- Disallow parentheses in alias/display name / 禁止在别名/显示名称中使用括号
- Auto-generate ID and index consistent with Factory Droid rules / 自动生成 ID 和索引，与 Factory Droid 规则一致

**Bug Fixes / 问题修复**

- Fix sub2api OpenAI models no longer append /v1 / 修复 sub2api OpenAI 模型不再追加 /v1
- Fix default fill maxOutputTokens / 修复默认填充 maxOutputTokens

## v0.1.1

**New Features / 新功能**

- Cloud session sync toggle / 云端会话同步开关
- Add installation instructions section / 添加安装说明区域
- Ensure display name uniqueness / 确保显示名称唯一性

**Bug Fixes / 问题修复**

- Fix default tab to droid / 修复默认标签页为 droid

## v0.1.0

**New Features / 新功能**

- Add about page, remove examples / 添加关于页面，移除示例
- Support sub2api antigravity platform / 支持 sub2api 的 antigravity 平台

**Bug Fixes / 问题修复**

- Fix style lint issues / 修复样式 lint 问题
- Fix text center alignment / 修复文本居中对齐
- Fix fetch all keys pagination issue / 修复获取所有密钥分页问题

## v0.0.9

**New Features / 新功能**

- Add tip for using /model to switch models / 添加使用 /model 切换模型的提示
- Support setting default model and mark current default / 支持设置默认模型并标记当前默认
- Enhance dialog drag functionality / 增强对话框拖拽功能

**Bug Fixes / 问题修复**

- Fix fetch keys issue / 修复获取密钥的问题
- Fix channel save path error (does not affect Droid settings) / 修复频道保存路径错误（不影响 Droid 设置）
- Fix losing changes when switching Droid tabs / 修复切换 Droid 标签页时丢失更改的问题
- Fix dark mode color issue when rendering code blocks / 修复渲染代码块时的深色模式颜色问题

## v0.0.8

**New Features / 新功能**

- Specs panel supports rename, delete, save as operations / Specs 面板支持重命名、删除、另存为操作

**Bug Fixes / 问题修复**

- Disable global context menu / 禁用全局右键菜单

## v0.0.7

**New Features / 新功能**

- Add Specs panel to view spec files in ~/.factory/specs directory / 新增 Specs 面板功能，支持查看 ~/.factory/specs 目录下的规格文件
- Support Markdown format rendering for spec file content / 支持 Markdown 格式渲染规格文件内容

## v0.0.6

**New Features / 新功能**

- Add skip login helper feature / 新增跳过登录辅助功能

**Bug Fixes / 问题修复**

- Fix binary upload issue / 修复二进制上传问题
- Fix Anthropic model fetch: third-party proxy services now support OpenAI-style Bearer token authentication / 修复 Anthropic 模型获取：第三方代理服务现支持 OpenAI 风格的 Bearer token 认证

## v0.0.5

**New Features / 新功能**

- Copy model feature / 复制模型功能
- Filter and batch delete feature / 筛选和批量删除功能
- Import/export configuration feature / 导入导出配置功能
- Add sub2api platform support / 新增 sub2api 平台支持
- Support selecting provider when adding models from channel / 从频道添加模型时支持选择服务商

**Bug Fixes / 问题修复**

- Fix codex/gemini platform support (gemini now only supports v1beta/models) / 修复 codex/gemini 平台支持（gemini 现仅支持 v1beta/models）
- Fix API path issue when no platform / 修复无平台时 API 路径问题
- Fix model scroll issue on import / 修复导入时模型滚动问题

## v0.0.4

**New Features / 新功能**

- Version check and upgrade prompt / 版本检查和升级提示
- Disable quick panel by default / 默认禁用快捷面板

**Bug Fixes / 问题修复**

- Fix model key uniqueness issue / 修复模型 key 唯一性问题
- Fix interface overflow layout issue / 修复界面溢出布局问题
- Fix unsaved confirmation prompt on switch / 修复切换时未保存确认提示
- Fix channel name mapping issue / 修复频道名称映射问题
