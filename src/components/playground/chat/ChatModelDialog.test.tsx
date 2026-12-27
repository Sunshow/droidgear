import userEvent from '@testing-library/user-event'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { render, screen } from '@/test/test-utils'
import type { ApiChannel } from '@/lib/bindings'
import { useChannelStore } from '@/store/channel-store'
import type { ChatModelDraft } from '@/store/chat-playground-store'
import { ChatModelDialog } from './ChatModelDialog'

const channel: ApiChannel = {
  id: 'channel-1',
  name: 'My Gateway',
  type: 'new-api',
  baseUrl: 'https://gateway.example',
  enabled: true,
  createdAt: 0,
}

function renderDialog(options: {
  model?: Parameters<typeof ChatModelDialog>[0]['model']
  onSave?: (draft: ChatModelDraft) => void
}) {
  const onOpenChange = vi.fn()
  render(
    <ChatModelDialog
      open
      onOpenChange={onOpenChange}
      model={options.model}
      onSave={options.onSave ?? vi.fn()}
      onSaveMany={vi.fn()}
    />
  )
  return { onOpenChange }
}

describe('ChatModelDialog', () => {
  beforeEach(() => {
    // Seed one channel so the form does not try to load the channel list.
    useChannelStore.setState({ channels: [channel], isLoading: false })
  })

  it('adds a ChatCompletions model from a channel', async () => {
    const onSave = vi.fn()
    const user = userEvent.setup({ delay: null })
    const { onOpenChange } = renderDialog({ onSave })

    await user.type(screen.getByLabelText('Display name'), 'GPT Test')
    await user.type(screen.getByLabelText('Model ID'), 'gpt-test')
    expect(
      screen.getByRole('combobox', { name: 'Chat protocol' })
    ).toHaveTextContent('ChatCompletions')
    expect(screen.queryByRole('switch')).not.toBeInTheDocument()

    await user.click(screen.getByRole('combobox', { name: 'Channel' }))
    await user.click(await screen.findByRole('option', { name: /My Gateway/ }))
    await user.click(screen.getByRole('button', { name: 'Add' }))

    expect(onSave).toHaveBeenCalledWith({
      name: 'GPT Test',
      modelId: 'gpt-test',
      protocol: 'chat',
      source: {
        kind: 'channel',
        channelId: 'channel-1',
        tokenId: null,
      },
    })
    expect(onOpenChange).toHaveBeenCalledWith(false)
  })

  it('follows the protocol choice and saves a custom endpoint', async () => {
    const onSave = vi.fn()
    const user = userEvent.setup({ delay: null })
    renderDialog({ onSave })

    await user.type(screen.getByLabelText('Display name'), 'Claude Test')
    await user.type(screen.getByLabelText('Model ID'), 'claude-test')
    await user.click(screen.getByRole('combobox', { name: 'Chat protocol' }))
    await user.click(
      await screen.findByRole('option', { name: 'Anthropic Messages' })
    )
    await user.click(screen.getByRole('radio', { name: 'Custom endpoint' }))
    await user.type(screen.getByLabelText('Base URL'), 'https://api.example')
    await user.type(screen.getByLabelText('API key'), 'sk-test')
    await user.click(screen.getByRole('button', { name: 'Add' }))

    expect(onSave).toHaveBeenCalledWith(
      expect.objectContaining({
        protocol: 'anthropic',
        source: {
          kind: 'custom',
          baseUrl: 'https://api.example',
          apiKey: 'sk-test',
        },
      })
    )
  })

  it('prefills an existing model when editing', async () => {
    const onSave = vi.fn()
    const user = userEvent.setup({ delay: null })
    renderDialog({
      onSave,
      model: {
        id: 'cm_1',
        name: 'Gemini Test',
        modelId: 'gemini-2.5-pro',
        source: {
          kind: 'custom',
          baseUrl: 'https://gw.example',
          apiKey: 'sk',
        },
        protocol: 'google',
      },
    })

    expect(screen.getByLabelText('Display name')).toHaveValue('Gemini Test')
    expect(screen.getByLabelText('Model ID')).toHaveValue('gemini-2.5-pro')
    expect(
      screen.getByRole('combobox', { name: 'Chat protocol' })
    ).toHaveTextContent('Google (Gemini)')

    await user.click(screen.getByRole('button', { name: 'Save' }))

    expect(onSave).toHaveBeenCalledWith(
      expect.objectContaining({
        name: 'Gemini Test',
        protocol: 'google',
        source: {
          kind: 'custom',
          baseUrl: 'https://gw.example',
          apiKey: 'sk',
        },
      })
    )
  })
})
