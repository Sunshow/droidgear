import { useRef, useState, useTransition } from 'react'

export const DEFAULT_DETAIL_CACHE_CAPACITY = 40
export const DEFAULT_MESSAGE_WINDOW_SIZE = 40

type CommandResult<T> =
  | { status: 'ok'; data: T }
  | { status: 'error'; error: string }

/**
 * Bounded LRU cache for parsed session details paired with request-sequence
 * cancellation and React 19 `useTransition` commits so rapid switching between
 * sessions stays instant and never applies stale out-of-order responses.
 */
export function useSessionDetailCache<T>(
  capacity = DEFAULT_DETAIL_CACHE_CAPACITY
) {
  const cacheRef = useRef<Map<string, T>>(new Map())
  const requestSeqRef = useRef(0)
  const [, startTransition] = useTransition()
  const [loading, setLoading] = useState(false)

  const touch = (key: string, value: T): void => {
    const cache = cacheRef.current
    if (cache.has(key)) {
      cache.delete(key)
    } else if (cache.size >= capacity) {
      const oldest = cache.keys().next().value
      if (oldest !== undefined) cache.delete(oldest)
    }
    cache.set(key, value)
  }

  const get = (key: string): T | undefined => {
    const value = cacheRef.current.get(key)
    if (value !== undefined) {
      touch(key, value)
    }
    return value
  }

  const has = (key: string): boolean => cacheRef.current.has(key)

  const invalidatePrefix = (prefix: string): void => {
    for (const key of Array.from(cacheRef.current.keys())) {
      if (key.startsWith(prefix)) {
        cacheRef.current.delete(key)
      }
    }
  }

  const clear = (): void => {
    cacheRef.current.clear()
  }

  const cancelPending = (): void => {
    requestSeqRef.current += 1
    setLoading(false)
  }

  const load = async (options: {
    key: string
    fetcher: () => Promise<CommandResult<T>>
    onSuccess: (detail: T) => void
    onError?: (error: string) => void
    bypassCache?: boolean
    /** Invoked synchronously before an uncached fetch starts (e.g. to clear stale messages). */
    onCacheMiss?: () => void
  }): Promise<void> => {
    const { key, fetcher, onSuccess, onError, bypassCache, onCacheMiss } =
      options

    if (!bypassCache) {
      const cached = get(key)
      if (cached !== undefined) {
        // Bump sequence so any slower in-flight fetch from an earlier click is ignored.
        requestSeqRef.current += 1
        setLoading(false)
        startTransition(() => {
          onSuccess(cached)
        })
        return
      }
    }

    onCacheMiss?.()
    const seq = ++requestSeqRef.current
    setLoading(true)
    try {
      const result = await fetcher()
      if (seq !== requestSeqRef.current) return
      if (result.status === 'ok') {
        touch(key, result.data)
        startTransition(() => {
          onSuccess(result.data)
        })
      } else {
        onError?.(result.error)
      }
    } catch (err) {
      if (seq !== requestSeqRef.current) return
      onError?.(String(err))
    } finally {
      if (seq === requestSeqRef.current) {
        setLoading(false)
      }
    }
  }

  return {
    loading,
    load,
    get,
    has,
    set: touch,
    invalidatePrefix,
    clear,
    cancelPending,
  }
}
