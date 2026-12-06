import { describe, expect, it } from 'vitest'
import type { SessionUsageBreakdown as UsageRow } from '@/lib/bindings'
import { render, screen } from '@/test/test-utils'
import { usageBreakdownIsInformative } from '@/lib/session-usage'
import { SessionUsageBreakdown } from './SessionUsageBreakdown'

function row(overrides: Partial<UsageRow> = {}): UsageRow {
  return {
    label: '',
    detail: null,
    model: 'gpt-5',
    modelProvider: 'openai',
    callCount: 4,
    tokenUsage: {
      inputTokens: 100,
      outputTokens: 20,
      cacheCreationTokens: 0,
      cacheReadTokens: 50,
      thinkingTokens: 10,
    },
    cost: 0,
    ...overrides,
  }
}

describe('SessionUsageBreakdown', () => {
  it('hides itself when the rows only restate the headline totals', () => {
    // A single conversation row adds nothing the token badges do not show.
    expect(usageBreakdownIsInformative([row()])).toBe(false)
    expect(usageBreakdownIsInformative([])).toBe(false)
    const { container } = render(<SessionUsageBreakdown rows={[row()]} />)
    expect(container).toBeEmptyDOMElement()
    // Nothing recorded (or not passed at all) renders nothing either.
    expect(
      render(<SessionUsageBreakdown rows={[]} />).container
    ).toBeEmptyDOMElement()
    expect(
      render(<SessionUsageBreakdown rows={undefined} />).container
    ).toBeEmptyDOMElement()
  })

  it('shows auxiliary spend collapsed behind one summary line', () => {
    render(
      <SessionUsageBreakdown
        rows={[
          row(),
          row({
            label: 'title_generation',
            model: 'gpt-5-mini',
            callCount: 1,
            tokenUsage: {
              inputTokens: 200,
              outputTokens: 20,
              cacheCreationTokens: 0,
              cacheReadTokens: 0,
              thinkingTokens: 0,
            },
            cost: 0.001,
          }),
        ]}
      />
    )

    const summary = screen.getByText(/Usage by task/)
    // Only the auxiliary rows are counted as "outside the transcript".
    expect(summary.textContent).toContain('220')
    const details = summary.closest('details') as HTMLElement
    expect(details).not.toHaveAttribute('open')
    expect(screen.getByText('Conversation')).toBeInTheDocument()
    expect(screen.getByText('Title generation')).toBeInTheDocument()
    expect(screen.getByText('1 calls')).toBeInTheDocument()
  })

  it('falls back to raw labels for tasks it does not know', () => {
    render(
      <SessionUsageBreakdown
        rows={[row({ label: 'some_new_task', detail: 'judge' })]}
      />
    )

    expect(screen.getByText(/some_new_task/)).toBeInTheDocument()
    expect(screen.getByText(/judge/)).toBeInTheDocument()
  })

  it('shows a per-model split even without auxiliary tasks', () => {
    render(
      <SessionUsageBreakdown
        rows={[row(), row({ model: 'mimo-v2.5', modelProvider: 'custom' })]}
      />
    )

    expect(screen.getByText(/Usage by task/)).toBeInTheDocument()
  })
})
