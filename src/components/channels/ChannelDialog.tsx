import { useState, useEffect, useRef } from 'react'
import type { FocusEvent } from 'react'
import { useTranslation } from 'react-i18next'
import { Loader2, ScanSearch } from 'lucide-react'
import {
  ResizableDialog,
  ResizableDialogContent,
  ResizableDialogHeader,
  ResizableDialogBody,
  ResizableDialogTitle,
  ResizableDialogFooter,
} from '@/components/ui/resizable-dialog'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { SecretInput } from '@/components/ui/secret-input'
import { Label } from '@/components/ui/label'
import { Switch } from '@/components/ui/switch'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@/components/ui/select'
import { commands, type ApiChannel, type ChannelType } from '@/lib/bindings'
import { isApiKeyAuthChannel } from '@/lib/channel-utils'

interface ChannelDialogProps {
  open: boolean
  onOpenChange: (open: boolean) => void
  channel?: ApiChannel
  onSave: (channel: ApiChannel, username: string, password: string) => void
}

const defaultBaseUrls: Record<ChannelType, string> = {
  'new-api': 'https://api.newapi.ai',
  'sub-2-api': '',
  'cli-proxy-api': '',
  ollama: 'http://localhost:11434',
  'lm-studio': 'http://localhost:1234',
  general: '',
  'deep-seek': 'https://api.deepseek.com',
}

interface ChannelFormProps {
  channel?: ApiChannel
  onSave: (channel: ApiChannel, username: string, password: string) => void
  onCancel: () => void
}

