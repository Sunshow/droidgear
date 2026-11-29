import { describe, expect, it } from 'vitest'
import {
  computeTokenStats,
  formatCacheRate,
  formatCompactTokens,
  formatExactTokens,
  formatSessionCost,
  getCacheRateBadgeClass,
} from './session-tokens'

describe('session-tokens', () => {
  it('computes total input, total tokens, and cache hit rates accurately', () => {
    const stats = computeTokenStats({
      inputTokens: 19,
      outputTokens: 5023,
      cacheCreationTokens: 108643,
      cacheReadTokens: 327315,
      thinkingTokens: 1200,
    })

    expect(stats.totalInputTokens).toBe(435977)
    expect(stats.totalTokens).toBe(441000)
    expect(stats.cacheHitRate).toBeCloseTo(75.0762, 3)
    expect(stats.cacheCreationRate).toBeCloseTo(24.9194, 3)
    expect(stats.uncachedInputRate).toBeCloseTo(0.004358, 5)
    expect(stats.thinkingTokens).toBe(1200)
    expect(stats.hasUsage).toBe(true)
  })

  it('returns null rates and hasUsage=false for empty usage', () => {
    const stats = computeTokenStats({
      inputTokens: 0,
      outputTokens: 0,
      cacheCreationTokens: 0,
      cacheReadTokens: 0,
      thinkingTokens: 0,
    })

    expect(stats.totalInputTokens).toBe(0)
    expect(stats.totalTokens).toBe(0)
    expect(stats.cacheHitRate).toBeNull()
    expect(stats.cacheCreationRate).toBeNull()
    expect(stats.uncachedInputRate).toBeNull()
    expect(stats.hasUsage).toBe(false)
  })

  it('sanitizes undefined, negative, and non-finite token values', () => {
    const stats = computeTokenStats({
      inputTokens: Number.NaN,
      outputTokens: -10,
      cacheCreationTokens: Number.POSITIVE_INFINITY,
      cacheReadTokens: 500,
      thinkingTokens: 0,
    })

    expect(stats.totalInputTokens).toBe(500)
    expect(stats.totalTokens).toBe(500)
    expect(stats.cacheHitRate).toBe(100)
    expect(stats.hasUsage).toBe(true)
  })

  it('normalizes Codex/OpenAI usage where inputTokens already includes cached tokens', () => {
    const stats = computeTokenStats(
      {
        inputTokens: 442_797,
        outputTokens: 4_322,
        cacheCreationTokens: 0,
        cacheReadTokens: 372_224,
        reasoningTokens: 554,
      },
      { inputIncludesCache: true }
    )

    expect(stats.totalInputTokens).toBe(442_797)
    expect(stats.inputTokens).toBe(70_573)
    expect(stats.totalTokens).toBe(447_119)
    expect(stats.cacheHitRate).toBeCloseTo(84.062, 2)
    expect(stats.uncachedInputRate).toBeCloseTo(15.938, 2)
    expect(stats.thinkingTokens).toBe(554)
    expect(stats.hasUsage).toBe(true)
  })

  it('formats compact, exact, cost, and percentage values cleanly', () => {
    expect(formatCompactTokens(0)).toBe('0')
    expect(formatCompactTokens(950)).toBe('950')
    expect(formatCompactTokens(12500)).toBe('12.5K')
    expect(formatCompactTokens(14_645_967)).toBe('14.6M')
    expect(formatExactTokens(14_645_967)).toBe((14_645_967).toLocaleString())
    expect(formatSessionCost(0.04)).toBe('$0.04')
    expect(formatSessionCost(0.0025)).toBe('$0.0025')
    expect(formatCacheRate(null)).toBe('—')
    expect(formatCacheRate(81.24)).toBe('81.2%')
  })

  it('assigns semantic color tones based on cache hit rate thresholds', () => {
    expect(getCacheRateBadgeClass(85)).toContain('emerald')
    expect(getCacheRateBadgeClass(50)).toContain('amber')
    expect(getCacheRateBadgeClass(12)).toContain('orange')
    expect(getCacheRateBadgeClass(0)).toContain('text-muted-foreground')
    expect(getCacheRateBadgeClass(null)).toContain('text-muted-foreground')
  })
})
