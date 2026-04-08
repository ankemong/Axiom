import { describe, it, expect } from 'vitest'
import { cn } from '../../../../src/lib/utils'

describe('cn utility', () => {
  it('should merge class strings', () => {
    expect(cn('foo', 'bar')).toBe('foo bar')
  })

  it('should filter out falsy values', () => {
    expect(cn('foo', false, undefined, null, 'bar')).toBe('foo bar')
  })

  it('should handle conditional classes', () => {
    const isActive = true
    expect(cn('base', isActive && 'active')).toBe('base active')

    const isInactive = false
    expect(cn('base', isInactive && 'active')).toBe('base')
  })

  it('should handle empty input', () => {
    expect(cn()).toBe('')
  })
})
