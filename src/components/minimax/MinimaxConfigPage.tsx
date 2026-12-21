import { useEffect, useState } from 'react'
import { useTranslation } from 'react-i18next'
import { toast } from 'sonner'
import {
  Check,
  CloudDownload,
  Copy,
  Plus,
  RefreshCw,
  RotateCcw,
  Terminal,
  ExternalLink,
} from 'lucide-react'
import { writeText } from '@tauri-apps/plugin-clipboard-manager'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { Label } from '@/components/ui/label'
import { Card, CardContent, CardHeader, CardTitle } from '@/components/ui/card'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@/components/ui/select'
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@/components/ui/dialog'
import { TooltipProvider } from '@/components/ui/tooltip'
import { IdPicker } from '@/components/ui/id-picker'
import { commands, type MinimaxProvider } from '@/lib/bindings'
import { useMinimaxStore, type MinimaxRuntimeKey } from '@/store/minimax-store'
import { useTerminalStore } from '@/store/terminal-store'
import { useUIStore } from '@/store/ui-store'
import { ConfigStatus } from './ConfigStatus'
import { ProviderCard } from './ProviderCard'
import { ProviderDialog } from './ProviderDialog'
import { MinimaxImportFromChannelDialog } from './MinimaxImportFromChannelDialog'
import {
  MINIMAX_MODEL_SOURCES,
  MINIMAX_PERMISSION_MODES,
  minimaxCustomModelReference,
  normalizeMinimaxModelReference,
} from './minimax-rules'

