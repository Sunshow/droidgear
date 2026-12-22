import { describe, it, expect } from 'vitest'
import {
  effortToBudgetTokens,
  getDefaultMaxOutputTokens,
  hasOpaqueClaudeModelId,
  isAnthropicAdaptiveThinkingModel,
  isRecognizedClaudeModelId,
  isStrictSamplingModel,
  supportsMaxEffort,
  supportsXhighEffort,
  trimToNull,
} from './utils'

describe('isStrictSamplingModel', () => {
  it('covers Opus 4.7, 4.8, 5, 5.5, Sonnet 5.5, Haiku 5.5 and Fable 5 / 5.1 / 5.2', () => {
    expect(isStrictSamplingModel('claude-opus-4.7')).toBe(true)
    expect(isStrictSamplingModel('claude-opus-4.8')).toBe(true)
    expect(isStrictSamplingModel('claude-opus-5')).toBe(true)
    expect(isStrictSamplingModel('claude-opus-5-5')).toBe(true)
    expect(isStrictSamplingModel('claude-sonnet-5-5')).toBe(true)
    expect(isStrictSamplingModel('claude-haiku-5-5')).toBe(true)
    expect(isStrictSamplingModel('claude-fable-5')).toBe(true)
    expect(isStrictSamplingModel('claude-fable-5-1')).toBe(true)
    expect(isStrictSamplingModel('claude-fable-5-2')).toBe(true)
    expect(isStrictSamplingModel('claude-fable-5.2')).toBe(true)
    expect(isStrictSamplingModel('claude-opus-5.5')).toBe(true)
    expect(isStrictSamplingModel('claude-sonnet-5.5')).toBe(true)
    expect(isStrictSamplingModel('claude-haiku-5.5')).toBe(true)
    expect(isStrictSamplingModel('claude-opus-5-6')).toBe(true)
    expect(isStrictSamplingModel('claude-opus-5.6')).toBe(true)
    expect(isStrictSamplingModel('claude-sonnet-5-6')).toBe(true)
    expect(isStrictSamplingModel('claude-sonnet-5.6')).toBe(true)
  })

  it('flags GPT-5/o-series and Kimi models that reject sampling params', () => {
    expect(isStrictSamplingModel('gpt-5')).toBe(true)
    expect(isStrictSamplingModel('gpt-6-astra')).toBe(true)
    expect(isStrictSamplingModel('gpt-6-luna')).toBe(true)
    expect(isStrictSamplingModel('gpt-6-sol')).toBe(true)
    expect(isStrictSamplingModel('gpt-6.1-sol')).toBe(true)
    expect(isStrictSamplingModel('gpt-6.2-sol')).toBe(true)
    expect(isStrictSamplingModel('gpt-6.2-astra')).toBe(true)
    expect(isStrictSamplingModel('gpt-6.3-astra')).toBe(true)
    expect(isStrictSamplingModel('o3-mini')).toBe(true)
    expect(isStrictSamplingModel('kimi-k2.5')).toBe(true)
    expect(isStrictSamplingModel('kimi-k2.7-code')).toBe(true)
    expect(isStrictSamplingModel('claude-sonnet-5')).toBe(true)
    expect(isStrictSamplingModel('kimi-k3')).toBe(true)
    expect(isStrictSamplingModel('kimi-k3.1-pro')).toBe(true)
    expect(isStrictSamplingModel('minimax-m4')).toBe(true)
    expect(isStrictSamplingModel('MiniMax-M4')).toBe(true)
    expect(isStrictSamplingModel('minimax-m4-highspeed')).toBe(true)
    expect(isStrictSamplingModel('MiniMax-M4-Highspeed')).toBe(true)
  })

  it('does not flag other models', () => {
    expect(isStrictSamplingModel('claude-opus-4.6')).toBe(false)
    expect(isStrictSamplingModel('claude-sonnet-4.6')).toBe(false)
    expect(isStrictSamplingModel('gpt-5.3-chat-latest')).toBe(false)
    expect(isStrictSamplingModel('gpt-5.1')).toBe(false)
    expect(isStrictSamplingModel('gpt-5.2')).toBe(false)
    expect(isStrictSamplingModel('gpt-5.3-codex')).toBe(false)
    expect(isStrictSamplingModel('gpt-5.4')).toBe(false)
    expect(isStrictSamplingModel('gpt-5.4-mini')).toBe(false)
    expect(isStrictSamplingModel('gpt-5.4-nano')).toBe(false)
    expect(isStrictSamplingModel('claude-opus-4.7-custom-deploy')).toBe(false)
    expect(isStrictSamplingModel('grok-4.6')).toBe(false)
    expect(isStrictSamplingModel('grok-4.7')).toBe(false)
    expect(isStrictSamplingModel('mimo-v2.6-pro')).toBe(false)
    expect(isStrictSamplingModel('gemini-3.6-flash')).toBe(false)
    expect(isStrictSamplingModel('gemini-3.7-flash')).toBe(false)
    expect(isStrictSamplingModel('gemini-3.8-flash')).toBe(false)
    expect(isStrictSamplingModel('qwen3.8-max')).toBe(false)
    expect(isStrictSamplingModel('deepseek-v4-flash-vision-exp')).toBe(false)
    expect(isStrictSamplingModel('gemini-4-argon')).toBe(false)
    expect(isStrictSamplingModel('gemini-4-carbon')).toBe(false)
    expect(isStrictSamplingModel('gemini-4-hydrogen')).toBe(false)
    expect(isStrictSamplingModel('gemini-4-neon')).toBe(false)
    expect(isStrictSamplingModel('gemini-helium')).toBe(false)
    expect(isStrictSamplingModel('gemini-4-helium')).toBe(false)
    expect(isStrictSamplingModel('glm-5.3')).toBe(false)
    expect(isStrictSamplingModel('glm-5.3-flash')).toBe(false)
    expect(isStrictSamplingModel('glm-5.3-flashx')).toBe(false)
    expect(isStrictSamplingModel('glm-5.4')).toBe(false)
    expect(isStrictSamplingModel('gpt-6.1-terra')).toBe(false)
    expect(isStrictSamplingModel('minimax-m3')).toBe(false)
    expect(isStrictSamplingModel('minimax-m3.1-flash')).toBe(false)
    expect(isStrictSamplingModel('mistral-large-4')).toBe(false)
    expect(isStrictSamplingModel('mistral-5-flash')).toBe(false)
    expect(isStrictSamplingModel('mistral-5-nano')).toBe(false)
    expect(isStrictSamplingModel('qwen4-35b-a3b')).toBe(false)
    expect(isStrictSamplingModel('qwen4-max')).toBe(false)
  })
})

