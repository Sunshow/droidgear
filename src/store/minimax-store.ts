import { create } from 'zustand'
import { devtools } from 'zustand/middleware'
import {
  commands,
  type MinimaxCliStatus,
  type MinimaxConfig,
  type MinimaxConfigStatus,
  type MinimaxInstallCommand,
  type MinimaxProvider,
  type MinimaxProviderTestResult,
  type MinimaxSessionDetail,
  type MinimaxSessionSummary,
} from '@/lib/bindings'

/**
 * The runtime scalars MiniMax Code reads from config.yaml. The backend only
 * accepts these four keys; `null` removes the key from the document.
 */
export type MinimaxRuntimeKey =
  | 'defaultModel'
  | 'defaultModelVariant'
  | 'permissionMode'
  | 'minimaxModelSource'

interface MinimaxState {
  configStatus: MinimaxConfigStatus | null
  config: MinimaxConfig | null
  sessions: MinimaxSessionSummary[]
  sessionDetail: MinimaxSessionDetail | null
  cliStatus: MinimaxCliStatus | null
  installCommands: MinimaxInstallCommand[]
  error: string | null
  isLoading: boolean

  loadConfigStatus: () => Promise<void>
  loadConfig: () => Promise<void>
  loadSessions: () => Promise<void>
  loadSessionDetail: (sessionDir: string) => Promise<void>
  loadCliStatus: () => Promise<void>
  loadInstallCommands: () => Promise<void>
  saveProvider: (
    providerId: string,
    provider: MinimaxProvider
  ) => Promise<boolean>
  deleteProvider: (providerId: string) => Promise<boolean>
  setRuntimeValue: (
    key: MinimaxRuntimeKey,
    value: string | null
  ) => Promise<boolean>
  testProviderModel: (
    providerId: string,
    provider: MinimaxProvider,
    modelId: string
  ) => Promise<MinimaxProviderTestResult | null>
  testSavedProviderModel: (
    providerId: string,
    modelId: string
  ) => Promise<MinimaxProviderTestResult | null>
  setError: (error: string | null) => void
}

