use std::{collections::HashSet, path::PathBuf};

use droidgear_core::{
    antigravity::AntigravityConfigSnapshot,
    antigravity_cli::{AntigravityCliStatus, AntigravityModelOption, AntigravityQuotaUsage},
    antigravity_mcp::AntigravityMcpServer,
    antigravity_sessions::AntigravitySessionSummary,
    channel::{ApiChannel, ChannelToken},
    claude_settings_files::ClaudeSettingsFileInfo,
    codex::CodexProfile,
    codex_auth_profiles::CodexAuthProfile,
    codex_sessions::CodexSessionSummary,
    copilot::{CopilotChannelSelection, CopilotProfile},
    droid_settings_files::SettingsFileInfo,
    dsh::DshProviderConfig,
    dsh_sessions::DshSessionSummary,
    factory_auth_profiles::AuthProfile,
    factory_settings::{CustomModel, MissionModelSettings, ModelInfo},
    hermes::HermesProfile,
    hermes_sessions::HermesSessionSummary,
    mcp::McpServer,
    minimax::{MinimaxConfig, MinimaxProvider},
    minimax_cli::MinimaxCliStatus,
    minimax_sessions::MinimaxSessionSummary,
    omp::{OmpCustomProviderEntry, OmpProfile},
    omp_sessions::OmpSessionSummary,
    openclaw::{OpenClawProfile, OpenClawSubAgent},
    opencode::OpenCodeProfile,
    paths::{EffectivePath, EffectivePaths},
    pi::PiProfile,
    pi_sessions::PiSessionSummary,
    pi_settings::PiSettingsStatus,
    pi_subscriptions::PiSubscriptionsStatus,
    session_export::{
        ExportableMessage, ExportableSession, SessionExportOptions, SessionExportRole,
        SessionExportSortOrder, SessionExportTool,
    },
    sessions::SessionSummary,
    specs::SpecFile,
    trusted_folders::TrustedFolder,
};
use serde_json::Value as JsonValue;

/// Number of rows in the Claude settings detail screen (grows with every
/// new editable field so `clamp_indices` keeps the cursor in range).
pub const CLAUDE_DETAIL_FIELD_COUNT: usize = 15;

/// Editable rows on the MiniMax provider screen before the model entries
/// are appended (Name, Kind, Enabled, API, Base URL, API Key).
pub const MINIMAX_PROVIDER_FIELD_COUNT: usize = 6;

/// Editable rows on the MiniMax model screen.
pub const MINIMAX_MODEL_FIELD_COUNT: usize = 9;

/// Editable rows on the MiniMax runtime screen (defaultModel,
/// defaultModelVariant, permissionMode, minimaxModelSource).
pub const MINIMAX_RUNTIME_FIELD_COUNT: usize = 4;

/// Editable rows on the Antigravity CLI Settings screen.
pub const ANTIGRAVITY_CLI_FIELD_COUNT: usize = 18;

/// Editable rows on the Antigravity Desktop Settings screen.
pub const ANTIGRAVITY_DESKTOP_FIELD_COUNT: usize = 6;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Main,
    FeatureList,
    Paths,
    DroidSettingsFiles,
    TrustedFolders,
    Factory,
    FactoryModel,
    Mcp,
    McpServer,
    McpArgs,
    McpKeyValues,
    ClaudeSettings,
    ClaudeSettingsDetail,
    Codex,
    CodexProfile,
    CodexProvider,
    OpenCode,
    OpenCodeProfile,
    OpenCodeProvider,
    OpenCodeModel,
    OpenClaw,
    OpenClawProfile,
    OpenClawProvider,
    OpenClawModel,
    OpenClawHelpers,
    OpenClawSubagents,
    OpenClawSubagentDetail,
    Pi,
    PiSubscriptions,
    PiProfile,
    PiProvider,
    PiModel,
    Omp,
    OmpProfile,
    OmpProviders,
    OmpProvider,
    OmpSessions,
    DshDesktop,
    DshWeb,
    DshProvider,
    DshModel,
    DshConfig,
    DshSessions,
    Hermes,
    HermesProfile,
    HermesSessions,
    HermesProvider,
    Sessions,
    Specs,
    Channels,
    ChannelsEdit,
    Missions,
    FactoryAuth,
    CodexAuth,
    CodexSessions,
    Copilot,
    PiSessions,
    Minimax,
    MinimaxProvider,
    MinimaxModel,
    MinimaxRuntime,
    MinimaxSessions,
    MinimaxCli,
    AntigravityConfig,
    AntigravityDesktop,
    AntigravityWorkspaces,
    AntigravityPermissions,
    AntigravityMcp,
    AntigravitySessions,
    AntigravityCli,
    SessionExport,
    SessionBatchExport,
}

#[derive(Debug, Clone)]
pub struct Toast {
    pub message: String,
    pub is_error: bool,
}

#[derive(Debug, Clone)]
pub enum Modal {
    Confirm {
        message: String,
        action: ConfirmAction,
    },
    Input {
        title: String,
        value: String,
        cursor: usize,
        is_secret: bool,
        action: InputAction,
    },
    Select {
        title: String,
        options: Vec<String>,
        index: usize,
        action: SelectAction,
    },
    MultiSelect {
        title: String,
        options: Vec<String>,
        selected: Vec<bool>,
        index: usize,
        action: SelectAction,
    },
}

#[derive(Debug, Clone)]
pub enum ConfirmAction {
    Quit,
    PathsResetKey {
        key: String,
    },
    ClaudeSettingsApply {
        name: String,
    },
    ClaudeSettingsDelete {
        name: String,
    },
    ClaudeSettingsDiscardDetail,
    CodexApply {
        id: String,
    },
    CodexApplyConflict {
        id: String,
    },
    CodexDelete {
        id: String,
    },
    CopilotApply {
        id: String,
    },
    CopilotDelete {
        id: String,
    },
    CodexDeleteProvider {
        profile_id: String,
        provider_id: String,
    },
    OpenCodeApply {
        id: String,
    },
    OpenCodeDelete {
        id: String,
    },
    OpenCodeDeleteProvider {
        profile_id: String,
        provider_id: String,
    },
    OpenCodeDeleteModel {
        profile_id: String,
        provider_id: String,
        model_id: String,
    },
    OpenClawApply {
        id: String,
    },
    OpenClawDelete {
        id: String,
    },
    OpenClawDeleteProvider {
        profile_id: String,
        provider_id: String,
    },
    OpenClawDeleteModel {
        profile_id: String,
        provider_id: String,
        model_index: usize,
    },
    McpAddBaizhi,
    McpToggle {
        name: String,
        disabled: bool,
    },
    McpDelete {
        name: String,
    },
    FactorySetDefaultModel {
        model_id: String,
    },
    FactoryDeleteModel {
        index: usize,
    },
    SessionDelete {
        path: String,
    },
    CodexSessionDelete {
        path: String,
    },
    PiSessionDelete {
        path: String,
    },
    SpecDelete {
        path: String,
    },
    ChannelDelete {
        id: String,
    },
    OpenClawSubagentDelete {
        id: String,
    },
    OpenClawSubagentToggleAllow {
        id: String,
    },
    PiApply {
        id: String,
    },
    PiClearDefaults,
    PiLogoutSubscription {
        provider_id: String,
    },
    PiDelete {
        id: String,
    },
    PiDeleteProvider {
        profile_id: String,
        provider_id: String,
    },
    PiDeleteModel {
        profile_id: String,
        provider_id: String,
        model_index: usize,
    },
    OmpApply {
        id: String,
    },
    OmpDelete {
        id: String,
    },
    OmpDeleteCustomProvider {
        provider_id: String,
    },
    DshDeleteProvider {
        provider_id: String,
    },
    DshDeleteModel {
        provider_id: String,
        model_index: usize,
    },
    DshSessionDelete {
        path: String,
    },
    OmpSessionDelete {
        path: String,
    },
    HermesApply {
        id: String,
    },
    HermesDelete {
        id: String,
    },
    HermesDeleteModel {
        id: String,
        model_index: usize,
    },
    FactoryAuthSwitch {
        name: String,
    },
    FactoryAuthDelete {
        name: String,
    },
    CodexAuthSwitch {
        name: String,
    },
    CodexAuthConflictSwitch {
        name: String,
    },
    CodexAuthDelete {
        name: String,
    },
    CodexAuthOverwrite {
        name: String,
        label: String,
    },
    TrustedFolderDelete {
        path: String,
    },
    TrustedFoldersDelete {
        paths: Vec<String>,
    },
    OmpTestAll,
    MinimaxDeleteProvider {
        provider_id: String,
    },
    MinimaxDeleteModel {
        provider_id: String,
        model_id: String,
    },
    AntigravityDeleteWorkspace {
        path: String,
    },
    AntigravityDeletePermission {
        bucket: String,
        rule: String,
    },
    AntigravityDeleteMcp {
        name: String,
    },
}

