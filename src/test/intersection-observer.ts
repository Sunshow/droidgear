import { vi } from 'vitest'

/**
 * Stubs `IntersectionObserver` and returns a trigger for the *first* observed
 * element, so list-batching tests can simulate scrolling to the sentinel.
 *
 * Shared because the session pages (Hermes, OMP) both batch their lists and
 * the inline stub was otherwise copy-pasted per suite.
 */
export function stubIntersectionObserver(): () => void {
  let trigger: (() => void) | undefined
  vi.stubGlobal(
    'IntersectionObserver',
    class {
      root = null
      rootMargin = ''
      thresholds: number[] = []
      constructor(
        callback: IntersectionObserverCallback,
        _options?: IntersectionObserverInit
      ) {
        trigger = () =>
          callback(
            [{ isIntersecting: true } as IntersectionObserverEntry],
            this as unknown as IntersectionObserver
          )
      }
      observe() {
        /* the trigger fires the callback directly */
      }
      unobserve() {
        /* no-op in tests */
      }
      disconnect() {
        /* no-op in tests */
      }
      takeRecords(): IntersectionObserverEntry[] {
        return []
      }
    }
  )
  return () => trigger?.()
}
