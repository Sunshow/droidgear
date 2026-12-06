import { useTranslation } from 'react-i18next'
import { CheckCircle, XCircle, FolderOpen, Database } from 'lucide-react'
import type { MinimaxConfigStatus } from '@/lib/bindings'

interface ConfigStatusProps {
  status: MinimaxConfigStatus | null
}

export function ConfigStatus({ status }: ConfigStatusProps) {
  const { t } = useTranslation()

  if (!status) return null

  return (
    <div className="rounded-lg border p-3">
      <h3 className="text-sm font-medium text-muted-foreground">
        {t('minimax.configStatus.title')}
      </h3>
      <div className="space-y-1 text-sm">
        <div className="flex items-center gap-2">
          {status.configExists ? (
            <CheckCircle className="h-3.5 w-3.5 text-green-500" />
          ) : (
            <XCircle className="h-3.5 w-3.5 text-muted-foreground" />
          )}
          <span>config.yaml</span>
          <span className="text-muted-foreground text-xs truncate">
            {status.configPath}
          </span>
        </div>
        <div className="flex items-center gap-2">
          <FolderOpen className="h-3.5 w-3.5" />
          <span className="text-muted-foreground">
            {t('minimax.configStatus.dataDir')}
          </span>
          <span className="text-muted-foreground text-xs truncate">
            {status.dataDir}
          </span>
        </div>
        <div className="flex items-center gap-2">
          <Database className="h-3.5 w-3.5" />
          <span>
            {t('minimax.configStatus.counts', {
              providers: status.providerCount,
              models: status.modelCount,
            })}
          </span>
        </div>
      </div>
    </div>
  )
}
