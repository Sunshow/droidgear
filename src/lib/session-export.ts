import type {
  AntigravitySessionDetail,
  AntigravitySessionSummary,
  CodexContentBlock,
  CodexSessionDetail,
  CodexSessionSummary,
  ContentBlock,
  DshSessionDetail,
  DshSessionSummary,
  HermesSessionDetail,
  HermesSessionSummary,
  MinimaxSessionDetail,
  MinimaxSessionSummary,
  OmpSessionDetail,
  OmpSessionSummary,
  PiSessionDetail,
  PiSessionSummary,
  SessionDetail,
  SessionSummary,
  SessionUsageBreakdown,
} from '@/lib/bindings'
import {
  computeTokenStats,
  formatCompactTokens,
  formatSessionCost,
  type ComputedTokenStats,
  type SessionTokenUsageInput,
} from '@/lib/session-tokens'

export type SessionExportTool =
  | 'droid'
  | 'codex'
  | 'pi'
  | 'dsh'
  | 'omp'
  | 'hermes'
  | 'minimax'
  | 'antigravity'

export type SessionExportSortOrder = 'asc' | 'desc'

export type SessionExportRole = 'user' | 'assistant' | 'tool' | 'system'

export const SESSION_TOOL_LABELS: Record<SessionExportTool, string> = {
  droid: 'Droid',
  codex: 'Codex',
  pi: 'Pi',
  dsh: 'DSH',
  omp: 'OMP',
  hermes: 'Hermes',
  minimax: 'MiniMax',
  antigravity: 'Antigravity',
}

export type NormalizedExportBlock =
  | { kind: 'text'; text: string }
  | { kind: 'thinking'; thinking: string }
  | {
      kind: 'tool_call'
      name: string
      callId?: string
      args?: string
      isError: boolean
      truncated: boolean
    }
  | {
      kind: 'tool_result'
      text: string
      exitCode?: number | null
      isError: boolean
      truncated: boolean
    }
  | { kind: 'image'; label: string }

export interface NormalizedExportMessage {
  /** 0-based index in the original transcript */
  index: number
  /** 1-based conversation turn number */
  turnIndex: number
  id: string
  role: SessionExportRole
  rawRole: string
  timestamp: string
  model?: string
  toolName?: string
  exitCode?: number | null
  isError: boolean
  isActive: boolean
  blocks: NormalizedExportBlock[]
  hasThinking: boolean
  hasTools: boolean
  previewText: string
}

export interface NormalizedExportSession {
  tool: SessionExportTool
  toolLabel: string
  id: string
  title: string
  project: string
  model: string
  modelProvider: string
  source: string
  modifiedAt: number
  tokenStats: ComputedTokenStats
  inclusiveTokenStats: ComputedTokenStats | null
  cost: number | null
  usageBreakdown: SessionUsageBreakdown[]
  messages: NormalizedExportMessage[]
  totalTurns: number
}

export interface SingleSessionFilterOptions {
  keyword: string
  roles: SessionExportRole[]
  onlyActive: boolean
  includeThinking: boolean
  includeTools: boolean
}

export interface SingleSessionRenderOptions extends SingleSessionFilterOptions {
  selectedIndices: ReadonlySet<number>
  sortOrder: SessionExportSortOrder
  includeMetadata: boolean
  includeTimestamps: boolean
}

export interface NormalizedBatchSessionItem {
  tool: SessionExportTool
  /** Unique identifier in React lists */
  uid: string
  /** Lookup key passed to backend (`path` or `id`) */
  key: string
  id: string
  title: string
  project: string
  model: string
  modelProvider: string
  source: string
  modifiedAt: number
  messageCount?: number
  tokenStats: ComputedTokenStats
  isEmptySession: boolean
  searchText: string
}

export function normalizeRole(rawRole: string): SessionExportRole {
  const trimmed = rawRole.trim()
  if (trimmed === 'user') return 'user'
  if (trimmed === 'assistant') return 'assistant'
  if (
    trimmed === 'tool' ||
    trimmed === 'toolResult' ||
    trimmed === 'tool_result'
  ) {
    return 'tool'
  }
  return 'system'
}

export function getRoleHeadingLabel(
  role: SessionExportRole,
  rawRole: string
): string {
  switch (role) {
    case 'user':
      return 'User'
    case 'assistant':
      return 'Assistant'
    case 'tool':
      return 'Tool Result'
    case 'system': {
      const trimmed = rawRole.trim()
      if (trimmed === 'error') return 'Error'
      if (trimmed === 'checkpoint') return 'Checkpoint'
      if (trimmed === 'subagent') return 'Subagent'
      return 'System'
    }
  }
}