function ChannelForm({ channel, onSave, onCancel }: ChannelFormProps) {
  const { t } = useTranslation()
  const [name, setName] = useState(channel?.name ?? '')
  const [channelType, setChannelType] = useState<ChannelType>(
    channel?.type ?? 'general'
  )
  const [baseUrl, setBaseUrl] = useState(
    channel?.baseUrl ?? defaultBaseUrls['general']
  )
  const [username, setUsername] = useState('')
  const [password, setPassword] = useState('')
  const [apiKey, setApiKey] = useState('')
  const [enabled, setEnabled] = useState(channel?.enabled ?? true)
  const [isLoadingCredentials, setIsLoadingCredentials] = useState(!!channel)
  const [isDetecting, setIsDetecting] = useState(false)
  const detectRequestIdRef = useRef(0)
  const [detectMessage, setDetectMessage] = useState<{
    type: 'success' | 'error'
    text: string
  } | null>(null)

  const isApiKeyAuth = isApiKeyAuthChannel(channelType)
  const hasApiVersionSuffix =
    channelType === 'lm-studio'
      ? /\/v1beta\/?$/.test(baseUrl.trim())
      : /\/(v1beta|v1)\/?$/.test(baseUrl.trim())

  // Load credentials from storage for existing channels
  useEffect(() => {
    let cancelled = false
    if (channel) {
      if (isApiKeyAuthChannel(channel.type)) {
        commands.getChannelApiKey(channel.id).then(result => {
          if (cancelled) return
          if (result.status === 'ok' && result.data) {
            setApiKey(result.data)
          }
          setIsLoadingCredentials(false)
        })
      } else {
        commands.getChannelCredentials(channel.id).then(result => {
          if (cancelled) return
          if (result.status === 'ok' && result.data) {
            setUsername(result.data[0])
            setPassword(result.data[1])
          }
          setIsLoadingCredentials(false)
        })
      }
    }
    return () => {
      cancelled = true
    }
  }, [channel])

  const handleTypeChange = (value: ChannelType) => {
    setChannelType(value)
    setDetectMessage(null)
    if (!channel) {
      // Only set default URL if current URL is empty or matches another type's default
      const isDefaultUrl = Object.values(defaultBaseUrls).includes(baseUrl)
      if (!baseUrl || isDefaultUrl) {
        setBaseUrl(defaultBaseUrls[value])
      }
    }
  }

  const runDetection = async (showErrorOnFail: boolean) => {
    const trimmedUrl = baseUrl.trim()
    if (!trimmedUrl || isDetecting) return

    const requestId = ++detectRequestIdRef.current
    setIsDetecting(true)
    setDetectMessage(null)

    const result = await commands.detectChannelType(
      trimmedUrl,
      apiKey.trim() || null
    )
    if (requestId !== detectRequestIdRef.current) return

    if (result.status === 'ok') {
      setChannelType(result.data)
      let typeName: string
      switch (result.data) {
        case 'new-api':
          typeName = t('channels.typeNewApi')
          break
        case 'sub-2-api':
          typeName = t('channels.typeSub2Api')
          break
        case 'cli-proxy-api':
          typeName = t('channels.typeCliProxyApi')
          break
        case 'ollama':
          typeName = t('channels.typeOllama')
          break
        case 'lm-studio':
          typeName = t('channels.typeLmStudio')
          break
        case 'deep-seek':
          typeName = t('channels.typeDeepSeek')
          break
        case 'general':
          typeName = t('channels.typeGeneral')
          break
      }
      setDetectMessage({
        type: 'success',
        text: t('channels.detectSuccess', { type: typeName }),
      })
    } else if (showErrorOnFail) {
      setDetectMessage({
        type: 'error',
        text: t('channels.detectFailed'),
      })
    }

    setIsDetecting(false)
  }

  const handleDetectType = () => runDetection(true)

  const handleBaseUrlBlur = (e: FocusEvent<HTMLInputElement>) => {
    const trimmedUrl = baseUrl.trim()
    const nextTarget = e.relatedTarget
    // Moving focus straight onto the manual detect button will run detection
    // on click; skipping blur detection here avoids duplicate concurrent probes.
    if (
      nextTarget instanceof HTMLElement &&
      nextTarget.dataset.detectTrigger === 'true'
    ) {
      return
    }
    // Only auto-detect when:
    // 1. URL is non-empty and looks like a valid URL
    // 2. Not currently detecting
    // 3. For edit mode, URL must differ from original
    if (
      !trimmedUrl ||
      !/^https?:\/\//.test(trimmedUrl) ||
      isDetecting ||
      (channel && trimmedUrl === channel.baseUrl)
    ) {
      return
    }

    runDetection(false)
  }

  const handleSave = () => {
    if (!name || !baseUrl) return

    const newChannel: ApiChannel = {
      id: channel?.id ?? crypto.randomUUID(),
      name: name.trim(),
      type: channelType,
      baseUrl: baseUrl.trim(),
      enabled,
      createdAt: channel?.createdAt ?? Date.now(),
    }

    // For CLI Proxy API and General, pass empty username and apiKey as password
    if (isApiKeyAuth) {
      onSave(newChannel, '', apiKey.trim())
    } else {
      onSave(newChannel, username.trim(), password.trim())
    }
  }

  const isValid = isApiKeyAuth
    ? name.trim() && baseUrl.trim() && apiKey.trim()
    : name.trim() && baseUrl.trim() && username.trim() && password.trim()

  return (
    <>
      <ResizableDialogBody>
        <div className="grid gap-4">
          <div className="grid gap-2">
            <Label htmlFor="name">{t('common.name')}</Label>
            <Input
              id="name"
              value={name}
              onChange={e => setName(e.target.value)}
              placeholder="My API Channel"
            />
          </div>

          <div className="grid gap-2">
            <Label htmlFor="type">{t('channels.type')}</Label>
            <Select value={channelType} onValueChange={handleTypeChange}>
              <SelectTrigger>
                <SelectValue />
              </SelectTrigger>
              <SelectContent>
                <SelectItem value="new-api">
                  {t('channels.typeNewApi')}
                </SelectItem>
                <SelectItem value="sub-2-api">
                  {t('channels.typeSub2Api')}
                </SelectItem>
                <SelectItem value="cli-proxy-api">
                  {t('channels.typeCliProxyApi')}
                </SelectItem>
                <SelectItem value="ollama">
                  {t('channels.typeOllama')}
                </SelectItem>
                <SelectItem value="lm-studio">
                  {t('channels.typeLmStudio')}
                </SelectItem>
                <SelectItem value="deep-seek">
                  {t('channels.typeDeepSeek')}
                </SelectItem>
                <SelectItem value="general">
                  {t('channels.typeGeneral')}
                </SelectItem>
              </SelectContent>
            </Select>
          </div>

          <div className="grid gap-2">
            <Label htmlFor="baseUrl">{t('channels.apiUrl')}</Label>
            <div className="flex gap-2">
              <Input
                id="baseUrl"
                value={baseUrl}
                onChange={e => {
                  setBaseUrl(e.target.value)
                  setDetectMessage(null)
                }}
                onBlur={handleBaseUrlBlur}
                placeholder="https://api.example.com"
                className="flex-1"
              />
              <Button
                type="button"
                variant="outline"
                size="icon"
                data-detect-trigger="true"
                onClick={handleDetectType}
                disabled={!baseUrl.trim() || isDetecting}
                title={t('channels.detectType')}
              >
                {isDetecting ? (
                  <Loader2 className="h-4 w-4 animate-spin" />
                ) : (
                  <ScanSearch className="h-4 w-4" />
                )}
              </Button>
            </div>
            {hasApiVersionSuffix && (
              <p className="text-xs text-amber-600">
                {t('channels.apiUrlVersionSuffixWarning')}
              </p>
            )}
            {detectMessage && (
              <p
                className={`text-xs ${detectMessage.type === 'success' ? 'text-green-600' : 'text-destructive'}`}
              >
                {detectMessage.text}
              </p>
            )}
          </div>

          {isApiKeyAuth ? (
            <div className="grid gap-2">
              <Label htmlFor="apiKey">{t('channels.apiKey')}</Label>
              <SecretInput
                id="apiKey"
                value={apiKey}
                onChange={e => setApiKey(e.target.value)}
                placeholder={
                  isLoadingCredentials
                    ? t('common.loading')
                    : t('channels.enterApiKey')
                }
                disabled={isLoadingCredentials}
              />
              <p className="text-xs text-muted-foreground">
                {t('channels.apiKeyHint')}
              </p>
            </div>
          ) : (
            <>
              <div className="grid gap-2">
                <Label htmlFor="username">{t('channels.username')}</Label>
                <Input
                  id="username"
                  value={username}
                  onChange={e => setUsername(e.target.value)}
                  placeholder={
                    isLoadingCredentials
                      ? t('common.loading')
                      : t('channels.enterUsername')
                  }
                  disabled={isLoadingCredentials}
                />
              </div>

              <div className="grid gap-2">
                <Label htmlFor="password">{t('channels.password')}</Label>
                <SecretInput
                  id="password"
                  value={password}
                  onChange={e => setPassword(e.target.value)}
                  placeholder={
                    isLoadingCredentials
                      ? t('common.loading')
                      : t('channels.enterPassword')
                  }
                  disabled={isLoadingCredentials}
                />
                <p className="text-xs text-muted-foreground">
                  {t('channels.credentialsHint')}
                </p>
              </div>
            </>
          )}

          <div className="flex items-center justify-between">
            <Label htmlFor="enabled">{t('common.enabled')}</Label>
            <Switch
              id="enabled"
              checked={enabled}
              onCheckedChange={setEnabled}
            />
          </div>
        </div>
      </ResizableDialogBody>

      <ResizableDialogFooter>
        <Button variant="outline" onClick={onCancel}>
          {t('common.cancel')}
        </Button>
        <Button
          onClick={handleSave}
          disabled={!isValid || isLoadingCredentials}
        >
          {channel ? t('common.save') : t('common.add')}
        </Button>
      </ResizableDialogFooter>
    </>
  )
}

export function ChannelDialog({
  open,
  onOpenChange,
  channel,
  onSave,
}: ChannelDialogProps) {
  const { t } = useTranslation()
  const formKey = channel ? `edit-${channel.id}` : 'new'

  const handleSave = (
    newChannel: ApiChannel,
    username: string,
    password: string
  ) => {
    onSave(newChannel, username, password)
    onOpenChange(false)
  }

  return (
    <ResizableDialog open={open} onOpenChange={onOpenChange}>
      <ResizableDialogContent
        defaultWidth={600}
        defaultHeight={550}
        minWidth={500}
        minHeight={400}
      >
        <ResizableDialogHeader>
          <ResizableDialogTitle>
            {channel ? t('channels.editChannel') : t('channels.addChannel')}
          </ResizableDialogTitle>
          <p className="text-sm text-muted-foreground">
            {t('channels.privacyNotice')}
          </p>
        </ResizableDialogHeader>
        {open && (
          <ChannelForm
            key={formKey}
            channel={channel}
            onSave={handleSave}
            onCancel={() => onOpenChange(false)}
          />
        )}
      </ResizableDialogContent>
    </ResizableDialog>
  )
}