export const useMinimaxStore = create<MinimaxState>()(
  devtools(
    (set, get) => ({
      configStatus: null,
      config: null,
      sessions: [],
      sessionDetail: null,
      cliStatus: null,
      installCommands: [],
      error: null,
      isLoading: false,

      loadConfigStatus: async () => {
        try {
          const result = await commands.getMinimaxConfigStatus()
          if (result.status === 'ok') {
            set(
              { configStatus: result.data, error: null },
              undefined,
              'minimax/loadConfigStatus'
            )
          } else {
            set(
              { error: result.error },
              undefined,
              'minimax/loadConfigStatus/error'
            )
          }
        } catch (e) {
          set(
            { error: String(e) },
            undefined,
            'minimax/loadConfigStatus/exception'
          )
        }
      },

      loadConfig: async () => {
        try {
          const result = await commands.readMinimaxConfig()
          if (result.status === 'ok') {
            set(
              { config: result.data, error: null },
              undefined,
              'minimax/loadConfig'
            )
          } else {
            set({ error: result.error }, undefined, 'minimax/loadConfig/error')
          }
        } catch (e) {
          set({ error: String(e) }, undefined, 'minimax/loadConfig/exception')
        }
      },

      loadSessions: async () => {
        try {
          const result = await commands.listMinimaxSessions()
          if (result.status === 'ok') {
            set(
              { sessions: result.data, error: null },
              undefined,
              'minimax/loadSessions'
            )
          } else {
            set(
              { error: result.error },
              undefined,
              'minimax/loadSessions/error'
            )
          }
        } catch (e) {
          set({ error: String(e) }, undefined, 'minimax/loadSessions/exception')
        }
      },

      loadSessionDetail: async (sessionDir: string) => {
        try {
          const result = await commands.getMinimaxSessionDetail(sessionDir)
          if (result.status === 'ok') {
            set(
              { sessionDetail: result.data, error: null },
              undefined,
              'minimax/loadSessionDetail'
            )
          } else {
            set(
              { error: result.error },
              undefined,
              'minimax/loadSessionDetail/error'
            )
          }
        } catch (e) {
          set(
            { error: String(e) },
            undefined,
            'minimax/loadSessionDetail/exception'
          )
        }
      },

      loadCliStatus: async () => {
        try {
          const result = await commands.getMcodeCliStatus()
          if (result.status === 'ok') {
            set(
              { cliStatus: result.data, error: null },
              undefined,
              'minimax/loadCliStatus'
            )
          } else {
            set(
              { error: result.error },
              undefined,
              'minimax/loadCliStatus/error'
            )
          }
        } catch (e) {
          set(
            { error: String(e) },
            undefined,
            'minimax/loadCliStatus/exception'
          )
        }
      },

      loadInstallCommands: async () => {
        try {
          const result = await commands.getMcodeInstallCommands()
          if (result.status === 'ok') {
            set(
              { installCommands: result.data, error: null },
              undefined,
              'minimax/loadInstallCommands'
            )
          } else {
            set(
              { error: result.error },
              undefined,
              'minimax/loadInstallCommands/error'
            )
          }
        } catch (e) {
          set(
            { error: String(e) },
            undefined,
            'minimax/loadInstallCommands/exception'
          )
        }
      },

      saveProvider: async (providerId, provider) => {
        try {
          const result = await commands.saveMinimaxProvider(
            providerId,
            provider
          )
          if (result.status !== 'ok') {
            set(
              { error: result.error },
              undefined,
              'minimax/saveProvider/error'
            )
            return false
          }
          await get().loadConfig()
          await get().loadConfigStatus()
          return true
        } catch (e) {
          set({ error: String(e) }, undefined, 'minimax/saveProvider/exception')
          return false
        }
      },

      deleteProvider: async providerId => {
        try {
          const result = await commands.deleteMinimaxProvider(providerId)
          if (result.status !== 'ok') {
            set(
              { error: result.error },
              undefined,
              'minimax/deleteProvider/error'
            )
            return false
          }
          await get().loadConfig()
          await get().loadConfigStatus()
          return true
        } catch (e) {
          set(
            { error: String(e) },
            undefined,
            'minimax/deleteProvider/exception'
          )
          return false
        }
      },

      setRuntimeValue: async (key, value) => {
        try {
          const result = await commands.setMinimaxRuntimeValue(key, value)
          if (result.status !== 'ok') {
            set(
              { error: result.error },
              undefined,
              'minimax/setRuntimeValue/error'
            )
            return false
          }
          await get().loadConfig()
          return true
        } catch (e) {
          set(
            { error: String(e) },
            undefined,
            'minimax/setRuntimeValue/exception'
          )
          return false
        }
      },

      testProviderModel: async (providerId, provider, modelId) => {
        try {
          const result = await commands.testMinimaxProviderModel(
            providerId,
            provider,
            modelId
          )
          if (result.status === 'ok') {
            return result.data
          }
          set(
            { error: result.error },
            undefined,
            'minimax/testProviderModel/error'
          )
          return null
        } catch (e) {
          set(
            { error: String(e) },
            undefined,
            'minimax/testProviderModel/exception'
          )
          return null
        }
      },

      testSavedProviderModel: async (providerId, modelId) => {
        try {
          const result = await commands.testSavedMinimaxProviderModel(
            providerId,
            modelId
          )
          if (result.status === 'ok') {
            return result.data
          }
          set(
            { error: result.error },
            undefined,
            'minimax/testSavedProviderModel/error'
          )
          return null
        } catch (e) {
          set(
            { error: String(e) },
            undefined,
            'minimax/testSavedProviderModel/exception'
          )
          return null
        }
      },

      setError: error => set({ error }, undefined, 'minimax/setError'),
    }),
    { name: 'minimax-store' }
  )
)
