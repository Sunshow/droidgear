import { describe, expect, it, vi } from 'vitest'
import { render, screen } from '@/test/test-utils'
import userEvent from '@testing-library/user-event'
import { ModelDialog } from './ModelDialog'
import { DefaultModelDialog } from './DefaultModelDialog'

describe('ModelDialog', () => {
  it('does not clear api url when switching provider in add mode', async () => {
    const user = userEvent.setup()
    render(
      <ModelDialog
        open
        onOpenChange={() => undefined}
        mode="add"
        onSave={() => undefined}
      />
    )

    const baseUrlInput = screen.getByLabelText(/api url/i)
    await user.clear(baseUrlInput)
    await user.type(baseUrlInput, 'https://api.example.com/custom')

    // Open provider select and switch provider
    const providerComboboxes = screen.getAllByRole('combobox')
    const providerSelect = providerComboboxes[0]
    if (!providerSelect) throw new Error('Provider combobox not found')
    await user.click(providerSelect)
    const openaiOptions = screen.getAllByText(/OpenAI/i)
    const lastOption = openaiOptions[openaiOptions.length - 1]
    if (lastOption) {
      await user.click(lastOption)
    }

    expect(screen.getByLabelText(/api url/i)).toHaveValue(
      'https://api.example.com/custom'
    )
  })

  it('preserves an existing anthropic xhigh effort when editing and saving', async () => {
    const user = userEvent.setup()
    const onSave = vi.fn()

    render(
      <ModelDialog
        open
        onOpenChange={() => undefined}
        mode="edit"
        model={{
          provider: 'anthropic',
          model: 'claude-sonnet-4.6',
          baseUrl: 'https://api.anthropic.com',
          apiKey: 'test-key',
          displayName: 'Claude Sonnet 4.6',
          extraArgs: {
            thinking: { type: 'adaptive' },
            output_config: { effort: 'xhigh' },
          },
        }}
        onSave={onSave}
      />
    )

    await user.click(screen.getByRole('button', { name: 'Save' }))

    expect(onSave).toHaveBeenCalledTimes(1)
    expect(onSave).toHaveBeenCalledWith(
      expect.objectContaining({
        extraArgs: expect.objectContaining({
          thinking: { type: 'adaptive' },
          output_config: { effort: 'xhigh' },
        }),
      })
    )
  })

  it('keeps anthropic xhigh selected when changing to another fallback claude model', async () => {
    const user = userEvent.setup()
    const onSave = vi.fn()

    render(
      <ModelDialog
        open
        onOpenChange={() => undefined}
        mode="edit"
        model={{
          provider: 'anthropic',
          model: 'claude-opus-4.7',
          baseUrl: 'https://api.anthropic.com',
          apiKey: 'test-key',
          displayName: 'Claude Opus 4.7',
          extraArgs: {
            thinking: { type: 'adaptive' },
            output_config: { effort: 'xhigh' },
          },
        }}
        onSave={onSave}
      />
    )

    const modelInput = screen.getByRole('textbox', { name: /^model$/i })
    await user.clear(modelInput)
    await user.type(modelInput, 'claude-sonnet-4.6')
    await user.click(screen.getByRole('button', { name: 'Save' }))

    expect(onSave).toHaveBeenCalledTimes(1)
    expect(onSave).toHaveBeenCalledWith(
      expect.objectContaining({
        model: 'claude-sonnet-4.6',
        extraArgs: expect.objectContaining({
          thinking: { type: 'adaptive' },
          output_config: { effort: 'xhigh' },
        }),
      })
    )
  })

  it('emits Opus 4.7 style extraArgs and strips sampling params for claude-sonnet-5', async () => {
    const user = userEvent.setup()
    const onSave = vi.fn()

    render(
      <ModelDialog
        open
        onOpenChange={() => undefined}
        mode="edit"
        model={{
          provider: 'anthropic',
          model: 'claude-sonnet-5',
          baseUrl: 'https://api.anthropic.com',
          apiKey: 'test-key',
          displayName: 'claude-sonnet-5',
          extraArgs: {
            thinking: { type: 'adaptive' },
            output_config: { effort: 'xhigh' },
            temperature: 0.7,
            top_p: 0.9,
            top_k: 40,
          },
        }}
        onSave={onSave}
      />
    )

    await user.click(screen.getByRole('button', { name: 'Save' }))

    expect(onSave).toHaveBeenCalledTimes(1)
    const saved = onSave.mock.calls[0]?.[0]
    expect(saved.model).toBe('claude-sonnet-5')
    expect(saved.extraArgs).toEqual({
      thinking: { type: 'adaptive' },
      output_config: { effort: 'xhigh' },
    })
    expect(saved.extraArgs).not.toHaveProperty('temperature')
    expect(saved.extraArgs).not.toHaveProperty('top_p')
    expect(saved.extraArgs).not.toHaveProperty('top_k')
  })

  it('trims whitespace from baseUrl, apiKey and model id on save', async () => {
    const user = userEvent.setup()
    const onSave = vi.fn()

    render(
      <ModelDialog
        open
        onOpenChange={() => undefined}
        mode="add"
        onSave={onSave}
      />
    )

    const baseUrlInput = screen.getByLabelText(/api url/i)
    await user.clear(baseUrlInput)
    await user.type(baseUrlInput, '  https://api.example.com/v1  ')

    const apiKeyInput = screen.getByLabelText(/api key/i)
    await user.type(apiKeyInput, '  sk-abc123  ')

    const modelInput = screen.getByRole('textbox', { name: /^model$/i })
    await user.type(modelInput, '  claude-sonnet-4-5-20250929  ')

    await user.click(screen.getByRole('button', { name: 'Add' }))

    expect(onSave).toHaveBeenCalledTimes(1)
    expect(onSave).toHaveBeenCalledWith(
      expect.objectContaining({
        baseUrl: 'https://api.example.com/v1',
        apiKey: 'sk-abc123',
        model: 'claude-sonnet-4-5-20250929',
      })
    )
  })

  it('preserves a manual thinking extra arg when reasoning effort is none', async () => {
    const user = userEvent.setup()
    const onSave = vi.fn()

    render(
      <ModelDialog
        open
        onOpenChange={() => undefined}
        mode="edit"
        model={{
          provider: 'generic-chat-completion-api',
          model: 'custom-thinking-model',
          baseUrl: 'https://example.com',
          apiKey: 'test-key',
          displayName: 'Custom',
          extraArgs: { thinking: { type: 'enabled' } },
        }}
        onSave={onSave}
      />
    )

    await user.click(screen.getByRole('button', { name: 'Save' }))

    expect(onSave).toHaveBeenCalledTimes(1)
    expect(onSave).toHaveBeenCalledWith(
      expect.objectContaining({
        extraArgs: { thinking: { type: 'enabled' } },
      })
    )
  })

  it('round-trips thinking-format extraArgs (thinking + reasoning_effort)', async () => {
    const user = userEvent.setup()
    const onSave = vi.fn()

    render(
      <ModelDialog
        open
        onOpenChange={() => undefined}
        mode="edit"
        model={{
          provider: 'generic-chat-completion-api',
          model: 'custom-thinking-model',
          baseUrl: 'https://example.com',
          apiKey: 'test-key',
          displayName: 'Custom',
          extraArgs: {
            thinking: { type: 'enabled' },
            reasoning_effort: 'high',
          },
        }}
        onSave={onSave}
      />
    )

    await user.click(screen.getByRole('button', { name: 'Save' }))

    expect(onSave).toHaveBeenCalledTimes(1)
    expect(onSave).toHaveBeenCalledWith(
      expect.objectContaining({
        extraArgs: {
          thinking: { type: 'enabled' },
          reasoning_effort: 'high',
        },
      })
    )
  })

  it('emits thinking.type=disabled when selecting thinking format with none effort', async () => {
    const user = userEvent.setup()
    const onSave = vi.fn()

    render(
      <ModelDialog
        open
        onOpenChange={() => undefined}
        mode="edit"
        model={{
          provider: 'generic-chat-completion-api',
          model: 'custom-thinking-model',
          baseUrl: 'https://example.com',
          apiKey: 'test-key',
          displayName: 'Custom',
        }}
        onSave={onSave}
      />
    )

    // The reasoning format select is the 3rd combobox (provider, effort, format).
    const comboboxes = screen.getAllByRole('combobox')
    const formatSelect = comboboxes[2]
    if (!formatSelect) throw new Error('Reasoning format combobox not found')
    await user.click(formatSelect)
    const thinkingOption = screen.getByText(/reasoning_effort/i)
    await user.click(thinkingOption)

    await user.click(screen.getByRole('button', { name: 'Save' }))

    expect(onSave).toHaveBeenCalledTimes(1)
    expect(onSave).toHaveBeenCalledWith(
      expect.objectContaining({
        extraArgs: { thinking: { type: 'disabled' } },
      })
    )
  })

  it('offers up to xhigh (without none or max) for gemini-4-neon', async () => {
    const user = userEvent.setup()
    const onSave = vi.fn()

    render(
      <ModelDialog
        open
        onOpenChange={() => undefined}
        mode="edit"
        model={{
          provider: 'openai',
          model: 'gemini-4-neon',
          baseUrl: 'https://example.com/v1',
          apiKey: 'test-key',
          displayName: 'Gemini 4 Neon',
        }}
        onSave={onSave}
      />
    )

    const comboboxes = screen.getAllByRole('combobox')
    const effortSelect = comboboxes[1]
    if (!effortSelect) throw new Error('Reasoning effort combobox not found')
    await user.click(effortSelect)

    expect(screen.queryByRole('option', { name: /^none$/i })).toBeNull()
    expect(screen.getByRole('option', { name: /^low$/i })).toBeInTheDocument()
    expect(
      screen.getByRole('option', { name: /^medium$/i })
    ).toBeInTheDocument()
    expect(screen.getByRole('option', { name: /^high$/i })).toBeInTheDocument()
    const xhighOption = screen.getByRole('option', { name: /extra high/i })
    expect(xhighOption).toBeInTheDocument()
    expect(screen.queryByRole('option', { name: /^max$/i })).toBeNull()

    await user.click(xhighOption)
    await user.click(screen.getByRole('button', { name: 'Save' }))

    expect(onSave).toHaveBeenCalledWith(
      expect.objectContaining({
        model: 'gemini-4-neon',
        extraArgs: { reasoning: { effort: 'xhigh' } },
      })
    )
  })

  it('clamps max to xhigh and omits max in DefaultModelDialog for gemini-4-neon', async () => {
    const user = userEvent.setup()
    const onSave = vi.fn().mockResolvedValue(undefined)

    render(
      <DefaultModelDialog
        open
        onOpenChange={() => undefined}
        model={{
          id: 'custom:Gemini-4-Neon-0',
          provider: 'openai',
          model: 'gemini-4-neon',
          baseUrl: 'https://example.com/v1',
          apiKey: 'test-key',
          displayName: 'Gemini 4 Neon',
        }}
        currentSettings={{
          model: 'custom:Gemini-4-Neon-0',
          reasoningEffort: 'max',
          specModeModel: 'custom:Gemini-4-Neon-0',
          specModeReasoningEffort: 'max',
          autonomyMode: null,
          autonomyLevel: null,
          interactionMode: null,
        }}
        onSave={onSave}
      />
    )

    const comboboxes = screen.getAllByRole('combobox')
    const defaultEffortSelect = comboboxes[0]
    if (!defaultEffortSelect)
      throw new Error('Default effort combobox not found')
    await user.click(defaultEffortSelect)
    expect(screen.queryByRole('option', { name: /^none$/i })).toBeNull()
    expect(screen.queryByRole('option', { name: /^max$/i })).toBeNull()
    await user.click(screen.getByRole('option', { name: /extra high/i }))

    await user.click(screen.getByRole('button', { name: 'Save' }))

    expect(onSave).toHaveBeenCalledWith(
      expect.objectContaining({
        reasoningEffort: 'xhigh',
        specModeReasoningEffort: 'xhigh',
      })
    )
  })
})
