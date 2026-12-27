import { beforeEach, describe, expect, it, vi } from 'vitest'
import userEvent from '@testing-library/user-event'

const { commandMocks } = vi.hoisted(() => ({
  commandMocks: {
    listAntigravitySessionsPage: vi.fn(),
    getAntigravitySessionDetail: vi.fn(),
    startAntigravitySessionsWatcher: vi.fn().mockResolvedValue({
      status: 'ok',
      data: null,
    }),
    stopAntigravitySessionsWatcher: vi.fn().mockResolvedValue({
      status: 'ok',
      data: null,
    }),
    getAgyLaunchCommand: vi.fn(),
    launchAgy: vi.fn(),
  },
}))

vi.mock('@/lib/bindings', () => ({
  commands: commandMocks,
}))

vi.mock('@tauri-apps/api/event', () => ({
  listen: vi.fn().mockResolvedValue(() => undefined),
}))

vi.mock('streamdown', () => ({
  Streamdown: ({ children }: { children: string }) => (
    <div data-testid="streamdown">{children}</div>
  ),
}))

import { render, screen } from '@/test/test-utils'
import { AntigravitySessionsPage } from './AntigravitySessionsPage'

const cliSummary = {
  id: 'cli-1',
  title: 'CLI Refactor',
  preview: '',
  source: 'cli',
  project: '/Users/dev/app',
  projectId: 'default-cli-project',
  status: 'idle',
  stepCount: 4,
  model: 'gemini-4-neon-high',
  modifiedAt: 1700000000000,
  lastUserInputAt: 1700000000000,
  tokenUsage: {
    inputTokens: 1200,
    outputTokens: 300,
    cacheCreationTokens: 0,
    cacheReadTokens: 600,
    thinkingTokens: 0,
  },
  nestingDepth: 0,
  hasTranscript: true,
}

const desktopSummary = {
  ...cliSummary,
  id: 'desk-1',
  title: 'Desktop PRD',
  source: 'desktop',
}

describe('AntigravitySessionsPage', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    commandMocks.listAntigravitySessionsPage.mockResolvedValue({
      status: 'ok',
      data: {
        items: [cliSummary, desktopSummary],
        total: 2,
        nextOffset: 2,
        hasMore: false,
      },
    })
    commandMocks.getAntigravitySessionDetail.mockResolvedValue({
      status: 'ok',
      data: {
        summary: cliSummary,
        messages: [
          {
            id: 'step-0',
            stepIndex: 0,
            role: 'user',
            content: [{ type: 'text', text: 'Refactor module' }],
            timestamp: '2026-12-14T07:00:00Z',
          },
          {
            id: 'step-1',
            stepIndex: 1,
            role: 'assistant',
            model: 'gemini-4-neon-high',
            content: [
              { type: 'thinking', thinking: 'Planning steps' },
              { type: 'text', text: 'Refactored cleanly.' },
            ],
            timestamp: '2026-12-14T07:00:05Z',
          },
        ],
      },
    })
  })

  it('lists CLI & Desktop sessions, filters by source, and renders transcript', async () => {
    const user = userEvent.setup({ delay: null })
    render(<AntigravitySessionsPage />)

    expect(await screen.findByText('CLI Refactor')).toBeInTheDocument()
    expect(screen.getByText('Desktop PRD')).toBeInTheDocument()

    await user.click(screen.getByRole('button', { name: 'Desktop' }))
    expect(screen.queryByText('CLI Refactor')).not.toBeInTheDocument()
    expect(screen.getByText('Desktop PRD')).toBeInTheDocument()

    await user.click(screen.getByRole('button', { name: /All|全部/ }))
    await user.click(screen.getByText('CLI Refactor'))

    expect(await screen.findByText('Refactored cleanly.')).toBeInTheDocument()
    expect(commandMocks.getAntigravitySessionDetail).toHaveBeenCalledTimes(1)

    // Switching to another session and back uses the frontend LRU cache (no repeat IPC).
    commandMocks.getAntigravitySessionDetail.mockResolvedValueOnce({
      status: 'ok',
      data: {
        summary: desktopSummary,
        messages: [
          {
            id: 'd-0',
            stepIndex: 0,
            role: 'user',
            content: [{ type: 'text', text: 'Draft PRD' }],
            timestamp: '2026-12-14T08:00:00Z',
          },
        ],
      },
    })
    await user.click(screen.getByText('Desktop PRD'))
    expect(await screen.findByText('Draft PRD')).toBeInTheDocument()
    expect(commandMocks.getAntigravitySessionDetail).toHaveBeenCalledTimes(2)

    await user.click(screen.getByText('CLI Refactor'))
    expect(await screen.findByText('Refactored cleanly.')).toBeInTheDocument()
    expect(commandMocks.getAntigravitySessionDetail).toHaveBeenCalledTimes(2)
  })

  it('hides intermediate tool-only steps by default while keeping subagent reports visible', async () => {
    const user = userEvent.setup({ delay: null })
    commandMocks.getAntigravitySessionDetail.mockResolvedValueOnce({
      status: 'ok',
      data: {
        summary: desktopSummary,
        messages: [
          {
            id: 'step-0',
            stepIndex: 0,
            role: 'user',
            content: [{ type: 'text', text: 'Analyze architecture' }],
            timestamp: '2026-12-14T08:00:00Z',
          },
          {
            id: 'step-1',
            stepIndex: 1,
            role: 'assistant',
            model: 'gemini-carbon-high',
            content: [
              { type: 'thinking', thinking: 'Reading files' },
              { type: 'tool_use', text: 'read_file(Path=src/main.rs)' },
            ],
            timestamp: '2026-12-14T08:00:02Z',
          },
          {
            id: 'step-2',
            stepIndex: 2,
            role: 'subagent',
            model: '97a90273',
            content: [{ type: 'text', text: 'Subagent findings complete.' }],
            timestamp: '2026-12-14T08:00:10Z',
          },
          {
            id: 'step-3',
            stepIndex: 3,
            role: 'assistant',
            model: 'gemini-carbon-high',
            content: [{ type: 'text', text: 'Final architecture report.' }],
            timestamp: '2026-12-14T08:00:15Z',
          },
        ],
      },
    })

    render(<AntigravitySessionsPage />)
    await user.click(await screen.findByText('Desktop PRD'))

    expect(
      await screen.findByText('Final architecture report.')
    ).toBeInTheDocument()
    expect(screen.getByText('Subagent findings complete.')).toBeInTheDocument()
    expect(
      screen.queryByText('read_file(Path=src/main.rs)')
    ).not.toBeInTheDocument()

    // Clicking the intermediate tool-steps button (showing count "1") reveals step-1.
    await user.click(screen.getByRole('button', { name: '1' }))
    expect(
      await screen.findByText('read_file(Path=src/main.rs)')
    ).toBeInTheDocument()
  })
})
