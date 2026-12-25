import { useState, useEffect, useRef } from 'react'
import { useTranslation } from 'react-i18next'
import type { BundledTheme } from 'shiki'
import {
  RefreshCw,
  MessageSquare,
  Clock,
  List,
  FolderTree,
  ChevronRight,
  ChevronDown,
  User,
  Bot,
  ArrowDownToLine,
  Brain,
  Eye,
  EyeOff,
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
  type PiSessionSummary,
  type PiSessionDetail,
} from '@/lib/bindings'
import { useTheme } from '@/hooks/use-theme'
import { showContextMenu } from '@/lib/context-menu'
import { computeTokenStats } from '@/lib/session-tokens'
import {
  SessionTokenBadges,
  SessionTokenStats,
} from '@/components/sessions/SessionTokenStats'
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
import {
  normalizePiSessionDetail,
  normalizePiSummariesForBatch,
} from '@/lib/session-export'

type ViewMode = 'list' | 'grouped'

function projectLabel(project: string): string {
  if (!project) return ''
  const parts = project.replace(/\\/g, '/').split('/').filter(Boolean)
  return parts[parts.length - 1] ?? project
}

export function PiSessionsPage() {
  const { t } = useTranslation()
  const { theme } = useTheme()
  const [selectedSession, setSelectedSession] =
    useState<PiSessionDetail | null>(null)
  const [selectedSummary, setSelectedSummary] =
    useState<PiSessionSummary | null>(null)
  const [error, setError] = useState<string | null>(null)
  const [viewMode, setViewMode] = useState<ViewMode>('list')
  const [visibleMessageCount, setVisibleMessageCount] = useState(
    DEFAULT_MESSAGE_WINDOW_SIZE
  )
  const detailCache = useSessionDetailCache<PiSessionDetail>()
  const sessionExport = useSessionExport()
  const [expandedProjects, setExpandedProjects] = useState<Set<string>>(
    new Set()
  )
  const [followMode, setFollowMode] = useState(false)
  const [expandThinking, setExpandThinking] = useState(() => {
    return localStorage.getItem('pi-sessions-expand-thinking') === 'true'
  })
  const [hideEmptySessions, setHideEmptySessions] = useState(() => {
    return localStorage.getItem('pi-sessions-hide-empty') !== 'false'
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
  const selectedSummaryRef = useRef<PiSessionSummary | null>(null)

  const selectedSessionId = selectedSession?.summary.id
  useEffect(() => {
    if (selectedSessionId && selectedSessionId !== prevSessionIdRef.current) {
      const viewport = contentScrollRef.current?.querySelector(
        '[data-slot="scroll-area-viewport"]'
      )
      viewport?.scrollTo(0, 0)
      prevMessageCountRef.current = 0
      prevSessionIdRef.current = selectedSessionId
    }
  }, [selectedSessionId])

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
    summary: PiSessionSummary,
    bypassCache = false
  ) => {
    const key = `${summary.path}:${summary.modifiedAt}`
    await detailCache.load({
      key,
      bypassCache,
      fetcher: () => commands.getPiSessionDetail(summary.path),
      onCacheMiss: bypassCache ? undefined : () => setSelectedSession(null),
      onSuccess: detail => setSelectedSession(detail),
      onError: err => setError(err),
    })
  }

  const paginated = usePaginatedSessions<PiSessionSummary>({
    fetchPage: (offset, limit) => commands.listPiSessionsPage(offset, limit),
    getKey: item => `${item.id}:${item.path}`,
    onSilentRefresh: latest => {
      const current = selectedSummaryRef.current
      if (current) {
        const updated = latest.find(s => s.path === current.path)
        if (updated && updated.modifiedAt !== current.modifiedAt) {
          setSelectedSummary(updated)
          void loadSessionDetail(updated, true)
        }
      }
    },
    onError: err => setError(err),
  })
  const { sessions, loading, hasMore, setSentinel } = paginated

  const loadSessions = async (silent = false) => {
    setError(null)
    await paginated.loadInitial(silent)
  }

  const loadAllRemainingRef = useRef(paginated.loadAllRemaining)

  useEffect(() => {
    if (viewMode === 'grouped') {
      void loadAllRemainingRef.current()
    }
  }, [viewMode])

  const loadSessionsRef = useRef(loadSessions)

  useEffect(() => {
    selectedSummaryRef.current = selectedSummary
    loadSessionsRef.current = loadSessions
    loadAllRemainingRef.current = paginated.loadAllRemaining
  })

  useEffect(() => {
    void loadSessionsRef.current(false)
    commands.startPiSessionsWatcher().catch(err => {
      console.error('Failed to start Pi sessions watcher:', err)
    })

    let active = true
    let unlistenFn: (() => void) | undefined
    void listen('pi-sessions-changed', () => {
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
      commands.stopPiSessionsWatcher().catch(err => {
        console.error('Failed to stop Pi sessions watcher:', err)
      })
    }
  }, [])

  const handleSelectSession = (session: PiSessionSummary) => {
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

  const handleDeleteSession = async (session: PiSessionSummary) => {
    const result = await commands.deletePiSession(session.path)
    if (result.status === 'ok') {
      detailCache.invalidatePrefix(`${session.path}:`)
      if (selectedSummary?.id === session.id) {
        detailCache.cancelPending()
        setSelectedSession(null)
        setSelectedSummary(null)
      }
      void loadSessions(true)
    } else {
      setError(result.error)
    }
  }

  const handleExportSessionSummary = (session: PiSessionSummary) => {
    if (selectedSession && selectedSummary?.path === session.path) {
      sessionExport.openWithSession(normalizePiSessionDetail(selectedSession))
      return
    }
    sessionExport.openWithLoader(async () => {
      const result = await commands.getPiSessionDetail(session.path)
      if (result.status === 'error') {
        throw new Error(result.error)
      }
      return normalizePiSessionDetail(result.data)
    })
  }

  const handleSessionContextMenu = async (
    event: React.MouseEvent,
    session: PiSessionSummary
  ) => {
    event.preventDefault()
    await showContextMenu([
      {
        id: 'export-md',
        label: t('sessions.export.contextExport'),
        action: () => handleExportSessionSummary(session),
      },
      {
        id: 'delete',
        label: t('common.delete'),
        action: () => handleDeleteSession(session),
      },
    ])
  }

  const formatDate = (timestamp: number) =>
    new Date(timestamp).toLocaleDateString(undefined, {
      year: 'numeric',
      month: 'short',
      day: 'numeric',
      hour: '2-digit',
      minute: '2-digit',
    })

  const filteredSessions = hideEmptySessions
    ? sessions.filter(session => {
        const stats = computeTokenStats(session.tokenUsage)
        return !(!stats.hasUsage && session.title === 'New Session')
      })
    : sessions

  const groupedSessions = filteredSessions.reduce<
    Record<string, PiSessionSummary[]>
  >((acc, session) => {
    const projectKey = session.project || 'unknown'
    ;(acc[projectKey] ??= []).push(session)
    return acc
  }, {})

  const groupedProjectNames = Object.keys(groupedSessions).sort((a, b) => {
    const maxA = Math.max(...(groupedSessions[a] ?? []).map(s => s.modifiedAt))
    const maxB = Math.max(...(groupedSessions[b] ?? []).map(s => s.modifiedAt))
    return maxB - maxA
  })

  const renderSessionItem = (
    session: PiSessionSummary,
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
      <div className="font-medium text-sm truncate">{session.title}</div>
      <div className="flex items-center gap-2 text-xs text-muted-foreground mt-1">
        <Clock className="h-3 w-3 shrink-0" />
        <span className="truncate">{formatDate(session.modifiedAt)}</span>
      </div>
      {projectLabel(session.project) && (
        <div className="text-xs text-muted-foreground mt-1 truncate">
          {projectLabel(session.project)}
        </div>
      )}
      <SessionTokenBadges tokenUsage={session.tokenUsage} className="mt-1.5" />
    </button>
  )

  const renderGroupedView = () => (
    <div className="p-2 space-y-1">
      {groupedProjectNames.map(projectName => {
        const projectSessions = groupedSessions[projectName] ?? []
        const isExpanded = expandedProjects.has(projectName)
        return (
          <div key={projectName}>
            <button
              onClick={() =>
                setExpandedProjects(previous => {
                  const next = new Set(previous)
                  if (next.has(projectName)) next.delete(projectName)
                  else next.add(projectName)
                  return next
                })
              }
              className="w-full flex items-center gap-2 p-2 rounded-md hover:bg-accent transition-colors text-sm"
            >
              {isExpanded ? (
                <ChevronDown className="h-4 w-4" />
              ) : (
                <ChevronRight className="h-4 w-4" />
              )}
              <span className="truncate flex-1 text-start font-medium">
                {projectName === 'unknown'
                  ? t('pi.sessions.unknownProject')
                  : projectLabel(projectName)}
              </span>
              <Badge variant="secondary" className="text-xs">
                {projectSessions.length}
              </Badge>
            </button>
            {isExpanded && (
              <div className="ml-4 space-y-1">
                {projectSessions.map(session =>
                  renderSessionItem(session, selectedSummary?.id === session.id)
                )}
              </div>
            )}
          </div>
        )
      })}
    </div>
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
        <h1 className="text-xl font-semibold">{t('pi.sessions.title')}</h1>
        <div className="flex items-center gap-2">
          <Tooltip>
            <TooltipTrigger asChild>
              <Button
                variant={hideEmptySessions ? 'secondary' : 'outline'}
                size="icon"
                className="h-8 w-8"
                onClick={() => {
                  const next = !hideEmptySessions
                  setHideEmptySessions(next)
                  localStorage.setItem('pi-sessions-hide-empty', String(next))
                }}
              >
                {hideEmptySessions ? (
                  <EyeOff className="h-4 w-4" />
                ) : (
                  <Eye className="h-4 w-4" />
                )}
              </Button>
            </TooltipTrigger>
            <TooltipContent>
              {hideEmptySessions
                ? t('pi.sessions.hideEmptySessionsOn')
                : t('pi.sessions.hideEmptySessionsOff')}
            </TooltipContent>
          </Tooltip>
          <Tooltip>
            <TooltipTrigger asChild>
              <Button
                variant="outline"
                size="icon"
                className="h-8 w-8"
                onClick={() =>
                  setViewMode(viewMode === 'list' ? 'grouped' : 'list')
                }
              >
                {viewMode === 'list' ? (
                  <List className="h-4 w-4" />
                ) : (
                  <FolderTree className="h-4 w-4" />
                )}
              </Button>
            </TooltipTrigger>
            <TooltipContent>
              {viewMode === 'list'
                ? t('pi.sessions.listView')
                : t('pi.sessions.groupedView')}
            </TooltipContent>
          </Tooltip>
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
                    'pi-sessions-expand-thinking',
                    String(next)
                  )
                }}
              >
                <Brain className="h-4 w-4" />
              </Button>
            </TooltipTrigger>
            <TooltipContent>
              {expandThinking
                ? t('pi.sessions.expandThinkingOn')
                : t('pi.sessions.expandThinkingOff')}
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
            ) : filteredSessions.length === 0 ? (
              <div className="flex flex-col items-center justify-center p-4 text-muted-foreground text-sm">
                <MessageSquare className="h-8 w-8 mb-2 opacity-50" />
                <p>{t('pi.sessions.noSessions')}</p>
              </div>
            ) : viewMode === 'list' ? (
              <div className="p-2 space-y-1">
                {filteredSessions.map(session =>
                  renderSessionItem(session, selectedSummary?.id === session.id)
                )}
                {hasMore && <div ref={setSentinel} className="h-px" />}
              </div>
            ) : (
              renderGroupedView()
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
                          {summary.model}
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
                            normalizePiSessionDetail(selectedSession)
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
                            ? t('pi.sessions.followModeOn')
                            : t('pi.sessions.followModeOff')}
                        </TooltipContent>
                      </Tooltip>
                    </div>
                  </div>
                  <SessionTokenStats tokenUsage={summary.tokenUsage} />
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
                            : message.role === 'assistant'
                              ? 'justify-start'
                              : 'justify-center',
                          !message.isActiveBranch && 'opacity-60'
                        )}
                      >
                        {message.role === 'assistant' && (
                          <div className="shrink-0 w-8 h-8 rounded-full bg-primary/10 flex items-center justify-center">
                            <Bot className="h-4 w-4 text-primary" />
                          </div>
                        )}
                        <div
                          className={cn(
                            'max-w-[80%] rounded-lg p-3',
                            message.role === 'user'
                              ? 'bg-primary text-primary-foreground'
                              : message.role === 'system'
                                ? 'bg-muted/70 text-muted-foreground text-sm'
                                : 'bg-muted'
                          )}
                        >
                          {message.content.map((block, index) => (
                            <div key={index} className="select-text">
                              {block.type === 'thinking' && block.thinking ? (
                                <details
                                  open={expandThinking}
                                  className="text-xs opacity-70 mb-2"
                                >
                                  <summary className="cursor-pointer">
                                    {t('pi.sessions.thinking')}
                                  </summary>
                                  <div className="mt-1 pl-2 border-l-2 border-muted-foreground/30">
                                    {block.thinking}
                                  </div>
                                </details>
                              ) : block.type === 'image' ? (
                                <div className="text-xs italic opacity-70">
                                  {t('pi.sessions.image')}
                                </div>
                              ) : block.text ? (
                                message.role === 'user' ? (
                                  <div className="whitespace-pre-wrap text-sm">
                                    {block.text}
                                  </div>
                                ) : (
                                  <Streamdown shikiTheme={shikiTheme}>
                                    {block.text}
                                  </Streamdown>
                                )
                              ) : null}
                            </div>
                          ))}
                        </div>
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
                <p>{t('pi.sessions.selectSessionHint')}</p>
              </div>
            )}
          </div>
        </ResizablePanel>
      </ResizablePanelGroup>
      <SessionExportDialogs
        tool="pi"
        controller={sessionExport}
        batchItems={normalizePiSummariesForBatch(sessions)}
        hasMoreSessions={hasMore}
        onEnsureAllLoaded={paginated.loadAllRemaining}
      />
    </div>
  )
}
