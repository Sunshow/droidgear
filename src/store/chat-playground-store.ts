import { create } from 'zustand'
import { devtools } from 'zustand/middleware'
import { toast } from 'sonner'
import {
  commands,
  type ChatCompletionResult,
  type ChatConversation,
  type ChatMessage,
  type ChatMessageRole,
  type ChatMessageStatus,
  type ChatModel,
  type ChatProtocol,
  type ChatRequestMessage,
  type ChatSource,
  type ChatUsage,
} from '@/lib/bindings'
import i18n from '@/i18n/config'

export type {
  ChatConversation,
  ChatMessage,
  ChatMessageRole,
  ChatMessageStatus,
  ChatModel,
  ChatProtocol,
  ChatSource,
  ChatUsage,
}

export type ChatModelDraft = Omit<ChatModel, 'id'>

export interface ChatDraft {
  modelId: string
}

/** Payload of the `chat-stream` Tauri event. */
export interface ChatStreamEvent {
  requestId: string
  delta?: string
  reasoning?: string
  usage?: ChatUsage
}

export interface ActiveChatRequest {
  requestId: string
  conversationId: string
  messageId: string
}

function newId(prefix: string): string {
  return `${prefix}_${crypto.randomUUID().slice(0, 8)}`
}

function conversationTitle(content: string): string {
  const singleLine = content.replace(/\s+/g, ' ').trim()
  return singleLine.length > 60 ? `${singleLine.slice(0, 60)}…` : singleLine
}

async function persistChatModels(models: ChatModel[]): Promise<boolean> {
  try {
    const result = await commands.saveChatModels(models)
    if (result.status === 'error') {
      toast.error(i18n.t('playground.chat.errors.saveModels'), {
        description: result.error,
      })
      return false
    }
    return true
  } catch (error) {
    toast.error(i18n.t('playground.chat.errors.saveModels'), {
      description: String(error),
    })
    return false
  }
}

async function saveChatConversations(
  conversations: ChatConversation[]
): Promise<boolean> {
  try {
    const result = await commands.saveChatConversations(conversations)
    if (result.status === 'error') {
      toast.error(i18n.t('playground.chat.errors.saveConversations'), {
        description: result.error,
      })
      return false
    }
    return true
  } catch (error) {
    toast.error(i18n.t('playground.chat.errors.saveConversations'), {
      description: String(error),
    })
    return false
  }
}

// Conversation writes are serialized and always persist the latest state, so
// a slow write can never overwrite a message that arrived meanwhile.
let conversationPersistChain: Promise<void> = Promise.resolve()
let conversationPersistScheduled = false

// Deduplicate the initial conversation load. A send that arrives while the
// history is still loading must wait for it, otherwise its first save would
// overwrite the persisted history with just the new conversation.
let conversationsLoadPromise: Promise<void> | null = null

function scheduleConversationPersistence(): Promise<void> {
  if (!conversationPersistScheduled) {
    conversationPersistScheduled = true
    conversationPersistChain = conversationPersistChain.then(async () => {
      conversationPersistScheduled = false
      await saveChatConversations(
        useChatPlaygroundStore.getState().conversations
      )
    })
  }
  return conversationPersistChain
}

interface ChatPlaygroundState {
  chatModels: ChatModel[]
  chatModelsLoaded: boolean
  chatModelsLoading: boolean
  conversations: ChatConversation[]
  conversationsLoaded: boolean
  conversationsLoading: boolean
  selectedConversationId: string | null
  chatDraft: ChatDraft
  composerDrafts: Record<string, string>
  activeRequests: Record<string, ActiveChatRequest>

  loadChatModels: () => Promise<void>
  loadConversations: () => Promise<void>
  addChatModel: (draft: ChatModelDraft) => Promise<ChatModel | null>
  addChatModels: (drafts: ChatModelDraft[]) => Promise<ChatModel[]>
  updateChatModel: (id: string, draft: ChatModelDraft) => Promise<void>
  deleteChatModel: (id: string) => Promise<void>
  updateChatDraft: (patch: Partial<ChatDraft>) => void
  newConversation: () => string
  selectConversation: (id: string | null) => void
  deleteConversation: (id: string) => Promise<void>
  updateConversationSettings: (
    id: string,
    patch: { systemPrompt?: string; extraJson?: string }
  ) => Promise<void>
  setComposerText: (conversationId: string, text: string) => void
  sendChatMessage: (
    conversationId: string,
    content: string
  ) => Promise<string | null>
  stopChatCompletion: (conversationId: string) => Promise<void>
  applyChatStreamEvent: (event: ChatStreamEvent) => void
}

