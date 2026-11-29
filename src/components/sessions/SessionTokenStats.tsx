import { useTranslation } from 'react-i18next'
import { Badge } from '@/components/ui/badge'
import {
  Tooltip,
  TooltipContent,
  TooltipTrigger,
} from '@/components/ui/tooltip'
import {
  computeTokenStats,
  formatCacheRate,
  formatCompactTokens,
  formatExactTokens,
  formatSessionCost,
  getCacheRateBadgeClass,
  type SessionTokenUsageInput,
} from '@/lib/session-tokens'
import { cn } from '@/lib/utils'

interface SessionTokenBadgesProps {
  tokenUsage: SessionTokenUsageInput | null | undefined
  inputIncludesCache?: boolean
  className?: string
}

export function SessionTokenBadges({
  tokenUsage,
  inputIncludesCache = false,
  className,
}: SessionTokenBadgesProps) {
  const { t } = useTranslation()
  const stats = computeTokenStats(tokenUsage, { inputIncludesCache })

  return (
    <Tooltip>
      <TooltipTrigger asChild>
        <div
          className={cn(
            'flex flex-wrap items-center gap-1.5 text-xs text-muted-foreground',
            className
          )}
        >
          <Badge
            variant="outline"
            className="text-xs px-1.5 py-0 font-mono tabular-nums"
          >
            {formatCompactTokens(stats.totalTokens)}{' '}
            {t('droid.sessions.tokensUnit')}
          </Badge>
          {stats.cacheHitRate !== null && (
            <Badge
              variant="outline"
              className={cn(
                'text-xs px-1.5 py-0 font-mono tabular-nums',
                getCacheRateBadgeClass(stats.cacheHitRate)
              )}
            >
              {t('droid.sessions.cacheHitShort', {
                rate: formatCacheRate(stats.cacheHitRate),
              })}
            </Badge>
          )}
        </div>
      </TooltipTrigger>
      <TooltipContent side="right" className="text-xs space-y-0.5">
        <div className="font-mono tabular-nums">
          {t('droid.sessions.totalInput')}:{' '}
          {formatCompactTokens(stats.totalInputTokens)} (
          {t('droid.sessions.cacheRead')}{' '}
          {formatCompactTokens(stats.cacheReadTokens)},{' '}
          {t('droid.sessions.cacheWrite')}{' '}
          {formatCompactTokens(stats.cacheCreationTokens)},{' '}
          {t('droid.sessions.uncachedInput')}{' '}
          {formatCompactTokens(stats.inputTokens)})
        </div>
        <div className="font-mono tabular-nums">
          {t('droid.sessions.outputTokens')}:{' '}
          {formatCompactTokens(stats.outputTokens)}
          {stats.thinkingTokens > 0 &&
            ` · ${t('droid.sessions.thinkingTokens')}: ${formatCompactTokens(stats.thinkingTokens)}`}
          {stats.cost > 0 &&
            ` · ${t('droid.sessions.cost')}: ${formatSessionCost(stats.cost)}`}
        </div>
      </TooltipContent>
    </Tooltip>
  )
}

interface SessionTokenStatsProps {
  tokenUsage: SessionTokenUsageInput
  inclusiveTokenUsage?: SessionTokenUsageInput | null
  inputIncludesCache?: boolean
}

