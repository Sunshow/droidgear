import { Fragment, Suspense, lazy, useState } from 'react'
import { useTranslation } from 'react-i18next'
import { cn } from '@/lib/utils'
import { Loader2 } from 'lucide-react'

// Code-split all config pages — only loaded when the user navigates to that view
// Note: Import from individual files (not barrel indexes) to avoid conflicts with
// static barrel imports in LeftSideBar, which would prevent effective code-splitting.
const ModelConfigPage = lazy(() =>
  import('@/components/models/ModelConfigPage').then(m => ({
    default: m.ModelConfigPage,
  }))
)
const DroidSettingsPage = lazy(() =>
  import('@/components/droid/DroidSettingsPage').then(m => ({
    default: m.DroidSettingsPage,
  }))
)
const TrustedFoldersPage = lazy(() =>
  import('@/components/droid/TrustedFoldersPage').then(m => ({
    default: m.TrustedFoldersPage,
  }))
)
const LegacyVersionsPage = lazy(() =>
  import('@/components/droid/LegacyVersionsPage').then(m => ({
    default: m.LegacyVersionsPage,
  }))
)
const SpecsPage = lazy(() =>
  import('@/components/droid/SpecsPage').then(m => ({ default: m.SpecsPage }))
)
const McpPage = lazy(() =>
  import('@/components/droid/McpPage').then(m => ({ default: m.McpPage }))
)
const SessionsPage = lazy(() =>
  import('@/components/droid/SessionsPage').then(m => ({
    default: m.SessionsPage,
  }))
)
const TerminalPage = lazy(() =>
  import('@/components/droid/TerminalPage').then(m => ({
    default: m.TerminalPage,
  }))
)
const MissionsPage = lazy(() =>
  import('@/components/droid/MissionsPage').then(m => ({
    default: m.MissionsPage,
  }))
)
const FactoryAuthPage = lazy(() =>
  import('@/components/factory-auth/FactoryAuthPage').then(m => ({
    default: m.FactoryAuthPage,
  }))
)
const OpenCodeConfigPage = lazy(() =>
  import('@/components/opencode/OpenCodeConfigPage').then(m => ({
    default: m.OpenCodeConfigPage,
  }))
)
const CodexConfigPage = lazy(() =>
  import('@/components/codex/CodexConfigPage').then(m => ({
    default: m.CodexConfigPage,
  }))
)
const CodexAuthPage = lazy(() =>
  import('@/components/codex/CodexAuthPage').then(m => ({
    default: m.CodexAuthPage,
  }))
)
const CodexSessionsPage = lazy(() =>
  import('@/components/codex/CodexSessionsPage').then(m => ({
    default: m.CodexSessionsPage,
  }))
)
const ClaudeSettingsPage = lazy(() =>
  import('@/components/claude/ClaudeSettingsPage').then(m => ({
    default: m.ClaudeSettingsPage,
  }))
)
const OpenClawConfigPage = lazy(() =>
  import('@/components/openclaw/OpenClawConfigPage').then(m => ({
    default: m.OpenClawConfigPage,
  }))
)
const OpenClawHelpersPage = lazy(() =>
  import('@/components/openclaw/OpenClawHelpersPage').then(m => ({
    default: m.OpenClawHelpersPage,
  }))
)
const SubagentsPage = lazy(() =>
  import('@/components/openclaw/SubagentsPage').then(m => ({
    default: m.SubagentsPage,
  }))
)
const HermesConfigPage = lazy(() =>
  import('@/components/hermes/HermesConfigPage').then(m => ({
    default: m.HermesConfigPage,
  }))
)
const HermesSessionsPage = lazy(() =>
  import('@/components/hermes/HermesSessionsPage').then(m => ({
    default: m.HermesSessionsPage,
  }))
)
const PiConfigPage = lazy(() =>
  import('@/components/pi/PiConfigPage').then(m => ({
    default: m.PiConfigPage,
  }))
)
const PiSessionsPage = lazy(() =>
  import('@/components/pi/PiSessionsPage').then(m => ({
    default: m.PiSessionsPage,
  }))
)
const OmpConfigPage = lazy(() =>
  import('@/components/omp/OmpConfigPage').then(m => ({
    default: m.OmpConfigPage,
  }))
)
const OmpSessionsPage = lazy(() =>
  import('@/components/omp/OmpSessionsPage').then(m => ({
    default: m.OmpSessionsPage,
  }))
)
const CopilotConfigPage = lazy(() =>
  import('@/components/copilot/CopilotConfigPage').then(m => ({
    default: m.CopilotConfigPage,
  }))
)
const DshConfigPage = lazy(() =>
  import('@/components/dsh/DshConfigPage').then(m => ({
    default: m.DshConfigPage,
  }))
)
const DshSessionsPage = lazy(() =>
  import('@/components/dsh/DshSessionsPage').then(m => ({
    default: m.DshSessionsPage,
  }))
)
const MinimaxConfigPage = lazy(() =>
  import('@/components/minimax/MinimaxConfigPage').then(m => ({
    default: m.MinimaxConfigPage,
  }))
)
const MinimaxSessionsPage = lazy(() =>
  import('@/components/minimax/MinimaxSessionsPage').then(m => ({
    default: m.MinimaxSessionsPage,
  }))
)
const AntigravityConfigPage = lazy(() =>
  import('@/components/antigravity/AntigravityConfigPage').then(m => ({
    default: m.AntigravityConfigPage,
  }))
)
const AntigravityMcpPage = lazy(() =>
  import('@/components/antigravity/AntigravityMcpPage').then(m => ({
    default: m.AntigravityMcpPage,
  }))
)
const AntigravitySessionsPage = lazy(() =>
  import('@/components/antigravity/AntigravitySessionsPage').then(m => ({
    default: m.AntigravitySessionsPage,
  }))
)
const ChannelDetail = lazy(() =>
  import('@/components/channels/ChannelDetail').then(m => ({
    default: m.ChannelDetail,
  }))
)
const VideoPlaygroundPage = lazy(() =>
  import('@/components/playground/video/VideoPlaygroundPage').then(m => ({
    default: m.VideoPlaygroundPage,
  }))
)
const ImagePlaygroundPage = lazy(() =>
  import('@/components/playground/image/ImagePlaygroundPage').then(m => ({
    default: m.ImagePlaygroundPage,
  }))
)
const AudioPlaygroundPage = lazy(() =>
  import('@/components/playground/audio/AudioPlaygroundPage').then(m => ({
    default: m.AudioPlaygroundPage,
  }))
)
const ChatPlaygroundPage = lazy(() =>
  import('@/components/playground/chat/ChatPlaygroundPage').then(m => ({
    default: m.ChatPlaygroundPage,
  }))
)
const ExportTemplatesPage = lazy(() =>
  import('@/components/export/ExportTemplatesPage').then(m => ({
    default: m.ExportTemplatesPage,
  }))
)
// ChannelDialog is also statically imported by LeftSideBar, so lazy loading
// here won't create a separate chunk. Keep it as a regular static import.
import { ChannelDialog } from '@/components/channels/ChannelDialog'

