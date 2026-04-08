import { useCallback, useRef, useState } from 'react'
import { useUiStore } from '../../stores/uiStore'
import { cn } from '../../lib/utils'

interface PanelResizerProps {
  /** Which panel edge this resizer controls */
  side: 'left' | 'right'
  /** Default width when double-clicked */
  defaultWidth: number
  /** Minimum width in pixels */
  minWidth: number
  /** Maximum width in pixels */
  maxWidth: number
}

export function PanelResizer({ side, defaultWidth, minWidth, maxWidth }: PanelResizerProps) {
  const [isDragging, setIsDragging] = useState(false)
  const startXRef = useRef(0)
  const startWidthRef = useRef(0)

  const { leftPanelWidth, rightPanelWidth, setLeftPanelWidth, setRightPanelWidth } = useUiStore()

  const handleMouseDown = useCallback(
    (e: React.MouseEvent) => {
      e.preventDefault()
      setIsDragging(true)
      startXRef.current = e.clientX
      startWidthRef.current = side === 'left' ? leftPanelWidth : rightPanelWidth

      const handleMouseMove = (ev: MouseEvent) => {
        const dx = ev.clientX - startXRef.current
        const newWidth = side === 'left' ? startWidthRef.current + dx : startWidthRef.current - dx

        const clampedWidth = Math.max(minWidth, Math.min(maxWidth, newWidth))

        if (side === 'left') {
          setLeftPanelWidth(clampedWidth)
        } else {
          setRightPanelWidth(clampedWidth)
        }
      }

      const handleMouseUp = () => {
        setIsDragging(false)
        window.removeEventListener('mousemove', handleMouseMove)
        window.removeEventListener('mouseup', handleMouseUp)
      }

      window.addEventListener('mousemove', handleMouseMove)
      window.addEventListener('mouseup', handleMouseUp)
    },
    [
      side,
      leftPanelWidth,
      rightPanelWidth,
      minWidth,
      maxWidth,
      setLeftPanelWidth,
      setRightPanelWidth,
    ],
  )

  const handleDoubleClick = useCallback(() => {
    if (side === 'left') {
      setLeftPanelWidth(defaultWidth)
    } else {
      setRightPanelWidth(defaultWidth)
    }
  }, [side, defaultWidth, setLeftPanelWidth, setRightPanelWidth])

  return (
    <div
      className={cn(
        'w-1 cursor-col-resize shrink-0 transition-colors relative',
        isDragging ? 'bg-primary/50' : 'bg-transparent hover:bg-primary/30',
      )}
      onMouseDown={handleMouseDown}
      onDoubleClick={handleDoubleClick}
      role="separator"
      aria-orientation="vertical"
      aria-label={`调整${side === 'left' ? '左侧' : '右侧'}面板宽度`}
    >
      {/* Visual grip line */}
      <div
        className={cn(
          'absolute inset-y-0 left-1/2 w-px -translate-x-1/2',
          isDragging ? 'bg-primary' : 'bg-transparent',
        )}
      />
    </div>
  )
}
