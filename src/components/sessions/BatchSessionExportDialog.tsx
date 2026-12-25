import { useEffect, useState } from 'react'
import { useTranslation } from 'react-i18next'
import {
  ArrowDownNarrowWide,
  ArrowUpWideNarrow,
  Clock,
  FolderOutput,
  Loader2,
  RotateCcw,
  Search,
  X,
} from 'lucide-react'
import { open as openDialog } from '@tauri-apps/plugin-dialog'
import { toast } from 'sonner'
import { Badge } from '@/components/ui/badge'
import { Button } from '@/components/ui/button'
import { Checkbox } from '@/components/ui/checkbox'
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from '@/components/ui/dialog'
import { Input } from '@/components/ui/input'
import { Label } from '@/components/ui/label'
import { ScrollArea } from '@/components/ui/scroll-area'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@/components/ui/select'
import { commands } from '@/lib/bindings'
import {
  SESSION_TOOL_LABELS,
  type NormalizedBatchSessionItem,
  type SessionExportRole,
  type SessionExportSortOrder,
  type SessionExportTool,
} from '@/lib/session-export'
import { formatCompactTokens } from '@/lib/session-tokens'
import { cn } from '@/lib/utils'
import { useUIStore } from '@/store/ui-store'

export interface BatchSessionExportDialogProps {
  open: boolean
  onOpenChange: (open: boolean) => void
  tool: SessionExportTool
  items: NormalizedBatchSessionItem[]
  hasMoreSessions?: boolean
  onEnsureAllLoaded?: () => Promise<void>
}

const RECENT_SESSION_PRESETS = [5, 10, 20] as const
const ALL_FILTER_VALUE = '__all__'

export function BatchSessionExportDialog({
  open,
  onOpenChange,
  tool,
  items,
  hasMoreSessions = false,
  onEnsureAllLoaded,
}: BatchSessionExportDialogProps) {
  const { t } = useTranslation()
  const [loadingMore, setLoadingMore] = useState(false)

  useEffect(() => {
    if (!open || !hasMoreSessions || !onEnsureAllLoaded) return
    let active = true
    void Promise.resolve()
      .then(() => {
        if (active) setLoadingMore(true)
        return onEnsureAllLoaded()
      })
      .finally(() => {
        if (active) setLoadingMore(false)
      })
    return () => {
      active = false
    }
  }, [open, hasMoreSessions, onEnsureAllLoaded])

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent
        className="sm:max-w-4xl h-[88vh] max-h-[88vh] flex flex-col gap-3 p-5 overflow-hidden"
        onCloseAutoFocus={e => e.preventDefault()}
      >
        <DialogHeader className="shrink-0">
          <div className="flex items-center gap-2">
            <DialogTitle>
              {t('sessions.export.batch.title', {
                tool: SESSION_TOOL_LABELS[tool],
              })}
            </DialogTitle>
            {loadingMore && (
              <span className="inline-flex items-center gap-1 text-xs text-muted-foreground">
                <Loader2 className="h-3.5 w-3.5 animate-spin" />
                {t('sessions.export.batch.loadingMore')}
              </span>
            )}
          </div>
          <DialogDescription>
            {t('sessions.export.batch.description')}
          </DialogDescription>
        </DialogHeader>

        {open && (
          <BatchSessionExportBody
            key={tool}
            tool={tool}
            items={items}
            onClose={() => onOpenChange(false)}
          />
        )}
      </DialogContent>
    </Dialog>
  )
}

type SelectionState =
  | { mode: 'all-filtered' }
  | { mode: 'manual'; uids: Set<string> }

type MessageScopeMode = 'all' | 'recent_turns' | 'recent_messages'

