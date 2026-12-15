import { useEffect, useRef, useState } from 'react'
import { useTranslation } from 'react-i18next'
import type { BundledTheme } from 'shiki'
import {
  MessageSquarePlus,
  Plus,
  Send,
  SlidersHorizontal,
  Square,
} from 'lucide-react'
import { Button } from '@/components/ui/button'
import { Textarea } from '@/components/ui/textarea'
import { useTheme } from '@/hooks/use-theme'
import { useChatPlaygroundStore } from '@/store/chat-playground-store'
import { ChatConversationSettingsDialog } from './ChatConversationSettingsDialog'
import { ChatMessageItem } from './ChatMessageItem'

export function ChatThread() {
  const { t } = useTranslation()
  const { theme } = useTheme()
  const [systemPrefersDark, setSystemPrefersDark] = useState(
    () => window.matchMedia('(prefers-color-scheme: dark)').matches
  )
  useEffect(() => {
    if (theme !== 'system') return
    const mediaQuery = window.matchMedia('(prefers-color-scheme: dark)')
    const handleChange = (event: MediaQueryListEvent) => {
      setSystemPrefersDark(event.matches)
    }
    mediaQuery.addEventListener('change', handleChange)
    return () => mediaQuery.removeEventListener('change', handleChange)
  }, [theme])

  const isDark = theme === 'dark' || (theme === 'system' && systemPrefersDark)
  const shikiTheme: [BundledTheme, BundledTheme] = isDark
    ? ['github-light', 'github-dark']
    : ['github-light', 'github-light']

  const selectedId = useChatPlaygroundStore(
    state => state.selectedConversationId
  )
  const conversation = useChatPlaygroundStore(state =>
    state.conversations.find(item => item.id === state.selectedConversationId)
  )
  const models = useChatPlaygroundStore(state => state.chatModels)
  const draftModelId = useChatPlaygroundStore(state => state.chatDraft.modelId)
  const composerText = useChatPlaygroundStore(state =>
    state.selectedConversationId
      ? (state.composerDrafts[state.selectedConversationId] ?? '')
      : ''
  )
  const generating = useChatPlaygroundStore(state =>
    Object.values(state.activeRequests).some(
      request => request.conversationId === state.selectedConversationId
    )
  )
  const [settingsOpen, setSettingsOpen] = useState(false)
  const scrollRef = useRef<HTMLDivElement>(null)

  const selectedModel = models.find(model => model.id === draftModelId)
  const messages = conversation?.messages ?? []
  const lastMessage = messages[messages.length - 1]
  const canSend =
    conversation !== undefined &&
    composerText.trim() !== '' &&
    selectedModel !== undefined &&
    !generating

  useEffect(() => {
    const element = scrollRef.current
    if (!element) return
    element.scrollTop = element.scrollHeight
  }, [
    selectedId,
    messages.length,
    lastMessage?.content,
    lastMessage?.reasoning,
    lastMessage?.status,
  ])

  const handleSend = () => {
    if (!conversation || !canSend) return
    void useChatPlaygroundStore
      .getState()
      .sendChatMessage(conversation.id, composerText)
  }

  if (!conversation) {
    return (
      <div className="flex h-full flex-col items-center justify-center gap-3 p-6 text-center text-sm text-muted-foreground">
        <MessageSquarePlus className="size-8 opacity-40" />
        <p>{t('playground.chat.thread.selectHint')}</p>
        <Button
          variant="outline"
          size="sm"
          onClick={() => useChatPlaygroundStore.getState().newConversation()}
        >
          <Plus />
          {t('playground.chat.conversations.new')}
        </Button>
      </div>
    )
  }

  return (
    <div className="flex h-full min-h-0 flex-col">
      <div className="flex items-center gap-2 border-b px-4 py-2">
        <h2 className="min-w-0 flex-1 truncate text-sm font-medium">
          {conversation.title || t('playground.chat.conversations.untitled')}
        </h2>
        <Button
          variant="ghost"
          size="icon-sm"
          title={t('playground.chat.thread.settings')}
          aria-label={t('playground.chat.thread.settings')}
          onClick={() => setSettingsOpen(true)}
        >
          <SlidersHorizontal />
        </Button>
      </div>

      <div ref={scrollRef} className="min-h-0 flex-1 overflow-auto">
        {messages.length === 0 ? (
          <div className="flex h-full flex-col items-center justify-center gap-2 p-6 text-center text-sm text-muted-foreground">
            <MessageSquarePlus className="size-8 opacity-40" />
            {t('playground.chat.thread.empty')}
          </div>
        ) : (
          <div className="mx-auto flex max-w-4xl flex-col gap-4 p-4">
            {messages.map(message => (
              <ChatMessageItem
                key={message.id}
                message={message}
                shikiTheme={shikiTheme}
              />
            ))}
          </div>
        )}
      </div>

      <div className="border-t p-3">
        {!selectedModel && (
          <p className="mb-2 text-xs text-muted-foreground">
            {t('playground.chat.thread.noModel')}
          </p>
        )}
        <div className="mx-auto flex max-w-4xl items-end gap-2">
          <Textarea
            value={composerText}
            onChange={event =>
              useChatPlaygroundStore
                .getState()
                .setComposerText(conversation.id, event.target.value)
            }
            onKeyDown={event => {
              if (event.key !== 'Enter' || event.shiftKey) return
              if (event.nativeEvent.isComposing || event.keyCode === 229) return
              event.preventDefault()
              handleSend()
            }}
            placeholder={t('playground.chat.thread.composerPlaceholder')}
            aria-label={t('playground.chat.thread.composerPlaceholder')}
            className="max-h-48 min-h-16 flex-1 resize-y"
            rows={3}
          />
          {generating ? (
            <Button
              variant="outline"
              onClick={() =>
                void useChatPlaygroundStore
                  .getState()
                  .stopChatCompletion(conversation.id)
              }
            >
              <Square />
              {t('playground.chat.thread.stop')}
            </Button>
          ) : (
            <Button onClick={handleSend} disabled={!canSend}>
              <Send />
              {t('playground.chat.thread.send')}
            </Button>
          )}
        </div>
      </div>

      {settingsOpen && (
        <ChatConversationSettingsDialog
          key={conversation.id}
          conversation={conversation}
          onClose={() => setSettingsOpen(false)}
        />
      )}
    </div>
  )
}