#[derive(Debug, Clone)]
pub enum InputAction {
    PathsSetKey {
        key: String,
    },
    ClaudeSettingsCreateFile,
    ClaudeSettingsDuplicate {
        name: String,
    },
    ClaudeSettingsEditField {
        field_index: usize,
    },
    ClaudeSettingsImportApiKey {
        channel_id: String,
    },
    TrustedFolderAdd,
    CodexCreateProfile,
    CopilotCreateProfile,
    CopilotDuplicate {
        id: String,
    },
    CopilotImportApiKey {
        profile_id: String,
        channel: ApiChannel,
    },
    CodexDuplicate {
        id: String,
    },
    CodexSetProfileName {
        id: String,
    },
    CodexSetProfileDescription {
        id: String,
    },
    CodexSetProfileModel {
        id: String,
    },
    CodexSetProfileApiKey {
        id: String,
    },
    CodexAddProvider {
        id: String,
    },
    CodexSetProviderName {
        profile_id: String,
        provider_id: String,
    },
    CodexSetProviderBaseUrl {
        profile_id: String,
        provider_id: String,
    },
    CodexSetProviderApiKey {
        profile_id: String,
        provider_id: String,
    },
    CodexSetProviderModel {
        profile_id: String,
        provider_id: String,
    },
    CodexSetProviderContextWindow {
        profile_id: String,
        provider_id: String,
    },
    CodexSetProviderAutoCompactLimit {
        profile_id: String,
        provider_id: String,
    },
    OpenCodeCreateProfile,
    OpenCodeDuplicate {
        id: String,
    },
    OpenCodeSetProfileName {
        id: String,
    },
    OpenCodeSetProfileDescription {
        id: String,
    },
    OpenCodeAddProvider {
        profile_id: String,
    },
    OpenCodeSetProviderName {
        profile_id: String,
        provider_id: String,
    },
    OpenCodeSetProviderNpm {
        profile_id: String,
        provider_id: String,
    },
    OpenCodeSetProviderBaseUrl {
        profile_id: String,
        provider_id: String,
    },
    OpenCodeSetProviderApiKey {
        profile_id: String,
        provider_id: String,
    },
    OpenCodeSetProviderTimeout {
        profile_id: String,
        provider_id: String,
    },
    OpenCodeAddModel {
        profile_id: String,
        provider_id: String,
    },
    OpenCodeSetModelName {
        profile_id: String,
        provider_id: String,
        model_id: String,
    },
    OpenCodeSetModelContextLimit {
        profile_id: String,
        provider_id: String,
        model_id: String,
    },
    OpenCodeSetModelOutputLimit {
        profile_id: String,
        provider_id: String,
        model_id: String,
    },
    OpenClawCreateProfile,
    OpenClawDuplicate {
        id: String,
    },
    OpenClawSetProfileName {
        id: String,
    },
    OpenClawSetProfileDescription {
        id: String,
    },
    OpenClawAddProvider {
        profile_id: String,
    },
    OpenClawSetProviderBaseUrl {
        profile_id: String,
        provider_id: String,
    },
    OpenClawSetProviderApiKey {
        profile_id: String,
        provider_id: String,
    },
    OpenClawAddModel {
        profile_id: String,
        provider_id: String,
    },
    OpenClawSetModelId {
        profile_id: String,
        provider_id: String,
        model_index: usize,
    },
    OpenClawSetModelName {
        profile_id: String,
        provider_id: String,
        model_index: usize,
    },
    OpenClawSetModelContextWindow {
        profile_id: String,
        provider_id: String,
        model_index: usize,
    },
    OpenClawSetModelMaxTokens {
        profile_id: String,
        provider_id: String,
        model_index: usize,
    },
    OpenClawSetBlockStreamingMinChars {
        profile_id: String,
    },
    OpenClawSetBlockStreamingMaxChars {
        profile_id: String,
    },
    OpenClawSetBlockStreamingIdleMs {
        profile_id: String,
    },
    FactoryDraftSetBaseUrl,
    FactoryDraftSetApiKey,
    FactoryDraftSetModel,
    FactoryDraftSetDisplayName,
    FactoryDraftSetMaxOutputTokens,
    FactoryDraftSetExtraArgs,
    FactoryDraftSetExtraHeaders,
    McpCreateServer,
    McpDraftSetName,
    McpDraftSetCommand,
    McpDraftSetUrl,
    McpArgsAdd,
    McpArgsEdit {
        index: usize,
    },
    McpKeyValueAdd {
        mode: McpKeyValuesMode,
    },
    McpKeyValueEdit {
        mode: McpKeyValuesMode,
        index: usize,
    },
    ChannelsDraftSetName,
    ChannelsDraftSetBaseUrl,
    ChannelsDraftSetUsername,
    ChannelsDraftSetPassword,
    ChannelsDraftSetApiKey,
    OpenClawSubagentCreate,
    OpenClawSubagentSetName {
        id: String,
    },
    OpenClawSubagentSetEmoji {
        id: String,
    },
    OpenClawSubagentSetPrimaryModel {
        id: String,
    },
    OpenClawSubagentSetWorkspace {
        id: String,
    },
    PiCreateProfile,
    PiDuplicate {
        id: String,
    },
    PiSetProfileName {
        id: String,
    },
    PiSetProfileDescription {
        id: String,
    },
    PiAddProvider {
        profile_id: String,
    },
    PiSetProviderBaseUrl {
        profile_id: String,
        provider_id: String,
    },
    PiSetProviderApiKey {
        profile_id: String,
        provider_id: String,
    },
    PiAddModel {
        profile_id: String,
        provider_id: String,
    },
    PiSetModelId {
        profile_id: String,
        provider_id: String,
        model_index: usize,
    },
    PiSetModelName {
        profile_id: String,
        provider_id: String,
        model_index: usize,
    },
    PiSetModelContextWindow {
        profile_id: String,
        provider_id: String,
        model_index: usize,
    },
    PiSetModelMaxTokens {
        profile_id: String,
        provider_id: String,
        model_index: usize,
    },
    PiSetModelCost {
        profile_id: String,
        provider_id: String,
        model_index: usize,
    },
    PiSetModelType {
        profile_id: String,
        provider_id: String,
        model_index: usize,
    },
    PiSetModelApi {
        profile_id: String,
        provider_id: String,
        model_index: usize,
    },
    PiSetModelBaseUrl {
        profile_id: String,
        provider_id: String,
        model_index: usize,
    },
    PiSetModelInputLimits {
        profile_id: String,
        provider_id: String,
        model_index: usize,
    },
    PiSetModelPromptCache {
        profile_id: String,
        provider_id: String,
        model_index: usize,
    },
    PiSetModelSamplingParams {
        profile_id: String,
        provider_id: String,
        model_index: usize,
    },
    PiSetProviderName {
        profile_id: String,
        provider_id: String,
    },
    PiSetDefaultProvider,
    PiSetDefaultModel,
    PiSetDefaultThinkingLevel,
    PiSaveSubscriptionApiKey {
        provider_id: String,
    },
    OmpCreateProfile,
    OmpDuplicate {
        id: String,
    },
    OmpUpdateProfileName,
    OmpUpdateProfileDescription,
    OmpUpdateModelRole {
        role: String,
    },
    OmpUpdateDefaultThinkingLevel,
    OmpUpdateModelPresets,
    OmpSetCustomProviderTransport {
        provider_id: String,
    },
    OmpSetCustomProviderModels {
        provider_id: String,
    },
    OmpCreateCustomProvider,
    OmpSetCustomProviderBaseUrl {
        provider_id: String,
    },
    OmpSetCustomProviderApi {
        provider_id: String,
    },
    OmpSetCustomProviderApiKey {
        provider_id: String,
    },
    OmpImportCustomProviderApiKey {
        provider_id: String,
    },
    DshAddProvider,
    DshAddProviderFromChannel,
    /// Store/clear the official DeepSeek API key in `.credentials.yaml`.
    DshSetOfficialApiKey,
    DshSetProviderDisplayName {
        provider_id: String,
    },
    DshSetProviderBaseUrl {
        provider_id: String,
    },
    DshSetProviderApiKeyEnv {
        provider_id: String,
    },
    DshSetProviderApiKey {
        provider_id: String,
    },
    /// Route default pi-ai thinking level (`providers.<id>.reasoning`).
    DshSetProviderReasoning {
        provider_id: String,
    },
    DshImportSetApiKey {
        provider_id: String,
    },
    DshAddModel {
        provider_id: String,
    },
    DshSetModelId {
        provider_id: String,
        model_index: usize,
    },
    DshSetModelName {
        provider_id: String,
        model_index: usize,
    },
    DshSetModelContextWindow {
        provider_id: String,
        model_index: usize,
    },
    DshSetModelMaxTokens {
        provider_id: String,
        model_index: usize,
    },
    /// Write one top-level field of a composed DSH config entry.
    DshConfigSetField {
        entry_id: String,
        field_name: String,
        kind: String,
    },
    HermesCreateProfile,
    HermesDuplicate {
        id: String,
    },
    HermesSetProfileName {
        id: String,
    },
    HermesSetProfileDescription {
        id: String,
    },
    HermesSetModelName {
        id: String,
        model_index: usize,
    },
    HermesSetModelDefault {
        id: String,
        model_index: usize,
    },
    HermesSetModelProvider {
        id: String,
        model_index: usize,
    },
    HermesSetModelBaseUrl {
        id: String,
        model_index: usize,
    },
    HermesSetModelApiKey {
        id: String,
        model_index: usize,
    },
    PiImportSetApiKey {
        profile_id: String,
        provider_id: String,
    },
    PiAddProviderFromChannel {
        profile_id: String,
    },
    HermesImportSetApiKey {
        id: String,
        model_index: usize,
    },
    FactoryAuthSaveProfile,
    FactoryAuthRename {
        name: String,
    },
    DroidSettingsLink,
    CodexAuthSaveProfile,
    CodexAuthRename {
        name: String,
    },
    MinimaxCreateProvider,
    MinimaxDuplicateProvider {
        provider_id: String,
    },
    MinimaxSetProviderName,
    MinimaxSetProviderKind,
    MinimaxSetProviderBaseUrl,
    MinimaxSetProviderApiKey,
    MinimaxAddModel {
        provider_id: String,
    },
    MinimaxSetModelId {
        provider_id: String,
        model_id: String,
    },
    MinimaxSetModelName {
        provider_id: String,
        model_id: String,
    },
    MinimaxSetModelContextLimit {
        provider_id: String,
        model_id: String,
    },
    MinimaxSetModelOutputLimit {
        provider_id: String,
        model_id: String,
    },
    MinimaxSetModelModalities {
        provider_id: String,
        model_id: String,
    },
    MinimaxSetModelEffortOptions {
        provider_id: String,
        model_id: String,
    },
    MinimaxSetRuntimeDefaultModelVariant,
    MinimaxImportProviderApiKey {
        provider_id: Option<String>,
    },
    AntigravitySetCliField {
        field: String,
    },
    AntigravitySetDesktopRemoteHost,
    AntigravityAddWorkspace,
    AntigravityAddPermission {
        bucket: String,
    },
    AntigravityAddMcpStdio,
    AntigravityAddMcpHttp,
    SessionExportSetKeyword,
    SessionExportSelectRecentTurns,
    SessionExportSelectRecentMessages,
    SessionExportWriteFile,
    SessionBatchExportSetKeyword,
    SessionBatchExportSelectRecentSessions,
    SessionBatchExportSetRecentTurns,
    SessionBatchExportWriteDir,
}

