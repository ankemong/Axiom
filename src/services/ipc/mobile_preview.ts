import { invoke } from '@tauri-apps/api/core'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'

export type { UnlistenFn } from '@tauri-apps/api/event'

export interface ProjectStatus {
  type: 'expo_ready' | 'expo_missing_deps' | 'expo_unsupported_sdk' | 'no_mobile_project' | 'error'
  sdk_version?: string
  metro_config?: boolean
  project_root?: string
  missing?: string[]
  version?: string
  min_supported?: string
  message?: string
}

export interface PreviewSessionInfo {
  session_id: string
  port: number
}

export interface PreviewState {
  state: 'idle' | 'starting' | 'building' | 'ready' | 'error'
  message?: string
  progress?: number
  preview_url?: string
  port?: number
  recoverable?: boolean
}

export interface PreviewLog {
  timestamp: string
  stream: 'stdout' | 'stderr'
  content: string
}

export interface PreviewLogResponse {
  logs: PreviewLog[]
}

export interface PreviewLogEvent {
  session_id: string
  log: PreviewLog
}

export interface PreviewReadyEvent {
  session_id: string
  url: string
  port: number
}

export interface PreviewStoppedEvent {
  session_id: string
}

export async function detectMobileProject(workspace: string): Promise<ProjectStatus> {
  return invoke<ProjectStatus>('detect_mobile_project', { workspace })
}

export async function startPreview(
  projectRoot: string,
  port?: number,
): Promise<PreviewSessionInfo> {
  return invoke<PreviewSessionInfo>('start_preview', {
    project_root: projectRoot,
    port,
  })
}

export async function stopPreview(sessionId: string): Promise<void> {
  return invoke<void>('stop_preview', { session_id: sessionId })
}

export async function getPreviewStatus(sessionId: string): Promise<PreviewState> {
  return invoke<PreviewState>('get_preview_status', { session_id: sessionId })
}

export async function getPreviewLogs(sessionId: string): Promise<PreviewLogResponse> {
  return invoke<PreviewLogResponse>('get_preview_logs', { session_id: sessionId })
}

export async function generatePreviewQr(url: string): Promise<string> {
  return invoke<string>('generate_preview_qr', { url })
}

export async function restartPreview(sessionId: string): Promise<void> {
  return invoke<void>('restart_preview', { session_id: sessionId })
}

// Event listeners
export function onPreviewLog(callback: (data: PreviewLogEvent) => void): Promise<UnlistenFn> {
  return listen('preview_log', (event) => {
    callback(event.payload as PreviewLogEvent)
  })
}

export function onPreviewReady(callback: (data: PreviewReadyEvent) => void): Promise<UnlistenFn> {
  return listen('preview_ready', (event) => {
    callback(event.payload as PreviewReadyEvent)
  })
}

export function onPreviewStopped(
  callback: (data: PreviewStoppedEvent) => void,
): Promise<UnlistenFn> {
  return listen('preview_stopped', (event) => {
    callback(event.payload as PreviewStoppedEvent)
  })
}

export function onPreviewProcessEnded(
  callback: (data: { session_id: string; reason: string }) => void,
): Promise<UnlistenFn> {
  return listen('preview_process_ended', (event) => {
    callback(event.payload as { session_id: string; reason: string })
  })
}
