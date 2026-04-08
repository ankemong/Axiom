type LogLevel = 'debug' | 'info' | 'warn' | 'error'

interface LogEntry {
  timestamp: string
  level: LogLevel
  message: string
  data?: unknown
}

interface Logger {
  debug: (message: string, data?: unknown) => void
  info: (message: string, data?: unknown) => void
  warn: (message: string, data?: unknown) => void
  error: (message: string, error?: Error | unknown) => void
}

const LOG_LEVELS: Record<LogLevel, number> = {
  debug: 0,
  info: 1,
  warn: 2,
  error: 3,
}

/**
 * Application logger with configurable log levels and formatting.
 * In development mode, logs all levels. In production, logs info and above.
 *
 * @example
 * ```ts
 * import { logger } from './lib/logger'
 *
 * logger.debug('Processing message', { id: 123 })
 * logger.info('User logged in', { userId: 'user-1' })
 * logger.warn('Rate limit approaching', { remaining: 10 })
 * logger.error('Failed to send message', err)
 * ```
 */
class AppLogger implements Logger {
  private minLevel: LogLevel
  private logHistory: LogEntry[] = []
  private maxHistorySize = 1000

  constructor() {
    this.minLevel = import.meta.env.DEV ? 'debug' : 'info'
  }

  /**
   * Set the minimum log level.
   */
  setMinLevel(level: LogLevel): void {
    this.minLevel = level
  }

  /**
   * Get recent log entries.
   */
  getHistory(limit = 100): LogEntry[] {
    return this.logHistory.slice(-limit)
  }

  /**
   * Clear log history.
   */
  clearHistory(): void {
    this.logHistory = []
  }

  private log(level: LogLevel, message: string, data?: unknown): void {
    if (LOG_LEVELS[level] < LOG_LEVELS[this.minLevel]) {
      return
    }

    const timestamp = new Date().toISOString()
    const entry: LogEntry = { timestamp, level, message, data }

    // Store in history
    this.logHistory.push(entry)
    if (this.logHistory.length > this.maxHistorySize) {
      this.logHistory.shift()
    }

    // Format output
    const prefix = `[${timestamp}] [${level.toUpperCase().padEnd(5)}]`

    switch (level) {
      case 'debug':
        console.debug(prefix, message, data ?? '')
        break
      case 'info':
        console.info(prefix, message, data ?? '')
        break
      case 'warn':
        console.warn(prefix, message, data ?? '')
        break
      case 'error':
        console.error(prefix, message, data ?? '')
        break
    }
  }

  debug(message: string, data?: unknown): void {
    this.log('debug', message, data)
  }

  info(message: string, data?: unknown): void {
    this.log('info', message, data)
  }

  warn(message: string, data?: unknown): void {
    this.log('warn', message, data)
  }

  error(message: string, error?: Error | unknown): void {
    const errorData =
      error instanceof Error
        ? {
            name: error.name,
            message: error.message,
            stack: error.stack,
          }
        : error
    this.log('error', message, errorData)
  }
}

/**
 * Global logger instance.
 */
export const logger = new AppLogger()

/**
 * Create a scoped logger with a prefix.
 *
 * @example
 * ```ts
 * const log = createScopedLogger('ChatService')
 * log.info('Message sent') // [ChatService] Message sent
 * ```
 */
export function createScopedLogger(scope: string): Logger {
  return {
    debug: (message: string, data?: unknown) => logger.debug(`[${scope}] ${message}`, data),
    info: (message: string, data?: unknown) => logger.info(`[${scope}] ${message}`, data),
    warn: (message: string, data?: unknown) => logger.warn(`[${scope}] ${message}`, data),
    error: (message: string, error?: Error | unknown) =>
      logger.error(`[${scope}] ${message}`, error),
  }
}