function buildPreviewText(blocks: NormalizedExportBlock[]): string {
  let fallbackThinking = ''
  for (const block of blocks) {
    switch (block.kind) {
      case 'text': {
        const t = block.text.trim()
        if (t) return collapseWhitespace(t, 160)
        break
      }
      case 'tool_call': {
        const prefix = `[tool: ${block.name}]`
        const suffix = block.args?.trim() ? ` ${block.args.trim()}` : ''
        return collapseWhitespace(`${prefix}${suffix}`, 160)
      }
      case 'tool_result': {
        const t = block.text.trim()
        if (t) return collapseWhitespace(t, 160)
        break
      }
      case 'thinking': {
        if (!fallbackThinking && block.thinking.trim()) {
          fallbackThinking = `[thinking] ${block.thinking.trim()}`
        }
        break
      }
      case 'image':
        return collapseWhitespace(block.label, 160)
    }
  }
  return fallbackThinking ? collapseWhitespace(fallbackThinking, 160) : ''
}

function collapseWhitespace(text: string, maxChars: number): string {
  const collapsed = text.replace(/\s+/g, ' ').trim()
  if (collapsed.length <= maxChars) return collapsed
  return `${collapsed.slice(0, Math.max(0, maxChars - 1))}…`
}

function convertSharedBlocks(
  rawRole: string,
  content: readonly (ContentBlock | CodexContentBlock)[],
  exitCode?: number | null
): NormalizedExportBlock[] {
  const role = normalizeRole(rawRole)
  const blocks: NormalizedExportBlock[] = []
  for (const block of content) {
    if (block.type === 'thinking') {
      const thinking = block.thinking?.trim()
      if (thinking && block.thinking) {
        blocks.push({ kind: 'thinking', thinking: block.thinking })
      }
      continue
    }
    if (block.type === 'toolCall' || block.type === 'tool_use') {
      const text = block.text?.trim()
      if (text) {
        blocks.push({
          kind: 'tool_call',
          name: text,
          isError: false,
          truncated: false,
        })
      }
      continue
    }
    if (block.type === 'tool_result') {
      if (block.text != null) {
        blocks.push({
          kind: 'tool_result',
          text: block.text,
          exitCode,
          isError: exitCode != null && exitCode !== 0,
          truncated: false,
        })
      }
      continue
    }
    if (block.type === 'image') {
      blocks.push({
        kind: 'image',
        label: block.text?.trim() || '[Image]',
      })
      continue
    }
    if (block.text) {
      if (role === 'tool') {
        blocks.push({
          kind: 'tool_result',
          text: block.text,
          exitCode,
          isError: exitCode != null && exitCode !== 0,
          truncated: false,
        })
      } else {
        blocks.push({ kind: 'text', text: block.text })
      }
    }
  }
  return blocks
}

function finalizeMessages(
  drafts: Omit<
    NormalizedExportMessage,
    'index' | 'turnIndex' | 'hasThinking' | 'hasTools' | 'previewText'
  >[]
): { messages: NormalizedExportMessage[]; totalTurns: number } {
  const messages: NormalizedExportMessage[] = drafts.map((d, index) => ({
    ...d,
    index,
    turnIndex: 1,
    hasThinking: d.blocks.some(
      b => b.kind === 'thinking' && b.thinking.trim().length > 0
    ),
    hasTools:
      d.role === 'tool' ||
      d.blocks.some(b => b.kind === 'tool_call' || b.kind === 'tool_result'),
    previewText: buildPreviewText(d.blocks),
  }))

  if (messages.length === 0) {
    return { messages, totalTurns: 0 }
  }

  const hasAnyUser = messages.some(m => m.role === 'user')
  if (!hasAnyUser) {
    messages.forEach((m, i) => {
      m.turnIndex = i + 1
    })
    return { messages, totalTurns: messages.length }
  }

  let currentTurn = 1
  let seenFirstUser = false
  for (const msg of messages) {
    if (msg.role === 'user') {
      if (seenFirstUser) {
        currentTurn += 1
      } else {
        seenFirstUser = true
      }
    }
    msg.turnIndex = currentTurn
  }

  return { messages, totalTurns: currentTurn }
}

export function normalizeDroidSessionDetail(
  detail: SessionDetail,
  summaryOverride?: Pick<SessionSummary, 'title'> | null
): NormalizedExportSession {
  const { messages, totalTurns } = finalizeMessages(
    detail.messages.map(m => ({
      id: m.id,
      role: normalizeRole(m.role),
      rawRole: m.role,
      timestamp: m.timestamp,
      isError: false,
      isActive: true,
      blocks: convertSharedBlocks(m.role, m.content),
    }))
  )
  return {
    tool: 'droid',
    toolLabel: SESSION_TOOL_LABELS.droid,
    id: detail.id,
    title: summaryOverride?.title?.trim() || detail.title,
    project: detail.cwd || detail.project,
    model: detail.model,
    modelProvider: '',
    source: '',
    modifiedAt: detail.modifiedAt,
    tokenStats: computeTokenStats(detail.tokenUsage),
    inclusiveTokenStats: detail.inclusiveTokenUsage
      ? computeTokenStats(detail.inclusiveTokenUsage)
      : null,
    cost: null,
    usageBreakdown: [],
    messages,
    totalTurns,
  }
}

