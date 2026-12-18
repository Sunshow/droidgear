import userEvent from '@testing-library/user-event'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { render, screen } from '@/test/test-utils'
import type { AudioModel } from '@/lib/bindings'
import { useAudioPlaygroundStore } from '@/store/audio-playground-store'
import { AudioCreatePanel } from './AudioCreatePanel'

vi.mock('sonner', () => ({
  toast: { success: vi.fn(), error: vi.fn() },
}))

const initialState = useAudioPlaygroundStore.getState()

const model: AudioModel = {
  id: 'am_1',
  name: 'Seed Audio',
  modelId: 'seed-audio-1-5',
  source: { kind: 'channel', channelId: 'ch_1', tokenId: 1 },
  protocol: 'seed-audio',
  outputFormats: [],
  sampleRates: [],
  targetLanguages: [],
}

function seed(audioModels: AudioModel[], modelId: string) {
  useAudioPlaygroundStore.setState(
    {
      ...initialState,
      audioModels,
      audioModelsLoaded: true,
      audioDraft: { ...initialState.audioDraft, modelId },
    },
    true
  )
}

describe('AudioCreatePanel', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    seed([model], model.id)
  })

  it('falls back to the shared presets when a model saved no lists', async () => {
    seed([model], model.id)
    const user = userEvent.setup({ delay: null })

    render(<AudioCreatePanel />)

    const outputFormat = screen.getByRole('button', { name: 'Output format' })
    const sampleRate = screen.getByRole('button', {
      name: 'Sample rate (Hz)',
    })
    expect(outputFormat).toBeEnabled()
    expect(sampleRate).toBeEnabled()

    await user.click(outputFormat)
    expect(
      await screen.findByRole('option', { name: 'ogg_opus' })
    ).toBeInTheDocument()

    await user.click(sampleRate)
    expect(
      await screen.findByRole('option', { name: '48000' })
    ).toBeInTheDocument()
  })

  it('switches between generation, separation and dubbing inputs', async () => {
    seed([model], model.id)
    const user = userEvent.setup({ delay: null })

    render(<AudioCreatePanel />)

    expect(screen.getByLabelText('Prompt')).toBeInTheDocument()
    expect(screen.getByLabelText('Reference audio')).toBeInTheDocument()
    expect(
      screen.getByRole('button', { name: 'Generate audio' })
    ).toBeDisabled()

    await user.click(screen.getByRole('radio', { name: 'Separate stems' }))
    expect(screen.getByLabelText('Separation request')).toBeInTheDocument()
    expect(screen.getByLabelText('Source audio URL')).toBeInTheDocument()
    expect(screen.queryByLabelText('Reference audio')).not.toBeInTheDocument()

    await user.click(screen.getByRole('radio', { name: 'Video dubbing' }))
    expect(screen.getByLabelText('Source video URL')).toBeInTheDocument()
    expect(
      screen.getByRole('textbox', { name: 'Target language' })
    ).toBeInTheDocument()
    expect(screen.queryByLabelText('Prompt')).not.toBeInTheDocument()
    expect(screen.queryByLabelText('Speech rate')).not.toBeInTheDocument()
  })

  it('blocks an image reference combined with audio or video references', () => {
    useAudioPlaygroundStore.setState(state => ({
      audioDraft: {
        ...state.audioDraft,
        prompt: 'make music',
        referenceImage: 'https://example.com/stage.png',
        referenceAudios: 'https://example.com/voice.wav',
      },
    }))

    render(<AudioCreatePanel />)

    expect(
      screen.getByText(
        'A reference image cannot be combined with reference audio or video.'
      )
    ).toBeInTheDocument()
    expect(
      screen.getByRole('button', { name: 'Generate audio' })
    ).toBeDisabled()
  })
})
