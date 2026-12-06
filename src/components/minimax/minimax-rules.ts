/**
 * Client-side mirror of the MiniMax provider rules the backend enforces.
 *
 * The backend is still the authority (it re-validates every write), but the
 * dialog uses these helpers to fail fast instead of round-tripping an
 * invalid document to disk.
 */

/** Provider keys MiniMax reserves for itself. */
export const MINIMAX_RESERVED_PROVIDER_KEYS = [
  'minimax',
  'minimax_api',
  'openai-codex',
  'provider',
  'custom_provider',
] as const

/** Wire protocols a custom provider may declare. */
export const MINIMAX_API_FORMATS = [
  'anthropic-messages',
  'openai-completions',
  'openai-responses',
  'google-generative-ai',
] as const

/**
 * Route prefix mcode requires in front of a model of a custom provider.
 *
 * A bare `<provider>/<model>` is resolved against the managed `provider:`
 * tree (the configured MiniMax route), so a BYOK model written that way fails
 * with "is not available for the configured_provider route".
 */
export const MINIMAX_CUSTOM_PROVIDER_PREFIX = 'custom_provider:'

/** Permission modes MiniMax Code accepts. */
export const MINIMAX_PERMISSION_MODES = [
  'default',
  'auto',
  'bypassPermissions',
  'off',
] as const

/** Sources MiniMax Code can take its model list from. */
export const MINIMAX_MODEL_SOURCES = ['token_plan', 'minimax_api_key'] as const

const PROVIDER_ID_PATTERN = /^[A-Za-z0-9][A-Za-z0-9_.-]*$/

export type MinimaxProviderIdError = 'empty' | 'format' | 'reserved'

/**
 * Whether a provider key may be used for a custom provider.
 *
 * Returns the reason the id is rejected, or null when it is valid.
 */
export function validateMinimaxProviderId(
  providerId: string
): MinimaxProviderIdError | null {
  const id = providerId.trim()
  if (!id) return 'empty'
  if (id !== providerId) return 'format'
  if (!PROVIDER_ID_PATTERN.test(id)) return 'format'
  if (
    MINIMAX_RESERVED_PROVIDER_KEYS.some(
      reserved => reserved.toLowerCase() === id.toLowerCase()
    )
  ) {
    return 'reserved'
  }
  return null
}

/**
 * Model reference mcode accepts for a model of a custom provider, in the form
 * used by both `defaultModel` and `mcode -m`.
 */
export function minimaxCustomModelReference(
  providerId: string,
  modelId: string
): string {
  return `${MINIMAX_CUSTOM_PROVIDER_PREFIX}${providerId}/${modelId}`
}

/**
 * Repair a `defaultModel` value typed as a bare `<provider>/<model>` whose
 * provider is a custom provider. References that already carry a route prefix,
 * and every other shape mcode accepts (managed `provider/model`, model ids that
 * contain `/`, `#variant`), are returned unchanged.
 */
export function normalizeMinimaxModelReference(
  value: string,
  customProviderIds: readonly string[]
): string {
  const trimmed = value.trim()
  if (!trimmed || trimmed.startsWith(MINIMAX_CUSTOM_PROVIDER_PREFIX)) {
    return trimmed
  }
  const slash = trimmed.indexOf('/')
  if (slash <= 0) return trimmed
  const providerId = trimmed.slice(0, slash)
  return customProviderIds.includes(providerId)
    ? `${MINIMAX_CUSTOM_PROVIDER_PREFIX}${trimmed}`
    : trimmed
}

/** Whether a token limit is a positive integer. */
export function isValidMinimaxLimit(value: number): boolean {
  return Number.isInteger(value) && value > 0
}

/** Split a comma separated list into trimmed, non-empty entries. */
export function splitMinimaxList(value: string): string[] {
  return value
    .split(',')
    .map(entry => entry.trim())
    .filter(entry => entry.length > 0)
}

/** Join a list into the comma separated form the dialog edits. */
export function joinMinimaxList(value: string[] | undefined): string {
  return (value ?? []).join(', ')
}
