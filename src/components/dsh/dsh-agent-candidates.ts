import { isJsonObject } from './dsh-config-utils'
import type { DshConfigEntryView } from '@/lib/bindings'

/** Entry IDs for the shared DSH 0.4 auxiliary model and its built-in task slots. */
export const AUXILIARY_MODEL_ENTRY_IDS = [
  'auxiliary-model',
  'auxiliary-model-session-title',
  'auxiliary-model-timeline-report',
  'auxiliary-model-translation',
  'auxiliary-model-auto-review',
] as const

/** One candidate for a select control built from other entries' config. */
export interface CandidateOption {
  value: string
  label: string
}

/** One exact `(provider, model)` route candidate for auxiliary model selectors. */
export interface RouteOption {
  provider: string
  model: string
  label: string
}

/** Provider ids declared by `llm-pi-ai`, plus the DeepSeek official route. */
export function collectProviderOptions(
  entries: DshConfigEntryView[],
  label: (value: string) => string
): CandidateOption[] {
  const options = new Map<string, string>()

  for (const entry of entries) {
    if (entry.id !== 'llm-pi-ai' || !isJsonObject(entry.config)) continue
    const providers = entry.config['providers']
    if (!isJsonObject(providers)) continue
    for (const [id, value] of Object.entries(providers)) {
      const displayName =
        isJsonObject(value) && typeof value['displayName'] === 'string'
          ? value['displayName']
          : label(id)
      options.set(id, displayName)
    }
  }

  if (entries.some(entry => entry.id === 'llm-deepseek-account')) {
    options.set('deepseek-account', label('deepseek-account'))
  }
  if (
    entries.some(
      entry =>
        entry.id === 'llm-deepseek' || entry.id === 'llm-deepseek-account'
    )
  ) {
    options.set('deepseek-official', label('deepseek-official'))
  }

  return [...options].map(([value, optionLabel]) => ({
    value,
    label: optionLabel,
  }))
}

/** Exact `(provider, model)` routes available across DeepSeek, pi-ai, and auxiliary defaults. */
export function collectRouteOptions(
  entries: DshConfigEntryView[],
  label: (value: string) => string
): RouteOption[] {
  const routes = new Map<string, RouteOption>()

  const addRoute = (
    provider: string,
    model: string,
    providerDisplay?: string,
    modelDisplay?: string
  ) => {
    const p = provider.trim()
    const m = model.trim()
    if (!p || !m) return
    const key = `${p}\0${m}`
    if (routes.has(key)) return
    const pLabel = providerDisplay?.trim() || label(p)
    const mLabel = modelDisplay?.trim() || m
    routes.set(key, {
      provider: p,
      model: m,
      label: `${mLabel} · ${pLabel}`,
    })
  }

  for (const entry of entries) {
    if (entry.id === 'auxiliary-model') {
      const candidates = isJsonObject(entry.config)
        ? entry.config['candidates']
        : entry.fields.find(field => field.name === 'candidates')?.default
      if (Array.isArray(candidates)) {
        for (const item of candidates) {
          if (
            isJsonObject(item) &&
            typeof item['provider'] === 'string' &&
            typeof item['model'] === 'string'
          ) {
            addRoute(item['provider'], item['model'])
          }
        }
      }
    } else if (
      entry.id === 'agent-default-model' &&
      isJsonObject(entry.config) &&
      typeof entry.config['provider'] === 'string' &&
      typeof entry.config['model'] === 'string'
    ) {
      addRoute(entry.config['provider'], entry.config['model'])
    } else if (
      entry.id === 'llm-deepseek' ||
      entry.id === 'llm-deepseek-account'
    ) {
      const providerId =
        entry.id === 'llm-deepseek-account'
          ? 'deepseek-account'
          : 'deepseek-official'
      const models = isJsonObject(entry.config) ? entry.config['models'] : null
      if (Array.isArray(models)) {
        for (const model of models) {
          if (!isJsonObject(model) || typeof model['id'] !== 'string') continue
          addRoute(
            providerId,
            model['id'],
            label(providerId),
            typeof model['name'] === 'string' ? model['name'] : undefined
          )
        }
      }
    } else if (entry.id === 'llm-pi-ai' && isJsonObject(entry.config)) {
      const providers = entry.config['providers']
      if (!isJsonObject(providers)) continue
      for (const [providerId, provider] of Object.entries(providers)) {
        if (!isJsonObject(provider)) continue
        const providerDisplay =
          typeof provider['displayName'] === 'string'
            ? provider['displayName']
            : label(providerId)
        const models = provider['models']
        if (!Array.isArray(models)) continue
        for (const model of models) {
          if (!isJsonObject(model) || typeof model['id'] !== 'string') continue
          addRoute(
            providerId,
            model['id'],
            providerDisplay,
            typeof model['name'] === 'string' ? model['name'] : undefined
          )
        }
      }
    }
  }

  return [...routes.values()]
}

/** Model ids declared by `llm-pi-ai` providers and the DeepSeek entries. */
export function collectModelOptions(
  entries: DshConfigEntryView[]
): CandidateOption[] {
  const options = new Map<string, string>()

  const addModels = (models: unknown) => {
    if (!Array.isArray(models)) return
    for (const model of models) {
      if (!isJsonObject(model) || typeof model['id'] !== 'string') continue
      const id = model['id']
      const name =
        typeof model['name'] === 'string' && model['name'].length > 0
          ? model['name']
          : id
      options.set(id, name)
    }
  }

  for (const entry of entries) {
    if (!isJsonObject(entry.config)) continue
    if (entry.id === 'llm-pi-ai') {
      const providers = entry.config['providers']
      if (isJsonObject(providers)) {
        for (const provider of Object.values(providers)) {
          if (isJsonObject(provider)) addModels(provider['models'])
        }
      }
    } else if (
      entry.id === 'llm-deepseek' ||
      entry.id === 'llm-deepseek-account'
    ) {
      addModels(entry.config['models'])
    }
  }

  return [...options].map(([value, label]) => ({ value, label }))
}
