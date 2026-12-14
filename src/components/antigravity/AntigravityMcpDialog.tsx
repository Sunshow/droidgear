import { useState } from 'react'
import { useTranslation } from 'react-i18next'
import { Plus, Trash2 } from 'lucide-react'
import { Button } from '@/components/ui/button'
import { Input } from '@/components/ui/input'
import { Label } from '@/components/ui/label'
import { Switch } from '@/components/ui/switch'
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
  AntigravityMcpServer,
  AntigravityMcpTransport,
} from '@/lib/bindings'

interface KeyValuePair {
  key: string
  value: string
}

interface AntigravityMcpDialogProps {
  open: boolean
  onOpenChange: (open: boolean) => void
  server?: AntigravityMcpServer
  onSave: (server: AntigravityMcpServer) => Promise<boolean>
}

function mapToPairs(
  map?: Partial<Record<string, string>> | null
): KeyValuePair[] {
  if (!map) return []
  return Object.entries(map)
    .filter((entry): entry is [string, string] => typeof entry[1] === 'string')
    .map(([key, value]) => ({ key, value }))
}

function pairsToMap(pairs: KeyValuePair[]): Record<string, string> | undefined {
  const entries = pairs
    .map(p => [p.key.trim(), p.value] as const)
    .filter(([k]) => k.length > 0)
  if (entries.length === 0) return undefined
  return Object.fromEntries(entries)
}

