import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest'
import { act, fireEvent } from '@testing-library/react'
import userEvent from '@testing-library/user-event'

const { commandMocks, listenMock, showContextMenuMock } = vi.hoisted(() => ({
  listenMock: vi.fn(),
  showContextMenuMock: vi.fn(),
  commandMocks: {
    listHermesSessionsPage: vi.fn(),
    getHermesSessionDetail: vi.fn(),
    startHermesSessionsWatcher: vi.fn(),
    stopHermesSessionsWatcher: vi.fn(),
  },
}))

vi.mock('@tauri-apps/api/event', () => ({
  listen: listenMock,
}))

vi.mock('@/lib/context-menu', () => ({
  showContextMenu: showContextMenuMock,
}))

vi.mock('@/lib/bindings', () => ({
  commands: commandMocks,
}))

vi.mock('streamdown', () => ({
  Streamdown: ({ children }: { children: string }) => (
    <div data-testid="streamdown">{children}</div>
  ),
}))

import { render, screen, waitFor } from '@/test/test-utils'
import { stubIntersectionObserver } from '@/test/intersection-observer'
import { HermesSessionsPage } from './HermesSessionsPage'

Object.defineProperty(Element.prototype, 'scrollTo', {
  writable: true,
  configurable: true,
  value: vi.fn(),
})

const session = {
  id: 'session-1',
  title: 'Summarize the article',
  source: 'cli',
  model: 'gpt-5',
  modelProvider: 'openai',
  project: '/work/demo',
  startedAt: 1700000000000,
  modifiedAt: 1700000060000,
  messageCount: 4,
  toolCallCount: 1,
  tokenUsage: {
    inputTokens: 100,
    outputTokens: 20,
    cacheReadTokens: 50,
    cacheCreationTokens: 0,
    reasoningTokens: 10,
    totalTokens: 170,
    cost: 0.01,
  },
  pinned: false,
  archived: false,
  parentSessionId: null,
  profile: 'default',
}

const detail = {
  summary: session,
  messages: [
    {
      id: 'message-1',
      role: 'user',
      content: [{ type: 'text', text: 'Summarize the article' }],
      timestamp: 1700000000000,
      isActive: true,
    },
    {
      id: 'message-2',
      role: 'assistant',
      content: [
        { type: 'thinking', thinking: 'Read the page first' },
        { type: 'toolCall', text: 'terminal: {"command": "curl -sL url"}' },
      ],
      timestamp: 1700000001000,
      isActive: true,
    },
    {
      id: 'message-3',
      role: 'tool',
      toolName: 'terminal',
      content: [{ type: 'text', text: 'fetched page body' }],
      timestamp: 1700000002000,
      isActive: true,
    },
  ],
  usageBreakdown: [
    {
      model: 'gpt-5',
      modelProvider: 'openai',
      label: '',
      callCount: 4,
      tokenUsage: {
        inputTokens: 100,
        outputTokens: 20,
        cacheReadTokens: 50,
        cacheCreationTokens: 0,
        reasoningTokens: 10,
        totalTokens: 170,
        cost: 0.01,
      },
    },
    {
      model: 'gpt-5-mini',
      modelProvider: 'openai',
      label: 'title_generation',
      callCount: 1,
      tokenUsage: {
        inputTokens: 200,
        outputTokens: 20,
        cacheReadTokens: 0,
        cacheCreationTokens: 0,
        reasoningTokens: 0,
        totalTokens: 220,
        cost: 0.001,
      },
    },
  ],
}

