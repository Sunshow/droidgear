import { useState } from 'react'
import { useTranslation } from 'react-i18next'
import { LoaderCircle, RotateCcw, Save, Undo2 } from 'lucide-react'
import { toast } from 'sonner'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@/components/ui/select'
import { useDshStore } from '@/store/dsh-store'
import type { DshConfigEntryView, JsonValue } from '@/lib/bindings'
import { JsExpressionBadge } from './config/JsExpressionBadge'
import { OverrideBadge } from './config/OverrideBadge'
import {
  type JsonObject,
  entryTitleKey,
  findEntry,
  isJsExpression,
  isJsonObject,
  jsonEquals,
  layerLabelKey,
} from './dsh-config-utils'
import {
  AUXILIARY_MODEL_ENTRY_IDS,
  collectRouteOptions,
  type RouteOption,
} from './dsh-agent-candidates'
import { useOptionLabel } from './dsh-option-labels'
import { PROVIDER_REASONING_LEVELS } from './provider-defaults'

const SHARED_AUXILIARY_ID = 'auxiliary-model'

const UNSET_VALUE = '__default__'
const ROUTE_PREFIX = 'route:'

function encodeRoute(provider: string, model: string): string {
  return `${ROUTE_PREFIX}${provider}\0${model}`
}

function decodeModelChoice(
  encoded: string,
  isShared: boolean
): JsonValue | undefined {
  if (encoded === UNSET_VALUE) return undefined
  if (isShared && encoded === 'automatic') return 'automatic'
  if (!isShared && (encoded === 'auxiliary' || encoded === 'primary')) {
    return encoded
  }
  if (encoded.startsWith(ROUTE_PREFIX)) {
    const body = encoded.slice(ROUTE_PREFIX.length)
    const sep = body.indexOf('\0')
    if (sep > 0 && sep < body.length - 1) {
      return {
        provider: body.slice(0, sep),
        model: body.slice(sep + 1),
      }
    }
  }
  return undefined
}

function encodeModelChoice(
  value: JsonValue | undefined,
  isShared: boolean
): string {
  if (typeof value === 'string') {
    if (isShared && value === 'automatic') return 'automatic'
    if (!isShared && (value === 'auxiliary' || value === 'primary')) {
      return value
    }
  }
  if (
    isJsonObject(value) &&
    typeof value['provider'] === 'string' &&
    typeof value['model'] === 'string'
  ) {
    return encodeRoute(value['provider'], value['model'])
  }
  return isShared ? 'automatic' : UNSET_VALUE
}

function readConfigField(
  entry: DshConfigEntryView,
  key: string
): JsonValue | undefined {
  if (!isJsonObject(entry.config)) return undefined
  const value = entry.config[key]
  return value === undefined || value === null ? undefined : value
}

interface AuxiliaryRowProps {
  entry: DshConfigEntryView
  isShared: boolean
  routes: RouteOption[]
  saving: boolean
  optionLabel: (value: string) => string
  onSave: (config: JsonValue | null) => Promise<void>
}

