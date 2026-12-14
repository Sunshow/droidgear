import { beforeEach, describe, expect, it, vi } from 'vitest'
import userEvent from '@testing-library/user-event'

const { commandMocks } = vi.hoisted(() => ({
  commandMocks: {
    readDshConfigSnapshot: vi.fn(),
    saveDshConfigEntry: vi.fn(),
    setDshConfigEntryDisabled: vi.fn(),
  },
}))

vi.mock('@/lib/bindings', () => ({ commands: commandMocks }))

import { render, screen, waitFor, within } from '@/test/test-utils'
import { useDshStore } from '@/store/dsh-store'
import { makeEntry, makeField, makeSnapshot } from './dsh-test-fixtures'
import { DshNetworkTab } from './DshNetworkTab'

const snapshot = () =>
  makeSnapshot({
    entries: [
      makeEntry({
        id: 'web',
        config: { fetchProvider: 'http' },
        fields: [
          makeField({ name: 'searchProvider', value: null }),
          makeField({ name: 'fetchProvider', value: 'http' }),
        ],
      }),
      makeEntry({
        id: 'web-deepseek-api',
        tier: 'B',
        config: { count: 10, searchBilling: 'auto', fetchBilling: 'auto' },
        fields: [
          makeField({
            name: 'searchBilling',
            kind: 'enum',
            value: 'auto',
            enumValues: ['auto', 'account', 'api-key'],
            tier: 'A',
          }),
          makeField({
            name: 'fetchBilling',
            kind: 'enum',
            value: 'auto',
            enumValues: ['auto', 'account', 'api-key'],
            tier: 'A',
          }),
          makeField({
            name: 'count',
            kind: 'number',
            value: 10,
            tier: 'B',
          }),
          makeField({
            name: 'searchBaseURL',
            value: null,
            tier: 'B',
          }),
          makeField({
            name: 'searchApiKeyEnv',
            value: null,
            tier: 'B',
          }),
          makeField({
            name: 'fetchBaseURL',
            value: null,
            tier: 'B',
          }),
          makeField({
            name: 'fetchApiKeyEnv',
            value: null,
            tier: 'B',
          }),
        ],
      }),
    ],
  })

describe('DshNetworkTab', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    useDshStore.setState({
      profile: 'desktop',
      snapshot: snapshot(),
      isLoadingSnapshot: false,
      error: null,
      savingEntryId: null,
    })
    commandMocks.saveDshConfigEntry.mockResolvedValue({
      status: 'ok',
      data: { patchHash: 'def456', changed: true },
    })
    commandMocks.readDshConfigSnapshot.mockResolvedValue({
      status: 'ok',
      data: snapshot(),
    })
  })

  it('renders 0.3 billing fields and saves a changed billing mode', async () => {
    const user = userEvent.setup()
    render(<DshNetworkTab />)

    expect(screen.getByText('Search API billing')).toBeInTheDocument()
    expect(screen.getByText('Fetch API billing')).toBeInTheDocument()
    expect(screen.getByText('Search API base URL')).toBeInTheDocument()
    expect(screen.getByText('Fetch API credential ref')).toBeInTheDocument()
    expect(screen.queryByText('API key env var')).not.toBeInTheDocument()

    await user.click(
      screen.getByRole('combobox', { name: 'Search API billing' })
    )
    await user.click(screen.getByRole('option', { name: 'API key' }))

    const card = document.querySelector(
      '[data-entry-id="web-deepseek-api"]'
    ) as HTMLElement
    await user.click(within(card).getByRole('button', { name: 'Save' }))
    await waitFor(() => {
      expect(commandMocks.saveDshConfigEntry).toHaveBeenCalledWith(
        'desktop',
        'web-deepseek-api',
        expect.objectContaining({ searchBilling: 'api-key', count: 10 }),
        'abc123'
      )
    })
  })
})
