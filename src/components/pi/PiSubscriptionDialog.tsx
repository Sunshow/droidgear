import { useState } from 'react'
import { useTranslation } from 'react-i18next'
import {
  AlertTriangle,
  ExternalLink,
  KeyRound,
  LoaderCircle,
  LogIn,
  Terminal,
} from 'lucide-react'
import { openUrl } from '@tauri-apps/plugin-opener'
import { toast } from 'sonner'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Checkbox } from '@/components/ui/checkbox'
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@/components/ui/dialog'
import { Label } from '@/components/ui/label'
import { SecretInput } from '@/components/ui/secret-input'
import {
  Select,
  SelectContent,
  SelectGroup,
  SelectItem,
  SelectLabel,
  SelectTrigger,
  SelectValue,
} from '@/components/ui/select'
import {
  commands,
  type PiSubscriptionCatalogItem,
  type PiSubscriptionStatusItem,
  type PiSubscriptionsStatus,
} from '@/lib/bindings'
import { usePiStore } from '@/store/pi-store'
import { useTerminalStore } from '@/store/terminal-store'
import { useUIStore } from '@/store/ui-store'

interface PiSubscriptionDialogProps {
  open: boolean
  onOpenChange: (open: boolean) => void
  status: PiSubscriptionsStatus | null
  initialProviderId: string | null
}

function formatCatalogLabel(item: PiSubscriptionCatalogItem): string {
  return item.variantLabel ? `${item.name} — ${item.variantLabel}` : item.name
}

function toStringEnv(
  raw: Partial<Record<string, string>>
): Record<string, string> {
  const out: Record<string, string> = {}
  for (const [k, v] of Object.entries(raw)) {
    if (typeof v === 'string') out[k] = v
  }
  return out
}

interface SubscriptionFormProps {
  status: PiSubscriptionsStatus
  initialProviderId: string | null
  onClose: () => void
}

