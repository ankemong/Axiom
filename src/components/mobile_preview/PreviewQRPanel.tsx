import { useState } from 'react'
import { usePreviewStore } from '../../stores/previewStore'
import { generatePreviewQr } from '../../services/ipc/mobile_preview'
import { cn } from '../../lib/utils'
import { Button } from '../ui/button'

interface PreviewQRPanelProps {
  qrCode: string | null
  url: string
  isVisible: boolean
}

export function PreviewQRPanel({ qrCode, url, isVisible }: PreviewQRPanelProps) {
  const { toggleQrVisible, setQrCode, setLoading } = usePreviewStore()
  const [isGenerating, setIsGenerating] = useState(false)
  const [copied, setCopied] = useState(false)

  const handleGenerate = async () => {
    setIsGenerating(true)
    setLoading(true)
    try {
      const qr = await generatePreviewQr(url)
      setQrCode(qr)
    } catch (e) {
      console.error('Failed to generate QR code:', e)
    } finally {
      setIsGenerating(false)
      setLoading(false)
    }
  }

  const handleCopyUrl = async () => {
    try {
      await navigator.clipboard.writeText(url)
      setCopied(true)
      setTimeout(() => setCopied(false), 2000)
    } catch (e) {
      console.error('Failed to copy URL:', e)
    }
  }

  return (
    <div className="rounded-lg border border-border bg-card overflow-hidden">
      <button
        className="flex w-full items-center justify-between px-3 py-2 text-sm font-medium transition-colors hover:bg-accent"
        onClick={toggleQrVisible}
      >
        <span>QR Code</span>
        <span className={cn('text-xs transition-transform', isVisible && 'rotate-180')}>▼</span>
      </button>

      {isVisible && (
        <div className="border-t border-border px-3 py-3">
          {qrCode ? (
            <div className="flex flex-col items-center gap-3">
              {/* QR Code */}
              <div className="relative">
                <img
                  src={qrCode}
                  alt="Preview QR Code"
                  className="h-36 w-36 rounded-lg border border-border"
                />
                <div className="absolute -bottom-2 left-1/2 -translate-x-1/2 rounded-full bg-primary px-2 py-0.5 text-[10px] text-primary-foreground whitespace-nowrap">
                  Scan with Expo Go
                </div>
              </div>

              {/* URL with copy */}
              <div className="flex w-full items-center gap-2">
                <code
                  className="flex-1 truncate rounded bg-muted px-2 py-1 text-xs font-mono"
                  title={url}
                >
                  {url}
                </code>
                <Button
                  variant="outline"
                  size="sm"
                  className="h-7 shrink-0 text-xs"
                  onClick={handleCopyUrl}
                >
                  {copied ? '✓ Copied' : 'Copy'}
                </Button>
              </div>

              {/* Device handoff instructions */}
              <div className="w-full space-y-2 rounded-md border border-border bg-muted/30 p-3">
                <p className="text-xs font-medium">Connect your device:</p>
                <ol className="list-inside list-decimal space-y-1 text-xs text-muted-foreground">
                  <li>
                    Install <span className="font-medium text-foreground">Expo Go</span> on your
                    device
                  </li>
                  <li>
                    Make sure your device is on the{' '}
                    <span className="font-medium text-foreground">same WiFi network</span>
                  </li>
                  <li>
                    Open Expo Go and{' '}
                    <span className="font-medium text-foreground">scan the QR code</span> above
                  </li>
                  <li>Or copy the URL and open it in your device's browser</li>
                </ol>
                <div className="flex gap-2 pt-1">
                  <Button
                    variant="outline"
                    size="sm"
                    className="h-6 text-xs"
                    onClick={() => {
                      // Open URL in default browser
                      window.open(url, '_blank')
                    }}
                  >
                    Open in Browser
                  </Button>
                </div>
              </div>
            </div>
          ) : (
            <button
              className="w-full rounded-md border border-border bg-muted px-3 py-2 text-xs text-muted-foreground transition-colors hover:text-foreground"
              onClick={handleGenerate}
              disabled={isGenerating}
            >
              {isGenerating ? 'Generating...' : 'Generate QR Code'}
            </button>
          )}
        </div>
      )}
    </div>
  )
}
