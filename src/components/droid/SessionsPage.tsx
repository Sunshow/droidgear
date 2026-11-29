import { useState, useEffect, useCallback, useRef } from 'react'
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
  type SessionSummary,
  type SessionDetail,
  type SessionProject,
} from '@/lib/bindings'
import { useTheme } from '@/hooks/use-theme'
import { showContextMenu } from '@/lib/context-menu'
import {
  computeTokenStats,
  formatCacheRate,
  formatCompactTokens,
  getCacheRateBadgeClass,
} from '@/lib/session-tokens'
import { SessionTokenStats } from './SessionTokenStats'

type ViewMode = 'list' | 'grouped'

export function SessionsPage() {
  const { t } = useTranslation()
  const { theme } = useTheme()
  const [sessions, setSessions] = useState<SessionSummary[]>([])
  const [projects, setProjects] = useState<SessionProject[]>([])
  const [selectedSession, setSelectedSession] = useState<SessionDetail | null>(
    null
  )
  const [selectedSessionPath, setSelectedSessionPath] = useState<string | null>(
    null
  )
  const [loading, setLoading] = useState(true)
  const [detailLoading, setDetailLoading] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const [viewMode, setViewMode] = useState<ViewMode>('list')
  const [expandedProjects, setExpandedProjects] = useState<Set<string>>(
    new Set()
  )
  const [followMode, setFollowMode] = useState(false)
  const [expandThinking, setExpandThinking] = useState(() => {
    const saved = localStorage.getItem('sessions-expand-thinking')
    return saved === 'true'
  })
  const [hideEmptySessions, setHideEmptySessions] = useState(() => {
    const saved = localStorage.getItem('sessions-hide-empty')
    return saved !== 'false' // 默认为 true
  })

  const [systemPrefersDark, setSystemPrefersDark] = useState(
    () => window.matchMedia('(prefers-color-scheme: dark)').matches
  )

  useEffect(() => {
    if (theme !== 'system') return
    const mediaQuery = window.matchMedia('(prefers-color-scheme: dark)')
    const handleChange = (e: MediaQueryListEvent) => {
      setSystemPrefersDark(e.matches)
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

  // Reset scroll to top only when switching to a different session
  const selectedSessionId = selectedSession?.id
  useEffect(() => {
    if (selectedSessionId && selectedSessionId !== prevSessionIdRef.current) {
      if (contentScrollRef.current) {
        const viewport = contentScrollRef.current.querySelector(
          '[data-slot="scroll-area-viewport"]'
        )
        if (viewport) {
          viewport.scrollTo(0, 0)
        }
      }
      // Reset message count when switching sessions
      prevMessageCountRef.current = 0
      prevSessionIdRef.current = selectedSessionId
    }
  }, [selectedSessionId])

  // Scroll to bottom when new messages arrive and followMode is enabled
  const messageCount = selectedSession?.messages.length ?? 0
  useEffect(() => {
    if (
      followMode &&
      messageCount > prevMessageCountRef.current &&
      contentScrollRef.current
    ) {
      // Use setTimeout to ensure DOM is fully rendered before scrolling
      const timeoutId = setTimeout(() => {
        const viewport = contentScrollRef.current?.querySelector(
          '[data-slot="scroll-area-viewport"]'
        )
        if (viewport) {
          viewport.scrollTo({ top: viewport.scrollHeight, behavior: 'smooth' })
        }
      }, 50)
      prevMessageCountRef.current = messageCount
      return () => clearTimeout(timeoutId)
    }
    prevMessageCountRef.current = messageCount
  }, [followMode, messageCount])

  const loadSessions = useCallback(async () => {
    setLoading(true)
    setError(null)
    try {
      const [sessionsResult, projectsResult] = await Promise.all([
        commands.listSessions(null),
        commands.listSessionProjects(),
      ])

      if (sessionsResult.status === 'ok') {
        setSessions(sessionsResult.data)
      } else {
        setError(sessionsResult.error)
      }

      if (projectsResult.status === 'ok') {
        setProjects(projectsResult.data)
      }
    } catch (err) {
      setError(String(err))
    } finally {
      setLoading(false)
    }
  }, [])

  const loadSessionDetail = useCallback(
    async (path: string, isRefresh = false) => {
      // Don't show loading when refreshing the same session to avoid unmounting ScrollArea
      if (!isRefresh) {
        setDetailLoading(true)
      }
      setSelectedSessionPath(path)
      try {
        const result = await commands.getSessionDetail(path)
        if (result.status === 'ok') {
          setSelectedSession(result.data)
        } else {
          setError(result.error)
        }
      } catch (err) {
        setError(String(err))
      } finally {
        if (!isRefresh) {
          setDetailLoading(false)
        }
      }
    },
    []
  )

  // Store selectedSessionPath in a ref for use in event listener
  const selectedSessionPathRef = useRef<string | null>(null)
  useEffect(() => {
    selectedSessionPathRef.current = selectedSessionPath
  }, [selectedSessionPath])

  useEffect(() => {
    loadSessions()
    commands.startSessionsWatcher().catch(err => {
      console.error('Failed to start sessions watcher:', err)
    })

    const unlisten = listen('sessions-changed', () => {
      loadSessions()
      // Also refresh current session detail if one is selected
      if (selectedSessionPathRef.current) {
        loadSessionDetail(selectedSessionPathRef.current, true)
      }
    })

    return () => {
      commands.stopSessionsWatcher().catch(err => {
        console.error('Failed to stop sessions watcher:', err)
      })
      unlisten.then(fn => fn())
    }
  }, [loadSessions, loadSessionDetail])

  const handleRefresh = () => {
    loadSessions()
  }

  const handleSessionSelect = (session: SessionSummary) => {
    loadSessionDetail(session.path)
  }

  const handleFollowToggle = () => {
    const newFollowMode = !followMode
    setFollowMode(newFollowMode)
    // Scroll to bottom when enabling follow mode
    if (newFollowMode && contentScrollRef.current) {
      const viewport = contentScrollRef.current.querySelector(
        '[data-slot="scroll-area-viewport"]'
      )
      if (viewport) {
        viewport.scrollTo({ top: viewport.scrollHeight, behavior: 'smooth' })
      }
    }
  }

  const handleExpandThinkingToggle = () => {
    const newExpandThinking = !expandThinking
    setExpandThinking(newExpandThinking)
    localStorage.setItem('sessions-expand-thinking', String(newExpandThinking))
  }

  const handleSessionContextMenu = async (
    e: React.MouseEvent,
    session: SessionSummary
  ) => {
    e.preventDefault()
    await showContextMenu([
      {
        id: 'delete',
        label: t('common.delete'),
        action: () => handleDeleteSession(session),
      },
    ])
  }

  const handleDeleteSession = async (session: SessionSummary) => {
    const result = await commands.deleteSession(session.path)
    if (result.status === 'ok') {
      // Clear selection if deleted session was selected
      if (selectedSession?.id === session.id) {
        setSelectedSession(null)
        setSelectedSessionPath(null)
      }
      loadSessions()
    } else {
      setError(result.error)
    }
  }

  const toggleProject = (projectName: string) => {
    setExpandedProjects(prev => {
      const next = new Set(prev)
      if (next.has(projectName)) {
        next.delete(projectName)
      } else {
        next.add(projectName)
      }
      return next
    })
  }

  const formatDate = (timestamp: number) => {
    const date = new Date(timestamp)
    return date.toLocaleDateString(undefined, {
      year: 'numeric',
      month: 'short',
      day: 'numeric',
      hour: '2-digit',
      minute: '2-digit',
    })
  }

  // Filter empty sessions (0 tokens and named "New Session")
  const filteredSessions = hideEmptySessions
    ? sessions.filter(session => {
        const stats = computeTokenStats(session.tokenUsage)
        const isNewSession = session.title === 'New Session'
        return !(!stats.hasUsage && isNewSession)
      })
    : sessions

  const groupedSessions = filteredSessions.reduce<
    Record<string, SessionSummary[]>
  >((acc, session) => {
    const projectKey = session.project
    const projectSessions = acc[projectKey] ?? []
    projectSessions.push(session)
    acc[projectKey] = projectSessions
    return acc
  }, {})

  const renderSessionItem = (session: SessionSummary, isSelected: boolean) => {
    const stats = computeTokenStats(session.tokenUsage)

    return (
      <button
        key={session.id}
        onClick={() => handleSessionSelect(session)}
        onContextMenu={e => handleSessionContextMenu(e, session)}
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
        <Tooltip>
          <TooltipTrigger asChild>
            <div className="flex flex-wrap items-center gap-1.5 text-xs text-muted-foreground mt-1.5">
              <Badge
                variant="outline"
                className="text-xs px-1.5 py-0 font-mono tabular-nums"
              >
                {formatCompactTokens(stats.totalTokens)}{' '}
                {t('droid.sessions.tokensUnit')}
              </Badge>
              {stats.cacheHitRate !== null && (
                <Badge
                  variant="outline"
                  className={cn(
                    'text-xs px-1.5 py-0 font-mono tabular-nums',
                    getCacheRateBadgeClass(stats.cacheHitRate)
                  )}
                >
                  {t('droid.sessions.cacheHitShort', {
                    rate: formatCacheRate(stats.cacheHitRate),
                  })}
                </Badge>
              )}
            </div>
          </TooltipTrigger>
          <TooltipContent side="right" className="text-xs space-y-0.5">
            <div className="font-mono tabular-nums">
              {t('droid.sessions.totalInput')}:{' '}
              {formatCompactTokens(stats.totalInputTokens)} (
              {t('droid.sessions.cacheRead')}{' '}
              {formatCompactTokens(stats.cacheReadTokens)},{' '}
              {t('droid.sessions.cacheWrite')}{' '}
              {formatCompactTokens(stats.cacheCreationTokens)},{' '}
              {t('droid.sessions.uncachedInput')}{' '}
              {formatCompactTokens(stats.inputTokens)})
            </div>
            <div className="font-mono tabular-nums">
              {t('droid.sessions.outputTokens')}:{' '}
              {formatCompactTokens(stats.outputTokens)}
              {stats.thinkingTokens > 0 &&
                ` · ${t('droid.sessions.thinkingTokens')}: ${formatCompactTokens(stats.thinkingTokens)}`}
            </div>
          </TooltipContent>
        </Tooltip>
      </button>
    )
  }

  const renderListView = () => (
    <div className="p-2 space-y-1">
      {filteredSessions.map(session =>
        renderSessionItem(session, selectedSession?.id === session.id)
      )}
    </div>
  )

  const renderGroupedView = () => {
    // Filter out projects with no sessions when hideEmptySessions is enabled
    const filteredProjects = hideEmptySessions
      ? projects.filter(
          project => (groupedSessions[project.name]?.length ?? 0) > 0
        )
      : projects

    return (
      <div className="p-2 space-y-1">
        {filteredProjects.map(project => {
          const projectSessions = groupedSessions[project.name] || []
          const isExpanded = expandedProjects.has(project.name)

          return (
            <div key={project.name}>
              <button
                onClick={() => toggleProject(project.name)}
                className="w-full flex items-center gap-2 p-2 rounded-md hover:bg-accent transition-colors text-sm"
              >
                {isExpanded ? (
                  <ChevronDown className="h-4 w-4" />
                ) : (
                  <ChevronRight className="h-4 w-4" />
                )}
                <span className="truncate flex-1 text-start font-medium">
                  {project.name}
                </span>
                <Badge variant="secondary" className="text-xs">
                  {projectSessions.length}
                </Badge>
              </button>
              {isExpanded && (
                <div className="ml-4 space-y-1">
                  {projectSessions.map(session =>
                    renderSessionItem(
                      session,
                      selectedSession?.id === session.id
                    )
                  )}
                </div>
              )}
            </div>
          )
        })}
      </div>
    )
  }

  return (
    <div className="flex flex-col h-full">
      <div className="flex items-center justify-between p-4 border-b">
        <h1 className="text-xl font-semibold">{t('droid.sessions.title')}</h1>
        <div className="flex items-center gap-2">
          <Tooltip>
            <TooltipTrigger asChild>
              <Button
                variant={hideEmptySessions ? 'secondary' : 'outline'}
                size="icon"
                className="h-8 w-8"
                onClick={() => {
                  const newValue = !hideEmptySessions
                  setHideEmptySessions(newValue)
                  localStorage.setItem('sessions-hide-empty', String(newValue))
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
                ? t('droid.sessions.hideEmptySessionsOn')
                : t('droid.sessions.hideEmptySessionsOff')}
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
                ? t('droid.sessions.listView')
                : t('droid.sessions.groupedView')}
            </TooltipContent>
          </Tooltip>
          <Tooltip>
            <TooltipTrigger asChild>
              <Button
                variant={expandThinking ? 'secondary' : 'outline'}
                size="icon"
                className="h-8 w-8"
                onClick={handleExpandThinkingToggle}
              >
                <Brain className="h-4 w-4" />
              </Button>
            </TooltipTrigger>
            <TooltipContent>
              {expandThinking
                ? t('droid.sessions.expandThinkingOn')
                : t('droid.sessions.expandThinkingOff')}
            </TooltipContent>
          </Tooltip>
          <Button
            variant="outline"
            size="sm"
            onClick={handleRefresh}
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
        {/* Sessions List */}
        <ResizablePanel defaultSize={25} minSize={15}>
          <div className="flex flex-col h-full">
            <ScrollArea className="flex-1">
              {loading && sessions.length === 0 ? (
                <div className="flex items-center justify-center p-4 text-muted-foreground">
                  {t('common.loading')}
                </div>
              ) : error ? (
                <div className="p-4 text-destructive text-sm">{error}</div>
              ) : sessions.length === 0 ? (
                <div className="flex flex-col items-center justify-center p-4 text-muted-foreground text-sm">
                  <MessageSquare className="h-8 w-8 mb-2 opacity-50" />
                  <p>{t('droid.sessions.noSessions')}</p>
                </div>
              ) : viewMode === 'list' ? (
                renderListView()
              ) : (
                renderGroupedView()
              )}
            </ScrollArea>
          </div>
        </ResizablePanel>

        <ResizableHandle />

        {/* Session Detail */}
        <ResizablePanel defaultSize={75} minSize={30}>
          <div className="flex flex-col h-full min-w-0">
            {detailLoading ? (
              <div className="flex items-center justify-center h-full text-muted-foreground">
                {t('common.loading')}
              </div>
            ) : selectedSession ? (
              <>
                <div className="p-4 border-b">
                  <div className="flex items-start justify-between gap-4">
                    <div className="min-w-0 flex-1">
                      <h2 className="font-medium truncate">
                        {selectedSession.title}
                      </h2>
                      <div className="flex flex-wrap items-center gap-x-4 gap-y-1 text-xs text-muted-foreground mt-1">
                        <span>{formatDate(selectedSession.modifiedAt)}</span>
                        <span>{selectedSession.model}</span>
                      </div>
                      {selectedSession.cwd && (
                        <div className="text-xs text-muted-foreground mt-1 truncate">
                          {selectedSession.cwd}
                        </div>
                      )}
                    </div>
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
                          ? t('droid.sessions.followModeOn')
                          : t('droid.sessions.followModeOff')}
                      </TooltipContent>
                    </Tooltip>
                  </div>
                  <SessionTokenStats
                    tokenUsage={selectedSession.tokenUsage}
                    inclusiveTokenUsage={selectedSession.inclusiveTokenUsage}
                  />
                </div>
                <ScrollArea ref={contentScrollRef} className="flex-1 min-w-0">
                  <div className="p-4 space-y-4">
                    {selectedSession.messages.map(message => (
                      <div
                        key={message.id}
                        className={cn(
                          'flex gap-3',
                          message.role === 'user'
                            ? 'justify-end'
                            : 'justify-start'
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
                              : 'bg-muted'
                          )}
                        >
                          {message.content.map((block, idx) => (
                            <div key={idx} className="select-text">
                              {block.type === 'thinking' && block.thinking ? (
                                <details
                                  open={expandThinking}
                                  className="text-xs opacity-70 mb-2"
                                >
                                  <summary className="cursor-pointer">
                                    {t('droid.sessions.thinking')}
                                  </summary>
                                  <div className="mt-1 pl-2 border-l-2 border-muted-foreground/30">
                                    {block.thinking}
                                  </div>
                                </details>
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
                <p>{t('droid.sessions.selectSessionHint')}</p>
              </div>
            )}
          </div>
        </ResizablePanel>
      </ResizablePanelGroup>
    </div>
  )
}
