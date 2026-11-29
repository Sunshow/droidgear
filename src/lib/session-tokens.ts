export interface SessionTokenUsageInput {
  inputTokens?: number | null
  outputTokens?: number | null
  cacheCreationTokens?: number | null
  cacheReadTokens?: number | null
  thinkingTokens?: number | null
  reasoningTokens?: number | null
  cost?: number | null
}

export interface ComputeTokenStatsOptions {
  /**
   * True when `inputTokens` already includes `cacheReadTokens` and
   * `cacheCreationTokens` (e.g. OpenAI / Codex Responses API).
   * Defaults to false (Droid, Dsh, Pi, OMP).
   */
  inputIncludesCache?: boolean
}

export interface ComputedTokenStats {
  /** Uncached input tokens */
  inputTokens: number
  outputTokens: number
  cacheCreationTokens: number
  cacheReadTokens: number
  thinkingTokens: number
  cost: number
  totalInputTokens: number
  totalTokens: number
  cacheHitRate: number | null
  cacheCreationRate: number | null
  uncachedInputRate: number | null
  hasUsage: boolean
}

function sanitizeTokenCount(value: number | null | undefined): number {
  if (typeof value !== 'number' || !Number.isFinite(value) || value <= 0) {
    return 0
  }
  return value
}

/**
 * Computes normalized token totals and prompt cache ratios across all session
 * formats (Droid, Codex, Dsh, Pi, OMP).
 *
 * - By default (`inputIncludesCache = false`), `inputTokens` is treated as
 *   uncached input (Droid, Dsh, Pi, OMP), so `totalInputTokens = input +
 *   cacheCreation + cacheRead`.
 * - When `inputIncludesCache = true` (Codex / OpenAI Responses API),
 *   `inputTokens` already includes cached tokens, so uncached input is derived
 *   as `max(0, totalInputTokens - cacheRead - cacheCreation)`.
 */
export function computeTokenStats(
  usage: SessionTokenUsageInput | null | undefined,
  options?: ComputeTokenStatsOptions
): ComputedTokenStats {
  const rawInput = sanitizeTokenCount(usage?.inputTokens)
  const outputTokens = sanitizeTokenCount(usage?.outputTokens)
  const cacheCreationTokens = sanitizeTokenCount(usage?.cacheCreationTokens)
  const cacheReadTokens = sanitizeTokenCount(usage?.cacheReadTokens)
  const thinkingTokens =
    sanitizeTokenCount(usage?.thinkingTokens) ||
    sanitizeTokenCount(usage?.reasoningTokens)
  const cost = sanitizeTokenCount(usage?.cost)

  const cachedTotal = cacheCreationTokens + cacheReadTokens
  let inputTokens: number
  let totalInputTokens: number

  if (options?.inputIncludesCache) {
    totalInputTokens = Math.max(rawInput, cachedTotal)
    inputTokens = Math.max(0, totalInputTokens - cachedTotal)
  } else {
    inputTokens = rawInput
    totalInputTokens = inputTokens + cachedTotal
  }

  const totalTokens = totalInputTokens + outputTokens

  const cacheHitRate =
    totalInputTokens > 0 ? (cacheReadTokens / totalInputTokens) * 100 : null
  const cacheCreationRate =
    totalInputTokens > 0 ? (cacheCreationTokens / totalInputTokens) * 100 : null
  const uncachedInputRate =
    totalInputTokens > 0 ? (inputTokens / totalInputTokens) * 100 : null

  return {
    inputTokens,
    outputTokens,
    cacheCreationTokens,
    cacheReadTokens,
    thinkingTokens,
    cost,
    totalInputTokens,
    totalTokens,
    cacheHitRate,
    cacheCreationRate,
    uncachedInputRate,
    hasUsage: totalTokens > 0 || thinkingTokens > 0,
  }
}

export function formatCompactTokens(tokens: number): string {
  const value = sanitizeTokenCount(tokens)
  if (value >= 1_000_000) {
    return `${(value / 1_000_000).toFixed(1)}M`
  }
  if (value >= 1_000) {
    return `${(value / 1_000).toFixed(1)}K`
  }
  return Math.round(value).toString()
}

export function formatExactTokens(tokens: number): string {
  return Math.round(sanitizeTokenCount(tokens)).toLocaleString()
}

export function formatCacheRate(rate: number | null): string {
  if (rate === null || !Number.isFinite(rate)) {
    return '—'
  }
  return `${rate.toFixed(1)}%`
}

export function formatSessionCost(cost: number): string {
  const value = sanitizeTokenCount(cost)
  if (value >= 0.01) {
    return `$${value.toFixed(2)}`
  }
  return `$${value.toFixed(4)}`
}

export function getCacheRateBadgeClass(rate: number | null): string {
  if (rate === null || rate <= 0) {
    return 'text-muted-foreground border-border bg-muted/40'
  }
  if (rate >= 70) {
    return 'text-emerald-700 dark:text-emerald-400 border-emerald-500/30 bg-emerald-500/10'
  }
  if (rate >= 30) {
    return 'text-amber-700 dark:text-amber-400 border-amber-500/30 bg-amber-500/10'
  }
  return 'text-orange-700 dark:text-orange-400 border-orange-500/30 bg-orange-500/10'
}
