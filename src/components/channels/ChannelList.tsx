import { useEffect, useState } from 'react'
import { useTranslation } from 'react-i18next'
import { Plus, Server, Download, Upload, FileOutput } from 'lucide-react'
import { save, open } from '@tauri-apps/plugin-dialog'
import { writeTextFile, readTextFile } from '@tauri-apps/plugin-fs'
import { toast } from 'sonner'
import { ActionButton } from '@/components/ui/action-button'
import { ScrollArea } from '@/components/ui/scroll-area'
import { cn } from '@/lib/utils'
import { useChannelStore } from '@/store/channel-store'
import { useUIStore } from '@/store/ui-store'
import { commands, type ApiChannel, type ChannelType } from '@/lib/bindings'
import { trimToNull } from '@/lib/utils'
import { isApiKeyAuthChannel } from '@/lib/channel-utils'
import { ChannelExportDialog } from './ChannelExportDialog'
import {
  ChannelImportDialog,
  type ChannelExportEntry,
  type ChannelMergeStrategy,
} from './ChannelImportDialog'

interface ChannelExportData {
  version: number
  exportedAt: string
  channels: ChannelExportEntry[]
}

const validChannelTypes: ChannelType[] = [
  'new-api',
  'sub-2-api',
  'cli-proxy-api',
  'ollama',
  'lm-studio',
  'general',
]

interface ChannelListProps {
  onAddChannel: () => void
}

function ChannelItem({
  channel,
  isSelected,
  onClick,
}: {
  channel: ApiChannel
  isSelected: boolean
  onClick: () => void
}) {
  const { t } = useTranslation()
  return (
    <ActionButton
      variant="ghost"
      onClick={onClick}
      className={cn(
        'w-full flex items-center gap-2 px-3 py-2 text-sm rounded-md transition-colors text-start justify-start h-auto',
        isSelected
          ? 'bg-accent text-accent-foreground'
          : 'hover:bg-accent/50 text-muted-foreground hover:text-foreground'
      )}
    >
      <Server className="h-4 w-4 shrink-0" />
      <span className="truncate">{channel.name}</span>
      {!channel.enabled && (
        <span className="ml-auto text-xs text-muted-foreground">
          ({t('common.disabled')})
        </span>
      )}
    </ActionButton>
  )
}

