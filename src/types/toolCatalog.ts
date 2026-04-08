/**
 * Tool Catalog Types
 *
 * This module defines the canonical tool catalog types for the frontend.
 * These types mirror the Rust definitions in src-tauri/src/tools/catalog.rs
 */

/** Source of a tool */
export type ToolSource =
  | { type: 'built_in' }
  | { type: 'mcp'; server_id: string; server_name: string }
  | { type: 'extension'; extension_id: string }

/** Permission requirement for a tool */
export type PermissionRequirement = 'none' | 'workspace_access' | 'user_confirmation' | 'privileged'

/** Audit level for tool execution */
export type AuditLevel = 'none' | 'execution' | 'result_summary' | 'full'

/** Risk level for tool operations */
export type RiskLevel = 'low' | 'medium' | 'high' | 'critical'

/** Renderer metadata for UI display */
export interface RendererMetadata {
  icon?: string
  category: string
  tags: string[]
  quick_action: boolean
  estimated_time_ms?: number
  cancellable: boolean
  supports_progress: boolean
}

/** Complete tool metadata entry */
export interface ToolMetadata {
  name: string
  description: string
  parameters: Record<string, unknown>
  required_params: string[]
  source: ToolSource
  risk_level: RiskLevel
  permission: PermissionRequirement
  audit_level: AuditLevel
  enabled: boolean
  read_only: boolean
  is_async: boolean
  renderer: RendererMetadata
  custom: Record<string, unknown>
}

/** UI projection for tool list */
export interface ToolUIProjection {
  name: string
  description: string
  category: string
  icon?: string
  risk_level: RiskLevel
  read_only: boolean
  quick_action: boolean
}

/** Tool category constants */
export const TOOL_CATEGORIES = {
  FILE: 'file',
  COMMAND: 'command',
  EDIT: 'edit',
  SEARCH: 'search',
  GIT: 'git',
  MCP: 'mcp',
  GENERAL: 'general',
} as const

/** Risk level display names */
export const RISK_LEVEL_NAMES: Record<RiskLevel, string> = {
  low: 'Low',
  medium: 'Medium',
  high: 'High',
  critical: 'Critical',
}

/** Permission requirement display names */
export const PERMISSION_NAMES: Record<PermissionRequirement, string> = {
  none: 'None',
  workspace_access: 'Workspace Access',
  user_confirmation: 'User Confirmation',
  privileged: 'Privileged',
}

/**
 * Check if a tool requires user confirmation
 */
export function requiresConfirmation(tool: ToolMetadata): boolean {
  return tool.permission === 'user_confirmation' || tool.permission === 'privileged'
}

/**
 * Check if a tool is read-only
 */
export function isReadOnly(tool: ToolMetadata): boolean {
  return tool.read_only
}

/**
 * Check if a tool is a built-in tool
 */
export function isBuiltIn(tool: ToolMetadata): boolean {
  return tool.source.type === 'built_in'
}

/**
 * Check if a tool is an MCP tool
 */
export function isMcpTool(tool: ToolMetadata): boolean {
  return tool.source.type === 'mcp'
}

/**
 * Get tools grouped by category
 */
export function groupByCategory(tools: ToolMetadata[]): Record<string, ToolMetadata[]> {
  const groups: Record<string, ToolMetadata[]> = {}
  
  for (const tool of tools) {
    const category = tool.renderer.category
    if (!groups[category]) {
      groups[category] = []
    }
    groups[category].push(tool)
  }
  
  return groups
}

/**
 * Filter tools by search query
 */
export function filterTools(tools: ToolMetadata[], query: string): ToolMetadata[] {
  const lowerQuery = query.toLowerCase()
  
  return tools.filter(tool => {
    if (tool.name.toLowerCase().includes(lowerQuery)) return true
    if (tool.description.toLowerCase().includes(lowerQuery)) return true
    if (tool.renderer.tags.some(tag => tag.toLowerCase().includes(lowerQuery))) return true
    return false
  })
}