describe('isAnthropicAdaptiveThinkingModel', () => {
  it('matches Opus 4.6 / 4.7 / 4.8 / 5 / 5.5, Sonnet 4.6 / 5 / 5.5, Haiku 5.5, and Fable 5 / 5.1 / 5.2', () => {
    expect(isAnthropicAdaptiveThinkingModel('claude-opus-4.7')).toBe(true)
    expect(isAnthropicAdaptiveThinkingModel('claude-opus-4-7')).toBe(true)
    expect(isAnthropicAdaptiveThinkingModel('claude-opus-4.8')).toBe(true)
    expect(isAnthropicAdaptiveThinkingModel('claude-opus-4-8')).toBe(true)
    expect(isAnthropicAdaptiveThinkingModel('claude-opus-5')).toBe(true)
    expect(isAnthropicAdaptiveThinkingModel('claude-opus-5-5')).toBe(true)
    expect(isAnthropicAdaptiveThinkingModel('claude-sonnet-5-5')).toBe(true)
    expect(isAnthropicAdaptiveThinkingModel('claude-haiku-5-5')).toBe(true)
    expect(isAnthropicAdaptiveThinkingModel('claude-opus-4.6')).toBe(true)
    expect(isAnthropicAdaptiveThinkingModel('claude-sonnet-4.6')).toBe(true)
    expect(isAnthropicAdaptiveThinkingModel('claude-sonnet-5')).toBe(true)
    expect(isAnthropicAdaptiveThinkingModel('claude-fable-5')).toBe(true)
    expect(isAnthropicAdaptiveThinkingModel('claude-fable-5-1')).toBe(true)
    expect(isAnthropicAdaptiveThinkingModel('claude-fable-5-2')).toBe(true)
    expect(isAnthropicAdaptiveThinkingModel('claude-opus-5.5')).toBe(true)
    expect(isAnthropicAdaptiveThinkingModel('claude-sonnet-5.5')).toBe(true)
    expect(isAnthropicAdaptiveThinkingModel('claude-haiku-5.5')).toBe(true)
    expect(isAnthropicAdaptiveThinkingModel('claude-opus-5-6')).toBe(true)
    expect(isAnthropicAdaptiveThinkingModel('claude-opus-5.6')).toBe(true)
    expect(isAnthropicAdaptiveThinkingModel('claude-sonnet-5-6')).toBe(true)
    expect(isAnthropicAdaptiveThinkingModel('claude-sonnet-5.6')).toBe(true)
  })

  it('rejects older claude models and unregistered IDs', () => {
    expect(isAnthropicAdaptiveThinkingModel('claude-opus-4.5')).toBe(false)
    expect(isAnthropicAdaptiveThinkingModel('claude-sonnet-4.5')).toBe(false)
    expect(isAnthropicAdaptiveThinkingModel('claude-haiku-4.5')).toBe(false)
    expect(
      isAnthropicAdaptiveThinkingModel('claude-opus-4.7-custom-deploy')
    ).toBe(false)
  })
})

