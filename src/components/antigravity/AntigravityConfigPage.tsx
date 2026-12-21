import { useEffect, useRef, useState } from 'react'
import { useTranslation } from 'react-i18next'
import {
  Check,
  Cpu,
  ExternalLink,
  FileCode2,
  FolderPlus,
  Gauge,
  Monitor,
  Palette,
  Plus,
  RefreshCw,
  Save,
  Search,
  Shield,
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
import {
  Popover,
  PopoverContent,
  PopoverTrigger,
} from '@/components/ui/popover'
import { Switch } from '@/components/ui/switch'
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs'
import {
  Tooltip,
  TooltipContent,
  TooltipTrigger,
} from '@/components/ui/tooltip'
import {
  Select,
  SelectContent,
  SelectGroup,
  SelectItem,
  SelectLabel,
  SelectTrigger,
  SelectValue,
} from '@/components/ui/select'
import { cn } from '@/lib/utils'
import {
  commands,
  type AntigravityCliSettings,
  type AntigravityDesktopUserSettings,
  type AntigravityModelOption,
} from '@/lib/bindings'
import { useTheme } from '@/hooks/use-theme'
import { useAntigravityStore } from '@/store/antigravity-store'
import { useTerminalStore } from '@/store/terminal-store'
import { useUIStore } from '@/store/ui-store'
import {
  AntigravityDisplayPreview,
  ColorSchemeSwatch,
} from './AntigravityDisplayPreview'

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

const PERMISSION_BUCKET_STYLE: Record<
  'allow' | 'ask' | 'deny',
  { card: string; dot: string; badge: string }
> = {
  allow: {
    card: 'border-emerald-500/25',
    dot: 'bg-emerald-500',
    badge: 'bg-emerald-500/10 text-emerald-700 dark:text-emerald-300',
  },
  ask: {
    card: 'border-amber-500/25',
    dot: 'bg-amber-500',
    badge: 'bg-amber-500/10 text-amber-700 dark:text-amber-300',
  },
  deny: {
    card: 'border-destructive/30',
    dot: 'bg-destructive',
    badge: 'bg-destructive/10 text-destructive',
  },
}

function formatResetTime(iso?: string | null): string {
  if (!iso) return ''
  const date = new Date(iso)
  if (Number.isNaN(date.getTime())) return iso
  return date.toLocaleString()
}

function quotaBarColor(pct: number): string {
  if (pct >= 50) return 'bg-emerald-500'
  if (pct >= 20) return 'bg-amber-500'
  return 'bg-destructive'
}

function quotaTextColor(pct: number): string {
  if (pct >= 50) return 'text-foreground'
  if (pct >= 20) return 'text-amber-600 dark:text-amber-400'
  return 'text-destructive'
}

function classifyModelGroup(option: AntigravityModelOption): string {
  const lower = `${option.id} ${option.label}`.toLowerCase()
  if (lower.includes('orchestrator')) return 'Orchestrator'
  if (lower.includes('claude')) return 'Claude'
  if (lower.includes('gemini')) return 'Gemini'
  return 'Other'
}

function groupModelOptions(
  models: AntigravityModelOption[]
): { group: string; items: AntigravityModelOption[] }[] {
  const order = ['Gemini', 'Claude', 'Orchestrator', 'Other']
  const buckets = new Map<string, AntigravityModelOption[]>()
  for (const model of models) {
    const group = classifyModelGroup(model)
    const list = buckets.get(group) ?? []
    list.push(model)
    buckets.set(group, list)
  }
  return order
    .map(group => ({ group, items: buckets.get(group) ?? [] }))
    .filter(entry => entry.items.length > 0)
}

interface ModelSelectProps {
  id: string
  label: string
  value: string | null | undefined
  unsetLabel: string
  models: AntigravityModelOption[]
  loading: boolean
  onChange: (next: string | undefined) => void
}

function ModelSelect({
  id,
  label,
  value,
  unsetLabel,
  models,
  loading,
  onChange,
}: ModelSelectProps) {
  const { t } = useTranslation()
  const trimmed = value?.trim() ?? ''
  // Normalize saved value: settings.json stores label ("Gemini 4 Neon (High)"),
  // but if a config stored an id, map it to the matching option's label.
  const matchedOption = trimmed
    ? models.find(m => m.label === trimmed || m.id === trimmed)
    : undefined
  const resolvedValue = matchedOption
    ? matchedOption.label
    : trimmed || UNSET_VALUE
  const hasCustomSavedValue = Boolean(trimmed) && !matchedOption
  const grouped = groupModelOptions(models)

  return (
    <div className="space-y-1">
      <Label htmlFor={id} className="text-xs font-medium text-muted-foreground">
        {label}
      </Label>
      <Select
        value={resolvedValue}
        onValueChange={next =>
          onChange(next === UNSET_VALUE ? undefined : next)
        }
      >
        <SelectTrigger id={id} aria-label={label} size="sm" className="w-full">
          <SelectValue
            placeholder={
              loading
                ? t('antigravity.cli.modelLoading')
                : t('antigravity.cli.modelSelectPlaceholder')
            }
          />
        </SelectTrigger>
        <SelectContent>
          <SelectItem value={UNSET_VALUE} className="text-muted-foreground">
            {unsetLabel}
          </SelectItem>
          {hasCustomSavedValue && (
            <SelectItem value={trimmed}>{trimmed}</SelectItem>
          )}
          {grouped.map(({ group, items }) => (
            <SelectGroup key={group}>
              <SelectLabel>{group}</SelectLabel>
              {items.map(option => (
                <SelectItem key={option.id} value={option.label}>
                  {option.label}
                </SelectItem>
              ))}
            </SelectGroup>
          ))}
        </SelectContent>
      </Select>
    </div>
  )
}

export function AntigravityConfigPage() {
  const { t } = useTranslation()
  const { theme } = useTheme()
  const [systemPrefersDark, setSystemPrefersDark] = useState(() =>
    typeof window !== 'undefined' && typeof window.matchMedia === 'function'
      ? window.matchMedia('(prefers-color-scheme: dark)').matches
      : false
  )

  useEffect(() => {
    if (
      typeof window === 'undefined' ||
      typeof window.matchMedia !== 'function'
    ) {
      return
    }
    const mq = window.matchMedia('(prefers-color-scheme: dark)')
    const onChange = (event: MediaQueryListEvent) =>
      setSystemPrefersDark(event.matches)
    mq.addEventListener('change', onChange)
    return () => mq.removeEventListener('change', onChange)
  }, [])

  const appIsDark =
    theme === 'dark' || (theme === 'system' && systemPrefersDark)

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

  const [activeTab, setActiveTab] = useState('cli')
  const [cliDraft, setCliDraft] = useState<AntigravityCliSettings | null>(null)
  const [desktopDraft, setDesktopDraft] =
    useState<AntigravityDesktopUserSettings | null>(null)
  const [lastSyncedConfig, setLastSyncedConfig] = useState(config)
  const [newWorkspaceInput, setNewWorkspaceInput] = useState('')
  const [workspaceFilter, setWorkspaceFilter] = useState('')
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

  const autoFetchedCliDataRef = useRef(false)

  useEffect(() => {
    void loadConfigStatus()
    void loadConfig()
    void loadCliStatus()
  }, [loadConfigStatus, loadConfig, loadCliStatus])

  useEffect(() => {
    if (!cliStatus?.installed || autoFetchedCliDataRef.current) return
    autoFetchedCliDataRef.current = true
    void loadQuota()
    void loadModels()
  }, [cliStatus?.installed, loadQuota, loadModels])

  const handleRefreshAll = () => {
    void loadConfigStatus()
    void loadConfig()
    void loadCliStatus()
    if (cliStatus?.installed) {
      void loadQuota()
      void loadModels()
    }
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

  const isCliDirty =
    Boolean(config && cliDraft) &&
    JSON.stringify(cliDraft) !== JSON.stringify(config?.cli)
  const isDesktopDirty =
    Boolean(config && desktopDraft) &&
    JSON.stringify(desktopDraft) !== JSON.stringify(config?.desktop)

  const filteredWorkspaces = (cliDraft?.trustedWorkspaces ?? []).filter(path =>
    workspaceFilter.trim()
      ? path.toLowerCase().includes(workspaceFilter.trim().toLowerCase())
      : true
  )

  const showQuotaStrip =
    Boolean(cliStatus?.installed) ||
    Boolean(quota && quota.groups.length > 0) ||
    Boolean(quotaError)

  const shortWindowLabel = (windowKey: string, fallbackName: string) => {
    const lower = windowKey.toLowerCase()
    if (lower === '5h' || lower.includes('5')) {
      return t('antigravity.quota.window5h')
    }
    if (lower === 'weekly' || lower.includes('week')) {
      return t('antigravity.quota.windowWeekly')
    }
    return fallbackName
  }

  return (
    <div className="flex flex-col h-full">
      {/* Compact Header with inline CLI / Desktop status pills and config-paths popover */}
      <div className="flex items-center justify-between gap-3 px-4 py-3 border-b flex-wrap">
        <div className="flex items-center gap-2.5 flex-wrap min-w-0">
          <h1 className="text-lg font-semibold tracking-tight">
            {t('antigravity.title')}
          </h1>

          <Badge
            variant={cliStatus?.installed ? 'secondary' : 'destructive'}
            className="gap-1.5 font-mono text-[11px] font-medium h-5"
          >
            {cliStatus?.installed && (
              <span className="h-1.5 w-1.5 rounded-full bg-emerald-500" />
            )}
            {cliStatus?.installed
              ? `agy ${cliStatus.version ?? ''}`.trim()
              : t('antigravity.status.cliNotInstalled')}
          </Badge>

          <Badge
            variant={cliStatus?.desktopInstalled ? 'outline' : 'outline'}
            className={cn(
              'text-[11px] h-5',
              cliStatus?.desktopInstalled
                ? 'text-foreground'
                : 'text-muted-foreground'
            )}
          >
            {cliStatus?.desktopInstalled
              ? t('antigravity.status.desktopDetected')
              : t('antigravity.status.desktopNotDetected')}
          </Badge>

          {cliDraft?.modelProvider && (
            <Badge variant="outline" className="font-mono text-[11px] h-5">
              {cliDraft.modelProvider}
            </Badge>
          )}

          {configStatus && (
            <Popover>
              <Tooltip>
                <TooltipTrigger asChild>
                  <PopoverTrigger asChild>
                    <Button
                      variant="ghost"
                      size="icon-sm"
                      className="h-6 w-6 text-muted-foreground"
                      aria-label={t('antigravity.status.configFiles')}
                    >
                      <FileCode2 className="h-3.5 w-3.5" />
                    </Button>
                  </PopoverTrigger>
                </TooltipTrigger>
                <TooltipContent>
                  {t('antigravity.status.configFiles')}
                </TooltipContent>
              </Tooltip>
              <PopoverContent
                align="start"
                className="w-96 p-3 space-y-2 text-xs"
                onCloseAutoFocus={e => e.preventDefault()}
              >
                <div className="font-medium text-foreground">
                  {t('antigravity.status.configFiles')}
                </div>
                <div className="space-y-1.5 text-muted-foreground">
                  <div className="rounded bg-muted/50 px-2.5 py-1.5">
                    <div className="text-[11px] font-medium text-foreground">
                      CLI settings.json
                    </div>
                    <div className="font-mono text-[11px] break-all">
                      {configStatus.cliSettingsPath}
                    </div>
                  </div>
                  <div className="rounded bg-muted/50 px-2.5 py-1.5">
                    <div className="text-[11px] font-medium text-foreground">
                      Desktop / Shared config.json
                    </div>
                    <div className="font-mono text-[11px] break-all">
                      {configStatus.desktopConfigPath}
                    </div>
                  </div>
                  <div className="rounded bg-muted/50 px-2.5 py-1.5">
                    <div className="text-[11px] font-medium text-foreground">
                      Shared mcp_config.json ({configStatus.mcpServerCount})
                    </div>
                    <div className="font-mono text-[11px] break-all">
                      {configStatus.mcpConfigPath}
                    </div>
                  </div>
                </div>
              </PopoverContent>
            </Popover>
          )}
        </div>

        <div className="flex items-center gap-1.5">
          <Tooltip>
            <TooltipTrigger asChild>
              <Button
                variant="outline"
                size="icon-sm"
                onClick={handleRefreshAll}
                aria-label={t('common.refresh')}
              >
                <RefreshCw
                  className={cn(
                    'h-3.5 w-3.5',
                    (isLoadingQuota || isLoadingModels) && 'animate-spin'
                  )}
                />
              </Button>
            </TooltipTrigger>
            <TooltipContent>{t('common.refresh')}</TooltipContent>
          </Tooltip>
          <Button
            variant="outline"
            size="sm"
            onClick={() => void handleLaunchInTerminal()}
          >
            <Terminal className="h-3.5 w-3.5 mr-1.5" />
            {t('antigravity.cli.launchTerminal')}
          </Button>
          <Button size="sm" onClick={() => void handleLaunchExternal()}>
            <ExternalLink className="h-3.5 w-3.5 mr-1.5" />
            {t('antigravity.cli.launchExternal')}
          </Button>
        </div>
      </div>

      {/* Slim Quota Telemetry Strip (~44px tall, auto-populated on open) */}
      {showQuotaStrip && (
        <div className="flex items-center justify-between gap-3 px-4 py-2 border-b bg-muted/25">
          <div className="flex items-center gap-3 flex-1 min-w-0 flex-wrap">
            {quotaError ? (
              <div className="flex items-center gap-2 text-xs text-destructive truncate">
                <Gauge className="h-3.5 w-3.5 shrink-0" />
                <span className="truncate">{quotaError}</span>
              </div>
            ) : quota && quota.groups.length > 0 ? (
              <div className="grid grid-cols-1 lg:grid-cols-2 gap-2 flex-1 min-w-0">
                {quota.groups.map(group => (
                  <div
                    key={group.name}
                    className="flex items-center justify-between gap-3 rounded-md border bg-background/80 px-3 py-1.5 min-w-0"
                  >
                    <span className="text-xs font-medium truncate">
                      {group.name}
                    </span>
                    <div className="flex items-center gap-3 shrink-0">
                      {group.buckets.map(bucket => {
                        const pct = Math.round(bucket.remainingFraction * 100)
                        const windowText = shortWindowLabel(
                          bucket.window,
                          bucket.name
                        )
                        return (
                          <Tooltip key={bucket.id}>
                            <TooltipTrigger asChild>
                              <div className="flex items-center gap-1.5 cursor-default">
                                <span className="text-[11px] text-muted-foreground">
                                  {windowText}
                                </span>
                                {!bucket.disabled && (
                                  <div className="w-12 h-1.5 rounded-full bg-muted overflow-hidden">
                                    <div
                                      className={cn(
                                        'h-full transition-all',
                                        quotaBarColor(pct)
                                      )}
                                      style={{ width: `${pct}%` }}
                                    />
                                  </div>
                                )}
                                <span
                                  className={cn(
                                    'font-mono text-[11px] font-medium tabular-nums',
                                    bucket.disabled
                                      ? 'text-muted-foreground'
                                      : quotaTextColor(pct)
                                  )}
                                >
                                  {bucket.disabled
                                    ? t('antigravity.quota.disabled')
                                    : `${pct}%`}
                                </span>
                              </div>
                            </TooltipTrigger>
                            <TooltipContent className="max-w-xs space-y-1 text-xs">
                              <div className="font-medium">
                                {group.name} · {bucket.name}
                              </div>
                              {bucket.resetTime && (
                                <div className="text-muted-foreground">
                                  {t('antigravity.quota.resetsAt', {
                                    time: formatResetTime(bucket.resetTime),
                                  })}
                                </div>
                              )}
                              {bucket.description && (
                                <div className="text-[11px] opacity-90">
                                  {bucket.description}
                                </div>
                              )}
                            </TooltipContent>
                          </Tooltip>
                        )
                      })}
                    </div>
                  </div>
                ))}
              </div>
            ) : (
              <div className="flex items-center gap-2 text-xs text-muted-foreground">
                <Gauge className="h-3.5 w-3.5 animate-pulse" />
                <span>{t('antigravity.quota.checking')}</span>
              </div>
            )}
          </div>

          <Tooltip>
            <TooltipTrigger asChild>
              <Button
                variant="ghost"
                size="icon-sm"
                className="h-7 w-7 shrink-0"
                disabled={!cliStatus?.installed || isLoadingQuota}
                onClick={() => void loadQuota()}
                aria-label={t('antigravity.quota.check')}
              >
                <RefreshCw
                  className={cn(
                    'h-3.5 w-3.5',
                    isLoadingQuota && 'animate-spin'
                  )}
                />
              </Button>
            </TooltipTrigger>
            <TooltipContent>{t('antigravity.quota.check')}</TooltipContent>
          </Tooltip>
        </div>
      )}

      {/* Main Content */}
      <div className="flex-1 overflow-y-auto px-4 py-3">
        {cliDraft && desktopDraft && (
          <Tabs
            value={activeTab}
            onValueChange={setActiveTab}
            className="w-full"
          >
            {/* Sticky Tab Bar + Contextual Save Action */}
            <div className="flex items-center justify-between gap-2 flex-wrap pb-3">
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

              <div className="flex items-center gap-2">
                {(activeTab === 'cli' || activeTab === 'permissions') && (
                  <>
                    {isCliDirty && (
                      <Badge
                        variant="outline"
                        className="text-[11px] text-amber-600 dark:text-amber-400 border-amber-500/40"
                      >
                        {t('antigravity.cli.unsavedChanges')}
                      </Badge>
                    )}
                    <Button
                      size="sm"
                      onClick={() => void handleSaveCli()}
                      disabled={isSaving}
                    >
                      <Save className="h-3.5 w-3.5 mr-1.5" />
                      {t('antigravity.cli.saveSettings')}
                    </Button>
                  </>
                )}

                {activeTab === 'desktop' && (
                  <>
                    {isDesktopDirty && (
                      <Badge
                        variant="outline"
                        className="text-[11px] text-amber-600 dark:text-amber-400 border-amber-500/40"
                      >
                        {t('antigravity.cli.unsavedChanges')}
                      </Badge>
                    )}
                    <Button
                      size="sm"
                      onClick={() => void handleSaveDesktop()}
                      disabled={isSaving}
                    >
                      <Save className="h-3.5 w-3.5 mr-1.5" />
                      {t('antigravity.desktop.saveSettings')}
                    </Button>
                  </>
                )}

                {activeTab === 'workspaces' && (
                  <Button
                    variant="outline"
                    size="sm"
                    onClick={() => void handlePickWorkspaceFolder()}
                  >
                    <FolderPlus className="h-3.5 w-3.5 mr-1.5" />
                    {t('antigravity.workspaces.browse')}
                  </Button>
                )}
              </div>
            </div>

            {/* Tab 1: CLI Settings */}
            <TabsContent value="cli" className="space-y-3 mt-0">
              {/* Models & Orchestrator */}
              <Card className="py-0 gap-0">
                <CardHeader className="px-3.5 pt-2.5 pb-2 flex flex-row items-center justify-between space-y-0">
                  <div className="flex items-center gap-2">
                    <Cpu className="h-4 w-4 text-muted-foreground" />
                    <CardTitle className="text-sm font-medium">
                      {t('antigravity.cli.modelSection')}
                    </CardTitle>
                    {models.length > 0 && (
                      <Badge
                        variant="secondary"
                        className="text-[10px] font-mono h-4 px-1.5"
                      >
                        {models.length}
                      </Badge>
                    )}
                  </div>
                  <Tooltip>
                    <TooltipTrigger asChild>
                      <Button
                        variant="ghost"
                        size="icon-sm"
                        className="h-7 w-7"
                        disabled={!cliStatus?.installed || isLoadingModels}
                        onClick={() => void loadModels()}
                        aria-label={t('antigravity.cli.fetchModels')}
                      >
                        <RefreshCw
                          className={cn(
                            'h-3.5 w-3.5',
                            isLoadingModels && 'animate-spin'
                          )}
                        />
                      </Button>
                    </TooltipTrigger>
                    <TooltipContent>
                      {t('antigravity.cli.fetchModels')}
                    </TooltipContent>
                  </Tooltip>
                </CardHeader>
                <CardContent className="px-3.5 pb-3 pt-0">
                  <div className="grid grid-cols-1 md:grid-cols-3 gap-3">
                    <ModelSelect
                      id="agy-model"
                      label={t('antigravity.cli.defaultModel')}
                      value={cliDraft.model}
                      unsetLabel={t('antigravity.cli.modelUnset')}
                      models={models}
                      loading={isLoadingModels}
                      onChange={next =>
                        setCliDraft({ ...cliDraft, model: next })
                      }
                    />
                    <ModelSelect
                      id="agy-orch-planner"
                      label={t('antigravity.cli.orchestratorPlanner')}
                      value={cliDraft.orchestratorPlanner}
                      unsetLabel={t('antigravity.cli.roleDefault')}
                      models={models}
                      loading={isLoadingModels}
                      onChange={next =>
                        setCliDraft({ ...cliDraft, orchestratorPlanner: next })
                      }
                    />
                    <ModelSelect
                      id="agy-orch-executor"
                      label={t('antigravity.cli.orchestratorExecutor')}
                      value={cliDraft.orchestratorExecutor}
                      unsetLabel={t('antigravity.cli.roleDefault')}
                      models={models}
                      loading={isLoadingModels}
                      onChange={next =>
                        setCliDraft({ ...cliDraft, orchestratorExecutor: next })
                      }
                    />
                  </div>
                </CardContent>
              </Card>

              {/* Safety & Execution */}
              <Card className="py-0 gap-0">
                <CardHeader className="px-3.5 pt-2.5 pb-2 flex flex-row items-center gap-2 space-y-0">
                  <Shield className="h-4 w-4 text-muted-foreground" />
                  <CardTitle className="text-sm font-medium">
                    {t('antigravity.cli.safetySection')}
                  </CardTitle>
                </CardHeader>
                <CardContent className="px-3.5 pb-3 pt-0 space-y-3">
                  <div className="grid grid-cols-1 md:grid-cols-3 gap-3">
                    <div className="space-y-1">
                      <Label className="text-xs font-medium text-muted-foreground">
                        {t('antigravity.cli.agentMode')}
                      </Label>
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
                        <SelectTrigger size="sm" className="w-full">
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

                    <div className="space-y-1">
                      <Label className="text-xs font-medium text-muted-foreground">
                        {t('antigravity.cli.toolPermission')}
                      </Label>
                      <Select
                        value={cliDraft.toolPermission ?? 'request-review'}
                        onValueChange={val =>
                          setCliDraft({ ...cliDraft, toolPermission: val })
                        }
                      >
                        <SelectTrigger size="sm" className="w-full">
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

                    <div className="space-y-1">
                      <Label className="text-xs font-medium text-muted-foreground">
                        {t('antigravity.cli.artifactReviewPolicy')}
                      </Label>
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
                        <SelectTrigger size="sm" className="w-full">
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

                  <div className="grid grid-cols-1 md:grid-cols-2 gap-2.5">
                    <div className="flex items-center justify-between rounded-md border bg-muted/20 px-3 py-2">
                      <Label htmlFor="agy-sandbox" className="text-xs">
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
                    <div className="flex items-center justify-between rounded-md border bg-muted/20 px-3 py-2">
                      <Label htmlFor="agy-nonws" className="text-xs">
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

              {/* Display & Behavior */}
              <Card className="py-0 gap-0">
                <CardHeader className="px-3.5 pt-2.5 pb-2 flex flex-row items-center gap-2 space-y-0">
                  <Palette className="h-4 w-4 text-muted-foreground" />
                  <CardTitle className="text-sm font-medium">
                    {t('antigravity.cli.displaySection')}
                  </CardTitle>
                </CardHeader>
                <CardContent className="px-3.5 pb-3 pt-0">
                  <div className="grid grid-cols-1 xl:grid-cols-[minmax(0,1fr)_380px] gap-4 items-start">
                    <div className="space-y-3 min-w-0">
                      <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
                        <div className="space-y-1">
                          <Label className="text-xs font-medium text-muted-foreground">
                            {t('antigravity.cli.colorScheme')}
                          </Label>
                          <Select
                            value={cliDraft.colorScheme ?? 'terminal'}
                            onValueChange={val =>
                              setCliDraft({ ...cliDraft, colorScheme: val })
                            }
                          >
                            <SelectTrigger size="sm" className="w-full">
                              <SelectValue />
                            </SelectTrigger>
                            <SelectContent>
                              {COLOR_SCHEMES.map(item => (
                                <SelectItem key={item} value={item}>
                                  <span className="inline-flex items-center gap-2">
                                    <ColorSchemeSwatch
                                      scheme={item}
                                      isDarkHost={appIsDark}
                                    />
                                    <span>{item}</span>
                                  </span>
                                </SelectItem>
                              ))}
                            </SelectContent>
                          </Select>
                        </div>

                        <div className="space-y-1">
                          <Label className="text-xs font-medium text-muted-foreground">
                            {t('antigravity.cli.altScreenMode')}
                          </Label>
                          <Select
                            value={cliDraft.altScreenMode ?? 'default'}
                            onValueChange={val =>
                              setCliDraft({ ...cliDraft, altScreenMode: val })
                            }
                          >
                            <SelectTrigger size="sm" className="w-full">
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

                        {cliDraft.colorScheme === 'adaptive' && (
                          <>
                            <div className="space-y-1">
                              <Label className="text-xs font-medium text-muted-foreground">
                                {t('antigravity.cli.lightColorScheme')}
                              </Label>
                              <Select
                                value={cliDraft.lightColorScheme ?? 'light'}
                                onValueChange={val =>
                                  setCliDraft({
                                    ...cliDraft,
                                    lightColorScheme: val,
                                  })
                                }
                              >
                                <SelectTrigger size="sm" className="w-full">
                                  <SelectValue />
                                </SelectTrigger>
                                <SelectContent>
                                  {LIGHT_COLOR_SCHEMES.map(item => (
                                    <SelectItem key={item} value={item}>
                                      <span className="inline-flex items-center gap-2">
                                        <ColorSchemeSwatch
                                          scheme={item}
                                          isDarkHost={false}
                                        />
                                        <span>{item}</span>
                                      </span>
                                    </SelectItem>
                                  ))}
                                </SelectContent>
                              </Select>
                            </div>
                            <div className="space-y-1">
                              <Label className="text-xs font-medium text-muted-foreground">
                                {t('antigravity.cli.darkColorScheme')}
                              </Label>
                              <Select
                                value={cliDraft.darkColorScheme ?? 'dark'}
                                onValueChange={val =>
                                  setCliDraft({
                                    ...cliDraft,
                                    darkColorScheme: val,
                                  })
                                }
                              >
                                <SelectTrigger size="sm" className="w-full">
                                  <SelectValue />
                                </SelectTrigger>
                                <SelectContent>
                                  {DARK_COLOR_SCHEMES.map(item => (
                                    <SelectItem key={item} value={item}>
                                      <span className="inline-flex items-center gap-2">
                                        <ColorSchemeSwatch
                                          scheme={item}
                                          isDarkHost={true}
                                        />
                                        <span>{item}</span>
                                      </span>
                                    </SelectItem>
                                  ))}
                                </SelectContent>
                              </Select>
                            </div>
                          </>
                        )}

                        <div className="space-y-1">
                          <Label className="text-xs font-medium text-muted-foreground">
                            {t('antigravity.cli.verbosity')}
                          </Label>
                          <Select
                            value={cliDraft.verbosity ?? 'medium'}
                            onValueChange={val =>
                              setCliDraft({ ...cliDraft, verbosity: val })
                            }
                          >
                            <SelectTrigger size="sm" className="w-full">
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

                        <div className="space-y-1">
                          <Label className="text-xs font-medium text-muted-foreground">
                            {t('antigravity.cli.runningLightSpeed')}
                          </Label>
                          <Select
                            value={cliDraft.runningLightSpeed ?? 'medium'}
                            onValueChange={val =>
                              setCliDraft({
                                ...cliDraft,
                                runningLightSpeed: val,
                              })
                            }
                          >
                            <SelectTrigger size="sm" className="w-full">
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

                        <div className="space-y-1">
                          <Label className="text-xs font-medium text-muted-foreground">
                            {t('antigravity.cli.queuedMessages')}
                          </Label>
                          <Select
                            value={cliDraft.queuedMessages ?? 'queue'}
                            onValueChange={val =>
                              setCliDraft({ ...cliDraft, queuedMessages: val })
                            }
                          >
                            <SelectTrigger size="sm" className="w-full">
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

                        <div className="space-y-1">
                          <Label className="text-xs font-medium text-muted-foreground">
                            {t('antigravity.cli.pickerGrouping')}
                          </Label>
                          <Select
                            value={cliDraft.pickerGrouping ?? 'none'}
                            onValueChange={val =>
                              setCliDraft({ ...cliDraft, pickerGrouping: val })
                            }
                          >
                            <SelectTrigger size="sm" className="w-full">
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

                        <div className="space-y-1">
                          <Label className="text-xs font-medium text-muted-foreground">
                            {t('antigravity.cli.editorMode')}
                          </Label>
                          <Select
                            value={cliDraft.editorMode ?? 'default'}
                            onValueChange={val =>
                              setCliDraft({ ...cliDraft, editorMode: val })
                            }
                          >
                            <SelectTrigger size="sm" className="w-full">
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

                      <div className="flex items-center justify-between gap-4 flex-wrap rounded-md border bg-muted/20 px-3 py-2">
                        <Label className="text-xs font-medium">
                          {t('antigravity.cli.usageIndicators')}
                        </Label>
                        <div className="flex items-center gap-4 flex-wrap">
                          {USAGE_INDICATOR_OPTIONS.map(indicator => (
                            <label
                              key={indicator}
                              className="flex items-center gap-1.5 text-xs cursor-pointer"
                            >
                              <Checkbox
                                checked={(
                                  cliDraft.usageIndicators ?? []
                                ).includes(indicator)}
                                onCheckedChange={checked =>
                                  toggleUsageIndicator(
                                    indicator,
                                    checked === true
                                  )
                                }
                              />
                              <span>{indicator}</span>
                            </label>
                          ))}
                        </div>
                      </div>

                      <div className="grid grid-cols-1 md:grid-cols-2 gap-2.5">
                        <div className="flex items-center justify-between rounded-md border bg-muted/20 px-3 py-2">
                          <Label htmlFor="agy-thinking" className="text-xs">
                            {t('antigravity.cli.showThinking')}
                          </Label>
                          <Switch
                            id="agy-thinking"
                            checked={cliDraft.showThinking}
                            onCheckedChange={checked =>
                              setCliDraft({
                                ...cliDraft,
                                showThinking: checked,
                              })
                            }
                          />
                        </div>
                        <div className="flex items-center justify-between rounded-md border bg-muted/20 px-3 py-2">
                          <Label
                            htmlFor="agy-notifications"
                            className="text-xs"
                          >
                            {t('antigravity.cli.notifications')}
                          </Label>
                          <Switch
                            id="agy-notifications"
                            checked={cliDraft.notifications}
                            onCheckedChange={checked =>
                              setCliDraft({
                                ...cliDraft,
                                notifications: checked,
                              })
                            }
                          />
                        </div>
                        <div className="flex items-center justify-between rounded-md border bg-muted/20 px-3 py-2">
                          <Label htmlFor="agy-credits" className="text-xs">
                            {t('antigravity.cli.useG1Credits')}
                          </Label>
                          <Switch
                            id="agy-credits"
                            checked={cliDraft.useG1Credits}
                            onCheckedChange={checked =>
                              setCliDraft({
                                ...cliDraft,
                                useG1Credits: checked,
                              })
                            }
                          />
                        </div>
                        <div className="flex items-center justify-between rounded-md border bg-muted/20 px-3 py-2">
                          <Label htmlFor="agy-copy-select" className="text-xs">
                            {t('antigravity.cli.copyOnSelect')}
                          </Label>
                          <Switch
                            id="agy-copy-select"
                            checked={cliDraft.copyOnSelect}
                            onCheckedChange={checked =>
                              setCliDraft({
                                ...cliDraft,
                                copyOnSelect: checked,
                              })
                            }
                          />
                        </div>
                        <div className="flex items-center justify-between rounded-md border bg-muted/20 px-3 py-2">
                          <Label htmlFor="agy-tips" className="text-xs">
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
                        <div className="flex items-center justify-between rounded-md border bg-muted/20 px-3 py-2">
                          <Label htmlFor="agy-survey" className="text-xs">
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
                    </div>

                    <div className="xl:sticky xl:top-2">
                      <AntigravityDisplayPreview
                        draft={cliDraft}
                        appIsDark={appIsDark}
                      />
                    </div>
                  </div>
                </CardContent>
              </Card>
            </TabsContent>

            {/* Tab 2: Fine-grained Permissions */}
            <TabsContent value="permissions" className="space-y-3 mt-0">
              <p className="text-xs text-muted-foreground">
                {t('antigravity.permissions.hint')}
              </p>
              {(['allow', 'ask', 'deny'] as const).map(bucket => {
                const style = PERMISSION_BUCKET_STYLE[bucket]
                const rules = cliDraft.permissions?.[bucket] ?? []
                return (
                  <Card key={bucket} className={cn('py-0 gap-0', style.card)}>
                    <CardHeader className="px-3.5 pt-2.5 pb-1.5 flex flex-row items-center gap-2 space-y-0">
                      <span className={cn('h-2 w-2 rounded-full', style.dot)} />
                      <CardTitle className="text-xs font-semibold uppercase tracking-wider">
                        {bucket}
                      </CardTitle>
                      <Badge
                        variant="secondary"
                        className="text-[10px] font-mono h-4 px-1.5"
                      >
                        {rules.length}
                      </Badge>
                    </CardHeader>
                    <CardContent className="px-3.5 pb-3 pt-0 space-y-2">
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
                          className="font-mono text-xs h-8"
                        />
                        <Button
                          variant="outline"
                          size="sm"
                          className="h-8"
                          onClick={() => handleAddPermissionRule(bucket)}
                        >
                          <Plus className="h-3.5 w-3.5 mr-1" />
                          {t('common.add')}
                        </Button>
                      </div>
                      {rules.length > 0 && (
                        <div className="flex flex-wrap gap-1.5">
                          {rules.map(rule => (
                            <Badge
                              key={rule}
                              variant="secondary"
                              className={cn(
                                'font-mono text-xs gap-1.5 pr-1',
                                style.badge
                              )}
                            >
                              <span>{rule}</span>
                              <button
                                type="button"
                                className="opacity-70 hover:opacity-100 hover:text-destructive"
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
                      )}
                    </CardContent>
                  </Card>
                )
              })}
            </TabsContent>

            {/* Tab 3: Trusted Workspaces */}
            <TabsContent value="workspaces" className="space-y-3 mt-0">
              <Card className="py-0 gap-0">
                <CardContent className="p-3.5 space-y-2.5">
                  <div className="grid grid-cols-1 md:grid-cols-2 gap-2">
                    <div className="relative">
                      <Search className="h-3.5 w-3.5 text-muted-foreground absolute left-2.5 top-1/2 -translate-y-1/2" />
                      <Input
                        value={workspaceFilter}
                        onChange={e => setWorkspaceFilter(e.target.value)}
                        placeholder={t(
                          'antigravity.workspaces.filterPlaceholder'
                        )}
                        className="pl-8 text-xs h-8"
                      />
                    </div>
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
                        className="font-mono text-xs h-8"
                      />
                      <Button
                        variant="outline"
                        size="sm"
                        className="h-8 shrink-0"
                        onClick={() => void handleAddWorkspaceFromInput()}
                      >
                        <Plus className="h-3.5 w-3.5 mr-1" />
                        {t('common.add')}
                      </Button>
                    </div>
                  </div>

                  {(cliDraft.trustedWorkspaces ?? []).length === 0 ? (
                    <p className="text-xs text-muted-foreground py-6 text-center">
                      {t('antigravity.workspaces.empty')}
                    </p>
                  ) : filteredWorkspaces.length === 0 ? (
                    <p className="text-xs text-muted-foreground py-6 text-center">
                      {t('antigravity.workspaces.noMatches')}
                    </p>
                  ) : (
                    <div className="divide-y rounded-md border max-h-[420px] overflow-y-auto">
                      {filteredWorkspaces.map(path => (
                        <div
                          key={path}
                          className="group flex items-center justify-between px-3 py-1.5 text-xs font-mono hover:bg-muted/40 transition-colors"
                        >
                          <span className="truncate">{path}</span>
                          <Button
                            variant="ghost"
                            size="icon-sm"
                            className="h-6 w-6 opacity-60 group-hover:opacity-100"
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
            <TabsContent value="desktop" className="space-y-3 mt-0">
              <Card className="py-0 gap-0">
                <CardHeader className="px-3.5 pt-2.5 pb-2 flex flex-row items-center gap-2 space-y-0">
                  <Monitor className="h-4 w-4 text-muted-foreground" />
                  <CardTitle className="text-sm font-medium">
                    {t('antigravity.desktop.title')}
                  </CardTitle>
                </CardHeader>
                <CardContent className="px-3.5 pb-3 pt-0 space-y-3">
                  <div className="grid grid-cols-1 md:grid-cols-3 gap-3">
                    <div className="space-y-1">
                      <Label className="text-xs font-medium text-muted-foreground">
                        {t('antigravity.desktop.permissionPreset')}
                      </Label>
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
                        <SelectTrigger size="sm" className="w-full">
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

                    <div className="space-y-1">
                      <Label className="text-xs font-medium text-muted-foreground">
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
                        <SelectTrigger size="sm" className="w-full">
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

                    <div className="space-y-1">
                      <Label className="text-xs font-medium text-muted-foreground">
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
                        <SelectTrigger size="sm" className="w-full">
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

                  <div className="grid grid-cols-1 md:grid-cols-2 gap-2.5">
                    <div className="flex items-center justify-between rounded-md border bg-muted/20 px-3 py-2">
                      <Label htmlFor="agy-desk-sandbox" className="text-xs">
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
                    <div className="flex items-center justify-between rounded-md border bg-muted/20 px-3 py-2">
                      <Label htmlFor="agy-desk-adc" className="text-xs">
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

                  <div className="space-y-1">
                    <Label
                      htmlFor="agy-remote-host"
                      className="text-xs font-medium text-muted-foreground"
                    >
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
                      className="h-8"
                    />
                  </div>
                </CardContent>
              </Card>

              <Card className="py-0 gap-0">
                <CardHeader className="px-3.5 pt-2.5 pb-2 flex flex-row items-center justify-between space-y-0">
                  <CardTitle className="text-sm font-medium">
                    {t('antigravity.desktop.pluginsTitle')}
                  </CardTitle>
                  <Badge
                    variant="secondary"
                    className="text-[10px] font-mono h-4 px-1.5"
                  >
                    {config?.plugins.length ?? 0}
                  </Badge>
                </CardHeader>
                <CardContent className="px-3.5 pb-3 pt-0">
                  {!config || config.plugins.length === 0 ? (
                    <p className="text-xs text-muted-foreground">
                      {t('antigravity.desktop.noPlugins')}
                    </p>
                  ) : (
                    <div className="flex flex-wrap gap-1.5">
                      {config.plugins.map(plugin => (
                        <Badge
                          key={plugin.name}
                          variant={plugin.enabled ? 'secondary' : 'outline'}
                          className="gap-1 text-xs"
                        >
                          {plugin.enabled && (
                            <Check className="h-3 w-3 text-emerald-500" />
                          )}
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
