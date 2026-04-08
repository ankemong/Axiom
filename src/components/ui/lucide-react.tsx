import { forwardRef } from 'react'
import { cn } from '../../lib/utils'

const LucideIcon = forwardRef<SVGSVGElement, React.SVGProps<SVGSVGElement> & { size?: number }>(
  ({ className, size = 24, ...props }, ref) => (
    <svg
      ref={ref}
      width={size}
      height={size}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="2"
      strokeLinecap="round"
      strokeLinejoin="round"
      className={cn('lucide', className)}
      {...props}
    />
  )
)

LucideIcon.displayName = 'LucideIcon'

export const Folder = (props: React.SVGProps<SVGSVGElement> & { size?: number }) => (
  <LucideIcon {...props}>
    <path d="M4 7V4h16v3" />
    <path d="M9 20h6" />
    <path d="M12 4v16" />
  </LucideIcon>
)

export const Clock = (props: React.SVGProps<SVGSVGElement> & { size?: number }) => (
  <LucideIcon {...props}>
    <circle cx="12" cy="12" r="10" />
    <polyline points="12 6 12 12 16 14" />
  </LucideIcon>
)

export const Plus = (props: React.SVGProps<SVGSVGElement> & { size?: number }) => (
  <LucideIcon {...props}>
    <path d="M12 5v14M5 12h14" />
  </LucideIcon>
)

export const User = (props: React.SVGProps<SVGSVGElement> & { size?: number }) => (
  <LucideIcon {...props}>
    <path d="M20 21v-2a4 4 0 0 0-4-4H8a4 4 0 0 0-4 4v2" />
    <circle cx="12" cy="7" r="4" />
  </LucideIcon>
)

export const ChevronDown = (props: React.SVGProps<SVGSVGElement> & { size?: number }) => (
  <LucideIcon {...props}>
    <path d="M6 9l6 6 6-6" />
  </LucideIcon>
)

export const Shield = (props: React.SVGProps<SVGSVGElement> & { size?: number }) => (
  <LucideIcon {...props}>
    <path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z" />
  </LucideIcon>
)

export const ArrowUp = (props: React.SVGProps<SVGSVGElement> & { size?: number }) => (
  <LucideIcon {...props}>
    <path d="M5 12h14M12 5l7 7-7 7" />
  </LucideIcon>
)

export const Sparkles = (props: React.SVGProps<SVGSVGElement> & { size?: number }) => (
  <LucideIcon {...props}>
    <path d="M12 3l1.912 5.813a2 2 0 0 0 1.272 1.272L21 12l-5.813 1.912a2 2 0 0 0-1.272 1.272L12 21l-1.912-5.813a2 2 0 0 0-1.272-1.272L3 12l5.813-1.912a2 2 0 0 0 1.272-1.272L12 3z" />
    <path d="M5 3v4" />
    <path d="M9 5H5" />
    <path d="M19 17v4" />
    <path d="M15 19h4" />
  </LucideIcon>
)

export const LayoutGrid = (props: React.SVGProps<SVGSVGElement> & { size?: number }) => (
  <LucideIcon {...props}>
    <rect x="3" y="3" width="7" height="7" />
    <rect x="14" y="3" width="7" height="7" />
    <rect x="14" y="14" width="7" height="7" />
    <rect x="3" y="14" width="7" height="7" />
  </LucideIcon>
)

export const ArrowLeft = (props: React.SVGProps<SVGSVGElement> & { size?: number }) => (
  <LucideIcon {...props}>
    <path d="M19 12H5M12 19l-7-7 7-7" />
  </LucideIcon>
)

export const ArrowRight = (props: React.SVGProps<SVGSVGElement> & { size?: number }) => (
  <LucideIcon {...props}>
    <path d="M5 12h14M12 5l7 7-7 7" />
  </LucideIcon>
)

export const Search = (props: React.SVGProps<SVGSVGElement> & { size?: number }) => (
  <LucideIcon {...props}>
    <circle cx="11" cy="11" r="8" />
    <path d="M21 21l-4.35-4.35" />
  </LucideIcon>
)

