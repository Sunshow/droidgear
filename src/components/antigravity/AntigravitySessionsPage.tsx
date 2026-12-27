import { useEffect, useRef, useState } from 'react'
import { useTranslation } from 'react-i18next'
import type { BundledTheme } from 'shiki'
import {
  AlertCircle,
  ArrowDownToLine,
  Bot,
  Brain,
  ChevronDown,
  ChevronRight,
  Clock,
  ExternalLink,
  FolderTree,
  Layers,
  List,
  ListTree,
  Loader2,
  MessageSquare,
  RefreshCw,
  Terminal,
  User,
  Wrench,
} from 'lucide-react'
import { Streamdown } from 'streamdown'
import { listen } from '@tauri-apps/api/event'
import { toast } from 'sonner'
import { Button } from '@/components/ui/button'
import { Badge } from '@/components/ui/badge'
import { ScrollArea } from '@/components/ui/scroll-area'
import {
  ResizableHandle,
  ResizablePanel,
  ResizablePanelGroup,
} from '@/components/ui/resizable'
import {
  Tooltip,
  TooltipContent,
  TooltipTrigger,
} from '@/components/ui/tooltip'
import { cn } from '@/lib/utils'
import {
  commands,
  type AntigravitySessionDetail,
  type AntigravitySessionMessage,
  type AntigravitySessionSummary,
  type ContentBlock,
} from '@/lib/bindings'
import { useTheme } from '@/hooks/use-theme'
import { useTerminalStore } from '@/store/terminal-store'
import { useUIStore } from '@/store/ui-store'
import { SessionTokenStats } from '@/components/sessions/SessionTokenStats'
import { MessageWindowBanner } from '@/components/sessions/MessageWindowBanner'
import {
  BatchSessionExportButton,
  SessionExportDialogs,
  SingleSessionExportButton,
} from '@/components/sessions/SessionExportDialogs'
import {
  DEFAULT_MESSAGE_WINDOW_SIZE,
  useSessionDetailCache,
} from '@/hooks/use-session-detail-cache'
import { usePaginatedSessions } from '@/hooks/use-paginated-sessions'
import { useSessionExport } from '@/hooks/use-session-export'
import { showContextMenu } from '@/lib/context-menu'
import {
  normalizeAntigravitySessionDetail,
  normalizeAntigravitySummariesForBatch,
} from '@/lib/session-export'

const LIST_BATCH_SIZE = 30

type SourceFilter = 'all' | 'cli' | 'desktop'

function projectLabel(project: string): string {
  if (!project) return ''
  const parts = project.replace(/\\/g, '/').split('/').filter(Boolean)
  return parts[parts.length - 1] ?? project
}

function formatDate(ms: number): string {
  if (!ms) return ''
  return new Date(ms).toLocaleDateString(undefined, {
    year: 'numeric',
    month: 'short',
    day: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
  })
}

function detailCacheKey(
  id: string,
  source: string,
  modifiedAt: number
): string {
  return `${source}:${id}:${modifiedAt}`
}

function isIntermediateToolOnlyMessage(
  msg: AntigravitySessionMessage
): boolean {
  if (msg.role !== 'assistant') return false
  return !msg.content.some(
    block =>
      (block.type === 'text' && Boolean(block.text?.trim())) ||
      block.type === 'image'
  )
}

function ToolCallSummary({ block }: { block: ContentBlock }) {
  return (
    <div className="flex items-center gap-2 text-xs text-muted-foreground my-1 select-text">
      <Wrench className="h-3 w-3 shrink-0" />
      <span className="font-mono truncate">{block.text}</span>
    </div>
  )
}

