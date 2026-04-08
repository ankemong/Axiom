import { useState, useEffect } from 'react'
import { runEnvironmentChecks } from '../../services/ipc/environment_doctor'
import { Button } from '../ui/button'
import { cn } from '../../lib/utils'
import type { EnvironmentCheck, CheckStatus } from '../../types'

function getStatusColor(status: CheckStatus) {
  switch (status) {
    case 'Pass':
      return 'text-green-500 bg-green-50 dark:bg-green-900/20'
    case 'Warning':
      return 'text-yellow-500 bg-yellow-50 dark:bg-yellow-900/20'
    case 'Fail':
      return 'text-red-500 bg-red-50 dark:bg-red-900/20'
    case 'Skipped':
      return 'text-gray-500 bg-gray-50 dark:bg-gray-900/20'
  }
}

function getStatusIcon(status: CheckStatus) {
  switch (status) {
    case 'Pass':
      return '✓'
    case 'Warning':
      return '⚠'
    case 'Fail':
      return '✗'
    case 'Skipped':
      return '—'
  }
}

function CheckItem({ check }: { check: EnvironmentCheck }) {
  return (
    <div className="border rounded-lg p-4">
      <div className="flex items-start gap-3">
        <span className={cn(
          'w-6 h-6 flex items-center justify-center rounded-full text-sm font-bold',
          getStatusColor(check.status)
        )}>
          {getStatusIcon(check.status)}
        </span>
        <div className="flex-1">
          <div className="flex items-center gap-2 mb-1">
            <h4 className="font-medium">{check.name}</h4>
          </div>
          <p className="text-sm text-muted-foreground mb-2">
            {check.description}
          </p>
          {check.message && (
            <p className="text-sm mb-1">{check.message}</p>
          )}
          {check.fix_hint && (
            <p className="text-sm text-blue-600 dark:text-blue-400">
              💡 {check.fix_hint}
            </p>
          )}
        </div>
      </div>
    </div>
  )
}

export function EnvironmentDoctor() {
  const [report, setReport] = useState<any>(null)
  const [isLoading, setIsLoading] = useState(true)

  const loadChecks = async () => {
    try {
      setIsLoading(true)
      const data = await runEnvironmentChecks()
      setReport(data)
    } catch (e) {
      console.error('Failed to run environment checks:', e)
    } finally {
      setIsLoading(false)
    }
  }

  useEffect(() => {
    loadChecks()
  }, [])

  const getOverallStatusText = () => {
    if (!report) return ''
    switch (report.overall_status) {
      case 'Pass':
        return 'All checks passed'
      case 'Warning':
        return 'Some warnings found'
      case 'Fail':
        return 'Some checks failed'
      case 'Skipped':
        return 'Some checks skipped'
      default:
        return ''
    }
  }

  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h3 className="text-sm font-medium text-muted-foreground">Environment Doctor</h3>
          {report && (
            <p className={cn(
              'text-sm mt-1',
              report.overall_status === 'Pass' ? 'text-green-600 dark:text-green-400' :
              report.overall_status === 'Warning' ? 'text-yellow-600 dark:text-yellow-400' :
              'text-red-600 dark:text-red-400'
            )}>
              {getOverallStatusText()}
            </p>
          )}
        </div>
        <Button onClick={loadChecks} disabled={isLoading}>
          {isLoading ? 'Checking...' : 'Recheck'}
        </Button>
      </div>

      {isLoading ? (
        <div className="text-center py-8 text-muted-foreground">
          Running environment checks...
        </div>
      ) : !report ? (
        <div className="text-center py-8 text-muted-foreground">
          Failed to load environment checks.
        </div>
      ) : (
        <div className="space-y-3">
          {report.checks.map((check: EnvironmentCheck) => (
            <CheckItem key={check.id} check={check} />
          ))}
        </div>
      )}
    </div>
  )
}
