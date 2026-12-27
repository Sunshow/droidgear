import { describe, expect, it } from 'vitest'
import {
  filterSessionMessages,
  getIndicesForRecentMessages,
  getIndicesForRecentTurns,
  makeCodeFence,
  normalizeAntigravitySessionDetail,
  normalizeCodexSessionDetail,
  normalizeDroidSessionDetail,
  normalizeHermesSessionDetail,
  normalizeMinimaxSessionDetail,
  normalizeOmpSessionDetail,
  normalizePiSessionDetail,
  renderSessionMarkdown,
  suggestSessionFilename,
  type SingleSessionFilterOptions,
} from './session-export'

const defaultFilters: SingleSessionFilterOptions = {
  keyword: '',
  roles: [],
  onlyActive: true,
  includeThinking: true,
  includeTools: true,
}

describe('session-export utilities', () => {
  const sampleDroidDetail = {
    id: 'abcd1234-5678-90ef',
    title: 'Fix auth / token: bug?',
    project: '-Users-demo-app',
    model: 'claude-sonnet-4-5',
    cwd: '/Users/demo/app',
    modifiedAt: 1_766_630_400_000,
    tokenUsage: {
      inputTokens: 1200,
      outputTokens: 800,
      cacheCreationTokens: 300,
      cacheReadTokens: 2700,
      thinkingTokens: 150,
    },
    inclusiveTokenUsage: null,
    messages: [
      {
        id: 'm1',
        role: 'user',
        content: [{ type: 'text', text: 'Explain auth refresh' }],
        timestamp: '2026-12-25T02:00:00Z',
      },
      {
        id: 'm2',
        role: 'assistant',
        content: [
          { type: 'thinking', thinking: 'Inspecting refresh flow' },
          { type: 'text', text: 'Refresh uses a shared mutex.' },
        ],
        timestamp: '2026-12-25T02:00:05Z',
      },
      {
        id: 'm3',
        role: 'user',
        content: [{ type: 'text', text: 'Add markdown export' }],
        timestamp: '2026-12-25T02:01:00Z',
      },
      {
        id: 'm4',
        role: 'assistant',
        content: [
          { type: 'text', text: 'Export is ready with ```ts``` code.' },
        ],
        timestamp: '2026-12-25T02:01:10Z',
      },
    ],
  }

  it('assigns turn numbers and selects recent turns accurately', () => {
    const normalized = normalizeDroidSessionDetail(sampleDroidDetail)
    expect(normalized.totalTurns).toBe(2)
    expect(normalized.messages.map(m => m.turnIndex)).toEqual([1, 1, 2, 2])

    expect(getIndicesForRecentTurns(normalized, 1, defaultFilters)).toEqual([
      2, 3,
    ])
    expect(getIndicesForRecentTurns(normalized, 2, defaultFilters)).toEqual([
      0, 1, 2, 3,
    ])
    expect(getIndicesForRecentMessages(normalized, 3, defaultFilters)).toEqual([
      1, 2, 3,
    ])
  })

  it('filters by keyword, role, content blocks, and renders sorted Markdown', () => {
    const normalized = normalizeDroidSessionDetail(sampleDroidDetail)

    const authOnly = filterSessionMessages(normalized, {
      ...defaultFilters,
      keyword: 'refresh',
    })
    expect(authOnly.map(m => m.index)).toEqual([0, 1])

    // Keyword inside thinking should stop matching when includeThinking is false
    const thinkingMatch = filterSessionMessages(normalized, {
      ...defaultFilters,
      keyword: 'Inspecting',
      includeThinking: false,
    })
    expect(thinkingMatch).toHaveLength(0)

    const md = renderSessionMarkdown(normalized, {
      ...defaultFilters,
      includeThinking: false,
      selectedIndices: new Set([0, 1, 3]),
      sortOrder: 'desc',
      includeMetadata: true,
      includeTimestamps: true,
    })

    expect(md).toContain('# Fix auth / token: bug?')
    expect(md).toContain('- **Client**: Droid')
    expect(md).toContain('- **Exported Messages**: 3 / 4 (Newest → Oldest)')
    expect(md).not.toContain('<summary>Thinking</summary>')

    const pos4 = md.indexOf('## #4 · Assistant')
    const pos2 = md.indexOf('## #2 · Assistant')
    const pos1 = md.indexOf('## #1 · User')
    expect(pos4).toBeGreaterThan(-1)
    expect(pos2).toBeGreaterThan(pos4)
    expect(pos1).toBeGreaterThan(pos2)
  })

  it('honors Codex custom summary title override and inputIncludesCache', () => {
    const normalized = normalizeCodexSessionDetail(
      {
        id: 'codex-1',
        title: 'First prompt raw text',
        cwd: '/repo',
        model: 'gpt-5',
        modelProvider: 'openai',
        modifiedAt: 1_766_630_400_000,
        tokenUsage: {
          inputTokens: 1000,
          outputTokens: 200,
          cacheCreationTokens: 0,
          cacheReadTokens: 600,
          reasoningTokens: 50,
          totalTokens: 1200,
        },
        messages: [],
      },
      { title: 'Renamed Codex Thread' }
    )
    expect(normalized.title).toBe('Renamed Codex Thread')
    expect(normalized.tokenStats.totalInputTokens).toBe(1000)
    expect(normalized.tokenStats.inputTokens).toBe(400)
  })

  it('filters inactive branch / compacted messages in Pi, OMP, and Hermes', () => {
    const pi = normalizePiSessionDetail({
      summary: {
        id: 'pi-1',
        title: 'Pi Branching',
        project: '/proj',
        model: 'claude-4',
        modelProvider: 'anthropic',
        modifiedAt: 1_766_630_400_000,
        messageCount: 2,
        tokenUsage: {
          inputTokens: 100,
          outputTokens: 50,
          cacheReadTokens: 0,
          cacheCreationTokens: 0,
          reasoningTokens: 0,
          totalTokens: 150,
          cost: 0.01,
        },
        path: '/sessions/pi-1.jsonl',
      },
      messages: [
        {
          id: '1',
          role: 'user',
          content: [{ type: 'text', text: 'Active msg' }],
          timestamp: '',
          isActiveBranch: true,
        },
        {
          id: '2',
          role: 'assistant',
          content: [{ type: 'text', text: 'Abandoned branch' }],
          timestamp: '',
          isActiveBranch: false,
        },
      ],
    })

    expect(filterSessionMessages(pi, defaultFilters)).toHaveLength(1)
    expect(
      filterSessionMessages(pi, { ...defaultFilters, onlyActive: false })
    ).toHaveLength(2)

    const omp = normalizeOmpSessionDetail({
      summary: {
        ...pi.messages,
        ...pi,
        path: '/omp.jsonl',
        messageCount: 1,
        tokenUsage: {
          inputTokens: 10,
          outputTokens: 10,
          cacheReadTokens: 0,
          cacheCreationTokens: 0,
          reasoningTokens: 0,
          totalTokens: 20,
          cost: 0,
        },
      },
      messages: [
        {
          id: 'o1',
          role: 'toolResult',
          content: [{ type: 'text', text: 'stdout line' }],
          timestamp: '',
          isActiveBranch: true,
        },
      ],
      usageBreakdown: [],
    })
    expect(omp.messages[0]?.role).toBe('tool')
    expect(
      filterSessionMessages(omp, { ...defaultFilters, includeTools: false })
    ).toHaveLength(0)

    const hermes = normalizeHermesSessionDetail({
      summary: {
        id: 'h-1',
        title: 'Hermes Chat',
        source: 'cli',
        model: 'deepseek-chat',
        modelProvider: 'deepseek',
        project: '/proj',
        startedAt: 1000,
        modifiedAt: 2000,
        messageCount: 1,
        toolCallCount: 0,
        tokenUsage: {
          inputTokens: 10,
          outputTokens: 20,
          cacheReadTokens: 0,
          cacheCreationTokens: 0,
          reasoningTokens: 0,
          totalTokens: 30,
          cost: 0,
        },
        pinned: false,
        archived: false,
        profile: 'default',
      },
      messages: [
        {
          id: 'hm1',
          role: 'tool',
          toolName: 'bash',
          content: [{ type: 'text', text: 'ok' }],
          timestamp: '',
          isActive: false,
        },
      ],
      usageBreakdown: [],
    })
    expect(filterSessionMessages(hermes, defaultFilters)).toHaveLength(0)
  })

  it('renders MiniMax and Antigravity structured tool calls & outputs with dynamic fences', () => {
    const minimax = normalizeMinimaxSessionDetail({
      summary: {
        id: 'mm-1',
        title: 'MiniMax Run',
        model: 'MiniMax-M1',
        createdAt: 1000,
        modifiedAt: 2000,
        messageCount: 2,
        tokenUsage: {
          inputTokens: 50,
          outputTokens: 50,
          cacheCreationTokens: 0,
          cacheReadTokens: 0,
          thinkingTokens: 0,
        },
        cost: 0.005,
        path: '/mm/1',
      },
      messages: [
        {
          id: '1',
          role: 'assistant',
          timestamp: '',
          content: [
            {
              type: 'toolCall',
              toolName: 'write_file',
              toolCallId: 'call_1',
              argumentsPreview: '{"content": "```md\\nhello\\n```"}',
              truncated: true,
            },
          ],
        },
      ],
    })

    const md = renderSessionMarkdown(minimax, {
      ...defaultFilters,
      selectedIndices: new Set([0]),
      sortOrder: 'asc',
      includeMetadata: true,
      includeTimestamps: false,
    })
    expect(md).toContain('**Tool Call**: `write_file` (`call_1`) *(truncated)*')
    expect(md).toContain('````json')

    const agy = normalizeAntigravitySessionDetail({
      summary: {
        id: 'agy-1',
        title: 'Antigravity CLI',
        preview: '',
        source: 'cli',
        project: '/workspace',
        projectId: 'ws1',
        status: 'done',
        stepCount: 1,
        model: 'gemini-pro',
        modifiedAt: 2000,
        lastUserInputAt: 2000,
        tokenUsage: {
          inputTokens: 0,
          outputTokens: 0,
          cacheCreationTokens: 0,
          cacheReadTokens: 0,
          thinkingTokens: 0,
        },
        nestingDepth: 0,
        hasTranscript: true,
      },
      messages: [
        {
          id: 's1',
          stepIndex: 1,
          role: 'tool',
          content: [{ type: 'tool_result', text: 'exit output' }],
          timestamp: '',
          exitCode: 1,
        },
      ],
    })
    const agyMd = renderSessionMarkdown(agy, {
      ...defaultFilters,
      selectedIndices: new Set([0]),
      sortOrder: 'asc',
      includeMetadata: false,
      includeTimestamps: false,
    })
    expect(agyMd).toContain('Tool Output (exit 1)')

    const agyWithSubagent = normalizeAntigravitySessionDetail({
      summary: agy.id
        ? {
            id: 'agy-2',
            title: 'Antigravity Subagent Flow',
            preview: '',
            source: 'desktop',
            project: '/workspace',
            projectId: 'ws1',
            status: 'idle',
            stepCount: 3,
            model: 'gemini-carbon-high',
            modifiedAt: 2000,
            lastUserInputAt: 2000,
            tokenUsage: {
              inputTokens: 0,
              outputTokens: 0,
              cacheCreationTokens: 0,
              cacheReadTokens: 0,
              thinkingTokens: 0,
            },
            nestingDepth: 0,
            hasTranscript: true,
          }
        : (null as never),
      messages: [
        {
          id: 's0',
          stepIndex: 0,
          role: 'user',
          content: [{ type: 'text', text: 'Audit codebase' }],
          timestamp: '',
        },
        {
          id: 's1',
          stepIndex: 1,
          role: 'subagent',
          model: '97a90273',
          content: [{ type: 'text', text: 'Subagent audit report body.' }],
          timestamp: '',
        },
        {
          id: 's2',
          stepIndex: 2,
          role: 'assistant',
          model: 'gemini-carbon-high',
          content: [{ type: 'text', text: 'Consolidated audit complete.' }],
          timestamp: '',
        },
      ],
    })
    expect(agyWithSubagent.totalTurns).toBe(1)
    const subMd = renderSessionMarkdown(agyWithSubagent, {
      keyword: '',
      roles: [],
      onlyActive: true,
      includeThinking: false,
      includeTools: false,
      selectedIndices: new Set([0, 1, 2]),
      sortOrder: 'asc',
      includeMetadata: false,
      includeTimestamps: false,
    })
    expect(subMd).toContain('## #2 · Subagent · `97a90273`')
    expect(subMd).toContain('Subagent audit report body.')
  })

  it('escapes backtick fences and sanitizes filenames', () => {
    expect(makeCodeFence('plain')).toBe('```')
    expect(makeCodeFence('nested ```` fence')).toBe('`````')

    const name = suggestSessionFilename({
      tool: 'droid',
      id: 'abcd1234-9999',
      title: 'Fix: a/b\\c*d?e"f<g>h|i',
      modifiedAt: 1_766_630_400_000,
    })
    expect(name).toMatch(
      /^\d{4}-\d{2}-\d{2}_Fix-a-b-c-d-e-f-g-h-i_abcd1234\.md$/
    )
  })
})
