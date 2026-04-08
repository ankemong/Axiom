import { useState, useEffect } from 'react'
import { useSettingsStore } from '../../stores/settingsStore'
import {
  listMcpServers,
  listMcpTools,
  enableMcpServer,
  disableMcpServer,
  startMcpServer,
  stopMcpServer,
  addMcpServer,
  removeMcpServer,
} from '../../services/ipc/mcp'
import { Button } from '../ui/button'
import { Input } from '../ui/input'
import { cn } from '../../lib/utils'
import type { AddMcpServerRequest, McpServerInfo, McpToolWithServer, McpRiskLevel } from '../../types'

function getStateColor(state: string) {
  switch (state) {
    case 'Running':
      return 'text-green-500'
    case 'Stopped':
      return 'text-gray-500'
    case 'Starting':
      return 'text-yellow-500'
    case 'Error':
      return 'text-red-500'
    default:
      return 'text-gray-500'
  }
}

function getRiskColor(risk: McpRiskLevel) {
  switch (risk) {
    case 'Low':
      return 'bg-green-100 text-green-800 dark:bg-green-900/30 dark:text-green-400'
    case 'Medium':
      return 'bg-yellow-100 text-yellow-800 dark:bg-yellow-900/30 dark:text-yellow-400'
    case 'High':
      return 'bg-red-100 text-red-800 dark:bg-red-900/30 dark:text-red-400'
  }
}

function AddServerModal({
  onAdd,
  onCancel,
}: {
  onAdd: (request: AddMcpServerRequest) => void
  onCancel: () => void
}) {
  const [name, setName] = useState('')
  const [command, setCommand] = useState('')
  const [args, setArgs] = useState('')
  const [timeout, setTimeout] = useState('30')
  const [riskLevel, setRiskLevel] = useState<McpRiskLevel>('Medium')

  const handleAdd = () => {
    if (!name || !command) return
    onAdd({
      name,
      command,
      args: args.split(/\s+/).filter(Boolean),
      env: {},
      timeout_seconds: parseInt(timeout) || 30,
      risk_level: riskLevel,
    })
  }

  return (
    <div className="fixed inset-0 bg-black/50 flex items-center justify-center z-50">
      <div className="bg-background rounded-lg p-6 w-full max-w-md">
        <h3 className="text-lg font-semibold mb-4">Add MCP Server</h3>
        <div className="space-y-4">
          <div className="space-y-2">
            <label className="text-sm font-medium">Server Name</label>
            <Input
              value={name}
              onChange={(e) => setName(e.target.value)}
              placeholder="My MCP Server"
            />
          </div>
          <div className="space-y-2">
            <label className="text-sm font-medium">Command</label>
            <Input
              value={command}
              onChange={(e) => setCommand(e.target.value)}
              placeholder="npx"
            />
          </div>
          <div className="space-y-2">
            <label className="text-sm font-medium">Arguments (space separated)</label>
            <Input
              value={args}
              onChange={(e) => setArgs(e.target.value)}
              placeholder="@modelcontextprotocol/server-filesystem"
            />
          </div>
          <div className="space-y-2">
            <label className="text-sm font-medium">Timeout (seconds)</label>
            <Input
              type="number"
              value={timeout}
              onChange={(e) => setTimeout(e.target.value)}
              min="1"
            />
          </div>
          <div className="space-y-2">
            <label className="text-sm font-medium">Risk Level</label>
            <div className="grid grid-cols-3 gap-2">
              {(['Low', 'Medium', 'High'] as McpRiskLevel[]).map((risk) => (
                <button
                  key={risk}
                  onClick={() => setRiskLevel(risk)}
                  className={cn(
                    'px-3 py-2 rounded-md text-sm font-medium transition-colors',
                    riskLevel === risk
                      ? getRiskColor(risk)
                      : 'bg-muted hover:bg-muted/80'
                  )}
                >
                  {risk}
                </button>
              ))}
            </div>
          </div>
        </div>
        <div className="flex justify-end gap-2 mt-6">
          <Button variant="secondary" onClick={onCancel}>
            Cancel
          </Button>
          <Button onClick={handleAdd} disabled={!name || !command}>
            Add Server
          </Button>
        </div>
      </div>
    </div>
  )
}