export function normalizeCodexSessionDetail(
  detail: CodexSessionDetail,
  summaryOverride?: Pick<CodexSessionSummary, 'title'> | null
): NormalizedExportSession {
  const { messages, totalTurns } = finalizeMessages(
    detail.messages.map(m => ({
      id: m.id,
      role: normalizeRole(m.role),
      rawRole: m.role,
      timestamp: m.timestamp,
      isError: false,
      isActive: true,
      blocks: convertSharedBlocks(m.role, m.content),
    }))
  )
  return {
    tool: 'codex',
    toolLabel: SESSION_TOOL_LABELS.codex,
    id: detail.id,
    title: summaryOverride?.title?.trim() || detail.title,
    project: detail.cwd,
    model: detail.model,
    modelProvider: detail.modelProvider,
    source: '',
    modifiedAt: detail.modifiedAt,
    tokenStats: computeTokenStats(detail.tokenUsage, {
      inputIncludesCache: true,
    }),
    inclusiveTokenStats: null,
    cost: null,
    usageBreakdown: [],
    messages,
    totalTurns,
  }
}

export function normalizePiSessionDetail(
  detail: PiSessionDetail
): NormalizedExportSession {
  const { messages, totalTurns } = finalizeMessages(
    detail.messages.map(m => ({
      id: m.id,
      role: normalizeRole(m.role),
      rawRole: m.role,
      timestamp: m.timestamp,
      isError: false,
      isActive: m.isActiveBranch,
      blocks: convertSharedBlocks(m.role, m.content),
    }))
  )
  const s = detail.summary
  return {
    tool: 'pi',
    toolLabel: SESSION_TOOL_LABELS.pi,
    id: s.id,
    title: s.title,
    project: s.project,
    model: s.model,
    modelProvider: s.modelProvider,
    source: '',
    modifiedAt: s.modifiedAt,
    tokenStats: computeTokenStats(s.tokenUsage),
    inclusiveTokenStats: null,
    cost: s.tokenUsage.cost > 0 ? s.tokenUsage.cost : null,
    usageBreakdown: [],
    messages,
    totalTurns,
  }
}

export function normalizeDshSessionDetail(
  detail: DshSessionDetail
): NormalizedExportSession {
  const { messages, totalTurns } = finalizeMessages(
    detail.messages.map(m => ({
      id: m.id,
      role: normalizeRole(m.role),
      rawRole: m.role,
      timestamp: m.timestamp,
      isError: false,
      isActive: true,
      blocks: convertSharedBlocks(m.role, m.content),
    }))
  )
  const s = detail.summary
  return {
    tool: 'dsh',
    toolLabel: SESSION_TOOL_LABELS.dsh,
    id: s.id,
    title: s.title,
    project: s.project,
    model: s.model,
    modelProvider: s.modelProvider,
    source: '',
    modifiedAt: s.modifiedAt,
    tokenStats: computeTokenStats(s.tokenUsage),
    inclusiveTokenStats: null,
    cost: null,
    usageBreakdown: [],
    messages,
    totalTurns,
  }
}

export function normalizeOmpSessionDetail(
  detail: OmpSessionDetail
): NormalizedExportSession {
  const { messages, totalTurns } = finalizeMessages(
    detail.messages.map(m => ({
      id: m.id,
      role: normalizeRole(m.role),
      rawRole: m.role,
      timestamp: m.timestamp,
      isError: false,
      isActive: m.isActiveBranch,
      blocks: convertSharedBlocks(m.role, m.content),
    }))
  )
  const s = detail.summary
  return {
    tool: 'omp',
    toolLabel: SESSION_TOOL_LABELS.omp,
    id: s.id,
    title: s.title,
    project: s.project,
    model: s.model,
    modelProvider: s.modelProvider,
    source: '',
    modifiedAt: s.modifiedAt,
    tokenStats: computeTokenStats(s.tokenUsage),
    inclusiveTokenStats: null,
    cost: s.tokenUsage.cost > 0 ? s.tokenUsage.cost : null,
    usageBreakdown: detail.usageBreakdown,
    messages,
    totalTurns,
  }
}

