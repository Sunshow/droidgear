import { create } from 'zustand'
import { devtools, persist } from 'zustand/middleware'
import {
  isCodingAgentId,
  normalizeFavoriteAgentIds,
  type ToolView,
} from '@/lib/coding-agents'
import { logger } from '@/lib/logger'
import { commands } from '@/lib/tauri-bindings'

export type { ToolView } from '@/lib/coding-agents'

type NavigationView = ToolView | 'channels' | 'playground'
export type DroidSubView =
  | 'models'
  | 'settings'
  | 'trusted-folders'
  | 'auth-profiles'
  | 'specs'
  | 'mcp'
  | 'sessions'
  | 'terminal'
  | 'missions'
  | 'legacy-versions'
export type CodexSubView =
  | 'providers'
  | 'auth-profiles'
  | 'sessions'
  | 'terminal'
export type OpenCodeSubView = 'providers' | 'terminal'
export type OpenClawSubView = 'providers' | 'helpers' | 'subagents' | 'terminal'
export type ClaudeSubView = 'settings' | 'terminal'
export type HermesSubView = 'model' | 'sessions' | 'terminal'
export type PiSubView = 'providers' | 'sessions' | 'terminal'
export type OmpSubView = 'config' | 'sessions' | 'terminal'
export type CopilotSubView = 'profiles' | 'terminal'
export type DshSubView = 'desktop' | 'web' | 'sessions' | 'terminal'
export type MinimaxSubView = 'config' | 'sessions' | 'terminal'
export type AntigravitySubView = 'config' | 'mcp' | 'sessions' | 'terminal'
export type ChannelsSubView = 'detail' | 'export-templates'
export type PlaygroundSubView = 'video' | 'image' | 'audio' | 'chat'

export interface PendingUpdate {
  version: string
  body?: string
  channel: 'managed' | 'portable'
  releaseUrl: string
}

interface UIState {
  leftSidebarVisible: boolean
  commandPaletteOpen: boolean
  preferencesOpen: boolean
  currentView: NavigationView
  lastToolView: ToolView
  favoriteAgents: ToolView[]
  droidSubView: DroidSubView
  codexSubView: CodexSubView
  opencodeSubView: OpenCodeSubView
  openclawSubView: OpenClawSubView
  claudeSubView: ClaudeSubView
  hermesSubView: HermesSubView
  piSubView: PiSubView
  ompSubView: OmpSubView
  copilotSubView: CopilotSubView
  dshSubView: DshSubView
  minimaxSubView: MinimaxSubView
  antigravitySubView: AntigravitySubView
  channelsSubView: ChannelsSubView
  playgroundSubView: PlaygroundSubView
  lastSpecExportPath: string | null
  lastSessionExportPath: string | null
  pendingUpdate: PendingUpdate | null
  isUpdateInstalling: boolean
  droidSettingsScrollTarget: string | null
  droidRefreshKey: number
  closeConfirmOpen: boolean

  toggleLeftSidebar: () => void
  setLeftSidebarVisible: (visible: boolean) => void
  toggleCommandPalette: () => void
  setCommandPaletteOpen: (open: boolean) => void
  togglePreferences: () => void
  setPreferencesOpen: (open: boolean) => void
  setCurrentView: (view: NavigationView) => void
  loadFavoriteAgents: () => Promise<void>
  toggleFavoriteAgent: (agent: ToolView) => Promise<void>
  setDroidSubView: (view: DroidSubView) => void
  setCodexSubView: (view: CodexSubView) => void
  setOpenCodeSubView: (view: OpenCodeSubView) => void
  setOpenClawSubView: (view: OpenClawSubView) => void
  setClaudeSubView: (view: ClaudeSubView) => void
  setHermesSubView: (view: HermesSubView) => void
  setPiSubView: (view: PiSubView) => void
  setOmpSubView: (view: OmpSubView) => void
  setCopilotSubView: (view: CopilotSubView) => void
  setDshSubView: (view: DshSubView) => void
  setMinimaxSubView: (view: MinimaxSubView) => void
  setAntigravitySubView: (view: AntigravitySubView) => void
  setChannelsSubView: (view: ChannelsSubView) => void
  setPlaygroundSubView: (view: PlaygroundSubView) => void
  setLastSpecExportPath: (path: string) => void
  setLastSessionExportPath: (path: string) => void
  setPendingUpdate: (update: PendingUpdate | null) => void
  clearPendingUpdate: () => void
  setUpdateInstalling: (installing: boolean) => void
  setDroidSettingsScrollTarget: (target: string | null) => void
  incrementDroidRefreshKey: () => void
  setCloseConfirmOpen: (open: boolean) => void
}

