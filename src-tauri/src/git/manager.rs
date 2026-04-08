use crate::git::types::*;
use anyhow::{anyhow, Context, Result};
use git2::{DiffOptions, Repository, StatusOptions};
use std::path::Path;

pub struct GitManager {
    repo: Option<Repository>,
}

impl GitManager {
    pub fn new() -> Self {
        Self { repo: None }
    }

    pub fn open(&mut self, path: &Path) -> Result<()> {
        let repo = Repository::discover(path).context("Failed to discover Git repository")?;
        self.repo = Some(repo);
        Ok(())
    }

    pub fn is_repo(&self) -> bool {
        self.repo.is_some()
    }

    pub fn get_info(&self) -> Result<GitRepoInfo> {
        let repo = self
            .repo
            .as_ref()
            .ok_or_else(|| anyhow!("No repository open"))?;

        let root = repo.workdir().unwrap_or(repo.path()).to_path_buf();
        let current_branch = self.get_current_branch()?;
        let remote_url = self.get_remote_url()?;
        let last_commit = self.get_last_commit()?;

        Ok(GitRepoInfo {
            root,
            is_repo: true,
            current_branch,
            remote_url,
            last_commit,
        })
    }

    pub fn get_status(&self) -> Result<GitStatus> {
        let repo = self
            .repo
            .as_ref()
            .ok_or_else(|| anyhow!("No repository open"))?;

        let branch = self
            .get_current_branch()?
            .unwrap_or_else(|| "HEAD".to_string());

        let (ahead, behind) = self.get_ahead_behind()?;

        let mut status_opts = StatusOptions::new();
        status_opts.include_untracked(true);

        let statuses = repo.statuses(Some(&mut status_opts))?;

        let mut staged = Vec::new();
        let mut unstaged = Vec::new();
        let mut untracked = Vec::new();

        for entry in statuses.iter() {
            let path = entry.path().unwrap_or("").to_string();
            let status = self.map_status(entry.status());

            if entry.status().is_index_new()
                || entry.status().is_index_modified()
                || entry.status().is_index_deleted()
                || entry.status().is_index_renamed()
                || entry.status().is_index_typechange()
            {
                staged.push(GitFile { path, status });
            } else if entry.status().is_wt_new() {
                untracked.push(GitFile { path, status });
            } else if entry.status().is_wt_modified()
                || entry.status().is_wt_deleted()
                || entry.status().is_wt_renamed()
                || entry.status().is_wt_typechange()
            {
                unstaged.push(GitFile { path, status });
            }
        }

        Ok(GitStatus {
            branch,
            ahead,
            behind,
            staged,
            unstaged,
            untracked,
        })
    }

    pub fn get_diff(&self, path: Option<&str>, staged: bool) -> Result<Vec<GitDiff>> {
        let repo = self
            .repo
            .as_ref()
            .ok_or_else(|| anyhow!("No repository open"))?;

        let mut diff_opts = DiffOptions::new();
        diff_opts.include_untracked(true);

        let diff = if staged {
            repo.diff_index_to_workdir(None, Some(&mut diff_opts))?
        } else {
            repo.diff_tree_to_workdir_with_index(None, Some(&mut diff_opts))?
        };

        let mut result = Vec::new();

        // If a specific path filter is provided, apply it
        let filter_path = path;

        for delta in diff.deltas() {
            let old_path = delta
                .old_file()
                .path()
                .and_then(|p| p.to_str())
                .map(|s| s.to_string());
            let path_str = delta
                .new_file()
                .path()
                .and_then(|p| p.to_str())
                .unwrap_or("")
                .to_string();

            // Apply filter if specified
            if let Some(filter) = filter_path {
                if !path_str.contains(filter)
                    && old_path.as_ref().map_or(true, |p| !p.contains(filter))
                {
                    continue;
                }
            }

            let status = self.map_delta_status(delta.status());
            let mut hunks = Vec::new();

            // Get diff content and parse hunks manually
            let mut diff_printer = diff.print(git2::DiffFormat::Patch, |_delta, hunk, line| {
                // Collect hunk info
                if let Some(h) = hunk {
                    hunks.push(GitDiffHunk {
                        old_start: h.old_start(),
                        old_lines: h.old_lines(),
                        new_start: h.new_start(),
                        new_lines: h.new_lines(),
                        lines: Vec::new(),
                    });
                }
                // Collect line info - line is DiffLine directly (not Option)
                if let Some(last_hunk) = hunks.last_mut() {
                    let origin = line.origin();
                    let content = std::str::from_utf8(line.content()).unwrap_or_default();
                    last_hunk
                        .lines
                        .push(format!("{}{}", origin, content.trim_end_matches('\n')));
                }
                true
            });

            if diff_printer.is_err() {
                // If print failed, continue with empty hunks
            }

            result.push(GitDiff {
                path: path_str,
                old_path,
                status,
                hunks,
            });
        }

        Ok(result)
    }

