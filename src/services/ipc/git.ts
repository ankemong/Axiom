import { invoke } from '@tauri-apps/api/core';
import type {
  GitRepoInfo,
  GitStatus,
  GitDiff,
  GitBranch,
  GitCommit,
} from '../../types/git';

export const git = {
  async open(path: string): Promise<GitRepoInfo> {
    return await invoke<GitRepoInfo>('git_open', { path });
  },

  async getInfo(): Promise<GitRepoInfo> {
    return await invoke<GitRepoInfo>('git_get_info');
  },

  async getStatus(): Promise<GitStatus> {
    return await invoke<GitStatus>('git_get_status');
  },

  async getDiff(path?: string, staged?: boolean): Promise<GitDiff[]> {
    return await invoke<GitDiff[]>('git_get_diff', { path, staged: staged ?? false });
  },

  async stage(paths: string[]): Promise<void> {
    return await invoke<void>('git_stage', { paths });
  },

  async unstage(paths: string[]): Promise<void> {
    return await invoke<void>('git_unstage', { paths });
  },

  async commit(message: string): Promise<string> {
    return await invoke<string>('git_commit', { message });
  },

  async getBranches(): Promise<GitBranch[]> {
    return await invoke<GitBranch[]>('git_get_branches');
  },

  async checkoutBranch(branchName: string): Promise<void> {
    return await invoke<void>('git_checkout_branch', { branchName });
  },

  async createBranch(branchName: string, checkout?: boolean): Promise<void> {
    return await invoke<void>('git_create_branch', { branchName, checkout: checkout ?? true });
  },

  async getHistory(limit?: number): Promise<GitCommit[]> {
    return await invoke<GitCommit[]>('git_get_history', { limit });
  },
};
