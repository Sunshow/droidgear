import { useEffect, useState } from 'react'
import { useTranslation } from 'react-i18next'
import { Plus, Trash2, Wifi, WifiOff, LoaderCircle } from 'lucide-react'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { SecretInput } from '@/components/ui/secret-input'
import { Label } from '@/components/ui/label'
import { Checkbox } from '@/components/ui/checkbox'
import { Textarea } from '@/components/ui/textarea'
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@/components/ui/dialog'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@/components/ui/select'
import type {
  MinimaxModel,
  MinimaxProvider,
  MinimaxProviderTestResult,
} from '@/lib/bindings'
import { useMinimaxStore } from '@/store/minimax-store'
import {
  isValidMinimaxLimit,
  joinMinimaxList,
  MINIMAX_API_FORMATS,
  splitMinimaxList,
  validateMinimaxProviderId,
} from './minimax-rules'

interface ModelDraft {
  id: string
  name: string
  enabled: boolean
  contextLimit: string
  outputLimit: string
  inputModalities: string
  outputModalities: string
  reasoning: boolean
  effortOptions: string
  toolCall: boolean
  headersJson: string
}

function emptyModelDraft(id = ''): ModelDraft {
  return {
    id,
    name: '',
    enabled: true,
    contextLimit: '',
    outputLimit: '',
    inputModalities: 'text',
    outputModalities: 'text',
    reasoning: false,
    effortOptions: '',
    toolCall: false,
    headersJson: '',
  }
}

function draftFromModel(
  id: string,
  model: MinimaxModel | undefined
): ModelDraft {
  const entry = model ?? {}
  return {
    id,
    name: entry.name ?? '',
    enabled: entry.enabled !== false,
    contextLimit:
      entry.limit?.context != null ? String(entry.limit.context) : '',
    outputLimit: entry.limit?.output != null ? String(entry.limit.output) : '',
    inputModalities: joinMinimaxList(entry.modalities?.input),
    outputModalities: joinMinimaxList(entry.modalities?.output),
    reasoning: entry.reasoning === true,
    effortOptions: joinMinimaxList(entry.thinking?.effortOptions),
    toolCall: entry.tool_call === true,
    headersJson: entry.headers ? JSON.stringify(entry.headers, null, 2) : '',
  }
}

function parseHeaders(raw: string): {
  value: Record<string, string> | null
  error: string | null
} {
  if (!raw.trim()) return { value: null, error: null }
  try {
    const parsed = JSON.parse(raw) as unknown
    if (
      typeof parsed !== 'object' ||
      parsed === null ||
      Array.isArray(parsed)
    ) {
      return { value: null, error: 'headers must be a JSON object' }
    }
    const entries = Object.entries(parsed as Record<string, unknown>)
    const headers: Record<string, string> = {}
    for (const [name, value] of entries) {
      if (!name.trim()) {
        return { value: null, error: 'header names must not be empty' }
      }
      headers[name] = String(value)
    }
    return { value: headers, error: null }
  } catch {
    return { value: null, error: 'invalid JSON' }
  }
}

function parseLimit(raw: string): number | null | undefined {
  if (!raw.trim()) return undefined
  const value = Number(raw)
  return Number.isFinite(value) ? value : null
}

interface ProviderDialogProps {
  open: boolean
  onOpenChange: (open: boolean) => void
  /** Existing provider key, or null when creating a new provider. */
  providerId: string | null
  /** The saved provider, or null when creating a new provider. */
  provider: MinimaxProvider | null
  onSave: (providerId: string, provider: MinimaxProvider) => Promise<boolean>
}

