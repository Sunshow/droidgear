import { useEffect, useState } from 'react'
import { useTranslation } from 'react-i18next'
import { Pencil, Plug, Plus, RefreshCw, Trash2 } from 'lucide-react'
import { toast } from 'sonner'
import { Button } from '@/components/ui/button'
import { Badge } from '@/components/ui/badge'
import { Card, CardContent } from '@/components/ui/card'
import { Switch } from '@/components/ui/switch'
import {
  AlertDialog,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from '@/components/ui/alert-dialog'
import { useAntigravityStore } from '@/store/antigravity-store'
import type { AntigravityMcpServer } from '@/lib/bindings'
import { AntigravityMcpDialog } from './AntigravityMcpDialog'

export function AntigravityMcpPage() {
  const { t } = useTranslation()
  const configStatus = useAntigravityStore(state => state.configStatus)
  const mcpServers = useAntigravityStore(state => state.mcpServers)
  const error = useAntigravityStore(state => state.error)
  const loadConfigStatus = useAntigravityStore(state => state.loadConfigStatus)
  const loadMcpServers = useAntigravityStore(state => state.loadMcpServers)
  const saveMcpServer = useAntigravityStore(state => state.saveMcpServer)
  const toggleMcpServer = useAntigravityStore(state => state.toggleMcpServer)
  const deleteMcpServer = useAntigravityStore(state => state.deleteMcpServer)

  const [dialogOpen, setDialogOpen] = useState(false)
  const [editingServer, setEditingServer] = useState<
    AntigravityMcpServer | undefined
  >()
  const [deletingName, setDeletingName] = useState<string | null>(null)

  useEffect(() => {
    void loadConfigStatus()
    void loadMcpServers()
  }, [loadConfigStatus, loadMcpServers])

  const handleSave = async (server: AntigravityMcpServer) => {
    const ok = await saveMcpServer(server)
    if (ok) {
      toast.success(t('antigravity.mcp.saved'))
    } else {
      toast.error(
        useAntigravityStore.getState().error ?? t('antigravity.mcp.saveFailed')
      )
    }
    return ok
  }

  const handleToggle = async (name: string, enabled: boolean) => {
    const ok = await toggleMcpServer(name, !enabled)
    if (!ok) {
      toast.error(
        useAntigravityStore.getState().error ?? t('antigravity.mcp.saveFailed')
      )
    }
  }

  const handleConfirmDelete = async () => {
    if (!deletingName) return
    const ok = await deleteMcpServer(deletingName)
    if (ok) {
      toast.success(t('antigravity.mcp.deleted'))
    } else {
      toast.error(
        useAntigravityStore.getState().error ??
          t('antigravity.mcp.deleteFailed')
      )
    }
    setDeletingName(null)
  }

  return (
    <div className="flex flex-col h-full">
      <div className="flex items-center justify-between p-4 border-b">
        <div>
          <h1 className="text-xl font-semibold">
            {t('antigravity.mcp.title')}
          </h1>
          <p className="text-xs text-muted-foreground mt-0.5">
            {t('antigravity.mcp.subtitle')}
            {configStatus?.mcpConfigPath
              ? ` · ${configStatus.mcpConfigPath}`
              : ''}
          </p>
        </div>
        <div className="flex items-center gap-2">
          <Button
            variant="outline"
            size="sm"
            onClick={() => void loadMcpServers()}
          >
            <RefreshCw className="h-4 w-4 mr-1.5" />
            {t('common.refresh')}
          </Button>
          <Button
            size="sm"
            onClick={() => {
              setEditingServer(undefined)
              setDialogOpen(true)
            }}
          >
            <Plus className="h-4 w-4 mr-1.5" />
            {t('antigravity.mcp.addServer')}
          </Button>
        </div>
      </div>

      <div className="flex-1 overflow-y-auto p-4 space-y-3">
        {error && (
          <div className="rounded-md border border-destructive/40 bg-destructive/10 px-3 py-2 text-xs text-destructive">
            {error}
          </div>
        )}

        {mcpServers.length === 0 ? (
          <Card className="py-0 gap-0">
            <CardContent className="flex flex-col items-center justify-center py-8 text-center text-muted-foreground">
              <Plug className="h-8 w-8 mb-3 opacity-50" />
              <p className="text-sm font-medium">
                {t('antigravity.mcp.empty')}
              </p>
              <p className="text-xs mt-1">{t('antigravity.mcp.emptyHint')}</p>
            </CardContent>
          </Card>
        ) : (
          mcpServers.map(server => {
            const envCount = Object.keys(server.config.env ?? {}).length
            const headerCount = Object.keys(server.config.headers ?? {}).length
            const summary =
              server.config.transport === 'stdio'
                ? [server.config.command, ...(server.config.args ?? [])]
                    .filter(Boolean)
                    .join(' ')
                : (server.config.url ?? '')

            return (
              <Card key={server.name} className="py-0 gap-0">
                <CardContent className="flex items-center justify-between gap-4 px-3.5 py-2.5">
                  <div className="min-w-0 flex-1 space-y-1">
                    <div className="flex items-center gap-2 flex-wrap">
                      <span className="font-medium text-sm">{server.name}</span>
                      <Badge variant="outline" className="text-[11px]">
                        {server.config.transport === 'stdio'
                          ? 'stdio'
                          : 'Streamable HTTP'}
                      </Badge>
                      {server.config.disabled && (
                        <Badge variant="secondary" className="text-[11px]">
                          {t('antigravity.mcp.disabled')}
                        </Badge>
                      )}
                      {envCount > 0 && (
                        <Badge variant="secondary" className="text-[11px]">
                          {envCount} env
                        </Badge>
                      )}
                      {headerCount > 0 && (
                        <Badge variant="secondary" className="text-[11px]">
                          {headerCount} headers
                        </Badge>
                      )}
                      {server.config.timeoutSeconds !== undefined &&
                        server.config.timeoutSeconds !== null && (
                          <Badge variant="secondary" className="text-[11px]">
                            {server.config.timeoutSeconds < 0
                              ? t('antigravity.mcp.noTimeout')
                              : `${server.config.timeoutSeconds}s`}
                          </Badge>
                        )}
                    </div>
                    <p className="text-xs font-mono text-muted-foreground truncate">
                      {summary}
                    </p>
                  </div>
                  <div className="flex items-center gap-2 shrink-0">
                    <Switch
                      checked={!server.config.disabled}
                      onCheckedChange={checked =>
                        void handleToggle(server.name, checked)
                      }
                      aria-label={server.name}
                    />
                    <Button
                      variant="ghost"
                      size="icon-sm"
                      onClick={() => {
                        setEditingServer(server)
                        setDialogOpen(true)
                      }}
                      title={t('common.edit')}
                    >
                      <Pencil className="h-4 w-4" />
                    </Button>
                    <Button
                      variant="ghost"
                      size="icon-sm"
                      onClick={() => setDeletingName(server.name)}
                      title={t('common.delete')}
                    >
                      <Trash2 className="h-4 w-4 text-destructive" />
                    </Button>
                  </div>
                </CardContent>
              </Card>
            )
          })
        )}
      </div>

      <AntigravityMcpDialog
        open={dialogOpen}
        onOpenChange={setDialogOpen}
        server={editingServer}
        onSave={handleSave}
      />

      <AlertDialog
        open={deletingName !== null}
        onOpenChange={open => !open && setDeletingName(null)}
      >
        <AlertDialogContent onCloseAutoFocus={e => e.preventDefault()}>
          <AlertDialogHeader>
            <AlertDialogTitle>
              {t('antigravity.mcp.deleteConfirmTitle')}
            </AlertDialogTitle>
            <AlertDialogDescription>
              {t('antigravity.mcp.deleteConfirmDesc', {
                name: deletingName ?? '',
              })}
            </AlertDialogDescription>
          </AlertDialogHeader>
          <AlertDialogFooter>
            <AlertDialogCancel>{t('common.cancel')}</AlertDialogCancel>
            <Button
              variant="destructive"
              onClick={() => void handleConfirmDelete()}
            >
              {t('common.delete')}
            </Button>
          </AlertDialogFooter>
        </AlertDialogContent>
      </AlertDialog>
    </div>
  )
}
