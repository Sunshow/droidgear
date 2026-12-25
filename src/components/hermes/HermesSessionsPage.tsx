import { useState, useEffect, useRef } from 'react'
import { useTranslation } from 'react-i18next'
import type { BundledTheme } from 'shiki'
import {
  RefreshCw,
  MessageSquare,
  Clock,
  User,
  Bot,
  ArrowDownToLine,
  Brain,
  Wrench,
  Pin,
  Archive,
} from 'lucide-react'
import { Streamdown } from 'streamdown'
import { listen } from '@tauri-apps/api/event'
import { Button } from '@/components/ui/button'
import { ScrollArea } from '@/components/ui/scroll-area'
import { Badge } from '@/components/ui/badge'
import {
  Tooltip,
  TooltipContent,
  TooltipTrigger,
} from '@/components/ui/tooltip'
import {
  ResizablePanelGroup,
  ResizablePanel,
  ResizableHandle,
} from '@/components/ui/resizable'
import { cn } from '@/lib/utils'
import {
  commands,
  type ContentBlock,
  type HermesSessionDetail,
  type HermesSessionSummary,
} from '@/lib/bindings'
import { useTheme } from '@/hooks/use-theme'
import { showContextMenu } from '@/lib/context-menu'
import {
  SessionTokenBadges,
  SessionTokenStats,
} from '@/components/sessions/SessionTokenStats'
import { SessionUsageBreakdown } from '@/components/sessions/SessionUsageBreakdown'
import { MessageWindowBanner } from '@/components/sessions/MessageWindowBanner'
import { LazyDetails } from '@/components/sessions/LazyDetails'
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
import {
  normalizeHermesSessionDetail,
  normalizeHermesSummariesForBatch,
} from '@/lib/session-export'

const LIST_BATCH_SIZE = 20

function projectLabel(project: string): string {
  if (!project) return ''
  const parts = project.replace(/\\/g, '/').split('/').filter(Boolean)
  return parts[parts.length - 1] ?? project
}

function ToolCallSummary({ block }: { block: ContentBlock }) {
  return (
    <div className="flex items-center gap-2 text-xs text-muted-foreground my-1 select-text">
      <Wrench className="h-3 w-3 shrink-0" />
      <span className="font-mono truncate">{block.text}</span>
    </div>
  )
}

