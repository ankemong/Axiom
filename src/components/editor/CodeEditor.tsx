import { useCallback, useEffect, useState, useRef } from 'react'
import { useEditorStore } from '../../stores/editorStore'
import { useSessionStore } from '../../stores/sessionStore'
import { usePreviewStore } from '../../stores/previewStore'
import { useRuntimeStore } from '../../stores/runtimeStore'
import { readFile, writeFile } from '../../services/ipc/file'
import { restartPreview } from '../../services/ipc/mobile_preview'
import { DiffOverlay } from './DiffOverlay'
import { DiagnosticsPanel } from './DiagnosticsPanel'
import type { PendingPatch } from '../../stores/editorStore'

let Editor: any = null
let Monaco: any = null
let editorTypes: any = null

try {
  const monacoReact = require('@monaco-editor/react')
  Editor = monacoReact.Editor
  Monaco = monacoReact.Monaco
  editorTypes = require('monaco-editor')
} catch (e) {
  console.warn('Monaco Editor not available, using fallback:', e)
}

export function CodeEditor() {
  const {
    openFiles,
    activeFilePath,
    updateContent,
    loadFile,
    saveFile,
    diagnostics,
  } = useEditorStore()
  const { sessions, activeSessionId } = useSessionStore()
  const { session: previewSession } = usePreviewStore()
  const runtimeDiagnostics = useRuntimeStore((s) => s.diagnostics)
  const [editorValue, setEditorValue] = useState('')
  const [showDiagnostics, setShowDiagnostics] = useState(false)
  const [pendingPatchesList, setPendingPatchesList] = useState<PendingPatch[]>([])
  const [monacoError, setMonacoError] = useState(false)
  const editorRef = useRef<any>(null)
  const monacoRef = useRef<any>(null)

  const activeSession = sessions.find((s) => s.id === activeSessionId)
  const workspacePath = activeSession?.workspace_path || ''

  const activeFile = openFiles.find((f) => f.path === activeFilePath)
  const fileDiagnostics = diagnostics.get(activeFilePath || '') || []

  // Get pending patches from active file
  useEffect(() => {
    if (activeFile) {
      setPendingPatchesList(activeFile.pendingPatches || [])
    } else {
      setPendingPatchesList([])
    }
  }, [activeFile])

  // Load file content when active file changes
  useEffect(() => {
    if (!activeFile || !workspacePath) return
    if (activeFile.content || activeFile.isLoading) return

    const loadContent = async () => {
      try {
        const result = await readFile(activeFile.path, workspacePath)
        loadFile(activeFile.path, result.content)
        setEditorValue(result.content)
      } catch (e) {
        console.error('Failed to read file:', e)
      }
    }
    loadContent()
  }, [activeFile?.path, workspacePath, loadFile])

  // Sync editor value when active file changes
  useEffect(() => {
    if (activeFile) {
      setEditorValue(activeFile.content)
    }
  }, [activeFilePath])

  // Update markers when diagnostics change
  useEffect(() => {
    if (!editorRef.current || !monacoRef.current || !activeFilePath) return

    const model = editorRef.current.getModel()
    if (!model) return

    const monaco = monacoRef.current
    const markers = fileDiagnostics.map((d) => diagnosticToMarker(d))

    // Also add runtime diagnostics for this file
    const runtimeMarkers = runtimeDiagnostics
      .filter((d) => d.category === activeFilePath)
      .map((d) => ({
        severity: d.severity === 'error' ? 8 : d.severity === 'warning' ? 4 : 2,
        message: d.message,
        startLineNumber: 1,
        startColumn: 1,
        endLineNumber: 1,
        endColumn: 1,
        source: 'runtime',
      }))

    monaco.editor.setModelMarkers(model, 'axiom', [...markers, ...runtimeMarkers])
  }, [fileDiagnostics, runtimeDiagnostics, activeFilePath])

  const handleEditorChange = useCallback(
    (value: string | undefined) => {
      if (value !== undefined && activeFilePath) {
        setEditorValue(value)
        updateContent(activeFilePath, value)
      }
    },
    [activeFilePath, updateContent],
  )

  const handleSave = useCallback(async () => {
    if (!activeFilePath || !workspacePath) return
    const file = openFiles.find((f) => f.path === activeFilePath)
    if (!file || !file.isDirty) return

    try {
      await writeFile(activeFilePath, workspacePath, file.content)
      saveFile(activeFilePath)

      if (previewSession?.id) {
        try {
          await restartPreview(previewSession.id)
        } catch {
          // Non-critical
        }
      }
    } catch (e) {
      console.error('Failed to save file:', e)
    }
  }, [activeFilePath, workspacePath, openFiles, saveFile, previewSession?.id])

  const handleEditorMount = useCallback(
    (editor: editor.IStandaloneCodeEditor, monaco: Monaco) => {
      editorRef.current = editor
      monacoRef.current = monaco

      // Add keyboard shortcuts
      editor.addCommand(monaco.KeyMod.CtrlCmd | monaco.KeyCode.KeyS, () => {
        handleSave()
      })
    },
    [handleSave],
  )

  // Keyboard shortcut: Ctrl+Shift+M to toggle diagnostics
  useEffect(() => {
    const handler = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.shiftKey && e.key === 'M') {
        e.preventDefault()
        setShowDiagnostics((prev) => !prev)
      }
    }
    window.addEventListener('keydown', handler)
    return () => window.removeEventListener('keydown', handler)
  }, [])

  // Cleanup Monaco Editor on unmount
  useEffect(() => {
    return () => {
      if (editorRef.current) {
        editorRef.current.dispose()
        editorRef.current = null
      }
      monacoRef.current = null
    }
  }, [])

  if (!activeFile) {
    return (
      <div className="flex h-full items-center justify-center bg-editor text-muted-foreground">
        <div className="flex flex-col items-center gap-3">
          <svg
            className="h-16 w-16 opacity-30"
            viewBox="0 0 24 24"
            fill="none"
            stroke="currentColor"
            strokeWidth="1"
          >
            <path d="M14.5 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V7.5L14.5 2z" />
            <polyline points="14,2 14,8 20,8" />
          </svg>
          <p className="text-sm">Select a file to edit</p>
          <p className="text-xs text-muted-foreground/60">Click a file in the workspace browser</p>
        </div>
      </div>
    )
  }

  if (!Editor || monacoError) {
    return (
      <div className="flex h-full flex-col">
        {pendingPatchesList.length > 0 && (
          <DiffOverlay patches={pendingPatchesList} />
        )}
        <div className="flex-1 p-4 bg-editor">
          <textarea
            className="w-full h-full bg-transparent text-foreground font-mono resize-none outline-none"
            value={editorValue}
            onChange={(e) => handleEditorChange(e.target.value)}
            spellCheck={false}
          />
        </div>
        <div className="flex items-center justify-between border-t border-border bg-statusbar px-3 py-1 text-xs text-statusbar-foreground">
          <div className="flex items-center gap-3">
            <span>{activeFile.language} (Fallback Editor)</span>
            {activeFile.isDirty && (
              <span className="text-yellow-400">Modified</span>
            )}
          </div>
        </div>
      </div>
    )
  }

  return (
    <div className="flex h-full flex-col">
      {/* Diff overlay for pending patches */}
      {pendingPatchesList.length > 0 && (
        <DiffOverlay patches={pendingPatchesList} />
      )}

      {/* Main editor */}
      <div className="flex-1 relative">
        <Editor
          height="100%"
          defaultLanguage={activeFile.language}
          language={activeFile.language}
          value={editorValue}
          onChange={handleEditorChange}
          onMount={handleEditorMount}
          onError={() => setMonacoError(true)}
          theme="vs-dark"
          options={{
            minimap: { enabled: true },
            fontSize: 14,
            lineHeight: 22,
            lineNumbers: 'on',
            folding: true,
            scrollBeyondLastLine: false,
            automaticLayout: true,
            tabSize: 2,
            wordWrap: 'off',
            bracketPairColorization: { enabled: true },
            padding: { top: 8, bottom: 8 },
            renderWhitespace: 'selection',
            cursorBlinking: 'smooth',
            smoothScrolling: true,
            glyphMargin: true,
            foldingHighlight: true,
            showFoldingControls: 'mouseover',
            matchBrackets: 'always',
            renderLineHighlight: 'all',
            guides: {
              bracketPairs: true,
              indentation: true,
            },
          }}
        />
      </div>

      {/* Diagnostics panel */}
      {showDiagnostics && fileDiagnostics.length > 0 && (
        <DiagnosticsPanel
          diagnostics={fileDiagnostics}
          onClose={() => setShowDiagnostics(false)}
        />
      )}

      {/* Status bar */}
      <div className="flex items-center justify-between border-t border-border bg-statusbar px-3 py-1 text-xs text-statusbar-foreground">
        <div className="flex items-center gap-3">
          <span>{activeFile.language}</span>
          {activeFile.isDirty && (
            <span className="text-yellow-400">Modified</span>
          )}
        </div>
        <div className="flex items-center gap-3">
          {fileDiagnostics.length > 0 && (
            <button
              className="flex items-center gap-1 hover:text-foreground"
              onClick={() => setShowDiagnostics(!showDiagnostics)}
            >
              <span className="text-red-400">
                {fileDiagnostics.filter((d) => d.severity === 'error').length} errors
              </span>
              <span className="text-yellow-400">
                {fileDiagnostics.filter((d) => d.severity === 'warning').length} warnings
              </span>
            </button>
          )}
        </div>
      </div>
    </div>
  )
}
