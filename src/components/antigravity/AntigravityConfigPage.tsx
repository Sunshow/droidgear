import { useEffect, useState } from 'react'
import { useTranslation } from 'react-i18next'
import {
  Check,
  ExternalLink,
  FolderPlus,
  Gauge,
  Plus,
  RefreshCw,
  Save,
  Terminal,
  Trash2,
} from 'lucide-react'
import { open } from '@tauri-apps/plugin-dialog'
import { toast } from 'sonner'
import { Button } from '@/components/ui/button'
import { Badge } from '@/components/ui/badge'
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card'
import { Checkbox } from '@/components/ui/checkbox'
import { Input } from '@/components/ui/input'
import { Label } from '@/components/ui/label'
import { Switch } from '@/components/ui/switch'
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@/components/ui/select'
import {
  commands,
  type AntigravityCliSettings,
  type AntigravityDesktopUserSettings,
} from '@/lib/bindings'
import { useAntigravityStore } from '@/store/antigravity-store'
import { useTerminalStore } from '@/store/terminal-store'
import { useUIStore } from '@/store/ui-store'

const UNSET_VALUE = '__unset__'

const AGENT_MODES = [
  { value: UNSET_VALUE, labelKey: 'antigravity.cli.agentModeUnset' },
  { value: 'auto', labelKey: 'antigravity.cli.agentModeAuto' },
  { value: '__default__', labelKey: 'antigravity.cli.agentModeDefault' },
  { value: 'accept-edits', labelKey: 'antigravity.cli.agentModeAcceptEdits' },
  { value: 'plan', labelKey: 'antigravity.cli.agentModePlan' },
]

const TOOL_PERMISSIONS = [
  'request-review',
  'proceed-in-sandbox',
  'always-proceed',
  'strict',
]

const ARTIFACT_REVIEW_POLICIES = [
  'asks-for-review',
  'agent-decides',
  'always-proceed',
]

const ALT_SCREEN_MODES = ['default', 'always', 'never']

const COLOR_SCHEMES = [
  'terminal',
  'light',
  'solarized light',
  'colorblind-friendly light',
  'dark',
  'solarized dark',
  'colorblind-friendly dark',
  'tokyo night',
  'adaptive',
]

const LIGHT_COLOR_SCHEMES = [
  'light',
  'solarized light',
  'colorblind-friendly light',
  'terminal',
]

const DARK_COLOR_SCHEMES = [
  'dark',
  'solarized dark',
  'colorblind-friendly dark',
  'tokyo night',
  'terminal',
]

const VERBOSITIES = ['high', 'medium', 'low']
const RUNNING_LIGHT_SPEEDS = ['fast', 'medium', 'slow', 'off']
const QUEUED_MESSAGES = ['queue', 'send-immediately']
const PICKER_GROUPINGS = ['none', 'grouped']
const EDITOR_MODES = ['default', 'vim']
const USAGE_INDICATOR_OPTIONS = ['context', 'quota', 'reset']

const DESKTOP_PERMISSION_PRESETS = [
  { value: UNSET_VALUE, label: 'Unset (Default)' },
  {
    value: 'AGENT_PERMISSION_PRESET_REQUEST_REVIEW',
    label: 'Request Review',
  },
  { value: 'AGENT_PERMISSION_PRESET_AUTO', label: 'Auto' },
  { value: 'AGENT_PERMISSION_PRESET_TURBO', label: 'Turbo' },
]

const DESKTOP_AUTO_EXECUTION_POLICIES = [
  { value: UNSET_VALUE, label: 'Unset (Default)' },
  { value: 'CASCADE_COMMANDS_AUTO_EXECUTION_OFF', label: 'Off / Ask' },
  { value: 'CASCADE_COMMANDS_AUTO_EXECUTION_AUTO', label: 'Auto' },
  { value: 'CASCADE_COMMANDS_AUTO_EXECUTION_EAGER', label: 'Eager' },
]

const DESKTOP_FILE_ACCESS_POLICIES = [
  { value: UNSET_VALUE, label: 'Unset (Default)' },
  { value: 'AGENT_SETTING_POLICY_DENY', label: 'Deny' },
  { value: 'AGENT_SETTING_POLICY_ASK', label: 'Ask' },
  { value: 'AGENT_SETTING_POLICY_ALLOW', label: 'Allow' },
]

function formatResetTime(iso?: string | null): string {
  if (!iso) return ''
  const date = new Date(iso)
  if (Number.isNaN(date.getTime())) return iso
  return date.toLocaleString()
}

