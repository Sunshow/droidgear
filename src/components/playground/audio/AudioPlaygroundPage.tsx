import { useEffect, useState } from 'react'
import { useTranslation } from 'react-i18next'
import {
  ResizableHandle,
  ResizablePanel,
  ResizablePanelGroup,
} from '@/components/ui/resizable'
import {
  useAudioPlaygroundStore,
  type AudioModelDraft,
} from '@/store/audio-playground-store'
import { AudioCreatePanel } from './AudioCreatePanel'
import { AudioModelDialog } from './AudioModelDialog'
import { AudioModelManagerDialog } from './AudioModelManagerDialog'
import { AudioModelToolbar } from './AudioModelToolbar'
import { AudioTaskDetail } from './AudioTaskDetail'
import { AudioTaskList } from './AudioTaskList'

export function AudioPlaygroundPage() {
  const { t } = useTranslation()
  const [addOpen, setAddOpen] = useState(false)
  const [manageOpen, setManageOpen] = useState(false)
  const loadAudioModels = useAudioPlaygroundStore(
    state => state.loadAudioModels
  )
  const loadAudioTasks = useAudioPlaygroundStore(state => state.loadAudioTasks)
  const audioModelsLoaded = useAudioPlaygroundStore(
    state => state.audioModelsLoaded
  )
  const audioTasksLoaded = useAudioPlaygroundStore(
    state => state.audioTasksLoaded
  )

  useEffect(() => {
    if (!audioModelsLoaded) void loadAudioModels()
    if (!audioTasksLoaded) void loadAudioTasks()
  }, [audioModelsLoaded, audioTasksLoaded, loadAudioModels, loadAudioTasks])

  const handleSave = (draft: AudioModelDraft) =>
    useAudioPlaygroundStore.getState().addAudioModel(draft)

  return (
    <div className="flex h-full flex-col">
      <div className="flex flex-wrap items-center justify-between gap-3 border-b p-4">
        <div className="min-w-0 flex-1">
          <h1 className="text-xl font-semibold">
            {t('playground.audio.title')}
          </h1>
        </div>
        <AudioModelToolbar
          onAddModel={() => setAddOpen(true)}
          onManageModels={() => setManageOpen(true)}
        />
      </div>

      <ResizablePanelGroup direction="horizontal" className="min-h-0 flex-1">
        <ResizablePanel defaultSize={32} minSize={24}>
          <AudioCreatePanel />
        </ResizablePanel>
        <ResizableHandle />
        <ResizablePanel defaultSize={68} minSize={40}>
          <ResizablePanelGroup direction="horizontal">
            <ResizablePanel defaultSize={38} minSize={28}>
              <AudioTaskList />
            </ResizablePanel>
            <ResizableHandle />
            <ResizablePanel defaultSize={62} minSize={35}>
              <AudioTaskDetail />
            </ResizablePanel>
          </ResizablePanelGroup>
        </ResizablePanel>
      </ResizablePanelGroup>

      <AudioModelDialog
        open={addOpen}
        onOpenChange={setAddOpen}
        onSave={handleSave}
        onSaveMany={drafts =>
          useAudioPlaygroundStore.getState().addAudioModels(drafts)
        }
      />
      <AudioModelManagerDialog open={manageOpen} onOpenChange={setManageOpen} />
    </div>
  )
}
