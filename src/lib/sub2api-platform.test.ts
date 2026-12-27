import { describe, it, expect } from 'vitest'
import {
  normalizeBaseUrl,
  getProviderConfigFromPlatform,
  inferProviderFromPlatformAndModel,
  getBaseUrlForProvider,
  getBaseUrlForSub2Api,
  isMultiProtocolPlatform,
  MULTI_PROTOCOL_PROVIDERS,
  DEFAULT_MULTI_PROTOCOL_PROVIDER,
  ensureOpenAICompatibleV1,
  needsOpenAICompatibleV1,
} from './sub2api-platform'

describe('sub2api platform mapping', () => {
  it('appends /v1 for openai', () => {
    expect(normalizeBaseUrl('https://api.openai.com', '/v1')).toBe(
      'https://api.openai.com/v1'
    )
    expect(
      getProviderConfigFromPlatform('openai', 'https://api.openai.com')
    ).toEqual({
      provider: 'openai',
      baseUrl: 'https://api.openai.com/v1',
    })
  })

  it('appends /v1beta for gemini', () => {
    expect(normalizeBaseUrl('https://ai.google.dev', '/v1beta')).toBe(
      'https://ai.google.dev/v1beta'
    )
    expect(
      getProviderConfigFromPlatform('gemini', 'https://ai.google.dev')
    ).toEqual({
      provider: 'generic-chat-completion-api',
      baseUrl: 'https://ai.google.dev/v1beta',
    })
  })

  it('preserves base url for unknown platforms', () => {
    expect(
      getProviderConfigFromPlatform('unknown', 'https://example.com')
    ).toEqual({
      provider: 'generic-chat-completion-api',
      baseUrl: 'https://example.com',
    })
  })

  it('maps grok platform to anthropic provider', () => {
    expect(
      getProviderConfigFromPlatform('grok', 'https://api.example.com')
    ).toEqual({
      provider: 'anthropic',
      baseUrl: 'https://api.example.com',
    })
  })
})

describe('inferProviderFromPlatformAndModel', () => {
  it('prioritizes platform binding for known platforms', () => {
    expect(inferProviderFromPlatformAndModel('openai', 'claude-3-opus')).toBe(
      'openai'
    )
    expect(inferProviderFromPlatformAndModel('anthropic', 'gpt-4')).toBe(
      'anthropic'
    )
    expect(inferProviderFromPlatformAndModel('gemini', 'some-model')).toBe(
      'generic-chat-completion-api'
    )
    expect(inferProviderFromPlatformAndModel('grok', 'gpt-4')).toBe('anthropic')
    expect(inferProviderFromPlatformAndModel('grok', 'some-model')).toBe(
      'anthropic'
    )
  })

  it('handles antigravity platform based on model name', () => {
    expect(
      inferProviderFromPlatformAndModel('antigravity', 'claude-3-opus')
    ).toBe('anthropic')
    expect(
      inferProviderFromPlatformAndModel('antigravity', 'gemini-1.5-pro')
    ).toBe('generic-chat-completion-api')
    expect(
      inferProviderFromPlatformAndModel('antigravity', 'unknown-model')
    ).toBe('anthropic') // defaults to Claude
  })

  it('uses model name prefix matching when platform is null', () => {
    expect(inferProviderFromPlatformAndModel(null, 'claude-3-opus')).toBe(
      'anthropic'
    )
    expect(inferProviderFromPlatformAndModel(null, 'claude-sonnet-4-5')).toBe(
      'anthropic'
    )
    expect(inferProviderFromPlatformAndModel(null, 'gpt-4')).toBe('openai')
    expect(inferProviderFromPlatformAndModel(null, 'gpt-3.5-turbo')).toBe(
      'openai'
    )
    expect(inferProviderFromPlatformAndModel(null, 'mimo-v2.5')).toBe('openai')
    expect(inferProviderFromPlatformAndModel(null, 'mimo-v2.5-pro')).toBe(
      'openai'
    )
  })

  it('handles case-insensitive model name matching', () => {
    expect(inferProviderFromPlatformAndModel(null, 'GPT-5.4')).toBe('openai')
    expect(inferProviderFromPlatformAndModel(null, 'GPT-4o')).toBe('openai')
    expect(inferProviderFromPlatformAndModel(null, 'Claude-3-opus')).toBe(
      'anthropic'
    )
  })

  it('recognizes OpenAI o-series models', () => {
    expect(inferProviderFromPlatformAndModel(null, 'o1')).toBe('openai')
    expect(inferProviderFromPlatformAndModel(null, 'o1-mini')).toBe('openai')
    expect(inferProviderFromPlatformAndModel(null, 'o1-pro')).toBe('openai')
    expect(inferProviderFromPlatformAndModel(null, 'o3')).toBe('openai')
    expect(inferProviderFromPlatformAndModel(null, 'o3-mini')).toBe('openai')
    expect(inferProviderFromPlatformAndModel(null, 'o4-mini')).toBe('openai')
  })

  it('uses model name prefix matching when platform is unknown', () => {
    expect(inferProviderFromPlatformAndModel('unknown', 'claude-3-opus')).toBe(
      'anthropic'
    )
    expect(inferProviderFromPlatformAndModel('unknown', 'gpt-4o')).toBe(
      'openai'
    )
  })

  it('handles case-insensitive platform matching', () => {
    expect(inferProviderFromPlatformAndModel('OpenAI', 'some-model')).toBe(
      'openai'
    )
    expect(
      inferProviderFromPlatformAndModel('Anthropic', 'deepseek-v4-pro')
    ).toBe('anthropic')
    expect(
      inferProviderFromPlatformAndModel('ANTHROPIC', 'deepseek-v4-pro')
    ).toBe('anthropic')
    expect(inferProviderFromPlatformAndModel('Gemini', 'some-model')).toBe(
      'generic-chat-completion-api'
    )
    expect(
      inferProviderFromPlatformAndModel('Antigravity', 'claude-3-opus')
    ).toBe('anthropic')
    expect(inferProviderFromPlatformAndModel('Grok', 'some-model')).toBe(
      'anthropic'
    )
    expect(inferProviderFromPlatformAndModel('GROK', 'gpt-4')).toBe('anthropic')
  })

  it('defaults to generic for unknown platform and model', () => {
    expect(inferProviderFromPlatformAndModel(null, 'some-random-model')).toBe(
      'generic-chat-completion-api'
    )
    expect(inferProviderFromPlatformAndModel('unknown', 'custom-model')).toBe(
      'generic-chat-completion-api'
    )
  })
})

