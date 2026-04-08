/**
 * Validate a file path is safe to operate on
 */
export function isValidPath(path: string): boolean {
  return path.length > 0 && !path.includes('\0')
}

/**
 * Validate an API key format
 */
export function isValidApiKey(key: string): boolean {
  return key.length >= 20
}
