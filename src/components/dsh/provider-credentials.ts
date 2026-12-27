/** Derive a valid POSIX credential reference from a provider id. */
export function envNameForProviderId(providerId: string): string {
  const trimmed = providerId.trim()
  if (!trimmed) return ''
  const normalized = trimmed.toUpperCase().replace(/[^A-Z0-9]+/g, '_')
  const prefix = /^[0-9]/.test(normalized) ? '_' : ''
  return `${prefix}${normalized}_API_KEY`
}

/**
 * The reference DSH resolves for a route: an explicit override when set,
 * otherwise the name derived from the provider id.
 */
export function resolveApiKeyEnv(
  providerId: string,
  custom: string | null | undefined
): string {
  return (custom ?? '').trim() || envNameForProviderId(providerId)
}

/**
 * References DSH accepts (`REF_PATTERN` in `@deepseek-ai/dsh-credentials`):
 * POSIX shell identifiers starting with an ASCII letter or underscore.
 */
const VALID_REFERENCE = /^[A-Za-z_][A-Za-z0-9_]*$/

/** Light frontend check for a custom reference (the backend validates too). */
export function isValidApiKeyEnv(reference: string): boolean {
  return VALID_REFERENCE.test(reference.trim())
}

/**
 * Whether a stored reference is a custom override rather than the derived
 * name (empty stored references are the derived default).
 */
export function isCustomApiKeyEnv(
  providerId: string,
  stored: string | null | undefined
): boolean {
  const trimmed = (stored ?? '').trim()
  return trimmed.length > 0 && trimmed !== envNameForProviderId(providerId)
}
