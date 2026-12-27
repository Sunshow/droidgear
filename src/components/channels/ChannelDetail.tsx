import { useState, useEffect } from 'react'
import { useTranslation } from 'react-i18next'
import { Pencil, Trash2, AlertCircle, Loader2 } from 'lucide-react'
import { Button } from '@/components/ui/button'
import { Badge } from '@/components/ui/badge'
import { Label } from '@/components/ui/label'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@/components/ui/select'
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
import {
  ResizableDialog,
  ResizableDialogContent,
  ResizableDialogHeader,
  ResizableDialogBody,
  ResizableDialogTitle,
  ResizableDialogFooter,
} from '@/components/ui/resizable-dialog'
import { KeyList } from './KeyList'
import { useChannelStore } from '@/store/channel-store'
import { useModelStore } from '@/store/model-store'
import {
  commands,
  type ApiChannel,
  type ChannelToken,
  type ChannelType,
  type ModelInfo,
  type Provider,
} from '@/lib/bindings'
import {
  inferProviderFromPlatformAndModel,
  getBaseUrlForSub2Api,
  isMultiProtocolPlatform,
  MULTI_PROTOCOL_PROVIDERS,
  DEFAULT_MULTI_PROTOCOL_PROVIDER,
} from '@/lib/sub2api-platform'
import {
  inferProviderForNewApi,
  getBaseUrlForNewApi,
} from '@/lib/newapi-platform'
import { providerI18nKeys } from '@/lib/platform-colors'
import { getDefaultMaxOutputTokens } from '@/lib/utils'
import { BatchModelSelector } from '@/components/models/BatchModelSelector'
import { isBatchValid, type BatchModelConfig } from '@/lib/batch-model-utils'

const channelTypeI18nKeys: Record<ChannelType, string> = {
  'new-api': 'channels.typeNewApi',
  'sub-2-api': 'channels.typeSub2Api',
  'cli-proxy-api': 'channels.typeCliProxyApi',
  ollama: 'channels.typeOllama',
  'lm-studio': 'channels.typeLmStudio',
  general: 'channels.typeGeneral',
  'deep-seek': 'channels.typeDeepSeek',
}

interface ChannelDetailProps {
  channel: ApiChannel
  onEdit: () => void
}

