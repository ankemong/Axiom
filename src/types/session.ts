export interface Session {
  id: string
  name: string | null
  workspace_path: string
  created_at: string
  updated_at: string
}

export interface CreateSessionParams {
  workspace_path: string
  name?: string
}
