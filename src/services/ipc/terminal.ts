import { invoke } from '@tauri-apps/api/core'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import type { CommandResult } from '../../types'

export interface CommandStartedEvent {
  session_id: string
  command: string
}

export interface CommandOutputEvent {
  session_id: string
  output: string
  stream: 'stdout' | 'stderr'
}

export interface CommandCompleteEvent {
  session_id: string
  exit_code: number
}

export async function executeCommand(cmd: string, cwd: string): Promise<CommandResult> {
  return invoke<CommandResult>('execute_command', { cmd, cwd })
}

export async function cancelCommand(sessionId: string): Promise<boolean> {
  return invoke<boolean>('cancel_command', { session_id: sessionId })
}

export async function createTerminalSession(cwd: string): Promise<string> {
  return invoke<string>('create_terminal_session', { cwd })
}

export async function writeTerminalInput(sessionId: string, input: string): Promise<boolean> {
  return invoke<boolean>('write_terminal_input', {
    session_id: sessionId,
    input,
  })
}

export async function resizeTerminal(
  sessionId: string,
  cols: number,
  rows: number,
): Promise<boolean> {
  return invoke<boolean>('resize_terminal', {
    session_id: sessionId,
    cols,
    rows,
  })
}

export async function closeTerminalSession(sessionId: string): Promise<boolean> {
  return invoke<boolean>('close_terminal_session', {
    session_id: sessionId,
  })
}

// Event listeners
export function onCommandStarted(
  callback: (data: CommandStartedEvent) => void,
): Promise<UnlistenFn> {
  return listen('command_started', (event) => {
    callback(event.payload as CommandStartedEvent)
  })
}

export function onCommandOutput(callback: (data: CommandOutputEvent) => void): Promise<UnlistenFn> {
  return listen('command_output', (event) => {
    callback(event.payload as CommandOutputEvent)
  })
}

export function onCommandComplete(
  callback: (data: CommandCompleteEvent) => void,
): Promise<UnlistenFn> {
  return listen('command_complete', (event) => {
    callback(event.payload as CommandCompleteEvent)
  })
}
