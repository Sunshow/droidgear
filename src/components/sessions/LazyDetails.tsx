import { useState, type ReactNode } from 'react'

interface LazyDetailsProps {
  summary: ReactNode
  defaultOpen?: boolean
  className?: string
  summaryClassName?: string
  children: () => ReactNode
}

/**
 * Native `<details>` wrapper that defers mounting heavy children (e.g. Shiki /
 * Streamdown rendered tool results) until the user expands the disclosure.
 */
export function LazyDetails({
  summary,
  defaultOpen = false,
  className,
  summaryClassName,
  children,
}: LazyDetailsProps) {
  const [open, setOpen] = useState(defaultOpen)
  const [lastDefault, setLastDefault] = useState(defaultOpen)
  if (defaultOpen !== lastDefault) {
    setLastDefault(defaultOpen)
    setOpen(defaultOpen)
  }

  return (
    <details
      open={open}
      onToggle={event => setOpen(event.currentTarget.open)}
      className={className}
    >
      <summary className={summaryClassName}>{summary}</summary>
      {open ? children() : null}
    </details>
  )
}