describe('supportsMaxEffort', () => {
  it('applies to all claude- models', () => {
    expect(supportsMaxEffort('claude-opus-4.7')).toBe(true)
    expect(supportsMaxEffort('claude-opus-4-7')).toBe(true)
    expect(supportsMaxEffort('claude-opus-4.8')).toBe(true)
    expect(supportsMaxEffort('claude-opus-4-8')).toBe(true)
    expect(supportsMaxEffort('claude-opus-4.6')).toBe(true)
    expect(supportsMaxEffort('claude-sonnet-4.6')).toBe(true)
    expect(supportsMaxEffort('claude-opus-4.5')).toBe(true)
    expect(supportsMaxEffort('claude-sonnet-4.5')).toBe(true)
    expect(supportsMaxEffort('claude-haiku-4.5')).toBe(true)
    expect(supportsMaxEffort('claude-sonnet-5')).toBe(true)
    expect(supportsMaxEffort('claude-opus-5-5')).toBe(true)
    expect(supportsMaxEffort('claude-sonnet-5-5')).toBe(true)
    expect(supportsMaxEffort('claude-haiku-5-5')).toBe(true)
    expect(supportsMaxEffort('claude-opus-5.5')).toBe(true)
    expect(supportsMaxEffort('claude-sonnet-5.5')).toBe(true)
    expect(supportsMaxEffort('claude-haiku-5.5')).toBe(true)
    expect(supportsMaxEffort('claude-opus-5-6')).toBe(true)
    expect(supportsMaxEffort('claude-opus-5.6')).toBe(true)
    expect(supportsMaxEffort('claude-sonnet-5-6')).toBe(true)
    expect(supportsMaxEffort('claude-sonnet-5.6')).toBe(true)
  })

  it('applies to registry whitelist models with max effort', () => {
    expect(supportsMaxEffort('deepseek-v4-pro')).toBe(true)
    expect(supportsMaxEffort('deepseek-v4-flash-vision-exp')).toBe(true)
    expect(supportsMaxEffort('deepseek-v4.1-flash')).toBe(true)
    // deepseek-flash is an alias of deepseek-v4.1-flash
    expect(supportsMaxEffort('deepseek-flash')).toBe(true)
    expect(supportsMaxEffort('gpt-5.6')).toBe(true)
    expect(supportsMaxEffort('gpt-5.6-luna')).toBe(true)
    expect(supportsMaxEffort('gpt-6-astra')).toBe(true)
    expect(supportsMaxEffort('gpt-6.1-sol')).toBe(true)
    expect(supportsMaxEffort('gpt-6.2-sol')).toBe(true)
    expect(supportsMaxEffort('gpt-6.2-astra')).toBe(true)
    expect(supportsMaxEffort('gpt-6.3-astra')).toBe(true)
    expect(supportsMaxEffort('gpt-6-sol')).toBe(true)
    expect(supportsMaxEffort('gpt-6-luna')).toBe(true)
    expect(supportsMaxEffort('kimi-k3')).toBe(true)
    expect(supportsMaxEffort('claude-fable-5-1')).toBe(true)
    expect(supportsMaxEffort('claude-fable-5-2')).toBe(true)
    expect(supportsMaxEffort('glm-5.3')).toBe(true)
    expect(supportsMaxEffort('glm-5.3-flash')).toBe(true)
    expect(supportsMaxEffort('glm-5.3-flashx')).toBe(true)
    expect(supportsMaxEffort('glm-5.4')).toBe(true)
    expect(supportsMaxEffort('gpt-6.1-terra')).toBe(true)
    expect(supportsMaxEffort('kimi-k3.1-pro')).toBe(true)
    expect(supportsMaxEffort('minimax-m3.1-flash')).toBe(true)
    expect(supportsMaxEffort('minimax-m4')).toBe(true)
    expect(supportsMaxEffort('MiniMax-M4')).toBe(true)
    expect(supportsMaxEffort('minimax-m4-highspeed')).toBe(true)
    expect(supportsMaxEffort('MiniMax-M4-Highspeed')).toBe(true)
    expect(supportsMaxEffort('mistral-5-flash')).toBe(true)
    expect(supportsMaxEffort('mistral-5-nano')).toBe(true)
  })

  it('does not apply to older openai models without max', () => {
    expect(supportsMaxEffort('gpt-5.2')).toBe(false)
    expect(supportsMaxEffort('o3-mini')).toBe(false)
    expect(supportsMaxEffort('gemini-3.8-flash')).toBe(false)
    expect(supportsMaxEffort('gemini-4-argon')).toBe(false)
    expect(supportsMaxEffort('gemini-4-carbon')).toBe(false)
    expect(supportsMaxEffort('gemini-4-hydrogen')).toBe(false)
    expect(supportsMaxEffort('gemini-4-neon')).toBe(false)
    expect(supportsMaxEffort('gemini-helium')).toBe(false)
    expect(supportsMaxEffort('gemini-4-helium')).toBe(false)
    expect(supportsMaxEffort('grok-4.7')).toBe(false)
    expect(supportsMaxEffort('minimax-m3')).toBe(false)
    expect(supportsMaxEffort('mistral-large-4')).toBe(false)
    expect(supportsMaxEffort('qwen3.8-max')).toBe(false)
    expect(supportsMaxEffort('qwen4-35b-a3b')).toBe(false)
    expect(supportsMaxEffort('qwen4-max')).toBe(false)
  })
})