export const Bell = (props: React.SVGProps<SVGSVGElement> & { size?: number }) => (
  <LucideIcon {...props}>
    <path d="M18 8A6 6 0 0 0 6 8c0 7-3 9-3 9h18s-3-2-3-9" />
    <path d="M13.73 21a2 2 0 0 1-3.46 0" />
  </LucideIcon>
)

export const Minus = (props: React.SVGProps<SVGSVGElement> & { size?: number }) => (
  <LucideIcon {...props}>
    <path d="M5 12h14" />
  </LucideIcon>
)

export const Square = (props: React.SVGProps<SVGSVGElement> & { size?: number }) => (
  <LucideIcon {...props}>
    <rect x="3" y="3" width="18" height="18" rx="2" />
  </LucideIcon>
)

export const X = (props: React.SVGProps<SVGSVGElement> & { size?: number }) => (
  <LucideIcon {...props}>
    <path d="M18 6 6 18M6 6l12 12" />
  </LucideIcon>
)

export const Settings = (props: React.SVGProps<SVGSVGElement> & { size?: number }) => (
  <LucideIcon {...props}>
    <path d="M12.22 2h-.44a2 2 0 0 0-2 2v.18a2 2 0 0 1-1 1.73l-.43.25a2 2 0 0 1-2 0l-.15-.08a2 2 0 0 0-2.73.73l-.22.38a2 2 0 0 0 .73 2.73l.15.1a2 2 0 0 1 1 1.72v.51a2 2 0 0 1-1 1.74l-.15.09a2 2 0 0 0-.73 2.73l.22.38a2 2 0 0 0 2.73.73l.15-.08a2 2 0 0 1 2 0l.43.25a2 2 0 0 1 1 1.73V20a2 2 0 0 0 2 2h.44a2 2 0 0 0 2-2v-.18a2 2 0 0 1 1-1.73l.43-.25a2 2 0 0 1 2 0l.15.08a2 2 0 0 0 2.73-.73l.22-.39a2 2 0 0 0-.73-2.73l-.15-.08a2 2 0 0 1-1-1.74v-.5a2 2 0 0 1 1-1.74l.15-.09a2 2 0 0 0 .73-2.73l-.22-.38a2 2 0 0 0-2.73-.73l-.15.08a2 2 0 0 1-2 0l-.43-.25a2 2 0 0 1-1-1.73V4a2 2 0 0 0-2-2z" />
    <circle cx="12" cy="12" r="3" />
  </LucideIcon>
)

export const HelpCircle = (props: React.SVGProps<SVGSVGElement> & { size?: number }) => (
  <LucideIcon {...props}>
    <circle cx="12" cy="12" r="10" />
    <path d="M9.09 9a3 3 0 0 1 5.83 1c0 2-3 3-3 3" />
    <path d="M12 17h.01" />
  </LucideIcon>
)

export const FileText = (props: React.SVGProps<SVGSVGElement> & { size?: number }) => (
  <LucideIcon {...props}>
    <path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z" />
    <polyline points="14 2 14 8 20 8" />
    <line x1="16" y1="13" x2="8" y2="13" />
    <line x1="16" y1="17" x2="8" y2="17" />
    <polyline points="10 9 9 9 8 9" />
  </LucideIcon>
)

export const MessageSquare = (props: React.SVGProps<SVGSVGElement> & { size?: number }) => (
  <LucideIcon {...props}>
    <path d="M21 15a2 2 0 0 1-2 2H7l-4 4V5a2 2 0 0 1 2-2h14a2 2 0 0 1 2 2z" />
  </LucideIcon>
)

export const Code = (props: React.SVGProps<SVGSVGElement> & { size?: number }) => (
  <LucideIcon {...props}>
    <polyline points="16 18 22 12 16 6" />
    <polyline points="8 6 2 12 8 18" />
  </LucideIcon>
)

