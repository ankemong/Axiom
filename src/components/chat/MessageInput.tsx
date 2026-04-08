import { useState, useRef, useCallback, useEffect } from 'react'
import { Button } from '../ui/button'
import { cn } from '../../lib/utils'
import { ReferenceChip } from './ReferenceChip'
import { ReferenceAutocomplete } from './ReferenceAutocomplete'
import {
  findReferenceSuggestions,
  type ReferenceMatch,
  type ResolvedReference,
} from '../../services/referenceResolver'
import { useSessionStore } from '../../stores/sessionStore'

interface MessageInputProps {
  onSend: (content: string, references: ResolvedReference[]) => void
  disabled?: boolean
}

export function MessageInput({ onSend, disabled }: MessageInputProps) {
  const [value, setValue] = useState('')
  const [references, setReferences] = useState<ResolvedReference[]>([])
  const [suggestions, setSuggestions] = useState<ReferenceMatch[]>([])
  const [showAutocomplete, setShowAutocomplete] = useState(false)
  const [selectedIndex, setSelectedIndex] = useState(0)
  const [autocompletePos, setAutocompletePos] = useState({ top: 0, left: 0 })
  const textareaRef = useRef<HTMLTextAreaElement>(null)
  const { sessions, activeSessionId } = useSessionStore()

  const activeSession = sessions.find((s) => s.id === activeSessionId)
  const workspacePath = activeSession?.workspace_path || ''

  // Fetch suggestions when typing @
  const handleInput = useCallback(
    async (e: React.ChangeEvent<HTMLTextAreaElement>) => {
      const val = e.target.value
      setValue(val)

      // Auto-resize textarea
      const textarea = e.target
      textarea.style.height = 'auto'
      textarea.style.height = `${Math.min(textarea.scrollHeight, 200)}px`

      // Check for @ trigger
      const cursorPos = textarea.selectionStart
      const textBeforeCursor = val.slice(0, cursorPos)
      const atMatch = textBeforeCursor.match(/@([a-zA-Z0-9_./\\-]*)$/)

      if (atMatch && workspacePath) {
        const query = atMatch[1]
        const results = await findReferenceSuggestions(query, workspacePath)
        setSuggestions(results)
        setShowAutocomplete(results.length > 0)
        setSelectedIndex(0)

        // Calculate position
        const textareaRect = textarea.getBoundingClientRect()
        setAutocompletePos({
          top: textareaRect.bottom + 4,
          left: textareaRect.left,
        })
      } else {
        setShowAutocomplete(false)
        setSuggestions([])
      }
    },
    [workspacePath],
  )

  const handleSelectSuggestion = useCallback(
    (match: ReferenceMatch) => {
      const textarea = textareaRef.current
      if (!textarea) return

      const cursorPos = textarea.selectionStart
      const textBeforeCursor = value.slice(0, cursorPos)
      const atMatch = textBeforeCursor.match(/@([a-zA-Z0-9_./\\-]*)$/)

      if (atMatch) {
        const beforeAt = value.slice(0, cursorPos - atMatch[0].length)
        const afterAt = value.slice(cursorPos)
        const newValue = `${beforeAt}@${match.name} ${afterAt}`
        setValue(newValue)

        // Add to references
        setReferences((prev) => {
          if (prev.find((r) => r.path === match.path)) return prev
          return [
            ...prev,
            {
              type: match.type,
              path: match.path,
              name: match.name,
            },
          ]
        })

        setShowAutocomplete(false)
        setSuggestions([])

        // Refocus and set cursor
        setTimeout(() => {
          textarea.focus()
          const newCursorPos = beforeAt.length + match.name.length + 2
          textarea.setSelectionRange(newCursorPos, newCursorPos)
        }, 0)
      }
    },
    [value],
  )

  const handleKeyDown = useCallback(
    (e: React.KeyboardEvent) => {
      if (showAutocomplete && suggestions.length > 0) {
        if (e.key === 'ArrowDown') {
          e.preventDefault()
          setSelectedIndex((prev) => (prev + 1) % suggestions.length)
          return
        }
        if (e.key === 'ArrowUp') {
          e.preventDefault()
          setSelectedIndex((prev) => (prev - 1 + suggestions.length) % suggestions.length)
          return
        }
        if (e.key === 'Enter' || e.key === 'Tab') {
          e.preventDefault()
          handleSelectSuggestion(suggestions[selectedIndex])
          return
        }
        if (e.key === 'Escape') {
          setShowAutocomplete(false)
          return
        }
      }

      if (e.key === 'Enter' && !e.shiftKey) {
        e.preventDefault()
        handleSubmit()
      }
    },
    [showAutocomplete, suggestions, selectedIndex, handleSelectSuggestion],
  )

  const handleSubmit = () => {
    if (value.trim() && !disabled) {
      onSend(value.trim(), references)
      setValue('')
      setReferences([])
      if (textareaRef.current) {
        textareaRef.current.style.height = 'auto'
      }
    }
  }

  const removeReference = (index: number) => {
    setReferences((prev) => prev.filter((_, i) => i !== index))
  }

  // Close autocomplete on outside click
  useEffect(() => {
    if (!showAutocomplete) return
    const handler = () => setShowAutocomplete(false)
    document.addEventListener('click', handler)
    return () => document.removeEventListener('click', handler)
  }, [showAutocomplete])

  return (
    <div className="relative p-4">
      {/* Reference chips */}
      {references.length > 0 && (
        <div className="mb-2 flex flex-wrap gap-1.5">
          {references.map((ref, index) => (
            <ReferenceChip
              key={ref.path}
              name={ref.name}
              type={ref.type}
              onRemove={() => removeReference(index)}
            />
          ))}
        </div>
      )}

      <div className="flex items-end gap-2">
        <textarea
          ref={textareaRef}
          value={value}
          onChange={handleInput}
          onKeyDown={handleKeyDown}
          placeholder="输入消息... 使用 @ 引用文件或目录"
          disabled={disabled}
          rows={1}
          className={cn(
            'flex min-h-[40px] max-h-[200px] w-full resize-none rounded-md border border-input',
            'bg-background px-3 py-2 text-sm ring-offset-background',
            'placeholder:text-muted-foreground',
            'focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring',
            'disabled:cursor-not-allowed disabled:opacity-50',
          )}
        />
        <Button onClick={handleSubmit} disabled={disabled || !value.trim()} className="shrink-0">
          发送
        </Button>
      </div>

      {/* Autocomplete dropdown */}
      {showAutocomplete && (
        <ReferenceAutocomplete
          suggestions={suggestions}
          selectedIndex={selectedIndex}
          onSelect={handleSelectSuggestion}
          position={autocompletePos}
        />
      )}
    </div>
  )
}