function PageLoadingFallback() {
  return (
    <div className="flex h-full items-center justify-center">
      <Loader2 className="h-6 w-6 animate-spin text-muted-foreground" />
    </div>
  )
}
import { useUIStore } from '@/store/ui-store'
import { useChannelStore } from '@/store/channel-store'
import { useTerminalActive } from '@/hooks/use-terminal-active'
import type { ApiChannel } from '@/lib/bindings'
import { saveChannelAuth } from '@/lib/channel-utils'

interface MainWindowContentProps {
  children?: React.ReactNode
  className?: string
}

export function MainWindowContent({
  children,
  className,
}: MainWindowContentProps) {
  const { t } = useTranslation()
  const currentView = useUIStore(state => state.currentView)
  const droidSubView = useUIStore(state => state.droidSubView)
  const codexSubView = useUIStore(state => state.codexSubView)
  const droidRefreshKey = useUIStore(state => state.droidRefreshKey)
  const opencodeSubView = useUIStore(state => state.opencodeSubView)
  const openclawSubView = useUIStore(state => state.openclawSubView)
  const claudeSubView = useUIStore(state => state.claudeSubView)
  const hermesSubView = useUIStore(state => state.hermesSubView)
  const playgroundSubView = useUIStore(state => state.playgroundSubView)
  const piSubView = useUIStore(state => state.piSubView)
  const ompSubView = useUIStore(state => state.ompSubView)
  const copilotSubView = useUIStore(state => state.copilotSubView)
  const dshSubView = useUIStore(state => state.dshSubView)
  const minimaxSubView = useUIStore(state => state.minimaxSubView)
  const antigravitySubView = useUIStore(state => state.antigravitySubView)
  const channelsSubView = useUIStore(state => state.channelsSubView)
  const terminalActive = useTerminalActive()
  const channels = useChannelStore(state => state.channels)
  const selectedChannelId = useChannelStore(state => state.selectedChannelId)
  const saveChannels = useChannelStore(state => state.saveChannels)

  const [editDialogOpen, setEditDialogOpen] = useState(false)

  const selectedChannel = channels.find(c => c.id === selectedChannelId)

  const handleEditChannel = () => {
    setEditDialogOpen(true)
  }

  const handleSaveChannel = async (
    channel: ApiChannel,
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
    useChannelStore.getState().updateChannel(channel.id, channel)
    await saveChannels()
  }

  const renderContent = () => {
    if (children) return children

    if (currentView === 'droid') {
      return (
        <Fragment key={droidRefreshKey}>
          {droidSubView === 'models' && <ModelConfigPage />}
          {droidSubView === 'specs' && <SpecsPage />}
          {droidSubView === 'mcp' && <McpPage />}
          {droidSubView === 'sessions' && <SessionsPage />}
          {droidSubView === 'settings' && <DroidSettingsPage />}
          {droidSubView === 'trusted-folders' && <TrustedFoldersPage />}
          {droidSubView === 'auth-profiles' && <FactoryAuthPage />}
          {droidSubView === 'missions' && <MissionsPage />}
          {droidSubView === 'legacy-versions' && <LegacyVersionsPage />}
        </Fragment>
      )
    }

    if (currentView === 'opencode') {
      return opencodeSubView === 'terminal' ? null : <OpenCodeConfigPage />
    }

    if (currentView === 'codex') {
      return (
        <>
          {codexSubView === 'providers' && <CodexConfigPage />}
          {codexSubView === 'auth-profiles' && <CodexAuthPage />}
          {codexSubView === 'sessions' && <CodexSessionsPage />}
        </>
      )
    }

    if (currentView === 'claude') {
      return claudeSubView === 'terminal' ? null : <ClaudeSettingsPage />
    }

    if (currentView === 'hermes') {
      return (
        <>
          {hermesSubView === 'model' && <HermesConfigPage />}
          {hermesSubView === 'sessions' && <HermesSessionsPage />}
        </>
      )
    }

    if (currentView === 'pi') {
      return (
        <>
          {piSubView === 'providers' && <PiConfigPage />}
          {piSubView === 'sessions' && <PiSessionsPage />}
        </>
      )
    }

    if (currentView === 'omp') {
      return (
        <>
          {ompSubView === 'config' && <OmpConfigPage />}
          {ompSubView === 'sessions' && <OmpSessionsPage />}
        </>
      )
    }

    if (currentView === 'copilot') {
      return copilotSubView === 'terminal' ? null : <CopilotConfigPage />
    }

    if (currentView === 'dsh') {
      if (dshSubView === 'terminal') return null
      if (dshSubView === 'sessions') return <DshSessionsPage />
      return <DshConfigPage profile={dshSubView} />
    }

    if (currentView === 'minimax') {
      if (minimaxSubView === 'terminal') return null
      if (minimaxSubView === 'sessions') return <MinimaxSessionsPage />
      return <MinimaxConfigPage />
    }

    if (currentView === 'antigravity') {
      if (antigravitySubView === 'terminal') return null
      if (antigravitySubView === 'mcp') return <AntigravityMcpPage />
      if (antigravitySubView === 'sessions') return <AntigravitySessionsPage />
      return <AntigravityConfigPage />
    }

    if (currentView === 'openclaw') {
      return (
        <>
          {openclawSubView === 'providers' && <OpenClawConfigPage />}
          {openclawSubView === 'subagents' && <SubagentsPage />}
          {openclawSubView === 'helpers' && <OpenClawHelpersPage />}
        </>
      )
    }

    if (currentView === 'playground') {
      if (playgroundSubView === 'image') return <ImagePlaygroundPage />
      if (playgroundSubView === 'audio') return <AudioPlaygroundPage />
      if (playgroundSubView === 'chat') return <ChatPlaygroundPage />
      return <VideoPlaygroundPage />
    }

    // Channels view
    if (channelsSubView === 'export-templates') {
      return <ExportTemplatesPage />
    }

    if (selectedChannel) {
      return (
        <>
          <ChannelDetail channel={selectedChannel} onEdit={handleEditChannel} />
          <ChannelDialog
            open={editDialogOpen}
            onOpenChange={setEditDialogOpen}
            channel={selectedChannel}
            onSave={handleSaveChannel}
          />
        </>
      )
    }

    return (
      <div className="flex items-center justify-center h-full text-muted-foreground">
        <p>{t('channels.selectChannelHint')}</p>
      </div>
    )
  }

  return (
    <div
      className={cn('flex h-full flex-col bg-background relative', className)}
    >
      <Suspense fallback={<PageLoadingFallback />}>{renderContent()}</Suspense>
      {/* Terminal is always mounted across all views, hidden when not active */}
      <div className={cn(!terminalActive && 'hidden', 'absolute inset-0')}>
        <Suspense fallback={<PageLoadingFallback />}>
          <TerminalPage />
        </Suspense>
      </div>
    </div>
  )
}
