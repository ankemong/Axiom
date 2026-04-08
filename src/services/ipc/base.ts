import { invoke } from '@tauri-apps/api/core'

/**
 * Standard IPC error structure.
 */
export interface IpcError {
  code: string
  message: string
  details?: unknown
  recoverable: boolean
}

/**
 * Known IPC error codes.
 */
export const IpcErrorCodes = {
  UNKNOWN: 'UNKNOWN_ERROR',
  NOT_FOUND: 'NOT_FOUND',
  PERMISSION_DENIED: 'PERMISSION_DENIED',
  INVALID_INPUT: 'INVALID_INPUT',
  TIMEOUT: 'TIMEOUT',
  CANCELLED: 'CANCELLED',
  NETWORK_ERROR: 'NETWORK_ERROR',
  INTERNAL_ERROR: 'INTERNAL_ERROR',
} as const

/**
 * Check if an error is an IpcError.
 */
export function isIpcError(error: unknown): error is IpcError {
  return (
    typeof error === 'object' &&
    error !== null &&
    'code' in error &&
    'message' in error &&
    'recoverable' in error
  )
}

/**
 * Parse a Tauri error into a structured IpcError.
 */
function parseError(error: unknown): IpcError {
  // Already an IpcError
  if (isIpcError(error)) {
    return error
  }

  // Standard Error object
  if (error instanceof Error) {
    // Check for specific error patterns
    if (error.message.includes('not found') || error.message.includes('does not exist')) {
      return {
        code: IpcErrorCodes.NOT_FOUND,
        message: error.message,
        recoverable: false,
      }
    }

    if (error.message.includes('permission') || error.message.includes('denied')) {
      return {
        code: IpcErrorCodes.PERMISSION_DENIED,
        message: error.message,
        recoverable: false,
      }
    }

    if (error.message.includes('timeout')) {
      return {
        code: IpcErrorCodes.TIMEOUT,
        message: error.message,
        recoverable: true,
      }
    }

    if (error.message.includes('cancel')) {
      return {
        code: IpcErrorCodes.CANCELLED,
        message: error.message,
        recoverable: true,
      }
    }

    return {
      code: IpcErrorCodes.UNKNOWN,
      message: error.message,
      recoverable: false,
    }
  }

  // Unknown error type
  return {
    code: IpcErrorCodes.UNKNOWN,
    message: String(error),
    recoverable: false,
  }
}

/**
 * Options for IPC calls.
 */
export interface IpcCallOptions {
  /** AbortSignal for cancellation support */
  signal?: AbortSignal
  /** Timeout in milliseconds */
  timeout?: number
  /** Custom error handler */
  onError?: (error: IpcError) => void
}

/**
 * Unified IPC client for all Tauri command invocations.
 * Provides consistent error handling, timeout support, and cancellation.
 */
export const IpcClient = {
  /**
   * Invoke a Tauri command with unified error handling.
   *
   * @example
   * ```ts
   * const result = await IpcClient.call<string>('read_file', { path: '/test.txt' })
   * ```
   */
  async call<T>(command: string, args: Record<string, unknown> = {}): Promise<T> {
    try {
      return await invoke<T>(command, args)
    } catch (error) {
      throw parseError(error)
    }
  },

  /**
   * Invoke a Tauri command with timeout and cancellation support.
   *
   * @example
   * ```ts
   * const controller = new AbortController()
   * const result = await IpcClient.callWithAbort('long_running_task', {}, { signal: controller.signal })
   * ```
   */
  async callWithAbort<T>(
    command: string,
    args: Record<string, unknown> = {},
    options: IpcCallOptions = {}
  ): Promise<T> {
    const { signal, timeout, onError } = options

    // Check if already aborted
    signal?.throwIfAborted()

    // Create timeout promise if specified
    let timeoutId: ReturnType<typeof setTimeout> | undefined
    const timeoutPromise = timeout
      ? new Promise<never>((_, reject) => {
          timeoutId = setTimeout(() => {
            reject({
              code: IpcErrorCodes.TIMEOUT,
              message: `Command ${command} timed out after ${timeout}ms`,
              recoverable: true,
            } as IpcError)
          }, timeout)
        })
      : null

    // Create abort promise if signal provided
    const abortPromise = signal
      ? new Promise<never>((_, reject) => {
          const abortHandler = () => {
            reject({
              code: IpcErrorCodes.CANCELLED,
              message: `Command ${command} was cancelled`,
              recoverable: true,
            } as IpcError)
          }
          signal.addEventListener('abort', abortHandler, { once: true })
        })
      : null

    try {
      const invokePromise = this.call<T>(command, args)

      // Race between invoke, timeout, and abort
      const promises: Promise<T>[] = [invokePromise]
      if (timeoutPromise) promises.push(timeoutPromise)
      if (abortPromise) promises.push(abortPromise)

      return await Promise.race(promises)
    } catch (error) {
      const ipcError = isIpcError(error) ? error : parseError(error)
      onError?.(ipcError)
      throw ipcError
    } finally {
      if (timeoutId) {
        clearTimeout(timeoutId)
      }
    }
  },

  /**
   * Invoke a command and return null on error instead of throwing.
   * Useful for non-critical operations.
   *
   * @example
   * ```ts
   * const config = await IpcClient.tryCall<Config>('get_config')
   * if (config) {
   *   // use config
   * }
   * ```
   */
  async tryCall<T>(command: string, args: Record<string, unknown> = {}): Promise<T | null> {
    try {
      return await this.call<T>(command, args)
    } catch (error) {
      console.warn(`IPC call ${command} failed:`, error)
      return null
    }
  },
}

/**
 * Create a typed IPC caller for a specific command.
 * Useful for creating strongly-typed wrappers.
 *
 * @example
 * ```ts
 * const readFile = createIpcCaller<string, { path: string }>('read_file')
 * const content = await readFile({ path: '/test.txt' })
 * ```
 */
export function createIpcCaller<T, Args extends Record<string, unknown>>(
  command: string,
  defaultOptions?: IpcCallOptions
): (args: Args, options?: IpcCallOptions) => Promise<T> {
  return (args: Args, options?: IpcCallOptions) => {
    const mergedOptions = { ...defaultOptions, ...options }
    if (mergedOptions.signal || mergedOptions.timeout) {
      return IpcClient.callWithAbort<T>(command, args, mergedOptions)
    }
    return IpcClient.call<T>(command, args)
  }
}