function ServerCard({
  server,
  onToggle,
  onStartStop,
  onRemove,
}: {
  server: McpServerInfo
  onToggle: (serverId: string) => void
  onStartStop: (serverId: string, start: boolean) => void
  onRemove: (serverId: string) => void
}) {
  return (
    <div className="border rounded-lg p-4">
      <div className="flex items-center justify-between mb-3">
        <div className="flex items-center gap-3">
          <h4 className="font-medium">{server.name}</h4>
          <span className={cn('text-xs font-medium', getStateColor(server.state))}>
            {server.state}
          </span>
          {!server.enabled && (
            <span className="text-xs text-gray-500">(Disabled)</span>
          )}
        </div>
        <div className="flex items-center gap-2">
          <Button
            variant="secondary"
            size="sm"
            onClick={() => onToggle(server.id)}
          >
            {server.enabled ? 'Disable' : 'Enable'}
          </Button>
          {server.state === 'Running' ? (
            <Button
              variant="secondary"
              size="sm"
              onClick={() => onStartStop(server.id, false)}
            >
              Stop
            </Button>
          ) : server.enabled && server.state !== 'Starting' ? (
            <Button
              size="sm"
              onClick={() => onStartStop(server.id, true)}
            >
              Start
            </Button>
          ) : null}
          <Button
            variant="secondary"
            size="sm"
            onClick={() => onRemove(server.id)}
            className="text-red-500 hover:text-red-600"
          >
            Remove
          </Button>
        </div>
      </div>
      {server.last_error && (
        <div className="text-sm text-red-500 bg-red-50 dark:bg-red-900/20 p-2 rounded">
          Error: {server.last_error}
        </div>
      )}
    </div>
  )
}

function ToolCard({ tool }: { tool: McpToolWithServer }) {
  return (
    <div className="border rounded-lg p-4">
      <div className="flex items-start justify-between mb-2">
        <div>
          <h4 className="font-medium">{tool.tool.name}</h4>
          <p className="text-sm text-muted-foreground">
            from {tool.server_name}
          </p>
        </div>
        <span className={cn('px-2 py-1 rounded text-xs font-medium', getRiskColor(tool.risk_level))}>
          {tool.risk_level}
        </span>
      </div>
      <p className="text-sm text-muted-foreground">
        {tool.tool.description}
      </p>
    </div>
  )
}

export function McpManagement() {
  const {
    mcpServers,
    mcpTools,
    mcpIsLoading,
    setMcpServers,
    setMcpTools,
    setMcpIsLoading,
  } = useSettingsStore()

  const [showAddModal, setShowAddModal] = useState(false)

  useEffect(() => {
    loadMcpData()
  }, [])

  const loadMcpData = async () => {
    try {
      setMcpIsLoading(true)
      const [servers, tools] = await Promise.all([
        listMcpServers(),
        listMcpTools(),
      ])
      setMcpServers(servers)
      setMcpTools(tools)
    } catch (e) {
      console.error('Failed to load MCP data:', e)
    } finally {
      setMcpIsLoading(false)
    }
  }

  const handleToggleServer = async (serverId: string) => {
    const server = mcpServers.find(s => s.id === serverId)
    if (!server) return
    try {
      if (server.enabled) {
        await disableMcpServer(serverId)
      } else {
        await enableMcpServer(serverId)
      }
      await loadMcpData()
    } catch (e) {
      console.error('Failed to toggle server:', e)
    }
  }

  const handleStartStopServer = async (serverId: string, start: boolean) => {
    try {
      if (start) {
        await startMcpServer(serverId)
      } else {
        await stopMcpServer(serverId)
      }
      await loadMcpData()
    } catch (e) {
      console.error('Failed to start/stop server:', e)
    }
  }

  const handleRemoveServer = async (serverId: string) => {
    if (!confirm('Are you sure you want to remove this MCP server?')) {
      return
    }
    try {
      await removeMcpServer(serverId)
      await loadMcpData()
    } catch (e) {
      console.error('Failed to remove server:', e)
    }
  }

  const handleAddServer = async (request: AddMcpServerRequest) => {
    try {
      await addMcpServer(request)
      setShowAddModal(false)
      await loadMcpData()
    } catch (e) {
      console.error('Failed to add server:', e)
    }
  }

  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <h3 className="text-sm font-medium text-muted-foreground">MCP Servers</h3>
        <Button onClick={() => setShowAddModal(true)}>
          Add Server
        </Button>
      </div>

      {mcpIsLoading ? (
        <div className="text-center py-8 text-muted-foreground">
          Loading...
        </div>
      ) : mcpServers.length === 0 ? (
        <div className="text-center py-8 text-muted-foreground">
          No MCP servers configured yet.
        </div>
      ) : (
        <div className="space-y-3">
          {mcpServers.map((server) => (
            <ServerCard
              key={server.id}
              server={server}
              onToggle={handleToggleServer}
              onStartStop={handleStartStopServer}
              onRemove={handleRemoveServer}
            />
          ))}
        </div>
      )}

      <div>
        <h3 className="text-sm font-medium text-muted-foreground mb-4">
          Available Tools
        </h3>
        {mcpIsLoading ? (
          <div className="text-center py-8 text-muted-foreground">
            Loading...
          </div>
        ) : mcpTools.length === 0 ? (
          <div className="text-center py-8 text-muted-foreground">
            No tools available. Start an MCP server to see tools.
          </div>
        ) : (
          <div className="grid gap-3">
            {mcpTools.map((tool, index) => (
              <ToolCard key={`${tool.server_id}-${tool.tool.name}-${index}`} tool={tool} />
            ))}
          </div>
        )}
      </div>

      {showAddModal && (
        <AddServerModal
          onAdd={handleAddServer}
          onCancel={() => setShowAddModal(false)}
        />
      )}
    </div>
  )
}