export function normalizeHermesSessionDetail(
  detail: HermesSessionDetail
): NormalizedExportSession {
  const { messages, totalTurns } = finalizeMessages(
    detail.messages.map(m => ({
      id: m.id,
      role: normalizeRole(m.role),
      rawRole: m.role,
      timestamp: m.timestamp,
      toolName: m.toolName ?? undefined,
      isError: false,
      isActive: m.isActive,
      blocks: convertSharedBlocks(m.role, m.content),
    }))
  )
  const s = detail.summary
  return {
    tool: 'hermes',
    toolLabel: SESSION_TOOL_LABELS.hermes,
    id: s.id,
    title: s.title,
    project: s.project,
    model: s.model,
    modelProvider: s.modelProvider,
    source: s.source,
    modifiedAt: s.modifiedAt,
    tokenStats: computeTokenStats(s.tokenUsage),
    inclusiveTokenStats: null,
    cost: s.tokenUsage.cost > 0 ? s.tokenUsage.cost : null,
    usageBreakdown: detail.usageBreakdown,
    messages,
    totalTurns,
  }
}

export function normalizeMinimaxSessionDetail(
  detail: MinimaxSessionDetail
): NormalizedExportSession {
  const { messages, totalTurns } = finalizeMessages(
    detail.messages.map(m => {
      const role = normalizeRole(m.role)
      const msgError = Boolean(m.isError)
      const blocks: NormalizedExportBlock[] = []
      for (const b of m.content) {
        if (b.type === 'thinking') {
          if (b.thinking?.trim()) {
            blocks.push({ kind: 'thinking', thinking: b.thinking })
          }
        } else if (b.type === 'toolCall') {
          blocks.push({
            kind: 'tool_call',
            name: b.toolName || 'tool',
            callId: b.toolCallId ?? undefined,
            args: b.argumentsPreview ?? undefined,
            isError: Boolean(b.isError),
            truncated: b.truncated,
          })
        } else if (b.text) {
          if (role === 'tool') {
            blocks.push({
              kind: 'tool_result',
              text: b.text,
              isError: Boolean(b.isError ?? msgError),
              truncated: b.truncated,
            })
          } else {
            blocks.push({ kind: 'text', text: b.text })
          }
        }
      }
      return {
        id: m.id,
        role,
        rawRole: m.role,
        timestamp: m.timestamp,
        toolName: m.toolName ?? undefined,
        isError: msgError,
        isActive: true,
        blocks,
      }
    })
  )
  const s = detail.summary
  return {
    tool: 'minimax',
    toolLabel: SESSION_TOOL_LABELS.minimax,
    id: s.id,
    title: s.title,
    project: '',
    model: s.model,
    modelProvider: '',
    source: '',
    modifiedAt: s.modifiedAt,
    tokenStats: computeTokenStats(s.tokenUsage),
    inclusiveTokenStats: null,
    cost: s.cost > 0 ? s.cost : null,
    usageBreakdown: [],
    messages,
    totalTurns,
  }
}

export function normalizeAntigravitySessionDetail(
  detail: AntigravitySessionDetail
): NormalizedExportSession {
  const { messages, totalTurns } = finalizeMessages(
    detail.messages.map(m => ({
      id: m.id,
      role: normalizeRole(m.role),
      rawRole: m.role,
      timestamp: m.timestamp,
      model: m.model ?? undefined,
      exitCode: m.exitCode,
      isError: m.role === 'error' || (m.exitCode != null && m.exitCode !== 0),
      isActive: true,
      blocks: convertSharedBlocks(m.role, m.content, m.exitCode),
    }))
  )
  const s = detail.summary
  return {
    tool: 'antigravity',
    toolLabel: SESSION_TOOL_LABELS.antigravity,
    id: s.id,
    title: s.title,
    project: s.project,
    model: s.model,
    modelProvider: '',
    source: s.source,
    modifiedAt: s.modifiedAt,
    tokenStats: computeTokenStats(s.tokenUsage),
    inclusiveTokenStats: null,
    cost: null,
    usageBreakdown: [],
    messages,
    totalTurns,
  }
}

export function messageHasVisibleContent(
  msg: NormalizedExportMessage,
  includeThinking: boolean,
  includeTools: boolean
): boolean {
  if (msg.role === 'tool' && !includeTools) return false
  return msg.blocks.some(block => {
    switch (block.kind) {
      case 'text':
        return block.text.trim().length > 0
      case 'thinking':
        return includeThinking && block.thinking.trim().length > 0
      case 'tool_call':
      case 'tool_result':
        return includeTools
      case 'image':
        return true
    }
  })
}