describe('supportsXhighEffort', () => {
  it('allows xhigh from registry for Claude and openai reasoning models', () => {
    // All registered Claude models expose full effort list including xhigh.
    expect(supportsXhighEffort('claude-opus-4.7')).toBe(true)
    expect(supportsXhighEffort('claude-opus-4-7')).toBe(true)
    expect(supportsXhighEffort('claude-opus-4.8')).toBe(true)
    expect(supportsXhighEffort('claude-opus-4-8')).toBe(true)
    expect(supportsXhighEffort('claude-sonnet-5')).toBe(true)
    expect(supportsXhighEffort('claude-opus-4.6')).toBe(true)
    expect(supportsXhighEffort('claude-sonnet-4.6')).toBe(true)
    expect(supportsXhighEffort('claude-opus-4.5')).toBe(true)
    expect(supportsXhighEffort('claude-sonnet-4.5')).toBe(true)
    expect(supportsXhighEffort('claude-haiku-4.5')).toBe(true)
    expect(supportsXhighEffort('claude-sonnet-5')).toBe(true)
    expect(supportsXhighEffort('gpt-5.2')).toBe(true)
    expect(supportsXhighEffort('o3-mini')).toBe(true)
    expect(supportsXhighEffort('grok-4.5')).toBe(true)
    expect(supportsXhighEffort('grok-4.6')).toBe(true)
    expect(supportsXhighEffort('gpt-6-astra')).toBe(true)
    expect(supportsXhighEffort('gpt-6.1-sol')).toBe(true)
    expect(supportsXhighEffort('gpt-6.2-sol')).toBe(true)
    expect(supportsXhighEffort('gpt-6.2-astra')).toBe(true)
    expect(supportsXhighEffort('gpt-6.3-astra')).toBe(true)
    expect(supportsXhighEffort('gpt-6-sol')).toBe(true)
    expect(supportsXhighEffort('gpt-6-luna')).toBe(true)
    expect(supportsXhighEffort('grok-4.7')).toBe(true)
    expect(supportsXhighEffort('claude-opus-5.5')).toBe(true)
    expect(supportsXhighEffort('claude-sonnet-5.5')).toBe(true)
    expect(supportsXhighEffort('claude-haiku-5.5')).toBe(true)
    expect(supportsXhighEffort('claude-fable-5-1')).toBe(true)
    expect(supportsXhighEffort('claude-fable-5-2')).toBe(true)
    // Gemini 4 Hydrogen, Neon, and Helium advertise xhigh alongside low / medium / high.
    expect(supportsXhighEffort('gemini-4-hydrogen')).toBe(true)
    expect(supportsXhighEffort('gemini-4-neon')).toBe(true)
    expect(supportsXhighEffort('gemini-helium')).toBe(true)
    expect(supportsXhighEffort('gemini-4-helium')).toBe(true)
    // GPT-6.1 Terra and MiniMax M3.1 Flash / M4 / M4 Highspeed expose xhigh as well.
    expect(supportsXhighEffort('gpt-6.1-terra')).toBe(true)
    expect(supportsXhighEffort('minimax-m3.1-flash')).toBe(true)
    expect(supportsXhighEffort('minimax-m4')).toBe(true)
    expect(supportsXhighEffort('MiniMax-M4')).toBe(true)
    expect(supportsXhighEffort('minimax-m4-highspeed')).toBe(true)
    expect(supportsXhighEffort('MiniMax-M4-Highspeed')).toBe(true)
    expect(supportsXhighEffort('claude-opus-5-5')).toBe(true)
    expect(supportsXhighEffort('claude-sonnet-5-5')).toBe(true)
    expect(supportsXhighEffort('claude-haiku-5-5')).toBe(true)
    expect(supportsXhighEffort('claude-opus-5-6')).toBe(true)
    expect(supportsXhighEffort('claude-opus-5.6')).toBe(true)
    expect(supportsXhighEffort('claude-sonnet-5-6')).toBe(true)
    expect(supportsXhighEffort('claude-sonnet-5.6')).toBe(true)
    expect(supportsXhighEffort('qwen3.8-max')).toBe(true)
    expect(supportsXhighEffort('qwen4-35b-a3b')).toBe(true)
    expect(supportsXhighEffort('qwen4-max')).toBe(true)
  })

  it('respects registry whitelist for xhigh', () => {
    // deepseek-v4-pro has whitelist: ["none", "low", "high", "max"] — no xhigh
    expect(supportsXhighEffort('deepseek-v4-pro')).toBe(false)
    // deepseek-v4-flash-vision-exp whitelist: ["none", "low", "high", "max"] — no xhigh
    expect(supportsXhighEffort('deepseek-v4-flash-vision-exp')).toBe(false)
    // deepseek-v4.1-flash whitelist: ["none", "low", "high", "max"] — no xhigh
    expect(supportsXhighEffort('deepseek-v4.1-flash')).toBe(false)
    expect(supportsXhighEffort('deepseek-flash')).toBe(false)
    // kimi-k3 whitelist: ["low", "high", "max"] — no xhigh
    expect(supportsXhighEffort('kimi-k3')).toBe(false)
    // glm-5.3 / 5.4 and mistral-5 family whitelist: ["low", "high", "max"] — no xhigh
    expect(supportsXhighEffort('glm-5.3')).toBe(false)
    expect(supportsXhighEffort('glm-5.3-flash')).toBe(false)
    expect(supportsXhighEffort('glm-5.3-flashx')).toBe(false)
    expect(supportsXhighEffort('glm-5.4')).toBe(false)
    expect(supportsXhighEffort('mistral-5-flash')).toBe(false)
    expect(supportsXhighEffort('mistral-5-nano')).toBe(false)
  })

  it('rejects xhigh on non-reasoning registry models', () => {
    expect(supportsXhighEffort('gemini-2.5-pro')).toBe(false)
    expect(supportsXhighEffort('gemini-3.8-flash')).toBe(false)
    expect(supportsXhighEffort('gemini-4-argon')).toBe(false)
    expect(supportsXhighEffort('gemini-4-carbon')).toBe(false)
    expect(supportsXhighEffort('minimax-m3')).toBe(false)
    expect(supportsXhighEffort('mistral-large-4')).toBe(false)
    // kimi-k3.1-pro whitelist: ["low", "high", "max"] — no xhigh
    expect(supportsXhighEffort('kimi-k3.1-pro')).toBe(false)
  })

  it('does not grant xhigh to unregistered Claude IDs', () => {
    // Pure registry: unregistered IDs are not whitelisted by name.
    expect(supportsXhighEffort('claude-opus-4.7-custom-deploy')).toBe(false)
    expect(supportsXhighEffort('claude-opus-4.5-custom-deploy')).toBe(false)
  })

  it('is permissive for unknown/empty IDs', () => {
    expect(supportsXhighEffort('')).toBe(true)
  })
})