export function ChannelDetail({ channel, onEdit }: ChannelDetailProps) {
  const { t } = useTranslation()
  const deleteChannel = useChannelStore(state => state.deleteChannel)
  const saveChannels = useChannelStore(state => state.saveChannels)
  const error = useChannelStore(state => state.error)
  const setError = useChannelStore(state => state.setError)

  const addModel = useModelStore(state => state.addModel)
  const saveModels = useModelStore(state => state.saveModels)
  const loadModels = useModelStore(state => state.loadModels)
  const existingModels = useModelStore(state => state.models)

  const [deleteDialogOpen, setDeleteDialogOpen] = useState(false)
  const [modelDialogOpen, setModelDialogOpen] = useState(false)
  const [selectedKey, setSelectedKey] = useState<ChannelToken | null>(null)
  const [availableModels, setAvailableModels] = useState<ModelInfo[]>([])
  const [selectedModels, setSelectedModels] = useState<
    Map<string, BatchModelConfig>
  >(new Map())
  const [isFetchingModels, setIsFetchingModels] = useState(false)
  const [modelError, setModelError] = useState<string | null>(null)
  const [prefix, setPrefix] = useState('')
  const [suffix, setSuffix] = useState('')
  const [batchMaxTokens, setBatchMaxTokens] = useState('')
  const [batchNoImageSupport, setBatchNoImageSupport] = useState(false)
  // Protocol chosen by the user for platforms that support several protocols
  const [protocolProvider, setProtocolProvider] = useState<Provider>(
    DEFAULT_MULTI_PROTOCOL_PROVIDER
  )

  useEffect(() => {
    loadModels()
  }, [loadModels])

  const handleDelete = async () => {
    await deleteChannel(channel.id)
    await saveChannels()
    setDeleteDialogOpen(false)
  }

  const supportsMultiProtocol = isMultiProtocolPlatform(selectedKey?.platform)

  const inferProvider = (modelId: string): Provider => {
    // 支持多种协议的平台（如 sub2api 的 deepseek）使用用户选择的协议
    if (supportsMultiProtocol) return protocolProvider
    // CLI Proxy API, General, New API, Ollama, and DeepSeek use the same logic
    if (
      channel.type === 'new-api' ||
      channel.type === 'cli-proxy-api' ||
      channel.type === 'ollama' ||
      channel.type === 'lm-studio' ||
      channel.type === 'general' ||
      channel.type === 'deep-seek'
    ) {
      return inferProviderForNewApi(modelId)
    }
    return inferProviderFromPlatformAndModel(selectedKey?.platform, modelId)
  }

  const handleProtocolChange = (provider: Provider) => {
    setProtocolProvider(provider)
    // Apply to every already selected model; per-model overrides remain possible
    setSelectedModels(prev => {
      const next = new Map(prev)
      for (const [modelId, config] of next) {
        next.set(modelId, { ...config, provider })
      }
      return next
    })
  }

  const handleSelectKey = async (apiKey: ChannelToken) => {
    setSelectedKey(apiKey)
    setModelDialogOpen(true)
    setIsFetchingModels(true)
    setModelError(null)
    setSelectedModels(new Map())
    setPrefix('')
    setSuffix('')
    setBatchMaxTokens('')
    setBatchNoImageSupport(false)
    setProtocolProvider(DEFAULT_MULTI_PROTOCOL_PROVIDER)

    const result = await commands.fetchModelsByApiKey(
      channel.baseUrl,
      apiKey.key,
      channel.type === 'deep-seek' ? 'deepseek' : apiKey.platform
    )
    setIsFetchingModels(false)

    if (result.status === 'ok') {
      setAvailableModels(result.data)
    } else {
      setModelError(result.error)
    }
  }

  const handleToggleModel = (modelId: string) => {
    setSelectedModels(prev => {
      const next = new Map(prev)
      if (next.has(modelId)) {
        next.delete(modelId)
      } else {
        next.set(modelId, { alias: '', provider: inferProvider(modelId) })
      }
      return next
    })
  }

  const handleConfigChange = (
    modelId: string,
    config: Partial<BatchModelConfig>
  ) => {
    setSelectedModels(prev => {
      const next = new Map(prev)
      const current = next.get(modelId)
      if (current) {
        next.set(modelId, { ...current, ...config })
      }
      return next
    })
  }

  const handleSelectAll = () => {
    const newMap = new Map<string, BatchModelConfig>()
    const selectableModels = availableModels.filter(
      m =>
        !existingModels.some(
          em => em.model === m.id && em.apiKey === selectedKey?.key
        )
    )
    selectableModels.forEach(m => {
      newMap.set(m.id, { alias: '', provider: inferProvider(m.id) })
    })
    setSelectedModels(newMap)
  }

  const handleDeselectAll = () => {
    setSelectedModels(new Map())
  }

  const handleAddModels = async () => {
    if (!selectedKey || selectedModels.size === 0) return

    for (const [modelId, config] of selectedModels) {
      if (
        existingModels.some(
          m => m.model === modelId && m.apiKey === selectedKey.key
        )
      ) {
        continue
      }

      const baseUrl =
        channel.type === 'new-api' ||
        channel.type === 'cli-proxy-api' ||
        channel.type === 'ollama' ||
        channel.type === 'lm-studio' ||
        channel.type === 'general'
          ? getBaseUrlForNewApi(config.provider, channel.baseUrl)
          : channel.type === 'deep-seek'
            ? (() => {
                const trimmed = channel.baseUrl.replace(/\/+$/, '')
                if (config.provider === 'anthropic')
                  return `${trimmed}/anthropic`
                return trimmed
              })()
            : getBaseUrlForSub2Api(
                config.provider,
                channel.baseUrl,
                selectedKey?.platform
              )

      let displayName = modelId
      if (config.alias) {
        displayName = config.alias
      } else if (prefix || suffix) {
        displayName = `${prefix}${modelId}${suffix}`
      }

      // Determine max tokens
      let maxOutputTokens: number | undefined
      if (config.maxTokens !== undefined) {
        maxOutputTokens = config.maxTokens
      } else if (batchMaxTokens) {
        maxOutputTokens = parseInt(batchMaxTokens)
      } else {
        maxOutputTokens = getDefaultMaxOutputTokens(modelId)
      }

      // Determine no image support
      let noImageSupport: boolean | undefined
      if (config.noImageSupport !== undefined) {
        noImageSupport = config.noImageSupport
      } else if (batchNoImageSupport) {
        noImageSupport = true
      }

      addModel({
        model: modelId,
        baseUrl,
        apiKey: selectedKey.key,
        provider: config.provider,
        displayName,
        maxOutputTokens,
        noImageSupport: noImageSupport || false,
      })
    }

    await saveModels()
    setModelDialogOpen(false)
  }

  const batchValid = isBatchValid(selectedModels, prefix, suffix)

  return (
    <div className="flex flex-col h-full">
      {/* Header */}
      <div className="flex items-center justify-between p-4 border-b">
        <div>
          <div className="flex items-center gap-2">
            <h1 className="text-xl font-semibold">{channel.name}</h1>
            {!channel.enabled && (
              <Badge variant="secondary">{t('common.disabled')}</Badge>
            )}
          </div>
          <p className="text-sm text-muted-foreground mt-1">
            {t(channelTypeI18nKeys[channel.type])} - {channel.baseUrl}
          </p>
        </div>
        <div className="flex items-center gap-2">
          <Button variant="outline" size="sm" onClick={onEdit}>
            <Pencil className="h-4 w-4 mr-2" />
            {t('common.edit')}
          </Button>
          <Button
            variant="outline"
            size="sm"
            onClick={() => setDeleteDialogOpen(true)}
          >
            <Trash2 className="h-4 w-4 mr-2" />
            {t('common.delete')}
          </Button>
        </div>
      </div>

      {/* Error Alert */}
      {error && (
        <div className="mx-4 mt-4 p-3 bg-destructive/10 border border-destructive/20 rounded-md flex items-center gap-2">
          <AlertCircle className="h-4 w-4 text-destructive" />
          <span className="text-sm text-destructive">{error}</span>
          <Button
            variant="ghost"
            size="sm"
            className="ml-auto"
            onClick={() => setError(null)}
          >
            {t('common.dismiss')}
          </Button>
        </div>
      )}

      {/* Key List */}
      <div className="flex-1 overflow-auto p-4">
        <KeyList
          channelId={channel.id}
          channelType={channel.type}
          baseUrl={channel.baseUrl}
          onSelectKey={handleSelectKey}
        />
      </div>

      {/* Delete Confirmation */}
      <AlertDialog open={deleteDialogOpen} onOpenChange={setDeleteDialogOpen}>
        <AlertDialogContent>
          <AlertDialogHeader>
            <AlertDialogTitle>{t('channels.deleteChannel')}</AlertDialogTitle>
            <AlertDialogDescription>
              {t('channels.deleteConfirm', { name: channel.name })}
            </AlertDialogDescription>
          </AlertDialogHeader>
          <AlertDialogFooter>
            <AlertDialogCancel>{t('common.cancel')}</AlertDialogCancel>
            <AlertDialogAction onClick={handleDelete}>
              {t('common.delete')}
            </AlertDialogAction>
          </AlertDialogFooter>
        </AlertDialogContent>
      </AlertDialog>

      {/* Model Selection Dialog */}
      <ResizableDialog open={modelDialogOpen} onOpenChange={setModelDialogOpen}>
        <ResizableDialogContent
          defaultWidth={700}
          defaultHeight={680}
          minWidth={600}
          minHeight={500}
        >
          <ResizableDialogHeader>
            <ResizableDialogTitle>{t('models.addModels')}</ResizableDialogTitle>
          </ResizableDialogHeader>

          <ResizableDialogBody>
            {isFetchingModels ? (
              <div className="flex items-center justify-center py-8">
                <Loader2 className="h-6 w-6 animate-spin mr-2" />
                <span>{t('models.fetchingModels')}</span>
              </div>
            ) : modelError ? (
              <div className="py-4 text-center text-destructive">
                <p>{modelError}</p>
              </div>
            ) : availableModels.length === 0 ? (
              <div className="py-4 text-center text-muted-foreground">
                <p>{t('models.noModelsAvailable')}</p>
              </div>
            ) : (
              <div className="space-y-4">
                {/* Protocol Select — platforms supporting several protocols
                    (e.g. sub2api deepseek). Per-model override stays available. */}
                {supportsMultiProtocol && (
                  <div className="space-y-2">
                    <Label>{t('models.protocol')}</Label>
                    <Select
                      value={protocolProvider}
                      onValueChange={handleProtocolChange}
                    >
                      <SelectTrigger className="w-[240px]">
                        <SelectValue />
                      </SelectTrigger>
                      <SelectContent>
                        {MULTI_PROTOCOL_PROVIDERS.map(provider => (
                          <SelectItem key={provider} value={provider}>
                            {t(providerI18nKeys[provider])}
                          </SelectItem>
                        ))}
                      </SelectContent>
                    </Select>
                    <p className="text-sm text-muted-foreground">
                      {t('models.protocolHint')}
                    </p>
                  </div>
                )}

                <BatchModelSelector
                  models={availableModels}
                  apiKey={selectedKey?.key ?? ''}
                  existingModels={existingModels}
                  defaultProvider="anthropic"
                  inferProvider={inferProvider}
                  prefix={prefix}
                  suffix={suffix}
                  batchMaxTokens={batchMaxTokens}
                  batchNoImageSupport={batchNoImageSupport}
                  selectedModels={selectedModels}
                  onPrefixChange={setPrefix}
                  onSuffixChange={setSuffix}
                  onBatchMaxTokensChange={setBatchMaxTokens}
                  onBatchNoImageSupportChange={setBatchNoImageSupport}
                  onToggleModel={handleToggleModel}
                  onConfigChange={handleConfigChange}
                  onSelectAll={handleSelectAll}
                  onDeselectAll={handleDeselectAll}
                />
              </div>
            )}
          </ResizableDialogBody>

          <ResizableDialogFooter>
            <Button variant="outline" onClick={() => setModelDialogOpen(false)}>
              {t('common.cancel')}
            </Button>
            <Button
              onClick={handleAddModels}
              disabled={!batchValid || isFetchingModels}
            >
              {selectedModels.size === 1
                ? t('models.addCount', { count: selectedModels.size })
                : t('models.addCountPlural', { count: selectedModels.size })}
            </Button>
          </ResizableDialogFooter>
        </ResizableDialogContent>
      </ResizableDialog>
    </div>
  )
}
