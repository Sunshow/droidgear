import type { Provider } from '@/lib/bindings'
import { ensureOpenAICompatibleV1 } from '@/lib/sub2api-platform'

export const inferProviderForNewApi = (modelId: string): Provider => {
  const modelLower = modelId.toLowerCase()
  if (modelLower.startsWith('claude-')) return 'anthropic'
  if (modelLower.startsWith('deepseek-')) return 'openai'
  if (modelLower.startsWith('mimo-')) return 'openai'
  if (modelLower.startsWith('gpt-') || /^o[134](-|$)/.test(modelLower))
    return 'openai'
  return 'generic-chat-completion-api'
}

export const getBaseUrlForNewApi = (
  provider: Provider,
  baseUrl: string
): string => {
  // Anthropic uses the bare Base URL; every other protocol talks the
  // OpenAI-compatible wire, which needs `/v1` only when the URL is not already
  // versioned (Volcano Ark already ends with `/api/v3`).
  if (provider === 'anthropic') return baseUrl
  return ensureOpenAICompatibleV1(baseUrl)
}
