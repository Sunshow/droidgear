import { useEffect, useState } from 'react'
import { useTranslation } from 'react-i18next'
import { useChannelStore } from '@/store/channel-store'
import {
  useAudioPlaygroundStore,
  type AudioModel,
  type AudioModelDraft,
} from '@/store/audio-playground-store'
import { ModelManagerDialog } from '../shared/model-manager-dialog'
import { AudioModelDialog } from './AudioModelDialog'
import { audioProtocolLabel } from './audio-protocol'

export function AudioModelManagerDialog({
  open,
  onOpenChange,
}: {
  open: boolean
  onOpenChange: (open: boolean) => void
}) {
  const { t } = useTranslation()
  const models = useAudioPlaygroundStore(state => state.audioModels)
  const channels = useChannelStore(state => state.channels)
  const channelsLoading = useChannelStore(state => state.isLoading)
  const loadChannels = useChannelStore(state => state.loadChannels)
  const [editing, setEditing] = useState<AudioModel | undefined>()
  const [formOpen, setFormOpen] = useState(false)

  useEffect(() => {
    if (open && channels.length === 0) void loadChannels()
  }, [open, channels.length, loadChannels])

  const sourceLabel = (model: AudioModel) => {
    const source = model.source
    if (source.kind !== 'channel') return source.baseUrl
    const channel = channels.find(
      candidate => candidate.id === source.channelId
    )
    if (channel) return channel.name
    return channelsLoading
      ? t('playground.audio.models.loadingChannel')
      : t('playground.audio.models.missingChannel')
  }

  const handleSave = (draft: AudioModelDraft) => {
    const store = useAudioPlaygroundStore.getState()
    if (editing) void store.updateAudioModel(editing.id, draft)
    else void store.addAudioModel(draft)
  }

  return (
    <>
      <ModelManagerDialog<AudioModel>
        open={open}
        onOpenChange={onOpenChange}
        title={t('playground.audio.models.title')}
        description={t('playground.audio.models.description')}
        emptyLabel={t('playground.audio.models.empty')}
        addLabel={t('playground.audio.addModel')}
        models={models}
        getId={model => model.id}
        getName={model => model.name}
        getModelId={model => model.modelId}
        protocolLabel={model => audioProtocolLabel(t, model.protocol)}
        sourceLabel={sourceLabel}
        detailLabel={model => {
          const formats = model.outputFormats ?? []
          const languages = model.targetLanguages ?? []
          return [
            formats.length > 0 ? formats.slice(0, 4).join('/') : null,
            languages.length > 0 ? languages.slice(0, 4).join('/') : null,
          ]
            .filter(Boolean)
            .join(' · ')
        }}
        onAdd={() => {
          setEditing(undefined)
          setFormOpen(true)
        }}
        onEdit={model => {
          setEditing(model)
          setFormOpen(true)
        }}
        onDelete={id =>
          void useAudioPlaygroundStore.getState().deleteAudioModel(id)
        }
      />

      <AudioModelDialog
        open={formOpen}
        onOpenChange={setFormOpen}
        model={editing}
        onSave={handleSave}
        onSaveMany={drafts =>
          useAudioPlaygroundStore.getState().addAudioModels(drafts)
        }
      />
    </>
  )
}
