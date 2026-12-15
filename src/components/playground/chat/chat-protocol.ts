import type { TFunction } from 'i18next'
import type {
  ChatModelDraft,
  ChatProtocol,
} from '@/store/chat-playground-store'

export function chatProtocolOptions(
  t: TFunction
): { value: ChatProtocol; label: string }[] {
  return [
    {
      value: 'chat',
      label: t('playground.chat.modelDialog.protocolChat'),
    },
    {
      value: 'responses',
      label: t('playground.chat.modelDialog.protocolResponses'),
    },
    {
      value: 'anthropic',
      label: t('playground.chat.modelDialog.protocolAnthropic'),
    },
    {
      value: 'google',
      label: t('playground.chat.modelDialog.protocolGoogle'),
    },
  ]
}

export function chatProtocolLabel(
  t: TFunction,
  protocol: ChatProtocol
): string {
  return (
    chatProtocolOptions(t).find(option => option.value === protocol)?.label ??
    t('playground.chat.modelDialog.protocolChat')
  )
}

/** Builds playground chat models from a channel's `/v1/models` selection. */
export function buildImportedChatModels(params: {
  models: { id: string; name: string | null }[]
  selectedIds: ReadonlySet<string>
  channelId: string
  tokenId: number | null
  protocols: ReadonlyMap<string, ChatProtocol>
}): ChatModelDraft[] {
  return params.models
    .filter(model => params.selectedIds.has(model.id))
    .map(model => ({
      name: model.name?.trim() || model.id,
      modelId: model.id,
      source: {
        kind: 'channel',
        channelId: params.channelId,
        tokenId: params.tokenId,
      },
      protocol: params.protocols.get(model.id) ?? 'chat',
    }))
}
