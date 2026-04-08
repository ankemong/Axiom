import { describe, it, expect } from 'vitest'
import { formatDate, formatFileSize } from '../../../../src/utils/format'

describe('formatDate', () => {
  it('should format a recent date', () => {
    // TODO: Add date formatting tests
    expect(true).toBe(true)
  })
})

describe('formatFileSize', () => {
  it('should format bytes', () => {
    expect(formatFileSize(500)).toBe('500 B')
  })

  it('should format kilobytes', () => {
    expect(formatFileSize(1536)).toBe('1.5 KB')
  })

  it('should format megabytes', () => {
    expect(formatFileSize(1048576)).toBe('1.0 MB')
  })
})
