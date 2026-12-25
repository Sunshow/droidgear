import { useEffect, useRef, useState } from 'react'
import { useTranslation } from 'react-i18next'
import type { BundledTheme } from 'shiki'
import {
  Clock,
  MessageSquare,
  RefreshCw,
  User,
  Bot,
  Wrench,
} from 'lucide-react'
import { Streamdown } from 'streamdown'
import { listen } from '@tauri-apps/api/event'
import { Button } from '@/components/ui/button'
import { ScrollArea } from '@/components/ui/scroll-area'
import {
  ResizablePanelGroup,
  ResizablePanel,
  ResizableHandle,
} from '@/components/ui/resizable'
import { cn } from '@/lib/utils'
import {
  commands,
  type MinimaxSessionDetail,
  type MinimaxSessionSummary,
} from '@/lib/bindings'
import { useTheme } from '@/hooks/use-theme'
import { showContextMenu } from '@/lib/context-menu'
import { useMinimaxStore } from '@/store/minimax-store'
import {
  SessionTokenBadges,
  SessionTokenStats,
} from '@/components/sessions/SessionTokenStats'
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
  normalizeMinimaxSessionDetail,
  normalizeMinimaxSummariesForBatch,
} from '@/lib/session-export'

export function MinimaxSessionsPage() {
  const { t } = useTranslation()
  const { theme } = useTheme()
  const sessionDetail = useMinimaxStore(state => state.sessionDetail)
  const [selectedSummary, setSelectedSummary] =
    useState<MinimaxSessionSummary | null>(null)
  const [error, setError] = useState<string | null>(null)
  const [visibleMessageCount, setVisibleMessageCount] = useState(
    DEFAULT_MESSAGE_WINDOW_SIZE
  )
  const detailCache = useSessionDetailCache<MinimaxSessionDetail>()
  const sessionExport = useSessionExport()
  const [systemPrefersDark, setSystemPrefersDark] = useState(
    () => window.matchMedia('(prefers-color-scheme: dark)').matches
  )

  const selectedSummaryRef = useRef<MinimaxSessionSummary | null>(null)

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

  const loadDetail = async (
    summary: MinimaxSessionSummary,
    bypassCache = false
  ) => {
    const key = `${summary.path}:${summary.modifiedAt}`
    await detailCache.load({
      key,
      bypassCache,
      fetcher: () => commands.getMinimaxSessionDetail(summary.path),
      onCacheMiss: bypassCache
        ? undefined
        : () => useMinimaxStore.setState({ sessionDetail: null }),
      onSuccess: detail => {
        useMinimaxStore.setState({ sessionDetail: detail, error: null })
      },
      onError: err => {
        setError(err)
        useMinimaxStore.setState({ error: err })
      },
    })
  }

  const paginated = usePaginatedSessions<MinimaxSessionSummary>({
    fetchPage: (offset, limit) =>
      commands.listMinimaxSessionsPage(offset, limit),
    getKey: item => `${item.id}:${item.path}`,
    onSilentRefresh: latest => {
      const current = selectedSummaryRef.current
      if (current) {
        const updated = latest.find(s => s.path === current.path)
        if (updated && updated.modifiedAt !== current.modifiedAt) {
          setSelectedSummary(updated)
          void loadDetail(updated, true)
        }
      }
    },
    onError: err => {
      setError(err)
      useMinimaxStore.setState({ error: err })
    },
  })
  const { sessions, loading, hasMore, setSentinel } = paginated

  const refresh = async (silent = false) => {
    setError(null)
    await paginated.loadInitial(silent)
  }

  const refreshRef = useRef(refresh)

  useEffect(() => {
    selectedSummaryRef.current = selectedSummary
    refreshRef.current = refresh
  })

  useEffect(() => {
    void refreshRef.current(false)
    commands.startMinimaxSessionsWatcher().catch(err => {
      console.error('Failed to start MiniMax sessions watcher:', err)
    })

    let active = true
    let unlistenFn: (() => void) | undefined
    void listen('minimax-sessions-changed', () => {
      void refreshRef.current(true)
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
      commands.stopMinimaxSessionsWatcher().catch(err => {
        console.error('Failed to stop MiniMax sessions watcher:', err)
      })
    }
  }, [])

  const handleSelect = (session: MinimaxSessionSummary) => {
    setSelectedSummary(session)
    setVisibleMessageCount(DEFAULT_MESSAGE_WINDOW_SIZE)
    void loadDetail(session)
  }

  const handleExportSessionSummary = (session: MinimaxSessionSummary) => {
    if (sessionDetail && sessionDetail.summary.path === session.path) {
      sessionExport.openWithSession(
        normalizeMinimaxSessionDetail(sessionDetail)
      )
      return
    }
    sessionExport.openWithLoader(async () => {
      const result = await commands.getMinimaxSessionDetail(session.path)
      if (result.status === 'error') {
        throw new Error(result.error)
      }
      return normalizeMinimaxSessionDetail(result.data)
    })
  }

  const handleSessionContextMenu = async (
    event: React.MouseEvent,
    session: MinimaxSessionSummary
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

  const formatDate = (timestamp: number) =>
    new Date(timestamp).toLocaleDateString(undefined, {
      year: 'numeric',
      month: 'short',
      day: 'numeric',
      hour: '2-digit',
      minute: '2-digit',
    })

  const summary = sessionDetail?.summary
  const allMessages = sessionDetail?.messages ?? []
  const hiddenEarlierCount = Math.max(
    0,
    allMessages.length - visibleMessageCount
  )
  const visibleMessages =
    hiddenEarlierCount > 0 ? allMessages.slice(hiddenEarlierCount) : allMessages
  const renderBlocks = (
    message: NonNullable<typeof sessionDetail>['messages'][number]
  ) => (
    <>
      {message.content.map((block, index) => {
        if (block.type === 'thinking' && block.thinking) {
          return (
            <details key={index} className="text-xs opacity-70 mb-2">
              <summary className="cursor-pointer">
                {t('minimax.sessions.thinking')}
              </summary>
              <div className="mt-1 pl-2 border-l-2 border-muted-foreground/30">
                {block.thinking}
              </div>
            </details>
          )
        }
        if (block.type === 'toolCall') {
          return (
            <div
              key={index}
              className="flex items-center gap-2 text-xs text-muted-foreground my-1 select-text"
            >
              <Wrench className="h-3 w-3 shrink-0" />
              <span className="font-mono truncate">
                {block.toolName ?? t('minimax.sessions.toolCall')}
              </span>
              {block.argumentsPreview && (
                <span className="font-mono truncate opacity-70">
                  {block.argumentsPreview}
                  {block.truncated && (
                    <span className="ml-1 text-[10px] uppercase">
                      {t('minimax.sessions.truncated')}
                    </span>
                  )}
                </span>
              )}
            </div>
          )
        }
        if (!block.text) return null
        const blockText = block.text
        if (message.role === 'toolResult') {
          return (
            <LazyDetails
              key={index}
              className="text-xs mt-1"
              summaryClassName="cursor-pointer text-muted-foreground"
              summary={t('minimax.sessions.toolResult')}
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
  return (
    <div className="flex flex-col h-full">
      <div className="flex items-center justify-between p-4 border-b">
        <h1 className="text-xl font-semibold">{t('minimax.sessions.title')}</h1>
        <div className="flex items-center gap-2">
          <BatchSessionExportButton
            onClick={sessionExport.openBatch}
            disabled={sessions.length === 0}
          />
          <Button
            variant="outline"
            size="sm"
            onClick={() => void refresh(false)}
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
                <p>{t('minimax.sessions.noSessions')}</p>
              </div>
            ) : (
              <div className="p-2 space-y-1">
                {sessions.map(session => (
                  <button
                    key={session.id}
                    onClick={() => handleSelect(session)}
                    onContextMenu={event =>
                      handleSessionContextMenu(event, session)
                    }
                    className={cn(
                      'w-full text-start p-2 rounded-md hover:bg-accent transition-colors',
                      (selectedSummary?.id ?? summary?.id) === session.id &&
                        'bg-accent'
                    )}
                  >
                    <div className="font-medium text-sm truncate">
                      {session.title}
                    </div>
                    <div className="flex items-center gap-2 text-xs text-muted-foreground mt-1">
                      <Clock className="h-3 w-3 shrink-0" />
                      <span className="truncate">
                        {formatDate(session.modifiedAt)}
                      </span>
                    </div>
                    <SessionTokenBadges
                      tokenUsage={session.tokenUsage}
                      className="mt-1.5"
                    />
                  </button>
                ))}
                {hasMore && <div ref={setSentinel} className="h-px" />}
              </div>
            )}
          </ScrollArea>
        </ResizablePanel>

        <ResizableHandle />

        <ResizablePanel defaultSize={75} minSize={30}>
          <div className="flex flex-col h-full min-w-0">
            {detailCache.loading && !sessionDetail ? (
              <div className="flex items-center justify-center h-full text-muted-foreground">
                {t('common.loading')}
              </div>
            ) : summary && sessionDetail ? (
              <>
                <div className="p-4 border-b">
                  <div className="flex items-start justify-between gap-4">
                    <div className="min-w-0 flex-1">
                      <h2 className="font-medium truncate">{summary.title}</h2>
                      <div className="flex flex-wrap items-center gap-x-4 gap-y-1 text-xs text-muted-foreground mt-1">
                        <span>{formatDate(summary.modifiedAt)}</span>
                        <span>{summary.model}</span>
                        <span>
                          {t('minimax.sessions.messageCount', {
                            count: summary.messageCount,
                          })}
                        </span>
                      </div>
                    </div>
                    <SingleSessionExportButton
                      onClick={() =>
                        sessionExport.openWithSession(
                          normalizeMinimaxSessionDetail(sessionDetail)
                        )
                      }
                    />
                  </div>
                  <SessionTokenStats tokenUsage={summary.tokenUsage} />
                </div>
                <ScrollArea className="flex-1 min-w-0">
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
                            : 'justify-start'
                        )}
                      >
                        {message.role === 'assistant' && (
                          <div className="shrink-0 w-8 h-8 rounded-full bg-primary/10 flex items-center justify-center">
                            <Bot className="h-4 w-4 text-primary" />
                          </div>
                        )}
                        {message.role === 'toolResult' ? (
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
                <p>{t('minimax.sessions.selectSessionHint')}</p>
              </div>
            )}
          </div>
        </ResizablePanel>
      </ResizablePanelGroup>
      <SessionExportDialogs
        tool="minimax"
        controller={sessionExport}
        batchItems={normalizeMinimaxSummariesForBatch(sessions)}
        hasMoreSessions={hasMore}
        onEnsureAllLoaded={paginated.loadAllRemaining}
      />
    </div>
  )
}
