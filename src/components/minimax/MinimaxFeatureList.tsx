import { useEffect } from 'react'
import { useTranslation } from 'react-i18next'
import { MessageSquare, Settings, TerminalSquare } from 'lucide-react'
import { writeText } from '@tauri-apps/plugin-clipboard-manager'
import { toast } from 'sonner'
import { cn } from '@/lib/utils'
import { ActionButton } from '@/components/ui/action-button'
import { Tabs, TabsContent, TabsList, TabsTrigger } from '@/components/ui/tabs'
import { useMinimaxStore } from '@/store/minimax-store'
import { useUIStore, type MinimaxSubView } from '@/store/ui-store'

interface FeatureItem {
  id: MinimaxSubView
  labelKey: string
  icon: React.ElementType
}

const features: FeatureItem[] = [
  { id: 'config', labelKey: 'minimax.features.config', icon: Settings },
  {
    id: 'sessions',
    labelKey: 'minimax.features.sessions',
    icon: MessageSquare,
  },
  {
    id: 'terminal',
    labelKey: 'minimax.features.terminal',
    icon: TerminalSquare,
  },
]

export function MinimaxFeatureList() {
  const { t } = useTranslation()
  const minimaxSubView = useUIStore(state => state.minimaxSubView)
  const setMinimaxSubView = useUIStore(state => state.setMinimaxSubView)
  const cliStatus = useMinimaxStore(state => state.cliStatus)
  const installCommands = useMinimaxStore(state => state.installCommands)
  const loadCliStatus = useMinimaxStore(state => state.loadCliStatus)
  const loadInstallCommands = useMinimaxStore(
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

  const showInstall = !cliStatus?.installed && installCommands.length > 0

  return (
    <div className="flex h-full flex-col">
      <div className="flex flex-col gap-1 p-2">
        {features.map(feature => (
          <ActionButton
            key={feature.id}
            variant={minimaxSubView === feature.id ? 'secondary' : 'ghost'}
            size="sm"
            className={cn('justify-start w-full')}
            onClick={() => setMinimaxSubView(feature.id)}
          >
            <feature.icon className="h-4 w-4 mr-2" />
            {t(feature.labelKey)}
          </ActionButton>
        ))}
      </div>

      {showInstall && (
        <div className="mt-auto p-3 border-t text-xs text-muted-foreground">
          <div className="font-medium mb-2">{t('minimax.install.title')}</div>
          <Tabs defaultValue={installCommands[0]?.id} className="w-full">
            <TabsList className="w-full">
              {installCommands.map(command => (
                <TabsTrigger
                  key={command.id}
                  value={command.id}
                  className="flex-1 text-xs"
                >
                  {command.label}
                </TabsTrigger>
              ))}
            </TabsList>
            {installCommands.map(command => (
              <TabsContent key={command.id} value={command.id}>
                <code
                  className="block bg-muted p-2 rounded text-xs break-all cursor-pointer hover:bg-muted/80 transition-colors"
                  onClick={() => void handleCopyCommand(command.command)}
                >
                  {command.command}
                </code>
              </TabsContent>
            ))}
          </Tabs>
        </div>
      )}

      <div className="mt-auto p-3 border-t text-xs text-muted-foreground">
        {t('minimax.features.hint')}
      </div>
    </div>
  )
}
