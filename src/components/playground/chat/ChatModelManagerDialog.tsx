import { useEffect, useState } from 'react'
import { useTranslation } from 'react-i18next'
import { useChannelStore } from '@/store/channel-store'
import {
  useChatPlaygroundStore,
  type ChatModel,
  type ChatModelDraft,
} from '@/store/chat-playground-store'
import { ModelManagerDialog } from '../shared/model-manager-dialog'
import { ChatModelDialog } from './ChatModelDialog'
import { chatProtocolLabel } from './chat-protocol'

export function ChatModelManagerDialog({
  open,
  onOpenChange,
}: {
  open: boolean
  onOpenChange: (open: boolean) => void
}) {
  const { t } = useTranslation()
  const models = useChatPlaygroundStore(state => state.chatModels)
  const channels = useChannelStore(state => state.channels)
  const channelsLoading = useChannelStore(state => state.isLoading)
  const loadChannels = useChannelStore(state => state.loadChannels)
  const [editing, setEditing] = useState<ChatModel | undefined>()
  const [formOpen, setFormOpen] = useState(false)

  useEffect(() => {
    if (open && channels.length === 0) void loadChannels()
  }, [open, channels.length, loadChannels])

  const sourceLabel = (model: ChatModel) => {
    const source = model.source
    if (source.kind !== 'channel') return source.baseUrl
    const channel = channels.find(
      candidate => candidate.id === source.channelId
    )
    if (channel) return channel.name
    return channelsLoading
      ? t('playground.chat.models.loadingChannel')
      : t('playground.chat.models.missingChannel')
  }

  const handleSave = (draft: ChatModelDraft) => {
    const store = useChatPlaygroundStore.getState()
    if (editing) void store.updateChatModel(editing.id, draft)
    else void store.addChatModel(draft)
  }

  return (
    <>
      <ModelManagerDialog<ChatModel>
        open={open}
        onOpenChange={onOpenChange}
        title={t('playground.chat.models.title')}
        description={t('playground.chat.models.description')}
        emptyLabel={t('playground.chat.models.empty')}
        addLabel={t('playground.chat.addModel')}
        models={models}
        getId={model => model.id}
        getName={model => model.name}
        getModelId={model => model.modelId}
        protocolLabel={model => chatProtocolLabel(t, model.protocol)}
        sourceLabel={sourceLabel}
        onAdd={() => {
          setEditing(undefined)
          setFormOpen(true)
        }}
        onEdit={model => {
          setEditing(model)
          setFormOpen(true)
        }}
        onDelete={id =>
          void useChatPlaygroundStore.getState().deleteChatModel(id)
        }
      />

      <ChatModelDialog
        open={formOpen}
        onOpenChange={setFormOpen}
        model={editing}
        onSave={handleSave}
        onSaveMany={drafts =>
          useChatPlaygroundStore.getState().addChatModels(drafts)
        }
      />
    </>
  )
}
