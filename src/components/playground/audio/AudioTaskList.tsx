import { useState } from 'react'
import { useTranslation } from 'react-i18next'
import { AudioLines } from 'lucide-react'
import { ToggleGroup, ToggleGroupItem } from '@/components/ui/toggle-group'
import { cn } from '@/lib/utils'
import {
  isRunningAudioTask,
  useAudioPlaygroundStore,
  type AudioTask,
} from '@/store/audio-playground-store'
import { formatClock } from '../shared/format'
import { audioModeLabel } from './audio-protocol'
import { AudioTaskStatusIcon } from './AudioTaskStatus'

type Filter = 'all' | 'running' | 'completed' | 'failed'

function matchesFilter(task: AudioTask, filter: Filter): boolean {
  switch (filter) {
    case 'running':
      return isRunningAudioTask(task)
    case 'completed':
      return task.status === 'completed'
    case 'failed':
      return task.status === 'failed'
    default:
      return true
  }
}

export function AudioTaskList() {
  const { t } = useTranslation()
  const tasks = useAudioPlaygroundStore(state => state.audioTasks)
  const selectedId = useAudioPlaygroundStore(state => state.selectedAudioTaskId)
  const selectTask = useAudioPlaygroundStore(state => state.selectAudioTask)
  const [filter, setFilter] = useState<Filter>('all')

  const runningCount = tasks.filter(isRunningAudioTask).length
  const visible = tasks.filter(task => matchesFilter(task, filter))

  return (
    <div className="flex h-full flex-col">
      <div className="space-y-2 border-b p-3">
        <div className="flex items-center justify-between gap-2">
          <ToggleGroup
            type="single"
            size="sm"
            variant="outline"
            value={filter}
            onValueChange={value => {
              if (value) setFilter(value as Filter)
            }}
          >
            {(['all', 'running', 'completed', 'failed'] as const).map(item => (
              <ToggleGroupItem key={item} value={item} className="px-2 text-xs">
                {t(`playground.audio.list.filter.${item}`)}
                {item === 'running' && runningCount > 0 && ` ${runningCount}`}
              </ToggleGroupItem>
            ))}
          </ToggleGroup>
        </div>
        <p className="text-xs text-muted-foreground">
          {t('playground.audio.list.hint')}
        </p>
      </div>

      <div className="min-h-0 flex-1 overflow-auto">
        {visible.length === 0 ? (
          <div className="flex h-full flex-col items-center justify-center gap-2 p-6 text-center text-sm text-muted-foreground">
            <AudioLines className="size-8 opacity-40" />
            {tasks.length === 0
              ? t('playground.audio.list.empty')
              : t('playground.audio.list.emptyFilter')}
          </div>
        ) : (
          <ul className="divide-y">
            {visible.map(task => (
              <li key={task.id}>
                <button
                  type="button"
                  onClick={() => selectTask(task.id)}
                  className={cn(
                    'flex w-full flex-col gap-1.5 px-3 py-2.5 text-start hover:bg-accent/50',
                    selectedId === task.id && 'bg-accent'
                  )}
                >
                  <div className="flex items-center gap-2">
                    <AudioTaskStatusIcon status={task.status} />
                    <span className="min-w-0 flex-1 truncate text-sm">
                      {task.params.prompt ||
                        audioModeLabel(t, task.params.mode)}
                    </span>
                  </div>
                  <div className="flex items-center gap-2 ps-6 text-xs text-muted-foreground">
                    <span className="min-w-0 truncate">{task.modelName}</span>
                    <span className="shrink-0">·</span>
                    <span className="shrink-0">
                      {audioModeLabel(t, task.params.mode)}
                    </span>
                    <span className="shrink-0">·</span>
                    <span className="shrink-0 tabular-nums">
                      {formatClock(task.createdAt)}
                    </span>
                    <span className="ms-auto w-20 shrink-0 truncate text-end tabular-nums">
                      {task.status === 'completed'
                        ? t('playground.audio.list.trackCount', {
                            count: task.tracks.length,
                          })
                        : t(`playground.audio.status.${task.status}`)}
                    </span>
                  </div>
                </button>
              </li>
            ))}
          </ul>
        )}
      </div>
    </div>
  )
}