describe('getBaseUrlForProvider', () => {
  it('appends /v1 for openai provider', () => {
    expect(getBaseUrlForProvider('openai', 'https://api.example.com')).toBe(
      'https://api.example.com/v1'
    )
    expect(getBaseUrlForProvider('openai', 'https://api.example.com/')).toBe(
      'https://api.example.com/v1'
    )
  })

  it('preserves url for anthropic provider', () => {
    expect(getBaseUrlForProvider('anthropic', 'https://api.example.com')).toBe(
      'https://api.example.com'
    )
  })

  it('preserves url for generic provider', () => {
    expect(
      getBaseUrlForProvider(
        'generic-chat-completion-api',
        'https://api.example.com'
      )
    ).toBe('https://api.example.com')
  })

  it('handles antigravity platform for anthropic provider', () => {
    expect(
      getBaseUrlForProvider(
        'anthropic',
        'https://api.example.com',
        'antigravity'
      )
    ).toBe('https://api.example.com/antigravity')
  })

  it('handles antigravity platform for generic provider (Gemini)', () => {
    expect(
      getBaseUrlForProvider(
        'generic-chat-completion-api',
        'https://api.example.com',
        'antigravity'
      )
    ).toBe('https://api.example.com/antigravity/v1beta')
  })
})

describe('getBaseUrlForSub2Api', () => {
  it('does not append /v1 for openai provider', () => {
    expect(getBaseUrlForSub2Api('openai', 'https://api.example.com')).toBe(
      'https://api.example.com'
    )
    expect(getBaseUrlForSub2Api('openai', 'https://api.example.com/')).toBe(
      'https://api.example.com/'
    )
  })

  it('preserves url for anthropic provider', () => {
    expect(getBaseUrlForSub2Api('anthropic', 'https://api.example.com')).toBe(
      'https://api.example.com'
    )
  })

  it('appends /v1 for generic provider on every platform', () => {
    // 通用兼容模式走 OpenAI Chat Completions 端点，必须带 /v1
    expect(
      getBaseUrlForSub2Api(
        'generic-chat-completion-api',
        'https://api.example.com'
      )
    ).toBe('https://api.example.com/v1')
    expect(
      getBaseUrlForSub2Api(
        'generic-chat-completion-api',
        'https://api.example.com',
        'openai'
      )
    ).toBe('https://api.example.com/v1')
  })

  it('handles antigravity platform for anthropic provider', () => {
    expect(
      getBaseUrlForSub2Api(
        'anthropic',
        'https://api.example.com',
        'antigravity'
      )
    ).toBe('https://api.example.com/antigravity')
  })

  it('handles antigravity platform for generic provider (Gemini)', () => {
    expect(
      getBaseUrlForSub2Api(
        'generic-chat-completion-api',
        'https://api.example.com',
        'antigravity'
      )
    ).toBe('https://api.example.com/antigravity/v1beta')
  })

  it('keeps the bare url for openai and anthropic on deepseek', () => {
    expect(
      getBaseUrlForSub2Api('openai', 'https://api.example.com', 'deepseek')
    ).toBe('https://api.example.com')
    expect(
      getBaseUrlForSub2Api('anthropic', 'https://api.example.com', 'deepseek')
    ).toBe('https://api.example.com')
  })

  it('appends /v1 for the generic protocol on deepseek', () => {
    expect(
      getBaseUrlForSub2Api(
        'generic-chat-completion-api',
        'https://api.example.com',
        'deepseek'
      )
    ).toBe('https://api.example.com/v1')
    // 尾斜杠与已有后缀都不会重复追加
    expect(
      getBaseUrlForSub2Api(
        'generic-chat-completion-api',
        'https://api.example.com/',
        'deepseek'
      )
    ).toBe('https://api.example.com/v1')
    expect(
      getBaseUrlForSub2Api(
        'generic-chat-completion-api',
        'https://api.example.com/v1',
        'deepseek'
      )
    ).toBe('https://api.example.com/v1')
    // 非多协议平台同样补 /v1（协议决定，而不是平台）
    expect(
      getBaseUrlForSub2Api(
        'generic-chat-completion-api',
        'https://api.example.com',
        'openai'
      )
    ).toBe('https://api.example.com/v1')
  })
})

