import { useState } from 'react'
import { useTranslation } from 'react-i18next'
import { convertFileSrc } from '@tauri-apps/api/core'
import { revealItemInDir } from '@tauri-apps/plugin-opener'
import { toast } from 'sonner'
import {
  AudioLines,
  Check,
  Copy,
  Download,
  FolderOpen,
  ListRestart,
  Loader2,
  RotateCcw,
  Trash2,
} from 'lucide-react'
import { Button } from '@/components/ui/button'
import { Separator } from '@/components/ui/separator'
import { commands } from '@/lib/bindings'
import { logger } from '@/lib/logger'
import { mediaFileName } from '@/lib/playground-utils'
import {
  isRunningAudioTask,
  useAudioPlaygroundStore,
  type AudioAsset,
  type AudioTask,
} from '@/store/audio-playground-store'
import { formatDateTime, parseList } from '../shared/format'
import { audioModeLabel, audioProtocolLabel } from './audio-protocol'
import { AudioTaskStatusBadge } from './AudioTaskStatus'

function MetaRow({ label, value }: { label: string; value: React.ReactNode }) {
  return (
    <div className="contents">
      <span className="text-muted-foreground">{label}</span>
      <span className="min-w-0 break-all">{value}</span>
    </div>
  )
}

function audioAssetSrc(asset: AudioAsset): string | null {
  if (asset.localPath) return convertFileSrc(asset.localPath)
  return asset.url
}

function trackLabel(asset: AudioAsset, index: number): string {
  if (asset.trackType && asset.trackType !== 'audio_url') {
    return asset.trackType
  }
  return `#${index + 1}`
}

function AudioStage({
  task,
  onSave,
}: {
  task: AudioTask
  onSave: (asset: AudioAsset, index: number, baseName: string) => void
}) {
  const { t } = useTranslation()

  if (isRunningAudioTask(task)) {
    return (
      <div className="flex h-full min-h-40 flex-col items-center justify-center gap-3 p-6 text-center text-sm text-muted-foreground">
        <Loader2 className="size-8 animate-spin opacity-60" />
        <span>{t('playground.audio.detail.generating')}</span>
      </div>
    )
  }
  if (task.status === 'failed') {
    return (
      <div className="flex h-full min-h-40 flex-col items-center justify-center gap-3 p-6 text-center text-sm text-destructive">
        <AudioLines className="size-8 opacity-80" />
        <span className="max-w-md">{task.error}</span>
      </div>
    )
  }
  if (task.tracks.length === 0) {
    return (
      <div className="flex h-full min-h-40 flex-col items-center justify-center gap-3 p-6 text-center text-sm text-muted-foreground">
        <AudioLines className="size-8 opacity-60" />
        <span>{t('playground.audio.detail.empty')}</span>
      </div>
    )
  }
  return (
    <div className="space-y-3">
      {task.tracks.map((asset, index) => {
        const sourceUrl = audioAssetSrc(asset)
        const label = trackLabel(asset, index)
        return (
          <div
            key={`${index}-${asset.url ?? asset.localPath ?? 'track'}`}
            className="rounded-md border bg-card p-3"
          >
            <div className="mb-2 flex items-center justify-between gap-2">
              <span className="min-w-0 flex-1 truncate text-sm font-medium">
                {label}
              </span>
              {asset.mimeType && (
                <span className="shrink-0 font-mono text-[11px] text-muted-foreground">
                  {asset.mimeType}
                </span>
              )}
              {sourceUrl && (
                <Button
                  variant="ghost"
                  size="icon-sm"
                  title={t('playground.audio.detail.saveTrack', {
                    index: index + 1,
                  })}
                  aria-label={t('playground.audio.detail.saveTrack', {
                    index: index + 1,
                  })}
                  onClick={() =>
                    onSave(asset, index, `${task.id}-${index + 1}`)
                  }
                >
                  <Download />
                </Button>
              )}
            </div>
            {sourceUrl ? (
              <audio
                src={sourceUrl}
                controls
                preload="metadata"
                className="w-full"
              />
            ) : (
              <p className="text-xs text-destructive">
                {t('playground.audio.detail.loadFailed')}
              </p>
            )}
            {asset.description && (
              <p className="mt-2 text-xs whitespace-pre-wrap text-muted-foreground">
                {asset.description}
              </p>
            )}
          </div>
        )
      })}
    </div>
  )
}