function SubscriptionForm({
  status,
  initialProviderId,
  onClose,
}: SubscriptionFormProps) {
  const { t } = useTranslation()
  const catalog = status.catalog
  const defaultProviderId =
    initialProviderId && catalog.some(c => c.providerId === initialProviderId)
      ? initialProviderId
      : (catalog[0]?.providerId ?? 'google-ai-ultra')

  const [selectedId, setSelectedId] = useState(defaultProviderId)
  const [authMode, setAuthMode] = useState<'oauth' | 'apiKey'>(() => {
    const initial = catalog.find(c => c.providerId === defaultProviderId)
    return initial?.authKind === 'apiKey' ? 'apiKey' : 'oauth'
  })
  const [noBrowser, setNoBrowser] = useState(false)
  const [apiKey, setApiKey] = useState('')
  const [submitting, setSubmitting] = useState(false)

  const selected =
    catalog.find(c => c.providerId === selectedId) ?? catalog[0] ?? null
  const statusItem: PiSubscriptionStatusItem | undefined = status.items.find(
    item => item.providerId === selected?.providerId
  )

  const handleSelectProvider = (providerId: string) => {
    setSelectedId(providerId)
    const next = catalog.find(c => c.providerId === providerId)
    if (next) {
      setAuthMode(next.authKind === 'apiKey' ? 'apiKey' : 'oauth')
    }
    setApiKey('')
    setNoBrowser(false)
  }

  const effectiveMode: 'oauth' | 'apiKey' =
    selected?.authKind === 'apiKey'
      ? 'apiKey'
      : selected?.authKind === 'oauth'
        ? 'oauth'
        : authMode

  const cliInstalled = status.cli.installed
  const cliSupported = cliInstalled && (statusItem?.cliSupported ?? true)

  const handleLoginInBuiltInTerminal = async (useApiKey: boolean) => {
    if (!selected) return
    setSubmitting(true)
    try {
      const result = await commands.getPiSubscriptionLoginPlan(
        selected.providerId,
        useApiKey,
        !useApiKey && noBrowser
      )
      if (result.status !== 'ok') {
        toast.error(result.error)
        return
      }
      const plan = result.data
      useUIStore.getState().setCurrentView('pi')
      useUIStore.getState().setPiSubView('terminal')
      useTerminalStore
        .getState()
        .createTerminal(`pi-${selected.providerId}`, undefined, {
          prefillCommand: plan.command,
          autoExecute: true,
          env: toStringEnv(plan.env),
        })
      toast.success(
        t('pi.subscriptions.loginStartedTerminal', {
          name: formatCatalogLabel(selected),
        })
      )
      onClose()
    } catch (error) {
      toast.error(String(error))
    } finally {
      setSubmitting(false)
    }
  }

  const handleLoginInExternalTerminal = async (useApiKey: boolean) => {
    if (!selected) return
    setSubmitting(true)
    try {
      const result = await commands.launchPiSubscriptionLogin(
        selected.providerId,
        useApiKey,
        !useApiKey && noBrowser
      )
      if (result.status !== 'ok') {
        toast.error(result.error)
        return
      }
      toast.success(
        t('pi.subscriptions.loginStartedExternal', {
          name: formatCatalogLabel(selected),
        })
      )
      onClose()
    } catch (error) {
      toast.error(String(error))
    } finally {
      setSubmitting(false)
    }
  }

  const handleSaveApiKey = async () => {
    if (!selected || !apiKey.trim()) return
    setSubmitting(true)
    try {
      const saved = await usePiStore
        .getState()
        .saveSubscriptionApiKey(selected.providerId, apiKey.trim())
      if (!saved) {
        const err = usePiStore.getState().error
        if (err) toast.error(err)
        return
      }
      toast.success(
        t('pi.subscriptions.apiKeySaved', {
          name: formatCatalogLabel(selected),
        })
      )
      onClose()
    } finally {
      setSubmitting(false)
    }
  }

  const oauthItems = catalog.filter(
    item => item.authKind === 'oauth' || item.authKind === 'oauthOrApiKey'
  )
  const apiKeyItems = catalog.filter(item => item.authKind === 'apiKey')

  return (
    <>
      <div className="space-y-4 py-2">
        {/* Subscription picker */}
        <div className="space-y-2">
          <Label>{t('pi.subscriptions.selectPlan')}</Label>
          <Select value={selectedId} onValueChange={handleSelectProvider}>
            <SelectTrigger>
              <SelectValue />
            </SelectTrigger>
            <SelectContent className="max-h-72">
              <SelectGroup>
                <SelectLabel>{t('pi.subscriptions.groupOauth')}</SelectLabel>
                {oauthItems.map(item => (
                  <SelectItem key={item.providerId} value={item.providerId}>
                    {formatCatalogLabel(item)} ({item.providerId})
                  </SelectItem>
                ))}
              </SelectGroup>
              <SelectGroup>
                <SelectLabel>{t('pi.subscriptions.groupApiKey')}</SelectLabel>
                {apiKeyItems.map(item => (
                  <SelectItem key={item.providerId} value={item.providerId}>
                    {formatCatalogLabel(item)} ({item.providerId})
                  </SelectItem>
                ))}
              </SelectGroup>
            </SelectContent>
          </Select>
        </div>

        {/* Dual-mode switch (e.g. Kimi Code) */}
        {selected?.authKind === 'oauthOrApiKey' && (
          <div className="flex items-center gap-2">
            <Button
              type="button"
              size="sm"
              variant={effectiveMode === 'oauth' ? 'secondary' : 'outline'}
              onClick={() => setAuthMode('oauth')}
            >
              <LogIn className="h-3.5 w-3.5 mr-1.5" />
              {t('pi.subscriptions.modeOauth')}
            </Button>
            <Button
              type="button"
              size="sm"
              variant={effectiveMode === 'apiKey' ? 'secondary' : 'outline'}
              onClick={() => setAuthMode('apiKey')}
            >
              <KeyRound className="h-3.5 w-3.5 mr-1.5" />
              {t('pi.subscriptions.modeApiKey')}
            </Button>
          </div>
        )}

        {/* Selected plan metadata */}
        {selected && (
          <div className="rounded-md border bg-muted/40 p-3 space-y-2 text-xs">
            <div className="flex flex-wrap items-center gap-1.5">
              <Badge variant="outline" className="font-mono text-[11px]">
                {selected.providerId}
              </Badge>
              <Badge variant="secondary" className="text-[11px]">
                {t('pi.subscriptions.defaultModelBadge', {
                  model: selected.defaultModel,
                })}
              </Badge>
              {selected.minPiVersion && (
                <Badge variant="outline" className="text-[11px]">
                  Pi &gt;= {selected.minPiVersion}
                </Badge>
              )}
            </div>

            {selected.builtinModels.length > 1 && (
              <p className="text-muted-foreground">
                {t('pi.subscriptions.includedModels', {
                  models: selected.builtinModels.join(', '),
                })}
              </p>
            )}

            {effectiveMode === 'oauth' && (
              <p className="text-muted-foreground">
                {t(`pi.subscriptions.flow.${selected.loginFlow}`)}
              </p>
            )}

            {selected.expiryHintKey === 'sevenDays' && (
              <p className="text-muted-foreground">
                {t('pi.subscriptions.expiryHint.sevenDays')}
              </p>
            )}
            {selected.expiryHintKey === 'noAutoRefresh' && (
              <p className="text-muted-foreground">
                {t('pi.subscriptions.expiryHint.noAutoRefresh')}
              </p>
            )}

            {selected.termsUrl && (
              <p className="text-muted-foreground">
                {t('pi.subscriptions.googleTermsNotice')}{' '}
                <button
                  type="button"
                  className="underline text-foreground hover:text-primary inline-flex items-center gap-0.5"
                  onClick={() => {
                    void openUrl(selected.termsUrl as string)
                  }}
                >
                  {t('pi.subscriptions.unpaidServicesTerms')}
                  <ExternalLink className="h-3 w-3" />
                </button>
              </p>
            )}

            {selected.guideUrl && (
              <div>
                <button
                  type="button"
                  className="underline text-muted-foreground hover:text-foreground inline-flex items-center gap-1"
                  onClick={() => {
                    void openUrl(selected.guideUrl as string)
                  }}
                >
                  {t('pi.subscriptions.providerGuide')}
                  <ExternalLink className="h-3 w-3" />
                </button>
              </div>
            )}
          </div>
        )}

        {/* Pi CLI compatibility warning for OAuth */}
        {selected && effectiveMode === 'oauth' && !cliSupported && (
          <div className="rounded-md border border-amber-500/40 bg-amber-500/10 p-3 text-xs flex items-start gap-2">
            <AlertTriangle className="h-4 w-4 text-amber-600 dark:text-amber-400 shrink-0 mt-0.5" />
            <div className="space-y-1">
              {!cliInstalled ? (
                <p>{t('pi.subscriptions.cliMissing')}</p>
              ) : (
                <p>
                  {t('pi.subscriptions.cliTooOld', {
                    current: status.cli.version ?? 'unknown',
                    required: selected.minPiVersion ?? '1.9.0',
                  })}
                </p>
              )}
            </div>
          </div>
        )}

        {/* OAuth options */}
        {selected &&
          effectiveMode === 'oauth' &&
          selected.supportsNoBrowser && (
            <div className="flex items-start gap-2">
              <Checkbox
                id="pi-sub-no-browser"
                checked={noBrowser}
                onCheckedChange={checked => setNoBrowser(!!checked)}
              />
              <div className="space-y-0.5">
                <Label
                  htmlFor="pi-sub-no-browser"
                  className="cursor-pointer text-xs"
                >
                  {t('pi.subscriptions.noBrowserLabel')}
                </Label>
                <p className="text-[11px] text-muted-foreground">
                  {t('pi.subscriptions.noBrowserHint')}
                </p>
              </div>
            </div>
          )}

        {/* API key input */}
        {selected && effectiveMode === 'apiKey' && (
          <div className="space-y-2">
            <Label htmlFor="pi-sub-api-key">
              {t('pi.subscriptions.planApiKeyLabel')}
            </Label>
            <SecretInput
              id="pi-sub-api-key"
              value={apiKey}
              onChange={e => setApiKey(e.target.value)}
              placeholder={
                selected.keyPrefixHint
                  ? `${selected.keyPrefixHint}...`
                  : selected.envVars[0]
                    ? `$${selected.envVars[0]}`
                    : 'sk-...'
              }
            />
            <p className="text-xs text-muted-foreground">
              {t('pi.subscriptions.planApiKeyHint', {
                envVar: selected.envVars[0] ?? 'API_KEY',
              })}
              {selected.keyPrefixHint
                ? ` (${t('pi.subscriptions.keyPrefixHint', { prefix: selected.keyPrefixHint })})`
                : ''}
            </p>
          </div>
        )}
      </div>

      <DialogFooter className="flex-wrap gap-2">
        <Button variant="outline" onClick={onClose} disabled={submitting}>
          {t('common.cancel')}
        </Button>

        {selected && effectiveMode === 'oauth' ? (
          <>
            <Button
              variant="outline"
              disabled={!cliSupported || submitting}
              onClick={() => {
                void handleLoginInExternalTerminal(false)
              }}
            >
              <ExternalLink className="h-4 w-4 mr-1.5" />
              {t('pi.subscriptions.signInExternalTerminal')}
            </Button>
            <Button
              disabled={!cliSupported || submitting}
              onClick={() => {
                void handleLoginInBuiltInTerminal(false)
              }}
            >
              {submitting ? (
                <LoaderCircle className="h-4 w-4 mr-1.5 animate-spin" />
              ) : (
                <Terminal className="h-4 w-4 mr-1.5" />
              )}
              {t('pi.subscriptions.signInBuiltInTerminal')}
            </Button>
          </>
        ) : (
          <>
            {cliInstalled && (
              <Button
                variant="outline"
                disabled={submitting}
                onClick={() => {
                  void handleLoginInBuiltInTerminal(true)
                }}
              >
                <Terminal className="h-4 w-4 mr-1.5" />
                {t('pi.subscriptions.configureInTerminal')}
              </Button>
            )}
            <Button
              disabled={!apiKey.trim() || submitting}
              onClick={() => {
                void handleSaveApiKey()
              }}
            >
              {submitting ? (
                <LoaderCircle className="h-4 w-4 mr-1.5 animate-spin" />
              ) : (
                <KeyRound className="h-4 w-4 mr-1.5" />
              )}
              {t('pi.subscriptions.saveApiKey')}
            </Button>
          </>
        )}
      </DialogFooter>
    </>
  )
}

export function PiSubscriptionDialog({
  open,
  onOpenChange,
  status,
  initialProviderId,
}: PiSubscriptionDialogProps) {
  const { t } = useTranslation()
  const formKey = initialProviderId ?? 'new'

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent
        className="max-w-lg"
        onCloseAutoFocus={event => event.preventDefault()}
      >
        <DialogHeader>
          <DialogTitle>{t('pi.subscriptions.dialogTitle')}</DialogTitle>
          <DialogDescription>
            {t('pi.subscriptions.dialogDescription')}
          </DialogDescription>
        </DialogHeader>
        {open && status && (
          <SubscriptionForm
            key={formKey}
            status={status}
            initialProviderId={initialProviderId}
            onClose={() => onOpenChange(false)}
          />
        )}
      </DialogContent>
    </Dialog>
  )
}
