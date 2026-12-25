import { beforeEach, describe, expect, it, vi } from 'vitest'
import userEvent from '@testing-library/user-event'

const { saveMock, writeTextFileMock, writeClipboardMock } = vi.hoisted(() => ({
  saveMock: vi.fn(),
  writeTextFileMock: vi.fn(),
  writeClipboardMock: vi.fn(),
}))

vi.mock('@tauri-apps/plugin-dialog', () => ({
  save: saveMock,
}))

vi.mock('@tauri-apps/plugin-fs', () => ({
  writeTextFile: writeTextFileMock,
}))

vi.mock('@tauri-apps/plugin-clipboard-manager', () => ({
  writeText: writeClipboardMock,
}))

vi.mock('streamdown', () => ({
  Streamdown: ({ children }: { children: string }) => (
    <div data-testid="streamdown-preview">{children}</div>
  ),
}))

import { render, screen, waitFor } from '@/test/test-utils'
import { normalizeDroidSessionDetail } from '@/lib/session-export'
import { SingleSessionExportDialog } from './SingleSessionExportDialog'

const sampleSession = normalizeDroidSessionDetail({
  id: 'sess-export-1',
  title: 'Export Feature Test',
  project: '-work-app',
  model: 'claude-sonnet-4-5',
  cwd: '/work/app',
  modifiedAt: 1_766_630_400_000,
  tokenUsage: {
    inputTokens: 500,
    outputTokens: 300,
    cacheCreationTokens: 0,
    cacheReadTokens: 0,
    thinkingTokens: 0,
  },
  inclusiveTokenUsage: null,
  messages: [
    {
      id: 'm1',
      role: 'user',
      content: [{ type: 'text', text: 'Turn one user prompt' }],
      timestamp: '2026-12-25T01:00:00Z',
    },
    {
      id: 'm2',
      role: 'assistant',
      content: [
        { type: 'thinking', thinking: 'Hidden by default thinking' },
        { type: 'text', text: 'Turn one assistant reply' },
      ],
      timestamp: '2026-12-25T01:00:05Z',
    },
    {
      id: 'm3',
      role: 'user',
      content: [{ type: 'text', text: 'Turn two user prompt special-keyword' }],
      timestamp: '2026-12-25T01:05:00Z',
    },
    {
      id: 'm4',
      role: 'assistant',
      content: [{ type: 'text', text: 'Turn two assistant reply' }],
      timestamp: '2026-12-25T01:05:10Z',
    },
  ],
})

describe('SingleSessionExportDialog', () => {
  beforeEach(() => {
    saveMock.mockReset()
    writeTextFileMock.mockReset()
    writeClipboardMock.mockReset()
  })

  it('defaults to timestamps-only, focuses selected turns, renders split preview, and exports .md', async () => {
    const user = userEvent.setup()
    const onOpenChange = vi.fn()
    saveMock.mockResolvedValue('/tmp/exported-session.md')
    writeTextFileMock.mockResolvedValue(undefined)

    render(
      <SingleSessionExportDialog
        open
        onOpenChange={onOpenChange}
        session={sampleSession}
      />
    )

    // Verify default content checkboxes: only Timestamps is checked
    expect(
      screen.getByRole('checkbox', { name: /Metadata & Tokens|头部元信息/ })
    ).not.toBeChecked()
    expect(
      screen.getByRole('checkbox', { name: /^Thinking$|^思考过程$/ })
    ).not.toBeChecked()
    expect(
      screen.getByRole('checkbox', { name: /Tool Calls & Outputs|工具调用/ })
    ).not.toBeChecked()
    expect(
      screen.getByRole('checkbox', { name: /Timestamps|时间戳/ })
    ).toBeChecked()

    // Initially all 4 messages are selected
    expect(screen.getByText(/4\/4/)).toBeInTheDocument()

    // Click "Last 1T" preset -> selects Turn 2 (messages #3 and #4) and focuses #3
    await user.click(screen.getByRole('button', { name: /Last 1T|最近 1 轮/ }))
    expect(screen.getByText(/2\/4/)).toBeInTheDocument()

    await waitFor(() => {
      const targetRow = document.querySelector('[data-export-msg-index="2"]')
      expect(document.activeElement).toBe(targetRow)
    })

    // Open Markdown Preview tab -> shows both raw <pre> and rendered Streamdown in Split view
    await user.click(
      screen.getByRole('tab', { name: /Markdown Preview|Markdown 预览/ })
    )
    expect(await screen.findByTestId('streamdown-preview')).toHaveTextContent(
      'Turn two assistant reply'
    )

    // Switch sort order to Newest -> Oldest
    await user.click(
      screen.getByRole('button', { name: /Newest → Oldest|倒序/ })
    )

    // Export .md file
    await user.click(
      screen.getByRole('button', { name: /Export \.md|导出 \.md/ })
    )

    await waitFor(() => {
      expect(saveMock).toHaveBeenCalledTimes(1)
      expect(writeTextFileMock).toHaveBeenCalledTimes(1)
    })

    const [writtenPath, writtenMd] = writeTextFileMock.mock.calls[0] as [
      string,
      string,
    ]
    expect(writtenPath).toBe('/tmp/exported-session.md')
    expect(writtenMd).toContain('# Export Feature Test')
    // Metadata & Thinking unchecked by default
    expect(writtenMd).not.toContain('- **Client**:')
    expect(writtenMd).not.toContain('Hidden by default thinking')
    expect(writtenMd).not.toContain('Turn one user prompt')
    // Reverse order: #4 appears before #3, with timestamps included
    expect(writtenMd.indexOf('## #4 · Assistant (')).toBeLessThan(
      writtenMd.indexOf('## #3 · User (')
    )
    expect(onOpenChange).toHaveBeenCalledWith(false)
  })
})
