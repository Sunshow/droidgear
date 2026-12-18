import userEvent from '@testing-library/user-event'
import { toast } from 'sonner'
import { beforeEach, describe, expect, it, vi } from 'vitest'
import { render, screen, waitFor } from '@/test/test-utils'
import { commands, type AudioModel, type AudioTaskRecord } from '@/lib/bindings'
import { useAudioPlaygroundStore } from '@/store/audio-playground-store'
import { AudioPlaygroundPage } from './AudioPlaygroundPage'

vi.mock('sonner', () => ({
  toast: { success: vi.fn(), error: vi.fn() },
}))

vi.mock('@/lib/bindings', () => ({
  commands: {
    loadAudioModels: vi.fn().mockResolvedValue({ status: 'ok', data: [] }),
    saveAudioModels: vi.fn().mockResolvedValue({ status: 'ok', data: null }),
    loadAudioTasks: vi.fn().mockResolvedValue({ status: 'ok', data: [] }),
    saveAudioTasks: vi.fn().mockResolvedValue({ status: 'ok', data: null }),
    createAudioTask: vi.fn(),
    savePlaygroundMediaAs: vi.fn(),
  },
}))

const initialState = useAudioPlaygroundStore.getState()

const model: AudioModel = {
  id: 'am_1',
  name: 'Seed Audio',
  modelId: 'seed-audio-1-5',
  source: { kind: 'channel', channelId: 'ch_1', tokenId: 1 },
  protocol: 'seed-audio',
  outputFormats: ['wav', 'mp3'],
  sampleRates: [24000, 44100],
  targetLanguages: ['ja', 'en'],
}

const params = {
  mode: 'generate' as const,
  prompt: '用温柔的女声朗读今天的海面很平静。',
  referenceAudios: '',
  referenceVideo: '',
  referenceImage: '',
  separateAudio: '',
  dubVideo: '',
  targetLanguage: '',
  outputFormat: 'wav',
  sampleRate: '24000',
  speechRate: '',
  loudnessRate: '',
  pitchRate: '',
  include: '',
  watermark: '',
  extraJson: '',
}

function task(overrides: Partial<AudioTaskRecord> = {}): AudioTaskRecord {
  return {
    id: 'aud_1',
    modelId: model.id,
    modelName: model.name,
    model,
    params,
    status: 'completed',
    tracks: [
      {
        localPath: '/tmp/droidgear/audio-0.wav',
        url: null,
        mimeType: 'audio/wav',
        trackType: null,
        description: null,
      },
    ],
    responseText: null,
    createdAt: Date.now() - 60_000,
    completedAt: Date.now() - 30_000,
    error: null,
    ...overrides,
  }
}

function seed(audioTasks: AudioTaskRecord[]) {
  useAudioPlaygroundStore.setState(
    {
      ...initialState,
      audioModels: [model],
      audioModelsLoaded: true,
      audioTasksLoaded: true,
      audioTasks,
      selectedAudioTaskId: audioTasks[0]?.id ?? null,
      audioDraft: { ...initialState.audioDraft, modelId: model.id },
    },
    true
  )
}

