import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'

interface MessageWindowBannerProps {
  shownCount: number
  totalCount: number
  batchSize: number
  onLoadEarlier: () => void
  onShowAll: () => void
}

export function MessageWindowBanner({
  shownCount,
  totalCount,
  batchSize,
  onLoadEarlier,
  onShowAll,
}: MessageWindowBannerProps) {
  const { t } = useTranslation()
  const hiddenCount = Math.max(0, totalCount - shownCount)
  if (hiddenCount <= 0) return null

  return (
    <div className="flex items-center justify-between gap-2 rounded-md border bg-muted/40 px-3 py-2 text-xs text-muted-foreground">
      <span>
        {t('sessions.window.showingLatest', {
          shown: shownCount,
          total: totalCount,
        })}
      </span>
      <div className="flex items-center gap-1.5">
        <Button
          variant="outline"
          size="sm"
          className="h-7 text-xs"
          onClick={onLoadEarlier}
        >
          {t('sessions.window.loadEarlier', {
            count: Math.min(batchSize, hiddenCount),
          })}
        </Button>
        <Button
          variant="ghost"
          size="sm"
          className="h-7 text-xs"
          onClick={onShowAll}
        >
          {t('sessions.window.showAll')}
        </Button>
      </div>
    </div>
  )
}
