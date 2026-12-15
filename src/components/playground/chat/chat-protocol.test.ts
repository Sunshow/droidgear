import { describe, expect, it } from 'vitest'
import i18n from '@/i18n/config'
import type { ChatProtocol } from '@/store/chat-playground-store'
import {
  buildImportedChatModels,
  chatProtocolLabel,
  chatProtocolOptions,
} from './chat-protocol'

describe('chat protocol helpers', () => {
  it('offers all four chat protocols with labels', () => {
    const options = chatProtocolOptions(i18n.t.bind(i18n))
    expect(options.map(option => option.value)).toEqual([
      'chat',
      'responses',
      'anthropic',
      'google',
    ])
    expect(chatProtocolLabel(i18n.t.bind(i18n), 'anthropic')).toBe(
      'Anthropic Messages'
    )
    expect(
      chatProtocolLabel(i18n.t.bind(i18n), 'mystery' as ChatProtocol)
    ).toBe('ChatCompletions')
  })

  it('builds imported models from selected rows and per-row protocols', () => {
    const protocols = new Map<string, ChatProtocol>([
      ['claude-sonnet', 'anthropic'],
      ['gemini-pro', 'google'],
      ['not-selected', 'responses'],
    ])
    const drafts = buildImportedChatModels({
      models: [
        { id: 'claude-sonnet', name: 'Claude Sonnet' },
        { id: 'gemini-pro', name: null },
        { id: 'not-selected', name: 'Ignored' },
      ],
      selectedIds: new Set(['claude-sonnet', 'gemini-pro']),
      channelId: 'ch_1',
      tokenId: 7,
      protocols,
    })

    expect(drafts).toEqual([
      {
        name: 'Claude Sonnet',
        modelId: 'claude-sonnet',
        source: { kind: 'channel', channelId: 'ch_1', tokenId: 7 },
        protocol: 'anthropic',
      },
      {
        name: 'gemini-pro',
        modelId: 'gemini-pro',
        source: { kind: 'channel', channelId: 'ch_1', tokenId: 7 },
        protocol: 'google',
      },
    ])
  })

  it('falls back to ChatCompletions when no protocol was chosen', () => {
    const drafts = buildImportedChatModels({
      models: [{ id: 'plain-model', name: null }],
      selectedIds: new Set(['plain-model']),
      channelId: 'ch_1',
      tokenId: null,
      protocols: new Map(),
    })
    expect(drafts[0]?.protocol).toBe('chat')
    expect(drafts[0]?.source).toEqual({
      kind: 'channel',
      channelId: 'ch_1',
      tokenId: null,
    })
  })
})
