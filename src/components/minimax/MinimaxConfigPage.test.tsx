import { beforeEach, describe, expect, it, vi } from 'vitest'
import userEvent from '@testing-library/user-event'

const { commandMocks, toastMock, writeTextMock } = vi.hoisted(() => {
  const toast = Object.assign(vi.fn(), {
    success: vi.fn(),
    error: vi.fn(),
    info: vi.fn(),
    warning: vi.fn(),
    dismiss: vi.fn(),
    loading: vi.fn(),
  })
  return {
    toastMock: toast,
    writeTextMock: vi.fn().mockResolvedValue(undefined),
    commandMocks: {
      getMinimaxConfigStatus: vi.fn(),
      readMinimaxConfig: vi.fn(),
      saveMinimaxProvider: vi.fn(),
      deleteMinimaxProvider: vi.fn(),
      setMinimaxRuntimeValue: vi.fn(),
      testMinimaxProviderModel: vi.fn(),
      testSavedMinimaxProviderModel: vi.fn(),
      getMcodeCliStatus: vi.fn(),
      getMcodeInstallCommands: vi.fn(),
      getMcodeLaunchCommand: vi.fn(),
      launchMcode: vi.fn(),
    },
  }
})

vi.mock('@/lib/bindings', () => ({
  commands: commandMocks,
}))

vi.mock('sonner', () => ({
  toast: toastMock,
}))

vi.mock('@tauri-apps/plugin-clipboard-manager', () => ({
  writeText: writeTextMock,
}))

import { render, screen, waitFor, within } from '@/test/test-utils'
import { useMinimaxStore } from '@/store/minimax-store'
import { MinimaxConfigPage } from './MinimaxConfigPage'

const config = {
  configPath: '/home/test/.minimax/config.yaml',
  configExists: true,
  providers: {
    local: {
      api: 'openai-completions',
      options: { baseURL: 'https://api.example.com/v1', apiKey: 'sk-test' },
      models: { 'gpt-5.2': { enabled: true } },
    },
  },
  runtime: {
    defaultModel: 'custom_provider:local/gpt-5.2',
    permissionMode: 'auto',
  },
  managedModels: [{ providerId: 'minimax', modelId: 'tree' }],
}

