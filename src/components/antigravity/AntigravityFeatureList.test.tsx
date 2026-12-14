import { beforeEach, describe, expect, it, vi } from 'vitest'
import userEvent from '@testing-library/user-event'

const { commandMocks, writeTextMock, toastMock } = vi.hoisted(() => {
  const toast = Object.assign(vi.fn(), {
    success: vi.fn(),
    error: vi.fn(),
    info: vi.fn(),
    warning: vi.fn(),
  })
  return {
    toastMock: toast,
    writeTextMock: vi.fn().mockResolvedValue(undefined),
    commandMocks: {
      getAgyCliStatus: vi.fn(),
      getAgyInstallCommands: vi.fn(),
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

import { render, screen } from '@/test/test-utils'
import { useAntigravityStore } from '@/store/antigravity-store'
import { AntigravityFeatureList } from './AntigravityFeatureList'

describe('AntigravityFeatureList', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    useAntigravityStore.setState({
      cliStatus: null,
      installCommands: [],
      error: null,
    })
    commandMocks.getAgyCliStatus.mockResolvedValue({
      status: 'ok',
      data: {
        installed: false,
        desktopInstalled: false,
      },
    })
    commandMocks.getAgyInstallCommands.mockResolvedValue({
      status: 'ok',
      data: [
        {
          id: 'unix',
          label: 'macOS / Linux',
          command:
            'curl -fsSL https://antigravity.google/cli/install.sh | bash',
        },
      ],
    })
  })

  it('renders config, mcp, sessions, and terminal buttons', () => {
    render(<AntigravityFeatureList />)
    expect(
      screen.getByRole('button', { name: /Configuration|配置/ })
    ).toBeInTheDocument()
    expect(
      screen.getByRole('button', { name: /MCP Servers|MCP 服务器/ })
    ).toBeInTheDocument()
    expect(
      screen.getByRole('button', { name: /Sessions|会话/ })
    ).toBeInTheDocument()
    expect(
      screen.getByRole('button', { name: /Terminal|终端/ })
    ).toBeInTheDocument()
  })

  it('shows and copies install command when agy is missing', async () => {
    const user = userEvent.setup({ delay: null })
    render(<AntigravityFeatureList />)

    expect(
      await screen.findByText(/antigravity\.google\/cli\/install\.sh/)
    ).toBeInTheDocument()
    await user.click(screen.getByTitle(/Copy|复制/))
    expect(writeTextMock).toHaveBeenCalledWith(
      'curl -fsSL https://antigravity.google/cli/install.sh | bash'
    )
  })
})
