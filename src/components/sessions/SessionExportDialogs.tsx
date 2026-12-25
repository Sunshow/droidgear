import { useTranslation } from 'react-i18next'
import { FileDown, FolderOutput } from 'lucide-react'
import { Button } from '@/components/ui/button'
import {
  Tooltip,
  TooltipContent,
  TooltipTrigger,
} from '@/components/ui/tooltip'
import type { SessionExportController } from '@/hooks/use-session-export'
import type {
  NormalizedBatchSessionItem,
  SessionExportTool,
} from '@/lib/session-export'
import { BatchSessionExportDialog } from './BatchSessionExportDialog'
import { SingleSessionExportDialog } from './SingleSessionExportDialog'

export function SingleSessionExportButton({
  onClick,
  disabled = false,
}: {
  onClick: () => void
  disabled?: boolean
}) {
  const { t } = useTranslation()
  return (
    <Tooltip>
      <TooltipTrigger asChild>
        <Button
          type="button"
          variant="outline"
          size="icon"
          className="h-8 w-8 shrink-0"
          onClick={onClick}
          disabled={disabled}
          aria-label={t('sessions.export.exportMarkdown')}
        >
          <FileDown className="h-4 w-4" />
        </Button>
      </TooltipTrigger>
      <TooltipContent>
        {t('sessions.export.exportSingleTooltip')}
      </TooltipContent>
    </Tooltip>
  )
}

export function BatchSessionExportButton({
  onClick,
  disabled = false,
}: {
  onClick: () => void
  disabled?: boolean
}) {
  const { t } = useTranslation()
  return (
    <Tooltip>
      <TooltipTrigger asChild>
        <Button
          type="button"
          variant="outline"
          size="sm"
          onClick={onClick}
          disabled={disabled}
        >
          <FolderOutput className="h-4 w-4 me-1.5" />
          {t('sessions.export.batchExport')}
        </Button>
      </TooltipTrigger>
      <TooltipContent>{t('sessions.export.batchExportTooltip')}</TooltipContent>
    </Tooltip>
  )
}

export function SessionExportDialogs({
  tool,
  controller,
  batchItems,
  hasMoreSessions = false,
  onEnsureAllLoaded,
}: {
  tool: SessionExportTool
  controller: SessionExportController
  batchItems: NormalizedBatchSessionItem[]
  hasMoreSessions?: boolean
  onEnsureAllLoaded?: () => Promise<void>
}) {
  return (
    <>
      <SingleSessionExportDialog
        open={controller.singleOpen}
        onOpenChange={controller.setSingleOpen}
        session={controller.singleSession}
        loading={controller.singleLoading}
        error={controller.singleError}
      />
      <BatchSessionExportDialog
        open={controller.batchOpen}
        onOpenChange={controller.setBatchOpen}
        tool={tool}
        items={batchItems}
        hasMoreSessions={hasMoreSessions}
        onEnsureAllLoaded={onEnsureAllLoaded}
      />
    </>
  )
}
