import { beforeEach, describe, expect, it, vi } from 'vitest'
import userEvent from '@testing-library/user-event'

const { commandMocks } = vi.hoisted(() => ({
  commandMocks: {
    detectChannelType: vi.fn().mockResolvedValue({
      status: 'ok',
      data: 'general',
    }),
  },
}))

vi.mock('@/lib/bindings', () => ({
  commands: commandMocks,
}))

import { render, screen } from '@/test/test-utils'
import { ChannelDialog } from './ChannelDialog'

describe('ChannelDialog', () => {
  beforeEach(() => {
    commandMocks.detectChannelType.mockReset()
    commandMocks.detectChannelType.mockResolvedValue({
      status: 'ok',
      data: 'general',
    })
  })

  it('offers LM Studio and saves it as an API-key channel', async () => {
    const user = userEvent.setup()
    const onSave = vi.fn()

    render(
      <ChannelDialog open onOpenChange={() => undefined} onSave={onSave} />
    )

    const typeSelect = screen.getAllByRole('combobox').at(0)
    if (!typeSelect) throw new Error('Expected channel type select')
    await user.click(typeSelect)
    await user.click(await screen.findByRole('option', { name: 'LM Studio' }))

    await user.type(screen.getByLabelText(/^name$/i), 'Local LM Studio')
    await user.type(screen.getByLabelText(/api key/i), 'lm-studio')
    await user.click(screen.getByRole('button', { name: 'Add' }))

    expect(onSave).toHaveBeenCalledTimes(1)
    const [channel, username, apiKey] = onSave.mock.calls[0] ?? []
    expect(channel).toMatchObject({
      name: 'Local LM Studio',
      baseUrl: 'http://localhost:1234',
      type: 'lm-studio',
    })
    expect(username).toBe('')
    expect(apiKey).toBe('lm-studio')
  })

  it('applies lm-studio returned by auto-detection', async () => {
    commandMocks.detectChannelType.mockResolvedValueOnce({
      status: 'ok',
      data: 'lm-studio',
    })
    const user = userEvent.setup()

    render(
      <ChannelDialog open onOpenChange={() => undefined} onSave={vi.fn()} />
    )

    const urlInput = screen.getByLabelText(/api url/i)
    await user.type(urlInput, 'http://localhost:1235/v1')
    await user.click(screen.getByRole('button', { name: /auto detect type/i }))

    expect(await screen.findByText(/Detected as LM Studio/i)).toBeTruthy()
    expect(commandMocks.detectChannelType).toHaveBeenCalledWith(
      'http://localhost:1235/v1',
      null
    )
  })

  it('orders channel type options consistently', async () => {
    const user = userEvent.setup()

    render(
      <ChannelDialog open onOpenChange={() => undefined} onSave={vi.fn()} />
    )

    const typeSelect = screen.getAllByRole('combobox').at(0)
    if (!typeSelect) throw new Error('Expected channel type select')
    await user.click(typeSelect)

    const options = await screen.findAllByRole('option')
    expect(options.map(option => option.textContent)).toEqual([
      'New API',
      'Sub2API',
      'CLI Proxy API',
      'Ollama',
      'LM Studio',
      'DeepSeek',
      'General',
    ])

    await user.keyboard('{Escape}')
  })

  it('passes entered API key to auto-detection', async () => {
    commandMocks.detectChannelType.mockResolvedValue({
      status: 'ok',
      data: 'deep-seek',
    })
    const user = userEvent.setup()

    render(
      <ChannelDialog open onOpenChange={() => undefined} onSave={vi.fn()} />
    )

    const typeSelect = screen.getAllByRole('combobox').at(0)
    if (!typeSelect) throw new Error('Expected type select')
    await user.click(typeSelect)
    await user.click(await screen.findByRole('option', { name: 'DeepSeek' }))

    // DeepSeek selection pre-fills its default base URL.
    const urlInput = screen.getByLabelText(/api url/i)
    expect(urlInput).toHaveValue('https://api.deepseek.com')
    await user.type(screen.getByLabelText('API Key'), 'sk-ds-key')
    commandMocks.detectChannelType.mockClear()

    await user.click(screen.getByRole('button', { name: /auto detect type/i }))

    expect(await screen.findByText(/Detected as DeepSeek/i)).toBeTruthy()
    expect(commandMocks.detectChannelType).toHaveBeenCalledTimes(1)
    expect(commandMocks.detectChannelType).toHaveBeenCalledWith(
      'https://api.deepseek.com',
      'sk-ds-key'
    )
  })

  it('trims whitespace from name, baseUrl and apiKey on save', async () => {
    const user = userEvent.setup()
    const onSave = vi.fn()

    render(
      <ChannelDialog open onOpenChange={() => undefined} onSave={onSave} />
    )

    await user.type(screen.getByLabelText(/^name$/i), '  My Channel  ')
    await user.type(
      screen.getByLabelText(/api url/i),
      '  https://api.example.com  '
    )
    await user.type(screen.getByLabelText(/api key/i), '  sk-abc123  ')

    await user.click(screen.getByRole('button', { name: 'Add' }))

    expect(onSave).toHaveBeenCalledTimes(1)
    const [channel, username, apiKey] = onSave.mock.calls[0] ?? []
    expect(channel).toMatchObject({
      name: 'My Channel',
      baseUrl: 'https://api.example.com',
      type: 'general',
    })
    expect(username).toBe('')
    expect(apiKey).toBe('sk-abc123')
  })
})
