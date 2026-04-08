import { usePreviewContext } from '../../contexts/PreviewContext'
import { Button } from '../ui/button'
import { cn } from '../../lib/utils'

interface AssistantPreviewSuggestionsProps {
  className?: string
}

export function AssistantPreviewSuggestions({ className }: AssistantPreviewSuggestionsProps) {
  const { quickActions, previewState, lastError, projectStatus } = usePreviewContext()

  if (quickActions.length === 0) return null

  return (
    <div className={cn('space-y-3 rounded-lg border border-border bg-card p-3', className)}>
      {/* Context header */}
      <div className="text-xs text-muted-foreground">
        {previewState === 'idle' && 'No active preview session.'}
        {previewState === 'starting' && 'Preview is starting...'}
        {previewState === 'building' && 'Building your app...'}
        {previewState === 'ready' && 'Preview is ready!'}
        {previewState === 'error' && 'Preview encountered an error.'}
      </div>

      {/* Error message */}
      {lastError && (
        <div className="rounded-md border border-red-500/30 bg-red-500/10 px-3 py-2 text-xs text-red-400">
          {lastError}
        </div>
      )}

      {/* Project status */}
      {projectStatus && projectStatus.type === 'expo_missing_deps' && (
        <div className="rounded-md border border-yellow-500/30 bg-yellow-500/10 px-3 py-2 text-xs text-yellow-400">
          Missing dependencies: {projectStatus.missing?.join(', ')}
        </div>
      )}

      {/* Quick actions */}
      <div className="flex flex-wrap gap-2">
        {quickActions
          .sort((a, b) => {
            const priorityOrder = { high: 0, medium: 1, low: 2 }
            return priorityOrder[a.priority] - priorityOrder[b.priority]
          })
          .map((action) => (
            <Button
              key={action.action}
              variant="outline"
              size="sm"
              className="text-xs"
              onClick={() => {
                // TODO: Dispatch action to agent runtime
                console.log('Quick action:', action.action)
              }}
            >
              <span className="mr-1">{action.icon}</span>
              {action.label}
            </Button>
          ))}
      </div>
    </div>
  )
}
