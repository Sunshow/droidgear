import type { ComponentProps } from 'react'
import { DropdownMenuItem } from '@/components/ui/dropdown-menu'

/**
 * DropdownMenuItem wrapper that prevents IME composition issues while keeping
 * Radix's single-selection semantics.
 *
 * Do NOT trigger `onClick` on mousedown: Radix only synthesizes a click on
 * pointerup when `isPointerDownRef` is false. Moving the action to mousedown
 * left `isPointerDownRef` true AND allowed a second activation during the
 * close animation (pointerup lands on a shifted item), causing clicks on Pi
 * to select OMP and clicks on MiniMax to select Antigravity.
 *
 * Instead, prevent mousedown focus-stealing (which dismisses IME composition)
 * and let Radix select on click/pointerup via `onSelect` (or `onClick`).
 * The menu content disables `pointer-events` while closing so the exit zoom
 * animation cannot retarget the release click to an adjacent item.
 */
export function ActionDropdownMenuItem({
  onClick,
  onSelect,
  onMouseDown,
  ...props
}: ComponentProps<typeof DropdownMenuItem>) {
  return (
    <DropdownMenuItem
      onMouseDown={e => {
        e.preventDefault()
        onMouseDown?.(e)
      }}
      onSelect={e => {
        if (onSelect) {
          onSelect(e)
        } else {
          onClick?.(e as unknown as React.MouseEvent<HTMLDivElement>)
        }
      }}
      {...props}
    />
  )
}
