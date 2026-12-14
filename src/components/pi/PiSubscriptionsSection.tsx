import { useEffect, useState } from 'react'
import { useTranslation } from 'react-i18next'
import {
  AlertTriangle,
  CheckCircle2,
  ExternalLink,
  KeyRound,
  LoaderCircle,
  LogOut,
  Plus,
  RefreshCw,
  Settings2,
  ShieldCheck,
  Sparkles,
  Star,
  Wifi,
  WifiOff,
} from 'lucide-react'
import { openUrl } from '@tauri-apps/plugin-opener'
import { toast } from 'sonner'
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from '@/components/ui/alert-dialog'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@/components/ui/select'
import {
  Tooltip,
  TooltipContent,
  TooltipTrigger,
} from '@/components/ui/tooltip'
import {
  commands,
  type PiProviderTestResult,
  type PiSubscriptionAuthState,
  type PiSubscriptionCatalogItem,
  type PiSubscriptionStatusItem,
} from '@/lib/bindings'
import { usePiStore } from '@/store/pi-store'
import { PiSubscriptionDialog } from './PiSubscriptionDialog'

interface PiSubscriptionsSectionProps {
  onEditOverlay: (providerId: string) => void
}

const QUICK_START_IDS = ['google-ai-ultra', 'openai-codex', 'github-copilot']

function formatPlanTitle(catalog: PiSubscriptionCatalogItem): string {
  return catalog.variantLabel
    ? `${catalog.name} — ${catalog.variantLabel}`
    : catalog.name
}

function compatibleThinkingLevel(
  providerId: string,
  modelId: string,
  currentLevel: string | null | undefined
): string | null {
  if (!currentLevel) return null
  if (providerId !== 'google-ai-ultra') return currentLevel
  const allowed: Record<string, string[]> = {
    'gemini-4-hydrogen': ['low', 'medium', 'high', 'xhigh'],
    'gemini-4-neon': ['low', 'medium', 'high', 'xhigh'],
    'gemini-4-carbon': ['low', 'medium', 'high'],
    'gemini-3.5-flash-lite': ['minimal', 'low', 'medium', 'high'],
  }
  const list = allowed[modelId]
  if (!list) return currentLevel
  return list.includes(currentLevel) ? currentLevel : null
}

function stateBadgeProps(
  state: PiSubscriptionAuthState,
  t: (key: string) => string
): {
  label: string
  variant: 'secondary' | 'outline' | 'destructive'
  className?: string
} {
  switch (state) {
    case 'connectedOauth':
      return {
        label: t('pi.subscriptions.state.connectedOauth'),
        variant: 'secondary',
        className: 'text-green-700 dark:text-green-400',
      }
    case 'oauthAccessExpired':
      return {
        label: t('pi.subscriptions.state.oauthAccessExpired'),
        variant: 'outline',
        className: 'text-amber-600 dark:text-amber-400 border-amber-500/50',
      }
    case 'connectedApiKey':
      return {
        label: t('pi.subscriptions.state.connectedApiKey'),
        variant: 'secondary',
      }
    case 'connectedEnv':
      return {
        label: t('pi.subscriptions.state.connectedEnv'),
        variant: 'outline',
      }
    case 'malformed':
      return {
        label: t('pi.subscriptions.state.malformed'),
        variant: 'destructive',
      }
    default:
      return {
        label: t('pi.subscriptions.state.notConfigured'),
        variant: 'outline',
      }
  }
}

interface SubscriptionRowProps {
  catalog: PiSubscriptionCatalogItem
  item: PiSubscriptionStatusItem
  cliInstalled: boolean
  isDefaultProvider: boolean
  defaultModel: string | null
  hasCurrentProfile: boolean
  onReauth: () => void
  onLogoutRequest: () => void
  onCustomizeOverlay: () => void
}

