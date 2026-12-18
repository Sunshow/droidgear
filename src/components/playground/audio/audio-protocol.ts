import type { TFunction } from 'i18next'
import type {
  AudioModelDraft,
  AudioMode,
  AudioProtocol,
} from '@/store/audio-playground-store'

/** Output formats accepted by Seed Audio 1.5. */
export const COMMON_AUDIO_OUTPUT_FORMATS = ['wav', 'mp3', 'pcm', 'ogg_opus']

/** Sample rates accepted by Seed Audio 1.5. */
export const COMMON_AUDIO_SAMPLE_RATES = [
  8000, 16000, 24000, 32000, 44100, 48000,
]

/** Suggested dubbing target languages. The field is free input. */
export const COMMON_AUDIO_TARGET_LANGUAGES = [
  'zh',
  'en',
  'ja',
  'ko',
  'fr',
  'de',
  'es',
  'ru',
  'pt',
  'it',
  'ar',
  'th',
  'vi',
  'id',
  'hi',
]

export interface AudioProtocolDefaults {
  outputFormats: string[]
  sampleRates: number[]
  targetLanguages: string[]
}

/** Shared defaults for every audio protocol; the per-model lists can be edited. */
export function audioProtocolDefaults(
  _protocol?: AudioProtocol
): AudioProtocolDefaults {
  return {
    outputFormats: [...COMMON_AUDIO_OUTPUT_FORMATS],
    sampleRates: [...COMMON_AUDIO_SAMPLE_RATES],
    targetLanguages: [...COMMON_AUDIO_TARGET_LANGUAGES],
  }
}

/** Options the create form's output format picker offers. */
export function audioOutputFormatOptions(
  formats: readonly string[] | undefined
): string[] {
  return formats && formats.length > 0
    ? [...formats]
    : [...COMMON_AUDIO_OUTPUT_FORMATS]
}

/** Options the create form's sample rate picker offers. */
export function audioSampleRateOptions(
  rates: readonly number[] | undefined
): string[] {
  const source = rates && rates.length > 0 ? rates : COMMON_AUDIO_SAMPLE_RATES
  return source.map(String)
}

/** Options the dub form's target language picker offers. */
export function audioTargetLanguageOptions(
  languages: readonly string[] | undefined
): string[] {
  return languages && languages.length > 0
    ? [...languages]
    : [...COMMON_AUDIO_TARGET_LANGUAGES]
}

export function audioProtocolOptions(
  t: TFunction
): { value: AudioProtocol; label: string }[] {
  return [
    {
      value: 'seed-audio',
      label: t('playground.audio.modelDialog.protocolSeedAudio'),
    },
  ]
}

export function audioProtocolLabel(
  t: TFunction,
  protocol: AudioProtocol
): string {
  return (
    audioProtocolOptions(t).find(option => option.value === protocol)?.label ??
    t('playground.audio.modelDialog.protocolSeedAudio')
  )
}

export function audioModeLabel(t: TFunction, mode: AudioMode): string {
  return t(`playground.audio.mode.${mode}`)
}

/** Builds playground models from a channel's `/v1/models` selection. */
export function buildImportedAudioModels(params: {
  models: { id: string; name: string | null }[]
  selectedIds: ReadonlySet<string>
  channelId: string
  tokenId: number | null
  protocols: ReadonlyMap<string, AudioProtocol>
}): AudioModelDraft[] {
  const defaults = audioProtocolDefaults()
  return params.models
    .filter(model => params.selectedIds.has(model.id))
    .map(model => ({
      name: model.name?.trim() || model.id,
      modelId: model.id,
      source: {
        kind: 'channel',
        channelId: params.channelId,
        tokenId: params.tokenId,
      },
      protocol: params.protocols.get(model.id) ?? 'seed-audio',
      outputFormats: defaults.outputFormats,
      sampleRates: defaults.sampleRates,
      targetLanguages: defaults.targetLanguages,
    }))
}
