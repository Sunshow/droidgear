import { beforeEach, describe, expect, it, vi } from 'vitest'
import userEvent from '@testing-library/user-event'

const { commandMocks } = vi.hoisted(() => ({
  commandMocks: {
    listMinimaxSessions: vi.fn(),
    getMinimaxSessionDetail: vi.fn(),
  },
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
import { useMinimaxStore } from '@/store/minimax-store'
import { MinimaxSessionsPage } from './MinimaxSessionsPage'

const summary = {
  id: 'session-1',
  title: 'Inspect the parser',
  model: 'gpt-5.2',
  createdAt: 1700000000000,
  modifiedAt: 1700000000000,
  messageCount: 3,
  tokenUsage: {
    inputTokens: 100,
    outputTokens: 20,
    cacheCreationTokens: 0,
    cacheReadTokens: 0,
    thinkingTokens: 0,
  },
  cost: 0,
  path: '/home/test/.minimax/sessions/session-1',
}

const detail = {
  summary,
  messages: [
    {
      id: 'message-1',
      role: 'user',
      content: [{ type: 'text', text: 'Please inspect the parser' }],
      timestamp: '2026-01-01T00:00:00Z',
    },
    {
      id: 'message-2',
      role: 'assistant',
      content: [
        { type: 'thinking', thinking: 'Considering the parser' },
        { type: 'text', text: 'Checking the parser.' },
      ],
      timestamp: '2026-01-01T00:00:01Z',
    },
    {
      id: 'message-3',
      role: 'assistant',
      content: [
        {
          type: 'toolCall',
          toolName: 'bash',
          argumentsPreview: '{"cmd":"ls"}',
          truncated: true,
        },
      ],
      timestamp: '2026-01-01T00:00:02Z',
    },
  ],
}

describe('MinimaxSessionsPage', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    useMinimaxStore.setState({
      sessions: [],
      sessionDetail: null,
      error: null,
    })
    commandMocks.listMinimaxSessions.mockResolvedValue({
      status: 'ok',
      data: [summary],
    })
    commandMocks.getMinimaxSessionDetail.mockResolvedValue({
      status: 'ok',
      data: detail,
    })
  })

  it('lists the sessions', async () => {
    render(<MinimaxSessionsPage />)

    expect(await screen.findByText('Inspect the parser')).toBeInTheDocument()
    expect(commandMocks.listMinimaxSessions).toHaveBeenCalled()
  })

  it('loads the session detail and renders thinking and tool calls', async () => {
    const user = userEvent.setup({ delay: null })
    render(<MinimaxSessionsPage />)

    await user.click(
      (await screen.findAllByText('Inspect the parser'))[0] as HTMLElement
    )

    await waitFor(() => {
      expect(commandMocks.getMinimaxSessionDetail).toHaveBeenCalledWith(
        summary.path
      )
    })
    expect(await screen.findByText('Checking the parser.')).toBeInTheDocument()
    // Thinking blocks stay collapsible.
    const thinking = screen.getByText('Thinking...').closest('details')
    expect(thinking).not.toHaveAttribute('open')
    // Tool calls show the tool name and the argument preview.
    expect(await screen.findByText('bash')).toBeInTheDocument()
    expect(await screen.findByText(/\{"cmd":"ls"\}/)).toBeInTheDocument()
    expect(await screen.findByText('truncated')).toBeInTheDocument()
  })

  it('shows the token stats of the selected session', async () => {
    const user = userEvent.setup({ delay: null })
    render(<MinimaxSessionsPage />)

    await user.click(
      (await screen.findAllByText('Inspect the parser'))[0] as HTMLElement
    )

    expect(await screen.findByTestId('session-token-stats')).toBeInTheDocument()
  })
})