export function ChannelList({ onAddChannel }: ChannelListProps) {
  const { t } = useTranslation()
  const channels = useChannelStore(state => state.channels)
  const selectedChannelId = useChannelStore(state => state.selectedChannelId)
  const isLoading = useChannelStore(state => state.isLoading)
  const error = useChannelStore(state => state.error)
  const loadChannels = useChannelStore(state => state.loadChannels)
  const addChannel = useChannelStore(state => state.addChannel)
  const updateChannel = useChannelStore(state => state.updateChannel)
  const saveChannels = useChannelStore(state => state.saveChannels)
  const selectChannel = useChannelStore(state => state.selectChannel)
  const setError = useChannelStore(state => state.setError)

  const [exportDialogOpen, setExportDialogOpen] = useState(false)
  const [importDialogOpen, setImportDialogOpen] = useState(false)
  const [importChannels, setImportChannels] = useState<ChannelExportEntry[]>([])

  useEffect(() => {
    loadChannels()
  }, [loadChannels])

  const handleExport = async (includeCredentials: boolean) => {
    if (channels.length === 0) return

    try {
      const filePath = await save({
        filters: [{ name: 'JSON', extensions: ['json'] }],
        defaultPath: 'channels-export.json',
      })
      if (!filePath) return

      const entries: ChannelExportEntry[] = []
      for (const ch of channels) {
        const entry: ChannelExportEntry = {
          id: ch.id,
          name: ch.name,
          type: ch.type,
          baseUrl: ch.baseUrl,
          enabled: ch.enabled,
          createdAt: ch.createdAt,
        }

        if (includeCredentials) {
          const isApiKeyAuth = isApiKeyAuthChannel(ch.type)

          if (isApiKeyAuth) {
            const result = await commands.getChannelApiKey(ch.id)
            if (result.status === 'ok' && result.data) {
              entry.apiKey = result.data
            }
          } else {
            const result = await commands.getChannelCredentials(ch.id)
            if (result.status === 'ok' && result.data) {
              entry.credentials = {
                username: result.data[0],
                password: result.data[1],
              }
            }
          }
        }

        entries.push(entry)
      }

      const exportData: ChannelExportData = {
        version: 1,
        exportedAt: new Date().toISOString(),
        channels: entries,
      }

      await writeTextFile(filePath, JSON.stringify(exportData, null, 2))
      toast.success(t('channels.export.success'))
    } catch (e) {
      setError(String(e))
    }
  }

  const handleImport = async () => {
    try {
      const filePath = await open({
        filters: [{ name: 'JSON', extensions: ['json'] }],
        multiple: false,
      })
      if (!filePath) return

      const content = await readTextFile(filePath)
      const data = JSON.parse(content) as ChannelExportData

      if (!data.channels || !Array.isArray(data.channels)) {
        setError(t('channels.import.invalidFormat'))
        return
      }

      const validEntries = data.channels.filter(
        ch =>
          typeof ch.name === 'string' &&
          typeof ch.baseUrl === 'string' &&
          typeof ch.type === 'string' &&
          validChannelTypes.includes(ch.type as ChannelType)
      )

      if (validEntries.length === 0) {
        setError(t('channels.import.noValidChannels'))
        return
      }

      setImportChannels(validEntries)
      setImportDialogOpen(true)
    } catch (e) {
      setError(String(e))
    }
  }

  const handleImportConfirm = async (
    selectedEntries: ChannelExportEntry[],
    strategy: ChannelMergeStrategy
  ) => {
    const findDuplicateId = (entry: ChannelExportEntry) =>
      channels.find(
        existing =>
          existing.name === entry.name &&
          existing.baseUrl === entry.baseUrl &&
          existing.type === entry.type
      )?.id

    for (const entry of selectedEntries) {
      // Normalize imported values: strip surrounding whitespace so imported
      // channels/credentials match what the dialog forms would produce.
      const normalized: ChannelExportEntry = {
        ...entry,
        name: entry.name.trim(),
        baseUrl: entry.baseUrl.trim(),
        credentials: entry.credentials
          ? {
              username: entry.credentials.username.trim(),
              password: entry.credentials.password.trim(),
            }
          : undefined,
        apiKey: trimToNull(entry.apiKey) ?? undefined,
      }
      const dupId = findDuplicateId(normalized)

      if (!dupId) {
        const newChannel: ApiChannel = {
          id: crypto.randomUUID(),
          name: normalized.name,
          type: normalized.type as ChannelType,
          baseUrl: normalized.baseUrl,
          enabled: normalized.enabled,
          createdAt: normalized.createdAt ?? Date.now(),
        }
        addChannel(newChannel)
        await saveCredentialsForEntry(newChannel.id, normalized)
      } else {
        switch (strategy) {
          case 'skip':
            break
          case 'replace':
            updateChannel(dupId, {
              name: normalized.name,
              type: normalized.type as ChannelType,
              baseUrl: normalized.baseUrl,
              enabled: normalized.enabled,
            })
            await saveCredentialsForEntry(dupId, normalized)
            break
          case 'keep-both': {
            const newChannel: ApiChannel = {
              id: crypto.randomUUID(),
              name: normalized.name,
              type: normalized.type as ChannelType,
              baseUrl: normalized.baseUrl,
              enabled: normalized.enabled,
              createdAt: normalized.createdAt ?? Date.now(),
            }
            addChannel(newChannel)
            await saveCredentialsForEntry(newChannel.id, normalized)
            break
          }
        }
      }
    }

    await saveChannels()
    setImportDialogOpen(false)
    setImportChannels([])
  }

  return (
    <div className="flex flex-col h-full">
      <div className="flex items-center justify-between px-3 py-2 border-b">
        <span className="text-sm font-medium">{t('channels.title')}</span>
        <div className="flex items-center gap-1">
          <ActionButton
            variant="ghost"
            size="icon"
            className="h-7 w-7"
            onClick={handleImport}
            title={t('channels.import.button')}
          >
            <Upload className="h-4 w-4" />
          </ActionButton>
          <ActionButton
            variant="ghost"
            size="icon"
            className="h-7 w-7"
            onClick={() => setExportDialogOpen(true)}
            disabled={channels.length === 0}
            title={t('channels.export.button')}
          >
            <Download className="h-4 w-4" />
          </ActionButton>
          <ActionButton
            variant="ghost"
            size="icon"
            className="h-7 w-7"
            onClick={onAddChannel}
          >
            <Plus className="h-4 w-4" />
          </ActionButton>
        </div>
      </div>
      <ScrollArea className="flex-1">
        <div className="p-2 space-y-1">
          {isLoading ? (
            <p className="text-sm text-muted-foreground px-3 py-2">
              {t('common.loading', 'Loading...')}
            </p>
          ) : error ? (
            <p className="text-sm text-destructive px-3 py-2">{error}</p>
          ) : channels.length === 0 ? (
            <p className="text-sm text-muted-foreground px-3 py-2">
              {t('channels.noChannels')}
            </p>
          ) : (
            channels.map(channel => (
              <ChannelItem
                key={channel.id}
                channel={channel}
                isSelected={selectedChannelId === channel.id}
                onClick={() => selectChannel(channel.id)}
              />
            ))
          )}
          {channels.length > 0 && (
            <div className="pt-2 mt-2 border-t">
              <ActionButton
                variant="ghost"
                onClick={() =>
                  useUIStore.getState().setChannelsSubView('export-templates')
                }
                className="w-full flex items-center gap-2 px-3 py-2 text-sm rounded-md transition-colors text-start justify-start h-auto text-muted-foreground hover:text-foreground hover:bg-accent/50"
              >
                <FileOutput className="h-4 w-4 shrink-0" />
                <span className="truncate">{t('sidebar.exportTemplates')}</span>
              </ActionButton>
            </div>
          )}
        </div>
      </ScrollArea>

      <ChannelExportDialog
        open={exportDialogOpen}
        onOpenChange={setExportDialogOpen}
        onExport={handleExport}
      />

      <ChannelImportDialog
        open={importDialogOpen}
        onOpenChange={setImportDialogOpen}
        importChannels={importChannels}
        existingChannels={channels}
        onImport={handleImportConfirm}
      />
    </div>
  )
}

async function saveCredentialsForEntry(
  channelId: string,
  entry: ChannelExportEntry
) {
  const isApiKeyAuth = isApiKeyAuthChannel(entry.type as ChannelType)

  if (isApiKeyAuth && entry.apiKey) {
    await commands.saveChannelApiKey(channelId, entry.apiKey)
  } else if (!isApiKeyAuth && entry.credentials) {
    await commands.saveChannelCredentials(
      channelId,
      entry.credentials.username,
      entry.credentials.password
    )
  }
}