export function AntigravityMcpDialog({
  open,
  onOpenChange,
  server,
  onSave,
}: AntigravityMcpDialogProps) {
  const { t } = useTranslation()
  const isEditing = Boolean(server)

  const [name, setName] = useState(server?.name ?? '')
  const [transport, setTransport] = useState<AntigravityMcpTransport>(
    server?.config.transport ?? 'stdio'
  )
  const [disabled, setDisabled] = useState(server?.config.disabled ?? false)
  const [command, setCommand] = useState(server?.config.command ?? '')
  const [argsText, setArgsText] = useState(
    (server?.config.args ?? []).join('\n')
  )
  const [cwd, setCwd] = useState(server?.config.cwd ?? '')
  const [envPairs, setEnvPairs] = useState<KeyValuePair[]>(() =>
    mapToPairs(server?.config.env)
  )
  const [url, setUrl] = useState(server?.config.url ?? '')
  const [headerPairs, setHeaderPairs] = useState<KeyValuePair[]>(() =>
    mapToPairs(server?.config.headers)
  )
  const [timeoutText, setTimeoutText] = useState(
    server?.config.timeoutSeconds !== undefined &&
      server?.config.timeoutSeconds !== null
      ? String(server.config.timeoutSeconds)
      : ''
  )
  const [validationError, setValidationError] = useState<string | null>(null)
  const [isSubmitting, setIsSubmitting] = useState(false)

  // Sync form state when dialog opens with a different server
  const [lastSyncKey, setLastSyncKey] = useState<string>(
    `${open}:${server?.name ?? ''}`
  )
  const syncKey = `${open}:${server?.name ?? ''}`
  if (syncKey !== lastSyncKey) {
    setLastSyncKey(syncKey)
    if (open) {
      setName(server?.name ?? '')
      setTransport(server?.config.transport ?? 'stdio')
      setDisabled(server?.config.disabled ?? false)
      setCommand(server?.config.command ?? '')
      setArgsText((server?.config.args ?? []).join('\n'))
      setCwd(server?.config.cwd ?? '')
      setEnvPairs(mapToPairs(server?.config.env))
      setUrl(server?.config.url ?? '')
      setHeaderPairs(mapToPairs(server?.config.headers))
      setTimeoutText(
        server?.config.timeoutSeconds !== undefined &&
          server?.config.timeoutSeconds !== null
          ? String(server.config.timeoutSeconds)
          : ''
      )
      setValidationError(null)
    }
  }

  const handleSubmit = async () => {
    const trimmedName = name.trim()
    if (!trimmedName) {
      setValidationError(t('antigravity.mcp.errors.nameRequired'))
      return
    }
    if (transport === 'stdio' && !command.trim()) {
      setValidationError(t('antigravity.mcp.errors.commandRequired'))
      return
    }
    if (transport === 'http') {
      const trimmedUrl = url.trim()
      if (
        !trimmedUrl ||
        (!trimmedUrl.startsWith('http://') &&
          !trimmedUrl.startsWith('https://'))
      ) {
        setValidationError(t('antigravity.mcp.errors.urlRequired'))
        return
      }
    }

    let timeoutSeconds: number | undefined
    if (timeoutText.trim()) {
      const parsed = Number.parseInt(timeoutText.trim(), 10)
      if (Number.isNaN(parsed)) {
        setValidationError(t('antigravity.mcp.errors.invalidTimeout'))
        return
      }
      timeoutSeconds = parsed
    }

    const args = argsText
      .split('\n')
      .map(line => line.trim())
      .filter(Boolean)

    const payload: AntigravityMcpServer = {
      name: trimmedName,
      config: {
        transport,
        disabled,
        command: transport === 'stdio' ? command.trim() : undefined,
        args: transport === 'stdio' && args.length > 0 ? args : undefined,
        env: transport === 'stdio' ? pairsToMap(envPairs) : undefined,
        cwd: transport === 'stdio' && cwd.trim() ? cwd.trim() : undefined,
        url: transport === 'http' ? url.trim() : undefined,
        headers: transport === 'http' ? pairsToMap(headerPairs) : undefined,
        timeoutSeconds,
      },
    }

    setValidationError(null)
    setIsSubmitting(true)
    const ok = await onSave(payload)
    setIsSubmitting(false)
    if (ok) {
      onOpenChange(false)
    }
  }

  const updatePair = (
    list: KeyValuePair[],
    setter: (next: KeyValuePair[]) => void,
    index: number,
    field: 'key' | 'value',
    value: string
  ) => {
    setter(
      list.map((item, idx) =>
        idx === index ? { ...item, [field]: value } : item
      )
    )
  }

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent
        className="max-w-lg max-h-[85vh] overflow-y-auto"
        onCloseAutoFocus={e => e.preventDefault()}
      >
        <DialogHeader>
          <DialogTitle>
            {isEditing
              ? t('antigravity.mcp.dialog.editTitle')
              : t('antigravity.mcp.dialog.addTitle')}
          </DialogTitle>
          <DialogDescription>
            {t('antigravity.mcp.dialog.description')}
          </DialogDescription>
        </DialogHeader>

        <div className="space-y-4 py-2">
          <div className="grid grid-cols-2 gap-3">
            <div className="space-y-1.5">
              <Label htmlFor="agy-mcp-name">{t('antigravity.mcp.name')}</Label>
              <Input
                id="agy-mcp-name"
                value={name}
                onChange={e => setName(e.target.value)}
                disabled={isEditing}
                placeholder="github"
              />
            </div>
            <div className="space-y-1.5">
              <Label>{t('antigravity.mcp.transport')}</Label>
              <Select
                value={transport}
                onValueChange={v => setTransport(v as AntigravityMcpTransport)}
              >
                <SelectTrigger>
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value="stdio">
                    {t('antigravity.mcp.stdio')}
                  </SelectItem>
                  <SelectItem value="http">
                    {t('antigravity.mcp.http')}
                  </SelectItem>
                </SelectContent>
              </Select>
            </div>
          </div>

          {transport === 'stdio' ? (
            <>
              <div className="space-y-1.5">
                <Label htmlFor="agy-mcp-cmd">
                  {t('antigravity.mcp.command')}
                </Label>
                <Input
                  id="agy-mcp-cmd"
                  value={command}
                  onChange={e => setCommand(e.target.value)}
                  placeholder="npx"
                />
              </div>
              <div className="space-y-1.5">
                <Label htmlFor="agy-mcp-args">
                  {t('antigravity.mcp.args')}
                </Label>
                <textarea
                  id="agy-mcp-args"
                  className="flex min-h-[72px] w-full rounded-md border border-input bg-background px-3 py-2 text-sm font-mono ring-offset-background placeholder:text-muted-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring"
                  value={argsText}
                  onChange={e => setArgsText(e.target.value)}
                  placeholder={'-y\n@modelcontextprotocol/server-filesystem'}
                />
              </div>
              <div className="space-y-1.5">
                <Label htmlFor="agy-mcp-cwd">{t('antigravity.mcp.cwd')}</Label>
                <Input
                  id="agy-mcp-cwd"
                  value={cwd}
                  onChange={e => setCwd(e.target.value)}
                  placeholder="/path/to/workdir"
                />
              </div>
              <div className="space-y-2">
                <div className="flex items-center justify-between">
                  <Label>{t('antigravity.mcp.env')}</Label>
                  <Button
                    type="button"
                    variant="outline"
                    size="sm"
                    onClick={() =>
                      setEnvPairs([...envPairs, { key: '', value: '' }])
                    }
                  >
                    <Plus className="h-3.5 w-3.5 mr-1" />
                    {t('common.add')}
                  </Button>
                </div>
                {envPairs.map((pair, idx) => (
                  <div key={idx} className="flex items-center gap-2">
                    <Input
                      value={pair.key}
                      onChange={e =>
                        updatePair(
                          envPairs,
                          setEnvPairs,
                          idx,
                          'key',
                          e.target.value
                        )
                      }
                      placeholder="KEY"
                      className="font-mono text-xs"
                    />
                    <Input
                      value={pair.value}
                      onChange={e =>
                        updatePair(
                          envPairs,
                          setEnvPairs,
                          idx,
                          'value',
                          e.target.value
                        )
                      }
                      placeholder="value"
                      className="font-mono text-xs"
                    />
                    <Button
                      type="button"
                      variant="ghost"
                      size="icon-sm"
                      onClick={() =>
                        setEnvPairs(envPairs.filter((_, i) => i !== idx))
                      }
                    >
                      <Trash2 className="h-3.5 w-3.5" />
                    </Button>
                  </div>
                ))}
              </div>
            </>
          ) : (
            <>
              <div className="space-y-1.5">
                <Label htmlFor="agy-mcp-url">{t('antigravity.mcp.url')}</Label>
                <Input
                  id="agy-mcp-url"
                  value={url}
                  onChange={e => setUrl(e.target.value)}
                  placeholder="https://api.example.com/mcp"
                />
              </div>
              <div className="space-y-2">
                <div className="flex items-center justify-between">
                  <Label>{t('antigravity.mcp.headers')}</Label>
                  <Button
                    type="button"
                    variant="outline"
                    size="sm"
                    onClick={() =>
                      setHeaderPairs([...headerPairs, { key: '', value: '' }])
                    }
                  >
                    <Plus className="h-3.5 w-3.5 mr-1" />
                    {t('common.add')}
                  </Button>
                </div>
                {headerPairs.map((pair, idx) => (
                  <div key={idx} className="flex items-center gap-2">
                    <Input
                      value={pair.key}
                      onChange={e =>
                        updatePair(
                          headerPairs,
                          setHeaderPairs,
                          idx,
                          'key',
                          e.target.value
                        )
                      }
                      placeholder="Authorization"
                      className="font-mono text-xs"
                    />
                    <Input
                      value={pair.value}
                      onChange={e =>
                        updatePair(
                          headerPairs,
                          setHeaderPairs,
                          idx,
                          'value',
                          e.target.value
                        )
                      }
                      placeholder="Bearer ..."
                      className="font-mono text-xs"
                    />
                    <Button
                      type="button"
                      variant="ghost"
                      size="icon-sm"
                      onClick={() =>
                        setHeaderPairs(headerPairs.filter((_, i) => i !== idx))
                      }
                    >
                      <Trash2 className="h-3.5 w-3.5" />
                    </Button>
                  </div>
                ))}
              </div>
            </>
          )}

          <div className="grid grid-cols-2 gap-3 items-end">
            <div className="space-y-1.5">
              <Label htmlFor="agy-mcp-timeout">
                {t('antigravity.mcp.timeoutSeconds')}
              </Label>
              <Input
                id="agy-mcp-timeout"
                value={timeoutText}
                onChange={e => setTimeoutText(e.target.value)}
                placeholder="180 / -1"
              />
            </div>
            <div className="flex items-center justify-between rounded-md border px-3 py-2">
              <Label htmlFor="agy-mcp-disabled" className="text-sm">
                {t('antigravity.mcp.disabled')}
              </Label>
              <Switch
                id="agy-mcp-disabled"
                checked={disabled}
                onCheckedChange={setDisabled}
              />
            </div>
          </div>

          {validationError && (
            <p className="text-xs text-destructive">{validationError}</p>
          )}
        </div>

        <DialogFooter>
          <Button variant="outline" onClick={() => onOpenChange(false)}>
            {t('common.cancel')}
          </Button>
          <Button onClick={() => void handleSubmit()} disabled={isSubmitting}>
            {t('common.save')}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  )
}