describe('HermesSessionsPage', () => {
  afterEach(() => {
    vi.unstubAllGlobals()
  })

  beforeEach(() => {
    vi.clearAllMocks()
    localStorage.clear()
    listenMock.mockResolvedValue(() => undefined)
    commandMocks.listHermesSessionsPage.mockResolvedValue({
      status: 'ok',
      data: {
        items: [session],
        total: 1,
        nextOffset: 1,
        hasMore: false,
      },
    })
    commandMocks.getHermesSessionDetail.mockResolvedValue({
      status: 'ok',
      data: detail,
    })
    commandMocks.startHermesSessionsWatcher.mockResolvedValue({
      status: 'ok',
      data: null,
    })
    commandMocks.stopHermesSessionsWatcher.mockResolvedValue({
      status: 'ok',
      data: null,
    })
  })

  it('lists sessions and starts the watcher', async () => {
    render(<HermesSessionsPage />)

    expect(await screen.findByText('Summarize the article')).toBeInTheDocument()
    expect(commandMocks.startHermesSessionsWatcher).toHaveBeenCalled()
  })

  it('reloads the list when the watcher reports a change', async () => {
    render(<HermesSessionsPage />)
    await screen.findByText('Summarize the article')

    commandMocks.listHermesSessionsPage.mockResolvedValue({
      status: 'ok',
      data: {
        items: [{ ...session, title: 'Updated session' }],
        total: 1,
        nextOffset: 1,
        hasMore: false,
      },
    })
    const onChange = listenMock.mock.calls[0]?.[1] as (() => void) | undefined
    onChange?.()

    expect(await screen.findByText('Updated session')).toBeInTheDocument()
    expect(commandMocks.listHermesSessionsPage).toHaveBeenCalledTimes(2)
  })

  it('loads the selected session detail and renders thinking and tool calls', async () => {
    const user = userEvent.setup()
    render(<HermesSessionsPage />)

    await user.click(await screen.findByText('Summarize the article'))

    await waitFor(() => {
      expect(commandMocks.getHermesSessionDetail).toHaveBeenCalledWith(
        session.id
      )
    })
    expect(await screen.findByText('Read the page first')).toBeInTheDocument()
    expect(
      await screen.findByText('terminal: {"command": "curl -sL url"}')
    ).toBeInTheDocument()
  })

  it('keeps tool results collapsed until expanded', async () => {
    const user = userEvent.setup()
    render(<HermesSessionsPage />)

    await user.click(await screen.findByText('Summarize the article'))
    await screen.findByText('Read the page first')

    // jsdom doesn't hide `<details>` content, so assert on the open state.
    const summary = screen.getByText('Tool result · terminal')
    const resultBody = summary.closest('details') as HTMLElement
    expect(resultBody).not.toHaveAttribute('open')
    await user.click(summary)
    expect(resultBody).toHaveAttribute('open')
    expect(await screen.findByText('fetched page body')).toBeInTheDocument()
  })

  it('breaks usage down by task, including auxiliary calls', async () => {
    const user = userEvent.setup()
    render(<HermesSessionsPage />)

    await user.click(await screen.findByText('Summarize the article'))
    await screen.findByText('Read the page first')

    const summary = screen.getByText(/Usage by task/)
    // Auxiliary calls are called out separately: 220 tokens for title generation.
    expect(summary.textContent).toContain('220')

    expect(screen.getByText('Conversation')).toBeInTheDocument()
    expect(screen.getByText('Title generation')).toBeInTheDocument()
    expect(screen.getByText('1 calls')).toBeInTheDocument()
  })

  it('marks compacted messages as inactive', async () => {
    commandMocks.getHermesSessionDetail.mockResolvedValue({
      status: 'ok',
      data: {
        ...detail,
        messages: [
          ...detail.messages,
          {
            id: 'message-4',
            role: 'user',
            content: [{ type: 'text', text: 'compacted away' }],
            timestamp: 1700000003000,
            isActive: false,
          },
        ],
      },
    })
    const user = userEvent.setup()
    render(<HermesSessionsPage />)

    await user.click(await screen.findByText('Summarize the article'))

    const compacted = await screen.findByText('compacted away')
    expect(compacted.closest('.opacity-60')).not.toBeNull()
  })

  it('renders the list in batches and loads more when the sentinel appears', async () => {
    const manySessions = Array.from({ length: 45 }, (_, index) => ({
      ...session,
      id: `session-${index}`,
      title: `Session ${index}`,
    }))
    commandMocks.listHermesSessionsPage.mockImplementation(
      async (offset: number, limit: number) => {
        const items = manySessions.slice(offset, offset + limit)
        const nextOffset = Math.min(offset + limit, manySessions.length)
        return {
          status: 'ok',
          data: {
            items,
            total: manySessions.length,
            nextOffset,
            hasMore: nextOffset < manySessions.length,
          },
        }
      }
    )
    const triggerSentinel = stubIntersectionObserver()

    render(<HermesSessionsPage />)

    expect(await screen.findByText('Session 0')).toBeInTheDocument()
    expect(screen.getByText('Session 19')).toBeInTheDocument()
    expect(screen.queryByText('Session 20')).not.toBeInTheDocument()

    act(() => triggerSentinel())

    expect(await screen.findByText('Session 39')).toBeInTheDocument()
    expect(screen.queryByText('Session 40')).not.toBeInTheDocument()
  })

  it('shows the empty state when there are no sessions', async () => {
    commandMocks.listHermesSessionsPage.mockResolvedValue({
      status: 'ok',
      data: { items: [], total: 0, nextOffset: 0, hasMore: false },
    })
    render(<HermesSessionsPage />)

    expect(await screen.findByText('No sessions found')).toBeInTheDocument()
  })

  it('surfaces backend errors', async () => {
    commandMocks.listHermesSessionsPage.mockResolvedValue({
      status: 'error',
      error: 'Hermes state database unavailable',
    })
    render(<HermesSessionsPage />)

    expect(
      await screen.findByText('Hermes state database unavailable')
    ).toBeInTheDocument()
  })

  it('stays read-only: context menu offers export only and never exposes delete', async () => {
    render(<HermesSessionsPage />)

    const item = await screen.findByText('Summarize the article')
    fireEvent.contextMenu(item)

    await waitFor(() => {
      expect(showContextMenuMock).toHaveBeenCalledTimes(1)
    })
    const items = showContextMenuMock.mock.calls[0]?.[0] as { id: string }[]
    expect(items.map(entry => entry.id)).toEqual(['export-md'])
    expect(commandMocks).not.toHaveProperty('deleteHermesSession')
  })
})
