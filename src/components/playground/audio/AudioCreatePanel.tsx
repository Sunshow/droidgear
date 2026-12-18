import { useTranslation } from 'react-i18next'
import { Eraser, Loader2, Sparkles } from 'lucide-react'
import { Button } from '@/components/ui/button'
import { IdPicker } from '@/components/ui/id-picker'
import { Input } from '@/components/ui/input'
import { Label } from '@/components/ui/label'
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from '@/components/ui/select'
import { Textarea } from '@/components/ui/textarea'
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group'
import {
  useAudioPlaygroundStore,
  type AudioDraft,
  type AudioMode,
  type AudioTaskParams,
} from '@/store/audio-playground-store'
import { isJsonObjectOrEmpty, parseList } from '../shared/format'
import {
  audioModeLabel,
  audioOutputFormatOptions,
  audioSampleRateOptions,
  audioTargetLanguageOptions,
  COMMON_AUDIO_OUTPUT_FORMATS,
} from './audio-protocol'

const CLEARED_FIELDS = {
  prompt: '',
  referenceAudios: '',
  referenceVideo: '',
  referenceImage: '',
  separateAudio: '',
  dubVideo: '',
  targetLanguage: '',
  outputFormat: '',
  sampleRate: '',
  speechRate: '',
  loudnessRate: '',
  pitchRate: '',
  include: '',
  watermark: '',
  extraJson: '',
}

function paramsForDraft(draft: AudioDraft): AudioTaskParams {
  const generate = draft.mode === 'generate'
  const separate = draft.mode === 'separate'
  const dub = draft.mode === 'dub'
  return {
    mode: draft.mode,
    prompt: dub ? '' : draft.prompt.trim(),
    referenceAudios: generate ? draft.referenceAudios.trim() : '',
    referenceVideo: generate ? draft.referenceVideo.trim() : '',
    referenceImage: generate ? draft.referenceImage.trim() : '',
    separateAudio: separate ? draft.separateAudio.trim() : '',
    dubVideo: dub ? draft.dubVideo.trim() : '',
    targetLanguage: dub ? draft.targetLanguage.trim() : '',
    outputFormat: draft.outputFormat.trim(),
    sampleRate: draft.sampleRate.trim(),
    speechRate: generate ? draft.speechRate.trim() : '',
    loudnessRate: generate ? draft.loudnessRate.trim() : '',
    pitchRate: generate ? draft.pitchRate.trim() : '',
    include: separate ? '' : draft.include.trim(),
    watermark: separate ? '' : draft.watermark,
    extraJson: draft.extraJson,
  }
}

