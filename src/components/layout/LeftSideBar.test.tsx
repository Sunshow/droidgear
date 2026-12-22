import { render, screen, within } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { CODING_AGENTS } from '@/lib/coding-agents'
import { useUIStore } from '@/store/ui-store'

const { getFavoriteAgentsMock, saveFavoriteAgentsMock } = vi.hoisted(() => ({
  getFavoriteAgentsMock: vi.fn(),
  saveFavoriteAgentsMock: vi.fn(),
}))

vi.mock('@/lib/tauri-bindings', () => ({
  commands: {
    getFavoriteAgents: getFavoriteAgentsMock,
    saveFavoriteAgents: saveFavoriteAgentsMock,
  },
}))

vi.mock('@/components/droid/DroidFeatureList', () => ({
  DroidFeatureList: () => <div data-testid="droid-features" />,
}))

vi.mock('@/components/claude/ClaudeFeatureList', () => ({
  ClaudeFeatureList: () => <div data-testid="claude-features" />,
}))

vi.mock('@/components/antigravity/AntigravityFeatureList', () => ({
  AntigravityFeatureList: () => <div data-testid="antigravity-features" />,
}))

vi.mock('@/components/channels/ChannelDialog', () => ({
  ChannelDialog: () => null,
}))

import { LeftSideBar } from './LeftSideBar'

describe('LeftSideBar coding agent switcher', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    getFavoriteAgentsMock.mockResolvedValue({ status: 'ok', data: [] })
    saveFavoriteAgentsMock.mockResolvedValue({ status: 'ok', data: null })
    useUIStore.setState({
      currentView: 'droid',
      lastToolView: 'droid',
      favoriteAgents: [],
    })
  })

  it('renders official brand icons for all 12 coding agents in the dropdown', async () => {
    const user = userEvent.setup()
    render(<LeftSideBar />)

    const trigger = screen.getByRole('button', { name: /droid/i })
    expect(
      trigger.querySelector('[data-agent-icon="droid"]')
    ).toBeInTheDocument()

    await user.click(trigger)
    const menu = await screen.findByRole('menu')

    for (const agent of CODING_AGENTS) {
      expect(
        menu.querySelector(`[data-agent-icon="${agent.id}"]`)
      ).toBeInTheDocument()
    }
  })

  it('pins favorited agents to the top in FIFO order without closing the menu or switching views', async () => {
    const user = userEvent.setup()
    render(<LeftSideBar />)

    await user.click(screen.getByRole('button', { name: /droid/i }))
    const menu = await screen.findByRole('menu')

    // Pin Antigravity first, then Claude
    const pinAntigravity = within(menu).getByRole('button', {
      name: /pin antigravity to top|收藏并置顶 antigravity/i,
    })
    await user.click(pinAntigravity)

    // Menu must remain open and current view must still be 'droid'
    expect(screen.getByRole('menu')).toBeInTheDocument()
    expect(useUIStore.getState().currentView).toBe('droid')
    expect(saveFavoriteAgentsMock).toHaveBeenLastCalledWith(['antigravity'])

    const pinClaude = within(screen.getByRole('menu')).getByRole('button', {
      name: /pin claude to top|收藏并置顶 claude/i,
    })
    await user.click(pinClaude)
    expect(saveFavoriteAgentsMock).toHaveBeenLastCalledWith([
      'antigravity',
      'claude',
    ])

    // Verify FIFO order at the top of the menu
    const items = within(screen.getByRole('menu')).getAllByRole('menuitem')
    expect(items[0]).toHaveTextContent('Antigravity')
    expect(items[1]).toHaveTextContent('Claude')
    expect(items[2]).toHaveTextContent('Droid')

    // Unpin Antigravity and verify Claude moves to position 0
    const unpinAntigravity = within(screen.getByRole('menu')).getByRole(
      'button',
      {
        name: /unpin antigravity|取消置顶 antigravity/i,
      }
    )
    await user.click(unpinAntigravity)
    expect(saveFavoriteAgentsMock).toHaveBeenLastCalledWith(['claude'])

    const updatedItems = within(screen.getByRole('menu')).getAllByRole(
      'menuitem'
    )
    expect(updatedItems[0]).toHaveTextContent('Claude')
    expect(updatedItems[1]).toHaveTextContent('Droid')
  })
})
