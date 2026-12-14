import { useEffect, useRef, useState } from 'react'

export const DEFAULT_SESSION_PAGE_SIZE = 30

export interface SessionListPage<T> {
  items: T[]
  total: number
  nextOffset: number
  hasMore: boolean
}

type CommandResult<T> =
  | { status: 'ok'; data: T }
  | { status: 'error'; error: string }

interface UsePaginatedSessionsOptions<T> {
  pageSize?: number
  fetchPage: (
    offset: number,
    limit: number
  ) => Promise<CommandResult<SessionListPage<T>>>
  getKey: (item: T) => string
  onSilentRefresh?: (items: T[]) => void
  onError?: (error: string) => void
}

function mergeUnique<T>(
  existing: T[],
  incoming: T[],
  getKey: (item: T) => string
): T[] {
  const seen = new Set(existing.map(getKey))
  const merged = [...existing]
  for (const item of incoming) {
    const key = getKey(item)
    if (!seen.has(key)) {
      seen.add(key)
      merged.push(item)
    }
  }
  return merged
}

/**
 * Progressive paginated session list loader backed by backend `list_*_sessions_page`
 * commands. Renders the newest batch immediately without waiting for a full
 * directory scan, and loads subsequent pages on demand via IntersectionObserver.
 */
export function usePaginatedSessions<T>({
  pageSize = DEFAULT_SESSION_PAGE_SIZE,
  fetchPage,
  getKey,
  onSilentRefresh,
  onError,
}: UsePaginatedSessionsOptions<T>) {
  const [sessions, setSessions] = useState<T[]>([])
  const [total, setTotal] = useState(0)
  const [hasMore, setHasMore] = useState(false)
  const [loading, setLoading] = useState(true)
  const [loadingMore, setLoadingMore] = useState(false)
  const [sentinel, setSentinel] = useState<HTMLDivElement | null>(null)

  const nextOffsetRef = useRef(0)
  const hasMoreRef = useRef(false)
  const loadingMoreRef = useRef(false)
  const seqRef = useRef(0)
  const fetchPageRef = useRef(fetchPage)
  const getKeyRef = useRef(getKey)
  const onSilentRefreshRef = useRef(onSilentRefresh)
  const onErrorRef = useRef(onError)

  const loadInitial = async (silent = false): Promise<void> => {
    const seq = ++seqRef.current
    if (!silent) {
      setLoading(true)
    }
    const targetLimit = silent
      ? Math.max(nextOffsetRef.current, pageSize)
      : pageSize
    try {
      const result = await fetchPageRef.current(0, targetLimit)
      if (seq !== seqRef.current) return
      if (result.status === 'ok') {
        const page = result.data
        setSessions(page.items)
        setTotal(page.total)
        setHasMore(page.hasMore)
        hasMoreRef.current = page.hasMore
        nextOffsetRef.current = page.nextOffset
        if (silent) {
          onSilentRefreshRef.current?.(page.items)
        }
      } else {
        onErrorRef.current?.(result.error)
      }
    } catch (err) {
      if (seq !== seqRef.current) return
      onErrorRef.current?.(String(err))
    } finally {
      if (seq === seqRef.current && !silent) {
        setLoading(false)
      }
    }
  }

  const loadMore = async (): Promise<void> => {
    if (!hasMoreRef.current || loadingMoreRef.current) return
    const seq = seqRef.current
    loadingMoreRef.current = true
    setLoadingMore(true)
    try {
      const result = await fetchPageRef.current(nextOffsetRef.current, pageSize)
      if (seq !== seqRef.current) return
      if (result.status === 'ok') {
        const page = result.data
        setSessions(prev => mergeUnique(prev, page.items, getKeyRef.current))
        setTotal(page.total)
        setHasMore(page.hasMore)
        hasMoreRef.current = page.hasMore
        nextOffsetRef.current = page.nextOffset
      } else {
        onErrorRef.current?.(result.error)
      }
    } catch (err) {
      if (seq !== seqRef.current) return
      onErrorRef.current?.(String(err))
    } finally {
      loadingMoreRef.current = false
      setLoadingMore(false)
    }
  }

  const loadAllRemaining = async (): Promise<void> => {
    if (!hasMoreRef.current || loadingMoreRef.current) return
    const seq = seqRef.current
    loadingMoreRef.current = true
    setLoadingMore(true)
    try {
      const remaining = Math.max(total - nextOffsetRef.current, pageSize)
      const result = await fetchPageRef.current(
        nextOffsetRef.current,
        remaining
      )
      if (seq !== seqRef.current) return
      if (result.status === 'ok') {
        const page = result.data
        setSessions(prev => mergeUnique(prev, page.items, getKeyRef.current))
        setTotal(page.total)
        setHasMore(page.hasMore)
        hasMoreRef.current = page.hasMore
        nextOffsetRef.current = page.nextOffset
      } else {
        onErrorRef.current?.(result.error)
      }
    } catch (err) {
      if (seq !== seqRef.current) return
      onErrorRef.current?.(String(err))
    } finally {
      loadingMoreRef.current = false
      setLoadingMore(false)
    }
  }

  const loadMoreRef = useRef(loadMore)

  useEffect(() => {
    fetchPageRef.current = fetchPage
    getKeyRef.current = getKey
    onSilentRefreshRef.current = onSilentRefresh
    onErrorRef.current = onError
    loadMoreRef.current = loadMore
  })

  useEffect(() => {
    if (!sentinel || !hasMore) return
    const observer = new IntersectionObserver(
      entries => {
        if (entries[0]?.isIntersecting) {
          void loadMoreRef.current()
        }
      },
      { rootMargin: '200px' }
    )
    observer.observe(sentinel)
    return () => observer.disconnect()
  }, [sentinel, hasMore])

  return {
    sessions,
    total,
    hasMore,
    loading,
    loadingMore,
    setSentinel,
    loadInitial,
    loadMore,
    loadAllRemaining,
  }
}
