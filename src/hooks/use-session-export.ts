import { useRef, useState } from 'react'
import type { NormalizedExportSession } from '@/lib/session-export'

export interface SessionExportController {
  singleOpen: boolean
  singleSession: NormalizedExportSession | null
  singleLoading: boolean
  singleError: string | null
  batchOpen: boolean
  setSingleOpen: (open: boolean) => void
  setBatchOpen: (open: boolean) => void
  openWithSession: (session: NormalizedExportSession) => void
  openWithLoader: (loader: () => Promise<NormalizedExportSession>) => void
  openBatch: () => void
}

export function useSessionExport(): SessionExportController {
  const [singleOpen, setSingleOpenState] = useState(false)
  const [singleSession, setSingleSession] =
    useState<NormalizedExportSession | null>(null)
  const [singleLoading, setSingleLoading] = useState(false)
  const [singleError, setSingleError] = useState<string | null>(null)
  const [batchOpen, setBatchOpen] = useState(false)
  const requestIdRef = useRef(0)

  const setSingleOpen = (open: boolean) => {
    setSingleOpenState(open)
    if (!open) {
      requestIdRef.current += 1
      setSingleLoading(false)
      setSingleError(null)
    }
  }

  const openWithSession = (session: NormalizedExportSession) => {
    requestIdRef.current += 1
    setSingleError(null)
    setSingleLoading(false)
    setSingleSession(session)
    setSingleOpenState(true)
  }

  const openWithLoader = (loader: () => Promise<NormalizedExportSession>) => {
    const reqId = ++requestIdRef.current
    setSingleSession(null)
    setSingleError(null)
    setSingleLoading(true)
    setSingleOpenState(true)

    void loader()
      .then(loaded => {
        if (requestIdRef.current !== reqId) return
        setSingleSession(loaded)
        setSingleLoading(false)
      })
      .catch(err => {
        if (requestIdRef.current !== reqId) return
        setSingleError(err instanceof Error ? err.message : String(err))
        setSingleLoading(false)
      })
  }

  const openBatch = () => {
    setBatchOpen(true)
  }

  return {
    singleOpen,
    singleSession,
    singleLoading,
    singleError,
    batchOpen,
    setSingleOpen,
    setBatchOpen,
    openWithSession,
    openWithLoader,
    openBatch,
  }
}
