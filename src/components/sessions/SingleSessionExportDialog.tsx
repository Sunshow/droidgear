import { useEffect, useRef, useState } from 'react'
import { useTranslation } from 'react-i18next'
import type { BundledTheme } from 'shiki'
import {
  ArrowDownNarrowWide,
  ArrowUpWideNarrow,
  Columns2,
  Copy,
  Eye,
  FileCode2,
  FileDown,
  Loader2,
  RotateCcw,
  Search,
  X,
} from 'lucide-react'
import { Streamdown } from 'streamdown'
import { save } from '@tauri-apps/plugin-dialog'
import { writeTextFile } from '@tauri-apps/plugin-fs'
import { writeText } from '@tauri-apps/plugin-clipboard-manager'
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
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs'
import {
  Tooltip,
  TooltipContent,
  TooltipTrigger,
} from '@/components/ui/tooltip'
import { useTheme } from '@/hooks/use-theme'
import {
  extractParentDirectory,
  filterSessionMessages,
  formatMessageTimestamp,
  getIndicesForRecentMessages,
  getIndicesForRecentTurns,
  renderSessionMarkdown,
  resolveMessagesForExport,
  suggestSessionFilename,
  type NormalizedExportMessage,
  type NormalizedExportSession,
  type SessionExportRole,
  type SessionExportSortOrder,
  type SingleSessionFilterOptions,
} from '@/lib/session-export'
import { cn } from '@/lib/utils'
import { useUIStore } from '@/store/ui-store'

export interface SingleSessionExportDialogProps {
  open: boolean
  onOpenChange: (open: boolean) => void
  session: NormalizedExportSession | null
  loading?: boolean
  error?: string | null
}

type PreviewLayoutMode = 'split' | 'rendered' | 'source'

const RECENT_TURN_PRESETS = [1, 3, 5, 10] as const

export function SingleSessionExportDialog({
  open,
  onOpenChange,
  session,
  loading = false,
  error = null,
}: SingleSessionExportDialogProps) {
  const { t } = useTranslation()

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent
        className="sm:max-w-5xl h-[88vh] max-h-[88vh] flex flex-col gap-3 p-5 overflow-hidden"
        onCloseAutoFocus={e => e.preventDefault()}
      >
        <DialogHeader className="shrink-0">
          <DialogTitle>{t('sessions.export.single.title')}</DialogTitle>
          <DialogDescription className="truncate">
            {t('sessions.export.single.description', {
              title: session?.title || '—',
            })}
          </DialogDescription>
        </DialogHeader>

        {loading ? (
          <div className="flex-1 flex items-center justify-center gap-2 text-sm text-muted-foreground">
            <Loader2 className="h-4 w-4 animate-spin" />
            <span>{t('sessions.export.single.loadingDetail')}</span>
          </div>
        ) : error ? (
          <div className="flex-1 flex items-center justify-center p-4 text-sm text-destructive">
            {error}
          </div>
        ) : session ? (
          <SingleSessionExportBody
            key={`${session.tool}:${session.id}:${session.modifiedAt}:${session.messages.length}`}
            session={session}
            onClose={() => onOpenChange(false)}
          />
        ) : null}
      </DialogContent>
    </Dialog>
  )
}

