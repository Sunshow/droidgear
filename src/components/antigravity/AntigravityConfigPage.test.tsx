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
      readAntigravityConfig: vi.fn(),
      saveAntigravityCliSettings: vi.fn(),
      addAntigravityTrustedWorkspace: vi.fn(),
      removeAntigravityTrustedWorkspace: vi.fn(),
      saveAntigravityDesktopSettings: vi.fn(),
      getAgyCliStatus: vi.fn(),
      listAgyModels: vi.fn(),
      getAgyQuotaUsage: vi.fn(),
      getAgyLaunchCommand: vi.fn(),
      launchAgy: vi.fn(),
    },
  }
})

vi.mock('@/lib/bindings', () => ({
  commands: commandMocks,
}))

vi.mock('sonner', () => ({
  toast: toastMock,
}))

vi.mock('@tauri-apps/plugin-dialog', () => ({
  open: vi.fn(),
}))

import { render, screen } from '@/test/test-utils'
import { useAntigravityStore } from '@/store/antigravity-store'
import { AntigravityConfigPage } from './AntigravityConfigPage'

describe('AntigravityConfigPage', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    useAntigravityStore.setState({
      configStatus: null,
      config: null,
      cliStatus: null,
      models: [],
      quota: null,
      error: null,
      quotaError: null,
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
        cliSessionsDbExists: true,
        desktopSessionsDbExists: true,
        mcpServerCount: 1,
        trustedWorkspaceCount: 1,
      },
    })
    commandMocks.readAntigravityConfig.mockResolvedValue({
      status: 'ok',
      data: {
        cli: {
          model: 'Gemini 4 Neon (High)',
          enableTerminalSandbox: false,
          allowNonWorkspaceAccess: false,
          showThinking: false,
          hideActiveItems: false,
          copyOnSelect: true,
          notifications: false,
          vimInsertFirst: false,
          useG1Credits: false,
          showTips: true,
          showFeedbackSurvey: true,
          usageIndicators: ['context'],
          trustedWorkspaces: ['/home/u/proj'],
          permissions: { allow: ['command(git status)'], ask: [], deny: [] },
        },
        desktop: {
          permissionPreset: 'AGENT_PERMISSION_PRESET_TURBO',
        },
        plugins: [{ name: 'swarm', enabled: true }],
      },
    })
    commandMocks.getAgyCliStatus.mockResolvedValue({
      status: 'ok',
      data: {
        installed: true,
        program: 'agy',
        version: '1.5.30',
        desktopInstalled: true,
      },
    })
    commandMocks.getAgyQuotaUsage.mockResolvedValue({
      status: 'ok',
      data: {
        description: 'Quota',
        fetchedAt: '2026-12-14T00:00:00Z',
        groups: [
          {
            name: 'Gemini Models',
            description: 'Gemini',
            buckets: [
              {
                id: 'gemini-weekly',
                name: 'Weekly Limit Remaining',
                description: '82%',
                window: 'weekly',
                remainingFraction: 0.82,
                resetTime: '2026-12-20T07:31:13Z',
                disabled: false,
              },
            ],
          },
        ],
      },
    })
    commandMocks.saveAntigravityCliSettings.mockResolvedValue({
      status: 'ok',
      data: null,
    })
  })

  it('shows CLI status, loads quota, and saves CLI settings', async () => {
    const user = userEvent.setup({ delay: null })
    render(<AntigravityConfigPage />)

    expect(await screen.findByText('agy 1.5.30')).toBeInTheDocument()
    await user.click(
      screen.getByRole('button', { name: /Check Quota|查询配额/ })
    )
    expect(await screen.findByText('Gemini Models')).toBeInTheDocument()
    expect(screen.getByText('82%')).toBeInTheDocument()

    await user.click(
      screen.getByRole('button', { name: /Save CLI Settings|保存 CLI 设置/ })
    )
    expect(commandMocks.saveAntigravityCliSettings).toHaveBeenCalled()
  })
})