function messageMatchesKeyword(
  msg: NormalizedExportMessage,
  needleLower: string,
  includeThinking: boolean,
  includeTools: boolean
): boolean {
  if (msg.model?.toLowerCase().includes(needleLower)) return true
  if (includeTools && msg.toolName?.toLowerCase().includes(needleLower)) {
    return true
  }
  for (const block of msg.blocks) {
    switch (block.kind) {
      case 'text':
        if (block.text.toLowerCase().includes(needleLower)) return true
        break
      case 'image':
        if (block.label.toLowerCase().includes(needleLower)) return true
        break
      case 'thinking':
        if (
          includeThinking &&
          block.thinking.toLowerCase().includes(needleLower)
        ) {
          return true
        }
        break
      case 'tool_call':
        if (
          includeTools &&
          (block.name.toLowerCase().includes(needleLower) ||
            block.callId?.toLowerCase().includes(needleLower) ||
            block.args?.toLowerCase().includes(needleLower))
        ) {
          return true
        }
        break
      case 'tool_result':
        if (includeTools && block.text.toLowerCase().includes(needleLower)) {
          return true
        }
        break
    }
  }
  return false
}

export function messageMatchesFilter(
  msg: NormalizedExportMessage,
  options: SingleSessionFilterOptions
): boolean {
  if (options.onlyActive && !msg.isActive) return false
  if (
    !messageHasVisibleContent(
      msg,
      options.includeThinking,
      options.includeTools
    )
  ) {
    return false
  }
  if (options.roles.length > 0 && !options.roles.includes(msg.role)) {
    return false
  }
  const needle = options.keyword.trim().toLowerCase()
  if (
    needle &&
    !messageMatchesKeyword(
      msg,
      needle,
      options.includeThinking,
      options.includeTools
    )
  ) {
    return false
  }
  return true
}

export function filterSessionMessages(
  session: NormalizedExportSession,
  options: SingleSessionFilterOptions
): NormalizedExportMessage[] {
  return session.messages.filter(m => messageMatchesFilter(m, options))
}

export function getIndicesForRecentTurns(
  session: NormalizedExportSession,
  turnCount: number,
  options: SingleSessionFilterOptions
): number[] {
  if (turnCount <= 0) return []
  const filtered = filterSessionMessages(session, options)
  if (filtered.length === 0) return []
  const minTurn = Math.max(1, session.totalTurns - turnCount + 1)
  return filtered.filter(m => m.turnIndex >= minTurn).map(m => m.index)
}

export function getIndicesForRecentMessages(
  session: NormalizedExportSession,
  messageCount: number,
  options: SingleSessionFilterOptions
): number[] {
  if (messageCount <= 0) return []
  const filtered = filterSessionMessages(session, options)
  return filtered
    .slice(Math.max(0, filtered.length - messageCount))
    .map(m => m.index)
}

export function resolveMessagesForExport(
  session: NormalizedExportSession,
  options: SingleSessionRenderOptions
): NormalizedExportMessage[] {
  const chosen = session.messages.filter(
    m =>
      options.selectedIndices.has(m.index) &&
      messageHasVisibleContent(m, options.includeThinking, options.includeTools)
  )
  if (options.sortOrder === 'desc') {
    return [...chosen].reverse()
  }
  return chosen
}

function pad2(n: number): string {
  return String(n).padStart(2, '0')
}

function formatEpochMs(ms: number): string | null {
  if (!Number.isFinite(ms) || ms <= 0) return null
  const d = new Date(ms)
  if (Number.isNaN(d.getTime())) return null
  return `${d.getFullYear()}-${pad2(d.getMonth() + 1)}-${pad2(d.getDate())} ${pad2(d.getHours())}:${pad2(d.getMinutes())}:${pad2(d.getSeconds())}`
}

function formatDatePrefix(ms: number): string | null {
  if (!Number.isFinite(ms) || ms <= 0) return null
  const d = new Date(ms)
  if (Number.isNaN(d.getTime())) return null
  return `${d.getFullYear()}-${pad2(d.getMonth() + 1)}-${pad2(d.getDate())}`
}

export function formatMessageTimestamp(ts: string): string {
  const trimmed = ts.trim()
  if (!trimmed) return ''
  const parsed = new Date(trimmed)
  if (!Number.isNaN(parsed.getTime())) {
    return `${parsed.getFullYear()}-${pad2(parsed.getMonth() + 1)}-${pad2(parsed.getDate())} ${pad2(parsed.getHours())}:${pad2(parsed.getMinutes())}:${pad2(parsed.getSeconds())}`
  }
  return trimmed
}

function formatTokenLine(
  stats: ComputedTokenStats,
  cost: number | null
): string | null {
  const validCost = cost != null && Number.isFinite(cost) && cost > 0 ? cost : 0
  if (!stats.hasUsage && validCost <= 0) return null
  const total = formatCompactTokens(stats.totalTokens)
  const input = formatCompactTokens(stats.totalInputTokens)
  const output = formatCompactTokens(stats.outputTokens)
  let head = `${total} total (Input: ${input}, Output: ${output}`
  if (stats.thinkingTokens > 0) {
    head += `, Thinking: ${formatCompactTokens(stats.thinkingTokens)}`
  }
  head += ')'
  const parts = [head]
  if (stats.cacheHitRate !== null) {
    parts.push(`Cache Hit: ${stats.cacheHitRate.toFixed(1)}%`)
  }
  if (validCost > 0) {
    parts.push(`Cost: ${formatSessionCost(validCost)}`)
  }
  return parts.join(' · ')
}