describe('Claude model id helpers', () => {
  it('recognizes official claude model ids', () => {
    expect(isRecognizedClaudeModelId('claude-sonnet-4-5')).toBe(true)
    expect(isRecognizedClaudeModelId('claude_opus_4_7')).toBe(true)
    expect(isRecognizedClaudeModelId(' claude-haiku-4-5 ')).toBe(true)
  })

  it('treats custom deployment names as opaque', () => {
    expect(hasOpaqueClaudeModelId('gateway-prod-model')).toBe(true)
    expect(hasOpaqueClaudeModelId('anthropic/claude-sonnet-4-5')).toBe(true)
    expect(hasOpaqueClaudeModelId('')).toBe(false)
    expect(hasOpaqueClaudeModelId(null)).toBe(false)
    expect(hasOpaqueClaudeModelId('claude-sonnet-4-5')).toBe(false)
  })
})

describe('getDefaultMaxOutputTokens', () => {
  it('uses registry value for Opus models regardless of effort', () => {
    expect(getDefaultMaxOutputTokens('claude-opus-4.7')).toBe(128000)
    expect(getDefaultMaxOutputTokens('claude-opus-4.8')).toBe(128000)
    expect(getDefaultMaxOutputTokens('claude-opus-5')).toBe(128000)
    expect(getDefaultMaxOutputTokens('claude-opus-4-8')).toBe(128000)
    expect(getDefaultMaxOutputTokens('claude-opus-5-5')).toBe(128000)
    expect(getDefaultMaxOutputTokens('claude-opus-5-6')).toBe(128000)
    expect(getDefaultMaxOutputTokens('claude-opus-5.6')).toBe(128000)
  })

  it('uses registry values for other claude models', () => {
    expect(getDefaultMaxOutputTokens('claude-opus-4.6')).toBe(128000)
    expect(getDefaultMaxOutputTokens('claude-sonnet-4.5')).toBe(64000)
    expect(getDefaultMaxOutputTokens('claude-sonnet-5')).toBe(128000)
    expect(getDefaultMaxOutputTokens('claude-sonnet-5-5')).toBe(128000)
    expect(getDefaultMaxOutputTokens('claude-sonnet-5-6')).toBe(128000)
    expect(getDefaultMaxOutputTokens('claude-sonnet-5.6')).toBe(128000)
    expect(getDefaultMaxOutputTokens('claude-haiku-5-5')).toBe(128000)
    expect(getDefaultMaxOutputTokens('claude-opus-5.5')).toBe(128000)
    expect(getDefaultMaxOutputTokens('claude-sonnet-5.5')).toBe(128000)
    expect(getDefaultMaxOutputTokens('claude-haiku-5.5')).toBe(128000)
    expect(getDefaultMaxOutputTokens('claude-fable-5.2')).toBe(128000)
  })

  it('uses registry values for non-claude models', () => {
    expect(getDefaultMaxOutputTokens('gpt-5.2')).toBe(128000)
    expect(getDefaultMaxOutputTokens('gpt-6-astra')).toBe(128000)
    expect(getDefaultMaxOutputTokens('gpt-6.1-sol')).toBe(128000)
    expect(getDefaultMaxOutputTokens('gpt-6.2-sol')).toBe(128000)
    expect(getDefaultMaxOutputTokens('gpt-6.2-astra')).toBe(128000)
    expect(getDefaultMaxOutputTokens('gpt-6.3-astra')).toBe(128000)
    expect(getDefaultMaxOutputTokens('gpt-6-sol')).toBe(128000)
    expect(getDefaultMaxOutputTokens('gpt-6-luna')).toBe(128000)
    expect(getDefaultMaxOutputTokens('mimo-v2.6-pro')).toBe(131072)
    expect(getDefaultMaxOutputTokens('gemini-2.5-pro')).toBe(65536)
    expect(getDefaultMaxOutputTokens('kimi-k3')).toBe(1048576)
    expect(getDefaultMaxOutputTokens('grok-4.6')).toBe(500000)
    expect(getDefaultMaxOutputTokens('grok-4.7')).toBe(500000)
    expect(getDefaultMaxOutputTokens('gemini-3.6-flash')).toBe(65536)
    expect(getDefaultMaxOutputTokens('gemini-3.7-flash')).toBe(65536)
    expect(getDefaultMaxOutputTokens('gemini-3.8-flash')).toBe(65536)
    expect(getDefaultMaxOutputTokens('qwen3.8-max')).toBe(131072)
    expect(getDefaultMaxOutputTokens('deepseek-v4-flash-vision-exp')).toBe(
      393216
    )
    expect(getDefaultMaxOutputTokens('deepseek-v4.1-flash')).toBe(393216)
    // alias resolves to the same registry entry
    expect(getDefaultMaxOutputTokens('deepseek-flash')).toBe(393216)
    expect(getDefaultMaxOutputTokens('gemini-4-argon')).toBe(65536)
    expect(getDefaultMaxOutputTokens('gemini-4-carbon')).toBe(65536)
    expect(getDefaultMaxOutputTokens('gemini-4-hydrogen')).toBe(65536)
    expect(getDefaultMaxOutputTokens('gemini-4-neon')).toBe(65536)
    expect(getDefaultMaxOutputTokens('gemini-helium')).toBe(65536)
    expect(getDefaultMaxOutputTokens('gemini-4-helium')).toBe(65536)
    expect(getDefaultMaxOutputTokens('glm-5.3')).toBe(131072)
    expect(getDefaultMaxOutputTokens('glm-5.3-flash')).toBe(131072)
    expect(getDefaultMaxOutputTokens('glm-5.3-flashx')).toBe(131072)
    expect(getDefaultMaxOutputTokens('glm-5.4')).toBe(131072)
    expect(getDefaultMaxOutputTokens('gpt-6.1-terra')).toBe(128000)
    expect(getDefaultMaxOutputTokens('kimi-k3.1-pro')).toBe(1048576)
    expect(getDefaultMaxOutputTokens('minimax-m3')).toBe(524288)
    expect(getDefaultMaxOutputTokens('minimax-m3.1-flash')).toBe(524288)
    expect(getDefaultMaxOutputTokens('minimax-m4')).toBe(262144)
    expect(getDefaultMaxOutputTokens('MiniMax-M4')).toBe(262144)
    expect(getDefaultMaxOutputTokens('minimax-m4-highspeed')).toBe(262144)
    expect(getDefaultMaxOutputTokens('MiniMax-M4-Highspeed')).toBe(262144)
    expect(getDefaultMaxOutputTokens('mistral-5-flash')).toBe(256000)
    expect(getDefaultMaxOutputTokens('mistral-5-nano')).toBe(256000)
    expect(getDefaultMaxOutputTokens('mistral-large-4')).toBe(262144)
    expect(getDefaultMaxOutputTokens('qwen4-35b-a3b')).toBe(262144)
    expect(getDefaultMaxOutputTokens('qwen4-max')).toBe(262144)
  })

  it('falls back to generic rules for unregistered IDs', () => {
    expect(getDefaultMaxOutputTokens('claude-opus-4.7-custom-deploy')).toBe(
      64000
    )
    expect(getDefaultMaxOutputTokens('gateway-prod-model')).toBe(16384)
  })
})

