import { describe, expect, it } from 'vitest'
import type { AudioProtocol } from '@/store/audio-playground-store'
import {
  audioOutputFormatOptions,
  audioProtocolDefaults,
  audioSampleRateOptions,
  audioTargetLanguageOptions,
  buildImportedAudioModels,
  COMMON_AUDIO_OUTPUT_FORMATS,
  COMMON_AUDIO_SAMPLE_RATES,
  COMMON_AUDIO_TARGET_LANGUAGES,
} from './audio-protocol'

function protocolMap(ids: string[], protocol: AudioProtocol) {
  return new Map(ids.map(id => [id, protocol]))
}

describe('audioProtocolDefaults', () => {
  it('exposes the Seed Audio output, rate and language suggestions', () => {
    const defaults = audioProtocolDefaults('seed-audio')
    expect(defaults.outputFormats).toEqual(COMMON_AUDIO_OUTPUT_FORMATS)
    expect(defaults.sampleRates).toEqual(COMMON_AUDIO_SAMPLE_RATES)
    expect(defaults.targetLanguages).toEqual(COMMON_AUDIO_TARGET_LANGUAGES)
    expect(defaults.outputFormats).toContain('ogg_opus')
    expect(defaults.sampleRates).toContain(48000)
    expect(defaults.targetLanguages).toContain('ja')
  })
})

describe('picker suggestions', () => {
  it('keeps the model lists when they are defined', () => {
    expect(audioOutputFormatOptions(['wav', 'mp3'])).toEqual(['wav', 'mp3'])
    expect(audioSampleRateOptions([16000, 24000])).toEqual(['16000', '24000'])
    expect(audioTargetLanguageOptions(['ja', 'en'])).toEqual(['ja', 'en'])
  })

  it('falls back to the shared lists when the model has none', () => {
    expect(audioOutputFormatOptions([])).toEqual(COMMON_AUDIO_OUTPUT_FORMATS)
    expect(audioSampleRateOptions([])).toEqual(
      COMMON_AUDIO_SAMPLE_RATES.map(String)
    )
    expect(audioTargetLanguageOptions(undefined)).toEqual(
      COMMON_AUDIO_TARGET_LANGUAGES
    )
  })
})

describe('buildImportedAudioModels', () => {
  it('imports every selected model without filtering its id', () => {
    const drafts = buildImportedAudioModels({
      models: [
        { id: 'seed-audio-1-5', name: 'Seed Audio 1.5' },
        { id: 'seed-audio-custom', name: null },
        { id: 'not-selected', name: 'Other' },
      ],
      selectedIds: new Set(['seed-audio-1-5', 'seed-audio-custom']),
      channelId: 'ch_1',
      tokenId: 3,
      protocols: protocolMap(
        ['seed-audio-1-5', 'seed-audio-custom'],
        'seed-audio'
      ),
    })

    expect(drafts).toHaveLength(2)
    expect(drafts[0]).toMatchObject({
      name: 'Seed Audio 1.5',
      modelId: 'seed-audio-1-5',
      protocol: 'seed-audio',
      source: { kind: 'channel', channelId: 'ch_1', tokenId: 3 },
    })
    expect(drafts[1]?.name).toBe('seed-audio-custom')
    expect(drafts[1]?.outputFormats).toEqual(COMMON_AUDIO_OUTPUT_FORMATS)
  })
})