function isUsageBreakdownInformative(rows: SessionUsageBreakdown[]): boolean {
  if (rows.length === 0) return false
  if (rows.length > 1) return true
  return Boolean(rows[0] && rows[0].label.trim().length > 0)
}

export function makeCodeFence(content: string): string {
  let maxRun = 0
  let currentRun = 0
  for (const ch of content) {
    if (ch === '`') {
      currentRun += 1
      if (currentRun > maxRun) maxRun = currentRun
    } else {
      currentRun = 0
    }
  }
  return '`'.repeat(Math.max(2, maxRun) + 1)
}

function formatFencedBlock(content: string, lang: string): string {
  const fence = makeCodeFence(content)
  const body = content.endsWith('\n') ? content : `${content}\n`
  return `${fence}${lang}\n${body}${fence}\n`
}

export function renderSessionMarkdown(
  session: NormalizedExportSession,
  options: SingleSessionRenderOptions
): string {
  const chosen = resolveMessagesForExport(session, options)
  const lines: string[] = []

  const title = session.title.trim() || 'Untitled Session'
  lines.push(`# ${title}\n\n`)

  if (options.includeMetadata) {
    lines.push(`- **Client**: ${session.toolLabel}\n`)
    if (session.id.trim()) {
      lines.push(`- **Session ID**: \`${session.id.trim()}\`\n`)
    }
    const updated = formatEpochMs(session.modifiedAt)
    if (updated) {
      lines.push(`- **Updated**: ${updated}\n`)
    }
    if (session.project.trim()) {
      lines.push(`- **Project**: \`${session.project.trim()}\`\n`)
    }
    if (session.model.trim() || session.modelProvider.trim()) {
      const modelStr =
        session.modelProvider.trim() && session.model.trim()
          ? `${session.modelProvider.trim()}/${session.model.trim()}`
          : session.model.trim() || session.modelProvider.trim()
      lines.push(`- **Model**: \`${modelStr}\`\n`)
    }
    if (session.source.trim()) {
      lines.push(`- **Source**: \`${session.source.trim()}\`\n`)
    }
    const tokenLine = formatTokenLine(session.tokenStats, session.cost)
    if (tokenLine) {
      lines.push(`- **Tokens**: ${tokenLine}\n`)
    }
    if (session.inclusiveTokenStats) {
      const incLine = formatTokenLine(session.inclusiveTokenStats, null)
      if (incLine) {
        lines.push(`- **Incl. Subagents**: ${incLine}\n`)
      }
    }
    if (isUsageBreakdownInformative(session.usageBreakdown)) {
      lines.push(`- **Usage Breakdown**:\n`)
      for (const row of session.usageBreakdown) {
        const task = row.label || 'conversation'
        const model = row.modelProvider
          ? `${row.modelProvider}/${row.model}`
          : row.model
        const rowStats = computeTokenStats(row.tokenUsage)
        const calls = row.callCount != null ? `, ${row.callCount} calls` : ''
        const rowCost = row.cost ?? 0
        const cost = rowCost > 0 ? `, ${formatSessionCost(rowCost)}` : ''
        lines.push(
          `  - \`${task}\`: \`${model}\` (${formatCompactTokens(rowStats.totalTokens)} tokens${calls}${cost})\n`
        )
      }
    }
    const sortLabel =
      options.sortOrder === 'asc' ? 'Oldest → Newest' : 'Newest → Oldest'
    if (
      chosen.length !== session.messages.length ||
      options.sortOrder === 'desc'
    ) {
      lines.push(
        `- **Exported Messages**: ${chosen.length} / ${session.messages.length} (${sortLabel})\n`
      )
    } else {
      lines.push(`- **Messages**: ${chosen.length}\n`)
    }
    lines.push('\n')
  }

  chosen.forEach((msg, pos) => {
    if (pos > 0 || options.includeMetadata) {
      lines.push('---\n\n')
    }

    const roleLabel = getRoleHeadingLabel(msg.role, msg.rawRole)
    let heading = `## #${msg.index + 1} · ${roleLabel}`
    if (msg.toolName?.trim()) {
      heading += ` · \`${msg.toolName.trim()}\``
    }
    if (msg.model?.trim()) {
      heading += ` · \`${msg.model.trim()}\``
    }
    if (!msg.isActive) {
      heading += ' *(inactive)*'
    }
    if (options.includeTimestamps) {
      const ts = formatMessageTimestamp(msg.timestamp)
      if (ts) {
        heading += ` (${ts})`
      }
    }
    lines.push(`${heading}\n\n`)

    let firstBlock = true
    for (const block of msg.blocks) {
      if (block.kind === 'thinking') {
        if (!options.includeThinking || !block.thinking.trim()) continue
        if (!firstBlock) lines.push('\n')
        firstBlock = false
        lines.push(
          `<details>\n<summary>Thinking</summary>\n\n${block.thinking.trimEnd()}\n\n</details>\n`
        )
      } else if (block.kind === 'text') {
        if (!block.text.trim()) continue
        if (!firstBlock) lines.push('\n')
        firstBlock = false
        lines.push(`${block.text.trimEnd()}\n`)
      } else if (block.kind === 'tool_call') {
        if (!options.includeTools) continue
        if (!firstBlock) lines.push('\n')
        firstBlock = false
        let meta = `**Tool Call**: \`${block.name.trim()}\``
        if (block.callId?.trim()) {
          meta += ` (\`${block.callId.trim()}\`)`
        }
        if (block.isError) meta += ' *(error)*'
        if (block.truncated) meta += ' *(truncated)*'
        lines.push(`${meta}\n`)
        if (block.args?.trim()) {
          lines.push('\n')
          lines.push(formatFencedBlock(block.args.trimEnd(), 'json'))
        }
      } else if (block.kind === 'tool_result') {
        if (!options.includeTools) continue
        if (!firstBlock) lines.push('\n')
        firstBlock = false
        let summary = 'Tool Output'
        if (block.exitCode != null) {
          summary += ` (exit ${block.exitCode})`
        } else if (block.isError) {
          summary += ' (error)'
        }
        if (block.truncated) {
          summary += ' [truncated]'
        }
        lines.push(`<details>\n<summary>${summary}</summary>\n\n`)
        if (block.text.trim()) {
          lines.push(formatFencedBlock(block.text.trimEnd(), 'text'))
        }
        lines.push(`\n</details>\n`)
      } else if (block.kind === 'image') {
        if (!firstBlock) lines.push('\n')
        firstBlock = false
        lines.push(`*${block.label.trim()}*\n`)
      }
    }
    lines.push('\n')
  })

  return `${lines.join('').trimEnd()}\n`
}

