import { useEffect, useState } from 'react'
import { useTranslation } from 'react-i18next'
import { Server, ChevronDown, Check, FlaskConical, Star } from 'lucide-react'
import { cn } from '@/lib/utils'
import {
  getCodingAgentMeta,
  partitionCodingAgents,
  type CodingAgentMeta,
} from '@/lib/coding-agents'
import { AgentIcon } from '@/components/icons/AgentIcon'
import { ActionButton } from '@/components/ui/action-button'
import { ActionDropdownMenuItem } from '@/components/ui/action-dropdown-menu-item'
import {
  AlertDialog,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from '@/components/ui/alert-dialog'
import { Button } from '@/components/ui/button'
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuLabel,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from '@/components/ui/dropdown-menu'
// Import directly from individual files (not barrel indexes) so that page
// components re-exported by those barrels don't end up in the main chunk.
// MainWindowContent uses React.lazy() for page components and needs clean
// dynamic import boundaries.
import { ChannelList } from '@/components/channels/ChannelList'
import { ChannelDialog } from '@/components/channels/ChannelDialog'
import { DroidFeatureList } from '@/components/droid/DroidFeatureList'
import { OpenCodeFeatureList } from '@/components/opencode/OpenCodeFeatureList'
import { CodexFeatureList } from '@/components/codex/CodexFeatureList'
import { ClaudeFeatureList } from '@/components/claude/ClaudeFeatureList'
import { OpenClawFeatureList } from '@/components/openclaw/OpenClawFeatureList'
import { HermesFeatureList } from '@/components/hermes/HermesFeatureList'
import { PiFeatureList } from '@/components/pi/PiFeatureList'
import { OmpFeatureList } from '@/components/omp/OmpFeatureList'
import { CopilotFeatureList } from '@/components/copilot/CopilotFeatureList'
import { DshFeatureList } from '@/components/dsh/DshFeatureList'
import { MinimaxFeatureList } from '@/components/minimax/MinimaxFeatureList'
import { AntigravityFeatureList } from '@/components/antigravity/AntigravityFeatureList'
import { PlaygroundFeatureList } from '@/components/playground/PlaygroundFeatureList'
import { useUIStore } from '@/store/ui-store'
import { useChannelStore } from '@/store/channel-store'
import { useModelStore } from '@/store/model-store'
import { isActiveVideoTask, usePlaygroundStore } from '@/store/playground-store'
import {
  isRunningImageTask,
  useImagePlaygroundStore,
} from '@/store/image-playground-store'
import {
  isRunningAudioTask,
  useAudioPlaygroundStore,
} from '@/store/audio-playground-store'
import { useChatPlaygroundStore } from '@/store/chat-playground-store'
import type { Channel } from '@/lib/bindings'
import { saveChannelAuth } from '@/lib/channel-utils'

type NavigationView =
  | 'droid'
  | 'channels'
  | 'opencode'
  | 'codex'
  | 'claude'
  | 'openclaw'
  | 'hermes'
  | 'pi'
  | 'omp'
  | 'copilot'
  | 'dsh'
  | 'minimax'
  | 'antigravity'
  | 'playground'

interface LeftSideBarProps {
  children?: React.ReactNode
  className?: string
}

export function LeftSideBar({ children, className }: LeftSideBarProps) {
  const { t } = useTranslation()
  const currentView = useUIStore(state => state.currentView)
  const setCurrentView = useUIStore(state => state.setCurrentView)
  const addChannel = useChannelStore(state => state.addChannel)
  const saveChannels = useChannelStore(state => state.saveChannels)
  const channels = useChannelStore(state => state.channels)
  const selectChannel = useChannelStore(state => state.selectChannel)
  const channelHasChanges = useChannelStore(state => state.hasChanges)
  const modelHasChanges = useModelStore(state => state.hasChanges)
  const videoPlaygroundActiveCount = usePlaygroundStore(
    state => state.videoTasks.filter(isActiveVideoTask).length
  )
  const imagePlaygroundActiveCount = useImagePlaygroundStore(
    state => state.imageTasks.filter(isRunningImageTask).length
  )
  const audioPlaygroundActiveCount = useAudioPlaygroundStore(
    state => state.audioTasks.filter(isRunningAudioTask).length
  )
  const chatPlaygroundActiveCount = useChatPlaygroundStore(
    state => Object.keys(state.activeRequests).length
  )
  const playgroundActiveCount =
    videoPlaygroundActiveCount +
    imagePlaygroundActiveCount +
    audioPlaygroundActiveCount +
    chatPlaygroundActiveCount

  const [channelDialogOpen, setChannelDialogOpen] = useState(false)
  const [editingChannel, setEditingChannel] = useState<Channel | undefined>()
  const [pendingView, setPendingView] = useState<NavigationView | null>(null)
  const [dropdownOpen, setDropdownOpen] = useState(false)

  // Get lastToolView & favoriteAgents from store
  const lastToolView = useUIStore(state => state.lastToolView)
  const favoriteAgents = useUIStore(state => state.favoriteAgents)
  const loadFavoriteAgents = useUIStore(state => state.loadFavoriteAgents)
  const toggleFavoriteAgent = useUIStore(state => state.toggleFavoriteAgent)

  useEffect(() => {
    void loadFavoriteAgents()
  }, [loadFavoriteAgents])

  const activeAgent = getCodingAgentMeta(lastToolView)
  const { favorites: favoriteAgentItems, others: otherAgentItems } =
    partitionCodingAgents(favoriteAgents)

  // Shared content for tool button
  const toolButtonContent = (
    <>
      <AgentIcon agent={activeAgent.id} className="mr-2 size-4" />
      <span className="truncate">{t(activeAgent.labelKey)}</span>
      <ChevronDown className="ml-1 size-3 shrink-0 opacity-70" />
    </>
  )

  const renderAgentMenuItem = (agent: CodingAgentMeta, isFavorite: boolean) => {
    const isSelected = lastToolView === agent.id
    const agentLabel = t(agent.labelKey)
    const starLabel = t(
      isFavorite ? 'sidebar.unfavoriteAgent' : 'sidebar.favoriteAgent',
      { name: agentLabel }
    )

    return (
      <ActionDropdownMenuItem
        key={agent.id}
        onClick={() => {
          handleViewChange(agent.id)
          setDropdownOpen(false)
        }}
        onSelect={() => {
          handleViewChange(agent.id)
          setDropdownOpen(false)
        }}
        className={cn(
          'group/agent flex items-center gap-2.5 rounded-md px-2 py-1.5',
          isSelected && 'bg-accent/50 font-medium text-foreground'
        )}
      >
        <AgentIcon agent={agent.id} />
        <span className="flex-1 truncate">{agentLabel}</span>
        <span className="ml-auto flex items-center gap-1">
          {isSelected && <Check className="size-3.5 shrink-0 text-primary" />}
          <button
            type="button"
            aria-label={starLabel}
            title={starLabel}
            aria-pressed={isFavorite}
            onPointerDown={e => {
              e.stopPropagation()
            }}
            onPointerUp={e => {
              e.stopPropagation()
            }}
            onMouseDown={e => {
              e.preventDefault()
              e.stopPropagation()
              void toggleFavoriteAgent(agent.id)
            }}
            onClick={e => {
              e.preventDefault()
              e.stopPropagation()
            }}
            onKeyDown={e => {
              if (e.key === 'Enter' || e.key === ' ') {
                e.preventDefault()
                e.stopPropagation()
                void toggleFavoriteAgent(agent.id)
              }
            }}
            className={cn(
              'pointer-events-auto -mr-0.5 flex size-5 shrink-0 items-center justify-center rounded transition-all',
              isFavorite
                ? 'text-amber-500 opacity-100 hover:bg-amber-500/15 dark:text-amber-400'
                : 'text-muted-foreground/50 opacity-0 group-hover/agent:opacity-100 group-data-[highlighted]/agent:opacity-100 focus-visible:opacity-100 hover:bg-muted hover:text-amber-500'
            )}
          >
            <Star
              className={cn(
                'size-3.5',
                isFavorite
                  ? 'fill-current text-amber-500 dark:text-amber-400'
                  : 'text-current'
              )}
            />
          </button>
        </span>
      </ActionDropdownMenuItem>
    )
  }

  const handleViewChange = (view: NavigationView) => {
    if (view === currentView) return

    // Check if current view has unsaved changes
    const hasUnsavedChanges =
      (currentView === 'droid' && modelHasChanges) ||
      (currentView === 'channels' && channelHasChanges)

    if (hasUnsavedChanges) {
      setPendingView(view)
    } else {
      setCurrentView(view)
    }
  }

  const handleSaveAndSwitch = async () => {
    if (currentView === 'droid') {
      await useModelStore.getState().saveModels()
    } else if (currentView === 'channels') {
      await useChannelStore.getState().saveChannels()
    }
    if (pendingView) {
      setCurrentView(pendingView)
      setPendingView(null)
    }
  }

  const handleDiscardAndSwitch = () => {
    if (currentView === 'droid') {
      useModelStore.getState().resetChanges()
    } else if (currentView === 'channels') {
      useChannelStore.getState().resetChanges()
    }
    if (pendingView) {
      setCurrentView(pendingView)
      setPendingView(null)
    }
  }

  const handleAddChannel = () => {
    setEditingChannel(undefined)
    setChannelDialogOpen(true)
  }

  const handleSaveChannel = async (
    channel: Channel,
    username: string,
    password: string
  ) => {
    const authResult = await saveChannelAuth(
      channel.id,
      channel.type,
      username,
      password
    )
    if (!authResult.ok) {
      console.error('Failed to save channel auth:', authResult.error)
      return
    }

    // Check if this is an edit or new channel
    const existingIndex = channels.findIndex(c => c.id === channel.id)
    if (existingIndex >= 0) {
      useChannelStore.getState().updateChannel(channel.id, channel)
    } else {
      addChannel(channel)
    }

    await saveChannels()
    selectChannel(channel.id)
    setCurrentView('channels')
  }

  return (
    <div
      className={cn('flex h-full flex-col border-r bg-background', className)}
    >
      {/* Navigation Tabs */}
      <div className="flex items-center gap-1 p-2 border-b">
        <ActionButton
          variant={currentView === 'channels' ? 'secondary' : 'ghost'}
          size="sm"
          className="flex-1"
          onClick={() => handleViewChange('channels')}
        >
          <Server className="h-4 w-4 mr-2" />
          {t('sidebar.channels')}
        </ActionButton>

        {/* Droid/OpenCode Switcher - conditional rendering based on current view */}
        {currentView === 'channels' || currentView === 'playground' ? (
          // Simple button outside tool views - direct switch to lastToolView
          <ActionButton
            variant="ghost"
            size="sm"
            className="flex-1"
            onClick={() => handleViewChange(lastToolView)}
          >
            {toolButtonContent}
          </ActionButton>
        ) : (
          // Dropdown menu when in Droid/OpenCode - allow switching between tools
          <DropdownMenu open={dropdownOpen} onOpenChange={setDropdownOpen}>
            <DropdownMenuTrigger asChild>
              <ActionButton variant="secondary" size="sm" className="flex-1">
                {toolButtonContent}
              </ActionButton>
            </DropdownMenuTrigger>
            <DropdownMenuContent
              align="start"
              className="w-52 p-1.5"
              onCloseAutoFocus={e => e.preventDefault()}
            >
              {favoriteAgentItems.length > 0 ? (
                <>
                  <DropdownMenuLabel className="px-2 pt-1 pb-1 text-[11px] font-medium tracking-wide text-muted-foreground/80">
                    {t('sidebar.favoritesSection')}
                  </DropdownMenuLabel>
                  {favoriteAgentItems.map(agent =>
                    renderAgentMenuItem(agent, true)
                  )}
                  {otherAgentItems.length > 0 && (
                    <>
                      <DropdownMenuSeparator className="my-1" />
                      <DropdownMenuLabel className="px-2 pt-1 pb-1 text-[11px] font-medium tracking-wide text-muted-foreground/80">
                        {t('sidebar.otherAgentsSection')}
                      </DropdownMenuLabel>
                      {otherAgentItems.map(agent =>
                        renderAgentMenuItem(agent, false)
                      )}
                    </>
                  )}
                </>
              ) : (
                otherAgentItems.map(agent => renderAgentMenuItem(agent, false))
              )}
            </DropdownMenuContent>
          </DropdownMenu>
        )}

        <ActionButton
          variant={currentView === 'playground' ? 'secondary' : 'ghost'}
          size="icon-sm"
          className="relative shrink-0"
          title={t('sidebar.playground')}
          aria-label={t('sidebar.playground')}
          onClick={() => handleViewChange('playground')}
        >
          <FlaskConical className="h-4 w-4" />
          {playgroundActiveCount > 0 && currentView !== 'playground' && (
            <span className="absolute top-1 right-1 size-1.5 rounded-full bg-primary" />
          )}
        </ActionButton>
      </div>

      {/* Content based on view */}
      <div className="flex-1 overflow-hidden">
        {currentView === 'channels' ? (
          <ChannelList onAddChannel={handleAddChannel} />
        ) : currentView === 'droid' ? (
          <DroidFeatureList />
        ) : currentView === 'opencode' ? (
          <OpenCodeFeatureList />
        ) : currentView === 'claude' ? (
          <ClaudeFeatureList />
        ) : currentView === 'openclaw' ? (
          <OpenClawFeatureList />
        ) : currentView === 'hermes' ? (
          <HermesFeatureList />
        ) : currentView === 'pi' ? (
          <PiFeatureList />
        ) : currentView === 'omp' ? (
          <OmpFeatureList />
        ) : currentView === 'copilot' ? (
          <CopilotFeatureList />
        ) : currentView === 'dsh' ? (
          <DshFeatureList />
        ) : currentView === 'minimax' ? (
          <MinimaxFeatureList />
        ) : currentView === 'antigravity' ? (
          <AntigravityFeatureList />
        ) : currentView === 'playground' ? (
          <PlaygroundFeatureList />
        ) : (
          <CodexFeatureList />
        )}
      </div>

      {children}

      {/* Channel Dialog */}
      <ChannelDialog
        open={channelDialogOpen}
        onOpenChange={setChannelDialogOpen}
        channel={editingChannel}
        onSave={handleSaveChannel}
      />

      {/* Unsaved Changes Confirmation Dialog */}
      <AlertDialog
        open={pendingView !== null}
        onOpenChange={open => !open && setPendingView(null)}
      >
        <AlertDialogContent>
          <AlertDialogHeader>
            <AlertDialogTitle>
              {t('sidebar.unsavedChanges.title')}
            </AlertDialogTitle>
            <AlertDialogDescription>
              {t('sidebar.unsavedChanges.description')}
            </AlertDialogDescription>
          </AlertDialogHeader>
          <AlertDialogFooter>
            <AlertDialogCancel>{t('common.cancel')}</AlertDialogCancel>
            <Button variant="destructive" onClick={handleDiscardAndSwitch}>
              {t('sidebar.unsavedChanges.discard')}
            </Button>
            <Button onClick={handleSaveAndSwitch}>
              {t('sidebar.unsavedChanges.save')}
            </Button>
          </AlertDialogFooter>
        </AlertDialogContent>
      </AlertDialog>
    </div>
  )
}
