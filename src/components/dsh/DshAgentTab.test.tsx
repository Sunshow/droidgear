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
import { DshAgentTab } from './DshAgentTab'

const snapshot = () =>
  makeSnapshot({
    entries: [
      makeEntry({
        id: 'agent-default-model',
        tier: 'A',
        config: {
          provider: 'deepseek-official',
          model: 'deepseek-flash',
          reasoningEffort: 'high',
        },
        fields: [
          makeField({
            name: 'provider',
            value: 'deepseek-official',
          }),
          makeField({
            name: 'model',
            value: 'deepseek-flash',
          }),
          makeField({
            name: 'reasoningEffort',
            kind: 'enum',
            value: 'high',
            enumValues: ['off', 'low', 'high', 'max'],
          }),
        ],
      }),
      makeEntry({
        id: 'auxiliary-model',
        tier: 'A',
        config: null,
        fields: [
          makeField({
            name: 'model',
            kind: 'json',
            value: null,
            default: 'automatic',
          }),
          makeField({
            name: 'reasoningEffort',
            kind: 'string',
            value: null,
          }),
          makeField({
            name: 'candidates',
            kind: 'json',
            value: null,
            default: [
              { provider: 'deepseek-account', model: 'deepseek-flash' },
              { provider: 'deepseek-official', model: 'deepseek-flash' },
            ],
            tier: 'C',
            volatile: false,
          }),
        ],
      }),
      makeEntry({
        id: 'auxiliary-model-session-title',
        tier: 'B',
        config: null,
        fields: [
          makeField({
            name: 'model',
            kind: 'json',
            value: null,
          }),
          makeField({
            name: 'reasoningEffort',
            kind: 'string',
            value: null,
          }),
        ],
      }),
      makeEntry({
        id: 'llm-pi-ai',
        tier: 'A',
        config: {
          providers: {
            openai: {
              displayName: 'OpenAI',
              models: [{ id: 'gpt-5.4-mini', name: 'GPT-5.4 mini' }],
            },
          },
        },
        fields: [],
      }),
    ],
  })

function rowFor(entryId: string): HTMLElement {
  const row = document.querySelector(`[data-entry-id="${entryId}"]`)
  if (!(row instanceof HTMLElement)) {
    throw new Error(`Row for ${entryId} not found`)
  }
  return row
}

describe('DshAgentTab auxiliary models', () => {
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

  it('renders the shared auxiliary default and task slots and saves route overrides', async () => {
    const user = userEvent.setup()
    render(<DshAgentTab />)

    expect(screen.getByText('Auxiliary models')).toBeInTheDocument()
    expect(screen.getByText('Shared auxiliary default')).toBeInTheDocument()
    expect(screen.getByText('Session titles')).toBeInTheDocument()

    const titleRow = rowFor('auxiliary-model-session-title')
    await user.click(within(titleRow).getByRole('combobox', { name: 'Model' }))
    await user.click(
      screen.getByRole('option', { name: 'GPT-5.4 mini · OpenAI' })
    )
    await user.click(
      within(titleRow).getByRole('combobox', { name: 'Reasoning effort' })
    )
    await user.click(screen.getByRole('option', { name: 'Off' }))

    await user.click(within(titleRow).getByRole('button', { name: 'Save' }))

    await waitFor(() => {
      expect(commandMocks.saveDshConfigEntry).toHaveBeenCalledWith(
        'desktop',
        'auxiliary-model-session-title',
        {
          model: { provider: 'openai', model: 'gpt-5.4-mini' },
          reasoningEffort: 'off',
        },
        'abc123'
      )
    })
  })

  it('saves keyword selections for the shared auxiliary model', async () => {
    const user = userEvent.setup()
    render(<DshAgentTab />)

    const sharedRow = rowFor('auxiliary-model')
    await user.click(within(sharedRow).getByRole('combobox', { name: 'Model' }))
    await user.click(
      screen.getByRole('option', {
        name: 'deepseek-flash · DeepSeek official',
      })
    )
    await user.click(within(sharedRow).getByRole('button', { name: 'Save' }))

    await waitFor(() => {
      expect(commandMocks.saveDshConfigEntry).toHaveBeenCalledWith(
        'desktop',
        'auxiliary-model',
        {
          model: { provider: 'deepseek-official', model: 'deepseek-flash' },
        },
        'abc123'
      )
    })
  })
})