describe('effortToBudgetTokens', () => {
  it('maps known efforts to budget sizes', () => {
    expect(effortToBudgetTokens('low')).toBe(4096)
    expect(effortToBudgetTokens('medium')).toBe(8192)
    expect(effortToBudgetTokens('high')).toBe(16384)
    expect(effortToBudgetTokens('xhigh')).toBe(32768)
    expect(effortToBudgetTokens('max')).toBe(32768)
  })

  it('falls back to a safe minimum for unknown values', () => {
    expect(effortToBudgetTokens('none')).toBe(4096)
    expect(effortToBudgetTokens('')).toBe(4096)
  })
})

describe('trimToNull', () => {
  it('trims leading and trailing whitespace', () => {
    expect(trimToNull('  https://api.example.com  ')).toBe(
      'https://api.example.com'
    )
    expect(trimToNull('\tsk-abc123\t')).toBe('sk-abc123')
    expect(trimToNull('\nsk-abc123\r\n')).toBe('sk-abc123')
  })

  it('returns null for empty or whitespace-only input', () => {
    expect(trimToNull('')).toBeNull()
    expect(trimToNull('   ')).toBeNull()
    expect(trimToNull('\t\n ')).toBeNull()
  })

  it('returns null for null and undefined', () => {
    expect(trimToNull(null)).toBeNull()
    expect(trimToNull(undefined)).toBeNull()
  })

  it('keeps non-whitespace content intact', () => {
    expect(trimToNull('sk-abc123')).toBe('sk-abc123')
  })
})
