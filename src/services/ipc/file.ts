import { IpcClient, type IpcCallOptions } from './base'
import type { FileContent, FileInfo, SearchResult, DiffResult } from '../../types'

export async function readFile(
  path: string,
  workspace: string,
  options?: IpcCallOptions
): Promise<FileContent> {
  return IpcClient.callWithAbort<FileContent>('read_file', { path, workspace }, options)
}

export async function listFiles(
  path: string,
  workspace: string,
  options?: IpcCallOptions
): Promise<FileInfo[]> {
  return IpcClient.callWithAbort<FileInfo[]>('list_files', { path, workspace }, options)
}

export async function writeFile(
  path: string,
  workspace: string,
  content: string,
  options?: IpcCallOptions
): Promise<boolean> {
  return IpcClient.callWithAbort<boolean>('write_file', { path, workspace, content }, options)
}

export async function searchFiles(
  path: string,
  workspace: string,
  query: string,
  options?: IpcCallOptions
): Promise<SearchResult[]> {
  return IpcClient.callWithAbort<SearchResult[]>(
    'search_files',
    { path, workspace, query },
    options
  )
}

export async function generateDiff(
  oldContent: string,
  newContent: string,
  options?: IpcCallOptions
): Promise<DiffResult> {
  return IpcClient.callWithAbort<DiffResult>(
    'generate_diff',
    { old_content: oldContent, new_content: newContent },
    options
  )
}

export async function createFile(
  path: string,
  workspace: string,
  isDirectory: boolean,
  options?: IpcCallOptions
): Promise<boolean> {
  return IpcClient.callWithAbort<boolean>(
    'create_file',
    { path, workspace, is_directory: isDirectory },
    options
  )
}

export async function deleteFile(
  path: string,
  workspace: string,
  options?: IpcCallOptions
): Promise<boolean> {
  return IpcClient.callWithAbort<boolean>('delete_file', { path, workspace }, options)
}

export async function renameFile(
  oldPath: string,
  newPath: string,
  workspace: string,
  options?: IpcCallOptions
): Promise<boolean> {
  return IpcClient.callWithAbort<boolean>(
    'rename_file',
    { old_path: oldPath, new_path: newPath, workspace },
    options
  )
}

export async function copyFilePath(
  path: string,
  workspace: string,
  options?: IpcCallOptions
): Promise<string> {
  return IpcClient.callWithAbort<string>('copy_file_path', { path, workspace }, options)
}
