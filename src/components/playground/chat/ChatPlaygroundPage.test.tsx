import userEvent from '@testing-library/user-event'
import { listen } from '@tauri-apps/api/event'
import { toast } from 'sonner'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { act, fireEvent, render, screen, waitFor } from '@/test/test-utils'
import {
  commands,
  type ChatCompletionResult,
  type ChatConversation,
  type ChatModel,
} from '@/lib/bindings'
import { useChatPlaygroundStore } from '@/store/chat-playground-store'
import { ChatPlaygroundPage } from './ChatPlaygroundPage'

vi.mock('sonner', () => ({
  toast: { success: vi.fn(), error: vi.fn() },
}))

vi.mock('@tauri-apps/plugin-clipboard-manager', () => ({
  writeText: vi.fn().mockResolvedValue(undefined),
}))

vi.mock('streamdown', () => ({
  Streamdown: ({ children }: { children: React.ReactNode }) => (
    <div data-testid="streamdown">{children}</div>
  ),
}))

vi.mock('@/lib/bindings', () => ({
  commands: {
    loadChatModels: vi.fn().mockResolvedValue({ status: 'ok', data: [] }),
    saveChatModels: vi.fn().mockResolvedValue({ status: 'ok', data: null }),
    loadChatConversations: vi
      .fn()
      .mockResolvedValue({ status: 'ok', data: [] }),
    saveChatConversations: vi
      .fn()
      .mockResolvedValue({ status: 'ok', data: null }),
    streamChatCompletion: vi.fn(),
    cancelChatCompletion: vi
      .fn()
      .mockResolvedValue({ status: 'ok', data: null }),
    loadChannels: vi.fn().mockResolvedValue({ status: 'ok', data: [] }),
  },
}))

const initialState = useChatPlaygroundStore.getState()

const model: ChatModel = {
  id: 'cm_1',
  name: 'GPT Test',
  modelId: 'gpt-test',
  source: { kind: 'channel', channelId: 'ch_1', tokenId: 1 },
  protocol: 'chat',
}

