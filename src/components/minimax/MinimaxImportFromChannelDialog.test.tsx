import { beforeEach, describe, expect, it, vi } from 'vitest'
import userEvent from '@testing-library/user-event'

const { commandMocks } = vi.hoisted(() => ({
  commandMocks: {
    getChannelApiKey: vi.fn(),
    fetchModelsByApiKey: vi.fn(),
    prepareMinimaxChannelImport: vi.fn(),
  },
}))

vi.mock('@/lib/bindings', () => ({
  commands: commandMocks,
}))

import type { ApiChannel } from '@/lib/bindings'
import { useChannelStore } from '@/store/channel-store'
import { render, screen, waitFor } from '@/test/test-utils'
import { MinimaxImportFromChannelDialog } from './MinimaxImportFromChannelDialog'

const channel: ApiChannel = {
  id: 'channel-1',
  name: 'My API',
  type: 'general',
  baseUrl: 'https://api.example.com/v1',
  enabled: true,
  createdAt: 0,
}

function setChannels(channels: ApiChannel[]) {
  useChannelStore.setState({
    channels,
    keys: {},
    keysFetchState: {},
  })
}

describe('MinimaxImportFromChannelDialog', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    setChannels([])
    commandMocks.prepareMinimaxChannelImport.mockImplementation(
      async (input: {
        baseUrl: string
        apiKey: string
        providerId?: string
        modelIds: string[]
      }) => ({
        status: 'ok',
        data: {
          providerId: input.providerId || 'my-api',
          provider: {
            api: 'openai-completions',
            options: {
              baseURL: input.baseUrl,
              apiKey: input.apiKey,
            },
            models: Object.fromEntries(
              input.modelIds.map(id => [id, { enabled: true }])
            ),
          },
        },
      })
    )
  })

  it('imports a provider from an api-key channel', async () => {
    const user = userEvent.setup({ delay: null })
    const onImported = vi.fn().mockResolvedValue(undefined)
    setChannels([channel])
    commandMocks.getChannelApiKey.mockResolvedValue({
      status: 'ok',
      data: 'sk-test',
    })
    commandMocks.fetchModelsByApiKey.mockResolvedValue({
      status: 'ok',
      data: [{ id: 'gpt-5.2', name: 'GPT-5.2' }],
    })

    render(
      <MinimaxImportFromChannelDialog
        open
        onOpenChange={vi.fn()}
        existingProviderIds={[]}
        onImported={onImported}
      />
    )

    await user.click(screen.getByRole('combobox'))
    await user.click(await screen.findByRole('option', { name: /My API/ }))
    await user.click(screen.getByRole('button', { name: /Next|下一步/ }))

    await waitFor(() =>
      expect(commandMocks.fetchModelsByApiKey).toHaveBeenCalledWith(
        'https://api.example.com/v1',
        'sk-test',
        null
      )
    )

    await user.click(screen.getByRole('button', { name: /Import|导入/ }))

    await waitFor(() => expect(onImported).toHaveBeenCalledTimes(1))
    expect(onImported).toHaveBeenCalledWith(
      'my-api',
      expect.objectContaining({
        api: 'openai-completions',
        options: expect.objectContaining({
          baseURL: 'https://api.example.com/v1',
          apiKey: 'sk-test',
        }),
      })
    )
  })

  it('hints when no channels are configured', () => {
    render(
      <MinimaxImportFromChannelDialog
        open
        onOpenChange={vi.fn()}
        existingProviderIds={[]}
        onImported={vi.fn()}
      />
    )

    expect(
      screen.getByText(/No channels available|暂无可用渠道/)
    ).toBeInTheDocument()
  })
})