#[derive(Debug, Clone)]
pub enum SelectAction {
    GoToNav,
    CopilotImportChannel {
        profile_id: String,
        channels: Vec<ApiChannel>,
    },
    CopilotImportToken {
        profile_id: String,
        channel: ApiChannel,
        tokens: Vec<ChannelToken>,
    },
    CopilotImportProtocol {
        profile_id: String,
        selection: CopilotChannelSelection,
    },
    CopilotImportModel {
        profile_id: String,
        selection: CopilotChannelSelection,
        models: Vec<ModelInfo>,
    },
    ClaudeSettingsSetModel {
        field_index: usize,
    },
    ClaudeSettingsSetReasoningEffort,
    ClaudeSettingsSetThinkingMode,
    ClaudeSettingsSetPermissionsDefaultMode,
    ClaudeSettingsSetDisableBypass,
    ClaudeSettingsImportChannel,
    ClaudeSettingsImportToken,
    ClaudeSettingsImportModel,
    CodexSetProfileModelProvider {
        id: String,
    },
    CodexSetProfileAuthProfile {
        id: String,
    },
    CodexSetProfileReasoningEffort {
        id: String,
    },
    CodexSetProviderWireApi {
        profile_id: String,
        provider_id: String,
    },
    CodexSetProviderReasoningEffort {
        profile_id: String,
        provider_id: String,
    },
    CodexSessionSetProvider {
        path: String,
    },
    OpenCodeImportProviders {
        id: String,
    },
    OpenClawSetDefaultModel {
        id: String,
    },
    OpenClawAddFailoverModel {
        id: String,
    },
    OpenClawSetProviderApiType {
        profile_id: String,
        provider_id: String,
    },
    OpenClawSetBlockStreamingDefault {
        id: String,
    },
    OpenClawSetBlockStreamingBreak {
        id: String,
    },
    OpenClawSetTelegramChunkMode {
        id: String,
    },
    FactoryDraftSetProvider,
    FactorySaveFavorites,
    FactoryDraftSetReasoningEffort,
    FactoryDraftSetReasoningFormat,
    McpDraftSetType,
    ChannelsDraftSetType,
    OpenClawSubagentSetToolsProfile {
        id: String,
    },
    MissionsSetWorkerModel,
    MissionsSetWorkerReasoningEffort,
    MissionsSetValidationWorkerModel,
    MissionsSetValidationWorkerReasoningEffort,
    PiSetProviderApi {
        profile_id: String,
        provider_id: String,
    },
    PiPickSubscriptionModelDefault {
        provider_id: String,
    },
    PiImportFromChannel {
        profile_id: String,
        provider_id: String,
    },
    PiImportSetToken {
        profile_id: String,
        provider_id: String,
    },
    PiImportToggleModel {
        profile_id: String,
        provider_id: String,
    },
    PiAddProviderFromChannel {
        profile_id: String,
        provider_id: String,
    },
    OmpImportCustomProviderFromChannel {
        provider_id: String,
    },
    OmpImportCustomProviderModels {
        provider_id: String,
    },
    DshSetProviderApi {
        provider_id: String,
    },
    DshImportFromChannel {
        provider_id: String,
    },
    DshImportToggleModel {
        provider_id: String,
    },
    DshAddFetchedModels {
        provider_id: String,
    },
    /// Pick the pi-ai input modalities of one model (`text` / `text+image`).
    DshSetModelInput {
        provider_id: String,
        model_index: usize,
    },
    HermesImportFromChannel {
        profile_id: String,
        model_index: usize,
    },
    HermesSetProfileReasoningEffort {
        id: String,
    },
    /// Pick a boolean/enum value for one DSH config field.
    DshConfigSetField {
        entry_id: String,
        field_name: String,
        kind: String,
    },
    MinimaxSetProviderEnabled {
        provider_id: String,
    },
    MinimaxSetProviderApi {
        provider_id: String,
    },
    MinimaxSetModelEnabled {
        provider_id: String,
        model_id: String,
    },
    MinimaxSetModelReasoning {
        provider_id: String,
        model_id: String,
    },
    MinimaxSetModelToolCall {
        provider_id: String,
        model_id: String,
    },
    MinimaxSetRuntimeDefaultModel,
    MinimaxSetRuntimePermissionMode,
    MinimaxSetRuntimeModelSource,
    /// Import a provider from a channel; None creates a new provider.
    MinimaxImportProviderFromChannel {
        provider_id: Option<String>,
    },
    MinimaxImportProviderModels {
        provider_id: Option<String>,
    },
    AntigravitySelectCliField {
        field: String,
    },
    AntigravitySelectDesktopField {
        field: String,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpKeyValuesMode {
    Env,
    Headers,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenClawProfileFocus {
    Fields,
    Failover,
    Providers,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CodexDetailFocus {
    Fields,
    Providers,
}

/// Which pane of the DSH configuration screen receives Up/Down and Enter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DshConfigFocus {
    Entries,
    Fields,
}

/// Result slot filled by the background DSH configuration reader.
pub type DshConfigRefreshSlot = std::sync::Arc<
    std::sync::Mutex<Option<Result<droidgear_core::dsh_config::DshConfigSnapshot, String>>>,
>;

#[derive(Debug, Clone)]
pub struct TuiSessionExportState {
    pub origin_screen: Screen,
    pub session: ExportableSession,
    pub selected_indices: HashSet<usize>,
    pub cursor: usize,
    pub sort_order: SessionExportSortOrder,
    pub keyword: String,
    pub role_filter: Option<SessionExportRole>,
    pub include_metadata: bool,
    pub include_thinking: bool,
    pub include_tools: bool,
    pub include_timestamps: bool,
    pub only_active: bool,
}

impl TuiSessionExportState {
    pub fn new(origin_screen: Screen, session: ExportableSession) -> Self {
        let selected_indices = session
            .messages
            .iter()
            .filter(|m| m.is_active)
            .map(|m| m.index)
            .collect();
        Self {
            origin_screen,
            session,
            selected_indices,
            cursor: 0,
            sort_order: SessionExportSortOrder::Asc,
            keyword: String::new(),
            role_filter: None,
            include_metadata: false,
            include_thinking: false,
            include_tools: false,
            include_timestamps: true,
            only_active: true,
        }
    }

    pub fn filter_options(&self) -> SessionExportOptions {
        SessionExportOptions {
            selected_indices: None,
            sort_order: self.sort_order,
            include_metadata: self.include_metadata,
            include_thinking: self.include_thinking,
            include_tools: self.include_tools,
            include_timestamps: self.include_timestamps,
            only_active: self.only_active,
            roles: self.role_filter.map(|r| vec![r]),
            keyword: (!self.keyword.trim().is_empty()).then(|| self.keyword.clone()),
            recent_turns: None,
            recent_messages: None,
        }
    }

    pub fn render_options(&self) -> SessionExportOptions {
        let mut selected: Vec<u32> = self.selected_indices.iter().map(|&i| i as u32).collect();
        selected.sort_unstable();
        SessionExportOptions {
            selected_indices: Some(selected),
            ..self.filter_options()
        }
    }

    pub fn displayed_messages(&self) -> Vec<&ExportableMessage> {
        let opts = self.filter_options();
        let mut msgs: Vec<&ExportableMessage> = self
            .session
            .filtered_indices(&opts)
            .into_iter()
            .map(|idx| &self.session.messages[idx])
            .collect();
        if self.sort_order == SessionExportSortOrder::Desc {
            msgs.reverse();
        }
        msgs
    }

    pub fn exported_count(&self) -> usize {
        self.session
            .resolve_export_messages(&self.render_options())
            .len()
    }
}

#[derive(Debug, Clone)]
pub struct TuiBatchSessionItem {
    pub uid: String,
    pub key: String,
    pub source: Option<String>,
    pub title: String,
    pub project: String,
    pub model: String,
    pub modified_at: f64,
    pub is_empty: bool,
    pub search_text: String,
}

#[derive(Debug, Clone)]
pub struct TuiSessionBatchExportState {
    pub origin_screen: Screen,
    pub tool: SessionExportTool,
    pub items: Vec<TuiBatchSessionItem>,
    pub selected_uids: HashSet<String>,
    pub cursor: usize,
    pub keyword: String,
    pub project_filter: Option<String>,
    pub model_filter: Option<String>,
    pub source_filter: Option<String>,
    pub hide_empty: bool,
    pub sort_order: SessionExportSortOrder,
    pub role_filter: Option<SessionExportRole>,
    pub include_metadata: bool,
    pub include_thinking: bool,
    pub include_tools: bool,
    pub include_timestamps: bool,
    pub only_active: bool,
    pub recent_turns: Option<u32>,
}

impl TuiSessionBatchExportState {
    pub fn new(
        origin_screen: Screen,
        tool: SessionExportTool,
        items: Vec<TuiBatchSessionItem>,
    ) -> Self {
        let selected_uids = items
            .iter()
            .filter(|i| !i.is_empty)
            .map(|i| i.uid.clone())
            .collect();
        Self {
            origin_screen,
            tool,
            items,
            selected_uids,
            cursor: 0,
            keyword: String::new(),
            project_filter: None,
            model_filter: None,
            source_filter: None,
            hide_empty: true,
            sort_order: SessionExportSortOrder::Asc,
            role_filter: None,
            include_metadata: false,
            include_thinking: false,
            include_tools: false,
            include_timestamps: true,
            only_active: true,
            recent_turns: None,
        }
    }

    pub fn filtered_items(&self) -> Vec<&TuiBatchSessionItem> {
        let needle = self.keyword.trim().to_lowercase();
        self.items
            .iter()
            .filter(|item| {
                if self.hide_empty && item.is_empty {
                    return false;
                }
                if let Some(ref proj) = self.project_filter {
                    if &item.project != proj {
                        return false;
                    }
                }
                if let Some(ref model) = self.model_filter {
                    if &item.model != model {
                        return false;
                    }
                }
                if let Some(ref src) = self.source_filter {
                    if item.source.as_deref() != Some(src.as_str()) {
                        return false;
                    }
                }
                needle.is_empty() || item.search_text.contains(&needle)
            })
            .collect()
    }
}

#[derive(Debug, Clone)]
pub struct App {
    pub home_dir: PathBuf,

    pub screen: Screen,
    pub should_quit: bool,

    pub nav_index: usize,
    pub feature_index: usize,
    pub favorite_agents: Vec<String>,
    pub modal_filter: String,

    pub toast: Option<Toast>,
    pub modal: Option<Modal>,

    pub paths: Option<EffectivePaths>,
    pub paths_index: usize,

    pub droid_settings_files: Vec<SettingsFileInfo>,
    pub droid_settings_files_index: usize,

    pub trusted_folders: Vec<TrustedFolder>,
    pub trusted_folders_index: usize,
    pub trusted_folders_selected: HashSet<String>,

    pub custom_models: Vec<CustomModel>,
    pub model_favorites: Vec<String>,
    pub factory_default_model_id: Option<String>,
    pub factory_models_index: usize,
    pub factory_edit_index: Option<usize>,
    pub factory_draft: Option<CustomModel>,
    pub factory_model_field_index: usize,

    pub mcp_servers: Vec<McpServer>,
    pub mcp_index: usize,
    pub mcp_edit_original_name: Option<String>,
    pub mcp_edit_draft: Option<McpServer>,
    pub mcp_edit_field_index: usize,
    pub mcp_args_index: usize,
    pub mcp_kv_mode: McpKeyValuesMode,
    pub mcp_kv_index: usize,

    pub claude_files: Vec<ClaudeSettingsFileInfo>,
    pub claude_index: usize,
    pub claude_detail_name: Option<String>,
    pub claude_detail_json: Option<JsonValue>,
    pub claude_detail_field_index: usize,
    /// Whether the detail view has unsaved edits (mirrors the GUI's hasChanges).
    pub claude_detail_dirty: bool,
    /// Pending channel-import values, filled by the import flow in modal.rs.
    pub claude_import_pending_base_url: Option<String>,
    pub claude_import_pending_api_key: Option<String>,
    pub claude_import_pending_platform: Option<String>,

    pub codex_profiles: Vec<CodexProfile>,
    pub codex_active_id: Option<String>,
    pub codex_index: usize,
    pub codex_detail_id: Option<String>,
    pub codex_detail: Option<CodexProfile>,
    pub codex_detail_focus: CodexDetailFocus,
    pub codex_detail_field_index: usize,
    pub codex_detail_provider_ids: Vec<String>,
    pub codex_detail_provider_index: usize,
    pub codex_provider_id: Option<String>,
    pub codex_provider_field_index: usize,

    pub opencode_profiles: Vec<OpenCodeProfile>,
    pub opencode_active_id: Option<String>,
    pub opencode_index: usize,
    pub opencode_detail_id: Option<String>,
    pub opencode_detail: Option<OpenCodeProfile>,
    pub opencode_detail_focus: CodexDetailFocus,
    pub opencode_detail_field_index: usize,
    pub opencode_detail_provider_ids: Vec<String>,
    pub opencode_detail_provider_index: usize,
    pub opencode_provider_id: Option<String>,
    pub opencode_provider_focus: CodexDetailFocus,
    pub opencode_provider_field_index: usize,
    pub opencode_provider_model_ids: Vec<String>,
    pub opencode_provider_model_index: usize,
    pub opencode_model_id: Option<String>,
    pub opencode_model_field_index: usize,

    pub openclaw_profiles: Vec<OpenClawProfile>,
    pub openclaw_active_id: Option<String>,
    pub openclaw_index: usize,
    pub openclaw_detail_id: Option<String>,
    pub openclaw_detail: Option<OpenClawProfile>,
    pub openclaw_detail_focus: OpenClawProfileFocus,
    pub openclaw_detail_field_index: usize,
    pub openclaw_detail_failover_index: usize,
    pub openclaw_detail_provider_ids: Vec<String>,
    pub openclaw_detail_provider_index: usize,
    pub openclaw_provider_id: Option<String>,
    pub openclaw_provider_focus: CodexDetailFocus,
    pub openclaw_provider_field_index: usize,
    pub openclaw_provider_model_index: usize,
    pub openclaw_model_field_index: usize,
    pub openclaw_helpers_field_index: usize,

    pub openclaw_subagents: Vec<OpenClawSubAgent>,
    pub openclaw_subagents_index: usize,
    pub openclaw_subagent_detail: Option<OpenClawSubAgent>,
    pub openclaw_subagent_field_index: usize,

    pub pi_profiles: Vec<PiProfile>,
    pub pi_active_id: Option<String>,
    pub pi_index: usize,
    pub pi_settings: Option<PiSettingsStatus>,
    pub pi_subscriptions: Option<PiSubscriptionsStatus>,
    pub pi_subscription_index: usize,
    pub pi_detail_id: Option<String>,
    pub pi_detail: Option<PiProfile>,
    pub pi_detail_field_index: usize,
    pub pi_provider_index: usize,
    pub pi_provider_field_index: usize,
    pub pi_model_index: usize,
    pub pi_model_field_index: usize,

    pub omp_profiles: Vec<OmpProfile>,
    pub omp_active_id: Option<String>,
    pub omp_index: usize,
    pub omp_detail_id: Option<String>,
    pub omp_detail: Option<OmpProfile>,
    pub omp_detail_field_index: usize,
    pub omp_custom_providers: Vec<OmpCustomProviderEntry>,
    pub omp_provider_index: usize,
    pub omp_provider_id: Option<String>,
    pub omp_provider_field_index: usize,
    pub omp_sessions: Vec<OmpSessionSummary>,
    pub omp_sessions_index: usize,

    pub dsh_providers: Vec<(String, DshProviderConfig)>,
    pub dsh_credentials: std::collections::HashMap<String, String>,
    /// Credential ref backing the official `deepseek-official` route
    /// (`llm-deepseek.config.apiKeyEnv`), resolved from the composed config.
    pub dsh_official_api_key_env: String,
    /// Whether `.credentials.yaml` carries a value for that ref.
    pub dsh_official_api_key_configured: bool,
    /// Official profile this screen manages; set when the desktop/web page
    /// is opened from the feature list.
    pub dsh_active_profile: Option<String>,
    pub dsh_index: usize,
    pub dsh_provider_id: Option<String>,
    pub dsh_provider_field_index: usize,
    pub dsh_model_index: usize,
    pub dsh_model_field_index: usize,
    pub dsh_config_snapshot: Option<droidgear_core::dsh_config::DshConfigSnapshot>,
    pub dsh_config_index: usize,
    pub dsh_config_expanded: HashSet<String>,
    pub dsh_config_focus: DshConfigFocus,
    pub dsh_config_field_index: usize,
    pub dsh_config_loading: bool,
    pub dsh_config_refresh_slot: Option<DshConfigRefreshSlot>,
    /// Pending models fetched from a provider (for fetch multi-select flow)
    pub dsh_fetch_pending_models: Option<Vec<droidgear_core::dsh::DshModel>>,
    /// Temporary state used during Dsh "import from channel" flow in TUI
    pub dsh_import_pending_provider_id: Option<String>,
    pub dsh_import_pending_base_url: Option<String>,
    pub dsh_import_pending_api_key: Option<String>,
    pub dsh_import_pending_api_type: Option<String>,
    pub dsh_import_pending_models: Option<Vec<droidgear_core::factory_settings::ModelInfo>>,
    pub dsh_sessions: Vec<DshSessionSummary>,
    pub dsh_sessions_index: usize,

    pub hermes_profiles: Vec<HermesProfile>,
    pub hermes_active_id: Option<String>,
    pub hermes_index: usize,
    pub hermes_detail_id: Option<String>,
    pub hermes_detail: Option<HermesProfile>,
    pub hermes_detail_field_index: usize,
    /// 当前编辑的模型配置条目下标（HermesProvider 屏幕）
    pub hermes_model_index: usize,
    pub hermes_provider_field_index: usize,
    /// Temporary state used during "import from channel" flow in TUI
    pub hermes_import_pending_base_url: Option<String>,
    pub hermes_import_pending_provider: Option<String>,
    pub hermes_import_pending_name: Option<String>,
    /// Temporary state used during Pi "import from channel" flow in TUI
    pub pi_import_pending_channel_id: Option<String>,
    pub pi_import_pending_base_url: Option<String>,
    pub pi_import_pending_provider_id: Option<String>,
    /// Pending models fetched from channel (for model selection in import flow)
    pub pi_import_pending_models: Option<Vec<droidgear_core::factory_settings::ModelInfo>>,
    /// Selected indices in pending models
    pub pending_multi_selected: Option<Vec<bool>>,
    /// Resolved API key for pending channel import
    pub pi_import_pending_api_key: Option<String>,
    /// Fetched tokens for the current channel import (for platform lookup)
    pub pi_import_pending_tokens: Option<Vec<droidgear_core::channel::ChannelToken>>,
    /// Inferred API type for pending channel import
    pub pi_import_pending_api_type: Option<String>,

    pub sessions: Vec<SessionSummary>,
    pub sessions_index: usize,

    pub specs: Vec<SpecFile>,
    pub specs_index: usize,

    pub channels: Vec<ApiChannel>,
    pub channels_index: usize,
    pub channels_edit_draft: Option<ApiChannel>,
    pub channels_edit_field_index: usize,
    pub channels_edit_username: String,
    pub channels_edit_password: String,
    pub channels_edit_api_key: String,

    pub mission_settings: MissionModelSettings,
    pub mission_field_index: usize,

    pub factory_auth_profiles: Vec<AuthProfile>,
    pub factory_auth_active: Option<String>,
    pub factory_auth_index: usize,

    pub codex_auth_profiles: Vec<CodexAuthProfile>,
    pub codex_auth_active: Option<String>,
    pub codex_auth_is_current_official: bool,
    pub codex_auth_index: usize,

    pub codex_sessions: Vec<CodexSessionSummary>,
    pub codex_sessions_index: usize,
    pub copilot_profiles: Vec<CopilotProfile>,
    pub copilot_active_id: Option<String>,
    pub copilot_index: usize,
    pub pi_sessions: Vec<PiSessionSummary>,
    pub pi_sessions_index: usize,
    pub hermes_sessions: Vec<HermesSessionSummary>,
    pub hermes_sessions_index: usize,

    /// MiniMax Code (mcode) state.
    pub minimax_config: Option<MinimaxConfig>,
    /// Provider keys of `custom_provider`, sorted.
    pub minimax_provider_ids: Vec<String>,
    pub minimax_provider_index: usize,
    /// Provider key currently open in the editor.
    pub minimax_provider_id: Option<String>,
    /// In-memory draft of the provider being edited (saved with `s`).
    pub minimax_provider_draft: Option<MinimaxProvider>,
    pub minimax_provider_field_index: usize,
    /// Index of the model being edited inside the provider draft.
    pub minimax_model_index: usize,
    /// Model key currently open in the model editor.
    pub minimax_model_id: Option<String>,
    pub minimax_model_field_index: usize,
    pub minimax_runtime_field_index: usize,
    pub minimax_sessions: Vec<MinimaxSessionSummary>,
    pub minimax_sessions_index: usize,
    pub minimax_cli_status: Option<MinimaxCliStatus>,
    pub minimax_cli_index: usize,
    /// Temporary state used during the MiniMax "import from channel" flow.
    pub minimax_import_pending_channel_id: Option<String>,
    pub minimax_import_pending_base_url: Option<String>,
    pub minimax_import_pending_api_key: Option<String>,
    pub minimax_import_pending_models: Option<Vec<ModelInfo>>,

    /// Google Antigravity CLI & Desktop state.
    pub antigravity_config: Option<AntigravityConfigSnapshot>,
    pub antigravity_cli_field_index: usize,
    pub antigravity_desktop_field_index: usize,
    pub antigravity_workspaces_index: usize,
    pub antigravity_permissions_index: usize,
    pub antigravity_mcp_servers: Vec<AntigravityMcpServer>,
    pub antigravity_mcp_index: usize,
    pub antigravity_sessions: Vec<AntigravitySessionSummary>,
    pub antigravity_sessions_index: usize,
    /// `"all"` | `"cli"` | `"desktop"`
    pub antigravity_sessions_filter: String,
    pub antigravity_hide_subagents: bool,
    pub antigravity_cli_status: Option<AntigravityCliStatus>,
    pub antigravity_models: Vec<AntigravityModelOption>,
    pub antigravity_quota: Option<AntigravityQuotaUsage>,

    /// Interactive single-session and multi-session Markdown export state.
    pub session_export: Option<TuiSessionExportState>,
    pub session_batch_export: Option<TuiSessionBatchExportState>,
    pub last_session_export_dir: Option<PathBuf>,
}

/// A navigation group shown in the left sidebar. Groups mirror the GUI's
/// two-level navigation: each tool (Droid, Codex, OpenClaw, ...) is a group
/// whose `items` are the features reachable from it. System groups (true)
/// are global, not tied to a specific tool, and are rendered below a
/// separator.
#[derive(Debug, Clone, Copy)]
pub struct NavGroup {
    pub id: &'static str,
    pub label: &'static str,
    pub items: &'static [(&'static str, Screen)],
    pub system: bool,
}

impl App {
    pub fn new(home_dir: PathBuf) -> Self {
        let favorite_agents =
            droidgear_core::agent_favorites::get_favorite_agents_for_home(&home_dir)
                .unwrap_or_default();
        Self {
            home_dir,
            screen: Screen::Main,
            should_quit: false,
            nav_index: 0,
            feature_index: 0,
            favorite_agents,
            modal_filter: String::new(),
            toast: None,
            modal: None,
            paths: None,
            paths_index: 0,
            droid_settings_files: Vec::new(),
            droid_settings_files_index: 0,
            trusted_folders: Vec::new(),
            trusted_folders_index: 0,
            trusted_folders_selected: HashSet::new(),
            custom_models: Vec::new(),
            model_favorites: Vec::new(),
            factory_default_model_id: None,
            factory_models_index: 0,
            factory_edit_index: None,
            factory_draft: None,
            factory_model_field_index: 0,
            mcp_servers: Vec::new(),
            mcp_index: 0,
            mcp_edit_original_name: None,
            mcp_edit_draft: None,
            mcp_edit_field_index: 0,
            mcp_args_index: 0,
            mcp_kv_mode: McpKeyValuesMode::Env,
            mcp_kv_index: 0,
            claude_files: Vec::new(),
            claude_index: 0,
            claude_detail_name: None,
            claude_detail_json: None,
            claude_detail_field_index: 0,
            claude_detail_dirty: false,
            claude_import_pending_base_url: None,
            claude_import_pending_api_key: None,
            claude_import_pending_platform: None,
            codex_profiles: Vec::new(),
            codex_active_id: None,
            codex_index: 0,
            codex_detail_id: None,
            codex_detail: None,
            codex_detail_focus: CodexDetailFocus::Fields,
            codex_detail_field_index: 0,
            codex_detail_provider_ids: Vec::new(),
            codex_detail_provider_index: 0,
            codex_provider_id: None,
            codex_provider_field_index: 0,
            opencode_profiles: Vec::new(),
            opencode_active_id: None,
            opencode_index: 0,
            opencode_detail_id: None,
            opencode_detail: None,
            opencode_detail_focus: CodexDetailFocus::Fields,
            opencode_detail_field_index: 0,
            opencode_detail_provider_ids: Vec::new(),
            opencode_detail_provider_index: 0,
            opencode_provider_id: None,
            opencode_provider_focus: CodexDetailFocus::Fields,
            opencode_provider_field_index: 0,
            opencode_provider_model_ids: Vec::new(),
            opencode_provider_model_index: 0,
            opencode_model_id: None,
            opencode_model_field_index: 0,
            openclaw_profiles: Vec::new(),
            openclaw_active_id: None,
            openclaw_index: 0,
            openclaw_detail_id: None,
            openclaw_detail: None,
            openclaw_detail_focus: OpenClawProfileFocus::Fields,
            openclaw_detail_field_index: 0,
            openclaw_detail_failover_index: 0,
            openclaw_detail_provider_ids: Vec::new(),
            openclaw_detail_provider_index: 0,
            openclaw_provider_id: None,
            openclaw_provider_focus: CodexDetailFocus::Fields,
            openclaw_provider_field_index: 0,
            openclaw_provider_model_index: 0,
            openclaw_model_field_index: 0,
            openclaw_helpers_field_index: 0,
            openclaw_subagents: Vec::new(),
            openclaw_subagents_index: 0,
            openclaw_subagent_detail: None,
            openclaw_subagent_field_index: 0,
            pi_profiles: Vec::new(),
            pi_active_id: None,
            pi_index: 0,
            pi_settings: None,
            pi_subscriptions: None,
            pi_subscription_index: 0,
            pi_detail_id: None,
            pi_detail: None,
            pi_detail_field_index: 0,
            pi_provider_index: 0,
            pi_provider_field_index: 0,
            pi_model_index: 0,
            pi_model_field_index: 0,
            omp_profiles: Vec::new(),
            omp_active_id: None,
            omp_index: 0,
            omp_detail_id: None,
            omp_detail: None,
            omp_detail_field_index: 0,
            omp_custom_providers: Vec::new(),
            omp_provider_index: 0,
            omp_provider_id: None,
            omp_provider_field_index: 0,
            omp_sessions: Vec::new(),
            omp_sessions_index: 0,
            dsh_providers: Vec::new(),
            dsh_credentials: std::collections::HashMap::new(),
            dsh_official_api_key_env: "DEEPSEEK_API_KEY".to_string(),
            dsh_official_api_key_configured: false,
            dsh_active_profile: None,
            dsh_index: 0,
            dsh_provider_id: None,
            dsh_provider_field_index: 0,
            dsh_model_index: 0,
            dsh_model_field_index: 0,
            dsh_config_snapshot: None,
            dsh_config_index: 0,
            dsh_config_expanded: HashSet::new(),
            dsh_config_focus: DshConfigFocus::Entries,
            dsh_config_field_index: 0,
            dsh_config_loading: false,
            dsh_config_refresh_slot: None,
            dsh_fetch_pending_models: None,
            dsh_import_pending_provider_id: None,
            dsh_import_pending_base_url: None,
            dsh_import_pending_api_key: None,
            dsh_import_pending_api_type: None,
            dsh_import_pending_models: None,
            hermes_profiles: Vec::new(),
            hermes_active_id: None,
            hermes_index: 0,
            hermes_detail_id: None,
            hermes_detail: None,
            hermes_detail_field_index: 0,
            hermes_model_index: 0,
            hermes_provider_field_index: 0,
            hermes_import_pending_base_url: None,
            hermes_import_pending_provider: None,
            hermes_import_pending_name: None,
            pi_import_pending_channel_id: None,
            pi_import_pending_base_url: None,
            pi_import_pending_provider_id: None,
            pi_import_pending_models: None,
            pending_multi_selected: None,
            pi_import_pending_api_key: None,
            pi_import_pending_tokens: None,
            pi_import_pending_api_type: None,
            sessions: Vec::new(),
            sessions_index: 0,
            specs: Vec::new(),
            specs_index: 0,
            channels: Vec::new(),
            channels_index: 0,
            channels_edit_draft: None,
            channels_edit_field_index: 0,
            channels_edit_username: String::new(),
            channels_edit_password: String::new(),
            channels_edit_api_key: String::new(),
            mission_settings: MissionModelSettings {
                worker_model: None,
                worker_reasoning_effort: None,
                validation_worker_model: None,
                validation_worker_reasoning_effort: None,
            },
            mission_field_index: 0,
            factory_auth_profiles: Vec::new(),
            factory_auth_active: None,
            factory_auth_index: 0,
            codex_auth_profiles: Vec::new(),
            codex_auth_active: None,
            codex_auth_is_current_official: false,
            codex_auth_index: 0,
            codex_sessions: Vec::new(),
            codex_sessions_index: 0,
            copilot_profiles: Vec::new(),
            copilot_active_id: None,
            copilot_index: 0,
            pi_sessions: Vec::new(),
            pi_sessions_index: 0,
            hermes_sessions: Vec::new(),
            hermes_sessions_index: 0,
            minimax_config: None,
            minimax_provider_ids: Vec::new(),
            minimax_provider_index: 0,
            minimax_provider_id: None,
            minimax_provider_draft: None,
            minimax_provider_field_index: 0,
            minimax_model_index: 0,
            minimax_model_id: None,
            minimax_model_field_index: 0,
            minimax_runtime_field_index: 0,
            minimax_sessions: Vec::new(),
            minimax_sessions_index: 0,
            minimax_cli_status: None,
            minimax_cli_index: 0,
            minimax_import_pending_channel_id: None,
            minimax_import_pending_base_url: None,
            minimax_import_pending_api_key: None,
            minimax_import_pending_models: None,
            dsh_sessions: Vec::new(),
            dsh_sessions_index: 0,
            antigravity_config: None,
            antigravity_cli_field_index: 0,
            antigravity_desktop_field_index: 0,
            antigravity_workspaces_index: 0,
            antigravity_permissions_index: 0,
            antigravity_mcp_servers: Vec::new(),
            antigravity_mcp_index: 0,
            antigravity_sessions: Vec::new(),
            antigravity_sessions_index: 0,
            antigravity_sessions_filter: "all".to_string(),
            antigravity_hide_subagents: true,
            antigravity_cli_status: None,
            antigravity_models: Vec::new(),
            antigravity_quota: None,
            session_export: None,
            session_batch_export: None,
            last_session_export_dir: None,
        }
    }

