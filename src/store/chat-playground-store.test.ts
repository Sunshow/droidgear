import { beforeEach, describe, expect, it, vi } from 'vitest'
import { waitFor } from '@testing-library/react'
import { toast } from 'sonner'
import {
  commands,
  type ChatCompletionResult,
  type ChatConversation,
  type ChatModel,
} from '@/lib/bindings'
import { useChatPlaygroundStore } from './chat-playground-store'

vi.mock('@/lib/bindings', () => ({
  commands: {
    loadChatModels: vi.fn(),
    saveChatModels: vi.fn(),
    loadChatConversations: vi.fn(),
    saveChatConversations: vi.fn(),
    streamChatCompletion: vi.fn(),
    cancelChatCompletion: vi.fn(),
  },
}))

vi.mock('sonner', () => ({
  toast: { error: vi.fn(), success: vi.fn() },
}))

const initialState = useChatPlaygroundStore.getState()

const model: ChatModel = {
  id: 'cm_1',
  name: 'GPT Test',
  modelId: 'gpt-test',
  source: { kind: 'channel', channelId: 'ch_1', tokenId: 3 },
  protocol: 'chat',
}

function conversation(
  overrides: Partial<ChatConversation> = {}
): ChatConversation {
  return {
    id: 'chat_1',
    title: 'Existing chat',
    modelId: model.id,
    modelName: model.name,
    systemPrompt: 'be brief',
    extraJson: '{"temperature":0.2}',
    messages: [
      {
        id: 'msg_u1',
        role: 'user',
        content: 'hi',
        reasoning: null,
        status: 'completed',
        error: null,
        modelId: null,
        modelName: null,
        createdAt: 1,
        completedAt: 1,
        usage: null,
        finishReason: null,
      },
      {
        id: 'msg_a1',
        role: 'assistant',
        content: 'hello',
        reasoning: 'greeting',
        status: 'completed',
        error: null,
        modelId: model.id,
        modelName: model.name,
        createdAt: 2,
        completedAt: 3,
        usage: {
          promptTokens: 1,
          completionTokens: 1,
          totalTokens: 2,
        },
        finishReason: 'stop',
      },
    ],
    createdAt: 1,
    updatedAt: 3,
    ...overrides,
  }
}

function completion(
  overrides: Partial<ChatCompletionResult> = {}
): ChatCompletionResult {
  return {
    content: 'Final answer',
    reasoning: null,
    usage: { promptTokens: 2, completionTokens: 3, totalTokens: 5 },
    finishReason: 'stop',
    stopped: false,
    ...overrides,
  }
}

const loadChatModels = vi.mocked(commands.loadChatModels)
const saveChatModels = vi.mocked(commands.saveChatModels)
const loadChatConversations = vi.mocked(commands.loadChatConversations)
const saveChatConversations = vi.mocked(commands.saveChatConversations)
const streamChatCompletion = vi.mocked(commands.streamChatCompletion)
const cancelChatCompletion = vi.mocked(commands.cancelChatCompletion)

async function seedModel() {
  loadChatModels.mockResolvedValue({ status: 'ok', data: [model] })
  await useChatPlaygroundStore.getState().loadChatModels()
}

