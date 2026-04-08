export interface Workspace {
  path: string
  name: string
  is_open: boolean
}

export interface FileNode {
  name: string
  path: string
  type: 'file' | 'directory'
  children?: FileNode[]
}
