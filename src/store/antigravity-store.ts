import { create } from 'zustand'
import { devtools } from 'zustand/middleware'
import {
  commands,
  type AntigravityCliSettings,
  type AntigravityCliStatus,
  type AntigravityConfigSnapshot,
  type AntigravityConfigStatus,
  type AntigravityDesktopUserSettings,
  type AntigravityInstallCommand,
  type AntigravityMcpServer,
  type AntigravityModelOption,
  type AntigravityQuotaUsage,
} from '@/lib/bindings'

interface AntigravityState {
  configStatus: AntigravityConfigStatus | null
  config: AntigravityConfigSnapshot | null
  mcpServers: AntigravityMcpServer[]
  cliStatus: AntigravityCliStatus | null
  installCommands: AntigravityInstallCommand[]
  models: AntigravityModelOption[]
  quota: AntigravityQuotaUsage | null
  isLoading: boolean
  isSaving: boolean
  isLoadingModels: boolean
  isLoadingQuota: boolean
  error: string | null
  quotaError: string | null

  loadConfigStatus: () => Promise<void>
  loadConfig: () => Promise<void>
  loadMcpServers: () => Promise<void>
  loadCliStatus: () => Promise<void>
  loadInstallCommands: () => Promise<void>
  loadModels: () => Promise<void>
  loadQuota: () => Promise<void>
  saveCliSettings: (settings: AntigravityCliSettings) => Promise<boolean>
  addTrustedWorkspace: (path: string) => Promise<boolean>
  removeTrustedWorkspace: (path: string) => Promise<boolean>
  saveDesktopSettings: (
    settings: AntigravityDesktopUserSettings
  ) => Promise<boolean>
  saveMcpServer: (server: AntigravityMcpServer) => Promise<boolean>
  toggleMcpServer: (name: string, disabled: boolean) => Promise<boolean>
  deleteMcpServer: (name: string) => Promise<boolean>
  setError: (error: string | null) => void
}