    /// Navigation groups, mirroring the GUI sidebar. A group with a single
    /// item opens its screen directly; multi-item groups open a feature list.
    /// System groups (Channels, Paths) are global and rendered below a
    /// separator.
    pub fn nav_groups() -> &'static [NavGroup] {
        &[
            NavGroup {
                id: "droid",
                label: "Droid",
                items: &[
                    ("Models", Screen::Factory),
                    ("Settings", Screen::DroidSettingsFiles),
                    ("Trusted Folders", Screen::TrustedFolders),
                    ("Auth Profiles", Screen::FactoryAuth),
                    ("Specs", Screen::Specs),
                    ("Missions", Screen::Missions),
                    ("MCP", Screen::Mcp),
                    ("Sessions", Screen::Sessions),
                ],
                system: false,
            },
            // Harness order below mirrors the GUI sidebar tool switcher
            // (`src/components/layout/LeftSideBar.tsx`), which is authoritative.
            NavGroup {
                id: "opencode",
                label: "OpenCode",
                items: &[("Providers", Screen::OpenCode)],
                system: false,
            },
            NavGroup {
                id: "codex",
                label: "Codex",
                items: &[
                    ("Providers", Screen::Codex),
                    ("Auth Profiles", Screen::CodexAuth),
                    ("Sessions", Screen::CodexSessions),
                ],
                system: false,
            },
            NavGroup {
                id: "claude",
                label: "Claude",
                items: &[("Settings", Screen::ClaudeSettings)],
                system: false,
            },
            NavGroup {
                id: "openclaw",
                label: "OpenClaw",
                items: &[
                    ("Providers", Screen::OpenClaw),
                    ("Subagents", Screen::OpenClawSubagents),
                    ("Helpers", Screen::OpenClawHelpers),
                ],
                system: false,
            },
            NavGroup {
                id: "hermes",
                label: "Hermes",
                items: &[
                    ("Profiles", Screen::Hermes),
                    ("Sessions", Screen::HermesSessions),
                ],
                system: false,
            },
            NavGroup {
                id: "pi",
                label: "Pi",
                items: &[("Providers", Screen::Pi), ("Sessions", Screen::PiSessions)],
                system: false,
            },
            NavGroup {
                id: "omp",
                label: "OMP",
                items: &[("Profiles", Screen::Omp), ("Sessions", Screen::OmpSessions)],
                system: false,
            },
            NavGroup {
                id: "copilot",
                label: "Copilot",
                items: &[("Profiles", Screen::Copilot)],
                system: false,
            },
            NavGroup {
                id: "dsh",
                label: "Dsh",
                items: &[
                    ("Desktop", Screen::DshDesktop),
                    ("Web", Screen::DshWeb),
                    ("Sessions", Screen::DshSessions),
                ],
                system: false,
            },
            NavGroup {
                id: "minimax",
                label: "MiniMax",
                items: &[
                    ("Providers", Screen::Minimax),
                    ("Runtime", Screen::MinimaxRuntime),
                    ("Sessions", Screen::MinimaxSessions),
                    ("CLI", Screen::MinimaxCli),
                ],
                system: false,
            },
            NavGroup {
                id: "antigravity",
                label: "Antigravity",
                items: &[
                    ("CLI Settings", Screen::AntigravityConfig),
                    ("Desktop & Shared", Screen::AntigravityDesktop),
                    ("Workspaces", Screen::AntigravityWorkspaces),
                    ("Permissions", Screen::AntigravityPermissions),
                    ("MCP", Screen::AntigravityMcp),
                    ("Sessions", Screen::AntigravitySessions),
                    ("CLI & Quota", Screen::AntigravityCli),
                ],
                system: false,
            },
            NavGroup {
                id: "channels",
                label: "Channels",
                items: &[("Channels", Screen::Channels)],
                system: true,
            },
            NavGroup {
                id: "paths",
                label: "Paths",
                items: &[("Paths", Screen::Paths)],
                system: true,
            },
        ]
    }

