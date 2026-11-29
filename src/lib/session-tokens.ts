import type { TokenUsage } from '@/lib/bindings'

export interface ComputedTokenStats {
  inputTokens: number
  outputTokens: number
  cacheCreationTokens: number
  cacheReadTokens: number
  thinkingTokens: number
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
 * Computes derived token totals and prompt cache ratios from Factory Droid's
 * `TokenUsage` payload.
 *
 * In Droid session settings, `inputTokens` represents only uncached input
 * tokens, while `cacheCreationTokens` and `cacheReadTokens` are stored
 * separately. Total input is therefore their sum, and `cacheHitRate` is
 * `cacheReadTokens / totalInputTokens * 100`.
 */
export function computeTokenStats(
  usage: TokenUsage | null | undefined
): ComputedTokenStats {
  const inputTokens = sanitizeTokenCount(usage?.inputTokens)
  const outputTokens = sanitizeTokenCount(usage?.outputTokens)
  const cacheCreationTokens = sanitizeTokenCount(usage?.cacheCreationTokens)
  const cacheReadTokens = sanitizeTokenCount(usage?.cacheReadTokens)
  const thinkingTokens = sanitizeTokenCount(usage?.thinkingTokens)

  const totalInputTokens = inputTokens + cacheCreationTokens + cacheReadTokens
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
