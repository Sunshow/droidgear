import { beforeEach, describe, expect, it, vi } from 'vitest'
import userEvent from '@testing-library/user-event'

const { commandMocks, showContextMenuMock } = vi.hoisted(() => ({
  showContextMenuMock: vi.fn(),
  commandMocks: {
    listSessionsPage: vi.fn(),
    listSessionProjects: vi.fn(),
    getSessionDetail: vi.fn(),
    deleteSession: vi.fn(),
    startSessionsWatcher: vi.fn(),
    stopSessionsWatcher: vi.fn(),
  },
}))

vi.mock('@tauri-apps/api/event', () => ({
  listen: vi.fn().mockResolvedValue(() => undefined),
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

import { render, screen, waitFor, within } from '@/test/test-utils'
import { SessionsPage } from './SessionsPage'

Object.defineProperty(Element.prototype, 'scrollTo', {
  writable: true,
  configurable: true,
  value: vi.fn(),
})

const cachedTokenUsage = {
  inputTokens: 1_814_556,
  outputTokens: 143_308,
  cacheCreationTokens: 912_643,
  cacheReadTokens: 11_775_460,
  thinkingTokens: 119_288,
}

const inclusiveTokenUsage = {
  inputTokens: 2_000_000,
  outputTokens: 200_000,
  cacheCreationTokens: 1_000_000,
  cacheReadTokens: 15_000_000,
  thinkingTokens: 150_000,
}

const sampleSessions = [
  {
    id: 'sess-cached',
    title: 'Optimize cache stats',
    project: '-work-droidgear',
    model: 'claude-opus',
    modifiedAt: 1700000000000,
    tokenUsage: cachedTokenUsage,
    inclusiveTokenUsage,
    path: '/home/user/.factory/sessions/-work-droidgear/sess-cached',
  },
  {
    id: 'sess-cache-only',
    title: 'New Session',
    project: '-work-droidgear',
    model: 'claude-opus',
    modifiedAt: 1650000000000,
    tokenUsage: {
      inputTokens: 0,
      outputTokens: 0,
      cacheCreationTokens: 0,
      cacheReadTokens: 5000,
      thinkingTokens: 0,
    },
    inclusiveTokenUsage: null,
    path: '/home/user/.factory/sessions/-work-droidgear/sess-cache-only',
  },
  {
    id: 'sess-empty',
    title: 'New Session',
    project: '-work-droidgear',
    model: 'claude-opus',
    modifiedAt: 1600000000000,
    tokenUsage: {
      inputTokens: 0,
      outputTokens: 0,
      cacheCreationTokens: 0,
      cacheReadTokens: 0,
      thinkingTokens: 0,
    },
    inclusiveTokenUsage: null,
    path: '/home/user/.factory/sessions/-work-droidgear/sess-empty',
  },
]

const sampleProjects = [
  {
    name: '-work-droidgear',
    path: '/home/user/.factory/sessions/-work-droidgear',
    sessionCount: 3,
    modifiedAt: 1700000000000,
  },
]

const sampleDetail = {
  id: 'sess-cached',
  title: 'Optimize cache stats',
  project: '-work-droidgear',
  model: 'claude-opus',
  cwd: '/work/droidgear',
  modifiedAt: 1700000000000,
  tokenUsage: cachedTokenUsage,
  inclusiveTokenUsage,
  messages: [
    {
      id: 'm1',
      role: 'user',
      content: [{ type: 'text', text: 'Show cache hit rate' }],
      timestamp: '2026-11-29T00:00:00Z',
    },
    {
      id: 'm2',
      role: 'assistant',
      content: [{ type: 'text', text: 'Done.' }],
      timestamp: '2026-11-29T00:00:05Z',
    },
  ],
}

describe('SessionsPage', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    localStorage.clear()

    commandMocks.listSessionsPage.mockResolvedValue({
      status: 'ok',
      data: {
        items: sampleSessions,
        total: sampleSessions.length,
        nextOffset: sampleSessions.length,
        hasMore: false,
      },
    })
    commandMocks.listSessionProjects.mockResolvedValue({
      status: 'ok',
      data: sampleProjects,
    })
    commandMocks.getSessionDetail.mockResolvedValue({
      status: 'ok',
      data: sampleDetail,
    })
    commandMocks.deleteSession.mockResolvedValue({
      status: 'ok',
      data: null,
    })
    commandMocks.startSessionsWatcher.mockResolvedValue({
      status: 'ok',
      data: null,
    })
    commandMocks.stopSessionsWatcher.mockResolvedValue({
      status: 'ok',
      data: null,
    })
  })

  it('displays total tokens including cache tokens and cache hit rate in session list', async () => {
    render(<SessionsPage />)

    await waitFor(() => {
      expect(screen.getByText('Optimize cache stats')).toBeInTheDocument()
    })

    // Total = 1,814,556 + 912,643 + 11,775,460 + 143,308 = 14,645,967 -> 14.6M
    expect(screen.getByText('14.6M tokens')).toBeInTheDocument()
    // Cache hit rate = 11,775,460 / 14,502,659 = 81.2%
    expect(screen.getByText('Cache 81.2%')).toBeInTheDocument()

    // Session with cache-only tokens is kept even though inputTokens + outputTokens === 0
    expect(screen.getByText('5.0K tokens')).toBeInTheDocument()
    expect(screen.getByText('Cache 100.0%')).toBeInTheDocument()
    // Truly empty "New Session" is hidden by default
    expect(screen.queryByText('0 tokens')).not.toBeInTheDocument()
  })

  it('renders detailed token breakdown, cache hit rate, and inclusive subagent stats when a session is selected', async () => {
    const user = userEvent.setup()
    render(<SessionsPage />)

    await waitFor(() => {
      expect(screen.getByText('Optimize cache stats')).toBeInTheDocument()
    })

    await user.click(screen.getByText('Optimize cache stats'))

    const statsCard = await screen.findByTestId('session-token-stats')
    expect(
      within(statsCard).getByTestId('session-cache-hit-badge')
    ).toHaveTextContent('Cache Hit 81.2%')
    expect(within(statsCard).getByText('14.6M')).toBeInTheDocument()
    expect(within(statsCard).getByText('14.5M')).toBeInTheDocument()
    expect(within(statsCard).getByText('143.3K')).toBeInTheDocument()
    expect(within(statsCard).getByText('119.3K')).toBeInTheDocument()
    expect(within(statsCard).getByText('11.8M')).toBeInTheDocument()
    expect(within(statsCard).getByText('912.6K')).toBeInTheDocument()
    expect(within(statsCard).getByText('1.8M')).toBeInTheDocument()

    const inclusiveRow = within(statsCard).getByTestId(
      'session-inclusive-token-stats'
    )
    expect(inclusiveRow).toHaveTextContent('Incl. Subagents')
    expect(inclusiveRow).toHaveTextContent('18.2M')
    expect(inclusiveRow).toHaveTextContent('Cache 83.3%')
  })

  it('handles sessions with zero tokens cleanly without NaN cache rate', async () => {
    commandMocks.getSessionDetail.mockResolvedValue({
      status: 'ok',
      data: {
        ...sampleDetail,
        tokenUsage: {
          inputTokens: 0,
          outputTokens: 0,
          cacheCreationTokens: 0,
          cacheReadTokens: 0,
          thinkingTokens: 0,
        },
        inclusiveTokenUsage: null,
      },
    })

    const user = userEvent.setup()
    render(<SessionsPage />)

    await waitFor(() => {
      expect(screen.getByText('Optimize cache stats')).toBeInTheDocument()
    })
    await user.click(screen.getByText('Optimize cache stats'))

    const statsCard = await screen.findByTestId('session-token-stats')
    expect(
      within(statsCard).getByTestId('session-cache-hit-badge')
    ).toHaveTextContent('Cache Hit —')
    expect(
      within(statsCard).queryByTestId('session-inclusive-token-stats')
    ).not.toBeInTheDocument()
  })
})