    pub fn is_favorite_agent(&self, id: &str) -> bool {
        self.favorite_agents.iter().any(|fav| fav == id)
    }

    /// Navigation groups with pinned favorite coding agents placed first (in
    /// FIFO pin order), followed by remaining coding agents in canonical order,
    /// and global system groups at the bottom.
    pub fn ordered_nav_groups(&self) -> Vec<&'static NavGroup> {
        let base = Self::nav_groups();
        let mut ordered: Vec<&'static NavGroup> = Vec::with_capacity(base.len());

        for fav_id in &self.favorite_agents {
            if let Some(group) = base.iter().find(|g| !g.system && g.id == fav_id) {
                if !ordered.iter().any(|existing| existing.id == group.id) {
                    ordered.push(group);
                }
            }
        }

        for group in base.iter().filter(|g| !g.system) {
            if !ordered.iter().any(|existing| existing.id == group.id) {
                ordered.push(group);
            }
        }

        for group in base.iter().filter(|g| g.system) {
            ordered.push(group);
        }

        ordered
    }

    pub fn ordered_group_of_screen(&self, screen: Screen) -> Option<usize> {
        self.ordered_nav_groups()
            .iter()
            .position(|group| group.items.iter().any(|(_, s)| *s == screen))
    }

    /// Toggle favorite status for the currently highlighted coding agent group
    /// and keep `nav_index` tracking that group at its new position.
    pub fn toggle_selected_agent_favorite(&mut self) {
        let ordered = self.ordered_nav_groups();
        let Some(group) = ordered.get(self.nav_index).copied() else {
            return;
        };
        if group.system {
            return;
        }

        let target_id = group.id.to_string();
        let mut next = self.favorite_agents.clone();
        let pinned = if let Some(pos) = next.iter().position(|item| item == &target_id) {
            next.remove(pos);
            false
        } else {
            next.push(target_id.clone());
            true
        };

        match droidgear_core::agent_favorites::save_favorite_agents_for_home(
            &self.home_dir,
            next.clone(),
        ) {
            Ok(()) => {
                self.favorite_agents =
                    droidgear_core::agent_favorites::normalize_favorite_agents(next);
                if let Some(new_idx) = self
                    .ordered_nav_groups()
                    .iter()
                    .position(|g| g.id == target_id)
                {
                    self.nav_index = new_idx;
                }
                let msg = if pinned {
                    format!("Pinned {} to favorites", group.label)
                } else {
                    format!("Unpinned {}", group.label)
                };
                self.set_toast(msg, false);
            }
            Err(err) => {
                self.set_toast(format!("Failed to save favorite agents: {err}"), true);
            }
        }
    }

    /// Flat list of reachable screens for the module picker. Multi-item
    /// groups are labelled "group: feature" (lowercase); single-item groups
    /// use the bare group label. Labels are globally unique.
    pub fn nav_targets() -> Vec<(String, Screen)> {
        let mut targets = Vec::new();
        for group in Self::nav_groups() {
            if group.items.len() > 1 {
                for (feature, screen) in group.items {
                    targets.push((
                        format!("{}: {}", group.label.to_lowercase(), feature.to_lowercase()),
                        *screen,
                    ));
                }
            } else {
                targets.push((group.label.to_lowercase(), group.items[0].1));
            }
        }
        targets
    }

    /// Index of the group containing `screen`, if it is a nav item.
    /// The Dsh providers screen matching the active profile; detail screens
    /// navigate back to it.
    pub fn dsh_list_screen(&self) -> Screen {
        if self.dsh_active_profile.as_deref() == Some("web") {
            Screen::DshWeb
        } else {
            Screen::DshDesktop
        }
    }

    pub fn group_of_screen(screen: Screen) -> Option<usize> {
        Self::nav_groups()
            .iter()
            .position(|group| group.items.iter().any(|(_, s)| *s == screen))
    }

    /// Breadcrumb labels for screens in multi-item groups, e.g. Some(("Droid",
    /// "Models")) for the Factory screen. Single-item groups return None so
    /// their titles stay unchanged.
    pub fn feature_crumb(screen: Screen) -> Option<(&'static str, &'static str)> {
        let group = Self::group_of_screen(screen)?;
        let g = &Self::nav_groups()[group];
        if g.items.len() <= 1 {
            return None;
        }
        let (feature, _) = g.items.iter().find(|(_, s)| *s == screen)?;
        Some((g.label, feature))
    }

    /// Where Esc/q from the current screen should land: up one level of the
    /// navigation tree. Main is a no-op (its q key opens the quit confirm).
    pub fn go_back(&mut self) {
        match self.screen {
            Screen::Main => {}
            Screen::FeatureList => self.screen = Screen::Main,
            _ => {
                if let Some(group) = self.ordered_group_of_screen(self.screen) {
                    let ordered = self.ordered_nav_groups();
                    self.nav_index = group;
                    self.screen = if ordered[group].items.len() > 1 {
                        Screen::FeatureList
                    } else {
                        Screen::Main
                    };
                } else {
                    self.screen = match self.screen {
                        // Detail screens return to the desktop/web page that
                        // opened them.
                        Screen::DshProvider => self.dsh_list_screen(),
                        Screen::DshModel => Screen::DshProvider,
                        Screen::DshConfig => self.dsh_list_screen(),
                        Screen::SessionExport => self
                            .session_export
                            .as_ref()
                            .map(|s| s.origin_screen)
                            .unwrap_or(Screen::Main),
                        Screen::SessionBatchExport => self
                            .session_batch_export
                            .as_ref()
                            .map(|s| s.origin_screen)
                            .unwrap_or(Screen::Main),
                        screen => Self::parent_screen(screen),
                    };
                }
            }
        }
    }

    /// Explicit parent for screens that are not nav items (detail/editor
    /// screens reached from a list screen).
    fn parent_screen(screen: Screen) -> Screen {
        match screen {
            Screen::FactoryModel => Screen::Factory,
            Screen::McpServer => Screen::Mcp,
            Screen::McpArgs => Screen::McpServer,
            Screen::McpKeyValues => Screen::McpServer,
            Screen::ClaudeSettingsDetail => Screen::ClaudeSettings,
            Screen::CodexProfile => Screen::Codex,
            Screen::CodexProvider => Screen::CodexProfile,
            Screen::OpenCodeProfile => Screen::OpenCode,
            Screen::OpenCodeProvider => Screen::OpenCodeProfile,
            Screen::OpenCodeModel => Screen::OpenCodeProvider,
            Screen::OpenClawProfile => Screen::OpenClaw,
            Screen::OpenClawProvider => Screen::OpenClawProfile,
            Screen::OpenClawModel => Screen::OpenClawProvider,
            Screen::OpenClawSubagentDetail => Screen::OpenClawSubagents,
            Screen::PiSubscriptions => Screen::Pi,
            Screen::PiProfile => Screen::Pi,
            Screen::PiProvider => Screen::PiProfile,
            Screen::PiModel => Screen::PiProvider,
            Screen::OmpProfile => Screen::Omp,
            Screen::OmpProviders => Screen::Omp,
            Screen::OmpProvider => Screen::OmpProviders,
            Screen::MinimaxProvider => Screen::Minimax,
            Screen::MinimaxModel => Screen::MinimaxProvider,
            Screen::HermesProfile => Screen::Hermes,
            Screen::HermesProvider => Screen::HermesProfile,
            Screen::ChannelsEdit => Screen::Channels,
            _ => Screen::Main,
        }
    }

    pub fn set_toast(&mut self, message: impl Into<String>, is_error: bool) {
        self.toast = Some(Toast {
            message: message.into(),
            is_error,
        });
    }

    #[cfg(test)]
    pub fn toast_message(&self) -> &str {
        self.toast
            .as_ref()
            .map(|t| t.message.as_str())
            .unwrap_or("")
    }

    pub fn clear_toast(&mut self) {
        self.toast = None;
    }

    /// Get the provider ID at the current pi_provider_index.
    pub fn pi_current_provider_id(&self) -> Option<String> {
        let detail = self.pi_detail.as_ref()?;
        let mut keys: Vec<String> = detail.providers.keys().cloned().collect();
        keys.sort_by_key(|a| a.to_lowercase());
        keys.get(self.pi_provider_index).cloned()
    }

    /// Get the provider ID at the current dsh_index.
    pub fn dsh_current_provider_id(&self) -> Option<String> {
        self.dsh_providers
            .get(self.dsh_index)
            .map(|(id, _)| id.clone())
    }

    /// Get the config for the currently open Dsh provider.
    pub fn dsh_current_provider(&self) -> Option<&DshProviderConfig> {
        let id = self.dsh_provider_id.as_deref()?;
        self.dsh_providers
            .iter()
            .find(|(provider_id, _)| provider_id == id)
            .map(|(_, config)| config)
    }

    /// DSH configuration entries in display order: grouped by schema tier
    /// (A before B before C), preserving the snapshot order inside a tier.
    pub fn dsh_config_ordered_entries(
        &self,
    ) -> Vec<&droidgear_core::dsh_config::DshConfigEntryView> {
        let Some(snapshot) = self.dsh_config_snapshot.as_ref() else {
            return Vec::new();
        };
        let mut tiers: Vec<&str> = snapshot
            .entries
            .iter()
            .map(|entry| entry.tier.as_str())
            .collect();
        tiers.sort_unstable();
        tiers.dedup();
        let mut ordered = Vec::with_capacity(snapshot.entries.len());
        for tier in tiers {
            ordered.extend(snapshot.entries.iter().filter(|entry| entry.tier == tier));
        }
        ordered
    }

    /// Entry currently selected on the DSH configuration screen.
    pub fn dsh_config_selected_entry(
        &self,
    ) -> Option<&droidgear_core::dsh_config::DshConfigEntryView> {
        self.dsh_config_ordered_entries()
            .get(self.dsh_config_index)
            .copied()
    }

    pub fn current_paths_key(&self) -> Option<String> {
        let paths = self.paths.as_ref()?;
        let keys = [
            &paths.factory,
            &paths.opencode,
            &paths.opencode_auth,
            &paths.codex,
            &paths.claude,
            &paths.openclaw,
            &paths.hermes,
            &paths.antigravity,
        ];
        keys.get(self.paths_index).map(|p| p.key.clone())
    }

    pub fn current_paths_entry(&self) -> Option<&EffectivePath> {
        let paths = self.paths.as_ref()?;
        let entries = [
            &paths.factory,
            &paths.opencode,
            &paths.opencode_auth,
            &paths.codex,
            &paths.claude,
            &paths.openclaw,
            &paths.hermes,
            &paths.antigravity,
        ];
        entries.get(self.paths_index).copied()
    }

    pub fn clamp_indices(&mut self) {
        let ordered_groups = self.ordered_nav_groups();
        if self.nav_index >= ordered_groups.len() {
            self.nav_index = ordered_groups.len().saturating_sub(1);
        }
        if self.screen == Screen::FeatureList {
            let count = ordered_groups[self.nav_index].items.len();
            if self.feature_index >= count {
                self.feature_index = count.saturating_sub(1);
            }
        }

        let paths_count = 8;
        if self.paths_index >= paths_count {
            self.paths_index = paths_count.saturating_sub(1);
        }
        if self.claude_index >= self.claude_files.len() {
            self.claude_index = self.claude_files.len().saturating_sub(1);
        }
        if self.copilot_index >= self.copilot_profiles.len() {
            self.copilot_index = self.copilot_profiles.len().saturating_sub(1);
        }
        if self.trusted_folders_index >= self.trusted_folders.len() {
            self.trusted_folders_index = self.trusted_folders.len().saturating_sub(1);
        }
        let claude_fields_count = CLAUDE_DETAIL_FIELD_COUNT;
        if self.claude_detail_field_index >= claude_fields_count {
            self.claude_detail_field_index = claude_fields_count.saturating_sub(1);
        }
        if self.factory_models_index >= self.custom_models.len() {
            self.factory_models_index = self.custom_models.len().saturating_sub(1);
        }
        let factory_model_fields_count = 11;
        if self.factory_model_field_index >= factory_model_fields_count {
            self.factory_model_field_index = factory_model_fields_count.saturating_sub(1);
        }
        if self.mcp_index >= self.mcp_servers.len() {
            self.mcp_index = self.mcp_servers.len().saturating_sub(1);
        }
        let mcp_edit_fields_count = self
            .mcp_edit_draft
            .as_ref()
            .map(|s| match s.config.server_type {
                droidgear_core::mcp::McpServerType::Stdio => 6,
                droidgear_core::mcp::McpServerType::Http => 5,
            })
            .unwrap_or(0);
        if self.mcp_edit_field_index >= mcp_edit_fields_count {
            self.mcp_edit_field_index = mcp_edit_fields_count.saturating_sub(1);
        }
        let mcp_args_count = self
            .mcp_edit_draft
            .as_ref()
            .and_then(|s| s.config.args.as_ref())
            .map(|v| v.len())
            .unwrap_or(0);
        if self.mcp_args_index >= mcp_args_count {
            self.mcp_args_index = mcp_args_count.saturating_sub(1);
        }
        let mcp_kv_count = self
            .mcp_edit_draft
            .as_ref()
            .map(|s| match self.mcp_kv_mode {
                McpKeyValuesMode::Env => s.config.env.as_ref().map(|m| m.len()).unwrap_or(0),
                McpKeyValuesMode::Headers => {
                    s.config.headers.as_ref().map(|m| m.len()).unwrap_or(0)
                }
            })
            .unwrap_or(0);
        if self.mcp_kv_index >= mcp_kv_count {
            self.mcp_kv_index = mcp_kv_count.saturating_sub(1);
        }
        if self.codex_index >= self.codex_profiles.len() {
            self.codex_index = self.codex_profiles.len().saturating_sub(1);
        }
        let codex_fields_count = 8;
        if self.codex_detail_field_index >= codex_fields_count {
            self.codex_detail_field_index = codex_fields_count.saturating_sub(1);
        }
        if self.codex_detail_provider_index >= self.codex_detail_provider_ids.len() {
            self.codex_detail_provider_index =
                self.codex_detail_provider_ids.len().saturating_sub(1);
        }
        let codex_provider_fields_count = 8;
        if self.codex_provider_field_index >= codex_provider_fields_count {
            self.codex_provider_field_index = codex_provider_fields_count.saturating_sub(1);
        }
        if self.opencode_index >= self.opencode_profiles.len() {
            self.opencode_index = self.opencode_profiles.len().saturating_sub(1);
        }
        let opencode_fields_count = 2;
        if self.opencode_detail_field_index >= opencode_fields_count {
            self.opencode_detail_field_index = opencode_fields_count.saturating_sub(1);
        }
        if self.opencode_detail_provider_index >= self.opencode_detail_provider_ids.len() {
            self.opencode_detail_provider_index =
                self.opencode_detail_provider_ids.len().saturating_sub(1);
        }
        let opencode_provider_fields_count = 5;
        if self.opencode_provider_field_index >= opencode_provider_fields_count {
            self.opencode_provider_field_index = opencode_provider_fields_count.saturating_sub(1);
        }
        if self.opencode_provider_model_index >= self.opencode_provider_model_ids.len() {
            self.opencode_provider_model_index =
                self.opencode_provider_model_ids.len().saturating_sub(1);
        }
        let opencode_model_fields_count = 3;
        if self.opencode_model_field_index >= opencode_model_fields_count {
            self.opencode_model_field_index = opencode_model_fields_count.saturating_sub(1);
        }
        if self.openclaw_index >= self.openclaw_profiles.len() {
            self.openclaw_index = self.openclaw_profiles.len().saturating_sub(1);
        }
        let openclaw_fields_count = 3;
        if self.openclaw_detail_field_index >= openclaw_fields_count {
            self.openclaw_detail_field_index = openclaw_fields_count.saturating_sub(1);
        }
        if self.openclaw_detail_failover_index
            >= self
                .openclaw_detail
                .as_ref()
                .and_then(|p| p.failover_models.as_ref())
                .map(|v| v.len())
                .unwrap_or(0)
        {
            self.openclaw_detail_failover_index = self
                .openclaw_detail
                .as_ref()
                .and_then(|p| p.failover_models.as_ref())
                .map(|v| v.len())
                .unwrap_or(0)
                .saturating_sub(1);
        }
        if self.openclaw_detail_provider_index >= self.openclaw_detail_provider_ids.len() {
            self.openclaw_detail_provider_index =
                self.openclaw_detail_provider_ids.len().saturating_sub(1);
        }
        let openclaw_provider_fields_count = 3;
        if self.openclaw_provider_field_index >= openclaw_provider_fields_count {
            self.openclaw_provider_field_index = openclaw_provider_fields_count.saturating_sub(1);
        }
        if self.openclaw_provider_model_index
            >= self
                .openclaw_detail
                .as_ref()
                .and_then(|p| {
                    self.openclaw_provider_id
                        .as_deref()
                        .and_then(|pid| p.providers.get(pid))
                })
                .map(|p| p.models.len())
                .unwrap_or(0)
        {
            self.openclaw_provider_model_index = self
                .openclaw_detail
                .as_ref()
                .and_then(|p| {
                    self.openclaw_provider_id
                        .as_deref()
                        .and_then(|pid| p.providers.get(pid))
                })
                .map(|p| p.models.len())
                .unwrap_or(0)
                .saturating_sub(1);
        }
        let openclaw_model_fields_count = 7;
        if self.openclaw_model_field_index >= openclaw_model_fields_count {
            self.openclaw_model_field_index = openclaw_model_fields_count.saturating_sub(1);
        }
        let openclaw_helpers_fields_count = 7;
        if self.openclaw_helpers_field_index >= openclaw_helpers_fields_count {
            self.openclaw_helpers_field_index = openclaw_helpers_fields_count.saturating_sub(1);
        }
        if self.openclaw_subagents_index >= self.openclaw_subagents.len() {
            self.openclaw_subagents_index = self.openclaw_subagents.len().saturating_sub(1);
        }
        let subagent_fields_count = 5;
        if self.openclaw_subagent_field_index >= subagent_fields_count {
            self.openclaw_subagent_field_index = subagent_fields_count.saturating_sub(1);
        }
        if self.pi_index >= self.pi_profiles.len() {
            self.pi_index = self.pi_profiles.len().saturating_sub(1);
        }
        let pi_subscription_count = self
            .pi_subscriptions
            .as_ref()
            .map(|s| s.catalog.len())
            .unwrap_or(0);
        if self.pi_subscription_index >= pi_subscription_count {
            self.pi_subscription_index = pi_subscription_count.saturating_sub(1);
        }
        // PiProfile screen: 2 fields (Name, Description) + provider list
        let pi_detail_fields_count = 2;
        let pi_provider_count = self
            .pi_detail
            .as_ref()
            .map(|p| p.providers.len())
            .unwrap_or(0);
        let pi_detail_total = pi_detail_fields_count + pi_provider_count;
        if self.pi_detail_field_index >= pi_detail_total {
            self.pi_detail_field_index = pi_detail_total.saturating_sub(1);
        }
        let pi_provider_count = self
            .pi_detail
            .as_ref()
            .map(|p| p.providers.len())
            .unwrap_or(0);
        if self.pi_provider_index >= pi_provider_count {
            self.pi_provider_index = pi_provider_count.saturating_sub(1);
        }
        // PiProvider screen has 3 fields: Base URL, API, API Key
        let pi_provider_fields_count = 3;
        if self.pi_provider_field_index >= pi_provider_fields_count {
            self.pi_provider_field_index = pi_provider_fields_count.saturating_sub(1);
        }
        let pi_model_count = self
            .pi_detail
            .as_ref()
            .and_then(|p| {
                let keys: Vec<String> = p.providers.keys().cloned().collect();
                keys.get(self.pi_provider_index)
                    .and_then(|pid| p.providers.get(pid))
                    .map(|cfg| cfg.models.len())
            })
            .unwrap_or(0);
        if self.pi_model_index >= pi_model_count {
            self.pi_model_index = pi_model_count.saturating_sub(1);
        }
        // PiModel screen has 7 fields: id, name, reasoning, input, contextWindow, maxTokens, cost
        let pi_model_fields_count = 7;
        if self.pi_model_field_index >= pi_model_fields_count {
            self.pi_model_field_index = pi_model_fields_count.saturating_sub(1);
        }
        // --- Dsh ---
        if self.dsh_index >= self.dsh_providers.len() {
            self.dsh_index = self.dsh_providers.len().saturating_sub(1);
        }
        // DshProvider screen: 7 fields (DisplayName, BaseURL, API, APIKeyEnv,
        // API Key value, SupportsDevRole, DefaultReasoning) + model list
        // entries.
        let dsh_provider_fields_count = 7usize;
        let dsh_model_count = self
            .dsh_current_provider()
            .map(|c| c.models.len())
            .unwrap_or(0);
        let dsh_provider_total = dsh_provider_fields_count + dsh_model_count;
        if self.dsh_provider_field_index >= dsh_provider_total {
            self.dsh_provider_field_index = dsh_provider_total.saturating_sub(1);
        }
        if self.dsh_model_index >= dsh_model_count {
            self.dsh_model_index = dsh_model_count.saturating_sub(1);
        }
        // DshModel screen has 6 fields: id, name, contextWindow, maxTokens,
        // reasoning, input modalities
        let dsh_model_fields_count = 6usize;
        if self.dsh_model_field_index >= dsh_model_fields_count {
            self.dsh_model_field_index = dsh_model_fields_count.saturating_sub(1);
        }
        if self.dsh_sessions_index >= self.dsh_sessions.len() {
            self.dsh_sessions_index = self.dsh_sessions.len().saturating_sub(1);
        }
        // DshConfig screen: one row per composed entry, plus the expanded
        // entry's field rows.
        let dsh_config_entry_count = self.dsh_config_ordered_entries().len();
        if self.dsh_config_index >= dsh_config_entry_count {
            self.dsh_config_index = dsh_config_entry_count.saturating_sub(1);
        }
        let dsh_config_field_count = self
            .dsh_config_selected_entry()
            .map(|entry| entry.fields.len())
            .unwrap_or(0);
        if self.dsh_config_field_index >= dsh_config_field_count {
            self.dsh_config_field_index = dsh_config_field_count.saturating_sub(1);
        }
        // --- OMP ---
        if self.omp_index >= self.omp_profiles.len() {
            self.omp_index = self.omp_profiles.len().saturating_sub(1);
        }
        // OmpProfile screen: 7 fields (Name, Description, default, smol, slow, plan, commit)
        let omp_detail_fields_count = 7;
        if self.omp_detail_field_index >= omp_detail_fields_count {
            self.omp_detail_field_index = omp_detail_fields_count.saturating_sub(1);
        }
        if self.omp_provider_index >= self.omp_custom_providers.len() {
            self.omp_provider_index = self.omp_custom_providers.len().saturating_sub(1);
        }
        if self.omp_provider_field_index >= 4 {
            self.omp_provider_field_index = 3;
        }
        if self.omp_sessions_index >= self.omp_sessions.len() {
            self.omp_sessions_index = self.omp_sessions.len().saturating_sub(1);
        }
        // --- MiniMax ---
        if self.minimax_provider_index >= self.minimax_provider_ids.len() {
            self.minimax_provider_index = self.minimax_provider_ids.len().saturating_sub(1);
        }
        if self.minimax_sessions_index >= self.minimax_sessions.len() {
            self.minimax_sessions_index = self.minimax_sessions.len().saturating_sub(1);
        }
        let minimax_model_count = self
            .minimax_provider_draft
            .as_ref()
            .map(|provider| provider.models.len())
            .unwrap_or(0);
        let minimax_provider_total = MINIMAX_PROVIDER_FIELD_COUNT + minimax_model_count;
        if self.minimax_provider_field_index >= minimax_provider_total {
            self.minimax_provider_field_index = minimax_provider_total.saturating_sub(1);
        }
        if self.minimax_model_index >= minimax_model_count {
            self.minimax_model_index = minimax_model_count.saturating_sub(1);
        }
        if self.minimax_model_field_index >= MINIMAX_MODEL_FIELD_COUNT {
            self.minimax_model_field_index = MINIMAX_MODEL_FIELD_COUNT.saturating_sub(1);
        }
        if self.minimax_runtime_field_index >= MINIMAX_RUNTIME_FIELD_COUNT {
            self.minimax_runtime_field_index = MINIMAX_RUNTIME_FIELD_COUNT.saturating_sub(1);
        }
        if self.sessions_index >= self.sessions.len() {
            self.sessions_index = self.sessions.len().saturating_sub(1);
        }
        if self.codex_sessions_index >= self.codex_sessions.len() {
            self.codex_sessions_index = self.codex_sessions.len().saturating_sub(1);
        }
        if self.pi_sessions_index >= self.pi_sessions.len() {
            self.pi_sessions_index = self.pi_sessions.len().saturating_sub(1);
        }
        if self.hermes_sessions_index >= self.hermes_sessions.len() {
            self.hermes_sessions_index = self.hermes_sessions.len().saturating_sub(1);
        }
        if self.specs_index >= self.specs.len() {
            self.specs_index = self.specs.len().saturating_sub(1);
        }
        if self.channels_index >= self.channels.len() {
            self.channels_index = self.channels.len().saturating_sub(1);
        }
        let channels_edit_fields_count = self
            .channels_edit_draft
            .as_ref()
            .map(|c| {
                let uses_api_key = matches!(
                    c.channel_type,
                    droidgear_core::channel::ChannelType::CliProxyApi
                        | droidgear_core::channel::ChannelType::Ollama
                        | droidgear_core::channel::ChannelType::LmStudio
                        | droidgear_core::channel::ChannelType::General
                );
                if uses_api_key {
                    5
                } else {
                    6
                }
            })
            .unwrap_or(0);
        if self.channels_edit_field_index >= channels_edit_fields_count {
            self.channels_edit_field_index = channels_edit_fields_count.saturating_sub(1);
        }
        let mission_fields_count = 4;
        if self.mission_field_index >= mission_fields_count {
            self.mission_field_index = mission_fields_count.saturating_sub(1);
        }
        if self.hermes_index >= self.hermes_profiles.len() {
            self.hermes_index = self.hermes_profiles.len().saturating_sub(1);
        }
        // HermesProfile screen: Name, Description, Reasoning Effort + one row per model entry
        let hermes_detail_fields_count = 3 + self
            .hermes_detail
            .as_ref()
            .map(|p| p.models.len())
            .unwrap_or(0);
        if self.hermes_detail_field_index >= hermes_detail_fields_count {
            self.hermes_detail_field_index = hermes_detail_fields_count.saturating_sub(1);
        }
        // HermesProvider screen: Name, Default Model, Provider, Base URL, API Key
        let hermes_provider_fields_count = 5;
        if self.hermes_provider_field_index >= hermes_provider_fields_count {
            self.hermes_provider_field_index = hermes_provider_fields_count.saturating_sub(1);
        }
        let hermes_models_count = self
            .hermes_detail
            .as_ref()
            .map(|p| p.models.len())
            .unwrap_or(0);
        if self.hermes_model_index >= hermes_models_count {
            self.hermes_model_index = hermes_models_count.saturating_sub(1);
        }
        if self.factory_auth_index >= self.factory_auth_profiles.len() {
            self.factory_auth_index = self.factory_auth_profiles.len().saturating_sub(1);
        }
        if self.codex_auth_index >= self.codex_auth_profiles.len() {
            self.codex_auth_index = self.codex_auth_profiles.len().saturating_sub(1);
        }
        // --- Antigravity ---
        if self.antigravity_cli_field_index >= ANTIGRAVITY_CLI_FIELD_COUNT {
            self.antigravity_cli_field_index = ANTIGRAVITY_CLI_FIELD_COUNT.saturating_sub(1);
        }
        if self.antigravity_desktop_field_index >= ANTIGRAVITY_DESKTOP_FIELD_COUNT {
            self.antigravity_desktop_field_index =
                ANTIGRAVITY_DESKTOP_FIELD_COUNT.saturating_sub(1);
        }
        let agy_ws_count = self
            .antigravity_config
            .as_ref()
            .map(|c| c.cli.trusted_workspaces.len())
            .unwrap_or(0);
        if self.antigravity_workspaces_index >= agy_ws_count {
            self.antigravity_workspaces_index = agy_ws_count.saturating_sub(1);
        }
        let agy_perm_count = self.antigravity_permission_rows().len();
        if self.antigravity_permissions_index >= agy_perm_count {
            self.antigravity_permissions_index = agy_perm_count.saturating_sub(1);
        }
        if self.antigravity_mcp_index >= self.antigravity_mcp_servers.len() {
            self.antigravity_mcp_index = self.antigravity_mcp_servers.len().saturating_sub(1);
        }
        let agy_sess_count = self.antigravity_filtered_sessions().len();
        if self.antigravity_sessions_index >= agy_sess_count {
            self.antigravity_sessions_index = agy_sess_count.saturating_sub(1);
        }
        if let Some(ref mut exp) = self.session_export {
            let count = exp.displayed_messages().len();
            if exp.cursor >= count {
                exp.cursor = count.saturating_sub(1);
            }
        }
        if let Some(ref mut batch) = self.session_batch_export {
            let count = batch.filtered_items().len();
            if batch.cursor >= count {
                batch.cursor = count.saturating_sub(1);
            }
        }
    }

    pub fn antigravity_permission_rows(&self) -> Vec<(String, String)> {
        let Some(cfg) = self.antigravity_config.as_ref() else {
            return Vec::new();
        };
        let mut rows = Vec::new();
        for r in &cfg.cli.permissions.allow {
            rows.push(("allow".to_string(), r.clone()));
        }
        for r in &cfg.cli.permissions.ask {
            rows.push(("ask".to_string(), r.clone()));
        }
        for r in &cfg.cli.permissions.deny {
            rows.push(("deny".to_string(), r.clone()));
        }
        rows
    }

    pub fn antigravity_filtered_sessions(&self) -> Vec<&AntigravitySessionSummary> {
        self.antigravity_sessions
            .iter()
            .filter(|s| {
                if self.antigravity_hide_subagents && s.nesting_depth > 0 {
                    return false;
                }
                self.antigravity_sessions_filter == "all"
                    || s.source == self.antigravity_sessions_filter
            })
            .collect()
    }
}
