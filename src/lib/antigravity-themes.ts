export interface AntigravityTerminalPalette {
  id: string
  bg: string
  surface: string
  border: string
  fg: string
  muted: string
  accent: string
  accentText: string
  thinking: string
  tool: string
  success: string
  warning: string
  error: string
  diffAddBg: string
  diffAddFg: string
  diffDelBg: string
  diffDelFg: string
  statusBg: string
  isDark: boolean
}

const LIGHT_PALETTE: AntigravityTerminalPalette = {
  id: 'light',
  bg: '#ffffff',
  surface: '#f4f4f5',
  border: '#e4e4e7',
  fg: '#18181b',
  muted: '#71717a',
  accent: '#2563eb',
  accentText: '#ffffff',
  thinking: '#6b7280',
  tool: '#0284c7',
  success: '#059669',
  warning: '#d97706',
  error: '#dc2626',
  diffAddBg: '#ecfdf5',
  diffAddFg: '#047857',
  diffDelBg: '#fef2f2',
  diffDelFg: '#b91c1c',
  statusBg: '#f4f4f5',
  isDark: false,
}

const DARK_PALETTE: AntigravityTerminalPalette = {
  id: 'dark',
  bg: '#0f1117',
  surface: '#181b24',
  border: '#272b38',
  fg: '#e4e4e7',
  muted: '#8e95a5',
  accent: '#60a5fa',
  accentText: '#0f1117',
  thinking: '#9ca3af',
  tool: '#38bdf8',
  success: '#34d399',
  warning: '#fbbf24',
  error: '#f87171',
  diffAddBg: 'rgba(16, 185, 129, 0.14)',
  diffAddFg: '#6ee7b7',
  diffDelBg: 'rgba(248, 113, 113, 0.14)',
  diffDelFg: '#fca5a5',
  statusBg: '#151821',
  isDark: true,
}

const PALETTES: Record<string, AntigravityTerminalPalette> = {
  light: LIGHT_PALETTE,
  'solarized light': {
    id: 'solarized light',
    bg: '#fdf6e3',
    surface: '#eee8d5',
    border: '#d9d2be',
    fg: '#586e75',
    muted: '#93a1a1',
    accent: '#268bd2',
    accentText: '#fdf6e3',
    thinking: '#839496',
    tool: '#2aa198',
    success: '#859900',
    warning: '#b58900',
    error: '#dc322f',
    diffAddBg: '#ecf0d3',
    diffAddFg: '#6c7c00',
    diffDelBg: '#f9e3dc',
    diffDelFg: '#cb4b16',
    statusBg: '#eee8d5',
    isDark: false,
  },
  'colorblind-friendly light': {
    id: 'colorblind-friendly light',
    bg: '#ffffff',
    surface: '#f3f6fa',
    border: '#d8e0ea',
    fg: '#161b22',
    muted: '#57606a',
    accent: '#0072b2',
    accentText: '#ffffff',
    thinking: '#5a6577',
    tool: '#0072b2',
    success: '#009e73',
    warning: '#e69f00',
    error: '#d55e00',
    diffAddBg: '#e6f4fb',
    diffAddFg: '#005a8d',
    diffDelBg: '#fdf0e6',
    diffDelFg: '#b34d00',
    statusBg: '#eef3f8',
    isDark: false,
  },
  dark: DARK_PALETTE,
  'solarized dark': {
    id: 'solarized dark',
    bg: '#002b36',
    surface: '#073642',
    border: '#134957',
    fg: '#93a1a1',
    muted: '#657b83',
    accent: '#268bd2',
    accentText: '#fdf6e3',
    thinking: '#6c848c',
    tool: '#2aa198',
    success: '#859900',
    warning: '#b58900',
    error: '#dc322f',
    diffAddBg: 'rgba(133, 153, 0, 0.18)',
    diffAddFg: '#a8bd1c',
    diffDelBg: 'rgba(220, 50, 47, 0.18)',
    diffDelFg: '#f06865',
    statusBg: '#073642',
    isDark: true,
  },
  'colorblind-friendly dark': {
    id: 'colorblind-friendly dark',
    bg: '#11141a',
    surface: '#1b2029',
    border: '#2c3442',
    fg: '#eef2f6',
    muted: '#94a3b8',
    accent: '#56b4e9',
    accentText: '#0b1017',
    thinking: '#9aa7b8',
    tool: '#56b4e9',
    success: '#009e73',
    warning: '#e69f00',
    error: '#d55e00',
    diffAddBg: 'rgba(86, 180, 233, 0.18)',
    diffAddFg: '#7cc7f0',
    diffDelBg: 'rgba(213, 94, 0, 0.22)',
    diffDelFg: '#f59e56',
    statusBg: '#171c24',
    isDark: true,
  },
  'tokyo night': {
    id: 'tokyo night',
    bg: '#1a1b26',
    surface: '#24283b',
    border: '#343b58',
    fg: '#c0caf5',
    muted: '#737aa2',
    accent: '#7aa2f7',
    accentText: '#1a1b26',
    thinking: '#9aa5ce',
    tool: '#bb9af7',
    success: '#9ece6a',
    warning: '#e0af68',
    error: '#f7768e',
    diffAddBg: 'rgba(158, 206, 106, 0.15)',
    diffAddFg: '#9ece6a',
    diffDelBg: 'rgba(247, 118, 142, 0.16)',
    diffDelFg: '#f7768e',
    statusBg: '#16161e',
    isDark: true,
  },
}

const TERMINAL_LIGHT: AntigravityTerminalPalette = {
  ...LIGHT_PALETTE,
  id: 'terminal',
  bg: '#fafafa',
  surface: '#f0f0f2',
  statusBg: '#ededf0',
}

const TERMINAL_DARK: AntigravityTerminalPalette = {
  ...DARK_PALETTE,
  id: 'terminal',
  bg: '#141417',
  surface: '#1c1c21',
  statusBg: '#1a1a1f',
}

export interface ResolvePaletteOptions {
  isDarkHost: boolean
  lightColorScheme?: string | null
  darkColorScheme?: string | null
}

/**
 * Resolves any Antigravity CLI `colorScheme` value (including `terminal` and
 * `adaptive`) to a concrete terminal palette for preview and swatch rendering.
 */
export function resolveAntigravityPalette(
  scheme: string | null | undefined,
  options: ResolvePaletteOptions
): AntigravityTerminalPalette {
  const key = (scheme ?? 'terminal').trim().toLowerCase()

  if (key === 'adaptive') {
    const target = options.isDarkHost
      ? (options.darkColorScheme ?? 'dark')
      : (options.lightColorScheme ?? 'light')
    return resolveAntigravityPalette(target, {
      ...options,
      // Prevent accidental recursion if adaptive somehow points to itself
      lightColorScheme: 'light',
      darkColorScheme: 'dark',
    })
  }

  if (key === 'terminal') {
    return options.isDarkHost ? TERMINAL_DARK : TERMINAL_LIGHT
  }

  return PALETTES[key] ?? (options.isDarkHost ? TERMINAL_DARK : TERMINAL_LIGHT)
}

/**
 * Compact 3-color preview swatch (background, accent, success) for scheme pickers.
 */
export function getColorSchemeSwatchColors(
  scheme: string,
  isDarkHost: boolean
): [string, string, string] {
  if (scheme === 'adaptive') {
    return ['#fdf6e3', '#7aa2f7', '#1a1b26']
  }
  const palette = resolveAntigravityPalette(scheme, { isDarkHost })
  return [palette.bg, palette.accent, palette.success]
}