describe('AudioPlaygroundPage', () => {
  beforeEach(() => {
    vi.clearAllMocks()
    seed([task()])
  })

  it('shows the create form, task list and selected local audio', () => {
    const { container } = render(<AudioPlaygroundPage />)

    const modelPicker = screen.getByRole('combobox', { name: 'Model' })
    expect(modelPicker).toHaveTextContent('Seed Audio')
    expect(screen.getByRole('button', { name: 'Manage' })).toBeInTheDocument()
    expect(
      screen.getByRole('button', { name: 'Generate audio' })
    ).toBeDisabled()

    const audio = container.querySelector('audio')
    expect(audio?.getAttribute('src')).toContain('asset://')
    expect(audio?.hasAttribute('controls')).toBe(true)
  })

  it('saves the first track through the save dialog', async () => {
    vi.mocked(commands.savePlaygroundMediaAs).mockResolvedValueOnce({
      status: 'ok',
      data: '/Users/me/Music/aud_1.wav',
    })
    const user = userEvent.setup({ delay: null })

    render(<AudioPlaygroundPage />)
    await user.click(screen.getByRole('button', { name: 'Save as' }))

    expect(commands.savePlaygroundMediaAs).toHaveBeenCalledWith(
      '/tmp/droidgear/audio-0.wav',
      null,
      'aud_1.wav'
    )
    await waitFor(() =>
      expect(toast.success).toHaveBeenCalledWith(
        'Saved to /Users/me/Music/aud_1.wav'
      )
    )
  })

  it('submits references, multi-language controls and advanced options', async () => {
    const user = userEvent.setup({ delay: null })
    useAudioPlaygroundStore.setState(state => ({
      audioDraft: {
        ...state.audioDraft,
        prompt: '复现视频台词和节奏，只把第二句改得更坚定',
        referenceAudios: 'https://example.com/voice.wav\nspeaker://voice_1',
        referenceVideo: 'https://example.com/clip.mp4',
        outputFormat: 'mp3',
        sampleRate: '24000',
        speechRate: '10',
        loudnessRate: '-5',
        pitchRate: '0',
        include: 'subtitles.srt',
        watermark: 'false',
        extraJson: '{"seed":7}',
      },
    }))
    vi.mocked(commands.createAudioTask).mockResolvedValue({
      status: 'ok',
      data: {
        tracks: [
          {
            localPath: '/tmp/out.mp3',
            url: null,
            mimeType: 'audio/mpeg',
            trackType: null,
            description: null,
          },
        ],
        responseText: 'done',
        completedAt: Date.now(),
      },
    })

    render(<AudioPlaygroundPage />)
    await user.click(screen.getByRole('button', { name: /Generate audio/ }))

    await waitFor(() => expect(commands.createAudioTask).toHaveBeenCalled())
    const call = vi.mocked(commands.createAudioTask).mock.calls[0]
    if (!call) throw new Error('createAudioTask was not called')
    const [modelArg, taskId, sent] = call
    expect(modelArg).toEqual(model)
    expect(taskId).toMatch(/^aud_/)
    expect(sent).toMatchObject({
      mode: 'generate',
      prompt: '复现视频台词和节奏，只把第二句改得更坚定',
      referenceAudios: 'https://example.com/voice.wav\nspeaker://voice_1',
      referenceVideo: 'https://example.com/clip.mp4',
      outputFormat: 'mp3',
      sampleRate: '24000',
      speechRate: '10',
      loudnessRate: '-5',
      pitchRate: '0',
      include: 'subtitles.srt',
      watermark: 'false',
      extraJson: '{"seed":7}',
    })
  })

  it('submits a video dubbing task with only dubbing inputs', async () => {
    const user = userEvent.setup({ delay: null })
    seed([])
    vi.mocked(commands.createAudioTask).mockResolvedValue({
      status: 'ok',
      data: {
        tracks: [],
        responseText: null,
        completedAt: Date.now(),
      },
    })

    render(<AudioPlaygroundPage />)
    await user.click(screen.getByRole('radio', { name: 'Video dubbing' }))
    const sourceVideo = screen.getByLabelText('Source video URL')
    await user.clear(sourceVideo)
    await user.type(sourceVideo, 'https://example.com/source.mp4')
    const language = screen.getByRole('textbox', { name: 'Target language' })
    await user.clear(language)
    await user.type(language, 'ja')
    await user.click(screen.getByRole('button', { name: 'Generate audio' }))

    await waitFor(() => expect(commands.createAudioTask).toHaveBeenCalled())
    const call = vi.mocked(commands.createAudioTask).mock.calls.at(-1)
    if (!call) throw new Error('createAudioTask was not called')
    expect(call[2]).toMatchObject({
      mode: 'dub',
      prompt: '',
      dubVideo: 'https://example.com/source.mp4',
      targetLanguage: 'ja',
      referenceAudios: '',
      speechRate: '',
    })
  })

  it('submits a separation task with only the source audio', async () => {
    const user = userEvent.setup({ delay: null })
    seed([])
    vi.mocked(commands.createAudioTask).mockResolvedValue({
      status: 'ok',
      data: {
        tracks: [],
        responseText: null,
        completedAt: Date.now(),
      },
    })

    render(<AudioPlaygroundPage />)
    await user.click(screen.getByRole('radio', { name: 'Separate stems' }))
    const prompt = screen.getByLabelText('Separation request')
    await user.clear(prompt)
    await user.type(prompt, '按人声、音效、背景音乐分轨')
    const sourceAudio = screen.getByLabelText('Source audio URL')
    await user.clear(sourceAudio)
    await user.type(sourceAudio, 'https://example.com/mix.wav')
    await user.click(screen.getByRole('button', { name: 'Generate audio' }))

    await waitFor(() => expect(commands.createAudioTask).toHaveBeenCalled())
    const call = vi.mocked(commands.createAudioTask).mock.calls.at(-1)
    if (!call) throw new Error('createAudioTask was not called')
    expect(call[2]).toMatchObject({
      mode: 'separate',
      prompt: '按人声、音效、背景音乐分轨',
      separateAudio: 'https://example.com/mix.wav',
      referenceAudios: '',
      include: '',
      watermark: '',
    })
  })

  it('clears the create form but keeps the selected model and mode', async () => {
    useAudioPlaygroundStore.setState(state => ({
      audioDraft: {
        ...state.audioDraft,
        mode: 'generate',
        prompt: 'a cat',
        referenceAudios: 'https://example.com/voice.wav',
        outputFormat: 'mp3',
        extraJson: '{"seed":1}',
      },
    }))
    const user = userEvent.setup({ delay: null })

    render(<AudioPlaygroundPage />)
    await user.click(screen.getByRole('button', { name: 'Clear form' }))

    expect(useAudioPlaygroundStore.getState().audioDraft).toMatchObject({
      modelId: model.id,
      mode: 'generate',
      prompt: '',
      referenceAudios: '',
      outputFormat: '',
      extraJson: '',
    })
  })

  it('renders the upstream error for a failed task', () => {
    seed([
      task({
        status: 'failed',
        tracks: [],
        error: 'HTTP 400: bad model',
      }),
    ])

    render(<AudioPlaygroundPage />)

    expect(screen.getAllByText(/HTTP 400: bad model/).length).toBeGreaterThan(0)
    expect(screen.getAllByText('Failed').length).toBeGreaterThan(0)
  })

  it('loads parameters from a task back into the form', async () => {
    const user = userEvent.setup({ delay: null })
    render(<AudioPlaygroundPage />)
    await user.click(screen.getByRole('button', { name: 'Load parameters' }))

    expect(useAudioPlaygroundStore.getState().audioDraft).toMatchObject({
      modelId: model.id,
      mode: 'generate',
      prompt: params.prompt,
      outputFormat: 'wav',
      sampleRate: '24000',
    })
  })

  it('adds a model from the empty header dropdown', async () => {
    useAudioPlaygroundStore.setState(
      {
        ...initialState,
        audioModels: [],
        audioModelsLoaded: true,
        audioTasksLoaded: true,
        audioTasks: [],
        selectedAudioTaskId: null,
      },
      true
    )
    const user = userEvent.setup({ delay: null })

    render(<AudioPlaygroundPage />)

    expect(
      screen.getByText('No audio yet. Create one on the left.')
    ).toBeInTheDocument()

    await user.click(screen.getByRole('combobox', { name: 'Model' }))
    await user.click(
      await screen.findByRole('option', { name: /Add audio model/ })
    )

    expect(await screen.findByRole('dialog')).toBeInTheDocument()
  })
})