export const useChatPlaygroundStore = create<ChatPlaygroundState>()(
  devtools(
    (set, get) => {
      function conversationActive(conversationId: string): boolean {
        return Object.values(get().activeRequests).some(
          request => request.conversationId === conversationId
        )
      }

      function finishRequest(
        requestId: string,
        conversationId: string,
        messageId: string,
        update: (message: ChatMessage) => ChatMessage
      ) {
        const now = Date.now()
        set(
          state => {
            const { [requestId]: _removedRequest, ...activeRequests } =
              state.activeRequests
            return {
              activeRequests,
              conversations: state.conversations.map(conversation =>
                conversation.id === conversationId
                  ? {
                      ...conversation,
                      updatedAt: now,
                      messages: conversation.messages.map(message =>
                        message.id === messageId ? update(message) : message
                      ),
                    }
                  : conversation
              ),
            }
          },
          undefined,
          'chatRequest/finish'
        )
      }

      return {
        chatModels: [],
        chatModelsLoaded: false,
        chatModelsLoading: false,
        conversations: [],
        conversationsLoaded: false,
        conversationsLoading: false,
        selectedConversationId: null,
        chatDraft: { modelId: '' },
        composerDrafts: {},
        activeRequests: {},

        loadChatModels: async () => {
          if (get().chatModelsLoading) return
          set({ chatModelsLoading: true }, undefined, 'loadChatModels/start')
          try {
            const result = await commands.loadChatModels()
            if (result.status === 'error') {
              set(
                { chatModelsLoading: false },
                undefined,
                'loadChatModels/error'
              )
              toast.error(i18n.t('playground.chat.errors.loadModels'), {
                description: result.error,
              })
              return
            }

            const models = result.data
            set(
              state => {
                const selectedStillExists = models.some(
                  model => model.id === state.chatDraft.modelId
                )
                return {
                  chatModels: models,
                  chatModelsLoading: false,
                  chatModelsLoaded: true,
                  chatDraft: selectedStillExists
                    ? state.chatDraft
                    : { modelId: models[0]?.id ?? '' },
                }
              },
              undefined,
              'loadChatModels/success'
            )
          } catch (error) {
            set(
              { chatModelsLoading: false },
              undefined,
              'loadChatModels/exception'
            )
            toast.error(i18n.t('playground.chat.errors.loadModels'), {
              description: String(error),
            })
          }
        },

        loadConversations: async () => {
          if (get().conversationsLoaded) return
          if (conversationsLoadPromise) {
            await conversationsLoadPromise
            return
          }

          conversationsLoadPromise = (async () => {
            set(
              { conversationsLoading: true },
              undefined,
              'loadConversations/start'
            )
            try {
              const result = await commands.loadChatConversations()
              if (result.status === 'error') {
                set(
                  { conversationsLoading: false },
                  undefined,
                  'loadConversations/error'
                )
                toast.error(
                  i18n.t('playground.chat.errors.loadConversations'),
                  {
                    description: result.error,
                  }
                )
                return
              }

              const interruptedAt = Date.now()
              let sawInterrupted = false
              const persisted = result.data.map(conversation => {
                let changed = false
                const messages = conversation.messages.map(message => {
                  if (message.status !== 'streaming') return message
                  changed = true
                  sawInterrupted = true
                  return {
                    ...message,
                    status: 'failed' as const,
                    completedAt: message.completedAt ?? interruptedAt,
                    error: i18n.t('playground.chat.errors.interrupted'),
                  }
                })
                return changed
                  ? {
                      ...conversation,
                      messages,
                      updatedAt: Math.max(
                        conversation.updatedAt,
                        interruptedAt
                      ),
                    }
                  : conversation
              })
              const current = get().conversations
              const merged = [
                ...current,
                ...persisted.filter(
                  conversation =>
                    !current.some(item => item.id === conversation.id)
                ),
              ]
              merged.sort((a, b) => b.updatedAt - a.updatedAt)
              set(
                {
                  conversations: merged,
                  conversationsLoading: false,
                  conversationsLoaded: true,
                  selectedConversationId:
                    get().selectedConversationId ?? merged[0]?.id ?? null,
                },
                undefined,
                'loadConversations/success'
              )
              if (sawInterrupted) await scheduleConversationPersistence()
            } catch (error) {
              set(
                { conversationsLoading: false },
                undefined,
                'loadConversations/exception'
              )
              toast.error(i18n.t('playground.chat.errors.loadConversations'), {
                description: String(error),
              })
            }
          })()

          try {
            await conversationsLoadPromise
          } finally {
            conversationsLoadPromise = null
          }
        },

        addChatModels: async drafts => {
          if (drafts.length === 0) return []
          const previousModels = get().chatModels
          const previousDraft = get().chatDraft
          const created = drafts.map(draft => ({ ...draft, id: newId('cm') }))
          const first = created[0]
          set(
            {
              chatModels: [...previousModels, ...created],
              chatDraft: first ? { modelId: first.id } : previousDraft,
            },
            undefined,
            'addChatModels'
          )

          if (!(await persistChatModels(get().chatModels))) {
            set(
              { chatModels: previousModels, chatDraft: previousDraft },
              undefined,
              'addChatModels/rollback'
            )
            return []
          }
          return created
        },

        addChatModel: async draft => {
          const created = await get().addChatModels([draft])
          return created[0] ?? null
        },

        updateChatModel: async (id, draft) => {
          const previousModels = get().chatModels
          const models = previousModels.map(model =>
            model.id === id ? { ...draft, id } : model
          )
          set({ chatModels: models }, undefined, 'updateChatModel')
          if (!(await persistChatModels(models))) {
            set(
              { chatModels: previousModels },
              undefined,
              'updateChatModel/rollback'
            )
          }
        },

        deleteChatModel: async id => {
          const previousModels = get().chatModels
          const previousDraft = get().chatDraft
          const models = previousModels.filter(model => model.id !== id)
          const draft =
            previousDraft.modelId === id
              ? { modelId: models[0]?.id ?? '' }
              : previousDraft
          set(
            { chatModels: models, chatDraft: draft },
            undefined,
            'deleteChatModel'
          )
          if (!(await persistChatModels(models))) {
            set(
              { chatModels: previousModels, chatDraft: previousDraft },
              undefined,
              'deleteChatModel/rollback'
            )
          }
        },

        updateChatDraft: patch =>
          set(
            state => ({ chatDraft: { ...state.chatDraft, ...patch } }),
            undefined,
            'updateChatDraft'
          ),

        newConversation: () => {
          const now = Date.now()
          const model = get().chatModels.find(
            item => item.id === get().chatDraft.modelId
          )
          const conversation: ChatConversation = {
            id: newId('chat'),
            title: '',
            modelId: model?.id ?? '',
            modelName: model?.name ?? '',
            systemPrompt: '',
            extraJson: '',
            messages: [],
            createdAt: now,
            updatedAt: now,
          }
          set(
            state => ({
              conversations: [conversation, ...state.conversations],
              selectedConversationId: conversation.id,
            }),
            undefined,
            'newConversation'
          )
          return conversation.id
        },

        selectConversation: id =>
          set({ selectedConversationId: id }, undefined, 'selectConversation'),

        deleteConversation: async id => {
          const request = Object.values(get().activeRequests).find(
            item => item.conversationId === id
          )
          if (request) {
            try {
              await commands.cancelChatCompletion(request.requestId)
            } catch {
              // The conversation is deleted either way; the request ends
              // shortly after its cancellation signal is sent.
            }
          }
          set(
            state => {
              const conversations = state.conversations.filter(
                conversation => conversation.id !== id
              )
              const activeRequests = Object.fromEntries(
                Object.entries(state.activeRequests).filter(
                  ([, value]) => value.conversationId !== id
                )
              )
              const { [id]: _removedDraft, ...composerDrafts } =
                state.composerDrafts
              return {
                conversations,
                activeRequests,
                composerDrafts,
                selectedConversationId:
                  state.selectedConversationId === id
                    ? (conversations[0]?.id ?? null)
                    : state.selectedConversationId,
              }
            },
            undefined,
            'deleteConversation'
          )
          await scheduleConversationPersistence()
        },

        updateConversationSettings: async (id, patch) => {
          if (!get().conversationsLoaded) await get().loadConversations()
          set(
            state => ({
              conversations: state.conversations.map(conversation =>
                conversation.id === id
                  ? {
                      ...conversation,
                      systemPrompt:
                        patch.systemPrompt ?? conversation.systemPrompt,
                      extraJson: patch.extraJson ?? conversation.extraJson,
                    }
                  : conversation
              ),
            }),
            undefined,
            'updateConversationSettings'
          )
          if (
            get().conversations.some(conversation => conversation.id === id)
          ) {
            await scheduleConversationPersistence()
          }
        },

        setComposerText: (conversationId, text) =>
          set(
            state => ({
              composerDrafts: {
                ...state.composerDrafts,
                [conversationId]: text,
              },
            }),
            undefined,
            'setComposerText'
          ),

        sendChatMessage: async (conversationId, content) => {
          const trimmed = content.trim()
          if (!trimmed || conversationActive(conversationId)) return null
          const model = get().chatModels.find(
            item => item.id === get().chatDraft.modelId
          )
          if (!model) {
            toast.error(i18n.t('playground.chat.errors.modelMissing'))
            return null
          }
          if (!get().conversationsLoaded) await get().loadConversations()
          const conversation = get().conversations.find(
            item => item.id === conversationId
          )
          if (!conversation || conversationActive(conversationId)) return null

          const now = Date.now()
          const requestId = newId('chatreq')
          const userMessage: ChatMessage = {
            id: newId('msg'),
            role: 'user',
            content: trimmed,
            reasoning: null,
            status: 'completed',
            error: null,
            modelId: null,
            modelName: null,
            createdAt: now,
            completedAt: now,
            usage: null,
            finishReason: null,
          }
          const assistantId = newId('msg')
          const assistantMessage: ChatMessage = {
            id: assistantId,
            role: 'assistant',
            content: '',
            reasoning: null,
            status: 'streaming',
            error: null,
            modelId: model.id,
            modelName: model.name,
            createdAt: now,
            completedAt: null,
            usage: null,
            finishReason: null,
          }
          const history: ChatRequestMessage[] = conversation.messages
            .filter(
              message =>
                message.role === 'user' ||
                (message.role === 'assistant' &&
                  message.status === 'completed' &&
                  message.content.trim() !== '')
            )
            .map(message => ({ role: message.role, content: message.content }))
            .concat({ role: 'user', content: trimmed })

          const updatedConversation: ChatConversation = {
            ...conversation,
            title: conversation.title || conversationTitle(trimmed),
            modelId: model.id,
            modelName: model.name,
            messages: [...conversation.messages, userMessage, assistantMessage],
            updatedAt: now,
          }
          set(
            state => ({
              conversations: [
                updatedConversation,
                ...state.conversations.filter(
                  item => item.id !== conversationId
                ),
              ],
              selectedConversationId: conversationId,
              composerDrafts: { ...state.composerDrafts, [conversationId]: '' },
              activeRequests: {
                ...state.activeRequests,
                [requestId]: {
                  requestId,
                  conversationId,
                  messageId: assistantId,
                },
              },
            }),
            undefined,
            'sendChatMessage/insert'
          )
          await scheduleConversationPersistence()

          const applyResult = (
            result: ChatCompletionResult,
            existing: ChatMessage
          ): ChatMessage => ({
            ...existing,
            content: result.content || existing.content,
            reasoning: result.reasoning ?? existing.reasoning,
            status: 'completed',
            error: null,
            completedAt: Date.now(),
            usage: result.usage ?? existing.usage,
            finishReason:
              result.finishReason ?? (result.stopped ? 'stopped' : null),
          })

          try {
            const result = await commands.streamChatCompletion(
              model,
              requestId,
              history,
              conversation.systemPrompt,
              conversation.extraJson
            )
            if (!get().activeRequests[requestId]) return requestId
            if (result.status === 'error') {
              finishRequest(
                requestId,
                conversationId,
                assistantId,
                message => ({
                  ...message,
                  status: 'failed',
                  error: result.error,
                  completedAt: Date.now(),
                })
              )
              toast.error(i18n.t('playground.chat.errors.sendMessage'), {
                description: result.error,
              })
            } else {
              finishRequest(requestId, conversationId, assistantId, message =>
                applyResult(result.data, message)
              )
            }
            await scheduleConversationPersistence()
            return requestId
          } catch (error) {
            if (!get().activeRequests[requestId]) return requestId
            finishRequest(requestId, conversationId, assistantId, message => ({
              ...message,
              status: 'failed',
              error: String(error),
              completedAt: Date.now(),
            }))
            toast.error(i18n.t('playground.chat.errors.sendMessage'), {
              description: String(error),
            })
            await scheduleConversationPersistence()
            return requestId
          }
        },

        stopChatCompletion: async conversationId => {
          const request = Object.values(get().activeRequests).find(
            item => item.conversationId === conversationId
          )
          if (!request) return
          try {
            const result = await commands.cancelChatCompletion(
              request.requestId
            )
            if (result.status === 'error') {
              toast.error(i18n.t('playground.chat.errors.stop'), {
                description: result.error,
              })
            }
          } catch (error) {
            toast.error(i18n.t('playground.chat.errors.stop'), {
              description: String(error),
            })
          }
        },

        applyChatStreamEvent: event => {
          const active = get().activeRequests[event.requestId]
          if (!active) return
          set(
            state => ({
              conversations: state.conversations.map(conversation => {
                if (conversation.id !== active.conversationId)
                  return conversation
                return {
                  ...conversation,
                  messages: conversation.messages.map(message => {
                    if (message.id !== active.messageId) return message
                    let next = message
                    if (event.reasoning) {
                      next = {
                        ...next,
                        reasoning: (next.reasoning ?? '') + event.reasoning,
                      }
                    }
                    if (event.delta) {
                      next = { ...next, content: next.content + event.delta }
                    }
                    if (event.usage) {
                      next = { ...next, usage: event.usage }
                    }
                    return next
                  }),
                }
              }),
            }),
            undefined,
            'applyChatStreamEvent'
          )
        },
      }
    },
    { name: 'chat-playground-store' }
  )
)