export function ProviderDialog({
  open,
  onOpenChange,
  providerId,
  provider,
  onSave,
}: ProviderDialogProps) {
  const { t } = useTranslation()
  const testProviderModel = useMinimaxStore(state => state.testProviderModel)
  const isEditing = providerId !== null

  const [draftId, setDraftId] = useState(providerId ?? '')
  const [name, setName] = useState(provider?.name ?? '')
  const [kind, setKind] = useState(provider?.kind ?? '')
  const [enabled, setEnabled] = useState(provider?.enabled !== false)
  const [api, setApi] = useState(provider?.api ?? MINIMAX_API_FORMATS[1])
  const [baseUrl, setBaseUrl] = useState(provider?.options?.baseURL ?? '')
  const [apiKey, setApiKey] = useState(provider?.options?.apiKey ?? '')
  const [headersJson, setHeadersJson] = useState(
    provider?.options?.headers
      ? JSON.stringify(provider.options.headers, null, 2)
      : ''
  )
  const [models, setModels] = useState<ModelDraft[]>(() =>
    provider?.models
      ? Object.entries(provider.models).map(([id, model]) =>
          draftFromModel(id, model)
        )
      : []
  )
  const [testResult, setTestResult] =
    useState<MinimaxProviderTestResult | null>(null)
  const [isTesting, setIsTesting] = useState(false)

  useEffect(() => {
    if (!open) return
    setDraftId(providerId ?? '')
    setName(provider?.name ?? '')
    setKind(provider?.kind ?? '')
    setEnabled(provider?.enabled !== false)
    setApi(provider?.api ?? MINIMAX_API_FORMATS[1])
    setBaseUrl(provider?.options?.baseURL ?? '')
    setApiKey(provider?.options?.apiKey ?? '')
    setHeadersJson(
      provider?.options?.headers
        ? JSON.stringify(provider.options.headers, null, 2)
        : ''
    )
    setModels(
      provider?.models
        ? Object.entries(provider.models).map(([id, model]) =>
            draftFromModel(id, model)
          )
        : []
    )
    setTestResult(null)
  }, [open, providerId, provider])

  const idError = validateMinimaxProviderId(draftId)
  const parsedHeaders = parseHeaders(headersJson)
  const modelsWithIds = models.filter(model => model.id.trim())

  const limitError = models.find(model => {
    const context = parseLimit(model.contextLimit)
    const output = parseLimit(model.outputLimit)
    return (
      (context != null && !isValidMinimaxLimit(context)) ||
      (output != null && !isValidMinimaxLimit(output))
    )
  })

  const canSave =
    !idError &&
    !!baseUrl.trim() &&
    !!api &&
    modelsWithIds.length > 0 &&
    !parsedHeaders.error &&
    !limitError

  const updateModel = (index: number, patch: Partial<ModelDraft>) => {
    setModels(current =>
      current.map((model, modelIndex) =>
        modelIndex === index ? { ...model, ...patch } : model
      )
    )
  }

  const addModel = () => setModels(current => [...current, emptyModelDraft()])

  const removeModel = (index: number) =>
    setModels(current => current.filter((_, i) => i !== index))

  /** Build the provider the backend expects from the current form values. */
  const buildProvider = (): MinimaxProvider | null => {
    const headers = parseHeaders(headersJson)
    if (headers.error) return null

    const modelMap: Record<string, MinimaxModel> = {}
    for (const draft of modelsWithIds) {
      const id = draft.id.trim()
      const context = parseLimit(draft.contextLimit)
      const output = parseLimit(draft.outputLimit)
      const modelHeaders = parseHeaders(draft.headersJson)
      if (modelHeaders.error) return null
      if (context != null && !isValidMinimaxLimit(context)) return null
      if (output != null && !isValidMinimaxLimit(output)) return null

      const input = splitMinimaxList(draft.inputModalities)
      const outputModalities = splitMinimaxList(draft.outputModalities)
      const efforts = splitMinimaxList(draft.effortOptions)

      const model: MinimaxModel = {
        name: draft.name.trim() || null,
        enabled: draft.enabled,
        limit:
          context != null || output != null
            ? { context: context ?? null, output: output ?? null }
            : null,
        modalities:
          input.length > 0 || outputModalities.length > 0
            ? { input, output: outputModalities }
            : null,
        reasoning: draft.reasoning,
        thinking: efforts.length > 0 ? { effortOptions: efforts } : null,
        tool_call: draft.toolCall,
        headers: modelHeaders.value,
      }
      modelMap[id] = model
    }

    return {
      name: name.trim() || null,
      kind: kind.trim() || null,
      enabled,
      api,
      options: {
        baseURL: baseUrl.trim(),
        apiKey: apiKey.trim() || null,
        headers: headers.value,
      },
      models: modelMap,
    }
  }

  const handleSave = async () => {
    const built = buildProvider()
    if (!built) return
    const saved = await onSave(draftId.trim(), built)
    if (saved) onOpenChange(false)
  }

  const handleTest = async () => {
    const built = buildProvider()
    if (!built) return
    const target = modelsWithIds[0]
    if (!target) return
    setIsTesting(true)
    setTestResult(null)
    try {
      const result = await testProviderModel(
        draftId.trim(),
        built,
        target.id.trim()
      )
      if (result) setTestResult(result)
    } finally {
      setIsTesting(false)
    }
  }

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent
        className="max-w-3xl max-h-[90vh] flex flex-col"
        onCloseAutoFocus={event => event.preventDefault()}
      >
        <DialogHeader>
          <DialogTitle>
            {isEditing ? t('minimax.provider.edit') : t('minimax.provider.add')}
          </DialogTitle>
          <DialogDescription>
            {t('minimax.provider.description')}
          </DialogDescription>
        </DialogHeader>

        <div className="flex-1 overflow-y-auto space-y-4 py-2">
          <div className="grid grid-cols-2 gap-3">
            <div className="space-y-2">
              <Label>{t('minimax.provider.id')} *</Label>
              <Input
                value={draftId}
                onChange={event => setDraftId(event.target.value)}
                disabled={isEditing}
                placeholder="my-provider"
              />
              {idError && (
                <p className="text-xs text-destructive">
                  {t(`minimax.provider.idError.${idError}`)}
                </p>
              )}
            </div>
            <div className="space-y-2">
              <Label>{t('minimax.provider.name')}</Label>
              <Input
                value={name}
                onChange={event => setName(event.target.value)}
                placeholder="My provider"
              />
            </div>
          </div>

          <div className="grid grid-cols-3 gap-3">
            <div className="space-y-2">
              <Label>{t('minimax.provider.kind')}</Label>
              <Input
                value={kind}
                onChange={event => setKind(event.target.value)}
                placeholder="custom"
              />
            </div>
            <div className="space-y-2">
              <Label>{t('minimax.provider.api')} *</Label>
              <Select value={api} onValueChange={setApi}>
                <SelectTrigger>
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  {MINIMAX_API_FORMATS.map(format => (
                    <SelectItem key={format} value={format}>
                      {format}
                    </SelectItem>
                  ))}
                </SelectContent>
              </Select>
            </div>
            <div className="space-y-2">
              <Label>{t('minimax.provider.baseUrl')} *</Label>
              <Input
                value={baseUrl}
                onChange={event => setBaseUrl(event.target.value)}
                placeholder="https://api.example.com/v1"
              />
            </div>
          </div>

          <div className="grid grid-cols-2 gap-3">
            <div className="space-y-2">
              <Label>{t('minimax.provider.apiKey')}</Label>
              <SecretInput
                value={apiKey}
                onChange={event => setApiKey(event.target.value)}
                placeholder="sk-..."
              />
            </div>
            <div className="space-y-2">
              <div className="flex items-center gap-2">
                <Checkbox
                  id="minimax-provider-enabled"
                  checked={enabled}
                  onCheckedChange={checked => setEnabled(!!checked)}
                />
                <Label
                  htmlFor="minimax-provider-enabled"
                  className="cursor-pointer"
                >
                  {t('minimax.provider.enabled')}
                </Label>
              </div>
            </div>
          </div>

          <div className="space-y-2">
            <Label>{t('minimax.provider.headers')}</Label>
            <Textarea
              value={headersJson}
              onChange={event => setHeadersJson(event.target.value)}
              placeholder={'{\n  "X-Custom-Header": "value"\n}'}
              className="font-mono text-xs min-h-[70px]"
            />
            {parsedHeaders.error && (
              <p className="text-xs text-destructive">
                {t('minimax.provider.headersInvalid')}
              </p>
            )}
          </div>

          <div className="space-y-2">
            <div className="flex items-center justify-between">
              <Label>{t('minimax.provider.models')} *</Label>
              <Button
                type="button"
                variant="outline"
                size="sm"
                onClick={addModel}
              >
                <Plus className="h-4 w-4 mr-1" />
                {t('minimax.provider.addModel')}
              </Button>
            </div>
            {models.length === 0 && (
              <p className="text-sm text-muted-foreground">
                {t('minimax.provider.noModels')}
              </p>
            )}
            <div className="space-y-3">
              {models.map((model, index) => (
                <div key={index} className="border rounded-lg p-3 space-y-3">
                  <div className="flex items-center justify-between">
                    <Label className="text-sm font-medium">
                      {t('minimax.provider.model')} #{index + 1}
                    </Label>
                    <Button
                      type="button"
                      variant="ghost"
                      size="icon"
                      onClick={() => removeModel(index)}
                      aria-label={t('common.delete')}
                    >
                      <Trash2 className="h-4 w-4" />
                    </Button>
                  </div>

                  <div className="grid grid-cols-3 gap-2">
                    <div className="space-y-1">
                      <Label className="text-xs">
                        {t('minimax.provider.modelId')} *
                      </Label>
                      <Input
                        value={model.id}
                        onChange={event =>
                          updateModel(index, { id: event.target.value })
                        }
                        placeholder="gpt-5.2"
                        className="h-8"
                      />
                    </div>
                    <div className="space-y-1">
                      <Label className="text-xs">
                        {t('minimax.provider.modelName')}
                      </Label>
                      <Input
                        value={model.name}
                        onChange={event =>
                          updateModel(index, { name: event.target.value })
                        }
                        className="h-8"
                      />
                    </div>
                    <div className="space-y-1">
                      <Label className="text-xs">
                        {t('minimax.provider.contextLimit')}
                      </Label>
                      <Input
                        type="number"
                        value={model.contextLimit}
                        onChange={event =>
                          updateModel(index, {
                            contextLimit: event.target.value,
                          })
                        }
                        className="h-8"
                      />
                    </div>
                  </div>

                  <div className="grid grid-cols-3 gap-2">
                    <div className="space-y-1">
                      <Label className="text-xs">
                        {t('minimax.provider.outputLimit')}
                      </Label>
                      <Input
                        type="number"
                        value={model.outputLimit}
                        onChange={event =>
                          updateModel(index, {
                            outputLimit: event.target.value,
                          })
                        }
                        className="h-8"
                      />
                    </div>
                    <div className="space-y-1">
                      <Label className="text-xs">
                        {t('minimax.provider.inputModalities')}
                      </Label>
                      <Input
                        value={model.inputModalities}
                        onChange={event =>
                          updateModel(index, {
                            inputModalities: event.target.value,
                          })
                        }
                        placeholder="text, image"
                        className="h-8"
                      />
                    </div>
                    <div className="space-y-1">
                      <Label className="text-xs">
                        {t('minimax.provider.outputModalities')}
                      </Label>
                      <Input
                        value={model.outputModalities}
                        onChange={event =>
                          updateModel(index, {
                            outputModalities: event.target.value,
                          })
                        }
                        placeholder="text"
                        className="h-8"
                      />
                    </div>
                  </div>

                  <div className="flex flex-wrap items-center gap-4">
                    <div className="flex items-center gap-2">
                      <Checkbox
                        id={`minimax-model-enabled-${index}`}
                        checked={model.enabled}
                        onCheckedChange={checked =>
                          updateModel(index, { enabled: !!checked })
                        }
                      />
                      <Label
                        htmlFor={`minimax-model-enabled-${index}`}
                        className="text-xs cursor-pointer"
                      >
                        {t('minimax.provider.modelEnabled')}
                      </Label>
                    </div>
                    <div className="flex items-center gap-2">
                      <Checkbox
                        id={`minimax-model-reasoning-${index}`}
                        checked={model.reasoning}
                        onCheckedChange={checked =>
                          updateModel(index, { reasoning: !!checked })
                        }
                      />
                      <Label
                        htmlFor={`minimax-model-reasoning-${index}`}
                        className="text-xs cursor-pointer"
                      >
                        {t('minimax.provider.reasoning')}
                      </Label>
                    </div>
                    <div className="flex items-center gap-2">
                      <Checkbox
                        id={`minimax-model-toolcall-${index}`}
                        checked={model.toolCall}
                        onCheckedChange={checked =>
                          updateModel(index, { toolCall: !!checked })
                        }
                      />
                      <Label
                        htmlFor={`minimax-model-toolcall-${index}`}
                        className="text-xs cursor-pointer"
                      >
                        {t('minimax.provider.toolCall')}
                      </Label>
                    </div>
                  </div>

                  <div className="grid grid-cols-2 gap-2">
                    <div className="space-y-1">
                      <Label className="text-xs">
                        {t('minimax.provider.effortOptions')}
                      </Label>
                      <Input
                        value={model.effortOptions}
                        onChange={event =>
                          updateModel(index, {
                            effortOptions: event.target.value,
                          })
                        }
                        placeholder="low, medium, high"
                        className="h-8"
                      />
                    </div>
                    <div className="space-y-1">
                      <Label className="text-xs">
                        {t('minimax.provider.modelHeaders')}
                      </Label>
                      <Textarea
                        value={model.headersJson}
                        onChange={event =>
                          updateModel(index, {
                            headersJson: event.target.value,
                          })
                        }
                        className="font-mono text-xs min-h-[36px]"
                      />
                    </div>
                  </div>
                </div>
              ))}
            </div>
            {limitError && (
              <p className="text-xs text-destructive">
                {t('minimax.provider.limitInvalid')}
              </p>
            )}
          </div>

          {testResult && (
            <div
              className={
                'rounded-md border p-3 text-xs space-y-1 ' +
                (testResult.success
                  ? 'border-green-500/40 bg-green-500/5'
                  : 'border-destructive/40 bg-destructive/5')
              }
            >
              <div className="flex items-center gap-2 font-medium">
                {testResult.success ? (
                  <Wifi className="h-3.5 w-3.5 text-green-600" />
                ) : (
                  <WifiOff className="h-3.5 w-3.5 text-destructive" />
                )}
                {testResult.success
                  ? t('minimax.provider.testSuccess')
                  : t('minimax.provider.testFailed')}
              </div>
              <div className="font-mono break-all">
                {t('minimax.provider.testEndpoint')}: {testResult.endpoint}
              </div>
              <div className="font-mono">
                {t('minimax.provider.testHttpStatus')}:
                {testResult.httpStatus ?? '-'} ·{' '}
                {t('minimax.provider.testLatency')}:{testResult.latencyMs}ms
              </div>
              <div className="font-mono">
                {t('minimax.provider.testMatched')}:
                {testResult.matchedPrompt
                  ? t('minimax.provider.testMatchedYes')
                  : t('minimax.provider.testMatchedNo')}
              </div>
              <div className="font-mono">
                {t('minimax.provider.testTruncated')}:
                {testResult.outputTruncated
                  ? t('minimax.provider.testTruncatedYes')
                  : t('minimax.provider.testTruncatedNo')}
              </div>
              {testResult.error && (
                <div className="text-destructive break-all">
                  {testResult.error}
                </div>
              )}
            </div>
          )}
        </div>

        <DialogFooter className="gap-2">
          <Button
            variant="outline"
            onClick={() => void handleTest()}
            disabled={!canSave || isTesting}
          >
            {isTesting ? (
              <LoaderCircle className="h-4 w-4 mr-1 animate-spin" />
            ) : (
              <Wifi className="h-4 w-4 mr-1" />
            )}
            {t('minimax.provider.test')}
          </Button>
          <Button variant="outline" onClick={() => onOpenChange(false)}>
            {t('common.cancel')}
          </Button>
          <Button onClick={() => void handleSave()} disabled={!canSave}>
            {t('common.save')}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  )
}
