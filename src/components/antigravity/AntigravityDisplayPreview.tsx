import { useState } from 'react'
import { useTranslation } from 'react-i18next'
import { Bell, Eye, Moon, Sparkles, Sun, Terminal } from 'lucide-react'
import type { AntigravityCliSettings } from '@/lib/bindings'
import {
  getColorSchemeSwatchColors,
  resolveAntigravityPalette,
} from '@/lib/antigravity-themes'
import { cn } from '@/lib/utils'

interface ColorSchemeSwatchProps {
  scheme: string
  isDarkHost: boolean
}

export function ColorSchemeSwatch({
  scheme,
  isDarkHost,
}: ColorSchemeSwatchProps) {
  const [bg, accent, success] = getColorSchemeSwatchColors(scheme, isDarkHost)
  return (
    <span
      className="inline-flex items-center shrink-0 rounded-full border border-border/70 overflow-hidden h-3.5 w-6"
      aria-hidden="true"
    >
      <span className="h-full flex-1" style={{ backgroundColor: bg }} />
      <span className="h-full flex-1" style={{ backgroundColor: accent }} />
      <span className="h-full flex-1" style={{ backgroundColor: success }} />
    </span>
  )
}

function parseModelAndEffort(rawModel: string | null | undefined): {
  name: string
  effort: string | null
} {
  const trimmed = rawModel?.trim() || 'Gemini 4 Neon (High)'
  const match = trimmed.match(/^(.*?)\s*\(([^)]+)\)\s*$/)
  if (match && match[1] && match[2]) {
    return {
      name: match[1].trim(),
      effort: match[2].trim().toLowerCase(),
    }
  }
  return { name: trimmed, effort: null }
}

function resolveAgentModeLabel(agentMode: string | null | undefined): string {
  if (agentMode === undefined || agentMode === null) return 'auto'
  if (agentMode === '') return 'default'
  return agentMode
}

interface AntigravityDisplayPreviewProps {
  draft: AntigravityCliSettings
  appIsDark: boolean
}

