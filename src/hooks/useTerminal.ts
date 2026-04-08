import { useState, useCallback, useEffect, useRef } from 'react'
import {
  onCommandOutput,
  onCommandComplete,
  onCommandStarted,
  executeCommand,
  cancelCommand,
} from '../services/ipc/terminal'
import type {
  CommandOutputEvent as TerminalOutputEvent,
  CommandCompleteEvent,
  CommandStartedEvent,
} from '../services/ipc/terminal'

export function useTerminal() {
  const [output, setOutput] = useState('')
  const [isRunning, setIsRunning] = useState(false)
  const [currentSessionId, setCurrentSessionId] = useState<string | null>(null)
  const [exitCode, setExitCode] = useState<number | null>(null)
  const unlistenRefs = useRef<Array<() => void>>([])

  // Set up Tauri event listeners for command output
  useEffect(() => {
    const setupListeners = async () => {
      // Listen for command started
      const unlistenStarted = await onCommandStarted((data: CommandStartedEvent) => {
        setCurrentSessionId(data.session_id)
        setIsRunning(true)
        setExitCode(null)
        setOutput(`$ ${data.command}\n`)
      })
      unlistenRefs.current.push(unlistenStarted)

      // Listen for command output (stdout/stderr)
      const unlistenOutput = await onCommandOutput((data: TerminalOutputEvent) => {
        setOutput((prev) => prev + data.output)
      })
      unlistenRefs.current.push(unlistenOutput)

      // Listen for command complete
      const unlistenComplete = await onCommandComplete((data: CommandCompleteEvent) => {
        setIsRunning(false)
        setExitCode(data.exit_code)
        setCurrentSessionId(null)
      })
      unlistenRefs.current.push(unlistenComplete)
    }

    setupListeners()

    return () => {
      // Cleanup all listeners
      for (const unlisten of unlistenRefs.current) {
        unlisten()
      }
      unlistenRefs.current = []
    }
  }, [])

  /**
   * Execute a command via backend
   */
  const runCommand = useCallback(async (cmd: string, cwd: string) => {
    setOutput('')
    setExitCode(null)
    setIsRunning(true)

    try {
      const result = await executeCommand(cmd, cwd)
      // The actual streaming output comes through events
      // result contains session_id and final exit_code
      return result
    } catch (error) {
      const errorMsg = error instanceof Error ? error.message : String(error)
      setOutput((prev) => prev + `\n[Error] ${errorMsg}\n`)
      setIsRunning(false)
      throw error
    }
  }, [])

  /**
   * Cancel the currently running command
   */
  const cancelRunningCommand = useCallback(async () => {
    if (currentSessionId) {
      try {
        await cancelCommand(currentSessionId)
        setOutput((prev) => prev + '\n[Command cancelled]\n')
        setIsRunning(false)
      } catch (error) {
        console.error('Failed to cancel command:', error)
      }
    }
  }, [currentSessionId])

  const clearOutput = useCallback(() => {
    setOutput('')
    setExitCode(null)
  }, [])

  return {
    output,
    isRunning,
    exitCode,
    currentSessionId,
    clearOutput,
    runCommand,
    cancelRunningCommand,
  }
}
