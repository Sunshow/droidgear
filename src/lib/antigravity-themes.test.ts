import { describe, expect, it } from 'vitest'
import {
  getColorSchemeSwatchColors,
  resolveAntigravityPalette,
} from './antigravity-themes'

describe('antigravity-themes', () => {
  it('resolves all concrete color schemes accurately', () => {
    const tokyo = resolveAntigravityPalette('tokyo night', {
      isDarkHost: false,
    })
    expect(tokyo.bg).toBe('#08090d')
    expect(tokyo.accent).toBe('#6399fe')
    expect(tokyo.mode).toBe('#ff8d4c')
    expect(tokyo.success).toBe('#86c950')
    expect(
      resolveAntigravityPalette('solarized light', { isDarkHost: true }).bg
    ).toBe('#fdf6e3')
    expect(
      resolveAntigravityPalette('solarized dark', { isDarkHost: false }).bg
    ).toBe('#002b36')
    expect(
      resolveAntigravityPalette('colorblind-friendly light', {
        isDarkHost: false,
      }).accent
    ).toBe('#0072b2')
    expect(
      resolveAntigravityPalette('colorblind-friendly dark', {
        isDarkHost: false,
      }).accent
    ).toBe('#56b4e9')
    expect(
      resolveAntigravityPalette('light', { isDarkHost: true }).isDark
    ).toBe(false)
    expect(
      resolveAntigravityPalette('dark', { isDarkHost: false }).isDark
    ).toBe(true)
  })

  it('resolves terminal scheme according to host appearance', () => {
    expect(
      resolveAntigravityPalette('terminal', { isDarkHost: false }).isDark
    ).toBe(false)
    expect(
      resolveAntigravityPalette('terminal', { isDarkHost: true }).isDark
    ).toBe(true)
  })

  it('resolves adaptive scheme to lightColorScheme or darkColorScheme', () => {
    const lightResolved = resolveAntigravityPalette('adaptive', {
      isDarkHost: false,
      lightColorScheme: 'solarized light',
      darkColorScheme: 'tokyo night',
    })
    expect(lightResolved.id).toBe('solarized light')
    expect(lightResolved.bg).toBe('#fdf6e3')

    const darkResolved = resolveAntigravityPalette('adaptive', {
      isDarkHost: true,
      lightColorScheme: 'solarized light',
      darkColorScheme: 'tokyo night',
    })
    expect(darkResolved.id).toBe('tokyo night')
    expect(darkResolved.bg).toBe('#08090d')
  })

  it('returns 3-dot swatch colors for schemes including adaptive', () => {
    expect(getColorSchemeSwatchColors('tokyo night', false)).toHaveLength(3)
    expect(getColorSchemeSwatchColors('adaptive', false)).toEqual([
      '#fdf6e3',
      '#6399fe',
      '#08090d',
    ])
  })
})