describe('deepseek platform', () => {
  it('maps platform to openai by default', () => {
    expect(
      inferProviderFromPlatformAndModel('deepseek', 'deepseek-v4-pro')
    ).toBe('openai')
    // platform binding wins over the model name
    expect(inferProviderFromPlatformAndModel('deepseek', 'claude-opus-4')).toBe(
      'openai'
    )
    expect(inferProviderFromPlatformAndModel('DeepSeek', 'some-model')).toBe(
      'openai'
    )
  })

  it('returns openai provider with a bare base url', () => {
    expect(
      getProviderConfigFromPlatform('deepseek', 'https://api.example.com')
    ).toEqual({
      provider: 'openai',
      baseUrl: 'https://api.example.com',
    })
  })

  it('exposes the three selectable protocols with openai first', () => {
    expect(MULTI_PROTOCOL_PROVIDERS).toEqual([
      'openai',
      'anthropic',
      'generic-chat-completion-api',
    ])
    expect(DEFAULT_MULTI_PROTOCOL_PROVIDER).toBe('openai')
  })

  it('detects multi-protocol platforms case-insensitively', () => {
    expect(isMultiProtocolPlatform('deepseek')).toBe(true)
    expect(isMultiProtocolPlatform('DeepSeek')).toBe(true)
    expect(isMultiProtocolPlatform('openai')).toBe(false)
    expect(isMultiProtocolPlatform(null)).toBe(false)
    expect(isMultiProtocolPlatform(undefined)).toBe(false)
  })
})

describe('ensureOpenAICompatibleV1', () => {
  it('appends /v1 for OpenAI-compatible endpoints', () => {
    expect(ensureOpenAICompatibleV1('https://api.example.com')).toBe(
      'https://api.example.com/v1'
    )
    expect(ensureOpenAICompatibleV1('https://api.example.com/')).toBe(
      'https://api.example.com/v1'
    )
  })

  it('keeps existing version paths and empty input', () => {
    expect(ensureOpenAICompatibleV1('https://api.example.com/v1')).toBe(
      'https://api.example.com/v1'
    )
    expect(ensureOpenAICompatibleV1('https://api.example.com/v1beta')).toBe(
      'https://api.example.com/v1beta'
    )
    expect(
      ensureOpenAICompatibleV1('https://ark.cn-beijing.volces.com/api/v3')
    ).toBe('https://ark.cn-beijing.volces.com/api/v3')
    expect(ensureOpenAICompatibleV1('')).toBe('')
    expect(ensureOpenAICompatibleV1('   ')).toBe('')
  })
})

describe('needsOpenAICompatibleV1', () => {
  it('requires /v1 for the generic compatible mode on any channel type', () => {
    expect(
      needsOpenAICompatibleV1('new-api', 'generic-chat-completion-api', true)
    ).toBe(true)
    expect(
      needsOpenAICompatibleV1('sub-2-api', 'generic-chat-completion-api', true)
    ).toBe(true)
    expect(
      needsOpenAICompatibleV1(null, 'generic-chat-completion-api', true)
    ).toBe(true)
  })

  it('requires /v1 for sub2api channels on chat completions', () => {
    // 非多协议平台的 sub2api 渠道不携带 provider，协议由平台推断
    expect(needsOpenAICompatibleV1('sub-2-api', undefined, true)).toBe(true)
  })

  it('leaves other protocols and channel types untouched', () => {
    expect(needsOpenAICompatibleV1('sub-2-api', undefined, false)).toBe(false)
    expect(needsOpenAICompatibleV1('new-api', undefined, true)).toBe(false)
    expect(needsOpenAICompatibleV1('cli-proxy-api', undefined, true)).toBe(
      false
    )
    expect(needsOpenAICompatibleV1('general', undefined, true)).toBe(false)
    expect(needsOpenAICompatibleV1(null, undefined, true)).toBe(false)
  })
})
