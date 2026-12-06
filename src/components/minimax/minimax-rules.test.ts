import { describe, expect, it } from 'vitest'
import {
  isValidMinimaxLimit,
  joinMinimaxList,
  minimaxCustomModelReference,
  normalizeMinimaxModelReference,
  splitMinimaxList,
  validateMinimaxProviderId,
} from './minimax-rules'

describe('validateMinimaxProviderId', () => {
  it('accepts a simple key', () => {
    expect(validateMinimaxProviderId('my-provider')).toBeNull()
    expect(validateMinimaxProviderId('my.provider_2')).toBeNull()
  })

  it('rejects an empty key', () => {
    expect(validateMinimaxProviderId('')).toBe('empty')
    expect(validateMinimaxProviderId('   ')).toBe('empty')
  })

  it('rejects a key that does not start with a letter or digit', () => {
    expect(validateMinimaxProviderId('-provider')).toBe('format')
    expect(validateMinimaxProviderId('_provider')).toBe('format')
  })

  it('rejects a key with unsupported characters', () => {
    expect(validateMinimaxProviderId('my provider')).toBe('format')
    expect(validateMinimaxProviderId('my/provider')).toBe('format')
    expect(validateMinimaxProviderId('provider ')).toBe('format')
  })

  it('rejects the reserved MiniMax keys', () => {
    expect(validateMinimaxProviderId('minimax')).toBe('reserved')
    expect(validateMinimaxProviderId('minimax_api')).toBe('reserved')
    expect(validateMinimaxProviderId('openai-codex')).toBe('reserved')
    expect(validateMinimaxProviderId('provider')).toBe('reserved')
    expect(validateMinimaxProviderId('custom_provider')).toBe('reserved')
    expect(validateMinimaxProviderId('MiniMax')).toBe('reserved')
  })
})

describe('isValidMinimaxLimit', () => {
  it('accepts positive integers only', () => {
    expect(isValidMinimaxLimit(1)).toBe(true)
    expect(isValidMinimaxLimit(128000)).toBe(true)
    expect(isValidMinimaxLimit(0)).toBe(false)
    expect(isValidMinimaxLimit(-1)).toBe(false)
    expect(isValidMinimaxLimit(1.5)).toBe(false)
  })
})

describe('splitMinimaxList / joinMinimaxList', () => {
  it('splits a comma separated list', () => {
    expect(splitMinimaxList('text, image')).toEqual(['text', 'image'])
    expect(splitMinimaxList('text,,image ')).toEqual(['text', 'image'])
    expect(splitMinimaxList('')).toEqual([])
  })

  it('joins a list back', () => {
    expect(joinMinimaxList(['text', 'image'])).toBe('text, image')
    expect(joinMinimaxList(undefined)).toBe('')
  })
})

describe('minimaxCustomModelReference', () => {
  it('prefixes the custom provider route', () => {
    expect(minimaxCustomModelReference('acme', 'model-a')).toBe(
      'custom_provider:acme/model-a'
    )
  })
})

describe('normalizeMinimaxModelReference', () => {
  const customIds = ['acme', 'local']

  it('adds the route prefix to a bare custom provider reference', () => {
    expect(normalizeMinimaxModelReference('acme/model-a', customIds)).toBe(
      'custom_provider:acme/model-a'
    )
    expect(normalizeMinimaxModelReference('  local/gpt-5.2 ', customIds)).toBe(
      'custom_provider:local/gpt-5.2'
    )
  })

  it('keeps model ids that contain a slash', () => {
    expect(
      normalizeMinimaxModelReference('acme/vendor/model-a#thinking', customIds)
    ).toBe('custom_provider:acme/vendor/model-a#thinking')
  })

  it('leaves prefixed and managed references alone', () => {
    expect(
      normalizeMinimaxModelReference('custom_provider:acme/model-a', customIds)
    ).toBe('custom_provider:acme/model-a')
    expect(
      normalizeMinimaxModelReference('minimax/MiniMax-M4', customIds)
    ).toBe('minimax/MiniMax-M4')
    expect(
      normalizeMinimaxModelReference('minimax_api/MiniMax-M4', customIds)
    ).toBe('minimax_api/MiniMax-M4')
  })

  it('leaves values without a provider segment alone', () => {
    expect(normalizeMinimaxModelReference('', customIds)).toBe('')
    expect(normalizeMinimaxModelReference('model-a', customIds)).toBe('model-a')
    expect(normalizeMinimaxModelReference('/model-a', customIds)).toBe(
      '/model-a'
    )
  })
})
