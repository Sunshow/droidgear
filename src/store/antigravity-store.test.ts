import { beforeEach, describe, expect, it, vi } from 'vitest'

const { commandMocks } = vi.hoisted(() => ({
  commandMocks: {
    getAntigravityConfigStatus: vi.fn(),
    readAntigravityConfig: vi.fn(),
    saveAntigravityCliSettings: vi.fn(),
    addAntigravityTrustedWorkspace: vi.fn(),
    removeAntigravityTrustedWorkspace: vi.fn(),
    saveAntigravityDesktopSettings: vi.fn(),
    loadAntigravityMcpServers: vi.fn(),
    saveAntigravityMcpServer: vi.fn(),
    toggleAntigravityMcpServer: vi.fn(),
    deleteAntigravityMcpServer: vi.fn(),
    getAgyCliStatus: vi.fn(),
    getAgyInstallCommands: vi.fn(),
    listAgyModels: vi.fn(),
    getAgyQuotaUsage: vi.fn(),
  },
}))

vi.mock('@/lib/bindings', () => ({
  commands: commandMocks,
}))

import { useAntigravityStore } from './antigravity-store'

describe('useAntigravityStore', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    useAntigravityStore.setState({
      configStatus: null,
      config: null,
      mcpServers: [],
      cliStatus: null,
      installCommands: [],
      models: [],
      quota: null,
      isLoading: false,
      isSaving: false,
      isLoadingModels: false,
      isLoadingQuota: false,
      error: null,
      quotaError: null,
    })
  })

  it('loads config and MCP servers', async () => {
    commandMocks.readAntigravityConfig.mockResolvedValue({
      status: 'ok',
      data: {
        cli: {
          enableTerminalSandbox: false,
          allowNonWorkspaceAccess: false,
          showThinking: true,
          hideActiveItems: false,
          copyOnSelect: true,
          notifications: false,
          vimInsertFirst: false,
          useG1Credits: false,
          showTips: true,
          showFeedbackSurvey: true,
          usageIndicators: [],
          trustedWorkspaces: ['/work'],
          permissions: { allow: [], ask: [], deny: [] },
        },
        desktop: {},
        plugins: [{ name: 'swarm', enabled: true }],
      },
    })
    commandMocks.loadAntigravityMcpServers.mockResolvedValue({
      status: 'ok',
      data: [
        {
          name: 'remote',
          config: {
            transport: 'http',
            disabled: false,
            url: 'https://example.com/mcp',
          },
        },
      ],
    })

    await useAntigravityStore.getState().loadConfig()
    await useAntigravityStore.getState().loadMcpServers()

    expect(useAntigravityStore.getState().config?.cli.showThinking).toBe(true)
    expect(useAntigravityStore.getState().mcpServers).toHaveLength(1)
  })

  it('toggles an MCP server and reloads list', async () => {
    commandMocks.toggleAntigravityMcpServer.mockResolvedValue({
      status: 'ok',
      data: null,
    })
    commandMocks.loadAntigravityMcpServers.mockResolvedValue({
      status: 'ok',
      data: [],
    })

    const ok = await useAntigravityStore
      .getState()
      .toggleMcpServer('remote', true)
    expect(ok).toBe(true)
    expect(commandMocks.toggleAntigravityMcpServer).toHaveBeenCalledWith(
      'remote',
      true
    )
    expect(commandMocks.loadAntigravityMcpServers).toHaveBeenCalled()
  })
})