/** Lazy-mounted thinking block: DOM for large thinking text is only created when expanded. */
function LazyThinkingBlock({
  thinking,
  defaultOpen,
  label,
}: {
  thinking: string
  defaultOpen: boolean
  label: string
}) {
  const [open, setOpen] = useState(defaultOpen)
  const [lastDefault, setLastDefault] = useState(defaultOpen)
  if (defaultOpen !== lastDefault) {
    setLastDefault(defaultOpen)
    setOpen(defaultOpen)
  }

  return (
    <div className="rounded bg-muted/50 px-2.5 py-1.5 text-xs">
      <button
        type="button"
        onClick={() => setOpen(!open)}
        className="flex items-center gap-1 cursor-pointer text-muted-foreground font-medium w-full text-left"
      >
        {open ? (
          <ChevronDown className="h-3.5 w-3.5 shrink-0" />
        ) : (
          <ChevronRight className="h-3.5 w-3.5 shrink-0" />
        )}
        <span>{label}</span>
      </button>
      {open && (
        <pre className="mt-1.5 whitespace-pre-wrap font-mono text-[11px] text-muted-foreground">
          {thinking}
        </pre>
      )}
    </div>
  )
}

/** Lazy-mounted tool output block. */
function LazyToolOutputBlock({
  text,
  exitCode,
  label,
}: {
  text: string
  exitCode?: number | null
  label: string
}) {
  const [open, setOpen] = useState(false)
  return (
    <div className="rounded bg-muted/40 px-2.5 py-1.5 text-xs">
      <button
        type="button"
        onClick={() => setOpen(!open)}
        className="flex items-center gap-1 cursor-pointer text-muted-foreground font-mono w-full text-left"
      >
        {open ? (
          <ChevronDown className="h-3.5 w-3.5 shrink-0" />
        ) : (
          <ChevronRight className="h-3.5 w-3.5 shrink-0" />
        )}
        <span>
          {label}
          {exitCode !== undefined && exitCode !== null
            ? ` (exit ${exitCode})`
            : ''}
        </span>
      </button>
      {open && (
        <pre className="mt-1.5 whitespace-pre-wrap font-mono text-[11px] overflow-x-auto">
          {text}
        </pre>
      )}
    </div>
  )
}

function MessageCard({
  msg,
  expandThinking,
  shikiTheme,
  thinkingLabel,
  toolOutputLabel,
}: {
  msg: AntigravitySessionMessage
  expandThinking: boolean
  shikiTheme: [BundledTheme, BundledTheme]
  thinkingLabel: string
  toolOutputLabel: string
}) {
  return (
    <div
      className={cn(
        'rounded-lg border p-3 space-y-2 min-w-0 overflow-hidden',
        msg.role === 'user'
          ? 'bg-muted/40'
          : msg.role === 'error'
            ? 'border-destructive/40 bg-destructive/5'
            : 'bg-card'
      )}
    >
      <div className="flex items-center justify-between gap-2 text-xs text-muted-foreground min-w-0">
        <span className="flex items-center gap-1.5 font-medium text-foreground min-w-0 truncate">
          {msg.role === 'user' ? (
            <User className="h-3.5 w-3.5 shrink-0" />
          ) : msg.role === 'subagent' ? (
            <Layers className="h-3.5 w-3.5 shrink-0" />
          ) : msg.role === 'tool' ? (
            <Wrench className="h-3.5 w-3.5 shrink-0" />
          ) : msg.role === 'error' ? (
            <AlertCircle className="h-3.5 w-3.5 text-destructive shrink-0" />
          ) : (
            <Bot className="h-3.5 w-3.5 shrink-0" />
          )}
          <span className="truncate">
            {msg.role}
            {msg.model ? ` · ${msg.model}` : ''}
          </span>
        </span>
        <span className="font-mono text-[11px] shrink-0">{msg.timestamp}</span>
      </div>

      {msg.content.map((block, idx) => {
        if (block.type === 'thinking' && block.thinking) {
          return (
            <LazyThinkingBlock
              key={idx}
              thinking={block.thinking}
              defaultOpen={expandThinking}
              label={thinkingLabel}
            />
          )
        }
        if (block.type === 'tool_use') {
          return <ToolCallSummary key={idx} block={block} />
        }
        if (block.type === 'tool_result' && block.text) {
          return (
            <LazyToolOutputBlock
              key={idx}
              text={block.text}
              exitCode={msg.exitCode}
              label={toolOutputLabel}
            />
          )
        }
        if (block.type === 'image' && block.text) {
          return (
            <div
              key={idx}
              className="text-xs font-mono text-muted-foreground select-text break-all"
            >
              {block.text}
            </div>
          )
        }
        if (block.text) {
          // User prompts render as lightweight plain text (avoids Shiki/Markdown overhead).
          if (msg.role === 'user') {
            return (
              <div
                key={idx}
                className="whitespace-pre-wrap text-sm select-text break-words"
              >
                {block.text}
              </div>
            )
          }
          return (
            <div
              key={idx}
              className="prose prose-sm dark:prose-invert max-w-none select-text min-w-0 overflow-x-auto"
            >
              <Streamdown shikiTheme={shikiTheme}>{block.text}</Streamdown>
            </div>
          )
        }
        return null
      })}
    </div>
  )
}

