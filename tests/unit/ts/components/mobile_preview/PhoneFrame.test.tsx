import { describe, it, expect } from 'vitest'
import { render, screen } from '@testing-library/react'
import { PhoneFrame } from '@/components/mobile_preview/PhoneFrame'

describe('PhoneFrame', () => {
  it('should render without crashing', () => {
    render(
      <PhoneFrame>
        <div>Test content</div>
      </PhoneFrame>
    )
    expect(screen.getByText('Test content')).toBeInTheDocument()
  })

  it('should render notch for iPhone in portrait', () => {
    render(
      <PhoneFrame device="iphone" orientation="portrait">
        <div>Test</div>
      </PhoneFrame>
    )
    const frame = screen.getByText('Test').closest('.rounded-3xl')
    expect(frame).toBeInTheDocument()
  })

  it('should render without notch for Android', () => {
    render(
      <PhoneFrame device="android">
        <div>Test</div>
      </PhoneFrame>
    )
    const frame = screen.getByText('Test').closest('.rounded-2xl')
    expect(frame).toBeInTheDocument()
  })

  it('should render landscape orientation', () => {
    render(
      <PhoneFrame orientation="landscape">
        <div>Test</div>
      </PhoneFrame>
    )
    expect(screen.getByText('Test')).toBeInTheDocument()
  })

  it('should pass through additional props', () => {
    render(
      <PhoneFrame data-testid="phone-frame">
        <div>Test</div>
      </PhoneFrame>
    )
    expect(screen.getByTestId('phone-frame')).toBeInTheDocument()
  })
})