function sanitizeFilenamePart(input: string, maxChars: number): string {
  let cleaned = ''
  let prevDash = false
  for (const ch of input) {
    const code = ch.charCodeAt(0)
    const isInvalid =
      code < 32 ||
      ch === '/' ||
      ch === '\\' ||
      ch === ':' ||
      ch === '*' ||
      ch === '?' ||
      ch === '"' ||
      ch === '<' ||
      ch === '>' ||
      ch === '|'
    if (isInvalid || /\s/.test(ch)) {
      if (!prevDash && cleaned.length > 0) {
        cleaned += '-'
        prevDash = true
      }
    } else {
      cleaned += ch
      prevDash = false
    }
    if (cleaned.length >= maxChars) break
  }
  return cleaned.replace(/^[-.]+|[-.]+$/g, '')
}

export function suggestSessionFilename(
  session: Pick<NormalizedExportSession, 'tool' | 'id' | 'title' | 'modifiedAt'>
): string {
  const datePrefix = formatDatePrefix(session.modifiedAt)
  const titlePart = sanitizeFilenamePart(session.title, 48)
  const shortId = sanitizeFilenamePart(session.id, 12).slice(0, 8)
  const base = titlePart || `${session.tool}-session`

  let stem = ''
  if (datePrefix) stem += `${datePrefix}_`
  stem += base
  if (shortId) stem += `_${shortId}`
  return `${stem}.md`
}

function buildBatchItem(params: {
  tool: SessionExportTool
  uid: string
  key: string
  id: string
  title: string
  project?: string
  model?: string
  modelProvider?: string
  source?: string
  modifiedAt: number
  messageCount?: number
  tokenUsage?: SessionTokenUsageInput | null
  inputIncludesCache?: boolean
}): NormalizedBatchSessionItem {
  const project = params.project ?? ''
  const model = params.model ?? ''
  const modelProvider = params.modelProvider ?? ''
  const source = params.source ?? ''
  const tokenStats = computeTokenStats(params.tokenUsage, {
    inputIncludesCache: params.inputIncludesCache,
  })
  const trimmedTitle = params.title.trim()
  const isNewOrUntitled =
    !trimmedTitle ||
    trimmedTitle === 'New Session' ||
    trimmedTitle === 'Untitled'
  const isEmptySession = !tokenStats.hasUsage && isNewOrUntitled

  const searchText = [
    params.title,
    params.id,
    project,
    modelProvider,
    model,
    source,
  ]
    .filter(Boolean)
    .join(' ')
    .toLowerCase()

  return {
    tool: params.tool,
    uid: params.uid,
    key: params.key,
    id: params.id,
    title: params.title,
    project,
    model,
    modelProvider,
    source,
    modifiedAt: params.modifiedAt,
    messageCount: params.messageCount,
    tokenStats,
    isEmptySession,
    searchText,
  }
}