export function AntigravitySessionsPage() {
  const { t } = useTranslation()
  const { theme } = useTheme()
  const createTerminal = useTerminalStore(state => state.createTerminal)
  const setCurrentView = useUIStore(state => state.setCurrentView)
  const setAntigravitySubView = useUIStore(state => state.setAntigravitySubView)

  const [selectedSummary, setSelectedSummary] =
    useState<AntigravitySessionSummary | null>(null)
  const [selectedSession, setSelectedSession] =
    useState<AntigravitySessionDetail | null>(null)
  const [error, setError] = useState<string | null>(null)
  const [sourceFilter, setSourceFilter] = useState<SourceFilter>('all')
  const [hideSubagents, setHideSubagents] = useState(true)
  const [groupByProject, setGroupByProject] = useState(false)
  const [followMode, setFollowMode] = useState(false)
  const [showToolSteps, setShowToolSteps] = useState(false)
  const [showToolOutputs, setShowToolOutputs] = useState(false)
  const [expandThinking, setExpandThinking] = useState(() => {
    return (
      localStorage.getItem('antigravity-sessions-expand-thinking') === 'true'
    )
  })
  const [visibleMessageCount, setVisibleMessageCount] = useState(
    DEFAULT_MESSAGE_WINDOW_SIZE
  )
  const [systemPrefersDark, setSystemPrefersDark] = useState(
    () => window.matchMedia('(prefers-color-scheme: dark)').matches
  )

  const contentScrollRef = useRef<HTMLDivElement>(null)
  const detailCache = useSessionDetailCache<AntigravitySessionDetail>()
  const sessionExport = useSessionExport()
  const selectedSummaryRef = useRef<AntigravitySessionSummary | null>(null)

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

  const loadDetail = async (
    summary: AntigravitySessionSummary,
    bypassCache = false
  ) => {
    const key = detailCacheKey(summary.id, summary.source, summary.modifiedAt)
    await detailCache.load({
      key,
      bypassCache,
      fetcher: () =>
        commands.getAntigravitySessionDetail(summary.id, summary.source),
      onCacheMiss: bypassCache ? undefined : () => setSelectedSession(null),
      onSuccess: detail => setSelectedSession(detail),
      onError: err => setError(err),
    })
  }

  const paginated = usePaginatedSessions<AntigravitySessionSummary>({
    pageSize: LIST_BATCH_SIZE,
    fetchPage: (offset, limit) =>
      commands.listAntigravitySessionsPage(offset, limit),
    getKey: item => `${item.source}:${item.id}`,
    onSilentRefresh: latest => {
      const current = selectedSummaryRef.current
      if (current) {
        const updated = latest.find(
          s => s.id === current.id && s.source === current.source
        )
        if (updated && updated.modifiedAt !== current.modifiedAt) {
          setSelectedSummary(updated)
          void loadDetail(updated, true)
        }
      }
    },
    onError: err => setError(err),
  })
  const { sessions, total, loading, hasMore, setSentinel } = paginated

  const loadSessions = async (silent = false) => {
    setError(null)
    await paginated.loadInitial(silent)
  }

  const loadSessionsRef = useRef(loadSessions)
  const loadAllRemainingRef = useRef(paginated.loadAllRemaining)

  useEffect(() => {
    selectedSummaryRef.current = selectedSummary
    loadSessionsRef.current = loadSessions
    loadAllRemainingRef.current = paginated.loadAllRemaining
  })

  useEffect(() => {
    if (groupByProject || sourceFilter !== 'all') {
      void loadAllRemainingRef.current()
    }
  }, [groupByProject, sourceFilter])

  useEffect(() => {
    void loadSessionsRef.current(false)
    void commands.startAntigravitySessionsWatcher()
    let active = true
    let unlisten: (() => void) | undefined
    void listen('antigravity-sessions-changed', () => {
      void loadSessionsRef.current(true)
    }).then(fn => {
      if (active) {
        unlisten = fn
      } else {
        fn()
      }
    })
    return () => {
      active = false
      unlisten?.()
      void commands.stopAntigravitySessionsWatcher()
    }
  }, [])

  const filteredSessions = sessions.filter(s => {
    if (sourceFilter !== 'all' && s.source !== sourceFilter) return false
    if (hideSubagents && s.nestingDepth > 0) return false
    return true
  })

  const visibleSessions = filteredSessions

  const allMessages = selectedSession?.messages ?? []
  const toolStepCount = allMessages.filter(isIntermediateToolOnlyMessage).length
  const toolOutputCount = allMessages.filter(m => m.role === 'tool').length
  const displayMessages = allMessages.filter(m => {
    if (!showToolOutputs && m.role === 'tool') return false
    if (!showToolSteps && isIntermediateToolOnlyMessage(m)) return false
    return true
  })
  const hiddenEarlierCount = Math.max(
    0,
    displayMessages.length - visibleMessageCount
  )
  const visibleMessages =
    hiddenEarlierCount > 0
      ? displayMessages.slice(hiddenEarlierCount)
      : displayMessages

  const messageCount = displayMessages.length
  useEffect(() => {
    if (!followMode || !contentScrollRef.current) return
    const viewport = contentScrollRef.current.querySelector(
      '[data-slot="scroll-area-viewport"]'
    )
    viewport?.scrollTo({ top: viewport.scrollHeight, behavior: 'smooth' })
  }, [followMode, messageCount])

  const handleSelectSession = (session: AntigravitySessionSummary) => {
    setSelectedSummary(session)
    setVisibleMessageCount(DEFAULT_MESSAGE_WINDOW_SIZE)
    void loadDetail(session)
  }

  const handleToggleThinking = () => {
    const next = !expandThinking
    setExpandThinking(next)
    localStorage.setItem('antigravity-sessions-expand-thinking', String(next))
  }

  const handleResumeInTerminal = async (session: AntigravitySessionSummary) => {
    const result = await commands.getAgyLaunchCommand(session.id)
    if (result.status !== 'ok') {
      toast.error(result.error)
      return
    }
    setCurrentView('antigravity')
    setAntigravitySubView('terminal')
    createTerminal(
      `agy:${session.id.slice(0, 8)}`,
      session.project || undefined,
      {
        prefillCommand: result.data,
        autoExecute: true,
      }
    )
  }

  const handleResumeExternal = async (session: AntigravitySessionSummary) => {
    const result = await commands.launchAgy(session.project || null, session.id)
    if (result.status === 'ok') {
      toast.success(t('antigravity.cli.launchExternalSuccess'))
    } else {
      toast.error(result.error)
    }
  }

  const groupedSessions = (() => {
    if (!groupByProject) return null
    const map = new Map<string, AntigravitySessionSummary[]>()
    for (const item of visibleSessions) {
      const key = item.project || t('antigravity.sessions.noWorkspace')
      const list = map.get(key) ?? []
      list.push(item)
      map.set(key, list)
    }
    return Array.from(map.entries())
  })()

  const activeSummary = selectedSession?.summary ?? selectedSummary

  const handleExportSessionSummary = (session: AntigravitySessionSummary) => {
    if (
      selectedSession &&
      selectedSession.summary.id === session.id &&
      selectedSession.summary.source === session.source
    ) {
      sessionExport.openWithSession(
        normalizeAntigravitySessionDetail(selectedSession)
      )
      return
    }
    sessionExport.openWithLoader(async () => {
      const result = await commands.getAntigravitySessionDetail(
        session.id,
        session.source
      )
      if (result.status === 'error') {
        throw new Error(result.error)
      }
      return normalizeAntigravitySessionDetail(result.data)
    })
  }

  const handleSessionContextMenu = async (
    event: React.MouseEvent,
    session: AntigravitySessionSummary
  ) => {
    event.preventDefault()
    await showContextMenu([
      {
        id: 'export-md',
        label: t('sessions.export.contextExport'),
        action: () => handleExportSessionSummary(session),
      },
    ])
  }

  const renderSessionRow = (session: AntigravitySessionSummary) => {
    const isSelected =
      selectedSummary?.id === session.id &&
      selectedSummary?.source === session.source
    const workspaceName = projectLabel(session.project) || session.projectId
    return (
      <button
        key={`${session.source}:${session.id}`}
        type="button"
        onClick={() => handleSelectSession(session)}
        onContextMenu={event => handleSessionContextMenu(event, session)}
        className={cn(
          'w-full min-w-0 overflow-hidden text-start rounded-md p-2 transition-colors border border-transparent',
          isSelected
            ? 'bg-accent text-accent-foreground border-border'
            : 'hover:bg-muted/60'
        )}
      >
        <div className="flex items-center justify-between gap-1.5 min-w-0">
          <span className="font-medium text-sm truncate min-w-0 flex-1">
            {session.title}
          </span>
          <Badge
            variant={session.source === 'desktop' ? 'secondary' : 'outline'}
            className="text-[10px] px-1.5 py-0 h-4 shrink-0"
          >
            {session.source === 'desktop' ? 'Desktop' : 'CLI'}
          </Badge>
        </div>
        <div className="flex items-center gap-1.5 mt-1 text-xs text-muted-foreground min-w-0">
          <Clock className="h-3 w-3 shrink-0" />
          <span className="truncate">{formatDate(session.modifiedAt)}</span>
        </div>
        {workspaceName && (
          <div
            className="text-xs text-muted-foreground mt-0.5 truncate"
            title={session.project || session.projectId}
          >
            {workspaceName}
          </div>
        )}
      </button>
    )
  }

  const thinkingLabel = t('antigravity.sessions.thinking')
  const toolOutputLabel = t('antigravity.sessions.toolOutput')

  return (
    <div className="flex flex-col h-full">
      <div className="flex items-center justify-between gap-2 p-3 border-b flex-wrap">
        <div className="flex items-center gap-2">
          <h1 className="text-lg font-semibold">
            {t('antigravity.sessions.title')}
          </h1>
          <Badge variant="outline" className="text-xs">
            {sourceFilter === 'all' && !hideSubagents
              ? total
              : filteredSessions.length}
          </Badge>
          <span className="text-xs text-muted-foreground">
            {t('antigravity.sessions.readOnlyHint')}
          </span>
        </div>

        <div className="flex items-center gap-1.5 flex-wrap">
          {(['all', 'cli', 'desktop'] as const).map(src => (
            <Button
              key={src}
              variant={sourceFilter === src ? 'secondary' : 'ghost'}
              size="sm"
              onClick={() => {
                setSourceFilter(src)
              }}
            >
              {t(`antigravity.sessions.filter.${src}`)}
            </Button>
          ))}

          <Tooltip>
            <TooltipTrigger asChild>
              <Button
                variant={groupByProject ? 'secondary' : 'ghost'}
                size="icon-sm"
                onClick={() => setGroupByProject(!groupByProject)}
              >
                {groupByProject ? (
                  <FolderTree className="h-4 w-4" />
                ) : (
                  <List className="h-4 w-4" />
                )}
              </Button>
            </TooltipTrigger>
            <TooltipContent>
              {t('antigravity.sessions.groupByProject')}
            </TooltipContent>
          </Tooltip>

          <Tooltip>
            <TooltipTrigger asChild>
              <Button
                variant={hideSubagents ? 'secondary' : 'ghost'}
                size="icon-sm"
                onClick={() => setHideSubagents(!hideSubagents)}
              >
                <Layers className="h-4 w-4" />
              </Button>
            </TooltipTrigger>
            <TooltipContent>
              {t('antigravity.sessions.hideSubagents')}
            </TooltipContent>
          </Tooltip>

          <Tooltip>
            <TooltipTrigger asChild>
              <Button
                variant={showToolSteps ? 'secondary' : 'ghost'}
                size="sm"
                onClick={() => setShowToolSteps(!showToolSteps)}
              >
                <ListTree className="h-3.5 w-3.5 mr-1" />
                {toolStepCount > 0 ? toolStepCount : null}
              </Button>
            </TooltipTrigger>
            <TooltipContent>
              {t('antigravity.sessions.showToolSteps')}
            </TooltipContent>
          </Tooltip>

          <Tooltip>
            <TooltipTrigger asChild>
              <Button
                variant={showToolOutputs ? 'secondary' : 'ghost'}
                size="sm"
                onClick={() => setShowToolOutputs(!showToolOutputs)}
              >
                <Wrench className="h-3.5 w-3.5 mr-1" />
                {toolOutputCount > 0 ? toolOutputCount : null}
              </Button>
            </TooltipTrigger>
            <TooltipContent>
              {t('antigravity.sessions.showToolOutputs')}
            </TooltipContent>
          </Tooltip>

          <Tooltip>
            <TooltipTrigger asChild>
              <Button
                variant={expandThinking ? 'secondary' : 'ghost'}
                size="icon-sm"
                onClick={handleToggleThinking}
              >
                <Brain className="h-4 w-4" />
              </Button>
            </TooltipTrigger>
            <TooltipContent>
              {t('antigravity.sessions.expandThinking')}
            </TooltipContent>
          </Tooltip>

          <Tooltip>
            <TooltipTrigger asChild>
              <Button
                variant={followMode ? 'secondary' : 'ghost'}
                size="icon-sm"
                onClick={() => setFollowMode(!followMode)}
              >
                <ArrowDownToLine className="h-4 w-4" />
              </Button>
            </TooltipTrigger>
            <TooltipContent>
              {t('antigravity.sessions.followMode')}
            </TooltipContent>
          </Tooltip>

          <BatchSessionExportButton
            onClick={sessionExport.openBatch}
            disabled={filteredSessions.length === 0}
          />

          <Button
            variant="outline"
            size="sm"
            onClick={() => {
              detailCache.clear()
              void loadSessions(false)
              if (selectedSummary) void loadDetail(selectedSummary, true)
            }}
          >
            <RefreshCw className="h-3.5 w-3.5 mr-1" />
            {t('common.refresh')}
          </Button>
        </div>
      </div>

      {error && (
        <div className="mx-4 mt-3 rounded border border-destructive/40 bg-destructive/10 px-3 py-2 text-xs text-destructive">
          {error}
        </div>
      )}

      <div className="flex-1 min-h-0">
        <ResizablePanelGroup direction="horizontal">
          <ResizablePanel defaultSize={25} minSize={15} maxSize={50}>
            <ScrollArea className="h-full [&_[data-slot=scroll-area-viewport]>div]:!block">
              <div className="p-2 space-y-1 min-w-0 overflow-hidden">
                {loading && sessions.length === 0 ? (
                  <p className="text-xs text-muted-foreground p-4 text-center">
                    {t('common.loading')}
                  </p>
                ) : visibleSessions.length === 0 ? (
                  <p className="text-xs text-muted-foreground p-4 text-center">
                    {t('antigravity.sessions.empty')}
                  </p>
                ) : groupedSessions ? (
                  groupedSessions.map(([project, items]) => (
                    <div key={project} className="mb-3">
                      <div className="px-2 py-1 text-[11px] font-medium text-muted-foreground truncate">
                        {projectLabel(project) || project} ({items.length})
                      </div>
                      <div className="space-y-1">
                        {items.map(renderSessionRow)}
                      </div>
                    </div>
                  ))
                ) : (
                  visibleSessions.map(renderSessionRow)
                )}
                {hasMore && <div ref={setSentinel} className="h-6" />}
              </div>
            </ScrollArea>
          </ResizablePanel>

          <ResizableHandle withHandle />

          <ResizablePanel defaultSize={75} minSize={30}>
            {!activeSummary ? (
              <div className="flex flex-col items-center justify-center h-full text-muted-foreground">
                <MessageSquare className="h-8 w-8 mb-2 opacity-40" />
                <p className="text-sm">
                  {t('antigravity.sessions.selectHint')}
                </p>
              </div>
            ) : (
              <div className="flex flex-col h-full min-w-0">
                <div className="p-3 border-b space-y-2">
                  <div className="flex items-start justify-between gap-2 min-w-0">
                    <div className="min-w-0 flex-1">
                      <div className="flex items-center gap-2 flex-wrap">
                        <h2 className="font-semibold text-sm truncate">
                          {activeSummary.title}
                        </h2>
                        <Badge
                          variant={
                            activeSummary.source === 'desktop'
                              ? 'secondary'
                              : 'outline'
                          }
                          className="text-[11px]"
                        >
                          {activeSummary.source === 'desktop'
                            ? 'Desktop'
                            : 'CLI'}
                        </Badge>
                        {activeSummary.model && (
                          <Badge variant="outline" className="text-[11px]">
                            {activeSummary.model}
                          </Badge>
                        )}
                        {detailCache.loading && (
                          <Loader2 className="h-3.5 w-3.5 animate-spin text-muted-foreground" />
                        )}
                      </div>
                      {activeSummary.project && (
                        <p className="text-xs font-mono text-muted-foreground truncate mt-0.5">
                          {activeSummary.project}
                        </p>
                      )}
                    </div>

                    <div className="flex items-center gap-1.5 shrink-0">
                      <SingleSessionExportButton
                        disabled={!selectedSession}
                        onClick={() => {
                          if (!selectedSession) return
                          sessionExport.openWithSession(
                            normalizeAntigravitySessionDetail(selectedSession)
                          )
                        }}
                      />
                      {activeSummary.source === 'cli' && (
                        <>
                          <Button
                            variant="outline"
                            size="sm"
                            onClick={() =>
                              void handleResumeInTerminal(activeSummary)
                            }
                          >
                            <Terminal className="h-3.5 w-3.5 mr-1" />
                            {t('antigravity.sessions.resumeTerminal')}
                          </Button>
                          <Button
                            variant="outline"
                            size="sm"
                            onClick={() =>
                              void handleResumeExternal(activeSummary)
                            }
                          >
                            <ExternalLink className="h-3.5 w-3.5 mr-1" />
                            {t('antigravity.sessions.resumeExternal')}
                          </Button>
                        </>
                      )}
                    </div>
                  </div>

                  <SessionTokenStats tokenUsage={activeSummary.tokenUsage} />
                </div>

                <ScrollArea
                  ref={contentScrollRef}
                  className="flex-1 min-h-0 min-w-0 [&_[data-slot=scroll-area-viewport]>div]:!block"
                >
                  <div className="p-4 space-y-4 min-w-0">
                    {!selectedSession && detailCache.loading ? (
                      <div className="flex items-center justify-center py-12 text-xs text-muted-foreground gap-2">
                        <Loader2 className="h-4 w-4 animate-spin" />
                        <span>{t('common.loading')}</span>
                      </div>
                    ) : visibleMessages.length === 0 ? (
                      <p className="text-xs text-muted-foreground text-center py-8">
                        {t('antigravity.sessions.noTranscript')}
                      </p>
                    ) : (
                      <>
                        <MessageWindowBanner
                          shownCount={visibleMessages.length}
                          totalCount={displayMessages.length}
                          batchSize={DEFAULT_MESSAGE_WINDOW_SIZE}
                          onLoadEarlier={() =>
                            setVisibleMessageCount(
                              prev => prev + DEFAULT_MESSAGE_WINDOW_SIZE
                            )
                          }
                          onShowAll={() =>
                            setVisibleMessageCount(displayMessages.length)
                          }
                        />
                        {visibleMessages.map(msg => (
                          <MessageCard
                            key={msg.id}
                            msg={msg}
                            expandThinking={expandThinking}
                            shikiTheme={shikiTheme}
                            thinkingLabel={thinkingLabel}
                            toolOutputLabel={toolOutputLabel}
                          />
                        ))}
                      </>
                    )}
                  </div>
                </ScrollArea>
              </div>
            )}
          </ResizablePanel>
        </ResizablePanelGroup>
      </div>
      <SessionExportDialogs
        tool="antigravity"
        controller={sessionExport}
        batchItems={normalizeAntigravitySummariesForBatch(filteredSessions)}
        hasMoreSessions={hasMore}
        onEnsureAllLoaded={paginated.loadAllRemaining}
      />
    </div>
  )
}
