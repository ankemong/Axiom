import { describe, it, expect } from 'vitest'
import { isValidPath, isValidApiKey } from '../../../../src/utils/validation'

describe('validation', () => {
  describe('isValidPath', () => {
    it('should return true for valid paths', () => {
      expect(isValidPath('src/index.ts')).toBe(true)
      expect(isValidPath('/home/user/project')).toBe(true)
    })

    it('should return false for empty paths', () => {
      expect(isValidPath('')).toBe(false)
    })

    it('should return false for paths with null bytes', () => {
      expect(isValidPath('file\0.txt')).toBe(false)
    })
  })

  describe('isValidApiKey', () => {
    it('should return true for keys >= 20 chars', () => {
      expect(isValidApiKey('sk-ant-12345678901234567890')).toBe(true)
    })

    it('should return false for short keys', () => {
      expect(isValidApiKey('short')).toBe(false)
    })

    it('should return false for empty keys', () => {
      expect(isValidApiKey('')).toBe(false)
    })
  })
})
