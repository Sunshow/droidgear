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
      getMcodeCliStatus: vi.fn(),
      getMcodeInstallCommands: vi.fn(),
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

import { render, screen, waitFor } from '@/test/test-utils'
import { useMinimaxStore } from '@/store/minimax-store'
import { MinimaxFeatureList } from './MinimaxFeatureList'

describe('MinimaxFeatureList', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    useMinimaxStore.setState({
      cliStatus: null,
      installCommands: [],
      error: null,
    })
    commandMocks.getMcodeCliStatus.mockResolvedValue({
      status: 'ok',
      data: {
        installed: false,
        program: null,
        version: null,
        error: 'missing',
      },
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
  })

  it('offers the config, sessions and terminal entries', () => {
    render(<MinimaxFeatureList />)

    expect(
      screen.getByRole('button', { name: /Configuration|配置/ })
    ).toBeInTheDocument()
    expect(
      screen.getByRole('button', { name: /Sessions|会话/ })
    ).toBeInTheDocument()
    expect(
      screen.getByRole('button', { name: /Terminal|终端/ })
    ).toBeInTheDocument()
  })

  it('shows the install commands when mcode is missing and copies them', async () => {
    const user = userEvent.setup({ delay: null })
    render(<MinimaxFeatureList />)

    expect(await screen.findByText(/curl -fsSL x \| bash/)).toBeInTheDocument()

    await user.click(screen.getByText(/curl -fsSL x \| bash/))

    await waitFor(() => {
      expect(writeTextMock).toHaveBeenCalledWith('curl -fsSL x | bash')
    })
    expect(toastMock.success).toHaveBeenCalled()
  })
})
