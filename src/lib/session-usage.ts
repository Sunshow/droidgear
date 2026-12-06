import type { SessionUsageBreakdown as UsageRow } from '@/lib/bindings'

/**
 * True when the rows carry information beyond the session's headline totals:
 * some auxiliary task, or several models in one session. Shared by the widget
 * and by pages that want to decide whether to leave room for it.
 */
export function usageBreakdownIsInformative(
  rows: UsageRow[] | undefined
): boolean {
  const usage = rows ?? []
  return usage.some(row => row.label !== '') || usage.length > 1
}

/** Token total of the rows Hermes/OMP book outside the transcript. */
export function auxiliaryTokens(rows: UsageRow[] | undefined): number {
  return (rows ?? [])
    .filter(row => row.label !== '')
    .reduce(
      (sum, row) =>
        sum +
        row.tokenUsage.inputTokens +
        row.tokenUsage.outputTokens +
        row.tokenUsage.cacheCreationTokens +
        row.tokenUsage.cacheReadTokens,
      0
    )
}