function SingleSessionExportBody({
  session,
  onClose,
}: {
  session: NormalizedExportSession
  onClose: () => void
}) {
  const { t } = useTranslation()
  const { theme } = useTheme()

  const [systemPrefersDark, setSystemPrefersDark] = useState(
    () => window.matchMedia('(prefers-color-scheme: dark)').matches
  )

  useEffect(() => {
    if (theme !== 'system') return
    const mq = window.matchMedia('(prefers-color-scheme: dark)')
    const onChange = (e: MediaQueryListEvent) => setSystemPrefersDark(e.matches)
    mq.addEventListener('change', onChange)
    return () => mq.removeEventListener('change', onChange)
  }, [theme])

  const isDark = theme === 'dark' || (theme === 'system' && systemPrefersDark)
  const shikiTheme: [BundledTheme, BundledTheme] = isDark
    ? ['github-light', 'github-dark']
    : ['github-light', 'github-light']

  const [keyword, setKeyword] = useState('')
  const [roles, setRoles] = useState<SessionExportRole[]>([])
  const [sortOrder, setSortOrder] = useState<SessionExportSortOrder>('asc')
  // Default: only Timestamps checked; Metadata, Thinking, and Tools unchecked
  const [includeMetadata, setIncludeMetadata] = useState(false)
  const [includeThinking, setIncludeThinking] = useState(false)
  const [includeTools, setIncludeTools] = useState(false)
  const [includeTimestamps, setIncludeTimestamps] = useState(true)
  const [onlyActive, setOnlyActive] = useState(true)

  const [selectedIndices, setSelectedIndices] = useState<Set<number>>(
    () => new Set(session.messages.filter(m => m.isActive).map(m => m.index))
  )
  const [lastClickedPos, setLastClickedPos] = useState<number | null>(null)
  const [customCount, setCustomCount] = useState('5')
  const [customUnit, setCustomUnit] = useState<'turns' | 'messages'>('turns')
  const [activeTab, setActiveTab] = useState<'messages' | 'preview'>('messages')
  const [previewMode, setPreviewMode] = useState<PreviewLayoutMode>('split')

  const messagesScrollRef = useRef<HTMLDivElement>(null)

  const hasToolRole = session.messages.some(m => m.role === 'tool')
  const hasSystemRole = session.messages.some(m => m.role === 'system')
  const hasInactiveMessages = session.messages.some(m => !m.isActive)

  const filterOptions: SingleSessionFilterOptions = {
    keyword,
    roles,
    onlyActive,
    includeThinking,
    includeTools,
  }

  const filteredBase = filterSessionMessages(session, filterOptions)
  const displayedMessages =
    sortOrder === 'desc' ? [...filteredBase].reverse() : filteredBase

  const renderOptions = {
    ...filterOptions,
    selectedIndices,
    sortOrder,
    includeMetadata,
    includeTimestamps,
  }

  const resolvedExportMessages = resolveMessagesForExport(
    session,
    renderOptions
  )
  const exportedTurnCount = new Set(
    resolvedExportMessages.map(m => m.turnIndex)
  ).size

  const markdown =
    activeTab === 'preview' ? renderSessionMarkdown(session, renderOptions) : ''
  const previewLineCount = markdown ? markdown.split('\n').length : 0

  const hasActiveFilter =
    keyword.trim().length > 0 ||
    roles.length > 0 ||
    (hasInactiveMessages && !onlyActive)

  const focusFirstSelectedInList = (nextSelected: ReadonlySet<number>) => {
    if (nextSelected.size === 0) return
    const firstMatch = displayedMessages.find(m => nextSelected.has(m.index))
    if (!firstMatch) return

    requestAnimationFrame(() => {
      const container = messagesScrollRef.current
      if (!container) return
      const row = container.querySelector<HTMLElement>(
        `[data-export-msg-index="${firstMatch.index}"]`
      )
      if (!row) return

      const viewport = container.querySelector<HTMLElement>(
        '[data-slot="scroll-area-viewport"]'
      )
      if (viewport && typeof viewport.scrollTo === 'function') {
        const viewportRect = viewport.getBoundingClientRect()
        const rowRect = row.getBoundingClientRect()
        const targetTop =
          viewport.scrollTop + (rowRect.top - viewportRect.top) - 8
        viewport.scrollTo({
          top: Math.max(0, targetTop),
          behavior: 'smooth',
        })
      } else if (typeof row.scrollIntoView === 'function') {
        row.scrollIntoView({ block: 'nearest' })
      }
      row.focus({ preventScroll: true })
    })
  }

  const toggleRole = (role: SessionExportRole) => {
    setRoles(prev =>
      prev.includes(role) ? prev.filter(r => r !== role) : [...prev, role]
    )
  }

  const handleResetFilters = () => {
    setKeyword('')
    setRoles([])
    setOnlyActive(true)
  }

  const handleMessageClick = (
    msg: NormalizedExportMessage,
    posInList: number,
    shiftKey: boolean
  ) => {
    setSelectedIndices(prev => {
      const next = new Set(prev)
      const targetChecked = !next.has(msg.index)
      if (
        shiftKey &&
        lastClickedPos !== null &&
        lastClickedPos >= 0 &&
        lastClickedPos < displayedMessages.length
      ) {
        const start = Math.min(lastClickedPos, posInList)
        const end = Math.max(lastClickedPos, posInList)
        for (let i = start; i <= end; i += 1) {
          const item = displayedMessages[i]
          if (!item) continue
          if (targetChecked) {
            next.add(item.index)
          } else {
            next.delete(item.index)
          }
        }
      } else if (targetChecked) {
        next.add(msg.index)
      } else {
        next.delete(msg.index)
      }
      return next
    })
    setLastClickedPos(posInList)
  }

  const handleSelectAll = () => {
    setSelectedIndices(new Set(filteredBase.map(m => m.index)))
  }

  const handleSelectNone = () => {
    setSelectedIndices(new Set())
  }

  const handleSelectInvert = () => {
    setSelectedIndices(prev => {
      const next = new Set(prev)
      for (const m of filteredBase) {
        if (next.has(m.index)) {
          next.delete(m.index)
        } else {
          next.add(m.index)
        }
      }
      return next
    })
  }

  const handleSelectFiltered = () => {
    const next = new Set(filteredBase.map(m => m.index))
    setSelectedIndices(next)
    focusFirstSelectedInList(next)
  }

  const handleSelectRecentTurns = (turnCount: number) => {
    const next = new Set(
      getIndicesForRecentTurns(session, turnCount, filterOptions)
    )
    setSelectedIndices(next)
    focusFirstSelectedInList(next)
  }

  const handleApplyCustomRecent = () => {
    const parsed = Number.parseInt(customCount, 10)
    if (!Number.isFinite(parsed) || parsed <= 0) return
    const indices =
      customUnit === 'turns'
        ? getIndicesForRecentTurns(session, parsed, filterOptions)
        : getIndicesForRecentMessages(session, parsed, filterOptions)
    const next = new Set(indices)
    setSelectedIndices(next)
    focusFirstSelectedInList(next)
  }

  const handleCopyMarkdown = async () => {
    if (resolvedExportMessages.length === 0) {
      toast.error(t('sessions.export.single.noSelectionError'))
      return
    }
    try {
      const content = renderSessionMarkdown(session, renderOptions)
      await writeText(content)
      toast.success(t('sessions.export.single.copySuccess'))
    } catch (err) {
      toast.error(String(err))
    }
  }

  const handleExportFile = async () => {
    if (resolvedExportMessages.length === 0) {
      toast.error(t('sessions.export.single.noSelectionError'))
      return
    }
    try {
      const suggested = suggestSessionFilename(session)
      const lastDir = useUIStore.getState().lastSessionExportPath
      const defaultPath = lastDir ? `${lastDir}/${suggested}` : suggested

      const filePath = await save({
        filters: [{ name: 'Markdown', extensions: ['md'] }],
        defaultPath,
      })
      if (!filePath) return

      const content = renderSessionMarkdown(session, renderOptions)
      await writeTextFile(filePath, content)

      const dir = extractParentDirectory(filePath)
      if (dir) {
        useUIStore.getState().setLastSessionExportPath(dir)
      }

      toast.success(t('sessions.export.single.exportSuccess'))
      onClose()
    } catch (err) {
      toast.error(String(err))
    }
  }

  const roleBadgeVariant = (role: SessionExportRole) => {
    switch (role) {
      case 'user':
        return 'default' as const
      case 'assistant':
        return 'secondary' as const
      default:
        return 'outline' as const
    }
  }

  const roleLabel = (role: SessionExportRole) => {
    switch (role) {
      case 'user':
        return t('sessions.export.single.roleUser')
      case 'assistant':
        return t('sessions.export.single.roleAssistant')
      case 'tool':
        return t('sessions.export.single.roleTool')
      case 'system':
        return t('sessions.export.single.roleSystem')
    }
  }

  return (
    <div className="flex-1 min-h-0 flex flex-col gap-2.5">
      {/* Filter & Sort Controls */}
      <div className="rounded-md border bg-muted/20 p-2.5 space-y-2 shrink-0">
        <div className="flex flex-wrap items-center gap-2">
          <div className="relative flex-1 min-w-[200px]">
            <Search className="h-3.5 w-3.5 text-muted-foreground absolute start-2.5 top-1/2 -translate-y-1/2 pointer-events-none" />
            <Input
              value={keyword}
              onChange={e => setKeyword(e.target.value)}
              placeholder={t('sessions.export.single.searchPlaceholder')}
              className="h-8 ps-8 pe-7 text-xs"
            />
            {keyword && (
              <button
                type="button"
                onClick={() => setKeyword('')}
                className="absolute end-2 top-1/2 -translate-y-1/2 text-muted-foreground hover:text-foreground"
                aria-label="Clear search"
              >
                <X className="h-3.5 w-3.5" />
              </button>
            )}
          </div>

          <div className="flex items-center gap-1">
            <span className="text-xs text-muted-foreground me-1">
              {t('sessions.export.single.sortOrder')}:
            </span>
            <Button
              type="button"
              size="sm"
              variant={sortOrder === 'asc' ? 'secondary' : 'outline'}
              className="h-8 text-xs px-2.5"
              onClick={() => setSortOrder('asc')}
            >
              <ArrowDownNarrowWide className="h-3.5 w-3.5 me-1" />
              {t('sessions.export.single.sortAsc')}
            </Button>
            <Button
              type="button"
              size="sm"
              variant={sortOrder === 'desc' ? 'secondary' : 'outline'}
              className="h-8 text-xs px-2.5"
              onClick={() => setSortOrder('desc')}
            >
              <ArrowUpWideNarrow className="h-3.5 w-3.5 me-1" />
              {t('sessions.export.single.sortDesc')}
            </Button>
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
            <Button
              type="button"
              size="sm"
              variant={roles.includes('user') ? 'secondary' : 'ghost'}
              className="h-6 px-2 text-xs"
              onClick={() => toggleRole('user')}
            >
              {t('sessions.export.single.roleUser')}
            </Button>
            <Button
              type="button"
              size="sm"
              variant={roles.includes('assistant') ? 'secondary' : 'ghost'}
              className="h-6 px-2 text-xs"
              onClick={() => toggleRole('assistant')}
            >
              {t('sessions.export.single.roleAssistant')}
            </Button>
            {hasToolRole && (
              <Button
                type="button"
                size="sm"
                variant={roles.includes('tool') ? 'secondary' : 'ghost'}
                className="h-6 px-2 text-xs"
                onClick={() => toggleRole('tool')}
              >
                {t('sessions.export.single.roleTool')}
              </Button>
            )}
            {hasSystemRole && (
              <Button
                type="button"
                size="sm"
                variant={roles.includes('system') ? 'secondary' : 'ghost'}
                className="h-6 px-2 text-xs"
                onClick={() => toggleRole('system')}
              >
                {t('sessions.export.single.roleSystem')}
              </Button>
            )}
            {hasActiveFilter && (
              <Button
                type="button"
                size="sm"
                variant="ghost"
                className="h-6 px-2 text-xs text-muted-foreground"
                onClick={handleResetFilters}
              >
                <RotateCcw className="h-3 w-3 me-1" />
                {t('sessions.export.single.clearFilters')}
              </Button>
            )}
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
            {hasInactiveMessages && (
              <label className="flex items-center gap-1.5 text-xs cursor-pointer">
                <Checkbox
                  checked={onlyActive}
                  onCheckedChange={v => setOnlyActive(v === true)}
                />
                <span>{t('sessions.export.single.onlyActive')}</span>
              </label>
            )}
          </div>
        </div>
      </div>

      {/* Quick Selection Bar */}
      <div className="flex flex-wrap items-center justify-between gap-2 px-1 shrink-0">
        <div className="flex flex-wrap items-center gap-1">
          <span className="text-xs text-muted-foreground me-1">
            {t('sessions.export.single.quickSelect')}:
          </span>
          <Button
            type="button"
            variant="outline"
            size="sm"
            className="h-7 px-2 text-xs"
            onClick={handleSelectAll}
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
          {(keyword.trim() || roles.length > 0) && (
            <Button
              type="button"
              variant="secondary"
              size="sm"
              className="h-7 px-2 text-xs"
              onClick={handleSelectFiltered}
            >
              {t('sessions.export.single.selectFiltered', {
                count: filteredBase.length,
              })}
            </Button>
          )}

          <span className="mx-1 h-4 w-px bg-border" />

          {RECENT_TURN_PRESETS.map(count => (
            <Tooltip key={count}>
              <TooltipTrigger asChild>
                <Button
                  type="button"
                  variant="outline"
                  size="sm"
                  className="h-7 px-2 text-xs"
                  onClick={() => handleSelectRecentTurns(count)}
                >
                  {t('sessions.export.single.recentTurnsPreset', { count })}
                </Button>
              </TooltipTrigger>
              <TooltipContent>
                {t('sessions.export.single.recentTurnsTooltip', { count })}
              </TooltipContent>
            </Tooltip>
          ))}
        </div>

        <div className="flex items-center gap-1.5">
          <Label className="text-xs text-muted-foreground">
            {t('sessions.export.single.customRecentLabel')}
          </Label>
          <Input
            type="number"
            min={1}
            value={customCount}
            onChange={e => setCustomCount(e.target.value)}
            onKeyDown={e => {
              if (e.key === 'Enter') {
                e.preventDefault()
                handleApplyCustomRecent()
              }
            }}
            className="h-7 w-16 px-2 text-xs"
          />
          <Select
            value={customUnit}
            onValueChange={v => setCustomUnit(v as 'turns' | 'messages')}
          >
            <SelectTrigger className="h-7 w-24 text-xs px-2">
              <SelectValue />
            </SelectTrigger>
            <SelectContent>
              <SelectItem value="turns">
                {t('sessions.export.single.unitTurns')}
              </SelectItem>
              <SelectItem value="messages">
                {t('sessions.export.single.unitMessages')}
              </SelectItem>
            </SelectContent>
          </Select>
          <Button
            type="button"
            variant="secondary"
            size="sm"
            className="h-7 px-2.5 text-xs"
            onClick={handleApplyCustomRecent}
          >
            {t('sessions.export.single.applyRecent')}
          </Button>
        </div>
      </div>

      {/* Messages Checklist & Live Markdown Preview Tabs */}
      <Tabs
        value={activeTab}
        onValueChange={v => setActiveTab(v as 'messages' | 'preview')}
        className="flex-1 min-h-0 flex flex-col"
      >
        <div className="flex items-center justify-between gap-2 shrink-0 flex-wrap">
          <TabsList className="h-8">
            <TabsTrigger value="messages" className="text-xs h-7 px-3">
              {t('sessions.export.single.tabMessages', {
                selected: resolvedExportMessages.length,
                total: filteredBase.length,
              })}
            </TabsTrigger>
            <TabsTrigger value="preview" className="text-xs h-7 px-3">
              {t('sessions.export.single.tabPreview')}
            </TabsTrigger>
          </TabsList>

          {activeTab === 'messages' ? (
            <span className="text-[11px] text-muted-foreground">
              {t('sessions.export.single.shiftSelectHint')}
            </span>
          ) : (
            <div className="flex items-center gap-2">
              <span className="text-[11px] text-muted-foreground">
                {t('sessions.export.single.previewChars', {
                  chars: markdown.length.toLocaleString(),
                  lines: previewLineCount.toLocaleString(),
                })}
              </span>
              <div className="inline-flex items-center rounded-md border bg-muted/30 p-0.5">
                <Button
                  type="button"
                  size="sm"
                  variant={previewMode === 'split' ? 'secondary' : 'ghost'}
                  className="h-6 px-2 text-xs"
                  onClick={() => setPreviewMode('split')}
                >
                  <Columns2 className="h-3 w-3 me-1" />
                  {t('sessions.export.single.previewSplit')}
                </Button>
                <Button
                  type="button"
                  size="sm"
                  variant={previewMode === 'rendered' ? 'secondary' : 'ghost'}
                  className="h-6 px-2 text-xs"
                  onClick={() => setPreviewMode('rendered')}
                >
                  <Eye className="h-3 w-3 me-1" />
                  {t('sessions.export.single.previewRendered')}
                </Button>
                <Button
                  type="button"
                  size="sm"
                  variant={previewMode === 'source' ? 'secondary' : 'ghost'}
                  className="h-6 px-2 text-xs"
                  onClick={() => setPreviewMode('source')}
                >
                  <FileCode2 className="h-3 w-3 me-1" />
                  {t('sessions.export.single.previewSource')}
                </Button>
              </div>
            </div>
          )}
        </div>

        <TabsContent value="messages" className="flex-1 min-h-0 mt-2">
          <ScrollArea
            ref={messagesScrollRef}
            className="h-full border rounded-md [&_[data-slot=scroll-area-viewport]>div]:!block"
          >
            {displayedMessages.length === 0 ? (
              <div className="p-8 text-center text-xs text-muted-foreground">
                {t('sessions.export.single.noMatchingMessages')}
              </div>
            ) : (
              <div className="divide-y">
                {displayedMessages.map((msg, pos) => {
                  const isChecked = selectedIndices.has(msg.index)
                  const formattedTs = formatMessageTimestamp(msg.timestamp)
                  return (
                    <div
                      key={msg.id || msg.index}
                      tabIndex={-1}
                      data-export-msg-index={msg.index}
                      onClick={e => handleMessageClick(msg, pos, e.shiftKey)}
                      className={cn(
                        'flex items-start gap-2.5 px-3 py-2 cursor-pointer transition-colors select-none text-start outline-none focus-visible:ring-2 focus-visible:ring-inset focus-visible:ring-ring/60',
                        isChecked
                          ? 'bg-accent/40 hover:bg-accent/60'
                          : 'hover:bg-muted/50 opacity-75'
                      )}
                    >
                      <Checkbox
                        checked={isChecked}
                        onClick={e => e.stopPropagation()}
                        onCheckedChange={() =>
                          handleMessageClick(msg, pos, false)
                        }
                        className="mt-0.5"
                      />
                      <div className="flex-1 min-w-0">
                        <div className="flex flex-wrap items-center gap-1.5">
                          <span className="font-mono text-xs text-muted-foreground">
                            #{msg.index + 1}
                          </span>
                          <Badge
                            variant="outline"
                            className="text-[10px] px-1.5 py-0 h-4"
                          >
                            {t('sessions.export.single.turnBadge', {
                              turn: msg.turnIndex,
                            })}
                          </Badge>
                          <Badge
                            variant={roleBadgeVariant(msg.role)}
                            className="text-[10px] px-1.5 py-0 h-4"
                          >
                            {roleLabel(msg.role)}
                          </Badge>
                          {msg.toolName && (
                            <Badge
                              variant="outline"
                              className="text-[10px] font-mono px-1.5 py-0 h-4"
                            >
                              {msg.toolName}
                            </Badge>
                          )}
                          {msg.model && (
                            <Badge
                              variant="outline"
                              className="text-[10px] font-mono px-1.5 py-0 h-4"
                            >
                              {msg.model}
                            </Badge>
                          )}
                          {msg.hasThinking && includeThinking && (
                            <Badge
                              variant="outline"
                              className="text-[10px] px-1.5 py-0 h-4 text-muted-foreground"
                            >
                              {t('sessions.export.single.thinkingTag')}
                            </Badge>
                          )}
                          {msg.hasTools && includeTools && (
                            <Badge
                              variant="outline"
                              className="text-[10px] px-1.5 py-0 h-4 text-muted-foreground"
                            >
                              {t('sessions.export.single.toolTag')}
                            </Badge>
                          )}
                          {!msg.isActive && (
                            <Badge
                              variant="outline"
                              className="text-[10px] px-1.5 py-0 h-4 text-amber-600 dark:text-amber-400"
                            >
                              {t('sessions.export.single.inactiveBadge')}
                            </Badge>
                          )}
                          {formattedTs && (
                            <span className="text-[11px] text-muted-foreground ms-auto">
                              {formattedTs}
                            </span>
                          )}
                        </div>
                        <p className="text-xs text-foreground/90 mt-1 line-clamp-2 break-words">
                          {msg.previewText ||
                            t('sessions.export.single.emptyMessage')}
                        </p>
                      </div>
                    </div>
                  )
                })}
              </div>
            )}
          </ScrollArea>
        </TabsContent>

        <TabsContent value="preview" className="flex-1 min-h-0 mt-2">
          <div
            className={cn(
              'h-full min-h-0 grid gap-2.5',
              previewMode === 'split'
                ? 'grid-cols-1 md:grid-cols-2'
                : 'grid-cols-1'
            )}
          >
            {(previewMode === 'split' || previewMode === 'source') && (
              <div className="flex flex-col min-h-0 min-w-0 border rounded-md overflow-hidden bg-muted/30">
                {previewMode === 'split' && (
                  <div className="px-3 py-1.5 border-b bg-muted/50 text-[11px] font-medium text-muted-foreground flex items-center gap-1.5 shrink-0">
                    <FileCode2 className="h-3 w-3" />
                    <span>{t('sessions.export.single.previewSource')}</span>
                  </div>
                )}
                <ScrollArea className="flex-1 min-h-0 [&_[data-slot=scroll-area-viewport]>div]:!block">
                  <pre className="p-3 text-xs font-mono whitespace-pre-wrap break-words select-text">
                    {markdown}
                  </pre>
                </ScrollArea>
              </div>
            )}

            {(previewMode === 'split' || previewMode === 'rendered') && (
              <div className="flex flex-col min-h-0 min-w-0 border rounded-md overflow-hidden bg-background">
                {previewMode === 'split' && (
                  <div className="px-3 py-1.5 border-b bg-muted/30 text-[11px] font-medium text-muted-foreground flex items-center gap-1.5 shrink-0">
                    <Eye className="h-3 w-3" />
                    <span>{t('sessions.export.single.previewRendered')}</span>
                  </div>
                )}
                <ScrollArea className="flex-1 min-h-0 [&_[data-slot=scroll-area-viewport]>div]:!block">
                  <div className="p-4 text-sm select-text min-w-0 overflow-x-auto">
                    <Streamdown shikiTheme={shikiTheme}>{markdown}</Streamdown>
                  </div>
                </ScrollArea>
              </div>
            )}
          </div>
        </TabsContent>
      </Tabs>

      {/* Footer */}
      <DialogFooter className="flex items-center justify-between sm:justify-between gap-2 pt-1 shrink-0">
        <span className="text-xs text-muted-foreground">
          {t('sessions.export.single.selectionSummary', {
            selected: resolvedExportMessages.length,
            total: session.messages.length,
            turns: exportedTurnCount,
          })}
        </span>
        <div className="flex items-center gap-2">
          <Button type="button" variant="outline" size="sm" onClick={onClose}>
            {t('common.cancel')}
          </Button>
          <Button
            type="button"
            variant="outline"
            size="sm"
            onClick={() => void handleCopyMarkdown()}
            disabled={resolvedExportMessages.length === 0}
          >
            <Copy className="h-3.5 w-3.5 me-1.5" />
            {t('sessions.export.single.copyMarkdown')}
          </Button>
          <Button
            type="button"
            size="sm"
            onClick={() => void handleExportFile()}
            disabled={resolvedExportMessages.length === 0}
          >
            <FileDown className="h-3.5 w-3.5 me-1.5" />
            {t('sessions.export.single.exportFile')}
          </Button>
        </div>
      </DialogFooter>
    </div>
  )
}
