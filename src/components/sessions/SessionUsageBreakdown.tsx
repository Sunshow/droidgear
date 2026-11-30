import { useTranslation } from 'react-i18next'
import type { SessionUsageBreakdown as UsageRow } from '@/lib/bindings'
import {
  computeTokenStats,
  formatCompactTokens,
  formatSessionCost,
} from '@/lib/session-tokens'
import {
  auxiliaryTokens,
  usageBreakdownIsInformative,
} from '@/lib/session-usage'

/**
 * Usage split for harnesses that book work the transcript never shows
 * (Hermes auxiliary tasks, OMP judge / probe calls). Shared so both pages —
 * and any future one — render the same thing.
 *
 * Deliberately low-key: one muted summary line that expands on demand, and it
 * hides itself entirely when the rows cannot say anything the headline token
 * badges already do not.
 */
const LABEL_KEYS: Record<string, string> = {
  approval: 'sessions.usageBreakdown.approval',
  title_generation: 'sessions.usageBreakdown.titleGeneration',
  background_review: 'sessions.usageBreakdown.backgroundReview',
  vision: 'sessions.usageBreakdown.vision',
  compression: 'sessions.usageBreakdown.compression',
  'auto-thinking': 'sessions.usageBreakdown.autoThinking',
  'task-completion-probe': 'sessions.usageBreakdown.completionProbe',
}

export function SessionUsageBreakdown({
  rows,
}: {
  rows: UsageRow[] | undefined
}) {
  const { t } = useTranslation()
  const usage = rows ?? []
  if (usage.length === 0 || !usageBreakdownIsInformative(usage)) return null

  const auxiliary = auxiliaryTokens(usage)

  return (
    <details className="mt-1.5 text-[11px] leading-tight">
      <summary className="cursor-pointer select-none text-muted-foreground hover:text-foreground">
        {t('sessions.usageBreakdown.title')}
        {auxiliary > 0 && (
          <span className="font-mono tabular-nums">
            {' · '}
            {t('sessions.usageBreakdown.auxiliary', {
              tokens: formatCompactTokens(auxiliary),
            })}
          </span>
        )}
      </summary>
      <div className="mt-1 space-y-0.5 font-mono tabular-nums text-muted-foreground">
        {usage.map((row, index) => {
          const key = LABEL_KEYS[row.label]
          const name =
            row.label === ''
              ? t('sessions.usageBreakdown.conversation')
              : key
                ? t(key)
                : row.label
          return (
            <div
              key={`${row.label}-${row.detail ?? ''}-${row.model}-${index}`}
              className="flex flex-wrap items-baseline gap-x-2"
            >
              <span className="text-foreground/90">
                {name}
                {row.detail ? ` (${row.detail})` : ''}
              </span>
              <span className="truncate">
                {row.modelProvider ? `${row.modelProvider}/` : ''}
                {row.model}
              </span>
              {row.callCount != null && (
                <span>
                  {t('sessions.usageBreakdown.calls', { count: row.callCount })}
                </span>
              )}
              <span>
                {formatCompactTokens(
                  computeTokenStats(row.tokenUsage).totalTokens
                )}{' '}
                {t('droid.sessions.tokensUnit')}
              </span>
              {(row.cost ?? 0) > 0 && (
                <span>{formatSessionCost(row.cost ?? 0)}</span>
              )}
            </div>
          )
        })}
      </div>
    </details>
  )
}
