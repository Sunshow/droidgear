import { beforeEach, describe, expect, it, vi } from 'vitest'
import userEvent from '@testing-library/user-event'

const { commandMocks } = vi.hoisted(() => ({
  commandMocks: {
    testSavedMinimaxProviderModel: vi.fn(),
  },
}))

vi.mock('@/lib/bindings', () => ({
  commands: commandMocks,
}))

import { render, screen, waitFor } from '@/test/test-utils'
import { ProviderCard } from './ProviderCard'

describe('ProviderCard', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    commandMocks.testSavedMinimaxProviderModel.mockResolvedValue({
      status: 'ok',
      data: {
        success: true,
        providerId: 'local',
        modelId: 'gpt-5.2',
        api: 'openai-completions',
        endpoint: 'https://api.example.com/v1/chat/completions',
        httpStatus: 200,
        latencyMs: 25,
        matchedPrompt: true,
        outputTruncated: false,
      },
    })
  })

  it('shows the provider summary without the api key', () => {
    render(
      <ProviderCard
        providerId="local"
        modelCount={2}
        hasApiKey
        api="openai-completions"
        testModelId="gpt-5.2"
      />
    )

    expect(screen.getByText('local')).toBeInTheDocument()
    expect(screen.getByText('openai-completions')).toBeInTheDocument()
    expect(screen.getByText(/2 model\(s\)/)).toBeInTheDocument()
    expect(
      screen.getByText(/API key configured|已配置 API Key/)
    ).toBeInTheDocument()
    expect(screen.queryByText('sk-secret')).not.toBeInTheDocument()
  })

  it('tests the saved provider model', async () => {
    const user = userEvent.setup({ delay: null })
    render(
      <ProviderCard
        providerId="local"
        modelCount={2}
        hasApiKey
        api="openai-completions"
        testModelId="gpt-5.2"
      />
    )

    await user.click(
      screen.getByRole('button', { name: /Test Connection|连通检测/ })
    )

    await waitFor(() => {
      expect(commandMocks.testSavedMinimaxProviderModel).toHaveBeenCalledWith(
        'local',
        'gpt-5.2'
      )
    })
  })

  it('disables the test button when the provider has no model', () => {
    render(
      <ProviderCard
        providerId="local"
        modelCount={0}
        hasApiKey={false}
        api="openai-completions"
        testModelId={null}
      />
    )

    expect(
      screen.getByRole('button', { name: /Test Connection|连通检测/ })
    ).toBeDisabled()
  })
})