function conversation(
  overrides: Partial<ChatConversation> = {}
): ChatConversation {
  return {
    id: 'chat_1',
    title: 'A chat',
    modelId: model.id,
    modelName: model.name,
    systemPrompt: '',
    extraJson: '',
    messages: [
      {
        id: 'msg_u1',
        role: 'user',
        content: 'Hello there',
        reasoning: null,
        status: 'completed',
        error: null,
        modelId: null,
        modelName: null,
        createdAt: Date.now() - 60_000,
        completedAt: Date.now() - 60_000,
        usage: null,
        finishReason: null,
      },
      {
        id: 'msg_a1',
        role: 'assistant',
        content: 'General Kenobi',
        reasoning: 'a thought',
        status: 'completed',
        error: null,
        modelId: model.id,
        modelName: model.name,
        createdAt: Date.now() - 30_000,
        completedAt: Date.now() - 20_000,
        usage: { promptTokens: 3, completionTokens: 4, totalTokens: 7 },
        finishReason: 'stop',
      },
    ],
    createdAt: Date.now() - 60_000,
    updatedAt: Date.now() - 20_000,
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

function seed(
  conversations: ChatConversation[],
  selectedId: string | null = conversations[0]?.id ?? null
) {
  useChatPlaygroundStore.setState(
    {
      ...initialState,
      chatModels: [model],
      chatModelsLoaded: true,
      conversations,
      conversationsLoaded: true,
      selectedConversationId: selectedId,
      chatDraft: { modelId: model.id },
    },
    true
  )
}

const streamChatCompletion = vi.mocked(commands.streamChatCompletion)
const cancelChatCompletion = vi.mocked(commands.cancelChatCompletion)
const saveChatConversations = vi.mocked(commands.saveChatConversations)

function deferredCompletion() {
  let resolve:
    | ((value: { status: 'ok'; data: ChatCompletionResult }) => void)
    | undefined
  const promise = new Promise<{
    status: 'ok'
    data: ChatCompletionResult
  }>(res => {
    resolve = res
  })
  return {
    promise,
    resolve: (value: { status: 'ok'; data: ChatCompletionResult }) => {
      resolve?.(value)
    },
  }
}

describe('ChatPlaygroundPage', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    seed([conversation()])
    streamChatCompletion.mockResolvedValue({
      status: 'ok',
      data: completion(),
    })
    cancelChatCompletion.mockResolvedValue({ status: 'ok', data: null })
    saveChatConversations.mockResolvedValue({ status: 'ok', data: null })
  })

  it('shows the model picker, conversation list and selected thread', () => {
    render(<ChatPlaygroundPage />)

    expect(screen.getByRole('heading', { name: 'Chat' })).toBeInTheDocument()
    expect(screen.getByRole('combobox', { name: 'Model' })).toHaveTextContent(
      'GPT Test'
    )
    expect(screen.getByRole('button', { name: 'Manage' })).toBeInTheDocument()
    expect(screen.getByText('Hello there')).toBeInTheDocument()
    expect(screen.getByTestId('streamdown')).toHaveTextContent('General Kenobi')
    expect(screen.getByText('a thought')).toBeInTheDocument()
    expect(screen.getByText('3 in · 4 out')).toBeInTheDocument()
    expect(screen.getByRole('button', { name: 'Send' })).toBeDisabled()
  })

  it('streams deltas into the thread and stores the final answer', async () => {
    const { promise, resolve } = deferredCompletion()
    streamChatCompletion.mockReturnValue(promise)
    seed([conversation({ title: '' })])
    const user = userEvent.setup({ delay: null })

    render(<ChatPlaygroundPage />)

    const composer = screen.getByRole('textbox', { name: 'Type a message…' })
    // The resizable panel intercepts simulated pointer focus in jsdom; real
    // browsers focus the textarea natively, so focus it directly here.
    composer.focus()
    await user.keyboard('Tell me a story')
    expect(useChatPlaygroundStore.getState().composerDrafts.chat_1).toBe(
      'Tell me a story'
    )
    await user.keyboard('{Enter}')

    await waitFor(() => expect(streamChatCompletion).toHaveBeenCalled())
    const call = streamChatCompletion.mock.calls[0]
    if (!call) throw new Error('streamChatCompletion was not called')
    const requestId = call[1]
    expect(call[3]).toBe('')
    expect(call[4]).toBe('')
    expect(useChatPlaygroundStore.getState().conversations[0]?.title).toBe(
      'Tell me a story'
    )

    const listener = vi.mocked(listen).mock.calls[0]?.[1]
    if (!listener) throw new Error('chat-stream listener was not registered')
    await act(async () => {
      listener({
        payload: { requestId, reasoning: 'plan' },
      } as never)
    })
    await act(async () => {
      listener({ payload: { requestId, delta: 'Once upon' } } as never)
    })

    expect(screen.getAllByTestId('streamdown').at(-1)).toHaveTextContent(
      'Once upon'
    )
    expect(screen.getByText('plan')).toBeInTheDocument()
    expect(screen.getByRole('button', { name: 'Stop' })).toBeInTheDocument()

    await act(async () => {
      resolve({
        status: 'ok',
        data: completion({
          content: 'Once upon a time',
          reasoning: 'plan',
        }),
      })
    })
    await waitFor(() =>
      expect(screen.getAllByTestId('streamdown').at(-1)).toHaveTextContent(
        'Once upon a time'
      )
    )
    expect(screen.getByRole('button', { name: 'Send' })).toBeInTheDocument()
    await waitFor(() => expect(saveChatConversations).toHaveBeenCalled())
  })

  it('stops an in-flight answer through the cancel command', async () => {
    seed([
      conversation({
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
      }),
    ])
    useChatPlaygroundStore.setState({
      activeRequests: {
        chatreq_1: {
          requestId: 'chatreq_1',
          conversationId: 'chat_1',
          messageId: 'msg_stream',
        },
      },
    })
    const user = userEvent.setup({ delay: null })

    render(<ChatPlaygroundPage />)
    await user.click(screen.getByRole('button', { name: 'Stop' }))

    expect(cancelChatCompletion).toHaveBeenCalledWith('chatreq_1')
  })

  it('shows the error of a failed answer', () => {
    seed([
      conversation({
        messages: [
          {
            id: 'msg_fail',
            role: 'assistant',
            content: '',
            reasoning: null,
            status: 'failed',
            error: 'HTTP 400: bad model',
            modelId: model.id,
            modelName: model.name,
            createdAt: 1,
            completedAt: 2,
            usage: null,
            finishReason: null,
          },
        ],
      }),
    ])

    render(<ChatPlaygroundPage />)

    expect(screen.getByText('HTTP 400: bad model')).toBeInTheDocument()
  })

  it('creates a new conversation and deletes the old one', async () => {
    const user = userEvent.setup({ delay: null })
    render(<ChatPlaygroundPage />)

    await user.click(screen.getByRole('button', { name: 'New chat' }))

    const store = useChatPlaygroundStore.getState()
    expect(store.conversations).toHaveLength(2)
    expect(store.selectedConversationId).toBe(store.conversations[0]?.id)
    expect(
      screen.getByRole('textbox', { name: 'Type a message…' })
    ).toBeInTheDocument()

    const deleteButtons = screen.getAllByRole('button', {
      name: 'Delete conversation',
    })
    await user.click(deleteButtons[0] as HTMLElement)
    await waitFor(() =>
      expect(useChatPlaygroundStore.getState().conversations).toHaveLength(1)
    )
  })

  it('edits the conversation system prompt and advanced parameters', async () => {
    const user = userEvent.setup({ delay: null })
    render(<ChatPlaygroundPage />)

    await user.click(
      screen.getByRole('button', { name: 'Conversation settings' })
    )
    const dialog = await screen.findByRole('dialog')
    expect(dialog).toBeInTheDocument()

    const systemPrompt = screen.getByLabelText('System prompt')
    await user.type(systemPrompt, 'be brief')
    const advanced = screen.getByLabelText('Advanced parameters (JSON)')
    fireEvent.change(advanced, { target: { value: '{"temperature":0.5}' } })
    await user.click(screen.getByRole('button', { name: 'Save' }))

    await waitFor(() =>
      expect(useChatPlaygroundStore.getState().conversations[0]).toMatchObject({
        systemPrompt: 'be brief',
        extraJson: '{"temperature":0.5}',
      })
    )
    await waitFor(() =>
      expect(screen.queryByRole('dialog')).not.toBeInTheDocument()
    )
  })

  it('opens the add-model dialog from the empty header dropdown', async () => {
    useChatPlaygroundStore.setState(
      {
        ...initialState,
        chatModels: [],
        chatModelsLoaded: true,
        conversations: [],
        conversationsLoaded: true,
        selectedConversationId: null,
      },
      true
    )
    const user = userEvent.setup({ delay: null })

    render(<ChatPlaygroundPage />)

    expect(
      screen.getByText('No conversations yet. Start a new chat.')
    ).toBeInTheDocument()

    await user.click(screen.getByRole('combobox', { name: 'Model' }))
    await user.click(
      await screen.findByRole('option', { name: /Add chat model/ })
    )

    expect(await screen.findByRole('dialog')).toBeInTheDocument()
  })

  it('surfaces conversation loading errors through a toast', async () => {
    vi.mocked(commands.loadChatConversations).mockResolvedValue({
      status: 'error',
      error: 'disk failure',
    })
    useChatPlaygroundStore.setState(
      {
        ...initialState,
        chatModels: [model],
        chatModelsLoaded: true,
        conversationsLoaded: false,
      },
      true
    )

    render(<ChatPlaygroundPage />)

    await waitFor(() =>
      expect(toast.error).toHaveBeenCalledWith(
        'Could not load chat conversations',
        expect.objectContaining({ description: 'disk failure' })
      )
    )
  })
})