export function AudioCreatePanel() {
  const { t } = useTranslation()
  const models = useAudioPlaygroundStore(state => state.audioModels)
  const draft = useAudioPlaygroundStore(state => state.audioDraft)
  const updateDraft = useAudioPlaygroundStore(state => state.updateAudioDraft)
  const isCreating = useAudioPlaygroundStore(state => state.isCreating)

  const model = models.find(item => item.id === draft.modelId)
  const outputFormatOptions = audioOutputFormatOptions(model?.outputFormats)
  const sampleRateOptions = audioSampleRateOptions(model?.sampleRates)
  const targetLanguageOptions = audioTargetLanguageOptions(
    model?.targetLanguages
  )
  const referenceAudioList = parseList(draft.referenceAudios)
  const imageConflict =
    draft.mode === 'generate' &&
    draft.referenceImage.trim() !== '' &&
    (referenceAudioList.length > 0 || draft.referenceVideo.trim() !== '')
  const jsonValid = isJsonObjectOrEmpty(draft.extraJson)
  const outputFormat = draft.outputFormat.trim()
  const outputFormatValid =
    outputFormat === '' || COMMON_AUDIO_OUTPUT_FORMATS.includes(outputFormat)
  const sampleRateValid = /^\d*$/.test(draft.sampleRate.trim())
  const modeValid =
    draft.mode === 'generate'
      ? draft.prompt.trim() !== '' &&
        referenceAudioList.length <= 6 &&
        !imageConflict
      : draft.mode === 'separate'
        ? draft.prompt.trim() !== '' && draft.separateAudio.trim() !== ''
        : draft.dubVideo.trim() !== '' && draft.targetLanguage.trim() !== ''
  const canSubmit =
    model !== undefined &&
    jsonValid &&
    outputFormatValid &&
    sampleRateValid &&
    modeValid &&
    !isCreating
  const hasDraftContent =
    draft.prompt.trim() !== '' ||
    draft.referenceAudios.trim() !== '' ||
    draft.referenceVideo.trim() !== '' ||
    draft.referenceImage.trim() !== '' ||
    draft.separateAudio.trim() !== '' ||
    draft.dubVideo.trim() !== '' ||
    draft.targetLanguage.trim() !== '' ||
    draft.outputFormat.trim() !== '' ||
    draft.sampleRate.trim() !== '' ||
    draft.speechRate.trim() !== '' ||
    draft.loudnessRate.trim() !== '' ||
    draft.pitchRate.trim() !== '' ||
    draft.include.trim() !== '' ||
    draft.watermark !== '' ||
    draft.extraJson.trim() !== ''

  const handleSubmit = async () => {
    if (!model || !canSubmit) return
    await useAudioPlaygroundStore
      .getState()
      .createAudioTask(model.id, paramsForDraft(draft))
  }

  return (
    <div className="flex h-full flex-col">
      <div className="min-h-0 flex-1 space-y-4 overflow-auto p-4">
        <div className="grid gap-2">
          <Label>{t('playground.audio.create.mode')}</Label>
          <ToggleGroup
            type="single"
            variant="outline"
            size="sm"
            value={draft.mode}
            onValueChange={value => {
              if (value) updateDraft({ mode: value as AudioMode })
            }}
          >
            {(['generate', 'separate', 'dub'] as const).map(mode => (
              <ToggleGroupItem key={mode} value={mode} className="px-3 text-xs">
                {audioModeLabel(t, mode)}
              </ToggleGroupItem>
            ))}
          </ToggleGroup>
        </div>

        {draft.mode !== 'dub' && (
          <div className="grid gap-2">
            <Label htmlFor="audio-prompt">
              {draft.mode === 'generate'
                ? t('playground.audio.create.prompt')
                : t('playground.audio.create.separationPrompt')}
            </Label>
            <Textarea
              id="audio-prompt"
              value={draft.prompt}
              onChange={event => updateDraft({ prompt: event.target.value })}
              placeholder={
                draft.mode === 'generate'
                  ? t('playground.audio.create.promptPlaceholder')
                  : t('playground.audio.create.separationPromptPlaceholder')
              }
              className="min-h-24 resize-y"
              onKeyDown={event => {
                if (event.key === 'Enter' && (event.metaKey || event.ctrlKey)) {
                  event.preventDefault()
                  void handleSubmit()
                }
              }}
            />
          </div>
        )}

        {draft.mode === 'generate' && (
          <>
            <div className="grid gap-2">
              <Label htmlFor="audio-reference-audios">
                {t('playground.audio.create.referenceAudios')}
              </Label>
              <Textarea
                id="audio-reference-audios"
                value={draft.referenceAudios}
                onChange={event =>
                  updateDraft({ referenceAudios: event.target.value })
                }
                placeholder={t(
                  'playground.audio.create.referenceAudiosPlaceholder'
                )}
                className="min-h-20 font-mono text-xs"
              />
              <p className="text-xs text-muted-foreground">
                {t('playground.audio.create.referenceAudiosHint', {
                  count: referenceAudioList.length,
                })}
              </p>
            </div>

            <div className="grid gap-2">
              <Label htmlFor="audio-reference-video">
                {t('playground.audio.create.referenceVideo')}
              </Label>
              <Input
                id="audio-reference-video"
                value={draft.referenceVideo}
                onChange={event =>
                  updateDraft({ referenceVideo: event.target.value })
                }
                placeholder="https://example.com/clip.mp4"
                className="font-mono text-xs"
              />
            </div>

            <div className="grid gap-2">
              <Label htmlFor="audio-reference-image">
                {t('playground.audio.create.referenceImage')}
              </Label>
              <Input
                id="audio-reference-image"
                value={draft.referenceImage}
                onChange={event =>
                  updateDraft({ referenceImage: event.target.value })
                }
                placeholder="https://example.com/stage.png"
                className="font-mono text-xs"
              />
              <p
                className={
                  imageConflict
                    ? 'text-xs text-destructive'
                    : 'text-xs text-muted-foreground'
                }
              >
                {imageConflict
                  ? t('playground.audio.create.imageConflict')
                  : t('playground.audio.create.referenceImageHint')}
              </p>
            </div>
          </>
        )}

        {draft.mode === 'separate' && (
          <div className="grid gap-2">
            <Label htmlFor="audio-separate-source">
              {t('playground.audio.create.separateAudio')}
            </Label>
            <Input
              id="audio-separate-source"
              value={draft.separateAudio}
              onChange={event =>
                updateDraft({ separateAudio: event.target.value })
              }
              placeholder="https://example.com/mix.wav"
              className="font-mono text-xs"
            />
            <p className="text-xs text-muted-foreground">
              {t('playground.audio.create.separateAudioHint')}
            </p>
          </div>
        )}

        {draft.mode === 'dub' && (
          <>
            <div className="grid gap-2">
              <Label htmlFor="audio-dub-source">
                {t('playground.audio.create.dubVideo')}
              </Label>
              <Input
                id="audio-dub-source"
                value={draft.dubVideo}
                onChange={event =>
                  updateDraft({ dubVideo: event.target.value })
                }
                placeholder="https://example.com/source.mp4"
                className="font-mono text-xs"
              />
              <p className="text-xs text-muted-foreground">
                {t('playground.audio.create.dubVideoHint')}
              </p>
            </div>
            <div className="grid gap-2">
              <Label htmlFor="audio-target-language">
                {t('playground.audio.create.targetLanguage')}
              </Label>
              <div className="flex gap-2">
                <Input
                  id="audio-target-language"
                  value={draft.targetLanguage}
                  onChange={event =>
                    updateDraft({ targetLanguage: event.target.value })
                  }
                  placeholder={targetLanguageOptions[0] ?? 'ja'}
                  className="min-w-0 flex-1 font-mono text-xs"
                />
                <IdPicker
                  label={t('playground.audio.create.targetLanguage')}
                  value={draft.targetLanguage}
                  options={targetLanguageOptions}
                  onPick={value => updateDraft({ targetLanguage: value })}
                />
              </div>
              <p className="text-xs text-muted-foreground">
                {t('playground.audio.create.targetLanguageHint')}
              </p>
            </div>
          </>
        )}

        <div className="grid grid-cols-2 gap-3">
          <div className="grid gap-2">
            <Label htmlFor="audio-output-format">
              {t('playground.audio.create.outputFormat')}
            </Label>
            <div className="flex gap-2">
              <Input
                id="audio-output-format"
                value={draft.outputFormat}
                onChange={event =>
                  updateDraft({ outputFormat: event.target.value })
                }
                placeholder={outputFormatOptions[0] ?? 'wav'}
                className="min-w-0 flex-1 font-mono text-xs"
                aria-invalid={!outputFormatValid}
              />
              <IdPicker
                label={t('playground.audio.create.outputFormat')}
                value={draft.outputFormat}
                options={outputFormatOptions}
                onPick={value => updateDraft({ outputFormat: value })}
              />
            </div>
          </div>
          <div className="grid gap-2">
            <Label htmlFor="audio-sample-rate">
              {t('playground.audio.create.sampleRate')}
            </Label>
            <div className="flex gap-2">
              <Input
                id="audio-sample-rate"
                value={draft.sampleRate}
                onChange={event =>
                  updateDraft({ sampleRate: event.target.value })
                }
                placeholder={sampleRateOptions[0] ?? '24000'}
                inputMode="numeric"
                className="min-w-0 flex-1 font-mono text-xs"
                aria-invalid={!sampleRateValid}
              />
              <IdPicker
                label={t('playground.audio.create.sampleRate')}
                value={draft.sampleRate}
                options={sampleRateOptions}
                onPick={value => updateDraft({ sampleRate: value })}
              />
            </div>
          </div>
        </div>

        {draft.mode === 'generate' && (
          <div className="grid grid-cols-3 gap-3">
            <div className="grid gap-2">
              <Label htmlFor="audio-speech-rate">
                {t('playground.audio.create.speechRate')}
              </Label>
              <Input
                id="audio-speech-rate"
                value={draft.speechRate}
                onChange={event =>
                  updateDraft({ speechRate: event.target.value })
                }
                placeholder="0"
                inputMode="numeric"
                className="font-mono text-xs"
              />
            </div>
            <div className="grid gap-2">
              <Label htmlFor="audio-loudness-rate">
                {t('playground.audio.create.loudnessRate')}
              </Label>
              <Input
                id="audio-loudness-rate"
                value={draft.loudnessRate}
                onChange={event =>
                  updateDraft({ loudnessRate: event.target.value })
                }
                placeholder="0"
                inputMode="numeric"
                className="font-mono text-xs"
              />
            </div>
            <div className="grid gap-2">
              <Label htmlFor="audio-pitch-rate">
                {t('playground.audio.create.pitchRate')}
              </Label>
              <Input
                id="audio-pitch-rate"
                value={draft.pitchRate}
                onChange={event =>
                  updateDraft({ pitchRate: event.target.value })
                }
                placeholder="0"
                inputMode="numeric"
                className="font-mono text-xs"
              />
            </div>
          </div>
        )}

        {draft.mode !== 'separate' && (
          <>
            <div className="grid gap-2">
              <Label htmlFor="audio-include">
                {t('playground.audio.create.include')}
              </Label>
              <Input
                id="audio-include"
                value={draft.include}
                onChange={event => updateDraft({ include: event.target.value })}
                placeholder="subtitles.srt"
                className="font-mono text-xs"
              />
              <p className="text-xs text-muted-foreground">
                {t('playground.audio.create.includeHint')}
              </p>
            </div>

            <div className="grid gap-2">
              <Label htmlFor="audio-watermark">
                {t('playground.audio.create.watermark')}
              </Label>
              <Select
                value={draft.watermark === '' ? 'default' : draft.watermark}
                onValueChange={value =>
                  updateDraft({ watermark: value === 'default' ? '' : value })
                }
              >
                <SelectTrigger
                  id="audio-watermark"
                  className="w-full"
                  aria-label={t('playground.audio.create.watermark')}
                >
                  <SelectValue />
                </SelectTrigger>
                <SelectContent>
                  <SelectItem value="default">
                    {t('playground.audio.create.watermarkDefault')}
                  </SelectItem>
                  <SelectItem value="true">
                    {t('playground.audio.create.watermarkEnabled')}
                  </SelectItem>
                  <SelectItem value="false">
                    {t('playground.audio.create.watermarkDisabled')}
                  </SelectItem>
                </SelectContent>
              </Select>
            </div>
          </>
        )}

        <details className="group rounded-md border">
          <summary className="cursor-pointer select-none px-3 py-2 text-sm font-medium">
            {t('playground.audio.create.advanced')}
          </summary>
          <div className="grid gap-2 border-t p-3">
            <Textarea
              value={draft.extraJson}
              onChange={event => updateDraft({ extraJson: event.target.value })}
              placeholder={'{\n  "seed": 42\n}'}
              className="min-h-24 font-mono text-xs"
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
                ? t('playground.audio.create.advancedHint')
                : t('playground.audio.create.invalidJson')}
            </p>
          </div>
        </details>
      </div>

      <div className="flex items-center justify-between gap-2 border-t p-3">
        <span className="text-xs text-muted-foreground">
          {t('playground.audio.create.costHint')}
        </span>
        <div className="flex items-center gap-2">
          <Button
            variant="ghost"
            size="icon"
            title={t('playground.audio.create.clear')}
            aria-label={t('playground.audio.create.clear')}
            disabled={!hasDraftContent}
            onClick={() => updateDraft(CLEARED_FIELDS)}
          >
            <Eraser />
          </Button>
          <Button onClick={() => void handleSubmit()} disabled={!canSubmit}>
            {isCreating ? <Loader2 className="animate-spin" /> : <Sparkles />}
            {isCreating
              ? t('playground.audio.create.creating')
              : t('playground.audio.create.submit')}
          </Button>
        </div>
      </div>
    </div>
  )
}