export function HermesSessionsPage() {
  const { t } = useTranslation()
  const { theme } = useTheme()
  const [selectedSession, setSelectedSession] =
    useState<HermesSessionDetail | null>(null)
  const [selectedSummary, setSelectedSummary] =
    useState<HermesSessionSummary | null>(null)
  const [error, setError] = useState<string | null>(null)
  const [followMode, setFollowMode] = useState(false)
  const [visibleMessageCount, setVisibleMessageCount] = useState(
    DEFAULT_MESSAGE_WINDOW_SIZE
  )
  const detailCache = useSessionDetailCache<HermesSessionDetail>()
  const sessionExport = useSessionExport()
  const [expandThinking, setExpandThinking] = useState(() => {
    return localStorage.getItem('hermes-sessions-expand-thinking') === 'true'
  })
  const [systemPrefersDark, setSystemPrefersDark] = useState(
    () => window.matchMedia('(prefers-color-scheme: dark)').matches
  )

  useEffect(() => {
    if (theme !== 'system') return
    const mediaQuery = window.matchMedia('(prefers-color-scheme: dark)')
    const handleChange = (event: MediaQueryListEvent) => {
      setSystemPrefersDark(event.matches)
    }
    mediaQuery.addEventListener('change', handleChange)
    return () => mediaQuery.removeEventListener('change', handleChange)
  }, [theme])

  const isDark = theme === 'dark' || (theme === 'system' && systemPrefersDark)
  const shikiTheme: [BundledTheme, BundledTheme] = isDark
    ? ['github-light', 'github-dark']
    : ['github-light', 'github-light']

  const contentScrollRef = useRef<HTMLDivElement>(null)
  const prevMessageCountRef = useRef(0)
  const prevSessionIdRef = useRef<string | null>(null)
  const selectedSummaryRef = useRef<HermesSessionSummary | null>(null)

  const selectedSessionKey = selectedSession?.summary.id
  useEffect(() => {
    if (selectedSessionKey && selectedSessionKey !== prevSessionIdRef.current) {
      const viewport = contentScrollRef.current?.querySelector(
        '[data-slot="scroll-area-viewport"]'
      )
      viewport?.scrollTo(0, 0)
      prevMessageCountRef.current = 0
      prevSessionIdRef.current = selectedSessionKey
    }
  }, [selectedSessionKey])

  const messageCount = selectedSession?.messages.length ?? 0
  useEffect(() => {
    if (
      followMode &&
      messageCount > prevMessageCountRef.current &&
      contentScrollRef.current
    ) {
      const timeoutId = setTimeout(() => {
        const viewport = contentScrollRef.current?.querySelector(
          '[data-slot="scroll-area-viewport"]'
        )
        viewport?.scrollTo({ top: viewport.scrollHeight, behavior: 'smooth' })
      }, 50)
      prevMessageCountRef.current = messageCount
      return () => clearTimeout(timeoutId)
    }
    prevMessageCountRef.current = messageCount
  }, [followMode, messageCount])

  const loadSessionDetail = async (
    summary: HermesSessionSummary,
    bypassCache = false
  ) => {
    const key = `${summary.id}:${summary.modifiedAt}`
    await detailCache.load({
      key,
      bypassCache,
      fetcher: () => commands.getHermesSessionDetail(summary.id),
      onCacheMiss: bypassCache ? undefined : () => setSelectedSession(null),
      onSuccess: detail => setSelectedSession(detail),
      onError: err => setError(err),
    })
  }

  const paginated = usePaginatedSessions<HermesSessionSummary>({
    pageSize: LIST_BATCH_SIZE,
    fetchPage: (offset, limit) =>
      commands.listHermesSessionsPage(offset, limit),
    getKey: item => item.id,
    onSilentRefresh: latest => {
      const current = selectedSummaryRef.current
      if (current) {
        const updated = latest.find(s => s.id === current.id)
        if (updated && updated.modifiedAt !== current.modifiedAt) {
          setSelectedSummary(updated)
          void loadSessionDetail(updated, true)
        }
      }
    },
    onError: err => setError(err),
  })
  const { sessions, loading, hasMore: hasMoreSessions, setSentinel } = paginated

  const loadSessions = async (silent = false) => {
    setError(null)
    await paginated.loadInitial(silent)
  }

  const loadSessionsRef = useRef(loadSessions)

  useEffect(() => {
    selectedSummaryRef.current = selectedSummary
    loadSessionsRef.current = loadSessions
  })

  useEffect(() => {
    void loadSessionsRef.current(false)
    commands.startHermesSessionsWatcher().catch(err => {
      console.error('Failed to start Hermes sessions watcher:', err)
    })

    let active = true
    let unlistenFn: (() => void) | undefined
    void listen('hermes-sessions-changed', () => {
      void loadSessionsRef.current(true)
    }).then(fn => {
      if (active) {
        unlistenFn = fn
      } else {
        fn()
      }
    })

    return () => {
      active = false
      unlistenFn?.()
      commands.stopHermesSessionsWatcher().catch(err => {
        console.error('Failed to stop Hermes sessions watcher:', err)
      })
    }
  }, [])

  const handleSelectSession = (session: HermesSessionSummary) => {
    setSelectedSummary(session)
    setVisibleMessageCount(DEFAULT_MESSAGE_WINDOW_SIZE)
    void loadSessionDetail(session)
  }

  const handleFollowToggle = () => {
    const nextFollowMode = !followMode
    setFollowMode(nextFollowMode)
    if (nextFollowMode) {
      const viewport = contentScrollRef.current?.querySelector(
        '[data-slot="scroll-area-viewport"]'
      )
      viewport?.scrollTo({ top: viewport.scrollHeight, behavior: 'smooth' })
    }
  }

  const formatDate = (timestamp: number) => {
    if (!timestamp) return ''
    return new Date(timestamp).toLocaleDateString(undefined, {
      year: 'numeric',
      month: 'short',
      day: 'numeric',
      hour: '2-digit',
      minute: '2-digit',
    })
  }

  const visibleSessions = sessions

  const handleExportSessionSummary = (session: HermesSessionSummary) => {
    if (selectedSession && selectedSummary?.id === session.id) {
      sessionExport.openWithSession(
        normalizeHermesSessionDetail(selectedSession)
      )
      return
    }
    sessionExport.openWithLoader(async () => {
      const result = await commands.getHermesSessionDetail(session.id)
      if (result.status === 'error') {
        throw new Error(result.error)
      }
      return normalizeHermesSessionDetail(result.data)
    })
  }

  const handleSessionContextMenu = async (
    event: React.MouseEvent,
    session: HermesSessionSummary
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

  const renderSessionItem = (
    session: HermesSessionSummary,
    isSelected: boolean
  ) => (
    <button
      key={session.id}
      onClick={() => handleSelectSession(session)}
      onContextMenu={event => handleSessionContextMenu(event, session)}
      className={cn(
        'w-full text-start p-2 rounded-md hover:bg-accent transition-colors',
        isSelected && 'bg-accent'
      )}
    >
      <div className="flex items-center gap-1.5">
        {session.pinned && (
          <Pin className="h-3 w-3 shrink-0 text-muted-foreground" />
        )}
        {session.archived && (
          <Archive className="h-3 w-3 shrink-0 text-muted-foreground" />
        )}
        <span className="font-medium text-sm truncate">{session.title}</span>
      </div>
      <div className="flex items-center gap-2 text-xs text-muted-foreground mt-1">
        <Clock className="h-3 w-3 shrink-0" />
        <span className="truncate">{formatDate(session.modifiedAt)}</span>
        {session.source && (
          <Badge variant="outline" className="text-[10px] px-1 py-0">
            {session.source}
          </Badge>
        )}
      </div>
      {projectLabel(session.project) && (
        <div className="text-xs text-muted-foreground mt-1 truncate">
          {projectLabel(session.project)}
        </div>
      )}
      <SessionTokenBadges tokenUsage={session.tokenUsage} className="mt-1.5" />
    </button>
  )

  const renderBlocks = (message: HermesSessionDetail['messages'][number]) => (
    <>
      {message.content.map((block, index) => {
        if (block.type === 'thinking' && block.thinking) {
          return (
            <details
              key={index}
              open={expandThinking}
              className="text-xs opacity-70 mb-2"
            >
              <summary className="cursor-pointer">
                {t('hermes.sessions.thinking')}
              </summary>
              <div className="mt-1 pl-2 border-l-2 border-muted-foreground/30 whitespace-pre-wrap">
                {block.thinking}
              </div>
            </details>
          )
        }
        if (block.type === 'toolCall') {
          return <ToolCallSummary key={index} block={block} />
        }
        if (!block.text) return null
        const blockText = block.text
        // Tool results stay collapsed and lazy-mount Markdown until expanded.
        if (message.role === 'tool') {
          return (
            <LazyDetails
              key={index}
              className="text-xs mt-1"
              summaryClassName="cursor-pointer text-muted-foreground"
              summary={
                message.toolName
                  ? `${t('hermes.sessions.toolResult')} · ${message.toolName}`
                  : t('hermes.sessions.toolResult')
              }
            >
              {() => (
                <div className="mt-1 select-text">
                  <Streamdown shikiTheme={shikiTheme}>{blockText}</Streamdown>
                </div>
              )}
            </LazyDetails>
          )
        }
        return (
          <div key={index} className="select-text">
            {message.role === 'user' ? (
              <div className="whitespace-pre-wrap text-sm">{block.text}</div>
            ) : (
              <Streamdown shikiTheme={shikiTheme}>{block.text}</Streamdown>
            )}
          </div>
        )
      })}
    </>
  )

  const summary = selectedSession?.summary
  const allMessages = selectedSession?.messages ?? []
  const hiddenEarlierCount = Math.max(
    0,
    allMessages.length - visibleMessageCount
  )
  const visibleMessages =
    hiddenEarlierCount > 0 ? allMessages.slice(hiddenEarlierCount) : allMessages

  return (
    <div className="flex flex-col h-full">
      <div className="flex items-center justify-between p-4 border-b">
        <h1 className="text-xl font-semibold">{t('hermes.sessions.title')}</h1>
        <div className="flex items-center gap-2">
          <Tooltip>
            <TooltipTrigger asChild>
              <Button
                variant={expandThinking ? 'secondary' : 'outline'}
                size="icon"
                className="h-8 w-8"
                onClick={() => {
                  const next = !expandThinking
                  setExpandThinking(next)
                  localStorage.setItem(
                    'hermes-sessions-expand-thinking',
                    String(next)
                  )
                }}
              >
                <Brain className="h-4 w-4" />
              </Button>
            </TooltipTrigger>
            <TooltipContent>
              {expandThinking
                ? t('hermes.sessions.expandThinkingOn')
                : t('hermes.sessions.expandThinkingOff')}
            </TooltipContent>
          </Tooltip>
          <BatchSessionExportButton
            onClick={sessionExport.openBatch}
            disabled={sessions.length === 0}
          />
          <Button
            variant="outline"
            size="sm"
            onClick={() => void loadSessions(false)}
            disabled={loading}
          >
            <RefreshCw
              className={cn('h-4 w-4 mr-2', loading && 'animate-spin')}
            />
            {t('common.refresh')}
          </Button>
        </div>
      </div>

      <ResizablePanelGroup direction="horizontal">
        <ResizablePanel defaultSize={25} minSize={15}>
          <ScrollArea className="h-full">
            {loading && sessions.length === 0 ? (
              <div className="flex items-center justify-center p-4 text-muted-foreground">
                {t('common.loading')}
              </div>
            ) : error ? (
              <div className="p-4 text-destructive text-sm">{error}</div>
            ) : sessions.length === 0 ? (
              <div className="flex flex-col items-center justify-center p-4 text-muted-foreground text-sm">
                <MessageSquare className="h-8 w-8 mb-2 opacity-50" />
                <p>{t('hermes.sessions.noSessions')}</p>
              </div>
            ) : (
              <div className="p-2 space-y-1">
                {visibleSessions.map(session =>
                  renderSessionItem(session, selectedSummary?.id === session.id)
                )}
                {hasMoreSessions && <div ref={setSentinel} className="h-px" />}
              </div>
            )}
          </ScrollArea>
        </ResizablePanel>

        <ResizableHandle />

        <ResizablePanel defaultSize={75} minSize={30}>
          <div className="flex flex-col h-full min-w-0">
            {detailCache.loading && !selectedSession ? (
              <div className="flex items-center justify-center h-full text-muted-foreground">
                {t('common.loading')}
              </div>
            ) : summary && selectedSession ? (
              <>
                <div className="p-4 border-b">
                  <div className="flex items-start justify-between gap-4">
                    <div className="min-w-0 flex-1">
                      <h2 className="font-medium truncate">{summary.title}</h2>
                      <div className="flex flex-wrap items-center gap-x-4 gap-y-1 text-xs text-muted-foreground mt-1">
                        <span>{formatDate(summary.modifiedAt)}</span>
                        <span>
                          {summary.modelProvider
                            ? `${summary.modelProvider}/`
                            : ''}
                          {summary.model || t('hermes.sessions.unknownModel')}
                        </span>
                        {summary.source && <span>{summary.source}</span>}
                        <span>
                          {t('hermes.sessions.messagesUnit', {
                            count: summary.messageCount,
                          })}
                        </span>
                      </div>
                      {summary.project && (
                        <div className="text-xs text-muted-foreground mt-1 truncate">
                          {summary.project}
                        </div>
                      )}
                    </div>
                    <div className="flex items-center gap-1.5 shrink-0">
                      <SingleSessionExportButton
                        onClick={() =>
                          sessionExport.openWithSession(
                            normalizeHermesSessionDetail(selectedSession)
                          )
                        }
                      />
                      <Tooltip>
                        <TooltipTrigger asChild>
                          <Button
                            variant={followMode ? 'default' : 'outline'}
                            size="icon"
                            className="h-8 w-8 shrink-0"
                            onClick={handleFollowToggle}
                          >
                            <ArrowDownToLine className="h-4 w-4" />
                          </Button>
                        </TooltipTrigger>
                        <TooltipContent>
                          {followMode
                            ? t('hermes.sessions.followModeOn')
                            : t('hermes.sessions.followModeOff')}
                        </TooltipContent>
                      </Tooltip>
                    </div>
                  </div>
                  <SessionTokenStats tokenUsage={summary.tokenUsage} />
                  <SessionUsageBreakdown
                    rows={selectedSession.usageBreakdown}
                  />
                </div>
                <ScrollArea ref={contentScrollRef} className="flex-1 min-w-0">
                  <div className="p-4 space-y-4">
                    <MessageWindowBanner
                      shownCount={visibleMessages.length}
                      totalCount={allMessages.length}
                      batchSize={DEFAULT_MESSAGE_WINDOW_SIZE}
                      onLoadEarlier={() =>
                        setVisibleMessageCount(
                          prev => prev + DEFAULT_MESSAGE_WINDOW_SIZE
                        )
                      }
                      onShowAll={() =>
                        setVisibleMessageCount(allMessages.length)
                      }
                    />
                    {visibleMessages.map(message => (
                      <div
                        key={message.id}
                        className={cn(
                          'flex gap-3',
                          message.role === 'user'
                            ? 'justify-end'
                            : 'justify-start',
                          !message.isActive && 'opacity-60'
                        )}
                      >
                        {message.role === 'assistant' && (
                          <div className="shrink-0 w-8 h-8 rounded-full bg-primary/10 flex items-center justify-center">
                            <Bot className="h-4 w-4 text-primary" />
                          </div>
                        )}
                        {message.role === 'tool' ? (
                          <div className="max-w-[80%] rounded-lg p-3 bg-muted/50 flex-1 min-w-0">
                            {renderBlocks(message)}
                          </div>
                        ) : (
                          <div
                            className={cn(
                              'max-w-[80%] rounded-lg p-3',
                              message.role === 'user'
                                ? 'bg-primary text-primary-foreground'
                                : 'bg-muted'
                            )}
                          >
                            {renderBlocks(message)}
                          </div>
                        )}
                        {message.role === 'user' && (
                          <div className="shrink-0 w-8 h-8 rounded-full bg-primary flex items-center justify-center">
                            <User className="h-4 w-4 text-primary-foreground" />
                          </div>
                        )}
                      </div>
                    ))}
                  </div>
                </ScrollArea>
              </>
            ) : (
              <div className="flex items-center justify-center h-full text-muted-foreground">
                <p>{t('hermes.sessions.selectSessionHint')}</p>
              </div>
            )}
          </div>
        </ResizablePanel>
      </ResizablePanelGroup>
      <SessionExportDialogs
        tool="hermes"
        controller={sessionExport}
        batchItems={normalizeHermesSummariesForBatch(sessions)}
        hasMoreSessions={hasMoreSessions}
        onEnsureAllLoaded={paginated.loadAllRemaining}
      />
    </div>
  )
}
