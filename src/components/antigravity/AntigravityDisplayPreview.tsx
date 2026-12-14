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

interface AntigravityDisplayPreviewProps {
  draft: AntigravityCliSettings
  appIsDark: boolean
}

export function AntigravityDisplayPreview({
  draft,
  appIsDark,
}: AntigravityDisplayPreviewProps) {
  const { t } = useTranslation()
  const [adaptiveOverride, setAdaptiveOverride] = useState<
    'light' | 'dark' | null
  >(null)

  const colorScheme = draft.colorScheme ?? 'terminal'
  const isAdaptive = colorScheme === 'adaptive'
  const simulatedDark = isAdaptive
    ? adaptiveOverride !== null
      ? adaptiveOverride === 'dark'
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

  const isInlineScrollback = altScreenMode === 'no-alt-screen'
  const runningDuration =
    runningSpeed === 'fast' ? '0.7s' : runningSpeed === 'slow' ? '2.8s' : '1.5s'

  const modelLabel = draft.model?.trim() || 'Gemini 4 Neon'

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

        {isAdaptive && (
          <div
            className="inline-flex items-center rounded-md border bg-muted/40 p-0.5 text-[11px]"
            role="group"
            aria-label={t('antigravity.preview.adaptiveToggle')}
          >
            <button
              type="button"
              onClick={() => setAdaptiveOverride('light')}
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
              onClick={() => setAdaptiveOverride('dark')}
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
        {/* Terminal Chrome Header */}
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
            <span className="truncate opacity-80">· {modelLabel}</span>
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
              {isInlineScrollback
                ? t('antigravity.preview.inlineScrollback')
                : t('antigravity.preview.altScreen')}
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
            'p-3 space-y-2.5',
            isInlineScrollback && 'border-l-2 border-dashed'
          )}
          style={
            isInlineScrollback ? { borderLeftColor: palette.border } : undefined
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
            className="flex items-center justify-between gap-2 pt-1 text-[10px]"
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

          {/* Input Prompt Box */}
          <div
            className="flex items-center gap-2 rounded px-2.5 py-1.5 border"
            style={{
              backgroundColor: palette.surface,
              borderColor: palette.border,
            }}
          >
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
              style={{ backgroundColor: palette.accent, opacity: 0.8 }}
            />
          </div>
        </div>

        {/* Status Bar + Usage Indicators */}
        <div
          data-testid="preview-status-bar"
          className="flex items-center justify-between gap-2 px-3 py-1.5 border-t text-[10px]"
          style={{
            backgroundColor: palette.statusBg,
            borderColor: palette.border,
            color: palette.muted,
          }}
        >
          <div className="flex items-center gap-2.5 flex-wrap">
            {indicators.includes('context') && (
              <span>
                ctx{' '}
                <strong style={{ color: palette.fg }} className="font-medium">
                  38%
                </strong>
              </span>
            )}
            {indicators.includes('quota') && (
              <span>
                quota{' '}
                <strong
                  style={{ color: palette.success }}
                  className="font-medium"
                >
                  82%
                </strong>
              </span>
            )}
            {indicators.includes('reset') && (
              <span>
                reset{' '}
                <strong style={{ color: palette.fg }} className="font-medium">
                  2h14m
                </strong>
              </span>
            )}
            {indicators.length === 0 && (
              <span className="italic opacity-75">
                {t('antigravity.preview.noIndicators')}
              </span>
            )}
          </div>

          {draft.useG1Credits && (
            <span
              className="px-1.5 py-0.5 rounded text-[9px] font-semibold shrink-0"
              style={{
                backgroundColor: palette.bg,
                border: `1px solid ${palette.border}`,
                color: palette.warning,
              }}
            >
              G1
            </span>
          )}
        </div>

        {/* Tip Footer */}
        {draft.showTips && (
          <div
            data-testid="preview-tip-line"
            className="px-3 py-1 border-t text-[10px] truncate"
            style={{
              backgroundColor: palette.bg,
              borderColor: palette.border,
              color: palette.muted,
            }}
          >
            {t('antigravity.preview.sampleTip')}
          </div>
        )}
      </div>
    </div>
  )
}
