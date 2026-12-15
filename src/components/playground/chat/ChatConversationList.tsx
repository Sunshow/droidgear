import { useTranslation } from 'react-i18next'
import { Loader2, MessageSquarePlus, Plus, Trash2 } from 'lucide-react'
import { Button } from '@/components/ui/button'
import { cn } from '@/lib/utils'
import {
  useChatPlaygroundStore,
  type ChatConversation,
} from '@/store/chat-playground-store'
import { formatDateTime } from '../shared/format'

function ConversationItem({
  conversation,
}: {
  conversation: ChatConversation
}) {
  const { t } = useTranslation()
  const selected = useChatPlaygroundStore(
    state => state.selectedConversationId === conversation.id
  )
  const generating = useChatPlaygroundStore(state =>
    Object.values(state.activeRequests).some(
      request => request.conversationId === conversation.id
    )
  )

  return (
    <li>
      <div
        className={cn(
          'flex items-start gap-1 rounded-md hover:bg-accent/50',
          selected && 'bg-accent'
        )}
      >
        <button
          type="button"
          onClick={() =>
            useChatPlaygroundStore
              .getState()
              .selectConversation(conversation.id)
          }
          className="min-w-0 flex-1 px-3 py-2 text-start"
        >
          <div className="flex items-center gap-2">
            {generating && (
              <Loader2 className="size-3.5 shrink-0 animate-spin text-muted-foreground" />
            )}
            <span className="min-w-0 flex-1 truncate text-sm">
              {conversation.title ||
                t('playground.chat.conversations.untitled')}
            </span>
          </div>
          <div className="mt-1 flex items-center gap-2 text-xs text-muted-foreground">
            <span className="min-w-0 truncate">
              {conversation.modelName || '—'}
            </span>
            <span className="shrink-0">·</span>
            <span className="shrink-0 tabular-nums">
              {formatDateTime(conversation.updatedAt)}
            </span>
          </div>
        </button>
        <Button
          variant="ghost"
          size="icon-sm"
          className="m-1 shrink-0"
          title={t('playground.chat.conversations.delete')}
          aria-label={t('playground.chat.conversations.delete')}
          onClick={() =>
            void useChatPlaygroundStore
              .getState()
              .deleteConversation(conversation.id)
          }
        >
          <Trash2 />
        </Button>
      </div>
    </li>
  )
}

export function ChatConversationList() {
  const { t } = useTranslation()
  const conversations = useChatPlaygroundStore(state => state.conversations)
  const loading = useChatPlaygroundStore(state => state.conversationsLoading)

  return (
    <div className="flex h-full flex-col">
      <div className="space-y-2 border-b p-3">
        <Button
          className="w-full"
          onClick={() => useChatPlaygroundStore.getState().newConversation()}
        >
          <Plus />
          {t('playground.chat.conversations.new')}
        </Button>
        <p className="text-xs text-muted-foreground">
          {t('playground.chat.conversations.hint')}
        </p>
      </div>

      <div className="min-h-0 flex-1 overflow-auto">
        {loading && conversations.length === 0 ? (
          <div className="flex items-center justify-center gap-2 p-6 text-sm text-muted-foreground">
            <Loader2 className="size-4 animate-spin" />
            {t('common.loading')}
          </div>
        ) : conversations.length === 0 ? (
          <div className="flex h-full flex-col items-center justify-center gap-2 p-6 text-center text-sm text-muted-foreground">
            <MessageSquarePlus className="size-8 opacity-40" />
            {t('playground.chat.conversations.empty')}
          </div>
        ) : (
          <ul className="space-y-1 p-2">
            {conversations.map(conversation => (
              <ConversationItem
                key={conversation.id}
                conversation={conversation}
              />
            ))}
          </ul>
        )}
      </div>
    </div>
  )
}