describe('MinimaxConfigPage', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    useMinimaxStore.setState({
      config: null,
      configStatus: null,
      cliStatus: null,
      installCommands: [],
    })
    commandMocks.readMinimaxConfig.mockResolvedValue({
      status: 'ok',
      data: config,
    })
    commandMocks.getMinimaxConfigStatus.mockResolvedValue({
      status: 'ok',
      data: {
        dataDir: '/home/test/.minimax',
        configPath: '/home/test/.minimax/config.yaml',
        configExists: true,
        providerCount: 1,
        modelCount: 1,
        hasManagedModels: true,
      },
    })
    commandMocks.getMcodeCliStatus.mockResolvedValue({
      status: 'ok',
      data: { installed: true, program: 'mcode', version: '1.2.3' },
    })
    commandMocks.getMcodeInstallCommands.mockResolvedValue({
      status: 'ok',
      data: [
        {
          id: 'unix',
          label: 'macOS / Linux / WSL',
          command: 'curl -fsSL x | bash',
        },
        {
          id: 'windows',
          label: 'Windows (PowerShell)',
          command: 'irm x | iex',
        },
      ],
    })
    commandMocks.setMinimaxRuntimeValue.mockResolvedValue({
      status: 'ok',
      data: null,
    })
    commandMocks.saveMinimaxProvider.mockResolvedValue({
      status: 'ok',
      data: null,
    })
    commandMocks.deleteMinimaxProvider.mockResolvedValue({
      status: 'ok',
      data: true,
    })
  })

  it('shows the config path and the saved providers', async () => {
    render(<MinimaxConfigPage />)

    expect(
      await screen.findByText('/home/test/.minimax/config.yaml')
    ).toBeInTheDocument()
    expect(await screen.findByText('local')).toBeInTheDocument()
  })

  it('shows the stored default model again after a remount', async () => {
    const first = render(<MinimaxConfigPage />)
    const stored = () =>
      (
        screen.getByRole('textbox', {
          name: 'defaultModel',
        }) as HTMLInputElement
      ).value

    await screen.findByText('local')
    await waitFor(() => expect(stored()).toBe('custom_provider:local/gpt-5.2'))

    // Switching to the sessions sub-view unmounts this page; config.yaml is
    // already in the store when it comes back, so the field must be seeded
    // from the stored value instead of an empty draft.
    first.unmount()
    render(<MinimaxConfigPage />)
    await screen.findByText('local')

    expect(stored()).toBe('custom_provider:local/gpt-5.2')
  })

  it('clears the permission mode with null', async () => {
    const user = userEvent.setup({ delay: null })
    render(<MinimaxConfigPage />)

    await screen.findByText('local')

    await user.click(screen.getByRole('combobox', { name: /permissionMode/i }))
    await user.click(await screen.findByRole('option', { name: 'Not set' }))

    await waitFor(() => {
      expect(commandMocks.setMinimaxRuntimeValue).toHaveBeenCalledWith(
        'permissionMode',
        null
      )
    })
  })

  it('offers a one-click repair for a stored reference without the route prefix', async () => {
    commandMocks.readMinimaxConfig.mockResolvedValue({
      status: 'ok',
      data: { ...config, runtime: { defaultModel: 'local/gpt-5.2' } },
    })
    const user = userEvent.setup({ delay: null })
    render(<MinimaxConfigPage />)

    await screen.findByText('local')

    // The stored value predates the route prefix, so the field is dirty
    // against the normalized value and Apply repairs it in one click.
    const apply = within(
      screen.getByRole('group', { name: 'defaultModel' })
    ).getByRole('button', { name: /^(apply|应用)$/i })
    expect(apply).toBeEnabled()

    await user.click(apply)

    await waitFor(() => {
      expect(commandMocks.setMinimaxRuntimeValue).toHaveBeenCalledWith(
        'defaultModel',
        'custom_provider:local/gpt-5.2'
      )
    })
  })

  it('writes the default model only when Apply is pressed', async () => {
    const user = userEvent.setup({ delay: null })
    render(<MinimaxConfigPage />)

    await screen.findByText('local')
    const field = screen.getByRole('textbox', { name: 'defaultModel' })
    const group = screen.getByRole('group', { name: 'defaultModel' })

    expect(
      within(group).getByRole('button', { name: /^(apply|应用)$/i })
    ).toBeDisabled()

    await user.clear(field)
    await user.type(field, 'local/other-model')
    await user.tab()

    expect(commandMocks.setMinimaxRuntimeValue).not.toHaveBeenCalled()

    await user.click(within(group).getByRole('button', { name: /apply|应用/i }))

    await waitFor(() => {
      // A custom provider model is written with the route prefix mcode needs.
      expect(commandMocks.setMinimaxRuntimeValue).toHaveBeenCalledWith(
        'defaultModel',
        'custom_provider:local/other-model'
      )
    })
  })

  it('writes a runtime value from the model picker', async () => {
    const user = userEvent.setup({ delay: null })
    render(<MinimaxConfigPage />)

    await screen.findByText('local')

    await user.click(
      screen.getByRole('button', { name: /从列表中选择模型|choose a model/i })
    )
    await user.click(
      await screen.findByRole('option', { name: 'minimax/tree' })
    )

    // Picking a model fills the field; it does not commit on its own.
    expect(commandMocks.setMinimaxRuntimeValue).not.toHaveBeenCalled()
    await user.click(
      within(screen.getByRole('group', { name: 'defaultModel' })).getByRole(
        'button',
        { name: /apply|应用/i }
      )
    )

    await waitFor(() => {
      expect(commandMocks.setMinimaxRuntimeValue).toHaveBeenCalledWith(
        'defaultModel',
        'minimax/tree'
      )
    })
  })

  it('copies an install command when it is clicked', async () => {
    const user = userEvent.setup({ delay: null })
    render(<MinimaxConfigPage />)

    await user.click(await screen.findByText(/curl -fsSL x \| bash/))

    await waitFor(() => {
      expect(writeTextMock).toHaveBeenCalledWith('curl -fsSL x | bash')
    })
  })
})
