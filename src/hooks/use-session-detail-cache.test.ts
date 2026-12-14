import { act, renderHook } from '@testing-library/react'
import { describe, expect, it, vi } from 'vitest'
import { useSessionDetailCache } from './use-session-detail-cache'

describe('useSessionDetailCache', () => {
  it('caches fetched session details and serves subsequent hits without re-fetching', async () => {
    const { result } = renderHook(() =>
      useSessionDetailCache<{ id: string }>(2)
    )
    const fetcher = vi.fn(async () => ({
      status: 'ok' as const,
      data: { id: 'a' },
    }))
    const onSuccess = vi.fn()

    await act(async () => {
      await result.current.load({
        key: 'a:100',
        fetcher,
        onSuccess,
      })
    })
    expect(fetcher).toHaveBeenCalledTimes(1)
    expect(onSuccess).toHaveBeenCalledWith({ id: 'a' })

    await act(async () => {
      await result.current.load({
        key: 'a:100',
        fetcher,
        onSuccess,
      })
    })
    expect(fetcher).toHaveBeenCalledTimes(1)
    expect(onSuccess).toHaveBeenCalledTimes(2)
  })

  it('evicts the least-recently-used entry when capacity is exceeded', async () => {
    const { result } = renderHook(() => useSessionDetailCache<string>(2))
    act(() => {
      result.current.set('k1', 'v1')
      result.current.set('k2', 'v2')
      // Refresh k1 so k2 becomes oldest.
      expect(result.current.get('k1')).toBe('v1')
      result.current.set('k3', 'v3')
    })

    expect(result.current.has('k1')).toBe(true)
    expect(result.current.has('k2')).toBe(false)
    expect(result.current.has('k3')).toBe(true)
  })

  it('drops stale out-of-order responses when a newer request supersedes them', async () => {
    const { result } = renderHook(() => useSessionDetailCache<string>(4))

    let resolveFirst!: (val: { status: 'ok'; data: string }) => void
    const firstPromise = new Promise<{ status: 'ok'; data: string }>(
      resolve => {
        resolveFirst = resolve
      }
    )
    const onSuccess = vi.fn()

    let firstCall!: Promise<void>
    act(() => {
      firstCall = result.current.load({
        key: 'slow:1',
        fetcher: () => firstPromise,
        onSuccess,
      })
    })

    await act(async () => {
      await result.current.load({
        key: 'fast:1',
        fetcher: async () => ({ status: 'ok', data: 'fast-data' }),
        onSuccess,
      })
    })

    await act(async () => {
      resolveFirst({ status: 'ok', data: 'stale-data' })
      await firstCall
    })

    expect(onSuccess).toHaveBeenCalledTimes(1)
    expect(onSuccess).toHaveBeenCalledWith('fast-data')
    expect(result.current.has('slow:1')).toBe(false)
  })

  it('invalidates entries by key prefix', () => {
    const { result } = renderHook(() => useSessionDetailCache<string>(4))
    act(() => {
      result.current.set('/tmp/a.jsonl:1', 'a1')
      result.current.set('/tmp/a.jsonl:2', 'a2')
      result.current.set('/tmp/b.jsonl:1', 'b1')
      result.current.invalidatePrefix('/tmp/a.jsonl:')
    })

    expect(result.current.has('/tmp/a.jsonl:1')).toBe(false)
    expect(result.current.has('/tmp/a.jsonl:2')).toBe(false)
    expect(result.current.has('/tmp/b.jsonl:1')).toBe(true)
  })
})
