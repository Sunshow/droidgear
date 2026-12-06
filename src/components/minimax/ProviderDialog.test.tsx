import { beforeEach, describe, expect, it, vi } from 'vitest'
import userEvent from '@testing-library/user-event'

const { commandMocks } = vi.hoisted(() => ({
  commandMocks: {
    testMinimaxProviderModel: vi.fn(),
  },
}))

vi.mock('@/lib/bindings', () => ({
  commands: commandMocks,
}))

import { render, screen, waitFor } from '@/test/test-utils'
import { ProviderDialog } from './ProviderDialog'

describe('ProviderDialog', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    commandMocks.testMinimaxProviderModel.mockResolvedValue({
      status: 'ok',
      data: {
        success: true,
        providerId: 'local',
        modelId: 'gpt-5.2',
        api: 'openai-completions',
        endpoint: 'https://api.example.com/v1/chat/completions',
        httpStatus: 200,
        latencyMs: 30,
        matchedPrompt: true,
        outputTruncated: false,
      },
    })
  })

  it('rejects a reserved provider key', async () => {
    const user = userEvent.setup({ delay: null })
    render(
      <ProviderDialog
        open
        onOpenChange={vi.fn()}
        providerId={null}
        provider={null}
        onSave={vi.fn().mockResolvedValue(true)}
      />
    )

    await user.type(screen.getByPlaceholderText('my-provider'), 'minimax')

    expect(
      await screen.findByText(
        /This provider key is reserved by MiniMax|该供应商键为 MiniMax 保留名称/
      )
    ).toBeInTheDocument()
  })

  it('saves the provider with the filled values', async () => {
    const user = userEvent.setup({ delay: null })
    const onSave = vi.fn().mockResolvedValue(true)
    render(
      <ProviderDialog
        open
        onOpenChange={vi.fn()}
        providerId={null}
        provider={null}
        onSave={onSave}
      />
    )

    await user.type(screen.getByPlaceholderText('my-provider'), 'local')
    await user.type(
      screen.getByPlaceholderText('https://api.example.com/v1'),
      'https://api.example.com/v1'
    )
    await user.click(screen.getByRole('button', { name: /Add Model|添加模型/ }))
    await user.type(screen.getByPlaceholderText('gpt-5.2'), 'gpt-5.2')

    await user.click(screen.getByRole('button', { name: /^Save$|^保存$/ }))

    await waitFor(() => expect(onSave).toHaveBeenCalledTimes(1))
    expect(onSave).toHaveBeenCalledWith(
      'local',
      expect.objectContaining({
        api: expect.any(String),
        options: expect.objectContaining({
          baseURL: 'https://api.example.com/v1',
        }),
        models: { 'gpt-5.2': expect.objectContaining({ enabled: true }) },
      })
    )
  })

  it('runs the connectivity test with the unsaved form values', async () => {
    const user = userEvent.setup({ delay: null })
    render(
      <ProviderDialog
        open
        onOpenChange={vi.fn()}
        providerId="local"
        provider={{
          api: 'openai-completions',
          options: { baseURL: 'https://api.example.com/v1' },
          models: { 'gpt-5.2': { enabled: true } },
        }}
        onSave={vi.fn().mockResolvedValue(true)}
      />
    )

    await user.click(
      screen.getByRole('button', { name: /Test Connection|连通检测/ })
    )

    await waitFor(() => {
      expect(commandMocks.testMinimaxProviderModel).toHaveBeenCalledWith(
        'local',
        expect.objectContaining({
          options: expect.objectContaining({
            baseURL: 'https://api.example.com/v1',
          }),
        }),
        'gpt-5.2'
      )
    })
    expect(
      await screen.findByText(/Connection succeeded|连接成功/)
    ).toBeInTheDocument()
  })
})