export function SessionTokenStats({
  tokenUsage,
  inclusiveTokenUsage,
  inputIncludesCache = false,
}: SessionTokenStatsProps) {
  const { t } = useTranslation()
  const stats = computeTokenStats(tokenUsage, { inputIncludesCache })
  const inclusiveStats = inclusiveTokenUsage
    ? computeTokenStats(inclusiveTokenUsage, { inputIncludesCache })
    : null

  const cacheHitLabel = formatCacheRate(stats.cacheHitRate)

  return (
    <div
      className="mt-2.5 rounded-md border bg-muted/30 px-3 py-2 space-y-2"
      data-testid="session-token-stats"
    >
      {/* Headline metrics + Cache hit rate badge */}
      <div className="flex flex-wrap items-center justify-between gap-x-4 gap-y-1.5 text-xs">
        <div className="flex flex-wrap items-center gap-x-4 gap-y-1">
          <Tooltip>
            <TooltipTrigger asChild>
              <span className="inline-flex items-baseline gap-1.5 cursor-default">
                <span className="text-muted-foreground">
                  {t('droid.sessions.totalTokens')}
                </span>
                <span className="font-mono font-semibold tabular-nums text-foreground">
                  {formatCompactTokens(stats.totalTokens)}
                </span>
              </span>
            </TooltipTrigger>
            <TooltipContent>
              {formatExactTokens(stats.totalTokens)}{' '}
              {t('droid.sessions.tokensUnit')}
            </TooltipContent>
          </Tooltip>

          <Tooltip>
            <TooltipTrigger asChild>
              <span className="inline-flex items-baseline gap-1.5 cursor-default">
                <span className="text-muted-foreground">
                  {t('droid.sessions.totalInput')}
                </span>
                <span className="font-mono tabular-nums text-foreground">
                  {formatCompactTokens(stats.totalInputTokens)}
                </span>
              </span>
            </TooltipTrigger>
            <TooltipContent>
              {t('droid.sessions.totalInputTooltip', {
                uncached: formatExactTokens(stats.inputTokens),
                read: formatExactTokens(stats.cacheReadTokens),
                write: formatExactTokens(stats.cacheCreationTokens),
                total: formatExactTokens(stats.totalInputTokens),
              })}
            </TooltipContent>
          </Tooltip>

          <Tooltip>
            <TooltipTrigger asChild>
              <span className="inline-flex items-baseline gap-1.5 cursor-default">
                <span className="text-muted-foreground">
                  {t('droid.sessions.outputTokens')}
                </span>
                <span className="font-mono tabular-nums text-foreground">
                  {formatCompactTokens(stats.outputTokens)}
                </span>
              </span>
            </TooltipTrigger>
            <TooltipContent>
              {formatExactTokens(stats.outputTokens)}{' '}
              {t('droid.sessions.tokensUnit')}
            </TooltipContent>
          </Tooltip>

          {stats.thinkingTokens > 0 && (
            <Tooltip>
              <TooltipTrigger asChild>
                <span className="inline-flex items-baseline gap-1.5 cursor-default">
                  <span className="text-muted-foreground">
                    {t('droid.sessions.thinkingTokens')}
                  </span>
                  <span className="font-mono tabular-nums text-foreground">
                    {formatCompactTokens(stats.thinkingTokens)}
                  </span>
                </span>
              </TooltipTrigger>
              <TooltipContent>
                {formatExactTokens(stats.thinkingTokens)}{' '}
                {t('droid.sessions.tokensUnit')}
              </TooltipContent>
            </Tooltip>
          )}

          {stats.cost > 0 && (
            <span className="inline-flex items-baseline gap-1.5 cursor-default">
              <span className="text-muted-foreground">
                {t('droid.sessions.cost')}
              </span>
              <span className="font-mono tabular-nums text-foreground">
                {formatSessionCost(stats.cost)}
              </span>
            </span>
          )}
        </div>

        <Tooltip>
          <TooltipTrigger asChild>
            <Badge
              variant="outline"
              className={cn(
                'text-xs px-2 py-0.5 font-mono tabular-nums cursor-default',
                getCacheRateBadgeClass(stats.cacheHitRate)
              )}
              data-testid="session-cache-hit-badge"
            >
              {t('droid.sessions.cacheHitRate')} {cacheHitLabel}
            </Badge>
          </TooltipTrigger>
          <TooltipContent>
            {stats.totalInputTokens > 0
              ? t('droid.sessions.cacheHitFormula', {
                  read: formatExactTokens(stats.cacheReadTokens),
                  total: formatExactTokens(stats.totalInputTokens),
                })
              : t('droid.sessions.cacheHitRate')}
          </TooltipContent>
        </Tooltip>
      </div>

      {/* Input token composition bar + breakdown */}
      {stats.totalInputTokens > 0 && (
        <>
          <div
            className="h-1.5 w-full rounded-full overflow-hidden flex bg-muted"
            aria-hidden="true"
          >
            {stats.cacheReadTokens > 0 && (
              <div
                className="bg-emerald-500 h-full"
                style={{ width: `${stats.cacheHitRate ?? 0}%` }}
              />
            )}
            {stats.cacheCreationTokens > 0 && (
              <div
                className="bg-amber-500 h-full"
                style={{ width: `${stats.cacheCreationRate ?? 0}%` }}
              />
            )}
            {stats.inputTokens > 0 && (
              <div
                className="bg-slate-400 dark:bg-slate-500 h-full"
                style={{ width: `${stats.uncachedInputRate ?? 0}%` }}
              />
            )}
          </div>

          <div className="flex flex-wrap items-center gap-x-4 gap-y-1 text-[11px] text-muted-foreground">
            <Tooltip>
              <TooltipTrigger asChild>
                <span className="inline-flex items-center gap-1.5 cursor-default">
                  <span className="h-2 w-2 rounded-full bg-emerald-500 shrink-0" />
                  <span>{t('droid.sessions.cacheRead')}</span>
                  <span className="font-mono tabular-nums text-foreground">
                    {formatCompactTokens(stats.cacheReadTokens)}
                  </span>
                  <span className="font-mono tabular-nums">
                    ({formatCacheRate(stats.cacheHitRate)})
                  </span>
                </span>
              </TooltipTrigger>
              <TooltipContent>
                {formatExactTokens(stats.cacheReadTokens)}{' '}
                {t('droid.sessions.tokensUnit')}
              </TooltipContent>
            </Tooltip>

            <Tooltip>
              <TooltipTrigger asChild>
                <span className="inline-flex items-center gap-1.5 cursor-default">
                  <span className="h-2 w-2 rounded-full bg-amber-500 shrink-0" />
                  <span>{t('droid.sessions.cacheWrite')}</span>
                  <span className="font-mono tabular-nums text-foreground">
                    {formatCompactTokens(stats.cacheCreationTokens)}
                  </span>
                  <span className="font-mono tabular-nums">
                    ({formatCacheRate(stats.cacheCreationRate)})
                  </span>
                </span>
              </TooltipTrigger>
              <TooltipContent>
                {formatExactTokens(stats.cacheCreationTokens)}{' '}
                {t('droid.sessions.tokensUnit')}
              </TooltipContent>
            </Tooltip>

            <Tooltip>
              <TooltipTrigger asChild>
                <span className="inline-flex items-center gap-1.5 cursor-default">
                  <span className="h-2 w-2 rounded-full bg-slate-400 dark:bg-slate-500 shrink-0" />
                  <span>{t('droid.sessions.uncachedInput')}</span>
                  <span className="font-mono tabular-nums text-foreground">
                    {formatCompactTokens(stats.inputTokens)}
                  </span>
                  <span className="font-mono tabular-nums">
                    ({formatCacheRate(stats.uncachedInputRate)})
                  </span>
                </span>
              </TooltipTrigger>
              <TooltipContent>
                {formatExactTokens(stats.inputTokens)}{' '}
                {t('droid.sessions.tokensUnit')}
              </TooltipContent>
            </Tooltip>
          </div>
        </>
      )}

      {/* Optional inclusive (main + subagents) summary when subagents contributed tokens */}
      {inclusiveStats && (
        <div
          className="pt-1.5 border-t border-border/50 flex flex-wrap items-center gap-x-3 gap-y-1 text-[11px] text-muted-foreground"
          data-testid="session-inclusive-token-stats"
        >
          <span className="font-medium text-foreground/80">
            {t('droid.sessions.inclSubagents')}
          </span>
          <span className="font-mono tabular-nums">
            {t('droid.sessions.totalTokens')}{' '}
            {formatCompactTokens(inclusiveStats.totalTokens)}
          </span>
          <span className="font-mono tabular-nums">
            {t('droid.sessions.totalInput')}{' '}
            {formatCompactTokens(inclusiveStats.totalInputTokens)}
          </span>
          <span className="font-mono tabular-nums">
            {t('droid.sessions.outputTokens')}{' '}
            {formatCompactTokens(inclusiveStats.outputTokens)}
          </span>
          {inclusiveStats.thinkingTokens > 0 && (
            <span className="font-mono tabular-nums">
              {t('droid.sessions.thinkingTokens')}{' '}
              {formatCompactTokens(inclusiveStats.thinkingTokens)}
            </span>
          )}
          <span className="font-mono tabular-nums">
            {t('droid.sessions.cacheHitShort', {
              rate: formatCacheRate(inclusiveStats.cacheHitRate),
            })}
          </span>
        </div>
      )}
    </div>
  )
}
