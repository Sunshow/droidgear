import { useEffect } from 'react'
import { useTranslation } from 'react-i18next'
import {
  Copy,
  MessageSquare,
  Plug,
  Settings,
  TerminalSquare,
} from 'lucide-react'
import { writeText } from '@tauri-apps/plugin-clipboard-manager'
import { toast } from 'sonner'
import { cn } from '@/lib/utils'
import { ActionButton } from '@/components/ui/action-button'
import { Button } from '@/components/ui/button'
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs'
import { useAntigravityStore } from '@/store/antigravity-store'
import { useUIStore, type AntigravitySubView } from '@/store/ui-store'

interface FeatureItem {
  id: AntigravitySubView
  labelKey: string
  icon: React.ElementType
}

const features: FeatureItem[] = [
  { id: 'config', labelKey: 'antigravity.features.config', icon: Settings },
  { id: 'mcp', labelKey: 'antigravity.features.mcp', icon: Plug },
  {
    id: 'sessions',
    labelKey: 'antigravity.features.sessions',
    icon: MessageSquare,
  },
  {
    id: 'terminal',
    labelKey: 'antigravity.features.terminal',
    icon: TerminalSquare,
  },
]

export function AntigravityFeatureList() {
  const { t } = useTranslation()
  const antigravitySubView = useUIStore(state => state.antigravitySubView)
  const setAntigravitySubView = useUIStore(state => state.setAntigravitySubView)
  const cliStatus = useAntigravityStore(state => state.cliStatus)
  const installCommands = useAntigravityStore(state => state.installCommands)
  const loadCliStatus = useAntigravityStore(state => state.loadCliStatus)
  const loadInstallCommands = useAntigravityStore(
    state => state.loadInstallCommands
  )

  useEffect(() => {
    void loadCliStatus()
    void loadInstallCommands()
  }, [loadCliStatus, loadInstallCommands])

  const handleCopyCommand = async (command: string) => {
    await writeText(command)
    toast.success(t('common.copied'))
  }

  const showInstall =
    cliStatus !== null && !cliStatus.installed && installCommands.length > 0

  return (
    <div className="flex h-full flex-col">
      <div className="flex flex-col gap-1 p-2">
        {features.map(feature => (
          <ActionButton
            key={feature.id}
            variant={antigravitySubView === feature.id ? 'secondary' : 'ghost'}
            size="sm"
            className={cn('justify-start w-full')}
            onClick={() => setAntigravitySubView(feature.id)}
          >
            <feature.icon className="h-4 w-4 mr-2" />
            {t(feature.labelKey)}
          </ActionButton>
        ))}
      </div>

      {showInstall && (
        <div className="mt-auto p-3 border-t text-xs text-muted-foreground">
          <div className="font-medium mb-2">
            {t('antigravity.install.title')}
          </div>
          <Tabs defaultValue={installCommands[0]?.id} className="w-full">
            <TabsList className="w-full">
              {installCommands.map(command => (
                <TabsTrigger
                  key={command.id}
                  value={command.id}
                  className="flex-1 text-[11px] px-1"
                >
                  {command.label}
                </TabsTrigger>
              ))}
            </TabsList>
            {installCommands.map(command => (
              <TabsContent
                key={command.id}
                value={command.id}
                className="mt-2 space-y-1.5"
              >
                <div className="flex items-center gap-1 rounded bg-muted p-1.5 font-mono text-[11px] break-all">
                  <span className="flex-1 select-all">{command.command}</span>
                  <Button
                    variant="ghost"
                    size="icon-sm"
                    onClick={() => void handleCopyCommand(command.command)}
                    title={t('common.copy')}
                  >
                    <Copy className="h-3 w-3" />
                  </Button>
                </div>
              </TabsContent>
            ))}
          </Tabs>
        </div>
      )}
    </div>
  )
}
