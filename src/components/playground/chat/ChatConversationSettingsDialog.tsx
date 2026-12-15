import { useState } from 'react'
import { useTranslation } from 'react-i18next'
import { Button } from '@/components/ui/button'
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from '@/components/ui/dialog'
import { Label } from '@/components/ui/label'
import { Textarea } from '@/components/ui/textarea'
import {
  useChatPlaygroundStore,
  type ChatConversation,
} from '@/store/chat-playground-store'
import { isJsonObjectOrEmpty } from '../shared/format'

/** Mounted only while open, so the fields start from the saved conversation. */
export function ChatConversationSettingsDialog({
  conversation,
  onClose,
}: {
  conversation: ChatConversation
  onClose: () => void
}) {
  const { t } = useTranslation()
  const [systemPrompt, setSystemPrompt] = useState(conversation.systemPrompt)
  const [extraJson, setExtraJson] = useState(conversation.extraJson)
  const jsonValid = isJsonObjectOrEmpty(extraJson)
  const [isSaving, setIsSaving] = useState(false)

  const handleSave = async () => {
    if (!jsonValid || isSaving) return
    setIsSaving(true)
    try {
      await useChatPlaygroundStore
        .getState()
        .updateConversationSettings(conversation.id, {
          systemPrompt,
          extraJson,
        })
      onClose()
    } finally {
      setIsSaving(false)
    }
  }

  return (
    <Dialog
      open
      onOpenChange={next => {
        if (!next) onClose()
      }}
    >
      <DialogContent
        className="sm:max-w-lg"
        onCloseAutoFocus={event => event.preventDefault()}
      >
        <DialogHeader>
          <DialogTitle>{t('playground.chat.thread.settings')}</DialogTitle>
          <DialogDescription>
            {t('playground.chat.thread.settingsDescription')}
          </DialogDescription>
        </DialogHeader>

        <div className="grid gap-3">
          <div className="grid gap-2">
            <Label htmlFor="chat-system-prompt">
              {t('playground.chat.thread.systemPrompt')}
            </Label>
            <Textarea
              id="chat-system-prompt"
              value={systemPrompt}
              onChange={event => setSystemPrompt(event.target.value)}
              placeholder={t('playground.chat.thread.systemPromptPlaceholder')}
              className="min-h-24 resize-y"
            />
          </div>
          <div className="grid gap-2">
            <Label htmlFor="chat-extra-json">
              {t('playground.chat.thread.advanced')}
            </Label>
            <Textarea
              id="chat-extra-json"
              value={extraJson}
              onChange={event => setExtraJson(event.target.value)}
              placeholder={'{\n  "temperature": 0.7\n}'}
              className="min-h-24 resize-y font-mono text-xs"
              aria-invalid={!jsonValid}
            />
            <p
              className={
                jsonValid
                  ? 'text-xs text-muted-foreground'
                  : 'text-xs text-destructive'
              }
            >
              {jsonValid
                ? t('playground.chat.thread.advancedHint')
                : t('playground.chat.thread.invalidJson')}
            </p>
          </div>
        </div>

        <div className="flex justify-end gap-2">
          <Button variant="outline" onClick={onClose}>
            {t('common.cancel')}
          </Button>
          <Button
            onClick={() => void handleSave()}
            disabled={!jsonValid || isSaving}
          >
            {t('common.save')}
          </Button>
        </div>
      </DialogContent>
    </Dialog>
  )
}
