export interface AntigravityTerminalPalette {
  id: string
  bg: string
  surface: string
  border: string
  divider: string
  fg: string
  muted: string
  accent: string
  accentText: string
  mode: string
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
  divider: '#d4d4d8',
  fg: '#18181b',
  muted: '#71717a',
  accent: '#2563eb',
  accentText: '#ffffff',
  mode: '#ea580c',
  thinking: '#6b7280',
  tool: '#0284c7',
  success: '#16a34a',
  warning: '#d97706',
  error: '#dc2626',
  diffAddBg: '#ecfdf5',
  diffAddFg: '#047857',
  diffDelBg: '#fef2f2',
  diffDelFg: '#b91c1c',
  statusBg: '#ffffff',
  isDark: false,
}

const DARK_PALETTE: AntigravityTerminalPalette = {
  id: 'dark',
  bg: '#09090b',
  surface: '#141418',
  border: '#27272a',
  divider: '#3f3f46',
  fg: '#e4e4e7',
  muted: '#a1a1aa',
  accent: '#60a5fa',
  accentText: '#09090b',
  mode: '#fb923c',
  thinking: '#9ca3af',
  tool: '#38bdf8',
  success: '#4ade80',
  warning: '#fbbf24',
  error: '#f87171',
  diffAddBg: 'rgba(74, 222, 128, 0.14)',
  diffAddFg: '#86efac',
  diffDelBg: 'rgba(248, 113, 113, 0.14)',
  diffDelFg: '#fca5a5',
  statusBg: '#09090b',
  isDark: true,
}

const PALETTES: Record<string, AntigravityTerminalPalette> = {
  light: LIGHT_PALETTE,
  'solarized light': {
    id: 'solarized light',
    bg: '#fdf6e3',
    surface: '#eee8d5',
    border: '#d9d2be',
    divider: '#c9c1ab',
    fg: '#586e75',
    muted: '#839496',
    accent: '#268bd2',
    accentText: '#fdf6e3',
    mode: '#cb4b16',
    thinking: '#839496',
    tool: '#2aa198',
    success: '#859900',
    warning: '#b58900',
    error: '#dc322f',
    diffAddBg: '#ecf0d3',
    diffAddFg: '#6c7c00',
    diffDelBg: '#f9e3dc',
    diffDelFg: '#cb4b16',
    statusBg: '#fdf6e3',
    isDark: false,
  },
  'colorblind-friendly light': {
    id: 'colorblind-friendly light',
    bg: '#ffffff',
    surface: '#f3f6fa',
    border: '#d8e0ea',
    divider: '#c6d1df',
    fg: '#161b22',
    muted: '#57606a',
    accent: '#0072b2',
    accentText: '#ffffff',
    mode: '#d55e00',
    thinking: '#5a6577',
    tool: '#0072b2',
    success: '#009e73',
    warning: '#e69f00',
    error: '#d55e00',
    diffAddBg: '#e6f4fb',
    diffAddFg: '#005a8d',
    diffDelBg: '#fdf0e6',
    diffDelFg: '#b34d00',
    statusBg: '#ffffff',
    isDark: false,
  },
  dark: DARK_PALETTE,
  'solarized dark': {
    id: 'solarized dark',
    bg: '#002b36',
    surface: '#073642',
    border: '#134957',
    divider: '#1d5a6a',
    fg: '#93a1a1',
    muted: '#657b83',
    accent: '#268bd2',
    accentText: '#fdf6e3',
    mode: '#cb4b16',
    thinking: '#6c848c',
    tool: '#2aa198',
    success: '#859900',
    warning: '#b58900',
    error: '#dc322f',
    diffAddBg: 'rgba(133, 153, 0, 0.18)',
    diffAddFg: '#a8bd1c',
    diffDelBg: 'rgba(220, 50, 47, 0.18)',
    diffDelFg: '#f06865',
    statusBg: '#002b36',
    isDark: true,
  },
  'colorblind-friendly dark': {
    id: 'colorblind-friendly dark',
    bg: '#0b0d12',
    surface: '#151922',
    border: '#272f3d',
    divider: '#333e50',
    fg: '#eef2f6',
    muted: '#94a3b8',
    accent: '#56b4e9',
    accentText: '#0b1017',
    mode: '#e69f00',
    thinking: '#9aa7b8',
    tool: '#56b4e9',
    success: '#009e73',
    warning: '#e69f00',
    error: '#d55e00',
    diffAddBg: 'rgba(86, 180, 233, 0.18)',
    diffAddFg: '#7cc7f0',
    diffDelBg: 'rgba(213, 94, 0, 0.22)',
    diffDelFg: '#f59e56',
    statusBg: '#0b0d12',
    isDark: true,
  },
  // Calibrated to real `agy` Tokyo Night TUI rendering over a dark terminal canvas:
  // rule #373f60, muted #717ba7, ctx blue #6399fe, mode orange #ff8d4c, quota green #86c950.
  'tokyo night': {
    id: 'tokyo night',
    bg: '#08090d',
    surface: '#12141e',
    border: '#272d46',
    divider: '#373f60',
    fg: '#c0caf5',
    muted: '#717ba7',
    accent: '#6399fe',
    accentText: '#08090d',
    mode: '#ff8d4c',
    thinking: '#717ba7',
    tool: '#bb9af7',
    success: '#86c950',
    warning: '#e0af68',
    error: '#f7768e',
    diffAddBg: 'rgba(134, 201, 80, 0.14)',
    diffAddFg: '#86c950',
    diffDelBg: 'rgba(247, 118, 142, 0.16)',
    diffDelFg: '#f7768e',
    statusBg: '#08090d',
    isDark: true,
  },
}

const TERMINAL_LIGHT: AntigravityTerminalPalette = {
  ...LIGHT_PALETTE,
  id: 'terminal',
  bg: '#ffffff',
  surface: '#f4f4f5',
  statusBg: '#ffffff',
}

const TERMINAL_DARK: AntigravityTerminalPalette = {
  ...DARK_PALETTE,
  id: 'terminal',
  bg: '#0a0a0c',
  surface: '#141417',
  statusBg: '#0a0a0c',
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
    return ['#fdf6e3', '#6399fe', '#08090d']
  }
  const palette = resolveAntigravityPalette(scheme, { isDarkHost })
  return [palette.bg, palette.accent, palette.success]
}
