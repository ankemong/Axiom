import { useState, useEffect, useCallback } from 'react'
import { getOnboardingStatus, completeOnboarding } from '../../services/ipc/environment_doctor'
import { setConfig, validateProviderKey } from '../../services/ipc/config'
import { Button } from '../ui/button'
import { Input } from '../ui/input'
import { cn } from '../../lib/utils'
import type { OnboardingStatus } from '../../types'

interface StepProps {
  onNext: () => void
  onSkip: () => void
  onFinish: () => void
}

interface WelcomeStepProps extends Pick<StepProps, 'onNext'> {
  onNext: () => void
}

function WelcomeStep({ onNext }: WelcomeStepProps) {
  return (
    <div className="flex flex-col items-center justify-center h-full text-center p-8">
      <h1 className="text-3xl font-bold mb-4">Welcome to Axiom</h1>
      <p className="text-muted-foreground mb-8 max-w-md">
        Your AI-powered coding assistant. Let's get you set up in a few simple steps.
      </p>
      <Button onClick={onNext} size="lg">
        Get Started
      </Button>
    </div>
  )
}

interface ProviderConfig {
  id: string
  label: string
  description: string
  keyLabel: string
  keyHint: string
}

const PROVIDERS: ProviderConfig[] = [
  {
    id: 'anthropic',
    label: 'Anthropic',
    description: 'Claude 3.5 Sonnet and other Claude models',
    keyLabel: 'Anthropic API Key',
    keyHint: 'Get your key at console.anthropic.com',
  },
  {
    id: 'openai',
    label: 'OpenAI',
    description: 'GPT-4o, GPT-4o Mini, and other OpenAI models',
    keyLabel: 'OpenAI API Key',
    keyHint: 'Get your key at platform.openai.com',
  },
]

function ProvidersStep({ onNext, onSkip }: StepProps) {
  const [selectedProvider, setSelectedProvider] = useState<string>('anthropic')
  const [apiKey, setApiKey] = useState('')
  const [isTesting, setIsTesting] = useState(false)
  const [testResult, setTestResult] = useState<'pass' | 'fail' | null>(null)
  const [errorMessage, setErrorMessage] = useState('')

  const handleTestKey = useCallback(async () => {
    if (!apiKey.trim()) return
    setIsTesting(true)
    setTestResult(null)
    setErrorMessage('')
    try {
      const valid = await validateProviderKey(selectedProvider, apiKey.trim())
      setTestResult(valid ? 'pass' : 'fail')
      if (valid) {
        await setConfig(
          selectedProvider === 'openai' ? 'openai_api_key' : 'anthropic_api_key',
          apiKey.trim(),
        )
        await setConfig('model_provider', selectedProvider)
      }
    } catch (err: unknown) {
      setTestResult('fail')
      setErrorMessage(err instanceof Error ? err.message : 'Connection failed')
    } finally {
      setIsTesting(false)
    }
  }, [apiKey, selectedProvider])

  const canContinue = testResult === 'pass'

  return (
    <div className="flex flex-col h-full p-8">
      <div className="mb-6">
        <h2 className="text-2xl font-bold mb-2">Configure AI Provider</h2>
        <p className="text-muted-foreground">Choose your AI provider and enter your API key.</p>
      </div>

      <div className="space-y-4 mb-6">
        {PROVIDERS.map((provider) => (
          <button
            key={provider.id}
            type="button"
            onClick={() => {
              setSelectedProvider(provider.id)
              setTestResult(null)
              setApiKey('')
            }}
            className={cn(
              'w-full text-left p-4 rounded-lg border-2 transition-colors',
              selectedProvider === provider.id
                ? 'border-primary bg-primary/5'
                : 'border-border hover:border-muted-foreground',
            )}
          >
            <div className="font-semibold">{provider.label}</div>
            <div className="text-sm text-muted-foreground">{provider.description}</div>
          </button>
        ))}
      </div>

      <div className="space-y-3 mb-6">
        <label className="text-sm font-medium">
          {PROVIDERS.find((p) => p.id === selectedProvider)?.keyLabel}
        </label>
        <Input
          type="password"
          value={apiKey}
          onChange={(e) => {
            setApiKey(e.target.value)
            setTestResult(null)
          }}
          placeholder="sk-..."
          className="font-mono"
        />
        <p className="text-xs text-muted-foreground">
          {PROVIDERS.find((p) => p.id === selectedProvider)?.keyHint}
        </p>
      </div>

      <Button
        onClick={handleTestKey}
        disabled={!apiKey.trim() || isTesting}
        variant="outline"
        className="mb-4"
      >
        {isTesting ? 'Testing...' : 'Test API Key'}
      </Button>

      {testResult === 'pass' && (
        <p className="text-sm text-green-600 mb-4">API key validated successfully.</p>
      )}
      {testResult === 'fail' && (
        <p className="text-sm text-red-600 mb-4">
          {errorMessage || 'API key validation failed. Please check your key and try again.'}
        </p>
      )}

      <div className="flex-1" />

      <div className="flex justify-between">
        <Button variant="ghost" onClick={onSkip}>
          Skip for now
        </Button>
        <Button onClick={onNext} disabled={!canContinue}>
          Continue
        </Button>
      </div>
    </div>
  )
}