export const useUIStore = create<UIState>()(
  devtools(
    persist(
      (set, get) => ({
        leftSidebarVisible: true,
        commandPaletteOpen: false,
        preferencesOpen: false,
        currentView: 'droid',
        lastToolView: 'droid',
        favoriteAgents: [],
        droidSubView: 'models',
        codexSubView: 'providers',
        opencodeSubView: 'providers',
        openclawSubView: 'providers',
        claudeSubView: 'settings',
        hermesSubView: 'model',
        piSubView: 'providers',
        ompSubView: 'config',
        copilotSubView: 'profiles',
        dshSubView: 'desktop',
        minimaxSubView: 'config',
        antigravitySubView: 'config',
        channelsSubView: 'detail',
        playgroundSubView: 'video',
        lastSpecExportPath: null,
        lastSessionExportPath: null,
        pendingUpdate: null,
        isUpdateInstalling: false,
        droidSettingsScrollTarget: null,
        droidRefreshKey: 0,
        closeConfirmOpen: false,

        toggleLeftSidebar: () =>
          set(
            state => ({ leftSidebarVisible: !state.leftSidebarVisible }),
            undefined,
            'toggleLeftSidebar'
          ),

        setLeftSidebarVisible: visible =>
          set(
            { leftSidebarVisible: visible },
            undefined,
            'setLeftSidebarVisible'
          ),

        toggleCommandPalette: () =>
          set(
            state => ({ commandPaletteOpen: !state.commandPaletteOpen }),
            undefined,
            'toggleCommandPalette'
          ),

        setCommandPaletteOpen: open =>
          set({ commandPaletteOpen: open }, undefined, 'setCommandPaletteOpen'),

        togglePreferences: () =>
          set(
            state => ({ preferencesOpen: !state.preferencesOpen }),
            undefined,
            'togglePreferences'
          ),

        setPreferencesOpen: open =>
          set({ preferencesOpen: open }, undefined, 'setPreferencesOpen'),

        setCurrentView: view =>
          set(
            state => ({
              currentView: view,
              // Reset channelsSubView when leaving channels
              channelsSubView:
                view === 'channels' ? state.channelsSubView : 'detail',
              // Update lastToolView when switching tools
              lastToolView: isCodingAgentId(view) ? view : state.lastToolView,
            }),
            undefined,
            'setCurrentView'
          ),

        loadFavoriteAgents: async () => {
          const result = await commands.getFavoriteAgents()
          if (result.status === 'ok') {
            set(
              { favoriteAgents: normalizeFavoriteAgentIds(result.data) },
              undefined,
              'loadFavoriteAgents'
            )
          } else {
            logger.warn('Failed to load favorite agents', {
              error: result.error,
            })
          }
        },

        toggleFavoriteAgent: async agent => {
          const current = get().favoriteAgents
          const next = current.includes(agent)
            ? current.filter(item => item !== agent)
            : [...current, agent]
          set({ favoriteAgents: next }, undefined, 'toggleFavoriteAgent')

          const result = await commands.saveFavoriteAgents(next)
          if (result.status === 'error') {
            logger.error('Failed to save favorite agents', {
              error: result.error,
            })
          }
        },

        setDroidSubView: view =>
          set({ droidSubView: view }, undefined, 'setDroidSubView'),

        setCodexSubView: view =>
          set({ codexSubView: view }, undefined, 'setCodexSubView'),

        setOpenCodeSubView: view =>
          set({ opencodeSubView: view }, undefined, 'setOpenCodeSubView'),

        setOpenClawSubView: view =>
          set({ openclawSubView: view }, undefined, 'setOpenClawSubView'),

        setClaudeSubView: view =>
          set({ claudeSubView: view }, undefined, 'setClaudeSubView'),

        setHermesSubView: view =>
          set({ hermesSubView: view }, undefined, 'setHermesSubView'),

        setPiSubView: view =>
          set({ piSubView: view }, undefined, 'setPiSubView'),

        setOmpSubView: view =>
          set({ ompSubView: view }, undefined, 'setOmpSubView'),

        setCopilotSubView: view =>
          set({ copilotSubView: view }, undefined, 'setCopilotSubView'),

        setDshSubView: view =>
          set({ dshSubView: view }, undefined, 'setDshSubView'),

        setMinimaxSubView: view =>
          set({ minimaxSubView: view }, undefined, 'setMinimaxSubView'),

        setAntigravitySubView: view =>
          set({ antigravitySubView: view }, undefined, 'setAntigravitySubView'),

        setChannelsSubView: view =>
          set({ channelsSubView: view }, undefined, 'setChannelsSubView'),

        setPlaygroundSubView: view =>
          set({ playgroundSubView: view }, undefined, 'setPlaygroundSubView'),

        setLastSpecExportPath: path =>
          set({ lastSpecExportPath: path }, undefined, 'setLastSpecExportPath'),

        setLastSessionExportPath: path =>
          set(
            { lastSessionExportPath: path },
            undefined,
            'setLastSessionExportPath'
          ),

        setPendingUpdate: update =>
          set({ pendingUpdate: update }, undefined, 'setPendingUpdate'),

        clearPendingUpdate: () =>
          set({ pendingUpdate: null }, undefined, 'clearPendingUpdate'),

        setUpdateInstalling: installing =>
          set(
            { isUpdateInstalling: installing },
            undefined,
            'setUpdateInstalling'
          ),

        setDroidSettingsScrollTarget: target =>
          set(
            { droidSettingsScrollTarget: target },
            undefined,
            'setDroidSettingsScrollTarget'
          ),

        incrementDroidRefreshKey: () =>
          set(
            state => ({ droidRefreshKey: state.droidRefreshKey + 1 }),
            undefined,
            'incrementDroidRefreshKey'
          ),

        setCloseConfirmOpen: open =>
          set({ closeConfirmOpen: open }, undefined, 'setCloseConfirmOpen'),
      }),
      {
        name: 'ui-store',
        partialize: state => ({
          lastSpecExportPath: state.lastSpecExportPath,
          lastSessionExportPath: state.lastSessionExportPath,
          currentView: state.currentView,
          lastToolView: state.lastToolView,
          favoriteAgents: state.favoriteAgents,
          leftSidebarVisible: state.leftSidebarVisible,
        }),
      }
    ),
    {
      name: 'ui-store',
    }
  )
)
