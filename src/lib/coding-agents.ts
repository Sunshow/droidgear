export const CODING_AGENT_IDS = [
  'droid',
  'opencode',
  'codex',
  'claude',
  'openclaw',
  'hermes',
  'pi',
  'omp',
  'copilot',
  'dsh',
  'minimax',
  'antigravity',
] as const

export type ToolView = (typeof CODING_AGENT_IDS)[number]

export interface CodingAgentMeta {
  id: ToolView
  labelKey: string
}

const DEFAULT_CODING_AGENT: CodingAgentMeta = {
  id: 'droid',
  labelKey: 'sidebar.droid',
}

export const CODING_AGENTS: readonly CodingAgentMeta[] = [
  DEFAULT_CODING_AGENT,
  { id: 'opencode', labelKey: 'sidebar.opencode' },
  { id: 'codex', labelKey: 'sidebar.codex' },
  { id: 'claude', labelKey: 'sidebar.claude' },
  { id: 'openclaw', labelKey: 'sidebar.openclaw' },
  { id: 'hermes', labelKey: 'sidebar.hermes' },
  { id: 'pi', labelKey: 'sidebar.pi' },
  { id: 'omp', labelKey: 'sidebar.omp' },
  { id: 'copilot', labelKey: 'sidebar.copilot' },
  { id: 'dsh', labelKey: 'sidebar.dsh' },
  { id: 'minimax', labelKey: 'sidebar.minimax' },
  { id: 'antigravity', labelKey: 'sidebar.antigravity' },
]

const CODING_AGENT_MAP = new Map<string, CodingAgentMeta>(
  CODING_AGENTS.map(agent => [agent.id, agent])
)

export function isCodingAgentId(value: string): value is ToolView {
  return CODING_AGENT_MAP.has(value)
}

export function getCodingAgentMeta(id: ToolView): CodingAgentMeta {
  return CODING_AGENT_MAP.get(id) ?? DEFAULT_CODING_AGENT
}

/**
 * Normalizes an arbitrary list of favorite agent IDs:
 * trims, lowercases, filters to known coding agents, and deduplicates
 * while preserving user pin-time (FIFO) order.
 */
export function normalizeFavoriteAgentIds(
  favoriteIds: readonly string[]
): ToolView[] {
  const seen = new Set<ToolView>()
  const normalized: ToolView[] = []

  for (const raw of favoriteIds) {
    const candidate = raw.trim().toLowerCase()
    if (isCodingAgentId(candidate) && !seen.has(candidate)) {
      seen.add(candidate)
      normalized.push(candidate)
    }
  }

  return normalized
}

/**
 * Splits coding agents into pinned favorites (in user FIFO pin order)
 * and remaining unfavorited agents (in canonical default order).
 */
export function partitionCodingAgents(favoriteIds: readonly string[]): {
  favorites: CodingAgentMeta[]
  others: CodingAgentMeta[]
} {
  const normalizedIds = normalizeFavoriteAgentIds(favoriteIds)
  const favoriteSet = new Set<ToolView>(normalizedIds)

  const favorites = normalizedIds.flatMap(id => {
    const meta = CODING_AGENT_MAP.get(id)
    return meta ? [meta] : []
  })
  const others = CODING_AGENTS.filter(agent => !favoriteSet.has(agent.id))

  return { favorites, others }
}
