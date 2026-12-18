import { create } from 'zustand'
import { devtools } from 'zustand/middleware'
import { toast } from 'sonner'
import {
  commands,
  type AudioAsset,
  type AudioMode,
  type AudioModel,
  type AudioProtocol,
  type AudioSource,
  type AudioTaskParams,
  type AudioTaskRecord,
  type AudioTaskSnapshot,
  type AudioTaskStatus,
} from '@/lib/bindings'
import i18n from '@/i18n/config'

export type {
  AudioAsset,
  AudioMode,
  AudioModel,
  AudioProtocol,
  AudioSource,
  AudioTaskParams,
  AudioTaskStatus,
}

export type AudioModelDraft = Omit<AudioModel, 'id'>
export type AudioTask = AudioTaskRecord

export interface AudioDraft extends AudioTaskParams {
  modelId: string
}

export function isRunningAudioTask(task: AudioTask): boolean {
  return task.status === 'running'
}

function newId(prefix: string): string {
  return `${prefix}_${crypto.randomUUID().slice(0, 8)}`
}

const EMPTY_DRAFT: AudioDraft = {
  modelId: '',
  mode: 'generate',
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

async function persistAudioModels(models: AudioModel[]): Promise<boolean> {
  try {
    const result = await commands.saveAudioModels(models)
    if (result.status === 'error') {
      toast.error(i18n.t('playground.audio.errors.saveModels'), {
        description: result.error,
      })
      return false
    }
    return true
  } catch (error) {
    toast.error(i18n.t('playground.audio.errors.saveModels'), {
      description: String(error),
    })
    return false
  }
}

async function saveAudioTasks(tasks: AudioTask[]): Promise<boolean> {
  try {
    const result = await commands.saveAudioTasks(tasks)
    if (result.status === 'error') {
      toast.error(i18n.t('playground.audio.errors.saveTasks'), {
        description: result.error,
      })
      return false
    }
    return true
  } catch (error) {
    toast.error(i18n.t('playground.audio.errors.saveTasks'), {
      description: String(error),
    })
    return false
  }
}

// Task writes are serialized and always persist the latest state, so a slow
// write can never overwrite a task that was created meanwhile.
let taskPersistChain: Promise<void> = Promise.resolve()
let taskPersistScheduled = false

// Deduplicate the initial task load. A create that arrives while the history
// is still loading must wait for it, otherwise its first save would overwrite
// the persisted history with just the new task.
let audioTasksLoadPromise: Promise<void> | null = null

function scheduleAudioTaskPersistence(): Promise<void> {
  if (!taskPersistScheduled) {
    taskPersistScheduled = true
    taskPersistChain = taskPersistChain.then(async () => {
      taskPersistScheduled = false
      await saveAudioTasks(useAudioPlaygroundStore.getState().audioTasks)
    })
  }
  return taskPersistChain
}

function taskFromSnapshot(
  task: AudioTask,
  snapshot: AudioTaskSnapshot
): AudioTask {
  return {
    ...task,
    status: 'completed',
    tracks: snapshot.tracks,
    responseText: snapshot.responseText,
    completedAt: snapshot.completedAt,
    error: null,
  }
}

interface AudioPlaygroundState {
  audioModels: AudioModel[]
  audioModelsLoaded: boolean
  audioModelsLoading: boolean
  audioTasks: AudioTask[]
  audioTasksLoaded: boolean
  audioTasksLoading: boolean
  audioDraft: AudioDraft
  selectedAudioTaskId: string | null
  isCreating: boolean

  loadAudioModels: () => Promise<void>
  loadAudioTasks: () => Promise<void>
  addAudioModel: (draft: AudioModelDraft) => Promise<AudioModel | null>
  addAudioModels: (drafts: AudioModelDraft[]) => Promise<AudioModel[]>
  updateAudioModel: (id: string, draft: AudioModelDraft) => Promise<void>
  deleteAudioModel: (id: string) => Promise<void>
  updateAudioDraft: (patch: Partial<AudioDraft>) => void
  createAudioTask: (
    modelId: string,
    params: AudioTaskParams
  ) => Promise<string | null>
  rerunAudioTask: (taskId: string) => Promise<string | null>
  deleteAudioTask: (id: string) => Promise<void>
  selectAudioTask: (id: string | null) => void
}

export const useAudioPlaygroundStore = create<AudioPlaygroundState>()(
  devtools(
    (set, get) => {
      async function submitAudioTask(
        model: AudioModel,
        params: AudioTaskParams
      ): Promise<string | null> {
        if (get().isCreating) return null
        set({ isCreating: true }, undefined, 'createAudioTask/start')

        const taskId = newId('aud')
        const startedAt = Date.now()
        const task: AudioTask = {
          id: taskId,
          modelId: model.id,
          modelName: model.name,
          model,
          params,
          status: 'running',
          tracks: [] as AudioAsset[],
          responseText: null,
          createdAt: startedAt,
          completedAt: null,
          error: null,
        }

        try {
          // Wait for the persisted history before the first save; otherwise
          // this task's save would replace the history with a single record.
          if (!get().audioTasksLoaded) await get().loadAudioTasks()

          set(
            state => ({
              audioTasks: [task, ...state.audioTasks],
              selectedAudioTaskId: taskId,
            }),
            undefined,
            'createAudioTask/insert'
          )
          await scheduleAudioTaskPersistence()

          const result = await commands.createAudioTask(model, taskId, params)

          if (result.status === 'error') {
            set(
              state => ({
                audioTasks: state.audioTasks.map(item =>
                  item.id === taskId && item.status === 'running'
                    ? {
                        ...item,
                        status: 'failed',
                        completedAt: Date.now(),
                        error: result.error,
                      }
                    : item
                ),
              }),
              undefined,
              'createAudioTask/error'
            )
            toast.error(i18n.t('playground.audio.errors.createTask'), {
              description: result.error,
            })
            return taskId
          }

          if (
            useAudioPlaygroundStore
              .getState()
              .audioTasks.some(
                item => item.id === taskId && item.status === 'running'
              )
          ) {
            set(
              state => ({
                audioTasks: state.audioTasks.map(item =>
                  item.id === taskId && item.status === 'running'
                    ? taskFromSnapshot(item, result.data)
                    : item
                ),
              }),
              undefined,
              'createAudioTask/success'
            )
            toast.success(
              i18n.t('playground.audio.create.generated', {
                count: result.data.tracks.length,
              })
            )
          }
          return taskId
        } catch (error) {
          set(
            state => ({
              audioTasks: state.audioTasks.map(item =>
                item.id === taskId && item.status === 'running'
                  ? {
                      ...item,
                      status: 'failed',
                      completedAt: Date.now(),
                      error: String(error),
                    }
                  : item
              ),
            }),
            undefined,
            'createAudioTask/exception'
          )
          toast.error(i18n.t('playground.audio.errors.createTask'), {
            description: String(error),
          })
          return taskId
        } finally {
          set({ isCreating: false }, undefined, 'createAudioTask/done')
          await scheduleAudioTaskPersistence()
        }
      }

      return {
        audioModels: [],
        audioModelsLoaded: false,
        audioModelsLoading: false,
        audioTasks: [],
        audioTasksLoaded: false,
        audioTasksLoading: false,
        audioDraft: EMPTY_DRAFT,
        selectedAudioTaskId: null,
        isCreating: false,

        loadAudioModels: async () => {
          if (get().audioModelsLoading) return
          set({ audioModelsLoading: true }, undefined, 'loadAudioModels/start')
          try {
            const result = await commands.loadAudioModels()
            if (result.status === 'error') {
              set(
                { audioModelsLoading: false },
                undefined,
                'loadAudioModels/error'
              )
              toast.error(i18n.t('playground.audio.errors.loadModels'), {
                description: result.error,
              })
              return
            }

            const models = result.data
            set(
              state => {
                const selectedStillExists = models.some(
                  model => model.id === state.audioDraft.modelId
                )
                return {
                  audioModels: models,
                  audioModelsLoading: false,
                  audioModelsLoaded: true,
                  audioDraft: selectedStillExists
                    ? state.audioDraft
                    : {
                        ...state.audioDraft,
                        modelId: models[0]?.id ?? '',
                      },
                }
              },
              undefined,
              'loadAudioModels/success'
            )
          } catch (error) {
            set(
              { audioModelsLoading: false },
              undefined,
              'loadAudioModels/exception'
            )
            toast.error(i18n.t('playground.audio.errors.loadModels'), {
              description: String(error),
            })
          }
        },

        loadAudioTasks: async () => {
          if (get().audioTasksLoaded) return
          if (audioTasksLoadPromise) {
            await audioTasksLoadPromise
            return
          }

          audioTasksLoadPromise = (async () => {
            set({ audioTasksLoading: true }, undefined, 'loadAudioTasks/start')
            try {
              const result = await commands.loadAudioTasks()
              if (result.status === 'error') {
                set(
                  { audioTasksLoading: false },
                  undefined,
                  'loadAudioTasks/error'
                )
                toast.error(i18n.t('playground.audio.errors.loadTasks'), {
                  description: result.error,
                })
                return
              }

              // Generation is a single request, so a `running` record can only
              // come from an app that closed before the answer arrived.
              const interruptedAt = Date.now()
              let sawInterrupted = false
              const persisted = result.data.map(task => {
                if (task.status !== 'running') return task
                sawInterrupted = true
                return {
                  ...task,
                  status: 'failed' as const,
                  completedAt: task.completedAt ?? interruptedAt,
                  error: i18n.t('playground.audio.errors.interrupted'),
                }
              })
              const current = get().audioTasks
              const merged = [
                ...current,
                ...persisted.filter(
                  task => !current.some(item => item.id === task.id)
                ),
              ]
              set(
                {
                  audioTasks: merged,
                  audioTasksLoading: false,
                  audioTasksLoaded: true,
                  selectedAudioTaskId:
                    get().selectedAudioTaskId ?? merged[0]?.id ?? null,
                },
                undefined,
                'loadAudioTasks/success'
              )
              if (sawInterrupted) await scheduleAudioTaskPersistence()
            } catch (error) {
              set(
                { audioTasksLoading: false },
                undefined,
                'loadAudioTasks/exception'
              )
              toast.error(i18n.t('playground.audio.errors.loadTasks'), {
                description: String(error),
              })
            }
          })()

          try {
            await audioTasksLoadPromise
          } finally {
            audioTasksLoadPromise = null
          }
        },

        addAudioModels: async drafts => {
          if (drafts.length === 0) return []
          const previousModels = get().audioModels
          const previousDraft = get().audioDraft
          const created = drafts.map(draft => ({ ...draft, id: newId('am') }))
          const first = created[0]
          set(
            {
              audioModels: [...previousModels, ...created],
              audioDraft: first
                ? {
                    ...previousDraft,
                    modelId: first.id,
                    outputFormat: '',
                    sampleRate: '',
                    targetLanguage: '',
                  }
                : previousDraft,
            },
            undefined,
            'addAudioModels'
          )

          if (!(await persistAudioModels(get().audioModels))) {
            set(
              { audioModels: previousModels, audioDraft: previousDraft },
              undefined,
              'addAudioModels/rollback'
            )
            return []
          }
          return created
        },

        addAudioModel: async draft => {
          const created = await get().addAudioModels([draft])
          return created[0] ?? null
        },

        updateAudioModel: async (id, draft) => {
          const previousModels = get().audioModels
          const models = previousModels.map(model =>
            model.id === id ? { ...draft, id } : model
          )
          set({ audioModels: models }, undefined, 'updateAudioModel')
          if (!(await persistAudioModels(models))) {
            set(
              { audioModels: previousModels },
              undefined,
              'updateAudioModel/rollback'
            )
          }
        },

        deleteAudioModel: async id => {
          const previousModels = get().audioModels
          const previousDraft = get().audioDraft
          const models = previousModels.filter(model => model.id !== id)
          const draft =
            previousDraft.modelId === id
              ? {
                  ...previousDraft,
                  modelId: models[0]?.id ?? '',
                  outputFormat: '',
                  sampleRate: '',
                  targetLanguage: '',
                }
              : previousDraft
          set(
            { audioModels: models, audioDraft: draft },
            undefined,
            'deleteAudioModel'
          )
          if (!(await persistAudioModels(models))) {
            set(
              { audioModels: previousModels, audioDraft: previousDraft },
              undefined,
              'deleteAudioModel/rollback'
            )
          }
        },

        updateAudioDraft: patch =>
          set(
            state => ({ audioDraft: { ...state.audioDraft, ...patch } }),
            undefined,
            'updateAudioDraft'
          ),

        createAudioTask: async (modelId, params) => {
          const model = get().audioModels.find(item => item.id === modelId)
          if (!model) {
            toast.error(i18n.t('playground.audio.errors.modelMissing'))
            return null
          }
          return submitAudioTask(model, params)
        },

        rerunAudioTask: async taskId => {
          const task = get().audioTasks.find(item => item.id === taskId)
          if (!task) return null
          const model =
            get().audioModels.find(item => item.id === task.modelId) ??
            task.model
          return submitAudioTask(model, task.params)
        },

        deleteAudioTask: async id => {
          set(
            state => ({
              audioTasks: state.audioTasks.filter(task => task.id !== id),
              selectedAudioTaskId:
                state.selectedAudioTaskId === id
                  ? null
                  : state.selectedAudioTaskId,
            }),
            undefined,
            'deleteAudioTask'
          )
          await scheduleAudioTaskPersistence()
        },

        selectAudioTask: id =>
          set({ selectedAudioTaskId: id }, undefined, 'selectAudioTask'),
      }
    },
    { name: 'audio-playground-store' }
  )
)
