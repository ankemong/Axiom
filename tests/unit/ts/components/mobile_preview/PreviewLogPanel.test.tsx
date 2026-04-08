import { describe, it, expect, vi, beforeEach } from 'vitest'
import { render, screen, fireEvent } from '@testing-library/react'
import { PreviewLogPanel } from '@/components/mobile_preview/PreviewLogPanel'
import type { PreviewLog } from '@/services/ipc/mobile_preview'

// Mock preview store
const mockToggleLogVisible = vi.fn()
vi.mock('@/stores/previewStore', () => ({
  usePreviewStore: () => ({
    toggleLogVisible: mockToggleLogVisible,
  }),
}))

describe('PreviewLogPanel', () => {
  const testLogs: PreviewLog[] = [
    {
      timestamp: new Date().toISOString(),
      stream: 'stdout',
      content: 'Test log message 1',
    },
    {
      timestamp: new Date().toISOString(),
      stream: 'stderr',
      content: 'Test error message',
    },
  ]

  beforeEach(() => {
    vi.clearAllMocks()
  })

  it('should render toggle button with log count', () => {
    render(<PreviewLogPanel logs={testLogs} isVisible={false} />)
    expect(screen.getByText(/Runtime Logs/)).toBeInTheDocument()
    expect(screen.getByText('(2)')).toBeInTheDocument()
  })

  it('should toggle visibility when button is clicked', () => {
    render(<PreviewLogPanel logs={testLogs} isVisible={false} />)
    fireEvent.click(screen.getByText(/Runtime Logs/))
    expect(mockToggleLogVisible).toHaveBeenCalled()
  })

  it('should show no logs message when empty', () => {
    render(<PreviewLogPanel logs={[]} isVisible={true} />)
    expect(screen.getByText('No logs yet')).toBeInTheDocument()
  })

  it('should render log entries when visible', () => {
    render(<PreviewLogPanel logs={testLogs} isVisible={true} />)
    expect(screen.getByText('Test log message 1')).toBeInTheDocument()
    expect(screen.getByText('Test error message')).toBeInTheDocument()
  })

  it('should show stream indicators', () => {
    render(<PreviewLogPanel logs={testLogs} isVisible={true} />)
    expect(screen.getByText('[out]')).toBeInTheDocument()
    expect(screen.getByText('[err]')).toBeInTheDocument()
  })
})