    pub fn stage(&self, paths: &[&str]) -> Result<()> {
        let repo = self
            .repo
            .as_ref()
            .ok_or_else(|| anyhow!("No repository open"))?;
        let mut index = repo.index()?;

        for path in paths {
            index.add_path(Path::new(path))?;
        }

        index.write()?;
        Ok(())
    }

    pub fn unstage(&self, paths: &[&str]) -> Result<()> {
        let repo = self
            .repo
            .as_ref()
            .ok_or_else(|| anyhow!("No repository open"))?;

        let _head = repo.head()?.peel_to_tree()?;
        let mut index = repo.index()?;

        for path in paths {
            // Use a fresh lookup - get_path returns Option
            if let Some(_entry) = index.get_path(Path::new(path), 0) {
                // Use index.remove with stage parameter (0 for index/staged)
                index.remove(Path::new(path), 0)?;
            }
        }

        index.write()?;
        Ok(())
    }

    pub fn commit(&self, message: &str) -> Result<String> {
        let repo = self
            .repo
            .as_ref()
            .ok_or_else(|| anyhow!("No repository open"))?;

        let sig = repo.signature()?;
        let mut index = repo.index()?;
        let tree_id = index.write_tree()?;
        let tree = repo.find_tree(tree_id)?;

        let parents = if let Ok(head) = repo.head() {
            let head_commit = head.peel_to_commit()?;
            vec![head_commit]
        } else {
            vec![]
        };

        let commit_id = repo.commit(
            Some("HEAD"),
            &sig,
            &sig,
            message,
            &tree,
            &parents.iter().map(|c| c).collect::<Vec<_>>(),
        )?;

        Ok(commit_id.to_string())
    }

    pub fn get_branches(&self) -> Result<Vec<GitBranch>> {
        let repo = self
            .repo
            .as_ref()
            .ok_or_else(|| anyhow!("No repository open"))?;

        let mut result = Vec::new();

        let local_branches = repo.branches(Some(git2::BranchType::Local))?;
        for branch in local_branches {
            let (branch, _) = branch?;
            let name = branch.name()?.unwrap_or("").to_string();
            let is_current = branch.is_head();

            let last_commit = branch
                .get()
                .peel_to_commit()
                .ok()
                .map(|c| c.id().to_string());

            result.push(GitBranch {
                name,
                is_current,
                is_remote: false,
                last_commit,
            });
        }

        let remote_branches = repo.branches(Some(git2::BranchType::Remote))?;
        for branch in remote_branches {
            let (branch, _) = branch?;
            let name = branch.name()?.unwrap_or("").to_string();

            let last_commit = branch
                .get()
                .peel_to_commit()
                .ok()
                .map(|c| c.id().to_string());

            result.push(GitBranch {
                name,
                is_current: false,
                is_remote: true,
                last_commit,
            });
        }

        Ok(result)
    }

    pub fn checkout_branch(&self, branch_name: &str) -> Result<()> {
        let repo = self
            .repo
            .as_ref()
            .ok_or_else(|| anyhow!("No repository open"))?;

        let (obj, reference) = repo.revparse_ext(branch_name)?;

        repo.checkout_tree(&obj, None)?;

        if let Some(reference) = reference {
            repo.set_head(reference.name().unwrap())?;
        } else {
            repo.set_head_detached(obj.id())?;
        }

        Ok(())
    }

    pub fn create_branch(&self, branch_name: &str, checkout: bool) -> Result<()> {
        let repo = self
            .repo
            .as_ref()
            .ok_or_else(|| anyhow!("No repository open"))?;

        let head = repo.head()?.peel_to_commit()?;
        let branch = repo.branch(branch_name, &head, false)?;

        if checkout {
            repo.checkout_tree(&head.into_object(), None)?;
            repo.set_head(branch.get().name().unwrap())?;
        }

        Ok(())
    }