/** Sentinel used by the runtime selects to clear a key (write null). */
const CLEAR_VALUE = '__clear__'
export function MinimaxConfigPage() {
  const { t } = useTranslation()
  const configStatus = useMinimaxStore(state => state.configStatus)
  const config = useMinimaxStore(state => state.config)
  const cliStatus = useMinimaxStore(state => state.cliStatus)
  const installCommands = useMinimaxStore(state => state.installCommands)
  const loadConfigStatus = useMinimaxStore(state => state.loadConfigStatus)
  const loadConfig = useMinimaxStore(state => state.loadConfig)
  const loadCliStatus = useMinimaxStore(state => state.loadCliStatus)
  const loadInstallCommands = useMinimaxStore(
    state => state.loadInstallCommands
  )
  const saveProvider = useMinimaxStore(state => state.saveProvider)
  const deleteProvider = useMinimaxStore(state => state.deleteProvider)
  const setRuntimeValue = useMinimaxStore(state => state.setRuntimeValue)
  const createTerminal = useTerminalStore(state => state.createTerminal)
  const setCurrentView = useUIStore(state => state.setCurrentView)
  const setMinimaxSubView = useUIStore(state => state.setMinimaxSubView)

  const [providerDialogOpen, setProviderDialogOpen] = useState(false)
  const [editingProviderId, setEditingProviderId] = useState<string | null>(
    null
  )
  const [providerToDelete, setProviderToDelete] = useState<string | null>(null)
  const [importOpen, setImportOpen] = useState(false)
  const [importTargetProviderId, setImportTargetProviderId] = useState<
    string | null
  >(null)

  const providers = Object.entries(config?.providers ?? {})
  const runtime = config?.runtime ?? {}
  const customProviderIds = providers.map(([providerId]) => providerId)

  // The text fields keep a local draft so a write happens when Apply is
  // pressed, not on every keystroke; the drafts follow the values re-read from
  // config.yaml, including the ones MiniMax Code itself writes. Both drafts
  // start from the stored value: seeding only the change sentinel would leave a
  // remounted page (config.yaml already loaded) showing an empty field.
  const [defaultModelDraft, setDefaultModelDraft] = useState(
    runtime.defaultModel ?? ''
  )
  const [lastDefaultModel, setLastDefaultModel] = useState(runtime.defaultModel)
  if (runtime.defaultModel !== lastDefaultModel) {
    setLastDefaultModel(runtime.defaultModel)
    setDefaultModelDraft(runtime.defaultModel ?? '')
  }
  const [defaultModelVariantDraft, setDefaultModelVariantDraft] = useState(
    runtime.defaultModelVariant ?? ''
  )
  const [lastDefaultModelVariant, setLastDefaultModelVariant] = useState(
    runtime.defaultModelVariant
  )
  if (runtime.defaultModelVariant !== lastDefaultModelVariant) {
    setLastDefaultModelVariant(runtime.defaultModelVariant)
    setDefaultModelVariantDraft(runtime.defaultModelVariant ?? '')
  }

  /**
   * Default model candidates: the MiniMax-managed models first, then the
   * models of every custom provider, both in the reference form MiniMax
   * expects — managed models as `provider/model`, custom providers with the
   * `custom_provider:` route prefix.
   */
  const defaultModelOptions = (() => {
    const options: string[] = []
    for (const model of config?.managedModels ?? []) {
      options.push(`${model.providerId}/${model.modelId}`)
    }
    for (const [providerId, provider] of providers) {
      for (const modelId of Object.keys(provider?.models ?? {})) {
        const candidate = minimaxCustomModelReference(providerId, modelId)
        if (!options.includes(candidate)) options.push(candidate)
      }
    }
    return options
  })()

  const normalizedDefaultModelDraft = normalizeMinimaxModelReference(
    defaultModelDraft,
    customProviderIds
  )
  // A stored reference written without the route prefix (older DroidGear
  // builds, hand edits) is flagged so one Apply repairs it; the dirty check
  // compares against the raw stored value, otherwise normalizing both sides
  // would hide the difference.
  const storedDefaultModelRaw = (runtime.defaultModel ?? '').trim()
  const storedDefaultModelNeedsPrefix =
    Boolean(storedDefaultModelRaw) &&
    normalizeMinimaxModelReference(storedDefaultModelRaw, customProviderIds) !==
      storedDefaultModelRaw
  const defaultModelDirty =
    normalizedDefaultModelDraft !== storedDefaultModelRaw
  const defaultModelVariantDirty =
    defaultModelVariantDraft.trim() !== (runtime.defaultModelVariant ?? '')

  useEffect(() => {
    void loadConfigStatus()
    void loadConfig()
    void loadCliStatus()
    void loadInstallCommands()
  }, [loadConfigStatus, loadConfig, loadCliStatus, loadInstallCommands])

  const openNewProvider = () => {
    setEditingProviderId(null)
    setProviderDialogOpen(true)
  }

  const openEditProvider = (providerId: string) => {
    setEditingProviderId(providerId)
    setProviderDialogOpen(true)
  }

  const openImport = (targetProviderId: string | null) => {
    setImportTargetProviderId(targetProviderId)
    setImportOpen(true)
  }

  const handleSaveProvider = async (
    providerId: string,
    provider: MinimaxProvider
  ) => {
    const saved = await saveProvider(providerId, provider)
    if (saved) {
      toast.success(t('minimax.provider.saved'))
    } else {
      toast.error(t('minimax.provider.saveFailed'))
    }
    return saved
  }

  const handleDeleteProvider = async () => {
    if (!providerToDelete) return
    const deleted = await deleteProvider(providerToDelete)
    setProviderToDelete(null)
    if (deleted) {
      toast.success(t('minimax.provider.deleted'))
    } else {
      toast.error(t('minimax.provider.deleteFailed'))
    }
  }

  const handleImported = async (
    providerId: string,
    provider: MinimaxProvider
  ) => {
    const saved = await saveProvider(providerId, provider)
    if (saved) {
      toast.success(
        importTargetProviderId
          ? t('minimax.provider.importDialog.updated')
          : t('minimax.provider.importDialog.imported')
      )
    } else {
      toast.error(t('minimax.provider.saveFailed'))
    }
  }

  const handleRuntimeChange = async (
    key: MinimaxRuntimeKey,
    value: string | null
  ) => {
    const ok = await setRuntimeValue(key, value)
    if (!ok) {
      toast.error(t('minimax.runtime.saveFailed'))
    }
  }

  const handleApplyDefaultModel = async () => {
    setDefaultModelDraft(normalizedDefaultModelDraft)
    await handleRuntimeChange(
      'defaultModel',
      normalizedDefaultModelDraft || null
    )
  }

  const handleApplyDefaultModelVariant = async () => {
    const value = defaultModelVariantDraft.trim()
    setDefaultModelVariantDraft(value)
    await handleRuntimeChange('defaultModelVariant', value || null)
  }

  const handleResetDefaultModel = () =>
    setDefaultModelDraft(runtime.defaultModel ?? '')

  const handleResetDefaultModelVariant = () =>
    setDefaultModelVariantDraft(runtime.defaultModelVariant ?? '')

  const handleCopyInstallCommand = async (command: string) => {
    await writeText(command)
    toast.success(t('common.copied'))
  }

  const handleLaunchExternal = async () => {
    const result = await commands.launchMcode(null)
    if (result.status === 'ok') {
      toast.success(t('minimax.cli.launchExternalSuccess'))
      return
    }
    toast.error(result.error)
  }

  const handleLaunchInTerminal = async () => {
    const result = await commands.getMcodeLaunchCommand()
    if (result.status !== 'ok') {
      toast.error(result.error)
      return
    }
    // Show the terminal page first so the new PTY mounts visible.
    setCurrentView('minimax')
    setMinimaxSubView('terminal')
    createTerminal('mcode', undefined, {
      prefillCommand: result.data,
      autoExecute: true,
    })
    toast.success(t('minimax.cli.launchTerminalSuccess'))
  }

  return (
    <div className="flex flex-col h-full">
      <div className="flex items-center justify-between p-4 border-b">
        <h1 className="text-xl font-semibold">{t('minimax.title')}</h1>
        <Button
          variant="outline"
          size="sm"
          onClick={() => {
            void loadConfigStatus()
            void loadConfig()
          }}
          title={t('common.refresh')}
        >
          <RefreshCw className="h-4 w-4 mr-1" />
          {t('common.refresh')}
        </Button>
      </div>

      <div className="flex-1 overflow-auto p-4 space-y-4">
        <ConfigStatus status={configStatus} />
        {/* Runtime settings */}
        <Card className="py-3.5 gap-2.5">
          <CardHeader className="px-4 pb-0">
            <CardTitle className="text-base">
              {t('minimax.runtime.title')}
            </CardTitle>
          </CardHeader>
          <CardContent className="px-4 space-y-3">
            <div className="space-y-1">
              <div
                role="group"
                aria-label={t('minimax.runtime.defaultModel')}
                className="flex items-center gap-2"
              >
                <Label
                  htmlFor="minimax-default-model"
                  className="w-40 shrink-0 text-sm"
                >
                  {t('minimax.runtime.defaultModel')}
                </Label>
                <Input
                  id="minimax-default-model"
                  className="flex-1 font-mono text-sm"
                  value={defaultModelDraft}
                  onChange={event => setDefaultModelDraft(event.target.value)}
                  onKeyDown={event => {
                    if (event.key === 'Enter') void handleApplyDefaultModel()
                  }}
                  placeholder="provider/model"
                  title={t('minimax.runtime.defaultModelHint')}
                />
                <IdPicker
                  label={t('minimax.runtime.pickDefaultModel')}
                  value={runtime.defaultModel ?? ''}
                  options={defaultModelOptions}
                  onPick={setDefaultModelDraft}
                />
                <Button
                  size="sm"
                  onClick={() => void handleApplyDefaultModel()}
                  disabled={!defaultModelDirty}
                >
                  {t('common.apply')}
                </Button>
                <Button
                  variant="ghost"
                  size="icon"
                  aria-label={t('common.reset')}
                  title={t('common.reset')}
                  onClick={handleResetDefaultModel}
                  disabled={!defaultModelDirty}
                >
                  <RotateCcw className="h-4 w-4" />
                </Button>
              </div>
              <p className="text-xs text-muted-foreground ms-42">
                {t('minimax.runtime.defaultModelHint')}
              </p>
              {storedDefaultModelNeedsPrefix && (
                <p className="text-xs text-destructive ms-42">
                  {t('minimax.runtime.defaultModelNeedsPrefix')}
                </p>
              )}
            </div>

            <div
              role="group"
              aria-label={t('minimax.runtime.defaultModelVariant')}
              className="flex items-center gap-2"
            >
              <Label
                htmlFor="minimax-default-model-variant"
                className="w-40 shrink-0 text-sm"
              >
                {t('minimax.runtime.defaultModelVariant')}
              </Label>
              <Input
                id="minimax-default-model-variant"
                className="flex-1 font-mono text-sm"
                value={defaultModelVariantDraft}
                onChange={event =>
                  setDefaultModelVariantDraft(event.target.value)
                }
                onKeyDown={event => {
                  if (event.key === 'Enter')
                    void handleApplyDefaultModelVariant()
                }}
              />
              <Button
                size="sm"
                onClick={() => void handleApplyDefaultModelVariant()}
                disabled={!defaultModelVariantDirty}
              >
                {t('common.apply')}
              </Button>
              <Button
                variant="ghost"
                size="icon"
                aria-label={t('common.reset')}
                title={t('common.reset')}
                onClick={handleResetDefaultModelVariant}
                disabled={!defaultModelVariantDirty}
              >
                <RotateCcw className="h-4 w-4" />
              </Button>
            </div>

            <div className="flex items-center gap-2">
              <Label
                htmlFor="minimax-permission-mode"
                className="w-40 shrink-0 text-sm"
              >
                {t('minimax.runtime.permissionMode')}
              </Label>
              <Select
                value={runtime.permissionMode ?? CLEAR_VALUE}
                onValueChange={value =>
                  void handleRuntimeChange(
                    'permissionMode',
                    value === CLEAR_VALUE ? null : value
                  )
                }
              >
                <SelectTrigger id="minimax-permission-mode" className="flex-1">
                  <SelectValue placeholder={t('minimax.runtime.notSet')} />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value={CLEAR_VALUE}>
                    {t('minimax.runtime.notSet')}
                  </SelectItem>
                  {MINIMAX_PERMISSION_MODES.map(mode => (
                    <SelectItem key={mode} value={mode}>
                      {mode}
                    </SelectItem>
                  ))}
                </SelectContent>
              </Select>
            </div>

            <div className="flex items-center gap-2">
              <Label
                htmlFor="minimax-model-source"
                className="w-40 shrink-0 text-sm"
              >
                {t('minimax.runtime.modelSource')}
              </Label>
              <Select
                value={runtime.minimaxModelSource ?? CLEAR_VALUE}
                onValueChange={value =>
                  void handleRuntimeChange(
                    'minimaxModelSource',
                    value === CLEAR_VALUE ? null : value
                  )
                }
              >
                <SelectTrigger id="minimax-model-source" className="flex-1">
                  <SelectValue placeholder={t('minimax.runtime.notSet')} />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value={CLEAR_VALUE}>
                    {t('minimax.runtime.notSet')}
                  </SelectItem>
                  {MINIMAX_MODEL_SOURCES.map(source => (
                    <SelectItem key={source} value={source}>
                      {source}
                    </SelectItem>
                  ))}
                </SelectContent>
              </Select>
            </div>
          </CardContent>
        </Card>
        {/* Providers */}
        <Card className="py-3.5 gap-2.5">
          <CardHeader className="px-4 pb-0">
            <div className="flex items-center justify-between">
              <CardTitle className="text-base">
                {t('minimax.providers.title')}
              </CardTitle>
              <div className="flex items-center gap-2">
                <Button
                  variant="outline"
                  size="sm"
                  onClick={() => openImport(null)}
                >
                  <CloudDownload className="h-4 w-4 mr-1" />
                  {t('minimax.provider.importFromChannel')}
                </Button>
                <Button variant="outline" size="sm" onClick={openNewProvider}>
                  <Plus className="h-4 w-4 mr-1" />
                  {t('minimax.provider.add')}
                </Button>
              </div>
            </div>
          </CardHeader>
          <CardContent className="px-4 space-y-2">
            <TooltipProvider>
              {providers.length === 0 ? (
                <p className="text-sm text-muted-foreground">
                  {t('minimax.provider.noProviders')}
                </p>
              ) : (
                providers.map(([providerId, provider]) => (
                  <ProviderCard
                    key={providerId}
                    providerId={providerId}
                    modelCount={Object.keys(provider?.models ?? {}).length}
                    hasApiKey={Boolean(provider?.options?.apiKey)}
                    api={provider?.api}
                    testModelId={Object.keys(provider?.models ?? {})[0] ?? null}
                    onEdit={() => openEditProvider(providerId)}
                    onDelete={() => setProviderToDelete(providerId)}
                    onImport={() => openImport(providerId)}
                  />
                ))
              )}
            </TooltipProvider>
          </CardContent>
        </Card>

        {/* mcode CLI */}
        <Card className="py-3.5 gap-2.5">
          <CardHeader className="px-4 pb-0">
            <div className="flex items-center justify-between">
              <CardTitle className="text-base">
                {t('minimax.cli.title')}
              </CardTitle>
              <Button
                variant="outline"
                size="sm"
                onClick={() => void loadCliStatus()}
                title={t('common.refresh')}
              >
                <RefreshCw className="h-4 w-4 mr-1" />
                {t('common.refresh')}
              </Button>
            </div>
          </CardHeader>
          <CardContent className="px-4 space-y-3">
            <div className="flex items-center gap-2 text-sm">
              {cliStatus?.installed ? (
                <Check className="h-4 w-4 text-green-600 dark:text-green-400" />
              ) : (
                <Terminal className="h-4 w-4 text-muted-foreground" />
              )}
              <span>
                {cliStatus?.installed
                  ? t('minimax.cli.installed')
                  : t('minimax.cli.notInstalled')}
              </span>
              {cliStatus?.version && (
                <span className="font-mono text-xs text-muted-foreground">
                  {cliStatus.version}
                </span>
              )}
            </div>

            {cliStatus?.error && !cliStatus.installed && (
              <p className="text-xs text-muted-foreground break-all">
                {cliStatus.error}
              </p>
            )}

            {installCommands.length > 0 && (
              <div className="space-y-2">
                <Label className="text-xs">
                  {t('minimax.cli.installCommands')}
                </Label>
                {installCommands.map(command => (
                  <button
                    key={command.id}
                    type="button"
                    className="block w-full text-start bg-muted p-2 rounded text-xs font-mono break-all cursor-pointer hover:bg-muted/80 transition-colors"
                    onClick={() =>
                      void handleCopyInstallCommand(command.command)
                    }
                    title={t('minimax.cli.copyCommand')}
                  >
                    <span className="text-muted-foreground">
                      {command.label}:
                    </span>
                    {command.command}
                  </button>
                ))}
              </div>
            )}

            <div className="flex flex-wrap items-center gap-2">
              <Button
                variant="outline"
                size="sm"
                onClick={() => void handleLaunchExternal()}
                disabled={!cliStatus?.installed}
              >
                <ExternalLink className="h-4 w-4 mr-1" />
                {t('minimax.cli.launchExternal')}
              </Button>
              <Button
                variant="outline"
                size="sm"
                onClick={() => void handleLaunchInTerminal()}
                disabled={!cliStatus?.installed}
              >
                <Terminal className="h-4 w-4 mr-1" />
                {t('minimax.cli.launchTerminal')}
              </Button>
              <Button
                variant="ghost"
                size="sm"
                onClick={() =>
                  void handleCopyInstallCommand(
                    installCommands.map(command => command.command).join(' && ')
                  )
                }
                disabled={installCommands.length === 0}
              >
                <Copy className="h-4 w-4 mr-1" />
                {t('minimax.cli.copyCommand')}
              </Button>
            </div>
          </CardContent>
        </Card>
      </div>
      <ProviderDialog
        key={`${providerDialogOpen}-${editingProviderId ?? 'new'}`}
        open={providerDialogOpen}
        onOpenChange={setProviderDialogOpen}
        providerId={editingProviderId}
        provider={
          editingProviderId
            ? (config?.providers?.[editingProviderId] ?? null)
            : null
        }
        onSave={handleSaveProvider}
      />

      <MinimaxImportFromChannelDialog
        open={importOpen}
        onOpenChange={setImportOpen}
        existingProviderIds={providers.map(([providerId]) => providerId)}
        existingProviders={config?.providers ?? {}}
        targetProviderId={importTargetProviderId}
        onImported={handleImported}
      />

      <Dialog
        open={providerToDelete !== null}
        onOpenChange={open => {
          if (!open) setProviderToDelete(null)
        }}
      >
        <DialogContent onCloseAutoFocus={event => event.preventDefault()}>
          <DialogHeader>
            <DialogTitle>{t('minimax.provider.delete')}</DialogTitle>
            <DialogDescription>
              {t('minimax.provider.deleteDescription')}
            </DialogDescription>
          </DialogHeader>
          <DialogFooter>
            <Button variant="outline" onClick={() => setProviderToDelete(null)}>
              {t('common.cancel')}
            </Button>
            <Button
              variant="destructive"
              onClick={() => void handleDeleteProvider()}
            >
              {t('common.delete')}
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>
    </div>
  )
}