export function AntigravityConfigPage() {
  const { t } = useTranslation()
  const configStatus = useAntigravityStore(state => state.configStatus)
  const config = useAntigravityStore(state => state.config)
  const cliStatus = useAntigravityStore(state => state.cliStatus)
  const models = useAntigravityStore(state => state.models)
  const quota = useAntigravityStore(state => state.quota)
  const isSaving = useAntigravityStore(state => state.isSaving)
  const isLoadingModels = useAntigravityStore(state => state.isLoadingModels)
  const isLoadingQuota = useAntigravityStore(state => state.isLoadingQuota)
  const quotaError = useAntigravityStore(state => state.quotaError)
  const loadConfigStatus = useAntigravityStore(state => state.loadConfigStatus)
  const loadConfig = useAntigravityStore(state => state.loadConfig)
  const loadCliStatus = useAntigravityStore(state => state.loadCliStatus)
  const loadModels = useAntigravityStore(state => state.loadModels)
  const loadQuota = useAntigravityStore(state => state.loadQuota)
  const saveCliSettings = useAntigravityStore(state => state.saveCliSettings)
  const addTrustedWorkspace = useAntigravityStore(
    state => state.addTrustedWorkspace
  )
  const removeTrustedWorkspace = useAntigravityStore(
    state => state.removeTrustedWorkspace
  )
  const saveDesktopSettings = useAntigravityStore(
    state => state.saveDesktopSettings
  )
  const createTerminal = useTerminalStore(state => state.createTerminal)
  const setCurrentView = useUIStore(state => state.setCurrentView)
  const setAntigravitySubView = useUIStore(state => state.setAntigravitySubView)

  const [cliDraft, setCliDraft] = useState<AntigravityCliSettings | null>(null)
  const [desktopDraft, setDesktopDraft] =
    useState<AntigravityDesktopUserSettings | null>(null)
  const [lastSyncedConfig, setLastSyncedConfig] = useState(config)
  const [newWorkspaceInput, setNewWorkspaceInput] = useState('')
  const [newRuleInputs, setNewRuleInputs] = useState({
    allow: '',
    ask: '',
    deny: '',
  })

  if (config !== lastSyncedConfig) {
    setLastSyncedConfig(config)
    if (config) {
      setCliDraft(config.cli)
      setDesktopDraft(config.desktop)
    }
  }

  useEffect(() => {
    void loadConfigStatus()
    void loadConfig()
    void loadCliStatus()
  }, [loadConfigStatus, loadConfig, loadCliStatus])

  const handleRefreshAll = () => {
    void loadConfigStatus()
    void loadConfig()
    void loadCliStatus()
  }

  const handleLaunchExternal = async () => {
    const result = await commands.launchAgy(null, null)
    if (result.status === 'ok') {
      toast.success(t('antigravity.cli.launchExternalSuccess'))
    } else {
      toast.error(result.error)
    }
  }

  const handleLaunchInTerminal = async () => {
    const result = await commands.getAgyLaunchCommand(null)
    if (result.status !== 'ok') {
      toast.error(result.error)
      return
    }
    setCurrentView('antigravity')
    setAntigravitySubView('terminal')
    createTerminal('agy', undefined, {
      prefillCommand: result.data,
      autoExecute: true,
    })
    toast.success(t('antigravity.cli.launchTerminalSuccess'))
  }

  const handleSaveCli = async () => {
    if (!cliDraft) return
    const ok = await saveCliSettings(cliDraft)
    if (ok) {
      toast.success(t('antigravity.cli.saved'))
    } else {
      toast.error(
        useAntigravityStore.getState().error ?? t('antigravity.cli.saveFailed')
      )
    }
  }

  const handleSaveDesktop = async () => {
    if (!desktopDraft) return
    const ok = await saveDesktopSettings(desktopDraft)
    if (ok) {
      toast.success(t('antigravity.desktop.saved'))
    } else {
      toast.error(
        useAntigravityStore.getState().error ??
          t('antigravity.desktop.saveFailed')
      )
    }
  }

  const handlePickWorkspaceFolder = async () => {
    const selected = await open({ directory: true })
    if (typeof selected === 'string' && selected.trim()) {
      const ok = await addTrustedWorkspace(selected)
      if (ok) toast.success(t('antigravity.workspaces.added'))
    }
  }

  const handleAddWorkspaceFromInput = async () => {
    if (!newWorkspaceInput.trim()) return
    const ok = await addTrustedWorkspace(newWorkspaceInput.trim())
    if (ok) {
      setNewWorkspaceInput('')
      toast.success(t('antigravity.workspaces.added'))
    }
  }

  const handleAddPermissionRule = (bucket: 'allow' | 'ask' | 'deny') => {
    if (!cliDraft) return
    const value = newRuleInputs[bucket].trim()
    if (!value) return
    const perms = cliDraft.permissions ?? {}
    const existing = perms[bucket] ?? []
    if (existing.includes(value)) {
      setNewRuleInputs({ ...newRuleInputs, [bucket]: '' })
      return
    }
    setCliDraft({
      ...cliDraft,
      permissions: {
        ...perms,
        [bucket]: [...existing, value],
      },
    })
    setNewRuleInputs({ ...newRuleInputs, [bucket]: '' })
  }

  const handleRemovePermissionRule = (
    bucket: 'allow' | 'ask' | 'deny',
    rule: string
  ) => {
    if (!cliDraft) return
    const perms = cliDraft.permissions ?? {}
    setCliDraft({
      ...cliDraft,
      permissions: {
        ...perms,
        [bucket]: (perms[bucket] ?? []).filter(item => item !== rule),
      },
    })
  }

  const toggleUsageIndicator = (indicator: string, checked: boolean) => {
    if (!cliDraft) return
    const current = cliDraft.usageIndicators ?? []
    const next = checked
      ? Array.from(new Set([...current, indicator]))
      : current.filter(item => item !== indicator)
    setCliDraft({ ...cliDraft, usageIndicators: next })
  }

  const agentModeSelectValue =
    cliDraft?.agentMode === undefined || cliDraft?.agentMode === null
      ? UNSET_VALUE
      : cliDraft.agentMode === ''
        ? '__default__'
        : cliDraft.agentMode

  return (
    <div className="flex flex-col h-full">
      <div className="flex items-center justify-between p-4 border-b">
        <div>
          <h1 className="text-xl font-semibold">{t('antigravity.title')}</h1>
          <p className="text-xs text-muted-foreground mt-0.5">
            {configStatus?.rootDir ?? '~/.gemini'}
          </p>
        </div>
        <div className="flex items-center gap-2">
          <Button variant="outline" size="sm" onClick={handleRefreshAll}>
            <RefreshCw className="h-4 w-4 mr-1.5" />
            {t('common.refresh')}
          </Button>
          <Button
            variant="outline"
            size="sm"
            onClick={() => void handleLaunchInTerminal()}
          >
            <Terminal className="h-4 w-4 mr-1.5" />
            {t('antigravity.cli.launchTerminal')}
          </Button>
          <Button size="sm" onClick={() => void handleLaunchExternal()}>
            <ExternalLink className="h-4 w-4 mr-1.5" />
            {t('antigravity.cli.launchExternal')}
          </Button>
        </div>
      </div>

      <div className="flex-1 overflow-y-auto p-4 space-y-4">
        {/* Status & Quota Card */}
        <Card>
          <CardHeader className="pb-3">
            <div className="flex items-center justify-between flex-wrap gap-2">
              <CardTitle className="text-base">
                {t('antigravity.status.title')}
              </CardTitle>
              <div className="flex items-center gap-2 flex-wrap">
                <Badge
                  variant={cliStatus?.installed ? 'default' : 'destructive'}
                >
                  {cliStatus?.installed
                    ? `agy ${cliStatus.version ?? ''}`
                    : t('antigravity.status.cliNotInstalled')}
                </Badge>
                <Badge
                  variant={
                    cliStatus?.desktopInstalled ? 'secondary' : 'outline'
                  }
                >
                  {cliStatus?.desktopInstalled
                    ? t('antigravity.status.desktopDetected')
                    : t('antigravity.status.desktopNotDetected')}
                </Badge>
                {cliDraft?.modelProvider && (
                  <Badge variant="outline">
                    provider: {cliDraft.modelProvider}
                  </Badge>
                )}
                <Button
                  variant="outline"
                  size="sm"
                  disabled={!cliStatus?.installed || isLoadingQuota}
                  onClick={() => void loadQuota()}
                >
                  <Gauge className="h-3.5 w-3.5 mr-1.5" />
                  {isLoadingQuota
                    ? t('common.loading')
                    : t('antigravity.quota.check')}
                </Button>
              </div>
            </div>
          </CardHeader>
          <CardContent className="space-y-3 text-xs">
            {configStatus && (
              <div className="grid grid-cols-1 md:grid-cols-3 gap-2 text-muted-foreground">
                <div className="rounded border p-2">
                  <div className="font-medium text-foreground">
                    CLI settings.json
                  </div>
                  <div className="font-mono truncate mt-0.5">
                    {configStatus.cliSettingsPath}
                  </div>
                </div>
                <div className="rounded border p-2">
                  <div className="font-medium text-foreground">
                    Desktop / Shared config.json
                  </div>
                  <div className="font-mono truncate mt-0.5">
                    {configStatus.desktopConfigPath}
                  </div>
                </div>
                <div className="rounded border p-2">
                  <div className="font-medium text-foreground">
                    Shared mcp_config.json ({configStatus.mcpServerCount})
                  </div>
                  <div className="font-mono truncate mt-0.5">
                    {configStatus.mcpConfigPath}
                  </div>
                </div>
              </div>
            )}

            {quotaError && (
              <div className="rounded border border-destructive/40 bg-destructive/10 px-3 py-2 text-destructive">
                {quotaError}
              </div>
            )}

            {quota && quota.groups.length > 0 && (
              <div className="grid grid-cols-1 md:grid-cols-2 gap-3 pt-1">
                {quota.groups.map(group => (
                  <div
                    key={group.name}
                    className="rounded-md border p-3 space-y-2"
                  >
                    <div className="font-medium text-sm">{group.name}</div>
                    {group.buckets.map(bucket => {
                      const pct = Math.round(bucket.remainingFraction * 100)
                      return (
                        <div key={bucket.id} className="space-y-1">
                          <div className="flex items-center justify-between text-xs">
                            <span>{bucket.name}</span>
                            <span className="font-mono text-muted-foreground">
                              {bucket.disabled
                                ? t('antigravity.quota.disabled')
                                : `${pct}%`}
                            </span>
                          </div>
                          {!bucket.disabled && (
                            <div className="h-1.5 w-full rounded-full bg-muted overflow-hidden">
                              <div
                                className="h-full bg-primary transition-all"
                                style={{ width: `${pct}%` }}
                              />
                            </div>
                          )}
                          {bucket.resetTime && (
                            <div className="text-[11px] text-muted-foreground">
                              {t('antigravity.quota.resetsAt', {
                                time: formatResetTime(bucket.resetTime),
                              })}
                            </div>
                          )}
                        </div>
                      )
                    })}
                  </div>
                ))}
              </div>
            )}
          </CardContent>
        </Card>

        {cliDraft && desktopDraft && (
          <Tabs defaultValue="cli" className="w-full">
            <TabsList>
              <TabsTrigger value="cli">
                {t('antigravity.tabs.cliSettings')}
              </TabsTrigger>
              <TabsTrigger value="permissions">
                {t('antigravity.tabs.permissions')}
              </TabsTrigger>
              <TabsTrigger value="workspaces">
                {t('antigravity.tabs.workspaces')} (
                {(cliDraft.trustedWorkspaces ?? []).length})
              </TabsTrigger>
              <TabsTrigger value="desktop">
                {t('antigravity.tabs.desktopSettings')}
              </TabsTrigger>
            </TabsList>

            {/* Tab 1: CLI Settings */}
            <TabsContent value="cli" className="space-y-4 mt-4">
              <Card>
                <CardHeader className="pb-3 flex flex-row items-center justify-between">
                  <CardTitle className="text-base">
                    {t('antigravity.cli.modelSection')}
                  </CardTitle>
                  <Button
                    variant="outline"
                    size="sm"
                    disabled={!cliStatus?.installed || isLoadingModels}
                    onClick={() => void loadModels()}
                  >
                    <RefreshCw className="h-3.5 w-3.5 mr-1.5" />
                    {isLoadingModels
                      ? t('common.loading')
                      : t('antigravity.cli.fetchModels')}
                  </Button>
                </CardHeader>
                <CardContent className="space-y-4">
                  <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
                    <div className="space-y-1.5">
                      <Label htmlFor="agy-model">
                        {t('antigravity.cli.defaultModel')}
                      </Label>
                      <Input
                        id="agy-model"
                        list="agy-model-options"
                        value={cliDraft.model ?? ''}
                        onChange={e =>
                          setCliDraft({
                            ...cliDraft,
                            model: e.target.value || undefined,
                          })
                        }
                        placeholder="Gemini 4 Neon (High)"
                      />
                    </div>
                    <div className="space-y-1.5">
                      <Label htmlFor="agy-orch-planner">
                        {t('antigravity.cli.orchestratorPlanner')}
                      </Label>
                      <Input
                        id="agy-orch-planner"
                        list="agy-model-options"
                        value={cliDraft.orchestratorPlanner ?? ''}
                        onChange={e =>
                          setCliDraft({
                            ...cliDraft,
                            orchestratorPlanner: e.target.value || undefined,
                          })
                        }
                        placeholder={t('antigravity.cli.roleDefault')}
                      />
                    </div>
                    <div className="space-y-1.5">
                      <Label htmlFor="agy-orch-executor">
                        {t('antigravity.cli.orchestratorExecutor')}
                      </Label>
                      <Input
                        id="agy-orch-executor"
                        list="agy-model-options"
                        value={cliDraft.orchestratorExecutor ?? ''}
                        onChange={e =>
                          setCliDraft({
                            ...cliDraft,
                            orchestratorExecutor: e.target.value || undefined,
                          })
                        }
                        placeholder={t('antigravity.cli.roleDefault')}
                      />
                    </div>
                  </div>
                  <datalist id="agy-model-options">
                    {models.map(m => (
                      <option key={m.id} value={m.label}>
                        {m.id}
                      </option>
                    ))}
                  </datalist>
                </CardContent>
              </Card>

              <Card>
                <CardHeader className="pb-3">
                  <CardTitle className="text-base">
                    {t('antigravity.cli.safetySection')}
                  </CardTitle>
                </CardHeader>
                <CardContent className="space-y-4">
                  <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
                    <div className="space-y-1.5">
                      <Label>{t('antigravity.cli.agentMode')}</Label>
                      <Select
                        value={agentModeSelectValue}
                        onValueChange={val =>
                          setCliDraft({
                            ...cliDraft,
                            agentMode:
                              val === UNSET_VALUE
                                ? undefined
                                : val === '__default__'
                                  ? ''
                                  : val,
                          })
                        }
                      >
                        <SelectTrigger>
                          <SelectValue />
                        </SelectTrigger>
                        <SelectContent>
                          {AGENT_MODES.map(mode => (
                            <SelectItem key={mode.value} value={mode.value}>
                              {t(mode.labelKey)}
                            </SelectItem>
                          ))}
                        </SelectContent>
                      </Select>
                    </div>

                    <div className="space-y-1.5">
                      <Label>{t('antigravity.cli.toolPermission')}</Label>
                      <Select
                        value={cliDraft.toolPermission ?? 'request-review'}
                        onValueChange={val =>
                          setCliDraft({ ...cliDraft, toolPermission: val })
                        }
                      >
                        <SelectTrigger>
                          <SelectValue />
                        </SelectTrigger>
                        <SelectContent>
                          {TOOL_PERMISSIONS.map(item => (
                            <SelectItem key={item} value={item}>
                              {item}
                            </SelectItem>
                          ))}
                        </SelectContent>
                      </Select>
                    </div>

                    <div className="space-y-1.5">
                      <Label>{t('antigravity.cli.artifactReviewPolicy')}</Label>
                      <Select
                        value={
                          cliDraft.artifactReviewPolicy ?? 'asks-for-review'
                        }
                        onValueChange={val =>
                          setCliDraft({
                            ...cliDraft,
                            artifactReviewPolicy: val,
                          })
                        }
                      >
                        <SelectTrigger>
                          <SelectValue />
                        </SelectTrigger>
                        <SelectContent>
                          {ARTIFACT_REVIEW_POLICIES.map(item => (
                            <SelectItem key={item} value={item}>
                              {item}
                            </SelectItem>
                          ))}
                        </SelectContent>
                      </Select>
                    </div>
                  </div>

                  <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
                    <div className="flex items-center justify-between rounded-md border p-3">
                      <Label htmlFor="agy-sandbox">
                        {t('antigravity.cli.enableTerminalSandbox')}
                      </Label>
                      <Switch
                        id="agy-sandbox"
                        checked={cliDraft.enableTerminalSandbox}
                        onCheckedChange={checked =>
                          setCliDraft({
                            ...cliDraft,
                            enableTerminalSandbox: checked,
                          })
                        }
                      />
                    </div>
                    <div className="flex items-center justify-between rounded-md border p-3">
                      <Label htmlFor="agy-nonws">
                        {t('antigravity.cli.allowNonWorkspaceAccess')}
                      </Label>
                      <Switch
                        id="agy-nonws"
                        checked={cliDraft.allowNonWorkspaceAccess}
                        onCheckedChange={checked =>
                          setCliDraft({
                            ...cliDraft,
                            allowNonWorkspaceAccess: checked,
                          })
                        }
                      />
                    </div>
                  </div>
                </CardContent>
              </Card>

              <Card>
                <CardHeader className="pb-3">
                  <CardTitle className="text-base">
                    {t('antigravity.cli.displaySection')}
                  </CardTitle>
                </CardHeader>
                <CardContent className="space-y-4">
                  <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
                    <div className="space-y-1.5">
                      <Label>{t('antigravity.cli.colorScheme')}</Label>
                      <Select
                        value={cliDraft.colorScheme ?? 'terminal'}
                        onValueChange={val =>
                          setCliDraft({ ...cliDraft, colorScheme: val })
                        }
                      >
                        <SelectTrigger>
                          <SelectValue />
                        </SelectTrigger>
                        <SelectContent>
                          {COLOR_SCHEMES.map(item => (
                            <SelectItem key={item} value={item}>
                              {item}
                            </SelectItem>
                          ))}
                        </SelectContent>
                      </Select>
                    </div>

                    <div className="space-y-1.5">
                      <Label>{t('antigravity.cli.altScreenMode')}</Label>
                      <Select
                        value={cliDraft.altScreenMode ?? 'default'}
                        onValueChange={val =>
                          setCliDraft({ ...cliDraft, altScreenMode: val })
                        }
                      >
                        <SelectTrigger>
                          <SelectValue />
                        </SelectTrigger>
                        <SelectContent>
                          {ALT_SCREEN_MODES.map(item => (
                            <SelectItem key={item} value={item}>
                              {item}
                            </SelectItem>
                          ))}
                        </SelectContent>
                      </Select>
                    </div>

                    <div className="space-y-1.5">
                      <Label>{t('antigravity.cli.verbosity')}</Label>
                      <Select
                        value={cliDraft.verbosity ?? 'medium'}
                        onValueChange={val =>
                          setCliDraft({ ...cliDraft, verbosity: val })
                        }
                      >
                        <SelectTrigger>
                          <SelectValue />
                        </SelectTrigger>
                        <SelectContent>
                          {VERBOSITIES.map(item => (
                            <SelectItem key={item} value={item}>
                              {item}
                            </SelectItem>
                          ))}
                        </SelectContent>
                      </Select>
                    </div>

                    {cliDraft.colorScheme === 'adaptive' && (
                      <>
                        <div className="space-y-1.5">
                          <Label>{t('antigravity.cli.lightColorScheme')}</Label>
                          <Select
                            value={cliDraft.lightColorScheme ?? 'light'}
                            onValueChange={val =>
                              setCliDraft({
                                ...cliDraft,
                                lightColorScheme: val,
                              })
                            }
                          >
                            <SelectTrigger>
                              <SelectValue />
                            </SelectTrigger>
                            <SelectContent>
                              {LIGHT_COLOR_SCHEMES.map(item => (
                                <SelectItem key={item} value={item}>
                                  {item}
                                </SelectItem>
                              ))}
                            </SelectContent>
                          </Select>
                        </div>
                        <div className="space-y-1.5">
                          <Label>{t('antigravity.cli.darkColorScheme')}</Label>
                          <Select
                            value={cliDraft.darkColorScheme ?? 'dark'}
                            onValueChange={val =>
                              setCliDraft({ ...cliDraft, darkColorScheme: val })
                            }
                          >
                            <SelectTrigger>
                              <SelectValue />
                            </SelectTrigger>
                            <SelectContent>
                              {DARK_COLOR_SCHEMES.map(item => (
                                <SelectItem key={item} value={item}>
                                  {item}
                                </SelectItem>
                              ))}
                            </SelectContent>
                          </Select>
                        </div>
                      </>
                    )}

                    <div className="space-y-1.5">
                      <Label>{t('antigravity.cli.runningLightSpeed')}</Label>
                      <Select
                        value={cliDraft.runningLightSpeed ?? 'medium'}
                        onValueChange={val =>
                          setCliDraft({ ...cliDraft, runningLightSpeed: val })
                        }
                      >
                        <SelectTrigger>
                          <SelectValue />
                        </SelectTrigger>
                        <SelectContent>
                          {RUNNING_LIGHT_SPEEDS.map(item => (
                            <SelectItem key={item} value={item}>
                              {item}
                            </SelectItem>
                          ))}
                        </SelectContent>
                      </Select>
                    </div>

                    <div className="space-y-1.5">
                      <Label>{t('antigravity.cli.queuedMessages')}</Label>
                      <Select
                        value={cliDraft.queuedMessages ?? 'queue'}
                        onValueChange={val =>
                          setCliDraft({ ...cliDraft, queuedMessages: val })
                        }
                      >
                        <SelectTrigger>
                          <SelectValue />
                        </SelectTrigger>
                        <SelectContent>
                          {QUEUED_MESSAGES.map(item => (
                            <SelectItem key={item} value={item}>
                              {item}
                            </SelectItem>
                          ))}
                        </SelectContent>
                      </Select>
                    </div>

                    <div className="space-y-1.5">
                      <Label>{t('antigravity.cli.pickerGrouping')}</Label>
                      <Select
                        value={cliDraft.pickerGrouping ?? 'none'}
                        onValueChange={val =>
                          setCliDraft({ ...cliDraft, pickerGrouping: val })
                        }
                      >
                        <SelectTrigger>
                          <SelectValue />
                        </SelectTrigger>
                        <SelectContent>
                          {PICKER_GROUPINGS.map(item => (
                            <SelectItem key={item} value={item}>
                              {item}
                            </SelectItem>
                          ))}
                        </SelectContent>
                      </Select>
                    </div>

                    <div className="space-y-1.5">
                      <Label>{t('antigravity.cli.editorMode')}</Label>
                      <Select
                        value={cliDraft.editorMode ?? 'default'}
                        onValueChange={val =>
                          setCliDraft({ ...cliDraft, editorMode: val })
                        }
                      >
                        <SelectTrigger>
                          <SelectValue />
                        </SelectTrigger>
                        <SelectContent>
                          {EDITOR_MODES.map(item => (
                            <SelectItem key={item} value={item}>
                              {item}
                            </SelectItem>
                          ))}
                        </SelectContent>
                      </Select>
                    </div>
                  </div>

                  <div className="space-y-2">
                    <Label>{t('antigravity.cli.usageIndicators')}</Label>
                    <div className="flex items-center gap-4 flex-wrap">
                      {USAGE_INDICATOR_OPTIONS.map(indicator => (
                        <label
                          key={indicator}
                          className="flex items-center gap-2 text-sm cursor-pointer"
                        >
                          <Checkbox
                            checked={(cliDraft.usageIndicators ?? []).includes(
                              indicator
                            )}
                            onCheckedChange={checked =>
                              toggleUsageIndicator(indicator, checked === true)
                            }
                          />
                          <span>{indicator}</span>
                        </label>
                      ))}
                    </div>
                  </div>

                  <div className="grid grid-cols-1 md:grid-cols-3 gap-3">
                    <div className="flex items-center justify-between rounded-md border p-3">
                      <Label htmlFor="agy-thinking">
                        {t('antigravity.cli.showThinking')}
                      </Label>
                      <Switch
                        id="agy-thinking"
                        checked={cliDraft.showThinking}
                        onCheckedChange={checked =>
                          setCliDraft({ ...cliDraft, showThinking: checked })
                        }
                      />
                    </div>
                    <div className="flex items-center justify-between rounded-md border p-3">
                      <Label htmlFor="agy-notifications">
                        {t('antigravity.cli.notifications')}
                      </Label>
                      <Switch
                        id="agy-notifications"
                        checked={cliDraft.notifications}
                        onCheckedChange={checked =>
                          setCliDraft({ ...cliDraft, notifications: checked })
                        }
                      />
                    </div>
                    <div className="flex items-center justify-between rounded-md border p-3">
                      <Label htmlFor="agy-credits">
                        {t('antigravity.cli.useG1Credits')}
                      </Label>
                      <Switch
                        id="agy-credits"
                        checked={cliDraft.useG1Credits}
                        onCheckedChange={checked =>
                          setCliDraft({ ...cliDraft, useG1Credits: checked })
                        }
                      />
                    </div>
                    <div className="flex items-center justify-between rounded-md border p-3">
                      <Label htmlFor="agy-copy-select">
                        {t('antigravity.cli.copyOnSelect')}
                      </Label>
                      <Switch
                        id="agy-copy-select"
                        checked={cliDraft.copyOnSelect}
                        onCheckedChange={checked =>
                          setCliDraft({ ...cliDraft, copyOnSelect: checked })
                        }
                      />
                    </div>
                    <div className="flex items-center justify-between rounded-md border p-3">
                      <Label htmlFor="agy-tips">
                        {t('antigravity.cli.showTips')}
                      </Label>
                      <Switch
                        id="agy-tips"
                        checked={cliDraft.showTips}
                        onCheckedChange={checked =>
                          setCliDraft({ ...cliDraft, showTips: checked })
                        }
                      />
                    </div>
                    <div className="flex items-center justify-between rounded-md border p-3">
                      <Label htmlFor="agy-survey">
                        {t('antigravity.cli.showFeedbackSurvey')}
                      </Label>
                      <Switch
                        id="agy-survey"
                        checked={cliDraft.showFeedbackSurvey}
                        onCheckedChange={checked =>
                          setCliDraft({
                            ...cliDraft,
                            showFeedbackSurvey: checked,
                          })
                        }
                      />
                    </div>
                  </div>
                </CardContent>
              </Card>

              <div className="flex justify-end">
                <Button
                  onClick={() => void handleSaveCli()}
                  disabled={isSaving}
                >
                  <Save className="h-4 w-4 mr-1.5" />
                  {t('antigravity.cli.saveSettings')}
                </Button>
              </div>
            </TabsContent>

            {/* Tab 2: Fine-grained Permissions */}
            <TabsContent value="permissions" className="space-y-4 mt-4">
              <p className="text-xs text-muted-foreground">
                {t('antigravity.permissions.hint')}
              </p>
              {(['allow', 'ask', 'deny'] as const).map(bucket => (
                <Card key={bucket}>
                  <CardHeader className="pb-2">
                    <CardTitle className="text-sm uppercase tracking-wide">
                      {bucket} ({(cliDraft.permissions?.[bucket] ?? []).length})
                    </CardTitle>
                  </CardHeader>
                  <CardContent className="space-y-2">
                    <div className="flex gap-2">
                      <Input
                        value={newRuleInputs[bucket]}
                        onChange={e =>
                          setNewRuleInputs({
                            ...newRuleInputs,
                            [bucket]: e.target.value,
                          })
                        }
                        onKeyDown={e => {
                          if (e.key === 'Enter') {
                            e.preventDefault()
                            handleAddPermissionRule(bucket)
                          }
                        }}
                        placeholder="command(git status) / read_url(github.com)"
                        className="font-mono text-xs"
                      />
                      <Button
                        variant="outline"
                        size="sm"
                        onClick={() => handleAddPermissionRule(bucket)}
                      >
                        <Plus className="h-4 w-4 mr-1" />
                        {t('common.add')}
                      </Button>
                    </div>
                    <div className="flex flex-wrap gap-1.5">
                      {(cliDraft.permissions?.[bucket] ?? []).map(rule => (
                        <Badge
                          key={rule}
                          variant="secondary"
                          className="font-mono text-xs gap-1.5 pr-1"
                        >
                          <span>{rule}</span>
                          <button
                            type="button"
                            className="hover:text-destructive"
                            onClick={() =>
                              handleRemovePermissionRule(bucket, rule)
                            }
                            aria-label={`Remove ${rule}`}
                          >
                            <Trash2 className="h-3 w-3" />
                          </button>
                        </Badge>
                      ))}
                    </div>
                  </CardContent>
                </Card>
              ))}
              <div className="flex justify-end">
                <Button
                  onClick={() => void handleSaveCli()}
                  disabled={isSaving}
                >
                  <Save className="h-4 w-4 mr-1.5" />
                  {t('antigravity.cli.saveSettings')}
                </Button>
              </div>
            </TabsContent>

            {/* Tab 3: Trusted Workspaces */}
            <TabsContent value="workspaces" className="space-y-4 mt-4">
              <Card>
                <CardHeader className="pb-3 flex flex-row items-center justify-between">
                  <CardTitle className="text-base">
                    {t('antigravity.workspaces.title')}
                  </CardTitle>
                  <Button
                    variant="outline"
                    size="sm"
                    onClick={() => void handlePickWorkspaceFolder()}
                  >
                    <FolderPlus className="h-4 w-4 mr-1.5" />
                    {t('antigravity.workspaces.browse')}
                  </Button>
                </CardHeader>
                <CardContent className="space-y-3">
                  <div className="flex gap-2">
                    <Input
                      value={newWorkspaceInput}
                      onChange={e => setNewWorkspaceInput(e.target.value)}
                      onKeyDown={e => {
                        if (e.key === 'Enter') {
                          e.preventDefault()
                          void handleAddWorkspaceFromInput()
                        }
                      }}
                      placeholder="/path/to/workspace"
                      className="font-mono text-xs"
                    />
                    <Button
                      variant="outline"
                      size="sm"
                      onClick={() => void handleAddWorkspaceFromInput()}
                    >
                      <Plus className="h-4 w-4 mr-1" />
                      {t('common.add')}
                    </Button>
                  </div>
                  {(cliDraft.trustedWorkspaces ?? []).length === 0 ? (
                    <p className="text-xs text-muted-foreground py-4 text-center">
                      {t('antigravity.workspaces.empty')}
                    </p>
                  ) : (
                    <div className="divide-y rounded-md border">
                      {(cliDraft.trustedWorkspaces ?? []).map(path => (
                        <div
                          key={path}
                          className="flex items-center justify-between px-3 py-2 text-xs font-mono"
                        >
                          <span className="truncate">{path}</span>
                          <Button
                            variant="ghost"
                            size="icon-sm"
                            onClick={() => void removeTrustedWorkspace(path)}
                            title={t('common.delete')}
                          >
                            <Trash2 className="h-3.5 w-3.5 text-destructive" />
                          </Button>
                        </div>
                      ))}
                    </div>
                  )}
                </CardContent>
              </Card>
            </TabsContent>

            {/* Tab 4: Desktop & Shared Config */}
            <TabsContent value="desktop" className="space-y-4 mt-4">
              <Card>
                <CardHeader className="pb-3">
                  <CardTitle className="text-base">
                    {t('antigravity.desktop.title')}
                  </CardTitle>
                </CardHeader>
                <CardContent className="space-y-4">
                  <div className="grid grid-cols-1 md:grid-cols-3 gap-4">
                    <div className="space-y-1.5">
                      <Label>{t('antigravity.desktop.permissionPreset')}</Label>
                      <Select
                        value={desktopDraft.permissionPreset ?? UNSET_VALUE}
                        onValueChange={val =>
                          setDesktopDraft({
                            ...desktopDraft,
                            permissionPreset:
                              val === UNSET_VALUE ? undefined : val,
                          })
                        }
                      >
                        <SelectTrigger>
                          <SelectValue />
                        </SelectTrigger>
                        <SelectContent>
                          {DESKTOP_PERMISSION_PRESETS.map(item => (
                            <SelectItem key={item.value} value={item.value}>
                              {item.label}
                            </SelectItem>
                          ))}
                        </SelectContent>
                      </Select>
                    </div>

                    <div className="space-y-1.5">
                      <Label>
                        {t('antigravity.desktop.autoExecutionPolicy')}
                      </Label>
                      <Select
                        value={desktopDraft.autoExecutionPolicy ?? UNSET_VALUE}
                        onValueChange={val =>
                          setDesktopDraft({
                            ...desktopDraft,
                            autoExecutionPolicy:
                              val === UNSET_VALUE ? undefined : val,
                          })
                        }
                      >
                        <SelectTrigger>
                          <SelectValue />
                        </SelectTrigger>
                        <SelectContent>
                          {DESKTOP_AUTO_EXECUTION_POLICIES.map(item => (
                            <SelectItem key={item.value} value={item.value}>
                              {item.label}
                            </SelectItem>
                          ))}
                        </SelectContent>
                      </Select>
                    </div>

                    <div className="space-y-1.5">
                      <Label>
                        {t('antigravity.desktop.nonWorkspaceFileAccess')}
                      </Label>
                      <Select
                        value={
                          desktopDraft.nonWorkspaceFileAccessPolicy ??
                          UNSET_VALUE
                        }
                        onValueChange={val =>
                          setDesktopDraft({
                            ...desktopDraft,
                            nonWorkspaceFileAccessPolicy:
                              val === UNSET_VALUE ? undefined : val,
                          })
                        }
                      >
                        <SelectTrigger>
                          <SelectValue />
                        </SelectTrigger>
                        <SelectContent>
                          {DESKTOP_FILE_ACCESS_POLICIES.map(item => (
                            <SelectItem key={item.value} value={item.value}>
                              {item.label}
                            </SelectItem>
                          ))}
                        </SelectContent>
                      </Select>
                    </div>
                  </div>

                  <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
                    <div className="flex items-center justify-between rounded-md border p-3">
                      <Label htmlFor="agy-desk-sandbox">
                        {t('antigravity.desktop.enableTerminalSandbox')}
                      </Label>
                      <Switch
                        id="agy-desk-sandbox"
                        checked={desktopDraft.enableTerminalSandbox ?? false}
                        onCheckedChange={checked =>
                          setDesktopDraft({
                            ...desktopDraft,
                            enableTerminalSandbox: checked,
                          })
                        }
                      />
                    </div>
                    <div className="flex items-center justify-between rounded-md border p-3">
                      <Label htmlFor="agy-desk-adc">
                        {t('antigravity.desktop.enableAdc')}
                      </Label>
                      <Switch
                        id="agy-desk-adc"
                        checked={desktopDraft.enableAdc ?? false}
                        onCheckedChange={checked =>
                          setDesktopDraft({
                            ...desktopDraft,
                            enableAdc: checked,
                          })
                        }
                      />
                    </div>
                  </div>

                  <div className="space-y-1.5">
                    <Label htmlFor="agy-remote-host">
                      {t('antigravity.desktop.remoteControlHostname')}
                    </Label>
                    <Input
                      id="agy-remote-host"
                      value={desktopDraft.remoteControlHostname ?? ''}
                      onChange={e =>
                        setDesktopDraft({
                          ...desktopDraft,
                          remoteControlHostname: e.target.value || undefined,
                        })
                      }
                      placeholder="my-macbook"
                    />
                  </div>

                  <div className="flex justify-end">
                    <Button
                      onClick={() => void handleSaveDesktop()}
                      disabled={isSaving}
                    >
                      <Save className="h-4 w-4 mr-1.5" />
                      {t('antigravity.desktop.saveSettings')}
                    </Button>
                  </div>
                </CardContent>
              </Card>

              <Card>
                <CardHeader className="pb-3">
                  <CardTitle className="text-base">
                    {t('antigravity.desktop.pluginsTitle')} (
                    {config?.plugins.length ?? 0})
                  </CardTitle>
                </CardHeader>
                <CardContent>
                  {!config || config.plugins.length === 0 ? (
                    <p className="text-xs text-muted-foreground">
                      {t('antigravity.desktop.noPlugins')}
                    </p>
                  ) : (
                    <div className="flex flex-wrap gap-2">
                      {config.plugins.map(plugin => (
                        <Badge
                          key={plugin.name}
                          variant={plugin.enabled ? 'default' : 'outline'}
                          className="gap-1"
                        >
                          {plugin.enabled && <Check className="h-3 w-3" />}
                          {plugin.name}
                        </Badge>
                      ))}
                    </div>
                  )}
                </CardContent>
              </Card>
            </TabsContent>
          </Tabs>
        )}
      </div>
    </div>
  )
}
