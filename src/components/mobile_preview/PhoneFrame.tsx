import type { ComponentPropsWithoutRef } from 'react'
import { forwardRef } from 'react'
import { cn } from '../../lib/utils'

interface PhoneFrameProps extends ComponentPropsWithoutRef<'div'> {
  orientation?: 'portrait' | 'landscape'
  device?: 'iphone' | 'android'
}

export const PhoneFrame = forwardRef<HTMLDivElement, PhoneFrameProps>(
  ({ className, orientation = 'portrait', device = 'iphone', children, ...props }, ref) => {
    const isLandscape = orientation === 'landscape'

    return (
      <div
        ref={ref}
        className={cn(
          'relative mx-auto rounded-3xl border-4 border-gray-800 bg-gray-900 shadow-2xl overflow-hidden',
          isLandscape ? 'aspect-[16/9] w-full max-w-lg' : 'aspect-[9/19.5] w-72',
          device === 'android' && 'rounded-2xl',
          className,
        )}
        {...props}
      >
        {/* Notch */}
        {device === 'iphone' && !isLandscape && (
          <div className="absolute top-0 left-1/2 z-10 h-6 w-32 -translate-x-1/2 rounded-b-2xl bg-gray-800" />
        )}

        {/* Screen */}
        <div className="h-full w-full overflow-hidden rounded-2xl bg-white">{children}</div>

        {/* Status bar */}
        <div className="pointer-events-none absolute inset-x-0 top-0 z-20 flex h-6 items-center justify-between px-4 text-[10px] text-white">
          <span>9:41</span>
          <div className="flex items-center gap-1">
            <span>●●●●</span>
            <span>🔋</span>
          </div>
        </div>
      </div>
    )
  },
)
PhoneFrame.displayName = 'PhoneFrame'
