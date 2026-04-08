import { useState, useEffect } from 'react'
import { getProviderHealth, checkProviderHealth } from '../../services/ipc/providerHealth'
import { Button } from '../ui/button'
import { cn } from '../../lib/utils'
import type { ProviderHealth as ProviderHealthType, ProviderStatus } from '../../types'

function getStatusColor(status: ProviderStatus) {
  switch (status) {
    case 'Healthy':
      return 'text-green-500 bg-green-50 dark:bg-green-900/20'
    case 'Degraded':
      return 'text-yellow-500 bg-yellow-50 dark:bg-yellow-900/20'
    case 'Error':
      return 'text-red-500 bg-red-50 dark:bg-red-900/20'
    case 'Unknown':
    default:
      return 'text-gray-500 bg-gray-50 dark:bg-gray-900/20'
  }
}

function getStatusIcon(status: ProviderStatus) {
  switch (status) {
    case 'Healthy':
      return '✓'
    case 'Degraded':
      return '⚠'
    case 'Error':
      return '✗'
    case 'Unknown':
    default:
      return '?'
  }
}

export function ProviderHealth() {
  const [health, setHealth] = useState<ProviderHealthType | null>(null)
  const [isLoading, setIsLoading] = useState(true)
  const [isChecking, setIsChecking] = useState(false)

  const loadHealth = async () => {
    try {
      setIsLoading(true)
      const data = await getProviderHealth()
      setHealth(data)
    } catch (e) {
      console.error('Failed to load provider health:', e)
    } finally {
      setIsLoading(false)
    }
  }

  const handleCheckHealth = async () => {
    if (!health) return
    try {
      setIsChecking(true)
      const result = await checkProviderHealth({ provider_name: health.provider_name })
      if (result.success) {
        await loadHealth()
      }
    } catch (e) {
      console.error('Failed to check provider health:', e)
    } finally {
      setIsChecking(false)
    }
  }

  useEffect(() => {
    loadHealth()
  }, [])

  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h3 className="text-sm font-medium text-muted-foreground">Provider Health</h3>
        </div>
        <Button onClick={handleCheckHealth} disabled={isLoading || isChecking || !health}>
          {isChecking ? 'Checking...' : 'Check Health'}
        </Button>
      </div>

      {isLoading ? (
        <div className="text-center py-8 text-muted-foreground">
          Loading...
        </div>
      ) : !health ? (
        <div className="text-center py-8 text-muted-foreground">
          No provider configured.
        </div>
      ) : (
        <div className="space-y-4">
          <div className="border rounded-lg p-4">
            <div className="flex items-center gap-3 mb-4">
              <span className={cn(
                'w-8 h-8 flex items-center justify-center rounded-full text-lg font-bold',
                getStatusColor(health.status)
              )}>
                {getStatusIcon(health.status)}
              </span>
              <div>
                <h4 className="font-medium capitalize">{health.provider_name}</h4>
                <p className="text-sm text-muted-foreground">
                  Status: {health.status}
                </p>
              </div>
            </div>

            {health.last_connected && (
              <p className="text-sm text-muted-foreground mb-2">
                Last connected: {new Date(health.last_connected).toLocaleString()}
              </p>
            )}

            {health.selected_model && (
              <p className="text-sm mb-2">
                Selected model: <span className="font-medium">{health.selected_model}</span>
              </p>
            )}

            {health.available_models.length > 0 && (
              <div className="mt-4">
                <p className="text-sm font-medium mb-2">Available models:</p>
                <div className="flex flex-wrap gap-2">
                  {health.available_models.map((model) => (
                    <span
                      key={model}
                      className="px-2 py-1 text-xs rounded bg-muted"
                    >
                      {model}
                    </span>
                  ))}
                </div>
              </div>
            )}

            {health.last_error && (
              <div className="mt-4 p-3 bg-red-50 dark:bg-red-900/20 rounded-lg">
                <p className="text-sm font-medium text-red-600 dark:text-red-400 mb-1">
                  Last Error:
                </p>
                <p className="text-sm text-red-600 dark:text-red-400">
                  {health.last_error.message}
                </p>
                <p className="text-xs text-red-500 dark:text-red-300 mt-1">
                  {new Date(health.last_error.timestamp).toLocaleString()}
                </p>
              </div>
            )}

            {health.recent_errors.length > 0 && (
              <div className="mt-4">
                <p className="text-sm font-medium mb-2">Recent Errors:</p>
                <div className="space-y-2">
                  {health.recent_errors.slice(0, 3).map((error, index) => (
                    <div key={index} className="p-2 bg-red-50 dark:bg-red-900/20 rounded text-sm">
                      <p className="text-red-600 dark:text-red-400">{error.message}</p>
                      <p className="text-xs text-red-500 dark:text-red-300">
                        {new Date(error.timestamp).toLocaleString()}
                      </p>
                    </div>
                  ))}
                </div>
              </div>
            )}
          </div>
        </div>
      )}
    </div>
  )
}