function SubscriptionRow({
  catalog,
  item,
  cliInstalled,
  isDefaultProvider,
  defaultModel,
  hasCurrentProfile,
  onReauth,
  onLogoutRequest,
  onCustomizeOverlay,
}: SubscriptionRowProps) {
  const { t } = useTranslation()
  const [models, setModels] = useState<string[]>(item.availableModels)
  const [selectedModel, setSelectedModel] = useState<string>(() => {
    if (isDefaultProvider && defaultModel) return defaultModel
    return item.availableModels.includes(catalog.defaultModel)
      ? catalog.defaultModel
      : (item.availableModels[0] ?? catalog.defaultModel)
  })
  const [checking, setChecking] = useState(false)
  const [loadingModels, setLoadingModels] = useState(false)
  const [testing, setTesting] = useState(false)
  const [testResult, setTestResult] = useState<PiProviderTestResult | null>(
    null
  )
  const [testError, setTestError] = useState<string | null>(null)
  const [settingDefault, setSettingDefault] = useState(false)

  // Keep model choices synced when status refreshes.
  const modelsKey = item.availableModels.join('|')
  const [lastModelsKey, setLastModelsKey] = useState(modelsKey)
  if (modelsKey !== lastModelsKey) {
    setLastModelsKey(modelsKey)
    setModels(item.availableModels)
    if (
      item.availableModels.length > 0 &&
      !item.availableModels.includes(selectedModel)
    ) {
      setSelectedModel(
        item.availableModels.includes(catalog.defaultModel)
          ? catalog.defaultModel
          : (item.availableModels[0] ?? catalog.defaultModel)
      )
    }
  }

  const badge = stateBadgeProps(item.state, t)
  const isCurrentDefault = isDefaultProvider && defaultModel === selectedModel
  const canUseCli = cliInstalled && item.cliSupported

  const handleCheck = async () => {
    setChecking(true)
    try {
      const result = await usePiStore
        .getState()
        .checkSubscriptionAuth(catalog.providerId)
      if (!result) {
        const err = usePiStore.getState().error
        if (err) toast.error(err)
        return
      }
      if (result.status === 'ready') {
        toast.success(result.message)
      } else {
        toast.warning(result.message)
      }
    } finally {
      setChecking(false)
    }
  }

  const handleRefreshModels = async () => {
    if (!canUseCli || loadingModels) return
    setLoadingModels(true)
    try {
      const result = await commands.listPiSubscriptionModels(catalog.providerId)
      if (result.status === 'ok' && result.data.length > 0) {
        setModels(result.data)
        if (!result.data.includes(selectedModel)) {
          setSelectedModel(
            result.data.includes(catalog.defaultModel)
              ? catalog.defaultModel
              : (result.data[0] ?? catalog.defaultModel)
          )
        }
      }
    } finally {
      setLoadingModels(false)
    }
  }

  const handleTest = async () => {
    if (!canUseCli || testing) return
    setTesting(true)
    setTestResult(null)
    setTestError(null)
    try {
      const result = await commands.testPiSubscriptionConnection(
        catalog.providerId,
        selectedModel || null
      )
      if (result.status === 'ok') {
        setTestResult(result.data)
        if (!result.data.success) {
          setTestError(result.data.error ?? t('connectivity.unknownError'))
        }
      } else {
        setTestError(result.error)
      }
    } catch (error) {
      setTestError(String(error))
    } finally {
      setTesting(false)
    }
  }

  const handleSetDefault = async () => {
    if (!selectedModel) return
    setSettingDefault(true)
    try {
      const currentSettings = usePiStore.getState().settings
      const nextThinking = compatibleThinkingLevel(
        catalog.providerId,
        selectedModel,
        currentSettings?.defaultThinkingLevel
      )
      await usePiStore.getState().saveSettings({
        defaultProvider: catalog.providerId,
        defaultModel: selectedModel,
        defaultThinkingLevel: nextThinking,
      })
      if (!usePiStore.getState().error) {
        toast.success(
          t('pi.subscriptions.setDefaultSuccess', {
            provider: catalog.providerId,
            model: selectedModel,
          })
        )
      }
    } finally {
      setSettingDefault(false)
    }
  }

  const renderTestIcon = () => {
    if (testing) {
      return <LoaderCircle className="h-4 w-4 animate-spin" />
    }
    if (testResult?.success) {
      return <Wifi className="h-4 w-4 text-green-600 dark:text-green-400" />
    }
    if (testError) {
      return <WifiOff className="h-4 w-4 text-destructive" />
    }
    return <Wifi className="h-4 w-4" />
  }

  return (
    <div className="p-3 border rounded-lg space-y-2.5 hover:bg-muted/30 transition-colors">
      <div className="flex items-start justify-between gap-2">
        <div className="min-w-0 flex-1 space-y-1">
          <div className="flex flex-wrap items-center gap-1.5">
            <span className="font-medium text-sm">
              {formatPlanTitle(catalog)}
            </span>
            <Badge variant="outline" className="font-mono text-[11px]">
              {catalog.providerId}
            </Badge>
            <Badge
              variant={badge.variant}
              className={`text-[11px] ${badge.className ?? ''}`}
            >
              {badge.label}
            </Badge>
            {item.liveOverlayConfigured && (
              <Badge variant="outline" className="text-[11px]">
                {t('pi.subscriptions.overlayActive')}
              </Badge>
            )}
            {isDefaultProvider && (
              <Badge variant="secondary" className="text-[11px]">
                <Star className="h-3 w-3 mr-1" />
                {t('pi.subscriptions.defaultActive')}
              </Badge>
            )}
          </div>

          <div className="text-xs text-muted-foreground space-y-0.5">
            {item.activeEnvVar && !item.storedType && (
              <p>
                {t('pi.subscriptions.envActiveHint', {
                  envVar: item.activeEnvVar,
                })}
              </p>
            )}
            {item.accountModelsCount != null && item.accountModelsCount > 0 && (
              <p>
                {t('pi.subscriptions.accountModelsCount', {
                  count: item.accountModelsCount,
                })}
              </p>
            )}
            {catalog.expiryHintKey === 'sevenDays' && (
              <p>{t('pi.subscriptions.expiryHint.sevenDays')}</p>
            )}
            {catalog.expiryHintKey === 'noAutoRefresh' && (
              <p>{t('pi.subscriptions.expiryHint.noAutoRefresh')}</p>
            )}
            {catalog.termsUrl && (
              <p>
                {t('pi.subscriptions.googleTermsNotice')}{' '}
                <button
                  type="button"
                  className="underline hover:text-foreground inline-flex items-center gap-0.5"
                  onClick={() => {
                    void openUrl(catalog.termsUrl as string)
                  }}
                >
                  {t('pi.subscriptions.unpaidServicesTerms')}
                  <ExternalLink className="h-3 w-3" />
                </button>
              </p>
            )}
            {!item.cliSupported && catalog.minPiVersion && (
              <p className="text-amber-600 dark:text-amber-400">
                {t('pi.subscriptions.cliMinVersionNotice', {
                  required: catalog.minPiVersion,
                })}
              </p>
            )}
            {item.error && <p className="text-destructive">{item.error}</p>}
          </div>
        </div>

        {/* Action icon toolbar */}
        <div className="flex items-center gap-1 shrink-0">
          <Tooltip>
            <TooltipTrigger asChild>
              <Button
                variant="ghost"
                size="icon"
                disabled={!canUseCli || checking}
                onClick={() => {
                  void handleCheck()
                }}
                aria-label={t('pi.subscriptions.verifyAuth')}
              >
                {checking ? (
                  <LoaderCircle className="h-4 w-4 animate-spin" />
                ) : (
                  <ShieldCheck className="h-4 w-4" />
                )}
              </Button>
            </TooltipTrigger>
            <TooltipContent>{t('pi.subscriptions.verifyAuth')}</TooltipContent>
          </Tooltip>

          <Tooltip>
            <TooltipTrigger asChild>
              <Button
                variant="ghost"
                size="icon"
                disabled={!canUseCli || testing}
                onClick={() => {
                  void handleTest()
                }}
                aria-label={
                  testing
                    ? t('connectivity.testing')
                    : t('connectivity.testConnection')
                }
              >
                {renderTestIcon()}
              </Button>
            </TooltipTrigger>
            <TooltipContent className="max-w-xs">
              {testing ? (
                <p>{t('connectivity.testing')}</p>
              ) : testResult?.success ? (
                <div className="flex flex-col gap-1">
                  <p>{t('connectivity.connected')}</p>
                  <p className="opacity-80">
                    {t('pi.provider.modelId')}: {testResult.modelId}
                  </p>
                  <p className="opacity-80">
                    {t('connectivity.latency')}: {testResult.latencyMs}ms
                  </p>
                  {testResult.responseText ? (
                    <p className="break-words opacity-80">
                      {t('connectivity.responseText')}:{' '}
                      {testResult.responseText}
                    </p>
                  ) : null}
                </div>
              ) : testError ? (
                <div className="flex flex-col gap-1">
                  <p>{t('connectivity.disconnected')}</p>
                  <p className="break-words opacity-80">{testError}</p>
                </div>
              ) : (
                <p>{t('connectivity.testConnection')}</p>
              )}
            </TooltipContent>
          </Tooltip>

          <Tooltip>
            <TooltipTrigger asChild>
              <Button
                variant="ghost"
                size="icon"
                onClick={onReauth}
                aria-label={t('pi.subscriptions.reauthenticate')}
              >
                <KeyRound className="h-4 w-4" />
              </Button>
            </TooltipTrigger>
            <TooltipContent>
              {t('pi.subscriptions.reauthenticate')}
            </TooltipContent>
          </Tooltip>

          {hasCurrentProfile && (
            <Tooltip>
              <TooltipTrigger asChild>
                <Button
                  variant="ghost"
                  size="icon"
                  onClick={onCustomizeOverlay}
                  aria-label={t('pi.subscriptions.customizeOverlay')}
                >
                  <Settings2 className="h-4 w-4" />
                </Button>
              </TooltipTrigger>
              <TooltipContent>
                {t('pi.subscriptions.customizeOverlay')}
              </TooltipContent>
            </Tooltip>
          )}

          {item.storedType && (
            <Tooltip>
              <TooltipTrigger asChild>
                <Button
                  variant="ghost"
                  size="icon"
                  onClick={onLogoutRequest}
                  aria-label={t('pi.subscriptions.signOut')}
                >
                  <LogOut className="h-4 w-4" />
                </Button>
              </TooltipTrigger>
              <TooltipContent>{t('pi.subscriptions.signOut')}</TooltipContent>
            </Tooltip>
          )}
        </div>
      </div>

      {/* Model selection + quick set as startup default */}
      <div className="flex flex-wrap items-center gap-2 pt-1 border-t">
        <Select value={selectedModel} onValueChange={setSelectedModel}>
          <SelectTrigger className="h-8 text-xs font-mono flex-1 min-w-[180px]">
            <SelectValue />
          </SelectTrigger>
          <SelectContent className="max-h-60">
            {models.map(modelId => (
              <SelectItem
                key={modelId}
                value={modelId}
                className="font-mono text-xs"
              >
                {modelId}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>

        {canUseCli && (
          <Tooltip>
            <TooltipTrigger asChild>
              <Button
                type="button"
                variant="ghost"
                size="icon"
                className="h-8 w-8 shrink-0"
                disabled={loadingModels}
                onClick={() => {
                  void handleRefreshModels()
                }}
                aria-label={t('pi.subscriptions.refreshModels')}
              >
                <RefreshCw
                  className={`h-3.5 w-3.5 ${loadingModels ? 'animate-spin' : ''}`}
                />
              </Button>
            </TooltipTrigger>
            <TooltipContent>
              {t('pi.subscriptions.refreshModels')}
            </TooltipContent>
          </Tooltip>
        )}

        <Button
          type="button"
          variant={isCurrentDefault ? 'secondary' : 'outline'}
          size="sm"
          className="h-8 text-xs shrink-0"
          disabled={!selectedModel || settingDefault || isCurrentDefault}
          onClick={() => {
            void handleSetDefault()
          }}
        >
          {isCurrentDefault ? (
            <CheckCircle2 className="h-3.5 w-3.5 mr-1 text-green-600 dark:text-green-400" />
          ) : (
            <Star className="h-3.5 w-3.5 mr-1" />
          )}
          {isCurrentDefault
            ? t('pi.subscriptions.isDefault')
            : t('pi.subscriptions.setAsDefault')}
        </Button>
      </div>
    </div>
  )
}

export function PiSubscriptionsSection({
  onEditOverlay,
}: PiSubscriptionsSectionProps) {
  const { t } = useTranslation()
  const subscriptionsStatus = usePiStore(state => state.subscriptionsStatus)
  const isLoadingSubscriptions = usePiStore(
    state => state.isLoadingSubscriptions
  )
  const settings = usePiStore(state => state.settings)
  const currentProfile = usePiStore(state => state.currentProfile)
  const loadSubscriptionsStatus = usePiStore(
    state => state.loadSubscriptionsStatus
  )
  const loadConfigStatus = usePiStore(state => state.loadConfigStatus)
  const loadSettings = usePiStore(state => state.loadSettings)

  const [dialogOpen, setDialogOpen] = useState(false)
  const [dialogInitialProviderId, setDialogInitialProviderId] = useState<
    string | null
  >(null)
  const [logoutProviderId, setLogoutProviderId] = useState<string | null>(null)

  // Refresh subscription status whenever window regains focus (e.g. after browser OAuth).
  useEffect(() => {
    const onFocus = () => {
      void loadSubscriptionsStatus()
      void loadConfigStatus()
    }
    window.addEventListener('focus', onFocus)
    return () => window.removeEventListener('focus', onFocus)
  }, [loadSubscriptionsStatus, loadConfigStatus])

  const openAddDialog = (providerId: string | null) => {
    setDialogInitialProviderId(providerId)
    setDialogOpen(true)
  }

  const handleCustomizeOverlay = async (providerId: string) => {
    const profile = usePiStore.getState().currentProfile
    if (!profile) return
    if (!profile.providers?.[providerId]) {
      const preset = await commands.getPiSubscriptionOverlayPreset(providerId)
      if (preset.status !== 'ok') {
        toast.error(preset.error)
        return
      }
      await usePiStore.getState().addProvider(providerId, preset.data)
    }
    onEditOverlay(providerId)
  }

  const handleConfirmLogout = async () => {
    if (!logoutProviderId) return
    const target = logoutProviderId
    setLogoutProviderId(null)
    const ok = await usePiStore.getState().logoutSubscription(target)
    if (ok) {
      toast.success(t('pi.subscriptions.signOutSuccess', { provider: target }))
    } else {
      const err = usePiStore.getState().error
      if (err) toast.error(err)
    }
  }

  const catalogById = new Map<string, PiSubscriptionCatalogItem>()
  for (const entry of subscriptionsStatus?.catalog ?? []) {
    catalogById.set(entry.providerId, entry)
  }

  const configuredItems = (subscriptionsStatus?.items ?? []).filter(
    item => item.state !== 'notConfigured'
  )

  const cli = subscriptionsStatus?.cli

  return (
    <div className="space-y-3 p-4 border rounded-lg">
      <div className="flex flex-wrap items-start justify-between gap-2">
        <div className="min-w-0 flex-1 space-y-1">
          <div className="flex flex-wrap items-center gap-2">
            <Sparkles className="h-4 w-4 text-muted-foreground shrink-0" />
            <h2 className="text-lg font-medium">
              {t('pi.subscriptions.title')}
            </h2>
            {cli && (
              <Badge
                variant={cli.installed ? 'outline' : 'destructive'}
                className="text-xs font-mono"
              >
                {cli.installed
                  ? `pi ${cli.version ?? ''}`.trim()
                  : t('pi.subscriptions.cliNotInstalledBadge')}
              </Badge>
            )}
          </div>
          <p className="text-xs text-muted-foreground">
            {t('pi.subscriptions.hint')}
          </p>
          {subscriptionsStatus?.authPath && (
            <p className="text-xs text-muted-foreground/70 font-mono truncate">
              {subscriptionsStatus.authPath}
            </p>
          )}
        </div>

        <div className="flex items-center gap-2 shrink-0">
          <Button
            variant="outline"
            size="icon"
            className="h-8 w-8"
            disabled={isLoadingSubscriptions}
            onClick={() => {
              void loadSubscriptionsStatus()
              void loadConfigStatus()
              void loadSettings()
            }}
            title={t('common.refresh')}
          >
            <RefreshCw
              className={`h-3.5 w-3.5 ${isLoadingSubscriptions ? 'animate-spin' : ''}`}
            />
          </Button>
          <Button
            variant="outline"
            size="sm"
            disabled={!subscriptionsStatus}
            onClick={() => openAddDialog(null)}
          >
            <Plus className="h-4 w-4 mr-1.5" />
            {t('pi.subscriptions.add')}
          </Button>
        </div>
      </div>

      {subscriptionsStatus?.authParseError && (
        <div className="rounded-md border border-destructive/30 bg-destructive/10 p-2.5 text-xs text-destructive flex items-center gap-2">
          <AlertTriangle className="h-4 w-4 shrink-0" />
          <span>{subscriptionsStatus.authParseError}</span>
        </div>
      )}

      {configuredItems.length === 0 ? (
        <div className="rounded-md border border-dashed p-4 text-center space-y-3">
          <p className="text-sm text-muted-foreground">
            {t('pi.subscriptions.empty')}
          </p>
          {subscriptionsStatus && (
            <div className="flex flex-wrap items-center justify-center gap-2">
              {QUICK_START_IDS.map(id => {
                const entry = catalogById.get(id)
                if (!entry) return null
                return (
                  <Button
                    key={id}
                    type="button"
                    variant="outline"
                    size="sm"
                    onClick={() => openAddDialog(id)}
                  >
                    <Plus className="h-3.5 w-3.5 mr-1" />
                    {formatPlanTitle(entry)}
                  </Button>
                )
              })}
            </div>
          )}
        </div>
      ) : (
        <div className="space-y-2">
          {configuredItems.map(item => {
            const catalog = catalogById.get(item.providerId)
            if (!catalog) return null
            return (
              <SubscriptionRow
                key={item.providerId}
                catalog={catalog}
                item={item}
                cliInstalled={cli?.installed ?? false}
                isDefaultProvider={
                  settings?.defaultProvider === item.providerId
                }
                defaultModel={settings?.defaultModel ?? null}
                hasCurrentProfile={Boolean(currentProfile)}
                onReauth={() => openAddDialog(item.providerId)}
                onLogoutRequest={() => setLogoutProviderId(item.providerId)}
                onCustomizeOverlay={() => {
                  void handleCustomizeOverlay(item.providerId)
                }}
              />
            )
          })}
        </div>
      )}

      <PiSubscriptionDialog
        open={dialogOpen}
        onOpenChange={setDialogOpen}
        status={subscriptionsStatus}
        initialProviderId={dialogInitialProviderId}
      />

      <AlertDialog
        open={logoutProviderId !== null}
        onOpenChange={open => {
          if (!open) setLogoutProviderId(null)
        }}
      >
        <AlertDialogContent onCloseAutoFocus={event => event.preventDefault()}>
          <AlertDialogHeader>
            <AlertDialogTitle>
              {t('pi.subscriptions.signOutTitle')}
            </AlertDialogTitle>
            <AlertDialogDescription>
              {t('pi.subscriptions.signOutConfirm', {
                provider: logoutProviderId ?? '',
              })}
            </AlertDialogDescription>
          </AlertDialogHeader>
          <AlertDialogFooter>
            <AlertDialogCancel>{t('common.cancel')}</AlertDialogCancel>
            <AlertDialogAction
              onClick={() => {
                void handleConfirmLogout()
              }}
            >
              {t('pi.subscriptions.signOut')}
            </AlertDialogAction>
          </AlertDialogFooter>
        </AlertDialogContent>
      </AlertDialog>
    </div>
  )
}