    pub fn get_history(&self, limit: usize) -> Result<Vec<GitCommit>> {
        let repo = self
            .repo
            .as_ref()
            .ok_or_else(|| anyhow!("No repository open"))?;

        let mut revwalk = repo.revwalk()?;
        revwalk.push_head()?;

        let mut commits = Vec::new();

        for (i, oid) in revwalk.enumerate() {
            if i >= limit {
                break;
            }

            let oid = oid?;
            let commit = repo.find_commit(oid)?;

            let summary = commit.summary().unwrap_or("").to_string();
            let message = commit.message().unwrap_or("").to_string();

            let author = commit.author();
            let author_name = author.name().unwrap_or("").to_string();
            let author_email = author.email().unwrap_or("").to_string();
            let timestamp = commit.time().seconds();

            let mut files_changed = Vec::new();

            if let Ok(tree) = commit.tree() {
                if let Some(parent) = commit.parents().next() {
                    if let Ok(parent_tree) = parent.tree() {
                        if let Ok(diff) =
                            repo.diff_tree_to_tree(Some(&parent_tree), Some(&tree), None)
                        {
                            for delta in diff.deltas() {
                                if let Some(path) = delta.new_file().path().and_then(|p| p.to_str())
                                {
                                    files_changed.push(path.to_string());
                                }
                            }
                        }
                    }
                }
            }

            commits.push(GitCommit {
                id: oid.to_string(),
                summary,
                message,
                author: author_name,
                email: author_email,
                timestamp,
                files_changed,
            });
        }

        Ok(commits)
    }

    fn get_current_branch(&self) -> Result<Option<String>> {
        let repo = self
            .repo
            .as_ref()
            .ok_or_else(|| anyhow!("No repository open"))?;

        if let Ok(head) = repo.head() {
            if let Some(name) = head.shorthand() {
                return Ok(Some(name.to_string()));
            }
        }

        Ok(None)
    }

    fn get_remote_url(&self) -> Result<Option<String>> {
        let repo = self
            .repo
            .as_ref()
            .ok_or_else(|| anyhow!("No repository open"))?;

        if let Ok(remote) = repo.find_remote("origin") {
            if let Some(url) = remote.url() {
                return Ok(Some(url.to_string()));
            }
        }

        Ok(None)
    }

    fn get_last_commit(&self) -> Result<Option<GitCommit>> {
        let repo = self
            .repo
            .as_ref()
            .ok_or_else(|| anyhow!("No repository open"))?;

        if let Ok(head) = repo.head() {
            if let Ok(commit) = head.peel_to_commit() {
                let summary = commit.summary().unwrap_or("").to_string();
                let message = commit.message().unwrap_or("").to_string();

                let author = commit.author();
                let author_name = author.name().unwrap_or("").to_string();
                let author_email = author.email().unwrap_or("").to_string();
                let timestamp = commit.time().seconds();

                return Ok(Some(GitCommit {
                    id: commit.id().to_string(),
                    summary,
                    message,
                    author: author_name,
                    email: author_email,
                    timestamp,
                    files_changed: Vec::new(),
                }));
            }
        }

        Ok(None)
    }

    fn get_ahead_behind(&self) -> Result<(i32, i32)> {
        let repo = self
            .repo
            .as_ref()
            .ok_or_else(|| anyhow!("No repository open"))?;

        if let Ok(head) = repo.head() {
            if let Ok(commit) = head.peel_to_commit() {
                if let Ok(upstream) = repo.branch_upstream_name(head.name().unwrap_or("")) {
                    if let Some(upstream_str) = upstream.as_str() {
                        if let Ok(upstream_ref) = repo.find_reference(upstream_str) {
                            if let Ok(upstream_commit) = upstream_ref.peel_to_commit() {
                                let ahead =
                                    repo.graph_ahead_behind(commit.id(), upstream_commit.id())?;
                                return Ok((ahead.0 as i32, ahead.1 as i32));
                            }
                        }
                    }
                }
            }
        }

        Ok((0, 0))
    }

    fn map_status(&self, status: git2::Status) -> GitFileStatus {
        if status.is_index_new() || status.is_wt_new() {
            GitFileStatus::Added
        } else if status.is_index_modified() || status.is_wt_modified() {
            GitFileStatus::Modified
        } else if status.is_index_deleted() || status.is_wt_deleted() {
            GitFileStatus::Deleted
        } else if status.is_index_renamed() || status.is_wt_renamed() {
            GitFileStatus::Renamed
        } else {
            GitFileStatus::Untracked
        }
    }

    fn map_delta_status(&self, status: git2::Delta) -> GitFileStatus {
        match status {
            git2::Delta::Added => GitFileStatus::Added,
            git2::Delta::Modified => GitFileStatus::Modified,
            git2::Delta::Deleted => GitFileStatus::Deleted,
            git2::Delta::Renamed => GitFileStatus::Renamed,
            git2::Delta::Copied => GitFileStatus::Copied,
            _ => GitFileStatus::Untracked,
        }
    }
}

impl Default for GitManager {
    fn default() -> Self {
        Self::new()
    }
}
