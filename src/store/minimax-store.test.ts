import { beforeEach, describe, expect, it, vi } from 'vitest'
import { commands } from '@/lib/bindings'
import { useMinimaxStore } from './minimax-store'

vi.mock('@/lib/bindings', () => ({
  commands: {
    getMinimaxConfigStatus: vi.fn(),
    readMinimaxConfig: vi.fn(),
    saveMinimaxProvider: vi.fn(),
    deleteMinimaxProvider: vi.fn(),
    setMinimaxRuntimeValue: vi.fn(),
    testMinimaxProviderModel: vi.fn(),
    testSavedMinimaxProviderModel: vi.fn(),
    listMinimaxSessions: vi.fn(),
    getMinimaxSessionDetail: vi.fn(),
    getMcodeCliStatus: vi.fn(),
    getMcodeInstallCommands: vi.fn(),
  },
}))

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
  runtime: { defaultModel: 'local/gpt-5.2' },
  managedModels: [{ providerId: 'minimax', modelId: 'tree' }],
}

describe('minimax store', () => {
  beforeEach(() => {
    vi.resetAllMocks()
    useMinimaxStore.setState({
      configStatus: null,
      config: null,
      sessions: [],
      sessionDetail: null,
      cliStatus: null,
      installCommands: [],
      error: null,
      isLoading: false,
    })
    vi.mocked(commands.readMinimaxConfig).mockResolvedValue({
      status: 'ok',
      data: config,
    })
    vi.mocked(commands.getMinimaxConfigStatus).mockResolvedValue({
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
  })

  it('loads the config and the status', async () => {
    await useMinimaxStore.getState().loadConfig()
    await useMinimaxStore.getState().loadConfigStatus()

    expect(useMinimaxStore.getState().config?.providers.local).toBeDefined()
    expect(useMinimaxStore.getState().configStatus?.providerCount).toBe(1)
    expect(useMinimaxStore.getState().error).toBeNull()
  })

  it('surfaces a failed config read', async () => {
    vi.mocked(commands.readMinimaxConfig).mockResolvedValue({
      status: 'error',
      error: 'broken yaml',
    })

    await useMinimaxStore.getState().loadConfig()

    expect(useMinimaxStore.getState().error).toBe('broken yaml')
  })

  it('saves a provider and refreshes the config', async () => {
    vi.mocked(commands.saveMinimaxProvider).mockResolvedValue({
      status: 'ok',
      data: null,
    })

    const saved = await useMinimaxStore.getState().saveProvider('local', {
      api: 'openai-completions',
      options: { baseURL: 'https://api.example.com/v1' },
      models: { 'gpt-5.2': {} },
    })

    expect(saved).toBe(true)
    expect(commands.saveMinimaxProvider).toHaveBeenCalledWith(
      'local',
      expect.objectContaining({ api: 'openai-completions' })
    )
    expect(commands.readMinimaxConfig).toHaveBeenCalled()
  })

  it('reports a failed provider save without reloading', async () => {
    vi.mocked(commands.saveMinimaxProvider).mockResolvedValue({
      status: 'error',
      error: 'reserved key',
    })

    const saved = await useMinimaxStore.getState().saveProvider('minimax', {
      api: 'openai-completions',
    })

    expect(saved).toBe(false)
    expect(useMinimaxStore.getState().error).toBe('reserved key')
  })

  it('deletes a provider and reports whether it existed', async () => {
    vi.mocked(commands.deleteMinimaxProvider).mockResolvedValue({
      status: 'ok',
      data: true,
    })

    const deleted = await useMinimaxStore.getState().deleteProvider('local')

    expect(deleted).toBe(true)
    expect(commands.deleteMinimaxProvider).toHaveBeenCalledWith('local')
  })

  it('writes a runtime value and clears it with null', async () => {
    vi.mocked(commands.setMinimaxRuntimeValue).mockResolvedValue({
      status: 'ok',
      data: null,
    })

    await useMinimaxStore
      .getState()
      .setRuntimeValue('permissionMode', 'bypassPermissions')
    await useMinimaxStore.getState().setRuntimeValue('permissionMode', null)

    expect(commands.setMinimaxRuntimeValue).toHaveBeenNthCalledWith(
      1,
      'permissionMode',
      'bypassPermissions'
    )
    expect(commands.setMinimaxRuntimeValue).toHaveBeenNthCalledWith(
      2,
      'permissionMode',
      null
    )
  })

  it('runs a connectivity test with the unsaved provider values', async () => {
    const result = {
      success: true,
      providerId: 'local',
      modelId: 'gpt-5.2',
      api: 'openai-completions',
      endpoint: 'https://api.example.com/v1/chat/completions',
      httpStatus: 200,
      latencyMs: 42,
      matchedPrompt: true,
      outputTruncated: false,
    }
    vi.mocked(commands.testMinimaxProviderModel).mockResolvedValue({
      status: 'ok',
      data: result,
    })

    const provider = {
      api: 'openai-completions',
      options: { baseURL: 'https://api.example.com/v1', apiKey: 'sk-draft' },
      models: { 'gpt-5.2': {} },
    }
    const tested = await useMinimaxStore
      .getState()
      .testProviderModel('local', provider, 'gpt-5.2')

    expect(commands.testMinimaxProviderModel).toHaveBeenCalledWith(
      'local',
      provider,
      'gpt-5.2'
    )
    expect(tested?.endpoint).toContain('api.example.com')
  })

  it('lists sessions and reads one session detail', async () => {
    const summary = {
      id: 'session-1',
      title: 'Inspect the parser',
      model: 'gpt-5.2',
      createdAt: 1700000000000,
      modifiedAt: 1700000000000,
      messageCount: 2,
      tokenUsage: {
        inputTokens: 10,
        outputTokens: 5,
        cacheCreationTokens: 0,
        cacheReadTokens: 0,
        thinkingTokens: 0,
      },
      cost: 0,
      path: '/home/test/.minimax/sessions/session-1',
    }
    vi.mocked(commands.listMinimaxSessions).mockResolvedValue({
      status: 'ok',
      data: [summary],
    })
    vi.mocked(commands.getMinimaxSessionDetail).mockResolvedValue({
      status: 'ok',
      data: { summary, messages: [] },
    })

    await useMinimaxStore.getState().loadSessions()
    await useMinimaxStore.getState().loadSessionDetail(summary.path)

    expect(useMinimaxStore.getState().sessions).toHaveLength(1)
    expect(commands.getMinimaxSessionDetail).toHaveBeenCalledWith(summary.path)
  })

  it('reads the mcode CLI status and the install commands', async () => {
    vi.mocked(commands.getMcodeCliStatus).mockResolvedValue({
      status: 'ok',
      data: { installed: true, program: 'mcode', version: '1.2.3' },
    })
    vi.mocked(commands.getMcodeInstallCommands).mockResolvedValue({
      status: 'ok',
      data: [{ id: 'unix', label: 'macOS', command: 'curl ...' }],
    })

    await useMinimaxStore.getState().loadCliStatus()
    await useMinimaxStore.getState().loadInstallCommands()

    expect(useMinimaxStore.getState().cliStatus?.installed).toBe(true)
    expect(useMinimaxStore.getState().installCommands).toHaveLength(1)
  })
})
