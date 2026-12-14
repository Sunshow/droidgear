import { beforeEach, describe, expect, it, vi } from 'vitest'
import userEvent from '@testing-library/user-event'

const { commandMocks, toastMock } = vi.hoisted(() => {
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
    commandMocks: {
      getPiSubscriptionsStatus: vi.fn(),
      checkPiSubscriptionAuth: vi.fn(),
      savePiSubscriptionApiKey: vi.fn(),
      logoutPiSubscription: vi.fn(),
      getPiSubscriptionLoginPlan: vi.fn(),
      launchPiSubscriptionLogin: vi.fn(),
      listPiSubscriptionModels: vi.fn(),
      testPiSubscriptionConnection: vi.fn(),
      getPiSubscriptionOverlayPreset: vi.fn(),
      getPiConfigStatus: vi.fn(),
      readPiSettings: vi.fn(),
      readPiCurrentConfig: vi.fn(),
      listPiStartupOptions: vi.fn(),
      savePiSettings: vi.fn(),
      savePiProfile: vi.fn(),
      listPiProfiles: vi.fn(),
    },
  }
})

vi.mock('@/lib/bindings', () => ({
  commands: commandMocks,
}))

vi.mock('sonner', () => ({
  toast: toastMock,
}))

import { render, screen, waitFor, within } from '@/test/test-utils'
import { usePiStore } from '@/store/pi-store'
import { useTerminalStore } from '@/store/terminal-store'
import { useUIStore } from '@/store/ui-store'
import { PiSubscriptionsSection } from './PiSubscriptionsSection'
import type { PiSubscriptionsStatus } from '@/lib/bindings'

vi.stubGlobal(
  'ResizeObserver',
  class ResizeObserver {
    observe = vi.fn()
    unobserve = vi.fn()
    disconnect = vi.fn()
  }
)

const sampleCatalog: PiSubscriptionsStatus['catalog'] = [
  {
    providerId: 'google-ai-ultra',
    familyId: 'google-ai-ultra',
    name: 'Google AI Ultra plan',
    variantLabel: null,
    authKind: 'oauth',
    loginFlow: 'browser',
    supportsNoBrowser: true,
    envVars: [],
    defaultModel: 'gemini-4-hydrogen',
    builtinModels: [
      'gemini-4-hydrogen',
      'gemini-4-neon',
      'gemini-4-carbon',
      'gemini-3.5-flash-lite',
    ],
    minPiVersion: '1.9.0',
    keyPrefixHint: null,
    guideUrl: 'https://ai.dev/connect',
    termsUrl: 'https://ai.google.dev/gemini-api/terms#unpaid-services',
    expiryHintKey: 'sevenDays',
  },
  {
    providerId: 'zai',
    familyId: 'zai',
    name: 'Z.AI GLM Coding Plan',
    variantLabel: 'Global',
    authKind: 'apiKey',
    loginFlow: 'apiKey',
    supportsNoBrowser: false,
    envVars: ['ZAI_API_KEY'],
    defaultModel: 'glm-5.3',
    builtinModels: ['glm-5.3'],
    minPiVersion: null,
    keyPrefixHint: null,
    guideUrl: null,
    termsUrl: null,
    expiryHintKey: null,
  },
]

function buildStatus(
  overrides?: Partial<PiSubscriptionsStatus>
): PiSubscriptionsStatus {
  return {
    authPath: '/home/test/.pi/agent/auth.json',
    authExists: true,
    authParseError: null,
    cli: {
      installed: true,
      program: '/usr/local/bin/pi',
      version: '1.10.0',
      supportsGoogleAiUltra: true,
      error: null,
    },
    catalog: sampleCatalog,
    items: [
      {
        providerId: 'google-ai-ultra',
        state: 'connectedOauth',
        storedType: 'oauth',
        activeEnvVar: null,
        accessExpiresAt: Date.now() + 3_600_000,
        hasRefreshToken: true,
        hasDpopKey: true,
        accountModelsCount: null,
        availableModels: [
          'gemini-4-hydrogen',
          'gemini-4-neon',
          'gemini-4-carbon',
          'gemini-3.5-flash-lite',
        ],
        liveOverlayConfigured: false,
        cliSupported: true,
        error: null,
      },
      {
        providerId: 'zai',
        state: 'notConfigured',
        storedType: null,
        activeEnvVar: null,
        accessExpiresAt: null,
        hasRefreshToken: false,
        hasDpopKey: false,
        accountModelsCount: null,
        availableModels: ['glm-5.3'],
        liveOverlayConfigured: false,
        cliSupported: true,
        error: null,
      },
    ],
    ...overrides,
  }
}

