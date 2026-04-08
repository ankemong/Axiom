import { describe, it, expect, vi, beforeEach } from 'vitest'
import { render, screen, fireEvent } from '@testing-library/react'
import { PreviewQRPanel } from '@/components/mobile_preview/PreviewQRPanel'
import { generatePreviewQr } from '@/services/ipc/mobile_preview'
import { usePreviewStore } from '@/stores/previewStore'

// Mock IPC service
vi.mock('@/services/ipc/mobile_preview', () => ({
  generatePreviewQr: vi.fn(),
}))

// Mock preview store
const mockToggleQrVisible = vi.fn()
const mockSetQrCode = vi.fn()
const mockSetLoading = vi.fn()
vi.mock('@/stores/previewStore', () => ({
  usePreviewStore: vi.fn(() => ({
    toggleQrVisible: mockToggleQrVisible,
    setQrCode: mockSetQrCode,
    setLoading: mockSetLoading,
  })),
}))

// Mock navigator clipboard
Object.assign(navigator, {
  clipboard: {
    writeText: vi.fn().mockResolvedValue(undefined),
  },
})

// Mock window.open
window.open = vi.fn()

describe('PreviewQRPanel', () => {
  const testUrl = 'http://localhost:19000'
  const testQrCode = 'data:image/png;base64,abc123'

  beforeEach(() => {
    vi.clearAllMocks()
  })

  it('should render toggle button when not visible', () => {
    render(<PreviewQRPanel qrCode={null} url={testUrl} isVisible={false} />)
    expect(screen.getByText('QR Code')).toBeInTheDocument()
  })

  it('should toggle visibility when button is clicked', () => {
    render(<PreviewQRPanel qrCode={null} url={testUrl} isVisible={false} />)
    fireEvent.click(screen.getByText('QR Code'))
    expect(mockToggleQrVisible).toHaveBeenCalled()
  })

  it('should show generate button when no QR code and visible', () => {
    render(<PreviewQRPanel qrCode={null} url={testUrl} isVisible={true} />)
    expect(screen.getByText('Generate QR Code')).toBeInTheDocument()
  })

  it('should show QR code when provided', () => {
    render(<PreviewQRPanel qrCode={testQrCode} url={testUrl} isVisible={true} />)
    const img = screen.getByAltText('Preview QR Code')
    expect(img).toBeInTheDocument()
    expect(img).toHaveAttribute('src', testQrCode)
  })

  it('should show URL with copy button', () => {
    render(<PreviewQRPanel qrCode={testQrCode} url={testUrl} isVisible={true} />)
    expect(screen.getByText(testUrl)).toBeInTheDocument()
    expect(screen.getByText('Copy')).toBeInTheDocument()
  })

  it('should show connect instructions', () => {
    render(<PreviewQRPanel qrCode={testQrCode} url={testUrl} isVisible={true} />)
    expect(screen.getByText('Connect your device:')).toBeInTheDocument()
    expect(screen.getByText('Expo Go')).toBeInTheDocument()
  })

  it('should show Open in Browser button', () => {
    render(<PreviewQRPanel qrCode={testQrCode} url={testUrl} isVisible={true} />)
    expect(screen.getByText('Open in Browser')).toBeInTheDocument()
  })
})