export const PanelLeft = (props: React.SVGProps<SVGSVGElement> & { size?: number }) => (
  <LucideIcon {...props}>
    <rect x="3" y="3" width="18" height="18" rx="2" ry="2" />
    <line x1="9" y1="3" x2="9" y2="21" />
  </LucideIcon>
)

export const PanelRight = (props: React.SVGProps<SVGSVGElement> & { size?: number }) => (
  <LucideIcon {...props}>
    <rect x="3" y="3" width="18" height="18" rx="2" ry="2" />
    <line x1="15" y1="3" x2="15" y2="21" />
  </LucideIcon>
)

export const Maximize = (props: React.SVGProps<SVGSVGElement> & { size?: number }) => (
  <LucideIcon {...props}>
    <path d="M8 3H5a2 2 0 0 0-2 2v3m18 0V5a2 2 0 0 0-2-2h-3m0 18h3a2 2 0 0 0 2-2v-3M3 16v3a2 2 0 0 0 2 2h3" />
  </LucideIcon>
)

export const Minimize = (props: React.SVGProps<SVGSVGElement> & { size?: number }) => (
  <LucideIcon {...props}>
    <path d="M8 3v3a2 2 0 0 1-2 2H3m18 0h-3a2 2 0 0 1-2-2V3m0 18v-3a2 2 0 0 1 2-2h3M3 16h3a2 2 0 0 1 2 2v3" />
  </LucideIcon>
)

export const Filter = (props: React.SVGProps<SVGSVGElement> & { size?: number }) => (
  <LucideIcon {...props}>
    <polygon points="22 3 2 3 10 12.46 10 19 14 21 14 12.46 22 3" />
  </LucideIcon>
)

export const MoreVertical = (props: React.SVGProps<SVGSVGElement> & { size?: number }) => (
  <LucideIcon {...props}>
    <circle cx="12" cy="12" r="1" />
    <circle cx="12" cy="5" r="1" />
    <circle cx="12" cy="19" r="1" />
  </LucideIcon>
)

export const Mic = (props: React.SVGProps<SVGSVGElement> & { size?: number }) => (
  <LucideIcon {...props}>
    <path d="M12 1a3 3 0 0 0-3 3v8a3 3 0 0 0 6 0V4a3 3 0 0 0-3-3z" />
    <path d="M19 10v2a7 7 0 0 1-14 0v-2" />
    <line x1="12" y1="19" x2="12" y2="23" />
    <line x1="8" y1="23" x2="16" y2="23" />
  </LucideIcon>
)

export const Send = (props: React.SVGProps<SVGSVGElement> & { size?: number }) => (
  <LucideIcon {...props}>
    <line x1="22" y1="2" x2="11" y2="13" />
    <polygon points="22 2 15 22 11 13 2 9 22 2" />
  </LucideIcon>
)

export const Globe = (props: React.SVGProps<SVGSVGElement> & { size?: number }) => (
  <LucideIcon {...props}>
    <circle cx="12" cy="12" r="10" />
    <line x1="2" y1="12" x2="22" y2="12" />
    <path d="M12 2a15.3 15.3 0 0 1 4 10 15.3 15.3 0 0 1-4 10 15.3 15.3 0 0 1-4-10 15.3 15.3 0 0 1 4-10z" />
  </LucideIcon>
)

export const Paperclip = (props: React.SVGProps<SVGSVGElement> & { size?: number }) => (
  <LucideIcon {...props}>
    <path d="M21.44 11.05l-9.19 9.19a6 6 0 0 1-8.49-8.49l9.19-9.19a4 4 0 0 1 5.66 5.66l-9.2 9.19a2 2 0 0 1-2.83-2.83l8.49-8.48" />
  </LucideIcon>
)

export const Grid = (props: React.SVGProps<SVGSVGElement> & { size?: number }) => (
  <LucideIcon {...props}>
    <rect x="3" y="3" width="7" height="7" />
    <rect x="14" y="3" width="7" height="7" />
    <rect x="14" y="14" width="7" height="7" />
    <rect x="3" y="14" width="7" height="7" />
  </LucideIcon>
)

export { LucideIcon }