export function AntigravityDisplayPreview({
  draft,
  appIsDark,
}: AntigravityDisplayPreviewProps) {
  const { t } = useTranslation()
  const [appearanceOverride, setAppearanceOverride] = useState<
    'light' | 'dark' | null
  >(null)

  const colorScheme = draft.colorScheme ?? 'terminal'
  const supportsAppearanceToggle =
    colorScheme === 'adaptive' || colorScheme === 'terminal'
  const simulatedDark = supportsAppearanceToggle
    ? appearanceOverride !== null
      ? appearanceOverride === 'dark'
      : appIsDark
    : appIsDark

  const palette = resolveAntigravityPalette(colorScheme, {
    isDarkHost: simulatedDark,
    lightColorScheme: draft.lightColorScheme,
    darkColorScheme: draft.darkColorScheme,
  })

  const verbosity = draft.verbosity ?? 'medium'
  const runningSpeed = draft.runningLightSpeed ?? 'medium'
  const queuedMode = draft.queuedMessages ?? 'queue'
  const editorMode = draft.editorMode ?? 'default'
  const altScreenMode = draft.altScreenMode ?? 'default'
  const indicators = draft.usageIndicators ?? []

  const isInlineOnly = altScreenMode === 'never'
  const altScreenBadgeLabel =
    altScreenMode === 'always'
      ? t('antigravity.preview.altScreen')
      : altScreenMode === 'never'
        ? t('antigravity.preview.inlineScrollback')
        : t('antigravity.preview.altScreenDefault')

  const runningDuration =
    runningSpeed === 'fast' ? '0.7s' : runningSpeed === 'slow' ? '2.8s' : '1.5s'

  const { name: modelName, effort: modelEffort } = parseModelAndEffort(
    draft.model
  )
  const agentModeLabel = resolveAgentModeLabel(draft.agentMode)
  const showContext = indicators.includes('context')
  const showQuota = indicators.includes('quota')
  const showReset = indicators.includes('reset')

  return (
    <div className="space-y-2">
      {/* Preview Toolbar */}
      <div className="flex items-center justify-between gap-2">
        <div className="flex items-center gap-1.5 text-xs font-medium text-muted-foreground min-w-0">
          <Eye className="h-3.5 w-3.5 shrink-0" />
          <span>{t('antigravity.preview.title')}</span>
          <span className="font-mono text-[10px] px-1.5 py-0.5 rounded bg-muted text-foreground/80 truncate">
            {palette.id}
          </span>
        </div>

        {supportsAppearanceToggle && (
          <div
            className="inline-flex items-center rounded-md border bg-muted/40 p-0.5 text-[11px]"
            role="group"
            aria-label={t('antigravity.preview.adaptiveToggle')}
          >
            <button
              type="button"
              onClick={() => setAppearanceOverride('light')}
              className={cn(
                'inline-flex items-center gap-1 rounded px-1.5 py-0.5 transition-colors',
                !simulatedDark
                  ? 'bg-background text-foreground shadow-xs'
                  : 'text-muted-foreground hover:text-foreground'
              )}
            >
              <Sun className="h-3 w-3" />
              <span>{t('antigravity.preview.lightMode')}</span>
            </button>
            <button
              type="button"
              onClick={() => setAppearanceOverride('dark')}
              className={cn(
                'inline-flex items-center gap-1 rounded px-1.5 py-0.5 transition-colors',
                simulatedDark
                  ? 'bg-background text-foreground shadow-xs'
                  : 'text-muted-foreground hover:text-foreground'
              )}
            >
              <Moon className="h-3 w-3" />
              <span>{t('antigravity.preview.darkMode')}</span>
            </button>
          </div>
        )}
      </div>

      {/* Simulated Terminal Window */}
      <div
        data-testid="antigravity-display-preview"
        data-scheme={palette.id}
        className="rounded-lg border overflow-hidden font-mono text-[11px] leading-relaxed shadow-xs transition-colors duration-200 select-none"
        style={{
          backgroundColor: palette.bg,
          color: palette.fg,
          borderColor: palette.border,
        }}
      >
        {/* Minimal Terminal Chrome Header */}
        <div
          className="flex items-center justify-between gap-2 px-3 py-1.5 border-b text-[10px]"
          style={{
            backgroundColor: palette.surface,
            borderColor: palette.border,
            color: palette.muted,
          }}
        >
          <div className="flex items-center gap-1.5 min-w-0">
            <span className="inline-flex items-center gap-1 shrink-0">
              <span
                className="h-2 w-2 rounded-full"
                style={{ backgroundColor: palette.error, opacity: 0.75 }}
              />
              <span
                className="h-2 w-2 rounded-full"
                style={{ backgroundColor: palette.warning, opacity: 0.75 }}
              />
              <span
                className="h-2 w-2 rounded-full"
                style={{ backgroundColor: palette.success, opacity: 0.75 }}
              />
            </span>
            <Terminal
              className="h-3 w-3 shrink-0 ml-1"
              style={{ color: palette.accent }}
            />
            <span
              className="font-semibold truncate"
              style={{ color: palette.fg }}
            >
              agy
            </span>
          </div>

          <div className="flex items-center gap-1.5 shrink-0">
            <span
              className="px-1.5 py-0.5 rounded text-[9px]"
              style={{
                backgroundColor: palette.bg,
                border: `1px solid ${palette.border}`,
                color: palette.muted,
              }}
            >
              {altScreenBadgeLabel}
            </span>
            {draft.notifications && (
              <Bell
                className="h-3 w-3"
                style={{ color: palette.warning }}
                aria-label={t('antigravity.cli.notifications')}
              />
            )}
          </div>
        </div>

        {/* Terminal Transcript Body */}
        <div
          className={cn(
            'px-3 pt-3 pb-2 space-y-2.5',
            isInlineOnly && 'border-l-2 border-dashed'
          )}
          style={
            isInlineOnly ? { borderLeftColor: palette.divider } : undefined
          }
        >
          {/* User Prompt */}
          <div className="flex items-start gap-1.5">
            <span className="font-bold" style={{ color: palette.accent }}>
              ›
            </span>
            <span>{t('antigravity.preview.samplePrompt')}</span>
          </div>

          {/* Thinking Block */}
          {draft.showThinking && (
            <div
              data-testid="preview-thinking-block"
              className="rounded px-2.5 py-1.5 border-l-2 space-y-0.5 italic"
              style={{
                backgroundColor: palette.surface,
                borderLeftColor: palette.thinking,
                color: palette.thinking,
              }}
            >
              <div className="flex items-center gap-1 not-italic font-medium text-[10px]">
                <Sparkles className="h-3 w-3" />
                <span>{t('antigravity.preview.thinkingLabel')}</span>
              </div>
              <p className="text-[10px] leading-snug">
                {t('antigravity.preview.sampleThinking')}
              </p>
            </div>
          )}

          {/* Tool Execution + Verbosity Output */}
          <div className="space-y-1">
            {verbosity === 'low' ? (
              <div
                className="flex items-center gap-1.5 text-[10px]"
                style={{ color: palette.success }}
              >
                <span>✓</span>
                <span>src/auth.ts (+2 -1)</span>
              </div>
            ) : (
              <>
                <div className="flex items-center justify-between gap-2 text-[10px]">
                  <span className="truncate" style={{ color: palette.tool }}>
                    ● edit_file(src/auth.ts)
                  </span>
                  <span style={{ color: palette.success }}>+2 -1</span>
                </div>
                {verbosity === 'high' && (
                  <div
                    data-testid="preview-diff-block"
                    className="rounded border overflow-hidden text-[10px]"
                    style={{ borderColor: palette.border }}
                  >
                    <div
                      className="px-2 py-0.5 truncate"
                      style={{
                        backgroundColor: palette.diffDelBg,
                        color: palette.diffDelFg,
                      }}
                    >
                      - const token = await refreshToken()
                    </div>
                    <div
                      className="px-2 py-0.5 truncate"
                      style={{
                        backgroundColor: palette.diffAddBg,
                        color: palette.diffAddFg,
                      }}
                    >
                      + const token = await (inFlight ??= refreshToken())
                    </div>
                  </div>
                )}
              </>
            )}

            {/* Assistant Reply */}
            <p className="pt-0.5">{t('antigravity.preview.sampleReply')}</p>
          </div>

          {/* Feedback Survey */}
          {draft.showFeedbackSurvey && (
            <div
              data-testid="preview-feedback-survey"
              className="flex items-center justify-between gap-2 rounded px-2 py-1 text-[10px] border"
              style={{
                backgroundColor: palette.surface,
                borderColor: palette.border,
                color: palette.muted,
              }}
            >
              <span>{t('antigravity.preview.surveyPrompt')}</span>
              <span
                className="font-semibold tracking-wider"
                style={{ color: palette.accent }}
              >
                [1] [2] [3]
              </span>
            </div>
          )}

          {/* Running Light & Queued Messages Row */}
          <div
            className="flex items-center justify-between gap-2 pt-0.5 text-[10px]"
            style={{ color: palette.muted }}
          >
            <span className="inline-flex items-center gap-1.5 min-w-0">
              <span
                className={cn(
                  'h-2 w-2 rounded-full shrink-0',
                  runningSpeed !== 'off' && 'animate-pulse'
                )}
                style={{
                  backgroundColor:
                    runningSpeed === 'off' ? palette.muted : palette.accent,
                  animationDuration:
                    runningSpeed === 'off' ? undefined : runningDuration,
                }}
              />
              <span className="truncate">
                {runningSpeed === 'off'
                  ? t('antigravity.preview.runningOff')
                  : t('antigravity.preview.runningActive', {
                      speed: runningSpeed,
                    })}
              </span>
            </span>

            <span
              className="px-1.5 py-0.5 rounded text-[9px] shrink-0"
              style={{
                backgroundColor: palette.surface,
                border: `1px solid ${palette.border}`,
                color:
                  queuedMode === 'send-immediately'
                    ? palette.warning
                    : palette.muted,
              }}
            >
              {queuedMode === 'send-immediately'
                ? t('antigravity.preview.queuedImmediate')
                : t('antigravity.preview.queuedWaiting')}
            </span>
          </div>
        </div>

        {/* Authentic agy Prompt Area + Horizontal Dividers + Status Line */}
        <div className="px-3 pb-2.5 space-y-1">
          {/* Top Prompt Rule */}
          <div
            className="h-px w-full"
            style={{ backgroundColor: palette.divider }}
          />

          {/* Input Prompt Line */}
          <div className="flex items-center gap-2 py-1">
            {editorMode === 'vim' && (
              <span
                data-testid="preview-vim-badge"
                className="px-1.5 py-0.5 rounded text-[9px] font-bold shrink-0"
                style={{
                  backgroundColor: palette.accent,
                  color: palette.accentText,
                }}
              >
                NORMAL
              </span>
            )}
            <span className="font-bold" style={{ color: palette.accent }}>
              ❯
            </span>
            <span className="truncate flex-1" style={{ color: palette.muted }}>
              {t('antigravity.preview.inputPlaceholder')}
            </span>
            <span
              className="inline-block h-3.5 w-1.5 rounded-[1px]"
              style={{ backgroundColor: palette.accent, opacity: 0.85 }}
            />
          </div>

          {/* Bottom Prompt Divider with inline `ctx 24%` (matches real agy) */}
          <div
            data-testid="preview-prompt-divider"
            className="flex items-center gap-1.5 text-[10px] leading-none"
          >
            <div
              className="h-px flex-1"
              style={{ backgroundColor: palette.divider }}
            />
            {showContext && (
              <>
                <span className="shrink-0">
                  <span style={{ color: palette.muted }}>ctx </span>
                  <span style={{ color: palette.accent }}>24%</span>
                </span>
                <div
                  className="h-px w-3 shrink-0"
                  style={{ backgroundColor: palette.divider }}
                />
              </>
            )}
          </div>

          {/* Right-Aligned Status Line (matches real agy: `auto · Gemini 4 Neon · high · █ 81%(5d)`) */}
          <div
            data-testid="preview-status-bar"
            className="flex items-center justify-end gap-1.5 flex-wrap text-[10px] pt-0.5"
            style={{ color: palette.muted }}
          >
            <span style={{ color: palette.mode }}>{agentModeLabel}</span>
            <span>·</span>
            <span className="truncate max-w-[140px]">{modelName}</span>
            {modelEffort && (
              <>
                <span>·</span>
                <span>{modelEffort}</span>
              </>
            )}
            {showQuota && (
              <>
                <span>·</span>
                <span
                  className="inline-flex items-center gap-1 shrink-0"
                  style={{ color: palette.success }}
                >
                  <span
                    className="inline-block h-2.5 w-1.5 rounded-[1px]"
                    style={{ backgroundColor: palette.success }}
                    aria-hidden="true"
                  />
                  <span>{showReset ? '81%(5d)' : '81%'}</span>
                </span>
              </>
            )}
            {!showQuota && showReset && (
              <>
                <span>·</span>
                <span style={{ color: palette.success }}>resets 5d</span>
              </>
            )}
            {draft.useG1Credits && (
              <>
                <span>·</span>
                <span
                  className="font-semibold"
                  style={{ color: palette.warning }}
                >
                  G1
                </span>
              </>
            )}
          </div>

          {/* Tip Footer */}
          {draft.showTips && (
            <div
              data-testid="preview-tip-line"
              className="pt-1 text-[10px] truncate"
              style={{ color: palette.muted }}
            >
              {t('antigravity.preview.sampleTip')}
            </div>
          )}
        </div>
      </div>
    </div>
  )
}
