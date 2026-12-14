import { describe, expect, it } from 'vitest'
import userEvent from '@testing-library/user-event'
import { render, screen } from '@/test/test-utils'
import type { AntigravityCliSettings } from '@/lib/bindings'
import { AntigravityDisplayPreview } from './AntigravityDisplayPreview'

const baseDraft: AntigravityCliSettings = {
  model: 'Gemini 4 Neon (High)',
  colorScheme: 'tokyo night',
  verbosity: 'medium',
  runningLightSpeed: 'medium',
  queuedMessages: 'queue',
  editorMode: 'default',
  altScreenMode: 'default',
  usageIndicators: ['context', 'quota'],
  showThinking: false,
  notifications: false,
  useG1Credits: false,
  copyOnSelect: true,
  showTips: true,
  showFeedbackSurvey: false,
  enableTerminalSandbox: false,
  allowNonWorkspaceAccess: false,
  hideActiveItems: false,
  vimInsertFirst: false,
}

describe('AntigravityDisplayPreview', () => {
  it('reflects colorScheme, thinking, high verbosity diff, vim mode, usage indicators, and tips', () => {
    const { rerender } = render(
      <AntigravityDisplayPreview draft={baseDraft} appIsDark={false} />
    )

    expect(screen.getByTestId('antigravity-display-preview')).toHaveAttribute(
      'data-scheme',
      'tokyo night'
    )
    expect(
      screen.queryByTestId('preview-thinking-block')
    ).not.toBeInTheDocument()
    expect(screen.queryByTestId('preview-diff-block')).not.toBeInTheDocument()
    expect(screen.queryByTestId('preview-vim-badge')).not.toBeInTheDocument()
    expect(screen.getByTestId('preview-tip-line')).toBeInTheDocument()
    expect(screen.getByTestId('preview-prompt-divider')).toHaveTextContent(
      'ctx 24%'
    )
    expect(screen.getByTestId('preview-status-bar')).toHaveTextContent('auto')
    expect(screen.getByTestId('preview-status-bar')).toHaveTextContent('81%')
    expect(screen.getByTestId('preview-status-bar')).not.toHaveTextContent('5d')

    rerender(
      <AntigravityDisplayPreview
        draft={{
          ...baseDraft,
          colorScheme: 'solarized light',
          showThinking: true,
          verbosity: 'high',
          editorMode: 'vim',
          showTips: false,
          showFeedbackSurvey: true,
          usageIndicators: ['context', 'quota', 'reset'],
          useG1Credits: true,
        }}
        appIsDark={false}
      />
    )

    expect(screen.getByTestId('antigravity-display-preview')).toHaveAttribute(
      'data-scheme',
      'solarized light'
    )
    expect(screen.getByTestId('preview-thinking-block')).toBeInTheDocument()
    expect(screen.getByTestId('preview-diff-block')).toBeInTheDocument()
    expect(screen.getByTestId('preview-vim-badge')).toHaveTextContent('NORMAL')
    expect(screen.queryByTestId('preview-tip-line')).not.toBeInTheDocument()
    expect(screen.getByTestId('preview-feedback-survey')).toBeInTheDocument()
    expect(screen.getByTestId('preview-status-bar')).toHaveTextContent(
      '81%(5d)'
    )
    expect(screen.getByTestId('preview-status-bar')).toHaveTextContent('G1')

    rerender(
      <AntigravityDisplayPreview
        draft={{
          ...baseDraft,
          usageIndicators: ['context', 'reset'],
        }}
        appIsDark={false}
      />
    )
    expect(screen.getByTestId('preview-prompt-divider')).toHaveTextContent(
      'ctx 24%'
    )
    expect(screen.getByTestId('preview-status-bar')).toHaveTextContent(
      'resets 5d'
    )
    expect(screen.getByTestId('preview-status-bar')).not.toHaveTextContent(
      '81%'
    )
  })

  it('allows toggling Light/Dark simulation when adaptive scheme is selected', async () => {
    const user = userEvent.setup({ delay: null })
    render(
      <AntigravityDisplayPreview
        draft={{
          ...baseDraft,
          colorScheme: 'adaptive',
          lightColorScheme: 'solarized light',
          darkColorScheme: 'tokyo night',
        }}
        appIsDark={false}
      />
    )

    expect(screen.getByTestId('antigravity-display-preview')).toHaveAttribute(
      'data-scheme',
      'solarized light'
    )

    await user.click(screen.getByRole('button', { name: /Dark|深色/ }))
    expect(screen.getByTestId('antigravity-display-preview')).toHaveAttribute(
      'data-scheme',
      'tokyo night'
    )
  })
})