export function normalizeDroidSummariesForBatch(
  items: readonly SessionSummary[]
): NormalizedBatchSessionItem[] {
  return items.map(s =>
    buildBatchItem({
      tool: 'droid',
      uid: `${s.id}:${s.path}`,
      key: s.path,
      id: s.id,
      title: s.title,
      project: s.project,
      model: s.model,
      modifiedAt: s.modifiedAt,
      tokenUsage: s.tokenUsage,
    })
  )
}

export function normalizeCodexSummariesForBatch(
  items: readonly CodexSessionSummary[]
): NormalizedBatchSessionItem[] {
  return items.map(s =>
    buildBatchItem({
      tool: 'codex',
      uid: `${s.id}:${s.path}`,
      key: s.path,
      id: s.id,
      title: s.title,
      project: s.project,
      model: s.model,
      modelProvider: s.modelProvider,
      modifiedAt: s.modifiedAt,
      tokenUsage: s.tokenUsage,
      inputIncludesCache: true,
    })
  )
}

export function normalizePiSummariesForBatch(
  items: readonly PiSessionSummary[]
): NormalizedBatchSessionItem[] {
  return items.map(s =>
    buildBatchItem({
      tool: 'pi',
      uid: `${s.id}:${s.path}`,
      key: s.path,
      id: s.id,
      title: s.title,
      project: s.project,
      model: s.model,
      modelProvider: s.modelProvider,
      modifiedAt: s.modifiedAt,
      messageCount: s.messageCount,
      tokenUsage: s.tokenUsage,
    })
  )
}

export function normalizeDshSummariesForBatch(
  items: readonly DshSessionSummary[]
): NormalizedBatchSessionItem[] {
  return items.map(s =>
    buildBatchItem({
      tool: 'dsh',
      uid: `${s.id}:${s.path}`,
      key: s.path,
      id: s.id,
      title: s.title,
      project: s.project,
      model: s.model,
      modelProvider: s.modelProvider,
      modifiedAt: s.modifiedAt,
      tokenUsage: s.tokenUsage,
    })
  )
}

export function normalizeOmpSummariesForBatch(
  items: readonly OmpSessionSummary[]
): NormalizedBatchSessionItem[] {
  return items.map(s =>
    buildBatchItem({
      tool: 'omp',
      uid: `${s.id}:${s.path}`,
      key: s.path,
      id: s.id,
      title: s.title,
      project: s.project,
      model: s.model,
      modelProvider: s.modelProvider,
      modifiedAt: s.modifiedAt,
      messageCount: s.messageCount,
      tokenUsage: s.tokenUsage,
    })
  )
}

export function normalizeHermesSummariesForBatch(
  items: readonly HermesSessionSummary[]
): NormalizedBatchSessionItem[] {
  return items.map(s =>
    buildBatchItem({
      tool: 'hermes',
      uid: s.id,
      key: s.id,
      id: s.id,
      title: s.title,
      project: s.project,
      model: s.model,
      modelProvider: s.modelProvider,
      source: s.source,
      modifiedAt: s.modifiedAt,
      messageCount: s.messageCount,
      tokenUsage: s.tokenUsage,
    })
  )
}

export function normalizeMinimaxSummariesForBatch(
  items: readonly MinimaxSessionSummary[]
): NormalizedBatchSessionItem[] {
  return items.map(s =>
    buildBatchItem({
      tool: 'minimax',
      uid: `${s.id}:${s.path}`,
      key: s.path,
      id: s.id,
      title: s.title,
      model: s.model,
      modifiedAt: s.modifiedAt,
      messageCount: s.messageCount,
      tokenUsage: s.tokenUsage,
    })
  )
}

export function normalizeAntigravitySummariesForBatch(
  items: readonly AntigravitySessionSummary[]
): NormalizedBatchSessionItem[] {
  return items.map(s => {
    const item = buildBatchItem({
      tool: 'antigravity',
      uid: `${s.source}:${s.id}`,
      key: s.id,
      id: s.id,
      title: s.title,
      project: s.project,
      model: s.model,
      source: s.source,
      modifiedAt: s.modifiedAt,
      messageCount: s.stepCount,
      tokenUsage: s.tokenUsage,
    })
    // Antigravity list summaries do not populate tokenUsage until detail load;
    // use stepCount / hasTranscript to detect empty sessions instead.
    return {
      ...item,
      isEmptySession: !s.hasTranscript && s.stepCount === 0,
    }
  })
}

export function extractParentDirectory(filePath: string): string | null {
  const normalized = filePath.replace(/\\/g, '/')
  const lastSlash = normalized.lastIndexOf('/')
  if (lastSlash <= 0) return null
  return filePath.slice(0, lastSlash)
}