export const useAntigravityStore = create<AntigravityState>()(
  devtools(
    (set, get) => ({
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

      loadConfigStatus: async () => {
        try {
          const result = await commands.getAntigravityConfigStatus()
          if (result.status === 'ok') {
            set(
              { configStatus: result.data, error: null },
              undefined,
              'antigravity/loadConfigStatus'
            )
          } else {
            set(
              { error: result.error },
              undefined,
              'antigravity/loadConfigStatus/error'
            )
          }
        } catch (e) {
          set(
            { error: String(e) },
            undefined,
            'antigravity/loadConfigStatus/exception'
          )
        }
      },

      loadConfig: async () => {
        set({ isLoading: true }, undefined, 'antigravity/loadConfig/start')
        try {
          const result = await commands.readAntigravityConfig()
          if (result.status === 'ok') {
            set(
              { config: result.data, error: null, isLoading: false },
              undefined,
              'antigravity/loadConfig'
            )
          } else {
            set(
              { error: result.error, isLoading: false },
              undefined,
              'antigravity/loadConfig/error'
            )
          }
        } catch (e) {
          set(
            { error: String(e), isLoading: false },
            undefined,
            'antigravity/loadConfig/exception'
          )
        }
      },

      loadMcpServers: async () => {
        try {
          const result = await commands.loadAntigravityMcpServers()
          if (result.status === 'ok') {
            set(
              { mcpServers: result.data, error: null },
              undefined,
              'antigravity/loadMcpServers'
            )
          } else {
            set(
              { error: result.error },
              undefined,
              'antigravity/loadMcpServers/error'
            )
          }
        } catch (e) {
          set(
            { error: String(e) },
            undefined,
            'antigravity/loadMcpServers/exception'
          )
        }
      },

      loadCliStatus: async () => {
        try {
          const result = await commands.getAgyCliStatus()
          if (result.status === 'ok') {
            set(
              { cliStatus: result.data },
              undefined,
              'antigravity/loadCliStatus'
            )
          }
        } catch (e) {
          set(
            { error: String(e) },
            undefined,
            'antigravity/loadCliStatus/exception'
          )
        }
      },

      loadInstallCommands: async () => {
        try {
          const result = await commands.getAgyInstallCommands()
          if (result.status === 'ok') {
            set(
              { installCommands: result.data },
              undefined,
              'antigravity/loadInstallCommands'
            )
          }
        } catch {
          // Non-fatal
        }
      },

      loadModels: async () => {
        if (get().isLoadingModels) return
        set(
          { isLoadingModels: true },
          undefined,
          'antigravity/loadModels/start'
        )
        try {
          const result = await commands.listAgyModels()
          if (result.status === 'ok') {
            set(
              { models: result.data, isLoadingModels: false },
              undefined,
              'antigravity/loadModels'
            )
          } else {
            set(
              { isLoadingModels: false },
              undefined,
              'antigravity/loadModels/error'
            )
          }
        } catch {
          set(
            { isLoadingModels: false },
            undefined,
            'antigravity/loadModels/exception'
          )
        }
      },

      loadQuota: async () => {
        if (get().isLoadingQuota) return
        set(
          { isLoadingQuota: true, quotaError: null },
          undefined,
          'antigravity/loadQuota/start'
        )
        try {
          const result = await commands.getAgyQuotaUsage()
          if (result.status === 'ok') {
            set(
              {
                quota: result.data,
                isLoadingQuota: false,
                quotaError: null,
              },
              undefined,
              'antigravity/loadQuota'
            )
          } else {
            set(
              { isLoadingQuota: false, quotaError: result.error },
              undefined,
              'antigravity/loadQuota/error'
            )
          }
        } catch (e) {
          set(
            { isLoadingQuota: false, quotaError: String(e) },
            undefined,
            'antigravity/loadQuota/exception'
          )
        }
      },

      saveCliSettings: async settings => {
        set({ isSaving: true }, undefined, 'antigravity/saveCliSettings/start')
        try {
          const result = await commands.saveAntigravityCliSettings(settings)
          if (result.status === 'ok') {
            await Promise.all([get().loadConfig(), get().loadConfigStatus()])
            set(
              { isSaving: false, error: null },
              undefined,
              'antigravity/saveCliSettings'
            )
            return true
          }
          set(
            { isSaving: false, error: result.error },
            undefined,
            'antigravity/saveCliSettings/error'
          )
          return false
        } catch (e) {
          set(
            { isSaving: false, error: String(e) },
            undefined,
            'antigravity/saveCliSettings/exception'
          )
          return false
        }
      },

      addTrustedWorkspace: async path => {
        try {
          const result = await commands.addAntigravityTrustedWorkspace(path)
          if (result.status === 'ok') {
            await Promise.all([get().loadConfig(), get().loadConfigStatus()])
            return true
          }
          set(
            { error: result.error },
            undefined,
            'antigravity/addTrustedWorkspace/error'
          )
          return false
        } catch (e) {
          set(
            { error: String(e) },
            undefined,
            'antigravity/addTrustedWorkspace/exception'
          )
          return false
        }
      },

      removeTrustedWorkspace: async path => {
        try {
          const result = await commands.removeAntigravityTrustedWorkspace(path)
          if (result.status === 'ok') {
            await Promise.all([get().loadConfig(), get().loadConfigStatus()])
            return true
          }
          set(
            { error: result.error },
            undefined,
            'antigravity/removeTrustedWorkspace/error'
          )
          return false
        } catch (e) {
          set(
            { error: String(e) },
            undefined,
            'antigravity/removeTrustedWorkspace/exception'
          )
          return false
        }
      },

      saveDesktopSettings: async settings => {
        set(
          { isSaving: true },
          undefined,
          'antigravity/saveDesktopSettings/start'
        )
        try {
          const result = await commands.saveAntigravityDesktopSettings(settings)
          if (result.status === 'ok') {
            await Promise.all([get().loadConfig(), get().loadConfigStatus()])
            set(
              { isSaving: false, error: null },
              undefined,
              'antigravity/saveDesktopSettings'
            )
            return true
          }
          set(
            { isSaving: false, error: result.error },
            undefined,
            'antigravity/saveDesktopSettings/error'
          )
          return false
        } catch (e) {
          set(
            { isSaving: false, error: String(e) },
            undefined,
            'antigravity/saveDesktopSettings/exception'
          )
          return false
        }
      },

      saveMcpServer: async server => {
        try {
          const result = await commands.saveAntigravityMcpServer(server)
          if (result.status === 'ok') {
            await Promise.all([
              get().loadMcpServers(),
              get().loadConfigStatus(),
            ])
            return true
          }
          set(
            { error: result.error },
            undefined,
            'antigravity/saveMcpServer/error'
          )
          return false
        } catch (e) {
          set(
            { error: String(e) },
            undefined,
            'antigravity/saveMcpServer/exception'
          )
          return false
        }
      },

      toggleMcpServer: async (name, disabled) => {
        try {
          const result = await commands.toggleAntigravityMcpServer(
            name,
            disabled
          )
          if (result.status === 'ok') {
            await get().loadMcpServers()
            return true
          }
          set(
            { error: result.error },
            undefined,
            'antigravity/toggleMcpServer/error'
          )
          return false
        } catch (e) {
          set(
            { error: String(e) },
            undefined,
            'antigravity/toggleMcpServer/exception'
          )
          return false
        }
      },

      deleteMcpServer: async name => {
        try {
          const result = await commands.deleteAntigravityMcpServer(name)
          if (result.status === 'ok') {
            await Promise.all([
              get().loadMcpServers(),
              get().loadConfigStatus(),
            ])
            return true
          }
          set(
            { error: result.error },
            undefined,
            'antigravity/deleteMcpServer/error'
          )
          return false
        } catch (e) {
          set(
            { error: String(e) },
            undefined,
            'antigravity/deleteMcpServer/exception'
          )
          return false
        }
      },

      setError: error => set({ error }, undefined, 'antigravity/setError'),
    }),
    { name: 'antigravity-store' }
  )
)
