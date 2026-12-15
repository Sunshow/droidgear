import { useTranslation } from 'react-i18next'
import { useChatPlaygroundStore } from '@/store/chat-playground-store'
import { ModelToolbar } from '../shared/model-toolbar'

export function ChatModelToolbar({
  onAddModel,
  onManageModels,
}: {
  onAddModel: () => void
  onManageModels: () => void
}) {
  const { t } = useTranslation()
  const models = useChatPlaygroundStore(state => state.chatModels)
  const modelsLoading = useChatPlaygroundStore(state => state.chatModelsLoading)
  const draft = useChatPlaygroundStore(state => state.chatDraft)
  const updateDraft = useChatPlaygroundStore(state => state.updateChatDraft)

  return (
    <ModelToolbar
      models={models}
      selectedId={draft.modelId}
      loading={modelsLoading}
      onSelect={modelId => updateDraft({ modelId })}
      onAdd={onAddModel}
      onManage={onManageModels}
      ariaLabel={t('playground.chat.create.model')}
      placeholder={t('playground.chat.create.modelPlaceholder')}
      addLabel={t('playground.chat.addModel')}
      manageLabel={t('playground.chat.manageModels')}
    />
  )
}
