import { useTranslation } from 'react-i18next'
import { ModelFormDialog } from '../shared/model-form-dialog'
import type {
  ChatModel,
  ChatModelDraft,
  ChatProtocol,
} from '@/store/chat-playground-store'
import { buildImportedChatModels, chatProtocolOptions } from './chat-protocol'

interface ChatModelDialogProps {
  open: boolean
  onOpenChange: (open: boolean) => void
  /** Present when editing; absent when adding */
  model?: ChatModel
  onSave: (draft: ChatModelDraft) => unknown
  onSaveMany: (drafts: ChatModelDraft[]) => unknown
}

export function ChatModelDialog({
  open,
  onOpenChange,
  model,
  onSave,
  onSaveMany,
}: ChatModelDialogProps) {
  const { t } = useTranslation()

  return (
    <ModelFormDialog<ChatModelDraft>
      open={open}
      onOpenChange={onOpenChange}
      editing={model !== undefined}
      formKey={model?.id ?? 'new'}
      title={
        model
          ? t('playground.chat.modelDialog.editTitle')
          : t('playground.chat.modelDialog.addTitle')
      }
      description={t('playground.chat.modelDialog.description')}
      protocolLabel={t('playground.chat.modelDialog.protocol')}
      protocolOptions={chatProtocolOptions(t)}
      defaultProtocol="chat"
      protocolHint={t('playground.chat.modelDialog.protocolHint')}
      optionFields={[]}
      optionsHint=""
      showSupportsImageInput={false}
      initial={
        model
          ? {
              name: model.name,
              modelId: model.modelId,
              protocol: model.protocol,
              sourceKind: model.source.kind,
              channelId:
                model.source.kind === 'channel' ? model.source.channelId : '',
              tokenId:
                model.source.kind === 'channel' ? model.source.tokenId : null,
              baseUrl:
                model.source.kind === 'custom' ? model.source.baseUrl : '',
              apiKey: model.source.kind === 'custom' ? model.source.apiKey : '',
            }
          : undefined
      }
      importCopy={{
        title: t('playground.chat.modelDialog.importTitle'),
        hint: t('playground.chat.modelDialog.importHint'),
        action: t('playground.chat.modelDialog.importAction'),
        dialogTitle: t('playground.chat.import.title'),
        dialogDescription: t('playground.chat.import.description'),
      }}
      importProtocolLabel={t('playground.chat.import.protocol')}
      importProtocolHint={t('playground.chat.import.protocolHint')}
      importProtocolOptions={chatProtocolOptions(t)}
      defaultImportProtocol="chat"
      buildImportedDrafts={selection =>
        buildImportedChatModels({
          ...selection,
          protocols: selection.protocols as ReadonlyMap<string, ChatProtocol>,
        })
      }
      onSubmit={values =>
        onSave({
          name: values.name,
          modelId: values.modelId,
          protocol: values.protocol as ChatProtocol,
          source:
            values.sourceKind === 'channel'
              ? {
                  kind: 'channel',
                  channelId: values.channelId,
                  tokenId: values.tokenId,
                }
              : {
                  kind: 'custom',
                  baseUrl: values.baseUrl,
                  apiKey: values.apiKey,
                },
        })
      }
      onImport={onSaveMany}
    />
  )
}
