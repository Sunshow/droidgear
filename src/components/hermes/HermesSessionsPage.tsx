import { useState, useEffect, useCallback, useRef } from 'react'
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
import {
  SessionTokenBadges,
  SessionTokenStats,
} from '@/components/sessions/SessionTokenStats'
import { SessionUsageBreakdown } from '@/components/sessions/SessionUsageBreakdown'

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
  const [sessions, setSessions] = useState<HermesSessionSummary[]>([])
  const [selectedSession, setSelectedSession] =
    useState<HermesSessionDetail | null>(null)
  const [selectedSessionId, setSelectedSessionId] = useState<string | null>(
    null
  )
  const [loading, setLoading] = useState(true)
  const [detailLoading, setDetailLoading] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const [followMode, setFollowMode] = useState(false)
  const [expandThinking, setExpandThinking] = useState(() => {
    return localStorage.getItem('hermes-sessions-expand-thinking') === 'true'
  })
  const [visibleSessionCount, setVisibleSessionCount] =
    useState(LIST_BATCH_SIZE)
  const [listSentinel, setListSentinel] = useState<HTMLDivElement | null>(null)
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
  const selectedSessionIdRef = useRef<string | null>(null)

  useEffect(() => {
    selectedSessionIdRef.current = selectedSessionId
  }, [selectedSessionId])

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

  const loadSessions = useCallback(async () => {
    setLoading(true)
    setError(null)
    try {
      const result = await commands.listHermesSessions()
      if (result.status === 'ok') {
        setSessions(result.data)
      } else {
        setError(result.error)
      }
    } catch (err) {
      setError(String(err))
    } finally {
      setLoading(false)
    }
  }, [])

  const loadSessionDetail = useCallback(
    async (id: string, isRefresh = false) => {
      if (!isRefresh) setDetailLoading(true)
      setSelectedSessionId(id)
      try {
        const result = await commands.getHermesSessionDetail(id)
        if (result.status === 'ok') {
          setSelectedSession(result.data)
        } else {
          setError(result.error)
        }
      } catch (err) {
        setError(String(err))
      } finally {
        if (!isRefresh) setDetailLoading(false)
      }
    },
    []
  )

  // Load the next batch when the sentinel scrolls into view
  useEffect(() => {
    if (!listSentinel) return
    const observer = new IntersectionObserver(
      entries => {
        if (entries[0]?.isIntersecting) {
          setVisibleSessionCount(prev => prev + LIST_BATCH_SIZE)
        }
      },
      { rootMargin: '200px' }
    )
    observer.observe(listSentinel)
    return () => observer.disconnect()
  }, [listSentinel])

  useEffect(() => {
    loadSessions()
    commands.startHermesSessionsWatcher().catch(err => {
      console.error('Failed to start Hermes sessions watcher:', err)
    })

    const unlisten = listen('hermes-sessions-changed', () => {
      loadSessions()
      if (selectedSessionIdRef.current) {
        loadSessionDetail(selectedSessionIdRef.current, true)
      }
    })

    return () => {
      commands.stopHermesSessionsWatcher().catch(err => {
        console.error('Failed to stop Hermes sessions watcher:', err)
      })
      unlisten.then(unlistenFn => unlistenFn())
    }
  }, [loadSessions, loadSessionDetail])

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

  const visibleSessions = sessions.slice(0, visibleSessionCount)
  const hasMoreSessions = sessions.length > visibleSessionCount

  const renderSessionItem = (
    session: HermesSessionSummary,
    isSelected: boolean
  ) => (
    <button
      key={session.id}
      onClick={() => loadSessionDetail(session.id)}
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
        // Tool results stay collapsed so long outputs don't dominate the view.
        if (message.role === 'tool') {
          return (
            <details key={index} className="text-xs mt-1">
              <summary className="cursor-pointer text-muted-foreground">
                {message.toolName
                  ? `${t('hermes.sessions.toolResult')} · ${message.toolName}`
                  : t('hermes.sessions.toolResult')}
              </summary>
              <div className="mt-1 select-text">
                <Streamdown shikiTheme={shikiTheme}>{block.text}</Streamdown>
              </div>
            </details>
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
          <Button
            variant="outline"
            size="sm"
            onClick={loadSessions}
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
                  renderSessionItem(
                    session,
                    selectedSession?.summary.id === session.id
                  )
                )}
                {hasMoreSessions && (
                  <div ref={setListSentinel} className="h-px" />
                )}
              </div>
            )}
          </ScrollArea>
        </ResizablePanel>

        <ResizableHandle />

        <ResizablePanel defaultSize={75} minSize={30}>
          <div className="flex flex-col h-full min-w-0">
            {detailLoading ? (
              <div className="flex items-center justify-center h-full text-muted-foreground">
                {t('common.loading')}
              </div>
            ) : summary ? (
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
                  <SessionTokenStats tokenUsage={summary.tokenUsage} />
                  <SessionUsageBreakdown
                    rows={selectedSession.usageBreakdown}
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
    </div>
  )
}
