import { describe, it, expect, vi, beforeEach } from 'vitest'

// Mock @tauri-apps/api/core
const mockInvoke = vi.fn()
vi.mock('@tauri-apps/api/core', () => ({
  invoke: (...args: unknown[]) => mockInvoke(...args),
}))

// Mock @tauri-apps/api/event
const mockListen = vi.fn()
vi.mock('@tauri-apps/api/event', () => ({
  listen: (...args: unknown[]) => mockListen(...args),
}))

import {
  detectMobileProject,
  startPreview,
  stopPreview,
  getPreviewStatus,
  getPreviewLogs,
  generatePreviewQr,
  restartPreview,
  onPreviewLog,
  onPreviewReady,
  onPreviewStopped,
  onPreviewProcessEnded,
} from '@/services/ipc/mobile_preview'

describe('mobile_preview IPC service', () => {
  beforeEach(() => {
    mockInvoke.mockReset()
    mockListen.mockReset()
  })

  describe('detectMobileProject', () => {
    it('should call detect_mobile_project with workspace', async () => {
      const mockStatus = { type: 'expo_ready', sdk_version: '49.0.0' }
      mockInvoke.mockResolvedValue(mockStatus)

      const result = await detectMobileProject('/test/project')
      expect(mockInvoke).toHaveBeenCalledWith('detect_mobile_project', {
        workspace: '/test/project',
      })
      expect(result).toEqual(mockStatus)
    })

    it('should return no_mobile_project for non-expo dirs', async () => {
      mockInvoke.mockResolvedValue({ type: 'no_mobile_project' })

      const result = await detectMobileProject('/empty/dir')
      expect(result.type).toBe('no_mobile_project')
    })
  })

  describe('startPreview', () => {
    it('should call start_preview with project_root and port', async () => {
      const mockSession = { session_id: 'abc-123', port: 19000 }
      mockInvoke.mockResolvedValue(mockSession)

      const result = await startPreview('/test/project', 19000)
      expect(mockInvoke).toHaveBeenCalledWith('start_preview', {
        project_root: '/test/project',
        port: 19000,
      })
      expect(result).toEqual(mockSession)
    })

    it('should call start_preview without port (undefined)', async () => {
      const mockSession = { session_id: 'abc-123', port: 19000 }
      mockInvoke.mockResolvedValue(mockSession)

      await startPreview('/test/project')
      expect(mockInvoke).toHaveBeenCalledWith('start_preview', {
        project_root: '/test/project',
        port: undefined,
      })
    })
  })

  describe('stopPreview', () => {
    it('should call stop_preview with session_id', async () => {
      mockInvoke.mockResolvedValue(undefined)

      await stopPreview('session-1')
      expect(mockInvoke).toHaveBeenCalledWith('stop_preview', {
        session_id: 'session-1',
      })
    })
  })

  describe('getPreviewStatus', () => {
    it('should return preview state', async () => {
      const mockState = { state: 'ready', preview_url: 'http://localhost:19000', port: 19000 }
      mockInvoke.mockResolvedValue(mockState)

      const result = await getPreviewStatus('session-1')
      expect(mockInvoke).toHaveBeenCalledWith('get_preview_status', {
        session_id: 'session-1',
      })
      expect(result).toEqual(mockState)
    })

    it('should return idle state for new session', async () => {
      mockInvoke.mockResolvedValue({ state: 'idle' })
      const result = await getPreviewStatus('session-1')
      expect(result.state).toBe('idle')
    })
  })

  describe('getPreviewLogs', () => {
    it('should return log entries', async () => {
      const mockLogs = {
        logs: [
          { timestamp: '2026-01-01T00:00:00Z', stream: 'stdout', content: 'Started' },
          { timestamp: '2026-01-01T00:00:01Z', stream: 'stderr', content: 'Warning' },
        ],
      }
      mockInvoke.mockResolvedValue(mockLogs)

      const result = await getPreviewLogs('session-1')
      expect(mockInvoke).toHaveBeenCalledWith('get_preview_logs', {
        session_id: 'session-1',
      })
      expect(result.logs).toHaveLength(2)
      expect(result.logs[0].stream).toBe('stdout')
      expect(result.logs[1].stream).toBe('stderr')
    })

    it('should return empty logs for session with no output', async () => {
      mockInvoke.mockResolvedValue({ logs: [] })
      const result = await getPreviewLogs('session-1')
      expect(result.logs).toHaveLength(0)
    })
  })

  describe('generatePreviewQr', () => {
    it('should return base64 QR code string', async () => {
      mockInvoke.mockResolvedValue('data:image/png;base64,abc123')

      const result = await generatePreviewQr('http://localhost:19000')
      expect(mockInvoke).toHaveBeenCalledWith('generate_preview_qr', {
        url: 'http://localhost:19000',
      })
      expect(result).toBe('data:image/png;base64,abc123')
    })
  })

  describe('restartPreview', () => {
    it('should call restart_preview with session_id', async () => {
      mockInvoke.mockResolvedValue(undefined)

      await restartPreview('session-1')
      expect(mockInvoke).toHaveBeenCalledWith('restart_preview', {
        session_id: 'session-1',
      })
    })
  })

  describe('event listeners', () => {
    it('should register preview_log listener', async () => {
      const mockUnlisten = vi.fn()
      mockListen.mockResolvedValue(mockUnlisten)

      const callback = vi.fn()
      const unlisten = await onPreviewLog(callback)

      expect(mockListen).toHaveBeenCalledWith('preview_log', expect.any(Function))
      expect(unlisten).toBe(mockUnlisten)
    })

    it('should register preview_ready listener', async () => {
      const mockUnlisten = vi.fn()
      mockListen.mockResolvedValue(mockUnlisten)

      const callback = vi.fn()
      const unlisten = await onPreviewReady(callback)

      expect(mockListen).toHaveBeenCalledWith('preview_ready', expect.any(Function))
      expect(unlisten).toBe(mockUnlisten)
    })

    it('should register preview_stopped listener', async () => {
      const mockUnlisten = vi.fn()
      mockListen.mockResolvedValue(mockUnlisten)

      const callback = vi.fn()
      const unlisten = await onPreviewStopped(callback)

      expect(mockListen).toHaveBeenCalledWith('preview_stopped', expect.any(Function))
      expect(unlisten).toBe(mockUnlisten)
    })

    it('should register preview_process_ended listener', async () => {
      const mockUnlisten = vi.fn()
      mockListen.mockResolvedValue(mockUnlisten)

      const callback = vi.fn()
      const unlisten = await onPreviewProcessEnded(callback)

      expect(mockListen).toHaveBeenCalledWith('preview_process_ended', expect.any(Function))
      expect(unlisten).toBe(mockUnlisten)
    })

    it('should pass event payload to callback', async () => {
      const mockUnlisten = vi.fn()
      let capturedHandler: ((event: unknown) => void) | null = null
      mockListen.mockImplementation((_event: string, handler: (event: unknown) => void) => {
        capturedHandler = handler
        return Promise.resolve(mockUnlisten)
      })

      const callback = vi.fn()
      await onPreviewLog(callback)

      const mockPayload = {
        session_id: 's1',
        log: { timestamp: '', stream: 'stdout', content: 'test' },
      }
      capturedHandler?.({ payload: mockPayload })

      expect(callback).toHaveBeenCalledWith(mockPayload)
    })
  })
})
