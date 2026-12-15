import { useEffect, useState } from 'react'
import { useTranslation } from 'react-i18next'
import { listen } from '@tauri-apps/api/event'
import {
  ResizableHandle,
  ResizablePanel,
  ResizablePanelGroup,
} from '@/components/ui/resizable'
import {
  useChatPlaygroundStore,
  type ChatModelDraft,
  type ChatStreamEvent,
} from '@/store/chat-playground-store'
import { ChatConversationList } from './ChatConversationList'
import { ChatModelDialog } from './ChatModelDialog'
import { ChatModelManagerDialog } from './ChatModelManagerDialog'
import { ChatModelToolbar } from './ChatModelToolbar'
import { ChatThread } from './ChatThread'

export function ChatPlaygroundPage() {
  const { t } = useTranslation()
  const [addOpen, setAddOpen] = useState(false)
  const [manageOpen, setManageOpen] = useState(false)
  const loadChatModels = useChatPlaygroundStore(state => state.loadChatModels)
  const loadConversations = useChatPlaygroundStore(
    state => state.loadConversations
  )
  const chatModelsLoaded = useChatPlaygroundStore(
    state => state.chatModelsLoaded
  )
  const conversationsLoaded = useChatPlaygroundStore(
    state => state.conversationsLoaded
  )
  const selectedConversationId = useChatPlaygroundStore(
    state => state.selectedConversationId
  )

  useEffect(() => {
    if (!chatModelsLoaded) void loadChatModels()
    if (!conversationsLoaded) void loadConversations()
  }, [chatModelsLoaded, conversationsLoaded, loadChatModels, loadConversations])

  useEffect(() => {
    let disposed = false
    const unlistenPromise = listen<ChatStreamEvent>('chat-stream', event => {
      if (disposed) return
      useChatPlaygroundStore.getState().applyChatStreamEvent(event.payload)
    })
    return () => {
      disposed = true
      void unlistenPromise.then(unlisten => unlisten())
    }
  }, [])

  const handleSave = (draft: ChatModelDraft) =>
    useChatPlaygroundStore.getState().addChatModel(draft)

  return (
    <div className="flex h-full flex-col">
      <div className="flex flex-wrap items-center justify-between gap-3 border-b p-4">
        <div className="min-w-0 flex-1">
          <h1 className="text-xl font-semibold">
            {t('playground.chat.title')}
          </h1>
        </div>
        <ChatModelToolbar
          onAddModel={() => setAddOpen(true)}
          onManageModels={() => setManageOpen(true)}
        />
      </div>

      <ResizablePanelGroup direction="horizontal" className="min-h-0 flex-1">
        <ResizablePanel defaultSize={26} minSize={20}>
          <ChatConversationList />
        </ResizablePanel>
        <ResizableHandle />
        <ResizablePanel defaultSize={74} minSize={45}>
          <ChatThread key={selectedConversationId ?? 'none'} />
        </ResizablePanel>
      </ResizablePanelGroup>

      <ChatModelDialog
        open={addOpen}
        onOpenChange={setAddOpen}
        onSave={handleSave}
        onSaveMany={drafts =>
          useChatPlaygroundStore.getState().addChatModels(drafts)
        }
      />
      <ChatModelManagerDialog open={manageOpen} onOpenChange={setManageOpen} />
    </div>
  )
}
