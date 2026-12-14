import { act, renderHook } from '@testing-library/react'
import { afterEach, describe, expect, it, vi } from 'vitest'
import { stubIntersectionObserver } from '@/test/intersection-observer'
import { usePaginatedSessions } from './use-paginated-sessions'

interface Item {
  id: string
  title: string
}

describe('usePaginatedSessions', () => {
  afterEach(() => {
    vi.unstubAllGlobals()
  })

  it('loads the first page immediately and fetches subsequent pages on demand', async () => {
    const allItems: Item[] = Array.from({ length: 5 }, (_, i) => ({
      id: `s-${i}`,
      title: `Session ${i}`,
    }))
    const fetchPage = vi.fn(async (offset: number, limit: number) => {
      const slice = allItems.slice(offset, offset + limit)
      const nextOffset = Math.min(offset + limit, allItems.length)
      return {
        status: 'ok' as const,
        data: {
          items: slice,
          total: allItems.length,
          nextOffset,
          hasMore: nextOffset < allItems.length,
        },
      }
    })

    const { result } = renderHook(() =>
      usePaginatedSessions({
        pageSize: 2,
        fetchPage,
        getKey: item => item.id,
      })
    )

    await act(async () => {
      await result.current.loadInitial(false)
    })
    expect(fetchPage).toHaveBeenCalledWith(0, 2)
    expect(result.current.sessions.map(s => s.id)).toEqual(['s-0', 's-1'])
    expect(result.current.total).toBe(5)
    expect(result.current.hasMore).toBe(true)

    await act(async () => {
      await result.current.loadMore()
    })
    expect(fetchPage).toHaveBeenCalledWith(2, 2)
    expect(result.current.sessions.map(s => s.id)).toEqual([
      's-0',
      's-1',
      's-2',
      's-3',
    ])
    expect(result.current.hasMore).toBe(true)

    await act(async () => {
      await result.current.loadMore()
    })
    expect(fetchPage).toHaveBeenCalledWith(4, 2)
    expect(result.current.sessions.map(s => s.id)).toEqual([
      's-0',
      's-1',
      's-2',
      's-3',
      's-4',
    ])
    expect(result.current.hasMore).toBe(false)
  })

  it('preserves the loaded window size on silent refresh and notifies callback', async () => {
    const allItems: Item[] = Array.from({ length: 6 }, (_, i) => ({
      id: `s-${i}`,
      title: `Session ${i}`,
    }))
    const fetchPage = vi.fn(async (offset: number, limit: number) => {
      const slice = allItems.slice(offset, offset + limit)
      const nextOffset = Math.min(offset + limit, allItems.length)
      return {
        status: 'ok' as const,
        data: {
          items: slice,
          total: allItems.length,
          nextOffset,
          hasMore: nextOffset < allItems.length,
        },
      }
    })
    const onSilentRefresh = vi.fn()

    const { result } = renderHook(() =>
      usePaginatedSessions({
        pageSize: 2,
        fetchPage,
        getKey: item => item.id,
        onSilentRefresh,
      })
    )

    await act(async () => {
      await result.current.loadInitial(false)
      await result.current.loadMore()
    })
    expect(result.current.sessions).toHaveLength(4)

    await act(async () => {
      await result.current.loadInitial(true)
    })
    expect(fetchPage).toHaveBeenLastCalledWith(0, 4)
    expect(onSilentRefresh).toHaveBeenCalledTimes(1)
  })

  it('triggers loadMore automatically when the sentinel intersects', async () => {
    const triggerSentinel = stubIntersectionObserver()
    const fetchPage = vi.fn(async (offset: number, limit: number) => ({
      status: 'ok' as const,
      data: {
        items: [{ id: `s-${offset}`, title: `Session ${offset}` }],
        total: 2,
        nextOffset: Math.min(offset + limit, 2),
        hasMore: offset + limit < 2,
      },
    }))

    const { result } = renderHook(() =>
      usePaginatedSessions({
        pageSize: 1,
        fetchPage,
        getKey: item => item.id,
      })
    )

    await act(async () => {
      await result.current.loadInitial(false)
      result.current.setSentinel(document.createElement('div'))
    })

    await act(async () => {
      triggerSentinel()
    })

    expect(fetchPage).toHaveBeenCalledWith(1, 1)
    expect(result.current.sessions.map(s => s.id)).toEqual(['s-0', 's-1'])
  })
})
