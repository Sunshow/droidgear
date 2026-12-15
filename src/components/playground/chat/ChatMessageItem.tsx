import { useState } from 'react'
import { useTranslation } from 'react-i18next'
import { writeText } from '@tauri-apps/plugin-clipboard-manager'
import type { BundledTheme } from 'shiki'
import { Streamdown } from 'streamdown'
import { Check, Copy, Loader2 } from 'lucide-react'
import { cn } from '@/lib/utils'
import type { ChatMessage } from '@/store/chat-playground-store'

export function ChatMessageItem({
  message,
  shikiTheme,
}: {
  message: ChatMessage
  shikiTheme: [BundledTheme, BundledTheme]
}) {
  const { t } = useTranslation()
  const [copied, setCopied] = useState(false)
  const isUser = message.role === 'user'
  const streaming = message.status === 'streaming'
  const hasContent = message.content.trim() !== ''
  const reasoning = message.reasoning ?? ''
  const hasReasoning = reasoning.trim() !== ''
  const [reasoningOpen, setReasoningOpen] = useState(streaming)

  const handleCopy = async () => {
    try {
      await writeText(message.content)
      setCopied(true)
      setTimeout(() => setCopied(false), 1500)
    } catch {
      // Clipboard errors are non-fatal; the message stays selectable.
    }
  }

  return (
    <div
      className={cn('flex w-full', isUser ? 'justify-end' : 'justify-start')}
    >
      <div
        className={cn(
          'flex min-w-0 max-w-[88%] flex-col gap-1',
          isUser ? 'items-end' : 'items-start'
        )}
      >
        <div
          className={cn(
            'min-w-0 max-w-full rounded-lg px-3 py-2 text-sm',
            isUser
              ? 'bg-primary text-primary-foreground'
              : 'bg-muted text-foreground'
          )}
        >
          {!isUser && hasReasoning && (
            <details
              className="mb-2 rounded border border-border/60 bg-background/50 px-2 py-1.5 text-xs text-muted-foreground"
              open={reasoningOpen}
              onToggle={event => setReasoningOpen(event.currentTarget.open)}
            >
              <summary className="cursor-pointer select-none font-medium">
                {t('playground.chat.thread.reasoning')}
              </summary>
              <p className="mt-1 whitespace-pre-wrap break-words">
                {reasoning}
              </p>
            </details>
          )}

          {isUser ? (
            <p className="whitespace-pre-wrap break-words">{message.content}</p>
          ) : hasContent ? (
            <div className="min-w-0 break-words">
              <Streamdown shikiTheme={shikiTheme}>{message.content}</Streamdown>
            </div>
          ) : streaming ? (
            <div className="flex items-center gap-2 text-muted-foreground">
              <Loader2 className="size-4 animate-spin" />
              <span>{t('playground.chat.thread.waiting')}</span>
            </div>
          ) : (
            <p className="text-muted-foreground">
              {t('playground.chat.thread.emptyResponse')}
            </p>
          )}

          {message.error && (
            <p className="mt-1.5 whitespace-pre-wrap break-words text-xs text-destructive">
              {message.error}
            </p>
          )}
        </div>

        {!isUser && message.status !== 'streaming' && (
          <div className="flex flex-wrap items-center gap-x-2 gap-y-1 text-[11px] text-muted-foreground">
            {message.modelName && <span>{message.modelName}</span>}
            {message.usage && (
              <span>
                {t('playground.chat.thread.usage', {
                  prompt: message.usage.promptTokens,
                  completion: message.usage.completionTokens,
                })}
              </span>
            )}
            {message.finishReason === 'stopped' && (
              <span>{t('playground.chat.thread.stopped')}</span>
            )}
            {hasContent && (
              <button
                type="button"
                className="inline-flex items-center gap-1 hover:text-foreground"
                title={t('common.copy')}
                aria-label={t('common.copy')}
                onClick={() => void handleCopy()}
              >
                {copied ? (
                  <Check className="size-3" />
                ) : (
                  <Copy className="size-3" />
                )}
                {copied ? t('common.copied') : t('common.copy')}
              </button>
            )}
          </div>
        )}
      </div>
    </div>
  )
}
