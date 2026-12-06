import { useState } from 'react'
import { useTranslation } from 'react-i18next'
import {
  CloudDownload,
  Key,
  KeyRound,
  LoaderCircle,
  Pencil,
  Trash2,
  Wifi,
  WifiOff,
} from 'lucide-react'
import { Button } from '@/components/ui/button'
import { Badge } from '@/components/ui/badge'
import {
  Tooltip,
  TooltipContent,
  TooltipTrigger,
} from '@/components/ui/tooltip'
import type { MinimaxProviderTestResult } from '@/lib/bindings'
import { useMinimaxStore } from '@/store/minimax-store'

interface ProviderCardProps {
  providerId: string
  modelCount: number
  hasApiKey: boolean
  api?: string | null
  /** The model the connectivity test runs against. */
  testModelId?: string | null
  onEdit?: () => void
  onDelete?: () => void
  onImport?: () => void
}

export function ProviderCard({
  providerId,
  modelCount,
  hasApiKey,
  api,
  testModelId,
  onEdit,
  onDelete,
  onImport,
}: ProviderCardProps) {
  const { t } = useTranslation()
  const testSavedProviderModel = useMinimaxStore(
    state => state.testSavedProviderModel
  )
  const [isTesting, setIsTesting] = useState(false)
  const [testResult, setTestResult] =
    useState<MinimaxProviderTestResult | null>(null)

  const handleTestConnection = async () => {
    if (isTesting || !testModelId) return

    setIsTesting(true)
    setTestResult(null)
    try {
      const result = await testSavedProviderModel(providerId, testModelId)
      if (result) setTestResult(result)
    } finally {
      setIsTesting(false)
    }
  }

  const renderTestIcon = () => {
    if (isTesting) {
      return <LoaderCircle data-icon="inline-start" className="animate-spin" />
    }
    if (testResult?.success) {
      return (
        <Wifi
          data-icon="inline-start"
          className="text-green-600 dark:text-green-400"
        />
      )
    }
    if (testResult && !testResult.success) {
      return <WifiOff data-icon="inline-start" className="text-destructive" />
    }
    return <Wifi data-icon="inline-start" />
  }

  const renderTooltipContent = () => {
    if (isTesting) {
      return t('minimax.provider.testing')
    }
    if (testResult) {
      return (
        <div className="space-y-1">
          <div
            className={
              'font-medium ' +
              (testResult.success
                ? 'text-green-600 dark:text-green-400'
                : 'text-destructive')
            }
          >
            {testResult.success
              ? t('minimax.provider.testSuccess')
              : t('minimax.provider.testFailed')}
          </div>
          <div className="break-all">{testResult.endpoint}</div>
          <div>
            {t('minimax.provider.testHttpStatus')}:
            {testResult.httpStatus ?? '-'}
          </div>
          {testResult.error && (
            <div className="text-xs break-all">{testResult.error}</div>
          )}
        </div>
      )
    }
    return t('minimax.provider.test')
  }
  return (
    <div className="flex items-center justify-between p-3 border rounded-lg hover:bg-muted/50 transition-colors">
      <div className="flex-1 min-w-0">
        <div className="flex items-center gap-2">
          <span className="font-medium">{providerId}</span>
          {api && (
            <Badge variant="outline" className="text-xs">
              {api}
            </Badge>
          )}
        </div>
        <div className="text-sm text-muted-foreground mt-1">
          {t('minimax.provider.modelsCount', { count: modelCount })}
        </div>
        <div className="flex items-center gap-2 mt-2">
          {hasApiKey ? (
            <Badge variant="secondary" className="text-xs">
              <Key className="h-3 w-3 mr-1" />
              {t('minimax.provider.apiKeyConfigured')}
            </Badge>
          ) : (
            <Badge variant="outline" className="text-xs text-muted-foreground">
              <KeyRound className="h-3 w-3 mr-1" />
              {t('minimax.provider.apiKeyNotConfigured')}
            </Badge>
          )}
        </div>
      </div>
      <div className="flex items-center gap-1 ml-2">
        {onImport && (
          <Button
            variant="ghost"
            size="icon"
            onClick={onImport}
            aria-label={t('minimax.provider.importFromChannel')}
            title={t('minimax.provider.importFromChannel')}
          >
            <CloudDownload className="h-4 w-4" />
          </Button>
        )}
        {onEdit && (
          <Button
            variant="ghost"
            size="icon"
            onClick={onEdit}
            aria-label={t('minimax.provider.edit')}
            title={t('minimax.provider.edit')}
          >
            <Pencil className="h-4 w-4" />
          </Button>
        )}
        {onDelete && (
          <Button
            variant="ghost"
            size="icon"
            onClick={onDelete}
            aria-label={t('minimax.provider.delete')}
            title={t('minimax.provider.delete')}
          >
            <Trash2 className="h-4 w-4" />
          </Button>
        )}
        <Tooltip>
          <TooltipTrigger asChild>
            <Button
              variant="ghost"
              size="icon"
              onClick={() => void handleTestConnection()}
              disabled={isTesting || !testModelId}
              aria-label={t('minimax.provider.test')}
            >
              {renderTestIcon()}
            </Button>
          </TooltipTrigger>
          <TooltipContent className="max-w-xs">
            {renderTooltipContent()}
          </TooltipContent>
        </Tooltip>
      </div>
    </div>
  )
}
