import { beforeEach, describe, expect, it, vi } from 'vitest'
import userEvent from '@testing-library/user-event'

const { commandMocks, toastMock } = vi.hoisted(() => {
  const toast = Object.assign(vi.fn(), {
    success: vi.fn(),
    error: vi.fn(),
  })
  return {
    toastMock: toast,
    commandMocks: {
      getAntigravityConfigStatus: vi.fn(),
      loadAntigravityMcpServers: vi.fn(),
      saveAntigravityMcpServer: vi.fn(),
      toggleAntigravityMcpServer: vi.fn(),
      deleteAntigravityMcpServer: vi.fn(),
    },
  }
})

vi.mock('@/lib/bindings', () => ({
  commands: commandMocks,
}))

vi.mock('sonner', () => ({
  toast: toastMock,
}))

import { render, screen } from '@/test/test-utils'
import { useAntigravityStore } from '@/store/antigravity-store'
import { AntigravityMcpPage } from './AntigravityMcpPage'

describe('AntigravityMcpPage', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    useAntigravityStore.setState({
      configStatus: null,
      mcpServers: [],
      error: null,
    })
    commandMocks.getAntigravityConfigStatus.mockResolvedValue({
      status: 'ok',
      data: {
        rootDir: '/home/u/.gemini',
        cliSettingsPath: '/home/u/.gemini/antigravity-cli/settings.json',
        cliSettingsExists: true,
        desktopConfigPath: '/home/u/.gemini/config/config.json',
        desktopConfigExists: true,
        mcpConfigPath: '/home/u/.gemini/config/mcp_config.json',
        mcpConfigExists: true,
        cliSessionsDbExists: false,
        desktopSessionsDbExists: false,
        mcpServerCount: 1,
        trustedWorkspaceCount: 0,
      },
    })
    commandMocks.loadAntigravityMcpServers.mockResolvedValue({
      status: 'ok',
      data: [
        {
          name: 'sqlite-helper',
          config: {
            transport: 'stdio',
            disabled: false,
            command: 'sqlite-mcp-server',
            args: ['/tmp/test.db'],
          },
        },
      ],
    })
    commandMocks.toggleAntigravityMcpServer.mockResolvedValue({
      status: 'ok',
      data: null,
    })
  })

  it('lists configured MCP servers and toggles disabled state', async () => {
    const user = userEvent.setup({ delay: null })
    render(<AntigravityMcpPage />)

    expect(await screen.findByText('sqlite-helper')).toBeInTheDocument()
    const toggle = screen.getByRole('switch', { name: 'sqlite-helper' })
    await user.click(toggle)
    expect(commandMocks.toggleAntigravityMcpServer).toHaveBeenCalledWith(
      'sqlite-helper',
      true
    )
  })
})
