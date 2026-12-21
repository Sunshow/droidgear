import { describe, expect, it } from 'vitest'
import {
  CODING_AGENTS,
  normalizeFavoriteAgentIds,
  partitionCodingAgents,
} from './coding-agents'

describe('coding-agents', () => {
  it('returns all agents in canonical order when no favorites are set', () => {
    const { favorites, others } = partitionCodingAgents([])
    expect(favorites).toEqual([])
    expect(others.map(agent => agent.id)).toEqual(
      CODING_AGENTS.map(agent => agent.id)
    )
  })

  it('pins favorites in FIFO addition order and keeps others in canonical order', () => {
    const { favorites, others } = partitionCodingAgents([
      'antigravity',
      'claude',
      'minimax',
    ])

    expect(favorites.map(agent => agent.id)).toEqual([
      'antigravity',
      'claude',
      'minimax',
    ])
    expect(others.map(agent => agent.id)).toEqual([
      'droid',
      'opencode',
      'codex',
      'openclaw',
      'hermes',
      'pi',
      'omp',
      'copilot',
      'dsh',
    ])
  })

  it('normalizes whitespace, casing, duplicates, and unknown IDs', () => {
    expect(
      normalizeFavoriteAgentIds([
        '  Claude ',
        'invalid-agent',
        'OMP',
        'claude',
        '',
        'pi',
      ])
    ).toEqual(['claude', 'omp', 'pi'])
  })
})
