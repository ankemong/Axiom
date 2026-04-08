import { describe, it, expect, beforeEach } from 'vitest'
import { usePreviewStore } from '@/stores/previewStore'
import type { PreviewState, PreviewLog } from '@/services/ipc/mobile_preview'

describe('previewStore', () => {
  beforeEach(() => {
    usePreviewStore.setState({
      session: null,
      isPreviewPanelOpen: false,
      projectStatus: null,
      isLoading: false,
      error: null,
    })
  })

  it('should initialize with empty state', () => {
    const state = usePreviewStore.getState()
    expect(state.session).toBeNull()
    expect(state.isPreviewPanelOpen).toBe(false)
    expect(state.projectStatus).toBeNull()
    expect(state.isLoading).toBe(false)
    expect(state.error).toBeNull()
  })

  it('should set preview panel open', () => {
    usePreviewStore.getState().setPreviewPanelOpen(true)
    expect(usePreviewStore.getState().isPreviewPanelOpen).toBe(true)

    usePreviewStore.getState().setPreviewPanelOpen(false)
    expect(usePreviewStore.getState().isPreviewPanelOpen).toBe(false)
  })

  it('should set session', () => {
    const session = {
      id: 'session-1',
      port: 19000,
      projectRoot: '/test/project',
      status: { state: 'idle' as const },
      logs: [],
      qrCode: null,
      isQrVisible: false,
      isLogVisible: false,
    }

    usePreviewStore.getState().setSession(session)

    expect(usePreviewStore.getState().session).toEqual(session)
    expect(usePreviewStore.getState().error).toBeNull()
  })

  it('should clear error when setting session', () => {
    usePreviewStore.getState().setError('some error')
    expect(usePreviewStore.getState().error).toBe('some error')

    usePreviewStore.getState().setSession({
      id: 'session-1',
      port: 19000,
      projectRoot: '/test',
      status: { state: 'idle' as const },
      logs: [],
      qrCode: null,
      isQrVisible: false,
      isLogVisible: false,
    })

    expect(usePreviewStore.getState().error).toBeNull()
  })

  it('should update status', () => {
    const session = {
      id: 'session-1',
      port: 19000,
      projectRoot: '/test',
      status: { state: 'idle' as const },
      logs: [],
      qrCode: null,
      isQrVisible: false,
      isLogVisible: false,
    }
    usePreviewStore.getState().setSession(session)

    const newStatus: PreviewState = {
      state: 'ready',
      preview_url: 'http://localhost:19000',
      port: 19000,
    }
    usePreviewStore.getState().updateStatus(newStatus)

    expect(usePreviewStore.getState().session?.status).toEqual(newStatus)
  })

  it('should not crash updating status without session', () => {
    const newStatus: PreviewState = { state: 'idle' }
    usePreviewStore.getState().updateStatus(newStatus)
    expect(usePreviewStore.getState().session).toBeNull()
  })

  it('should add log and limit to 500 entries', () => {
    const session = {
      id: 'session-1',
      port: 19000,
      projectRoot: '/test',
      status: { state: 'idle' as const },
      logs: [],
      qrCode: null,
      isQrVisible: false,
      isLogVisible: false,
    }
    usePreviewStore.getState().setSession(session)

    const log: PreviewLog = {
      timestamp: new Date().toISOString(),
      stream: 'stdout',
      content: 'Test log entry',
    }

    usePreviewStore.getState().addLog(log)
    expect(usePreviewStore.getState().session?.logs).toHaveLength(1)
    expect(usePreviewStore.getState().session?.logs[0]).toEqual(log)
  })

  it('should buffer logs to 500 max', () => {
    const existingLogs: PreviewLog[] = Array.from({ length: 500 }, (_, i) => ({
      timestamp: new Date().toISOString(),
      stream: 'stdout' as const,
      content: `Log ${i}`,
    }))

    const session = {
      id: 'session-1',
      port: 19000,
      projectRoot: '/test',
      status: { state: 'idle' as const },
      logs: existingLogs,
      qrCode: null,
      isQrVisible: false,
      isLogVisible: false,
    }
    usePreviewStore.getState().setSession(session)

    const newLog: PreviewLog = {
      timestamp: new Date().toISOString(),
      stream: 'stderr',
      content: 'New log',
    }
    usePreviewStore.getState().addLog(newLog)

    const logs = usePreviewStore.getState().session?.logs
    expect(logs).toHaveLength(500)
    expect(logs?.[logs.length - 1].content).toBe('New log')
  })

  it('should set QR code', () => {
    const session = {
      id: 'session-1',
      port: 19000,
      projectRoot: '/test',
      status: { state: 'idle' as const },
      logs: [],
      qrCode: null,
      isQrVisible: false,
      isLogVisible: false,
    }
    usePreviewStore.getState().setSession(session)

    usePreviewStore.getState().setQrCode('data:image/png;base64,abc123')
    expect(usePreviewStore.getState().session?.qrCode).toBe('data:image/png;base64,abc123')
  })

  it('should toggle QR visibility', () => {
    const session = {
      id: 'session-1',
      port: 19000,
      projectRoot: '/test',
      status: { state: 'idle' as const },
      logs: [],
      qrCode: null,
      isQrVisible: false,
      isLogVisible: false,
    }
    usePreviewStore.getState().setSession(session)

    usePreviewStore.getState().toggleQrVisible()
    expect(usePreviewStore.getState().session?.isQrVisible).toBe(true)

    usePreviewStore.getState().toggleQrVisible()
    expect(usePreviewStore.getState().session?.isQrVisible).toBe(false)
  })

  it('should toggle log visibility', () => {
    const session = {
      id: 'session-1',
      port: 19000,
      projectRoot: '/test',
      status: { state: 'idle' as const },
      logs: [],
      qrCode: null,
      isQrVisible: false,
      isLogVisible: false,
    }
    usePreviewStore.getState().setSession(session)

    usePreviewStore.getState().toggleLogVisible()
    expect(usePreviewStore.getState().session?.isLogVisible).toBe(true)
  })

  it('should clear session and error', () => {
    const session = {
      id: 'session-1',
      port: 19000,
      projectRoot: '/test',
      status: { state: 'idle' as const },
      logs: [],
      qrCode: null,
      isQrVisible: false,
      isLogVisible: false,
    }
    usePreviewStore.getState().setSession(session)
    usePreviewStore.getState().setError('some error')

    usePreviewStore.getState().clearSession()

    expect(usePreviewStore.getState().session).toBeNull()
    expect(usePreviewStore.getState().error).toBeNull()
  })

  it('should set project status', () => {
    const status = {
      type: 'expo_ready' as const,
      sdk_version: '49.0.0',
      metro_config: true,
      project_root: '/test/project',
    }
    usePreviewStore.getState().setProjectStatus(status)
    expect(usePreviewStore.getState().projectStatus).toEqual(status)
  })

  it('should set loading state', () => {
    usePreviewStore.getState().setLoading(true)
    expect(usePreviewStore.getState().isLoading).toBe(true)

    usePreviewStore.getState().setLoading(false)
    expect(usePreviewStore.getState().isLoading).toBe(false)
  })

  it('should set error state', () => {
    usePreviewStore.getState().setError('Something went wrong')
    expect(usePreviewStore.getState().error).toBe('Something went wrong')

    usePreviewStore.getState().setError(null)
    expect(usePreviewStore.getState().error).toBeNull()
  })
})
