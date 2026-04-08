import { invoke } from '@tauri-apps/api/core'
import type {
  AddMcpServerRequest,
  McpServerInfo,
  McpToolWithServer,
  McpToolCallRequest,
  McpToolCallResult,
} from '../../types'

export async function addMcpServer(request: AddMcpServerRequest): Promise<string> {
  return invoke<string>('add_mcp_server', { request })
}

export async function removeMcpServer(serverId: string): Promise<boolean> {
  return invoke<boolean>('remove_mcp_server', { serverId })
}

export async function listMcpServers(): Promise<McpServerInfo[]> {
  return invoke<McpServerInfo[]>('list_mcp_servers')
}

export async function enableMcpServer(serverId: string): Promise<boolean> {
  return invoke<boolean>('enable_mcp_server', { serverId })
}

export async function disableMcpServer(serverId: string): Promise<boolean> {
  return invoke<boolean>('disable_mcp_server', { serverId })
}

export async function startMcpServer(serverId: string): Promise<boolean> {
  return invoke<boolean>('start_mcp_server', { serverId })
}

export async function stopMcpServer(serverId: string): Promise<boolean> {
  return invoke<boolean>('stop_mcp_server', { serverId })
}

export async function listMcpTools(): Promise<McpToolWithServer[]> {
  return invoke<McpToolWithServer[]>('list_mcp_tools')
}

export async function callMcpTool(request: McpToolCallRequest): Promise<McpToolCallResult> {
  return invoke<McpToolCallResult>('call_mcp_tool', { request })
}
