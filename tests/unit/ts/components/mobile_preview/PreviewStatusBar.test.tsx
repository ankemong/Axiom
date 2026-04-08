import { describe, it, expect } from 'vitest'
import { render, screen } from '@testing-library/react'
import { PreviewStatusBar } from '@/components/mobile_preview/PreviewStatusBar'
import type { PreviewState } from '@/services/ipc/mobile_preview'

describe('PreviewStatusBar', () => {
  it('should render idle state', () => {
    const status: PreviewState = { state: 'idle' }
    render(<PreviewStatusBar status={status} />)
    expect(screen.getByText('Idle')).toBeInTheDocument()
  })

  it('should render starting state', () => {
    const status: PreviewState = { state: 'starting' }
    render(<PreviewStatusBar status={status} />)
    expect(screen.getByText('Starting...')).toBeInTheDocument()
  })

  it('should render building state', () => {
    const status: PreviewState = { state: 'building' }
    render(<PreviewStatusBar status={status} />)
    expect(screen.getByText('Building...')).toBeInTheDocument()
  })

  it('should render building state with progress', () => {
    const status: PreviewState = { state: 'building', progress: 50 }
    render(<PreviewStatusBar status={status} />)
    expect(screen.getByText('Building...')).toBeInTheDocument()
    expect(screen.getByText('50%')).toBeInTheDocument()
  })

  it('should render ready state with port', () => {
    const status: PreviewState = { state: 'ready', preview_url: 'http://localhost:19000', port: 19000 }
    render(<PreviewStatusBar status={status} />)
    expect(screen.getByText('Ready')).toBeInTheDocument()
    expect(screen.getByText(':19000')).toBeInTheDocument()
  })

  it('should render error state', () => {
    const status: PreviewState = { state: 'error' }
    render(<PreviewStatusBar status={status} />)
    expect(screen.getByText('Error')).toBeInTheDocument()
  })

  it('should render error state with recoverable indicator', () => {
    const status: PreviewState = { state: 'error', recoverable: true }
    render(<PreviewStatusBar status={status} />)
    expect(screen.getByText('Error')).toBeInTheDocument()
    expect(screen.getByText('Recoverable')).toBeInTheDocument()
  })
})