describe('PiSubscriptionsSection', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    const status = buildStatus()
    usePiStore.setState({
      subscriptionsStatus: status,
      isLoadingSubscriptions: false,
      error: null,
      settings: {
        defaultProvider: null,
        defaultModel: null,
        defaultThinkingLevel: null,
        settingsExists: false,
        settingsPath: '/home/test/.pi/agent/settings.json',
      },
      currentProfile: {
        id: 'p1',
        name: 'Default',
        description: null,
        createdAt: '2026-01-01T00:00:00Z',
        updatedAt: '2026-01-01T00:00:00Z',
        providers: {},
      },
    })
    commandMocks.getPiSubscriptionsStatus.mockResolvedValue({
      status: 'ok',
      data: status,
    })
    commandMocks.getPiConfigStatus.mockResolvedValue({
      status: 'ok',
      data: {
        configExists: true,
        configPath: '/home/test/.pi/agent/models.json',
        authExists: true,
        authPath: '/home/test/.pi/agent/auth.json',
      },
    })
    commandMocks.readPiSettings.mockResolvedValue({
      status: 'ok',
      data: {
        defaultProvider: null,
        defaultModel: null,
        defaultThinkingLevel: null,
        settingsExists: false,
        settingsPath: '/home/test/.pi/agent/settings.json',
      },
    })
    commandMocks.readPiCurrentConfig.mockResolvedValue({
      status: 'ok',
      data: { providers: {} },
    })
    commandMocks.listPiStartupOptions.mockResolvedValue({
      status: 'ok',
      data: { providers: ['google-ai-ultra'], models: {} },
    })
    commandMocks.savePiSettings.mockResolvedValue({ status: 'ok', data: null })
    commandMocks.checkPiSubscriptionAuth.mockResolvedValue({
      status: 'ok',
      data: {
        providerId: 'google-ai-ultra',
        status: 'ready',
        authType: 'oauth',
        reason: null,
        message: 'Google AI Ultra plan is connected (OAuth).',
      },
    })
    commandMocks.testPiSubscriptionConnection.mockResolvedValue({
      status: 'ok',
      data: {
        success: true,
        providerId: 'google-ai-ultra',
        modelId: 'gemini-4-hydrogen',
        latencyMs: 320,
        responseText: 'OK',
      },
    })
    commandMocks.logoutPiSubscription.mockResolvedValue({
      status: 'ok',
      data: null,
    })
    commandMocks.getPiSubscriptionLoginPlan.mockResolvedValue({
      status: 'ok',
      data: {
        providerId: 'google-ai-ultra',
        program: '/usr/local/bin/pi',
        args: ['auth', 'login', 'google-ai-ultra'],
        command: '/usr/local/bin/pi auth login google-ai-ultra',
        env: { PI_CODING_AGENT_DIR: '/home/test/.pi/agent' },
      },
    })
    commandMocks.savePiSubscriptionApiKey.mockResolvedValue({
      status: 'ok',
      data: null,
    })
  })

  it('verifies auth, tests connection, sets default model, and logs out google-ai-ultra', async () => {
    const user = userEvent.setup({ delay: null })
    render(<PiSubscriptionsSection onEditOverlay={vi.fn()} />)

    expect(screen.getByText('Google AI Ultra plan')).toBeInTheDocument()
    expect(screen.getByText('google-ai-ultra')).toBeInTheDocument()

    await user.click(
      screen.getByRole('button', {
        name: /Verify \/ Refresh Credentials|验证 \/ 刷新凭据/i,
      })
    )
    await waitFor(() =>
      expect(commandMocks.checkPiSubscriptionAuth).toHaveBeenCalledWith(
        'google-ai-ultra'
      )
    )

    await user.click(screen.getByRole('button', { name: 'Test Connection' }))
    await waitFor(() =>
      expect(commandMocks.testPiSubscriptionConnection).toHaveBeenCalledWith(
        'google-ai-ultra',
        'gemini-4-hydrogen'
      )
    )

    await user.click(
      screen.getByRole('button', { name: /Set as Default|设为默认模型/i })
    )
    await waitFor(() =>
      expect(commandMocks.savePiSettings).toHaveBeenCalledWith({
        defaultProvider: 'google-ai-ultra',
        defaultModel: 'gemini-4-hydrogen',
        defaultThinkingLevel: null,
      })
    )

    await user.click(screen.getByRole('button', { name: /Sign Out|退出登录/i }))
    const alert = await screen.findByRole('alertdialog')
    await user.click(
      within(alert).getByRole('button', { name: /Sign Out|退出登录/i })
    )
    await waitFor(() =>
      expect(commandMocks.logoutPiSubscription).toHaveBeenCalledWith(
        'google-ai-ultra'
      )
    )
  })

  it('launches pi auth login in built-in terminal from quick-start when unconfigured', async () => {
    const emptyStatus = buildStatus({
      authExists: false,
      items: buildStatus().items.map(item => ({
        ...item,
        state: 'notConfigured' as const,
        storedType: null,
      })),
    })
    usePiStore.setState({ subscriptionsStatus: emptyStatus })

    const createTerminalSpy = vi.fn().mockReturnValue('term-1')
    useTerminalStore.setState({ createTerminal: createTerminalSpy })
    const setCurrentViewSpy = vi.fn()
    const setPiSubViewSpy = vi.fn()
    useUIStore.setState({
      setCurrentView: setCurrentViewSpy,
      setPiSubView: setPiSubViewSpy,
    })

    const user = userEvent.setup({ delay: null })
    render(<PiSubscriptionsSection onEditOverlay={vi.fn()} />)

    await user.click(
      screen.getByRole('button', { name: /Google AI Ultra plan/i })
    )
    const dialog = await screen.findByRole('dialog')
    await user.click(
      within(dialog).getByRole('button', {
        name: /Sign in in Built-in Terminal|在内置终端登录/i,
      })
    )

    await waitFor(() =>
      expect(commandMocks.getPiSubscriptionLoginPlan).toHaveBeenCalledWith(
        'google-ai-ultra',
        false,
        false
      )
    )
    expect(setCurrentViewSpy).toHaveBeenCalledWith('pi')
    expect(setPiSubViewSpy).toHaveBeenCalledWith('terminal')
    expect(createTerminalSpy).toHaveBeenCalledWith(
      'pi-google-ai-ultra',
      undefined,
      expect.objectContaining({
        prefillCommand: '/usr/local/bin/pi auth login google-ai-ultra',
        autoExecute: true,
        env: { PI_CODING_AGENT_DIR: '/home/test/.pi/agent' },
      })
    )
  })

  it('disables Google AI Ultra OAuth sign-in when Pi CLI is older than 1.9.0', async () => {
    const oldStatus = buildStatus({
      cli: {
        installed: true,
        program: '/usr/local/bin/pi',
        version: '1.8.0',
        supportsGoogleAiUltra: false,
        error: null,
      },
      items: buildStatus().items.map(item => ({
        ...item,
        state: 'notConfigured' as const,
        storedType: null,
        cliSupported: item.providerId !== 'google-ai-ultra',
      })),
    })
    usePiStore.setState({ subscriptionsStatus: oldStatus })

    const user = userEvent.setup({ delay: null })
    render(<PiSubscriptionsSection onEditOverlay={vi.fn()} />)

    await user.click(
      screen.getByRole('button', { name: /Google AI Ultra plan/i })
    )
    const dialog = await screen.findByRole('dialog')
    expect(
      within(dialog).getByRole('button', {
        name: /Sign in in Built-in Terminal|在内置终端登录/i,
      })
    ).toBeDisabled()
    expect(within(dialog).getByText(/1\.8\.0/)).toBeInTheDocument()
  })
})
