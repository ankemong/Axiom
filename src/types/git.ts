export interface GitFile {
  path: string;
  status: GitFileStatus;
}

export type GitFileStatus = 
  | 'Added' 
  | 'Modified' 
  | 'Deleted' 
  | 'Renamed' 
  | 'Copied' 
  | 'Untracked' 
  | 'Conflicted';

export interface GitStatus {
  branch: string;
  ahead: number;
  behind: number;
  staged: GitFile[];
  unstaged: GitFile[];
  untracked: GitFile[];
}

export interface GitDiffHunk {
  old_start: number;
  old_lines: number;
  new_start: number;
  new_lines: number;
  lines: string[];
}

export interface GitDiff {
  path: string;
  old_path: string | null;
  status: GitFileStatus;
  hunks: GitDiffHunk[];
}

export interface GitCommit {
  id: string;
  summary: string;
  message: string;
  author: string;
  email: string;
  timestamp: number;
  files_changed: string[];
}

export interface GitBranch {
  name: string;
  is_current: boolean;
  is_remote: boolean;
  last_commit: string | null;
}

export interface GitRepoInfo {
  root: string;
  is_repo: boolean;
  current_branch: string | null;
  remote_url: string | null;
  last_commit: GitCommit | null;
}