function AuxiliaryModelRow({
  entry,
  isShared,
  routes,
  saving,
  optionLabel,
  onSave,
}: AuxiliaryRowProps) {
  const { t } = useTranslation()

  const storedModel = readConfigField(entry, 'model')
  const storedEffort = readConfigField(entry, 'reasoningEffort')
  const modelIsJs = isJsExpression(storedModel)
  const effortIsJs = isJsExpression(storedEffort)
  const configKey = JSON.stringify(entry.config ?? null)

  const initialModelEncoded = encodeModelChoice(storedModel, isShared)
  const initialEffortEncoded =
    typeof storedEffort === 'string' && storedEffort.trim().length > 0
      ? storedEffort
      : UNSET_VALUE

  const [draftState, setDraftState] = useState<{
    key: string
    model?: string
    effort?: string
  }>({ key: configKey })

  const activeDraft =
    draftState.key === configKey ? draftState : { key: configKey }
  const modelValue = activeDraft.model ?? initialModelEncoded
  const effortValue = activeDraft.effort ?? initialEffortEncoded

  const modelDirty = modelValue !== initialModelEncoded
  const effortDirty = effortValue !== initialEffortEncoded
  const dirty = modelDirty || effortDirty
  const shadowed = entry.shadowedByHome
  const disabled = saving || shadowed

  const titleKey = entryTitleKey(entry.id)
  const rowTitle = titleKey ? t(titleKey) : entry.id
  const taskHintKey = isShared
    ? 'dsh.auxiliary.hint.shared'
    : entry.id === 'auxiliary-model-auto-review'
      ? 'dsh.auxiliary.hint.primaryDefault'
      : entry.id === 'auxiliary-model-timeline-report'
        ? 'dsh.auxiliary.hint.auxiliaryInherit'
        : 'dsh.auxiliary.hint.auxiliaryLowest'

  const modelOptions: { value: string; label: string }[] = isShared
    ? [{ value: 'automatic', label: optionLabel('automatic') }]
    : [
        { value: UNSET_VALUE, label: t('dsh.auxiliary.taskDefault') },
        { value: 'auxiliary', label: optionLabel('auxiliary') },
        { value: 'primary', label: optionLabel('primary') },
      ]

  const seenRoutes = new Set<string>()
  for (const route of routes) {
    const encoded = encodeRoute(route.provider, route.model)
    seenRoutes.add(encoded)
    modelOptions.push({ value: encoded, label: route.label })
  }
  if (
    modelValue.startsWith(ROUTE_PREFIX) &&
    !seenRoutes.has(modelValue) &&
    isJsonObject(storedModel) &&
    typeof storedModel['provider'] === 'string' &&
    typeof storedModel['model'] === 'string'
  ) {
    modelOptions.push({
      value: modelValue,
      label: `${storedModel['provider']} / ${storedModel['model']}`,
    })
  }

  const effortOptions: { value: string; label: string }[] = [
    { value: UNSET_VALUE, label: t('dsh.auxiliary.effortDefault') },
    ...PROVIDER_REASONING_LEVELS.map(level => ({
      value: level,
      label: optionLabel(level),
    })),
  ]
  if (
    effortValue !== UNSET_VALUE &&
    !effortOptions.some(option => option.value === effortValue)
  ) {
    effortOptions.push({
      value: effortValue,
      label: optionLabel(effortValue),
    })
  }

  const clearDraft = () => setDraftState({ key: configKey })

  const handleSave = async () => {
    const base: JsonObject = isJsonObject(entry.config)
      ? { ...entry.config }
      : {}
    if (!modelIsJs) {
      const nextModel = decodeModelChoice(modelValue, isShared)
      if (nextModel === undefined) {
        delete base['model']
      } else {
        base['model'] = nextModel
      }
    }
    if (!effortIsJs) {
      if (effortValue === UNSET_VALUE) {
        delete base['reasoningEffort']
      } else {
        base['reasoningEffort'] = effortValue
      }
    }
    const nextConfig: JsonValue | null =
      Object.keys(base).length === 0 ? null : base
    if (jsonEquals(nextConfig, entry.config ?? null)) {
      clearDraft()
      return
    }
    try {
      await onSave(nextConfig)
      clearDraft()
      toast.success(t('dsh.config.saved'))
    } catch (error) {
      toast.error(error instanceof Error ? error.message : String(error))
    }
  }

  const handleReset = async () => {
    try {
      await onSave(null)
      clearDraft()
      toast.success(t('dsh.config.saved'))
    } catch (error) {
      toast.error(error instanceof Error ? error.message : String(error))
    }
  }

  return (
    <div data-entry-id={entry.id} className="space-y-3 rounded-md border p-3">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div className="min-w-0 space-y-0.5">
          <div className="flex flex-wrap items-center gap-2">
            <span className="text-sm font-medium">{rowTitle}</span>
            <code className="rounded bg-muted px-1.5 py-0.5 text-xs text-muted-foreground">
              {entry.id}
            </code>
            <Badge variant="outline" className="text-xs text-muted-foreground">
              {t(layerLabelKey(entry.layer))}
            </Badge>
            {entry.overridden ? <OverrideBadge /> : null}
            {entry.hasJs ? <JsExpressionBadge /> : null}
          </div>
          <p className="text-xs text-muted-foreground">{t(taskHintKey)}</p>
          {shadowed ? (
            <p className="text-xs text-destructive">
              {t('dsh.config.homePatchShadow')}
            </p>
          ) : null}
        </div>
      </div>

      <div className="grid gap-3 sm:grid-cols-2">
        <div className="space-y-1.5">
          <label
            htmlFor={`dsh-aux-model-${entry.id}`}
            className="block text-xs font-medium text-muted-foreground"
          >
            {t('dsh.auxiliary.modelLabel')}
          </label>
          {modelIsJs ? (
            <span className="block truncate rounded-md bg-muted px-2 py-1.5 font-mono text-xs">
              {`!!js ${String(isJsonObject(storedModel) ? storedModel['$js'] : '')}`}
            </span>
          ) : (
            <Select
              value={modelValue}
              onValueChange={next =>
                setDraftState({
                  key: configKey,
                  model: next,
                  effort: activeDraft.effort,
                })
              }
              disabled={disabled}
            >
              <SelectTrigger id={`dsh-aux-model-${entry.id}`}>
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                {modelOptions.map(option => (
                  <SelectItem key={option.value} value={option.value}>
                    {option.label}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          )}
        </div>

        <div className="space-y-1.5">
          <label
            htmlFor={`dsh-aux-effort-${entry.id}`}
            className="block text-xs font-medium text-muted-foreground"
          >
            {t('dsh.auxiliary.effortLabel')}
          </label>
          {effortIsJs ? (
            <span className="block truncate rounded-md bg-muted px-2 py-1.5 font-mono text-xs">
              {`!!js ${String(isJsonObject(storedEffort) ? storedEffort['$js'] : '')}`}
            </span>
          ) : (
            <Select
              value={effortValue}
              onValueChange={next =>
                setDraftState({
                  key: configKey,
                  model: activeDraft.model,
                  effort: next,
                })
              }
              disabled={disabled}
            >
              <SelectTrigger id={`dsh-aux-effort-${entry.id}`}>
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                {effortOptions.map(option => (
                  <SelectItem key={option.value} value={option.value}>
                    {option.label}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          )}
        </div>
      </div>

      <div className="flex flex-wrap items-center justify-end gap-2">
        {dirty ? (
          <Button
            type="button"
            variant="ghost"
            size="sm"
            onClick={clearDraft}
            disabled={saving}
          >
            <Undo2 aria-hidden="true" />
            {t('dsh.config.discard')}
          </Button>
        ) : null}
        <Button
          type="button"
          variant="outline"
          size="sm"
          disabled={!entry.overridden || disabled}
          onClick={() => {
            void handleReset()
          }}
        >
          <RotateCcw aria-hidden="true" />
          {t('dsh.config.reset')}
        </Button>
        <Button
          type="button"
          size="sm"
          disabled={!dirty || disabled}
          onClick={() => {
            void handleSave()
          }}
        >
          {saving ? (
            <LoaderCircle
              className="animate-spin"
              aria-hidden="true"
              data-icon="inline-start"
            />
          ) : (
            <Save aria-hidden="true" />
          )}
          {saving ? t('dsh.config.saving') : t('dsh.config.save')}
        </Button>
      </div>
    </div>
  )
}

/**
 * Curated DSH 0.4 auxiliary model card: configures the shared default
 * (`auxiliary-model`) and per-task slots (`auxiliary-model-*`).
 */
export function DshAuxiliaryModelsCard() {
  const { t } = useTranslation()
  const snapshot = useDshStore(state => state.snapshot)
  const saveEntry = useDshStore(state => state.saveEntry)
  const savingEntryId = useDshStore(state => state.savingEntryId)
  const optionLabel = useOptionLabel()

  if (!snapshot) return null

  const entries = AUXILIARY_MODEL_ENTRY_IDS.map(id =>
    findEntry(snapshot, id)
  ).filter((entry): entry is DshConfigEntryView => entry !== undefined)

  if (entries.length === 0) return null

  const routes = collectRouteOptions(snapshot.entries, optionLabel)

  return (
    <section
      data-component="auxiliary-models"
      className="rounded-lg border bg-card text-card-foreground"
    >
      <header className="space-y-1 p-4">
        <h3 className="text-sm font-medium">{t('dsh.auxiliary.title')}</h3>
        <p className="text-xs text-muted-foreground">
          {t('dsh.auxiliary.description')}
        </p>
      </header>
      <div className="space-y-3 border-t p-4">
        {entries.map(entry => (
          <AuxiliaryModelRow
            key={entry.id}
            entry={entry}
            isShared={entry.id === SHARED_AUXILIARY_ID}
            routes={routes}
            saving={savingEntryId === entry.id}
            optionLabel={optionLabel}
            onSave={config => saveEntry(entry.id, config)}
          />
        ))}
      </div>
    </section>
  )
}
