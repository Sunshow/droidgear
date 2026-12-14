import { useEffect, useRef, useState, useTransition } from 'react'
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

const LIST_BATCH_SIZE = 30
const MESSAGE_BATCH_SIZE = 40
const DETAIL_CACHE_CAPACITY = 40

type SourceFilter = 'all' | 'cli' | 'desktop'

function projectLabel(project: string): string {
  if (!project) return ''
  const parts = project.replace(/\\/g, '/').split('/').filter(Boolean)
  return parts[parts.length - 1] ?? project
}

function formatDate(ms: number): string {
  if (!ms) return ''
  return new Date(ms).toLocaleString()
}

function detailCacheKey(
  id: string,
  source: string,
  modifiedAt: number
): string {
  return `${source}:${id}:${modifiedAt}`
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
        'rounded-lg border p-3 space-y-2',
        msg.role === 'user'
          ? 'bg-muted/40'
          : msg.role === 'error'
            ? 'border-destructive/40 bg-destructive/5'
            : 'bg-card'
      )}
    >
      <div className="flex items-center justify-between text-xs text-muted-foreground">
        <span className="flex items-center gap-1.5 font-medium text-foreground">
          {msg.role === 'user' ? (
            <User className="h-3.5 w-3.5" />
          ) : msg.role === 'tool' ? (
            <Wrench className="h-3.5 w-3.5" />
          ) : msg.role === 'error' ? (
            <AlertCircle className="h-3.5 w-3.5 text-destructive" />
          ) : (
            <Bot className="h-3.5 w-3.5" />
          )}
          {msg.role}
          {msg.model ? ` · ${msg.model}` : ''}
        </span>
        <span className="font-mono text-[11px]">{msg.timestamp}</span>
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
              className="prose prose-sm dark:prose-invert max-w-none select-text"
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
  const [, startTransition] = useTransition()

  const [sessions, setSessions] = useState<AntigravitySessionSummary[]>([])
  const [selectedSummary, setSelectedSummary] =
    useState<AntigravitySessionSummary | null>(null)
  const [selectedSession, setSelectedSession] =
    useState<AntigravitySessionDetail | null>(null)
  const [loading, setLoading] = useState(true)
  const [detailLoading, setDetailLoading] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const [sourceFilter, setSourceFilter] = useState<SourceFilter>('all')
  const [hideSubagents, setHideSubagents] = useState(true)
  const [groupByProject, setGroupByProject] = useState(false)
  const [followMode, setFollowMode] = useState(false)
  const [showToolOutputs, setShowToolOutputs] = useState(false)
  const [expandThinking, setExpandThinking] = useState(() => {
    return (
      localStorage.getItem('antigravity-sessions-expand-thinking') === 'true'
    )
  })
  const [visibleListCount, setVisibleListCount] = useState(LIST_BATCH_SIZE)
  const [visibleMessageCount, setVisibleMessageCount] =
    useState(MESSAGE_BATCH_SIZE)
  const [listSentinel, setListSentinel] = useState<HTMLDivElement | null>(null)
  const [systemPrefersDark, setSystemPrefersDark] = useState(
    () => window.matchMedia('(prefers-color-scheme: dark)').matches
  )

  const contentScrollRef = useRef<HTMLDivElement>(null)
  const detailCacheRef = useRef<Map<string, AntigravitySessionDetail>>(
    new Map()
  )
  const requestSeqRef = useRef(0)
  const selectedSummaryRef = useRef<AntigravitySessionSummary | null>(null)
  selectedSummaryRef.current = selectedSummary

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

  const cacheDetail = (key: string, detail: AntigravitySessionDetail): void => {
    const cache = detailCacheRef.current
    if (cache.has(key)) {
      cache.delete(key)
    } else if (cache.size >= DETAIL_CACHE_CAPACITY) {
      const oldest = cache.keys().next().value
      if (oldest !== undefined) cache.delete(oldest)
    }
    cache.set(key, detail)
  }

  const loadDetail = async (
    summary: AntigravitySessionSummary,
    bypassCache = false
  ) => {
    const key = detailCacheKey(summary.id, summary.source, summary.modifiedAt)
    if (!bypassCache) {
      const cached = detailCacheRef.current.get(key)
      if (cached) {
        // Refresh LRU recency.
        cacheDetail(key, cached)
        setDetailLoading(false)
        startTransition(() => {
          setSelectedSession(cached)
        })
        return
      }
    }

    const seq = ++requestSeqRef.current
    setDetailLoading(true)
    try {
      const result = await commands.getAntigravitySessionDetail(
        summary.id,
        summary.source
      )
      // Drop stale responses if user already clicked another session.
      if (seq !== requestSeqRef.current) return
      if (result.status === 'ok') {
        cacheDetail(key, result.data)
        startTransition(() => {
          setSelectedSession(result.data)
        })
      } else {
        setError(result.error)
      }
    } catch (e) {
      if (seq !== requestSeqRef.current) return
      setError(String(e))
    } finally {
      if (seq === requestSeqRef.current) {
        setDetailLoading(false)
      }
    }
  }

  const loadSessions = async (silent = false) => {
    if (!silent) setLoading(true)
    setError(null)
    try {
      const result = await commands.listAntigravitySessions()
      if (result.status === 'ok') {
        setSessions(result.data)
        // If watching live updates, only refresh the active session when its timestamp changed.
        const current = selectedSummaryRef.current
        if (silent && current) {
          const updated = result.data.find(
            s => s.id === current.id && s.source === current.source
          )
          if (updated && updated.modifiedAt !== current.modifiedAt) {
            setSelectedSummary(updated)
            void loadDetail(updated, true)
          }
        }
      } else {
        setError(result.error)
      }
    } catch (e) {
      setError(String(e))
    } finally {
      if (!silent) setLoading(false)
    }
  }

  const loadSessionsRef = useRef(loadSessions)
  loadSessionsRef.current = loadSessions

  useEffect(() => {
    void loadSessionsRef.current(false)
    void commands.startAntigravitySessionsWatcher()
    let unlisten: (() => void) | undefined
    void listen('antigravity-sessions-changed', () => {
      void loadSessionsRef.current(true)
    }).then(fn => {
      unlisten = fn
    })
    return () => {
      unlisten?.()
      void commands.stopAntigravitySessionsWatcher()
    }
  }, [])

  const filteredSessions = sessions.filter(s => {
    if (sourceFilter !== 'all' && s.source !== sourceFilter) return false
    if (hideSubagents && s.nestingDepth > 0) return false
    return true
  })

  const visibleSessions = filteredSessions.slice(0, visibleListCount)

  useEffect(() => {
    if (!listSentinel) return
    const observer = new IntersectionObserver(entries => {
      if (entries[0]?.isIntersecting) {
        setVisibleListCount(prev =>
          Math.min(prev + LIST_BATCH_SIZE, filteredSessions.length)
        )
      }
    })
    observer.observe(listSentinel)
    return () => observer.disconnect()
  }, [listSentinel, filteredSessions.length])

  const allMessages = selectedSession?.messages ?? []
  const toolOutputCount = allMessages.filter(m => m.role === 'tool').length
  const displayMessages = showToolOutputs
    ? allMessages
    : allMessages.filter(m => m.role !== 'tool')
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
    setVisibleMessageCount(MESSAGE_BATCH_SIZE)
    const key = detailCacheKey(session.id, session.source, session.modifiedAt)
    if (!detailCacheRef.current.has(key)) {
      // Clear stale messages immediately while keeping the new header visible.
      setSelectedSession(null)
    }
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

  const renderSessionRow = (session: AntigravitySessionSummary) => {
    const isSelected =
      selectedSummary?.id === session.id &&
      selectedSummary?.source === session.source
    return (
      <button
        key={`${session.source}:${session.id}`}
        type="button"
        onClick={() => handleSelectSession(session)}
        className={cn(
          'w-full text-left rounded-md px-2.5 py-2 transition-colors border border-transparent',
          isSelected
            ? 'bg-accent text-accent-foreground border-border'
            : 'hover:bg-muted/60'
        )}
      >
        <div className="flex items-center justify-between gap-2">
          <span className="font-medium text-xs truncate">{session.title}</span>
          <Badge
            variant={session.source === 'desktop' ? 'secondary' : 'outline'}
            className="text-[10px] shrink-0"
          >
            {session.source === 'desktop' ? 'Desktop' : 'CLI'}
          </Badge>
        </div>
        <div className="flex items-center justify-between gap-2 mt-1 text-[11px] text-muted-foreground">
          <span className="truncate">
            {projectLabel(session.project) || session.projectId || '—'}
          </span>
          <span className="shrink-0 flex items-center gap-1">
            <Clock className="h-3 w-3" />
            {formatDate(session.modifiedAt)}
          </span>
        </div>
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
            {filteredSessions.length}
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
                setVisibleListCount(LIST_BATCH_SIZE)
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

          <Button
            variant="outline"
            size="sm"
            onClick={() => {
              detailCacheRef.current.clear()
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
          <ResizablePanel defaultSize={32} minSize={20} maxSize={50}>
            <ScrollArea className="h-full">
              <div className="p-2 space-y-1">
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
                {visibleListCount < filteredSessions.length && (
                  <div ref={setListSentinel} className="h-6" />
                )}
              </div>
            </ScrollArea>
          </ResizablePanel>

          <ResizableHandle withHandle />

          <ResizablePanel defaultSize={68} minSize={40}>
            {!activeSummary ? (
              <div className="flex flex-col items-center justify-center h-full text-muted-foreground">
                <MessageSquare className="h-8 w-8 mb-2 opacity-40" />
                <p className="text-sm">
                  {t('antigravity.sessions.selectHint')}
                </p>
              </div>
            ) : (
              <div className="flex flex-col h-full">
                <div className="p-3 border-b space-y-2">
                  <div className="flex items-start justify-between gap-2">
                    <div className="min-w-0">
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
                        {detailLoading && (
                          <Loader2 className="h-3.5 w-3.5 animate-spin text-muted-foreground" />
                        )}
                      </div>
                      {activeSummary.project && (
                        <p className="text-xs font-mono text-muted-foreground truncate mt-0.5">
                          {activeSummary.project}
                        </p>
                      )}
                    </div>

                    {activeSummary.source === 'cli' && (
                      <div className="flex items-center gap-1.5 shrink-0">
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
                      </div>
                    )}
                  </div>

                  <SessionTokenStats tokenUsage={activeSummary.tokenUsage} />
                </div>

                <ScrollArea ref={contentScrollRef} className="flex-1 min-h-0">
                  <div className="p-4 space-y-4">
                    {!selectedSession && detailLoading ? (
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
                        {hiddenEarlierCount > 0 && (
                          <div className="flex items-center justify-between gap-2 rounded-md border bg-muted/40 px-3 py-2 text-xs text-muted-foreground">
                            <span>
                              {t('antigravity.sessions.showingLatest', {
                                shown: visibleMessages.length,
                                total: displayMessages.length,
                              })}
                            </span>
                            <div className="flex items-center gap-1.5">
                              <Button
                                variant="outline"
                                size="sm"
                                onClick={() =>
                                  setVisibleMessageCount(
                                    prev => prev + MESSAGE_BATCH_SIZE
                                  )
                                }
                              >
                                {t('antigravity.sessions.loadEarlier', {
                                  count: Math.min(
                                    MESSAGE_BATCH_SIZE,
                                    hiddenEarlierCount
                                  ),
                                })}
                              </Button>
                              <Button
                                variant="ghost"
                                size="sm"
                                onClick={() =>
                                  setVisibleMessageCount(displayMessages.length)
                                }
                              >
                                {t('antigravity.sessions.showAll')}
                              </Button>
                            </div>
                          </div>
                        )}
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
    </div>
  )
}