function BatchSessionExportBody({
  tool,
  items,
  onClose,
}: {
  tool: SessionExportTool
  items: NormalizedBatchSessionItem[]
  onClose: () => void
}) {
  const { t } = useTranslation()

  // Session-level filters
  const [sessionKeyword, setSessionKeyword] = useState('')
  const [projectFilter, setProjectFilter] = useState(ALL_FILTER_VALUE)
  const [modelFilter, setModelFilter] = useState(ALL_FILTER_VALUE)
  const [sourceFilter, setSourceFilter] = useState(ALL_FILTER_VALUE)
  const [hideEmpty, setHideEmpty] = useState(true)

  // Session selection state
  const [selection, setSelection] = useState<SelectionState>({
    mode: 'all-filtered',
  })
  const [lastClickedPos, setLastClickedPos] = useState<number | null>(null)
  const [customSessionCount, setCustomSessionCount] = useState('10')

  // Per-session export options
  const [sortOrder, setSortOrder] = useState<SessionExportSortOrder>('asc')
  const [includeMetadata, setIncludeMetadata] = useState(false)
  const [includeThinking, setIncludeThinking] = useState(false)
  const [includeTools, setIncludeTools] = useState(false)
  const [includeTimestamps, setIncludeTimestamps] = useState(true)
  const [onlyActive, setOnlyActive] = useState(true)
  const [roles, setRoles] = useState<SessionExportRole[]>([])
  const [scopeMode, setScopeMode] = useState<MessageScopeMode>('all')
  const [scopeCount, setScopeCount] = useState('5')
  const [messageKeyword, setMessageKeyword] = useState('')
  const [exporting, setExporting] = useState(false)

  const distinctProjects = Array.from(
    new Set(items.map(i => i.project).filter(Boolean))
  ).sort()

  const formatItemModel = (item: NormalizedBatchSessionItem) =>
    item.modelProvider && item.model
      ? `${item.modelProvider}/${item.model}`
      : item.model || item.modelProvider

  const distinctModels = Array.from(
    new Set(items.map(formatItemModel).filter(Boolean))
  ).sort()

  const distinctSources = Array.from(
    new Set(items.map(i => i.source).filter(Boolean))
  ).sort()

  const needle = sessionKeyword.trim().toLowerCase()
  const filteredSessions = items.filter(item => {
    if (hideEmpty && item.isEmptySession) return false
    if (projectFilter !== ALL_FILTER_VALUE && item.project !== projectFilter) {
      return false
    }
    if (
      modelFilter !== ALL_FILTER_VALUE &&
      formatItemModel(item) !== modelFilter
    ) {
      return false
    }
    if (sourceFilter !== ALL_FILTER_VALUE && item.source !== sourceFilter) {
      return false
    }
    if (needle && !item.searchText.includes(needle)) {
      return false
    }
    return true
  })

  const effectiveSelectedSet: Set<string> =
    selection.mode === 'all-filtered'
      ? new Set(filteredSessions.map(s => s.uid))
      : selection.uids

  const selectedSessions = items.filter(s => effectiveSelectedSet.has(s.uid))

  const hasSessionFilter =
    needle.length > 0 ||
    projectFilter !== ALL_FILTER_VALUE ||
    modelFilter !== ALL_FILTER_VALUE ||
    sourceFilter !== ALL_FILTER_VALUE ||
    !hideEmpty

  const handleResetSessionFilters = () => {
    setSessionKeyword('')
    setProjectFilter(ALL_FILTER_VALUE)
    setModelFilter(ALL_FILTER_VALUE)
    setSourceFilter(ALL_FILTER_VALUE)
    setHideEmpty(true)
  }

  const handleSessionClick = (
    item: NormalizedBatchSessionItem,
    posInList: number,
    shiftKey: boolean
  ) => {
    const next = new Set(effectiveSelectedSet)
    const targetChecked = !next.has(item.uid)

    if (
      shiftKey &&
      lastClickedPos !== null &&
      lastClickedPos >= 0 &&
      lastClickedPos < filteredSessions.length
    ) {
      const start = Math.min(lastClickedPos, posInList)
      const end = Math.max(lastClickedPos, posInList)
      for (let i = start; i <= end; i += 1) {
        const row = filteredSessions[i]
        if (!row) continue
        if (targetChecked) {
          next.add(row.uid)
        } else {
          next.delete(row.uid)
        }
      }
    } else if (targetChecked) {
      next.add(item.uid)
    } else {
      next.delete(item.uid)
    }

    setSelection({ mode: 'manual', uids: next })
    setLastClickedPos(posInList)
  }

  const handleSelectAllFiltered = () => {
    setSelection({
      mode: 'manual',
      uids: new Set(filteredSessions.map(s => s.uid)),
    })
  }

  const handleSelectNone = () => {
    setSelection({ mode: 'manual', uids: new Set() })
  }

  const handleSelectInvert = () => {
    const next = new Set(effectiveSelectedSet)
    for (const s of filteredSessions) {
      if (next.has(s.uid)) {
        next.delete(s.uid)
      } else {
        next.add(s.uid)
      }
    }
    setSelection({ mode: 'manual', uids: next })
  }

  const handleSelectRecentSessions = (count: number) => {
    if (count <= 0) return
    const latest = filteredSessions.slice(0, count).map(s => s.uid)
    setSelection({ mode: 'manual', uids: new Set(latest) })
  }

  const handleApplyCustomSessionCount = () => {
    const parsed = Number.parseInt(customSessionCount, 10)
    if (!Number.isFinite(parsed) || parsed <= 0) return
    handleSelectRecentSessions(parsed)
  }

  const toggleRole = (role: SessionExportRole) => {
    setRoles(prev =>
      prev.includes(role) ? prev.filter(r => r !== role) : [...prev, role]
    )
  }

  const formatDate = (ms: number) => {
    if (!Number.isFinite(ms) || ms <= 0) return ''
    return new Date(ms).toLocaleDateString(undefined, {
      year: 'numeric',
      month: 'short',
      day: 'numeric',
      hour: '2-digit',
      minute: '2-digit',
    })
  }

  const handleBatchExport = async () => {
    if (selectedSessions.length === 0) return
    try {
      const lastDir = useUIStore.getState().lastSessionExportPath
      const pickedDir = await openDialog({
        directory: true,
        multiple: false,
        defaultPath: lastDir ?? undefined,
      })
      if (!pickedDir) return

      useUIStore.getState().setLastSessionExportPath(pickedDir)
      setExporting(true)

      const parsedScope = Number.parseInt(scopeCount, 10)
      const validScopeCount =
        Number.isFinite(parsedScope) && parsedScope > 0 ? parsedScope : null

      const result = await commands.batchExportSessions({
        tool,
        outputDir: pickedDir,
        targets: selectedSessions.map(s => ({
          key: s.key,
          source: s.source || null,
          titleOverride: s.title || null,
        })),
        options: {
          selectedIndices: null,
          sortOrder,
          includeMetadata,
          includeThinking,
          includeTools,
          includeTimestamps,
          onlyActive,
          roles: roles.length > 0 ? roles : null,
          keyword: messageKeyword.trim() || null,
          recentTurns: scopeMode === 'recent_turns' ? validScopeCount : null,
          recentMessages:
            scopeMode === 'recent_messages' ? validScopeCount : null,
        },
      })

      if (result.status === 'error') {
        toast.error(
          t('sessions.export.batch.exportFailed', { error: result.error })
        )
        return
      }

      const data = result.data
      if (data.failedCount > 0) {
        toast.warning(
          t('sessions.export.batch.exportPartial', {
            exported: data.exportedCount,
            failed: data.failedCount,
          })
        )
      } else {
        toast.success(
          t('sessions.export.batch.exportSuccess', {
            count: data.exportedCount,
            dir: data.outputDir,
          })
        )
      }
      if (data.exportedCount > 0) {
        onClose()
      }
    } catch (err) {
      toast.error(
        t('sessions.export.batch.exportFailed', { error: String(err) })
      )
    } finally {
      setExporting(false)
    }
  }

  return (
    <div className="flex-1 min-h-0 flex flex-col gap-2.5">
      {/* Session List Filter Bar */}
      <div className="rounded-md border bg-muted/20 p-2.5 space-y-2 shrink-0">
        <div className="flex flex-wrap items-center gap-2">
          <div className="relative flex-1 min-w-[200px]">
            <Search className="h-3.5 w-3.5 text-muted-foreground absolute start-2.5 top-1/2 -translate-y-1/2 pointer-events-none" />
            <Input
              value={sessionKeyword}
              onChange={e => setSessionKeyword(e.target.value)}
              placeholder={t('sessions.export.batch.searchPlaceholder')}
              className="h-8 ps-8 pe-7 text-xs"
            />
            {sessionKeyword && (
              <button
                type="button"
                onClick={() => setSessionKeyword('')}
                className="absolute end-2 top-1/2 -translate-y-1/2 text-muted-foreground hover:text-foreground"
              >
                <X className="h-3.5 w-3.5" />
              </button>
            )}
          </div>

          {distinctProjects.length > 0 && (
            <Select value={projectFilter} onValueChange={setProjectFilter}>
              <SelectTrigger className="h-8 w-44 text-xs">
                <SelectValue
                  placeholder={t('sessions.export.batch.allProjects')}
                />
              </SelectTrigger>
              <SelectContent>
                <SelectItem value={ALL_FILTER_VALUE}>
                  {t('sessions.export.batch.allProjects')}
                </SelectItem>
                {distinctProjects.map(proj => (
                  <SelectItem key={proj} value={proj}>
                    {proj}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          )}

          {distinctModels.length > 0 && (
            <Select value={modelFilter} onValueChange={setModelFilter}>
              <SelectTrigger className="h-8 w-44 text-xs">
                <SelectValue
                  placeholder={t('sessions.export.batch.allModels')}
                />
              </SelectTrigger>
              <SelectContent>
                <SelectItem value={ALL_FILTER_VALUE}>
                  {t('sessions.export.batch.allModels')}
                </SelectItem>
                {distinctModels.map(m => (
                  <SelectItem key={m} value={m}>
                    {m}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          )}

          {distinctSources.length > 0 && (
            <Select value={sourceFilter} onValueChange={setSourceFilter}>
              <SelectTrigger className="h-8 w-32 text-xs">
                <SelectValue
                  placeholder={t('sessions.export.batch.allSources')}
                />
              </SelectTrigger>
              <SelectContent>
                <SelectItem value={ALL_FILTER_VALUE}>
                  {t('sessions.export.batch.allSources')}
                </SelectItem>
                {distinctSources.map(src => (
                  <SelectItem key={src} value={src}>
                    {src}
                  </SelectItem>
                ))}
              </SelectContent>
            </Select>
          )}

          <label className="flex items-center gap-1.5 text-xs cursor-pointer px-1">
            <Checkbox
              checked={hideEmpty}
              onCheckedChange={v => setHideEmpty(v === true)}
            />
            <span>{t('sessions.export.batch.hideEmpty')}</span>
          </label>

          {hasSessionFilter && (
            <Button
              type="button"
              variant="ghost"
              size="sm"
              className="h-7 px-2 text-xs text-muted-foreground"
              onClick={handleResetSessionFilters}
            >
              <RotateCcw className="h-3 w-3 me-1" />
              {t('sessions.export.single.clearFilters')}
            </Button>
          )}
        </div>

        {/* Quick Session Selection */}
        <div className="flex flex-wrap items-center justify-between gap-2">
          <div className="flex flex-wrap items-center gap-1">
            <span className="text-xs text-muted-foreground me-1">
              {t('sessions.export.single.quickSelect')}:
            </span>
            <Button
              type="button"
              variant="outline"
              size="sm"
              className="h-7 px-2 text-xs"
              onClick={handleSelectAllFiltered}
            >
              {t('sessions.export.single.selectAll')}
            </Button>
            <Button
              type="button"
              variant="outline"
              size="sm"
              className="h-7 px-2 text-xs"
              onClick={handleSelectNone}
            >
              {t('sessions.export.single.selectNone')}
            </Button>
            <Button
              type="button"
              variant="outline"
              size="sm"
              className="h-7 px-2 text-xs"
              onClick={handleSelectInvert}
            >
              {t('sessions.export.single.selectInvert')}
            </Button>
            {(needle.length > 0 ||
              projectFilter !== ALL_FILTER_VALUE ||
              modelFilter !== ALL_FILTER_VALUE ||
              sourceFilter !== ALL_FILTER_VALUE) && (
              <Button
                type="button"
                variant="secondary"
                size="sm"
                className="h-7 px-2 text-xs"
                onClick={handleSelectAllFiltered}
              >
                {t('sessions.export.single.selectFiltered', {
                  count: filteredSessions.length,
                })}
              </Button>
            )}

            <span className="mx-1 h-4 w-px bg-border" />

            {RECENT_SESSION_PRESETS.map(count => (
              <Button
                key={count}
                type="button"
                variant="outline"
                size="sm"
                className="h-7 px-2 text-xs"
                onClick={() => handleSelectRecentSessions(count)}
              >
                {t('sessions.export.batch.recentSessionsPreset', { count })}
              </Button>
            ))}
          </div>

          <div className="flex items-center gap-1.5">
            <Label className="text-xs text-muted-foreground">
              {t('sessions.export.single.customRecentLabel')}
            </Label>
            <Input
              type="number"
              min={1}
              value={customSessionCount}
              onChange={e => setCustomSessionCount(e.target.value)}
              onKeyDown={e => {
                if (e.key === 'Enter') {
                  e.preventDefault()
                  handleApplyCustomSessionCount()
                }
              }}
              className="h-7 w-16 px-2 text-xs"
            />
            <span className="text-xs text-muted-foreground">
              {t('sessions.export.batch.unitSessions')}
            </span>
            <Button
              type="button"
              variant="secondary"
              size="sm"
              className="h-7 px-2.5 text-xs"
              onClick={handleApplyCustomSessionCount}
            >
              {t('sessions.export.single.applyRecent')}
            </Button>
          </div>
        </div>
      </div>

      {/* Session Checklist */}
      <ScrollArea className="flex-1 min-h-0 border rounded-md [&_[data-slot=scroll-area-viewport]>div]:!block">
        {filteredSessions.length === 0 ? (
          <div className="p-8 text-center text-xs text-muted-foreground">
            {t('sessions.export.batch.noMatchingSessions')}
          </div>
        ) : (
          <div className="divide-y">
            {filteredSessions.map((item, pos) => {
              const isChecked = effectiveSelectedSet.has(item.uid)
              const modelStr = formatItemModel(item)
              return (
                <div
                  key={item.uid}
                  onClick={e => handleSessionClick(item, pos, e.shiftKey)}
                  className={cn(
                    'flex items-start gap-2.5 px-3 py-2 cursor-pointer transition-colors select-none text-start',
                    isChecked
                      ? 'bg-accent/40 hover:bg-accent/60'
                      : 'hover:bg-muted/50 opacity-75'
                  )}
                >
                  <Checkbox
                    checked={isChecked}
                    onClick={e => e.stopPropagation()}
                    onCheckedChange={() => handleSessionClick(item, pos, false)}
                    className="mt-0.5"
                  />
                  <div className="flex-1 min-w-0">
                    <div className="flex items-center justify-between gap-2">
                      <span className="font-medium text-xs truncate">
                        {item.title || item.id}
                      </span>
                      <div className="flex items-center gap-1.5 shrink-0">
                        {item.source && (
                          <Badge
                            variant="outline"
                            className="text-[10px] px-1.5 py-0 h-4"
                          >
                            {item.source}
                          </Badge>
                        )}
                        {modelStr && (
                          <Badge
                            variant="secondary"
                            className="text-[10px] px-1.5 py-0 h-4 max-w-[180px] truncate"
                          >
                            {modelStr}
                          </Badge>
                        )}
                        {item.tokenStats.hasUsage && (
                          <Badge
                            variant="outline"
                            className="text-[10px] font-mono px-1.5 py-0 h-4"
                          >
                            {formatCompactTokens(item.tokenStats.totalTokens)}
                          </Badge>
                        )}
                      </div>
                    </div>
                    <div className="flex items-center justify-between gap-2 mt-1 text-[11px] text-muted-foreground">
                      <span className="truncate font-mono">
                        {item.project || item.id}
                      </span>
                      <span className="shrink-0 flex items-center gap-1">
                        <Clock className="h-3 w-3" />
                        {formatDate(item.modifiedAt)}
                      </span>
                    </div>
                  </div>
                </div>
              )
            })}
          </div>
        )}
      </ScrollArea>

      {/* Per-Session Export Options */}
      <div className="rounded-md border bg-muted/20 p-2.5 space-y-2 shrink-0">
        <div className="flex flex-wrap items-center justify-between gap-2">
          <span className="text-xs font-medium">
            {t('sessions.export.batch.perSessionOptions')}
          </span>
          <div className="flex flex-wrap items-center gap-2">
            <div className="flex items-center gap-1.5">
              <span className="text-xs text-muted-foreground">
                {t('sessions.export.batch.messageScope')}:
              </span>
              <Select
                value={scopeMode}
                onValueChange={v => setScopeMode(v as MessageScopeMode)}
              >
                <SelectTrigger className="h-7 w-40 text-xs px-2">
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value="all">
                    {t('sessions.export.batch.scopeAll')}
                  </SelectItem>
                  <SelectItem value="recent_turns">
                    {t('sessions.export.batch.scopeRecentTurns')}
                  </SelectItem>
                  <SelectItem value="recent_messages">
                    {t('sessions.export.batch.scopeRecentMessages')}
                  </SelectItem>
                </SelectContent>
              </Select>
              {scopeMode !== 'all' && (
                <Input
                  type="number"
                  min={1}
                  value={scopeCount}
                  onChange={e => setScopeCount(e.target.value)}
                  className="h-7 w-16 px-2 text-xs"
                />
              )}
            </div>

            <div className="flex items-center gap-1">
              <Button
                type="button"
                size="sm"
                variant={sortOrder === 'asc' ? 'secondary' : 'outline'}
                className="h-7 text-xs px-2"
                onClick={() => setSortOrder('asc')}
              >
                <ArrowDownNarrowWide className="h-3 w-3 me-1" />
                {t('sessions.export.single.sortAsc')}
              </Button>
              <Button
                type="button"
                size="sm"
                variant={sortOrder === 'desc' ? 'secondary' : 'outline'}
                className="h-7 text-xs px-2"
                onClick={() => setSortOrder('desc')}
              >
                <ArrowUpWideNarrow className="h-3 w-3 me-1" />
                {t('sessions.export.single.sortDesc')}
              </Button>
            </div>
          </div>
        </div>

        <div className="flex flex-wrap items-center justify-between gap-2">
          <div className="flex flex-wrap items-center gap-1">
            <span className="text-xs text-muted-foreground me-1">
              {t('sessions.export.single.roleFilter')}:
            </span>
            <Button
              type="button"
              size="sm"
              variant={roles.length === 0 ? 'secondary' : 'ghost'}
              className="h-6 px-2 text-xs"
              onClick={() => setRoles([])}
            >
              {t('sessions.export.single.roleAll')}
            </Button>
            {(
              [
                ['user', 'roleUser'],
                ['assistant', 'roleAssistant'],
                ['tool', 'roleTool'],
                ['system', 'roleSystem'],
              ] as const
            ).map(([roleKey, labelKey]) => (
              <Button
                key={roleKey}
                type="button"
                size="sm"
                variant={roles.includes(roleKey) ? 'secondary' : 'ghost'}
                className="h-6 px-2 text-xs"
                onClick={() => toggleRole(roleKey)}
              >
                {t(`sessions.export.single.${labelKey}`)}
              </Button>
            ))}
          </div>

          <Input
            value={messageKeyword}
            onChange={e => setMessageKeyword(e.target.value)}
            placeholder={t('sessions.export.batch.messageKeywordPlaceholder')}
            className="h-7 w-56 text-xs"
          />
        </div>

        <div className="flex flex-wrap items-center gap-x-3 gap-y-1">
          <label className="flex items-center gap-1.5 text-xs cursor-pointer">
            <Checkbox
              checked={includeMetadata}
              onCheckedChange={v => setIncludeMetadata(v === true)}
            />
            <span>{t('sessions.export.single.includeMetadata')}</span>
          </label>
          <label className="flex items-center gap-1.5 text-xs cursor-pointer">
            <Checkbox
              checked={includeThinking}
              onCheckedChange={v => setIncludeThinking(v === true)}
            />
            <span>{t('sessions.export.single.includeThinking')}</span>
          </label>
          <label className="flex items-center gap-1.5 text-xs cursor-pointer">
            <Checkbox
              checked={includeTools}
              onCheckedChange={v => setIncludeTools(v === true)}
            />
            <span>{t('sessions.export.single.includeTools')}</span>
          </label>
          <label className="flex items-center gap-1.5 text-xs cursor-pointer">
            <Checkbox
              checked={includeTimestamps}
              onCheckedChange={v => setIncludeTimestamps(v === true)}
            />
            <span>{t('sessions.export.single.includeTimestamps')}</span>
          </label>
          <label className="flex items-center gap-1.5 text-xs cursor-pointer">
            <Checkbox
              checked={onlyActive}
              onCheckedChange={v => setOnlyActive(v === true)}
            />
            <span>{t('sessions.export.single.onlyActive')}</span>
          </label>
        </div>
      </div>

      {/* Footer */}
      <DialogFooter className="flex items-center justify-between sm:justify-between gap-2 pt-1 shrink-0">
        <span className="text-xs text-muted-foreground">
          {t('sessions.export.batch.selectionSummary', {
            selected: selectedSessions.length,
            total: items.length,
            filtered: filteredSessions.length,
          })}
        </span>
        <div className="flex items-center gap-2">
          <Button
            type="button"
            variant="outline"
            size="sm"
            onClick={onClose}
            disabled={exporting}
          >
            {t('common.cancel')}
          </Button>
          <Button
            type="button"
            size="sm"
            onClick={() => void handleBatchExport()}
            disabled={selectedSessions.length === 0 || exporting}
          >
            {exporting ? (
              <>
                <Loader2 className="h-3.5 w-3.5 me-1.5 animate-spin" />
                {t('sessions.export.batch.exporting')}
              </>
            ) : (
              <>
                <FolderOutput className="h-3.5 w-3.5 me-1.5" />
                {t('sessions.export.batch.exportToFolder', {
                  count: selectedSessions.length,
                })}
              </>
            )}
          </Button>
        </div>
      </DialogFooter>
    </div>
  )
}