describe('chat playground store', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    useChatPlaygroundStore.setState(initialState, true)
    saveChatModels.mockResolvedValue({ status: 'ok', data: null })
    loadChatModels.mockResolvedValue({ status: 'ok', data: [] })
    saveChatConversations.mockResolvedValue({ status: 'ok', data: null })
    loadChatConversations.mockResolvedValue({ status: 'ok', data: [] })
    streamChatCompletion.mockResolvedValue({
      status: 'ok',
      data: completion(),
    })
    cancelChatCompletion.mockResolvedValue({ status: 'ok', data: null })
  })

  it('loads persisted models and selects the first one', async () => {
    await seedModel()

    const state = useChatPlaygroundStore.getState()
    expect(state.chatModels).toEqual([model])
    expect(state.chatModelsLoaded).toBe(true)
    expect(state.chatDraft.modelId).toBe('cm_1')
  })

  it('loads conversations and marks interrupted answers as failed', async () => {
    const interrupted = conversation({
      id: 'chat_running',
      messages: [
        {
          id: 'msg_stream',
          role: 'assistant',
          content: 'partial',
          reasoning: null,
          status: 'streaming',
          error: null,
          modelId: model.id,
          modelName: model.name,
          createdAt: 1,
          completedAt: null,
          usage: null,
          finishReason: null,
        },
      ],
    })
    loadChatConversations.mockResolvedValue({
      status: 'ok',
      data: [interrupted],
    })

    await useChatPlaygroundStore.getState().loadConversations()

    const state = useChatPlaygroundStore.getState()
    expect(state.conversationsLoaded).toBe(true)
    expect(state.selectedConversationId).toBe('chat_running')
    expect(state.conversations[0]?.messages[0]?.status).toBe('failed')
    expect(state.conversations[0]?.messages[0]?.error).toContain('closed')
    await waitFor(() => expect(saveChatConversations).toHaveBeenCalled())
  })

  it('adds a model, persists it, and selects it in the draft', async () => {
    const created = await useChatPlaygroundStore.getState().addChatModel({
      name: 'Claude Test',
      modelId: 'claude-test',
      source: { kind: 'custom', baseUrl: 'https://x', apiKey: 'sk-x' },
      protocol: 'anthropic',
    })

    expect(created?.id).toMatch(/^cm_/)
    expect(saveChatModels).toHaveBeenCalledWith([
      expect.objectContaining({ id: created?.id, protocol: 'anthropic' }),
    ])
    expect(useChatPlaygroundStore.getState().chatDraft.modelId).toBe(
      created?.id
    )
  })

  it('rolls back a model when persistence fails', async () => {
    saveChatModels.mockResolvedValue({ status: 'error', error: 'disk full' })

    const created = await useChatPlaygroundStore.getState().addChatModel({
      name: 'Test',
      modelId: 'test-model',
      source: { kind: 'custom', baseUrl: 'https://x', apiKey: 'sk-x' },
      protocol: 'chat',
    })

    expect(created).toBeNull()
    expect(useChatPlaygroundStore.getState().chatModels).toEqual([])
  })

  it('streams a message, sends history, and stores the final answer', async () => {
    await seedModel()
    useChatPlaygroundStore.setState({
      conversations: [conversation({ title: '' })],
      conversationsLoaded: true,
      selectedConversationId: 'chat_1',
      chatDraft: { modelId: model.id },
      composerDrafts: { chat_1: 'how are you?' },
    })

    let resolveStream:
      | ((value: { status: 'ok'; data: ChatCompletionResult }) => void)
      | undefined
    streamChatCompletion.mockImplementation(
      () =>
        new Promise(resolve => {
          resolveStream = resolve
        })
    )

    const pending = useChatPlaygroundStore
      .getState()
      .sendChatMessage('chat_1', 'how are you?')
    await waitFor(() => expect(streamChatCompletion).toHaveBeenCalled())

    const call = streamChatCompletion.mock.calls[0]
    if (!call) throw new Error('streamChatCompletion was not called')
    const [modelArg, requestId, history, systemPrompt, extraJson] = call
    expect(modelArg).toEqual(model)
    expect(requestId).toMatch(/^chatreq_/)
    expect(history).toEqual([
      { role: 'user', content: 'hi' },
      { role: 'assistant', content: 'hello' },
      { role: 'user', content: 'how are you?' },
    ])
    expect(systemPrompt).toBe('be brief')
    expect(extraJson).toBe('{"temperature":0.2}')

    const active = useChatPlaygroundStore.getState().activeRequests
    expect(Object.keys(active)).toEqual([requestId])
    expect(useChatPlaygroundStore.getState().composerDrafts.chat_1).toBe('')

    useChatPlaygroundStore.getState().applyChatStreamEvent({
      requestId,
      reasoning: 'thinking',
    })
    useChatPlaygroundStore.getState().applyChatStreamEvent({
      requestId,
      delta: 'Partial',
    })
    useChatPlaygroundStore.getState().applyChatStreamEvent({
      requestId,
      usage: { promptTokens: 5, completionTokens: 6, totalTokens: 11 },
    })

    let current = useChatPlaygroundStore
      .getState()
      .conversations.find(item => item.id === 'chat_1')
    let assistant = current?.messages[current.messages.length - 1]
    expect(assistant?.content).toBe('Partial')
    expect(assistant?.reasoning).toBe('thinking')
    expect(assistant?.status).toBe('streaming')
    expect(assistant?.usage?.totalTokens).toBe(11)

    resolveStream?.({ status: 'ok', data: completion() })
    await pending
    await waitFor(() => expect(saveChatConversations).toHaveBeenCalled())

    current = useChatPlaygroundStore
      .getState()
      .conversations.find(item => item.id === 'chat_1')
    assistant = current?.messages[current.messages.length - 1]
    expect(assistant).toMatchObject({
      role: 'assistant',
      content: 'Final answer',
      status: 'completed',
      error: null,
      modelId: model.id,
      modelName: model.name,
      finishReason: 'stop',
    })
    expect(current?.title).toBe('how are you?')
    expect(current?.modelId).toBe(model.id)
    expect(useChatPlaygroundStore.getState().activeRequests).toEqual({})
  })

  it('marks the answer as failed when the request fails', async () => {
    await seedModel()
    useChatPlaygroundStore.setState({
      conversations: [conversation()],
      conversationsLoaded: true,
      selectedConversationId: 'chat_1',
      chatDraft: { modelId: model.id },
    })
    streamChatCompletion.mockResolvedValue({
      status: 'error',
      error: 'HTTP 401: bad key',
    })

    await useChatPlaygroundStore
      .getState()
      .sendChatMessage('chat_1', 'are you there?')

    const current = useChatPlaygroundStore
      .getState()
      .conversations.find(item => item.id === 'chat_1')
    const assistant = current?.messages[current.messages.length - 1]
    expect(assistant?.status).toBe('failed')
    expect(assistant?.error).toBe('HTTP 401: bad key')
    expect(useChatPlaygroundStore.getState().activeRequests).toEqual({})
    expect(toast.error).toHaveBeenCalledWith(
      'Could not complete the chat request',
      expect.objectContaining({ description: 'HTTP 401: bad key' })
    )
  })

  it('cancels an in-flight answer and marks it stopped', async () => {
    await seedModel()
    useChatPlaygroundStore.setState({
      conversations: [conversation()],
      conversationsLoaded: true,
      selectedConversationId: 'chat_1',
      chatDraft: { modelId: model.id },
    })

    let resolveStream:
      | ((value: { status: 'ok'; data: ChatCompletionResult }) => void)
      | undefined
    streamChatCompletion.mockImplementation(
      () =>
        new Promise(resolve => {
          resolveStream = resolve
        })
    )

    const pending = useChatPlaygroundStore
      .getState()
      .sendChatMessage('chat_1', 'long answer please')
    await waitFor(() => expect(streamChatCompletion).toHaveBeenCalled())
    const requestId = streamChatCompletion.mock.calls[0]?.[1]
    if (!requestId) throw new Error('missing request id')
    useChatPlaygroundStore.getState().applyChatStreamEvent({
      requestId,
      delta: 'partial',
    })

    await useChatPlaygroundStore.getState().stopChatCompletion('chat_1')
    expect(cancelChatCompletion).toHaveBeenCalledWith(requestId)

    resolveStream?.({
      status: 'ok',
      data: completion({
        content: 'partial',
        stopped: true,
        finishReason: null,
      }),
    })
    await pending

    const current = useChatPlaygroundStore
      .getState()
      .conversations.find(item => item.id === 'chat_1')
    const assistant = current?.messages[current.messages.length - 1]
    expect(assistant?.content).toBe('partial')
    expect(assistant?.status).toBe('completed')
    expect(assistant?.finishReason).toBe('stopped')
  })

  it('deletes a conversation and selects the next one', async () => {
    useChatPlaygroundStore.setState({
      conversations: [
        conversation({ id: 'chat_1', updatedAt: 2 }),
        conversation({ id: 'chat_2', title: 'Other', updatedAt: 1 }),
      ],
      conversationsLoaded: true,
      selectedConversationId: 'chat_1',
    })

    await useChatPlaygroundStore.getState().deleteConversation('chat_1')

    const state = useChatPlaygroundStore.getState()
    expect(state.conversations.map(item => item.id)).toEqual(['chat_2'])
    expect(state.selectedConversationId).toBe('chat_2')
    await waitFor(() => expect(saveChatConversations).toHaveBeenCalled())
  })

  it('updates conversation settings and persists them', async () => {
    useChatPlaygroundStore.setState({
      conversations: [conversation()],
      conversationsLoaded: true,
    })

    await useChatPlaygroundStore
      .getState()
      .updateConversationSettings('chat_1', {
        systemPrompt: 'new system',
        extraJson: '{"temperature":0.9}',
      })

    const current = useChatPlaygroundStore.getState().conversations[0]
    expect(current?.systemPrompt).toBe('new system')
    expect(current?.extraJson).toBe('{"temperature":0.9}')
    await waitFor(() =>
      expect(saveChatConversations).toHaveBeenCalledWith([
        expect.objectContaining({
          systemPrompt: 'new system',
          extraJson: '{"temperature":0.9}',
        }),
      ])
    )
  })

  it('creates an empty conversation with the selected model', async () => {
    await seedModel()

    const id = useChatPlaygroundStore.getState().newConversation()

    const state = useChatPlaygroundStore.getState()
    expect(state.selectedConversationId).toBe(id)
    expect(state.conversations[0]).toMatchObject({
      id,
      title: '',
      modelId: model.id,
      modelName: model.name,
      messages: [],
    })
    expect(saveChatConversations).not.toHaveBeenCalled()
  })

  it('does not send without a selected model', async () => {
    useChatPlaygroundStore.setState({
      conversations: [conversation()],
      conversationsLoaded: true,
      selectedConversationId: 'chat_1',
    })

    const result = await useChatPlaygroundStore
      .getState()
      .sendChatMessage('chat_1', 'hi')

    expect(result).toBeNull()
    expect(streamChatCompletion).not.toHaveBeenCalled()
    expect(toast.error).toHaveBeenCalledWith('Select a chat model first.')
  })
})