export function AudioTaskDetail() {
  const { t } = useTranslation()
  const task = useAudioPlaygroundStore(state =>
    state.audioTasks.find(item => item.id === state.selectedAudioTaskId)
  )
  const [copied, setCopied] = useState(false)

  if (!task) {
    return (
      <div className="flex h-full items-center justify-center p-6 text-sm text-muted-foreground">
        {t('playground.audio.detail.selectHint')}
      </div>
    )
  }

  const running = isRunningAudioTask(task)
  const firstTrack = task.tracks[0]
  const store = useAudioPlaygroundStore.getState()

  const handleCopyId = async () => {
    await navigator.clipboard.writeText(task.id)
    setCopied(true)
    setTimeout(() => setCopied(false), 1500)
  }

  const reportSaveFailure = (error: unknown) => {
    logger.error('Failed to save the audio', { error })
    toast.error(t('playground.audio.detail.saveFailed'))
  }

  const saveTrack = async (
    asset: AudioAsset,
    _index: number,
    baseName: string
  ) => {
    try {
      const result = await commands.savePlaygroundMediaAs(
        asset.localPath,
        asset.url,
        mediaFileName(
          baseName,
          asset.localPath ?? asset.url,
          task.params.outputFormat || 'wav'
        )
      )
      if (result.status === 'error') {
        reportSaveFailure(result.error)
        return
      }
      if (result.data) {
        toast.success(t('playground.audio.detail.saved', { path: result.data }))
      }
    } catch (error) {
      reportSaveFailure(error)
    }
  }

  const handleLoadParams = () => {
    store.updateAudioDraft({ modelId: task.modelId, ...task.params })
  }

  const referenceAudios = parseList(task.params.referenceAudios)
  const watermarkLabel =
    task.params.watermark === 'true'
      ? t('playground.audio.create.watermarkEnabled')
      : task.params.watermark === 'false'
        ? t('playground.audio.create.watermarkDisabled')
        : t('playground.audio.create.watermarkDefault')
  const title = task.params.prompt || audioModeLabel(t, task.params.mode)

  return (
    <div className="flex h-full flex-col">
      <div className="flex flex-wrap items-center gap-x-3 gap-y-1 border-b px-4 py-2">
        <AudioTaskStatusBadge status={task.status} />
        <button
          type="button"
          onClick={() => void handleCopyId()}
          className="flex min-w-0 max-w-40 items-center gap-1 font-mono text-xs text-muted-foreground hover:text-foreground"
          title={task.id}
        >
          <span className="truncate">{task.id}</span>
          {copied ? (
            <Check className="size-3 shrink-0" />
          ) : (
            <Copy className="size-3 shrink-0" />
          )}
        </button>
        <div className="ms-auto flex shrink-0 items-center gap-1">
          {!running && (
            <>
              {firstTrack && (
                <Button
                  variant="ghost"
                  size="sm"
                  onClick={() => void saveTrack(firstTrack, 0, task.id)}
                >
                  <Download />
                  {t('playground.audio.detail.saveAs')}
                </Button>
              )}
              {firstTrack?.localPath && (
                <Button
                  variant="ghost"
                  size="icon-sm"
                  title={t('playground.audio.detail.reveal')}
                  aria-label={t('playground.audio.detail.reveal')}
                  onClick={() => {
                    const path = firstTrack.localPath
                    if (path) void revealItemInDir(path)
                  }}
                >
                  <FolderOpen />
                </Button>
              )}
              <Button
                variant="ghost"
                size="sm"
                onClick={() => void store.rerunAudioTask(task.id)}
              >
                <RotateCcw />
                {t('playground.audio.detail.rerun')}
              </Button>
            </>
          )}
          <Button
            variant="ghost"
            size="icon-sm"
            title={t('common.delete')}
            aria-label={t('common.delete')}
            onClick={() => void store.deleteAudioTask(task.id)}
          >
            <Trash2 />
          </Button>
        </div>
      </div>

      <div className="max-h-[55%] w-full shrink-0 overflow-auto border-b bg-muted/20 p-4">
        <AudioStage key={task.id} task={task} onSave={saveTrack} />
      </div>

      <div className="min-h-0 flex-1 space-y-3 overflow-auto p-4">
        <div className="flex items-start justify-between gap-2">
          <p className="text-sm whitespace-pre-wrap">{title}</p>
          <Button
            variant="outline"
            size="sm"
            className="shrink-0"
            onClick={handleLoadParams}
          >
            <ListRestart />
            {t('playground.audio.detail.loadParams')}
          </Button>
        </div>
        <Separator />
        <div className="grid grid-cols-[auto_minmax(0,1fr)] items-start gap-x-3 gap-y-1.5 text-sm">
          <MetaRow
            label={t('playground.audio.create.model')}
            value={task.modelName}
          />
          <MetaRow
            label={t('playground.audio.detail.protocol')}
            value={audioProtocolLabel(t, task.model.protocol)}
          />
          <MetaRow
            label={t('playground.audio.create.mode')}
            value={audioModeLabel(t, task.params.mode)}
          />
          <MetaRow
            label={t('playground.audio.create.outputFormat')}
            value={
              task.params.outputFormat || t('playground.audio.create.default')
            }
          />
          <MetaRow
            label={t('playground.audio.create.sampleRate')}
            value={
              task.params.sampleRate || t('playground.audio.create.default')
            }
          />
          {task.params.speechRate && (
            <MetaRow
              label={t('playground.audio.create.speechRate')}
              value={task.params.speechRate}
            />
          )}
          {task.params.loudnessRate && (
            <MetaRow
              label={t('playground.audio.create.loudnessRate')}
              value={task.params.loudnessRate}
            />
          )}
          {task.params.pitchRate && (
            <MetaRow
              label={t('playground.audio.create.pitchRate')}
              value={task.params.pitchRate}
            />
          )}
          {task.params.targetLanguage && (
            <MetaRow
              label={t('playground.audio.create.targetLanguage')}
              value={task.params.targetLanguage}
            />
          )}
          {referenceAudios.length > 0 && (
            <MetaRow
              label={t('playground.audio.create.referenceAudios')}
              value={
                <span className="font-mono text-xs">
                  {referenceAudios.join('\n')}
                </span>
              }
            />
          )}
          {task.params.referenceVideo && (
            <MetaRow
              label={t('playground.audio.create.referenceVideo')}
              value={
                <span className="font-mono text-xs">
                  {task.params.referenceVideo}
                </span>
              }
            />
          )}
          {task.params.referenceImage && (
            <MetaRow
              label={t('playground.audio.create.referenceImage')}
              value={
                <span className="font-mono text-xs">
                  {task.params.referenceImage}
                </span>
              }
            />
          )}
          {task.params.separateAudio && (
            <MetaRow
              label={t('playground.audio.create.separateAudio')}
              value={
                <span className="font-mono text-xs">
                  {task.params.separateAudio}
                </span>
              }
            />
          )}
          {task.params.dubVideo && (
            <MetaRow
              label={t('playground.audio.create.dubVideo')}
              value={
                <span className="font-mono text-xs">
                  {task.params.dubVideo}
                </span>
              }
            />
          )}
          {task.params.include && (
            <MetaRow
              label={t('playground.audio.create.include')}
              value={task.params.include}
            />
          )}
          {task.params.mode !== 'separate' && (
            <MetaRow
              label={t('playground.audio.create.watermark')}
              value={watermarkLabel}
            />
          )}
          <MetaRow
            label={t('playground.audio.detail.createdAt')}
            value={formatDateTime(task.createdAt)}
          />
          {task.completedAt && (
            <MetaRow
              label={t('playground.audio.detail.elapsed')}
              value={t('playground.audio.detail.seconds', {
                count: Math.max(
                  0,
                  Math.round((task.completedAt - task.createdAt) / 1000)
                ),
              })}
            />
          )}
        </div>
        {task.responseText && (
          <div className="space-y-1">
            <p className="text-xs font-medium text-muted-foreground">
              {t('playground.audio.detail.responseText')}
            </p>
            <p className="text-sm whitespace-pre-wrap">{task.responseText}</p>
          </div>
        )}
        {task.params.extraJson.trim() && (
          <pre className="overflow-auto rounded-md bg-muted p-3 font-mono text-xs">
            {task.params.extraJson}
          </pre>
        )}
      </div>
    </div>
  )
}