function WorkspaceStep({ onNext, onSkip }: StepProps) {
  const [workspacePath, setWorkspacePath] = useState('')
  const [error, setError] = useState('')

  const handleContinue = async () => {
    if (!workspacePath.trim()) {
      setError('Please enter a workspace path.')
      return
    }
    try {
      await setConfig('workspace_path', workspacePath.trim())
      onNext()
    } catch (err: unknown) {
      setError(err instanceof Error ? err.message : 'Failed to save workspace path.')
    }
  }

  return (
    <div className="flex flex-col h-full p-8">
      <div className="mb-6">
        <h2 className="text-2xl font-bold mb-2">Choose a Workspace</h2>
        <p className="text-muted-foreground">
          Select a folder where Axiom will read and write files.
        </p>
      </div>

      <div className="space-y-3 mb-6">
        <label className="text-sm font-medium">Workspace Path</label>
        <Input
          value={workspacePath}
          onChange={(e) => {
            setWorkspacePath(e.target.value)
            setError('')
          }}
          placeholder="E:\\projects\\my-project"
        />
        <p className="text-xs text-muted-foreground">
          This is the root directory Axiom will use for file operations.
        </p>
      </div>

      {error && <p className="text-sm text-red-600 mb-4">{error}</p>}

      <div className="flex-1" />

      <div className="flex justify-between">
        <Button variant="ghost" onClick={onSkip}>
          Skip for now
        </Button>
        <Button onClick={handleContinue}>Continue</Button>
      </div>
    </div>
  )
}

function CompleteStep({ onFinish }: Pick<StepProps, 'onFinish'>) {
  return (
    <div className="flex flex-col items-center justify-center h-full text-center p-8">
      <div className="text-6xl mb-6">{'\u{1F389}'}</div>
      <h2 className="text-2xl font-bold mb-4">You're All Set!</h2>
      <p className="text-muted-foreground mb-8 max-w-md">
        Axiom is ready to help you code. Let's start building!
      </p>
      <Button onClick={onFinish} size="lg">
        Start Coding
      </Button>
    </div>
  )
}

interface OnboardingFlowProps {
  onComplete?: () => void
}

export function OnboardingFlow({ onComplete }: OnboardingFlowProps) {
  const [currentStep, setCurrentStep] = useState(0)
  const [isLoading, setIsLoading] = useState(true)
  const [_onboardingStatus, _setOnboardingStatus] = useState<OnboardingStatus | null>(null)

  const steps = [
    { id: 'welcome', component: WelcomeStep },
    { id: 'providers', component: ProvidersStep },
    { id: 'workspace', component: WorkspaceStep },
    { id: 'complete', component: CompleteStep },
  ]

  useEffect(() => {
    loadStatus()
  }, [])

  const loadStatus = async () => {
    try {
      const status = await getOnboardingStatus()
      _setOnboardingStatus(status)

      // Skip already-completed steps
      if (status.onboarding_completed) {
        handleFinish()
        return
      }
      if (status.providers_configured && status.workspace_selected) {
        setCurrentStep(3) // Jump to complete
      } else if (status.providers_configured) {
        setCurrentStep(2) // Skip to workspace
      }
    } catch (err: unknown) {
      console.error('Failed to load onboarding status:', err)
    } finally {
      setIsLoading(false)
    }
  }

  const handleNext = () => {
    if (currentStep < steps.length - 1) {
      setCurrentStep(currentStep + 1)
    } else {
      handleFinish()
    }
  }

  const handleSkip = () => {
    if (currentStep < steps.length - 1) {
      setCurrentStep(currentStep + 1)
    }
  }

  const handleFinish = async () => {
    try {
      await completeOnboarding()
      onComplete?.()
    } catch (err: unknown) {
      console.error('Failed to complete onboarding:', err)
      onComplete?.()
    }
  }

  if (isLoading) {
    return (
      <div className="flex items-center justify-center h-full">
        <div className="text-muted-foreground">Loading...</div>
      </div>
    )
  }

  const StepComponent = steps[currentStep].component as React.ComponentType<StepProps>

  return (
    <div className="h-full bg-background">
      <div className="flex items-center justify-center gap-2 p-4">
        {steps.map((step, index) => (
          <div
            key={step.id}
            className={cn(
              'w-2 h-2 rounded-full transition-colors',
              index <= currentStep ? 'bg-primary' : 'bg-muted',
            )}
          />
        ))}
      </div>

      <div className="h-[calc(100%-64px)]">
        <StepComponent onNext={handleNext} onSkip={handleSkip} onFinish={handleFinish} />
      </div>
    </div>
  )
}
