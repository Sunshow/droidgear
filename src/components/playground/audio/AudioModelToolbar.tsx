import { useTranslation } from 'react-i18next'
import { useAudioPlaygroundStore } from '@/store/audio-playground-store'
import { ModelToolbar } from '../shared/model-toolbar'

export function AudioModelToolbar({
  onAddModel,
  onManageModels,
}: {
  onAddModel: () => void
  onManageModels: () => void
}) {
  const { t } = useTranslation()
  const models = useAudioPlaygroundStore(state => state.audioModels)
  const modelsLoading = useAudioPlaygroundStore(
    state => state.audioModelsLoading
  )
  const draft = useAudioPlaygroundStore(state => state.audioDraft)
  const updateDraft = useAudioPlaygroundStore(state => state.updateAudioDraft)

  return (
    <ModelToolbar
      models={models}
      selectedId={draft.modelId}
      loading={modelsLoading}
      onSelect={modelId =>
        updateDraft({
          modelId,
          outputFormat: '',
          sampleRate: '',
          targetLanguage: '',
        })
      }
      onAdd={onAddModel}
      onManage={onManageModels}
      ariaLabel={t('playground.audio.create.model')}
      placeholder={t('playground.audio.create.modelPlaceholder')}
      addLabel={t('playground.audio.addModel')}
      manageLabel={t('playground.audio.manageModels')}
    />
  )
}
