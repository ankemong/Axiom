//! Patch Planning, Apply, Reject, and Revert Subsystem
//!
//! This module provides a first-class patch domain for:
//! - Proposed edits with diff generation
//! - Apply and reject actions with validation
//! - Rollback history for undo operations
//! - Merge conflict handling
//! - Audit logging for all patch operations

use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::sync::Mutex;

/// Unique identifier for a patch
pub type PatchId = String;

/// Status of a patch
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum PatchStatus {
    /// Patch is proposed, awaiting user decision
    Proposed,
    /// Patch has been applied successfully
    Applied,
    /// Patch was rejected by user
    Rejected,
    /// Patch application failed due to conflict
    Conflict,
    /// Patch was reverted after being applied
    Reverted,
}

/// A proposed patch
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatchProposal {
    /// Unique identifier
    pub id: PatchId,
    /// File path to modify
    pub file_path: PathBuf,
    /// Original content before patch
    pub original_content: String,
    /// Proposed new content
    pub proposed_content: String,
    /// Unified diff format
    pub diff: String,
    /// Current status
    pub status: PatchStatus,
    /// Description of the change
    pub description: Option<String>,
    /// Source that created this patch (agent, user, etc.)
    pub source: String,
    /// Creation timestamp
    pub created_at: DateTime<Utc>,
    /// Resolution timestamp (applied, rejected, etc.)
    pub resolved_at: Option<DateTime<Utc>>,
    /// Error message if failed
    pub error: Option<String>,
}

/// Result of a patch apply operation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatchApplyResult {
    pub patch_id: PatchId,
    pub success: bool,
    pub error: Option<String>,
    pub backup_path: Option<PathBuf>,
}

/// Result of a patch revert operation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatchRevertResult {
    pub patch_id: PatchId,
    pub success: bool,
    pub error: Option<String>,
}

/// Patch history entry for rollback
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatchHistoryEntry {
    pub patch_id: PatchId,
    pub file_path: PathBuf,
    pub action: PatchAction,
    pub timestamp: DateTime<Utc>,
    pub backup_path: Option<PathBuf>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PatchAction {
    Applied,
    Reverted,
}

/// The patch manager
pub struct PatchManager {
    /// Proposed patches awaiting decision
    proposals: Mutex<HashMap<PatchId, PatchProposal>>,
    /// Applied patches that can be reverted
    applied: Mutex<HashMap<PatchId, PatchProposal>>,
    /// History of all patch operations
    history: Mutex<Vec<PatchHistoryEntry>>,
    /// Backup directory for original files
    backup_dir: PathBuf,
    /// Maximum history entries to keep
    max_history: usize,
}

impl PatchManager {
    pub fn new(backup_dir: PathBuf) -> Self {
        Self {
            proposals: Mutex::new(HashMap::new()),
            applied: Mutex::new(HashMap::new()),
            history: Mutex::new(Vec::new()),
            backup_dir,
            max_history: 1000,
        }
    }

    /// Create a new patch proposal
    pub async fn propose(
        &self,
        file_path: PathBuf,
        original_content: String,
        proposed_content: String,
        description: Option<String>,
        source: String,
    ) -> Result<PatchProposal> {
        let id = uuid::Uuid::new_v4().to_string();
        let diff = generate_diff(&original_content, &proposed_content, &file_path);

        let proposal = PatchProposal {
            id: id.clone(),
            file_path: file_path.clone(),
            original_content,
            proposed_content,
            diff,
            status: PatchStatus::Proposed,
            description,
            source,
            created_at: Utc::now(),
            resolved_at: None,
            error: None,
        };

        let mut proposals = self.proposals.lock().await;
        proposals.insert(id, proposal.clone());

        Ok(proposal)
    }

    /// Get a proposal by ID
    pub async fn get_proposal(&self, patch_id: &PatchId) -> Option<PatchProposal> {
        let proposals = self.proposals.lock().await;
        proposals.get(patch_id).cloned()
    }

    /// List all pending proposals
    pub async fn list_proposals(&self) -> Vec<PatchProposal> {
        let proposals = self.proposals.lock().await;
        proposals.values().cloned().collect()
    }

    /// Apply a proposed patch
    pub async fn apply(&self, patch_id: &PatchId) -> Result<PatchApplyResult> {
        let mut proposals = self.proposals.lock().await;
        let proposal = proposals.get_mut(patch_id)
            .context("Patch not found")?;

        if proposal.status != PatchStatus::Proposed {
            return Ok(PatchApplyResult {
                patch_id: patch_id.clone(),
                success: false,
                error: Some(format!("Patch is not in proposed state: {:?}", proposal.status)),
                backup_path: None,
            });
        }

        // Create backup
        let backup_path = self.create_backup(&proposal.file_path, &proposal.original_content).await?;

        // Write new content
        match tokio::fs::write(&proposal.file_path, &proposal.proposed_content).await {
            Ok(_) => {
                proposal.status = PatchStatus::Applied;
                proposal.resolved_at = Some(Utc::now());

                // Move to applied collection
                let applied_proposal = proposal.clone();
                let mut applied = self.applied.lock().await;
                applied.insert(patch_id.clone(), applied_proposal);

                // Add to history
                self.add_history(patch_id, &proposal.file_path, PatchAction::Applied, Some(&backup_path)).await;

                // Remove from proposals
                proposals.remove(patch_id);

                Ok(PatchApplyResult {
                    patch_id: patch_id.clone(),
                    success: true,
                    error: None,
                    backup_path: Some(backup_path),
                })
            }
            Err(e) => {
                proposal.status = PatchStatus::Conflict;
                proposal.error = Some(e.to_string());
                proposal.resolved_at = Some(Utc::now());

                Ok(PatchApplyResult {
                    patch_id: patch_id.clone(),
                    success: false,
                    error: Some(e.to_string()),
                    backup_path: None,
                })
            }
        }
    }

    /// Reject a proposed patch
    pub async fn reject(&self, patch_id: &PatchId, reason: Option<String>) -> Result<()> {
        let mut proposals = self.proposals.lock().await;
        let proposal = proposals.get_mut(patch_id)
            .context("Patch not found")?;

        proposal.status = PatchStatus::Rejected;
        proposal.error = reason;
        proposal.resolved_at = Some(Utc::now());

        proposals.remove(patch_id);

        Ok(())
    }

    /// Revert an applied patch
    pub async fn revert(&self, patch_id: &PatchId) -> Result<PatchRevertResult> {
        let mut applied = self.applied.lock().await;
        let proposal = applied.get_mut(patch_id)
            .context("Applied patch not found")?;

        if proposal.status != PatchStatus::Applied {
            return Ok(PatchRevertResult {
                patch_id: patch_id.clone(),
                success: false,
                error: Some(format!("Patch is not in applied state: {:?}", proposal.status)),
            });
        }

        // Restore original content
        match tokio::fs::write(&proposal.file_path, &proposal.original_content).await {
            Ok(_) => {
                proposal.status = PatchStatus::Reverted;
                proposal.resolved_at = Some(Utc::now());

                // Add to history
                self.add_history(patch_id, &proposal.file_path, PatchAction::Reverted, None).await;

                // Remove from applied
                applied.remove(patch_id);

                Ok(PatchRevertResult {
                    patch_id: patch_id.clone(),
                    success: true,
                    error: None,
                })
            }
            Err(e) => Ok(PatchRevertResult {
                patch_id: patch_id.clone(),
                success: false,
                error: Some(e.to_string()),
            }),
        }
    }

    /// Get history for a specific patch
    pub async fn get_history(&self, patch_id: &PatchId) -> Vec<PatchHistoryEntry> {
        let history = self.history.lock().await;
        history.iter()
            .filter(|e| &e.patch_id == patch_id)
            .cloned()
            .collect()
    }

    /// Get all history
    pub async fn get_all_history(&self) -> Vec<PatchHistoryEntry> {
        let history = self.history.lock().await;
        history.clone()
    }

    /// Create a backup of the original file
    async fn create_backup(&self, file_path: &Path, content: &str) -> Result<PathBuf> {
        tokio::fs::create_dir_all(&self.backup_dir).await?;

        let backup_name = format!(
            "{}_{}.bak",
            file_path.file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("unknown"),
            chrono::Utc::now().format("%Y%m%d_%H%M%S")
        );
        let backup_path = self.backup_dir.join(backup_name);

        tokio::fs::write(&backup_path, content).await?;

        Ok(backup_path)
    }

    /// Add entry to history
    async fn add_history(
        &self,
        patch_id: &PatchId,
        file_path: &Path,
        action: PatchAction,
        backup_path: Option<&PathBuf>,
    ) {
        let entry = PatchHistoryEntry {
            patch_id: patch_id.clone(),
            file_path: file_path.to_path_buf(),
            action,
            timestamp: Utc::now(),
            backup_path: backup_path.map(|p| p.clone()),
        };

        let mut history = self.history.lock().await;
        history.push(entry);

        // Trim history if too long
        let max = self.max_history;
        if history.len() > max {
            let drain_count = history.len() - max;
            history.drain(0..drain_count);
        }
    }
}

/// Generate a unified diff
fn generate_diff(original: &str, proposed: &str, file_path: &Path) -> String {
    let original_lines: Vec<&str> = original.lines().collect();
    let proposed_lines: Vec<&str> = proposed.lines().collect();

    let mut diff = String::new();
    let file_name = file_path.file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("file");

    diff.push_str(&format!("--- a/{}\n", file_name));
    diff.push_str(&format!("+++ b/{}\n", file_name));

    // Simple line-by-line diff
    let max_lines = original_lines.len().max(proposed_lines.len());

    let mut line_num = 1;
    let mut chunk_start = None;
    let mut chunk_lines: Vec<String> = Vec::new();

    for i in 0..max_lines {
        let orig = original_lines.get(i);
        let prop = proposed_lines.get(i);

        match (orig, prop) {
            (Some(o), Some(p)) if o == p => {
                // Unchanged line
                if chunk_start.is_some() {
                    chunk_lines.push(format!(" {}", o));
                }
                line_num += 1;
            }
            (Some(o), Some(_)) => {
                // Modified line
                if chunk_start.is_none() {
                    chunk_start = Some(line_num);
                }
                chunk_lines.push(format!("-{}", o));
                chunk_lines.push(format!("+{}", prop.unwrap()));
                line_num += 1;
            }
            (Some(o), None) => {
                // Deleted line
                if chunk_start.is_none() {
                    chunk_start = Some(line_num);
                }
                chunk_lines.push(format!("-{}", o));
            }
            (None, Some(p)) => {
                // Added line
                if chunk_start.is_none() {
                    chunk_start = Some(line_num);
                }
                chunk_lines.push(format!("+{}", p));
            }
            (None, None) => {}
        }
    }

    if let Some(start) = chunk_start {
        let count = chunk_lines.iter()
            .filter(|l| !l.starts_with('+'))
            .count();
        diff.push_str(&format!("@@ -{},{} +{},{} @@\n", start, count, start, chunk_lines.iter().filter(|l| !l.starts_with('-')).count()));
        for line in chunk_lines {
            diff.push_str(&line);
            diff.push('\n');
        }
    }

    diff
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[tokio::test]
    async fn test_propose_patch() {
        let dir = tempdir().unwrap();
        let manager = PatchManager::new(dir.path().join("backups"));

        let proposal = manager.propose(
            PathBuf::from("/test/file.txt"),
            "original\ncontent".to_string(),
            "new\ncontent".to_string(),
            Some("Test patch".to_string()),
            "test".to_string(),
        ).await.unwrap();

        assert_eq!(proposal.status, PatchStatus::Proposed);
        assert!(proposal.diff.contains("--- a/"));
    }

    #[tokio::test]
    async fn test_apply_patch() {
        let dir = tempdir().unwrap();
        let manager = PatchManager::new(dir.path().join("backups"));

        // Create test file
        let file_path = dir.path().join("test.txt");
        tokio::fs::write(&file_path, "original content").await.unwrap();

        let proposal = manager.propose(
            file_path.clone(),
            "original content".to_string(),
            "new content".to_string(),
            None,
            "test".to_string(),
        ).await.unwrap();

        let result = manager.apply(&proposal.id).await.unwrap();
        assert!(result.success);

        // Verify content changed
        let content = tokio::fs::read_to_string(&file_path).await.unwrap();
        assert_eq!(content, "new content");
    }

    #[tokio::test]
    async fn test_reject_patch() {
        let dir = tempdir().unwrap();
        let manager = PatchManager::new(dir.path().join("backups"));

        let proposal = manager.propose(
            PathBuf::from("/test/file.txt"),
            "original".to_string(),
            "new".to_string(),
            None,
            "test".to_string(),
        ).await.unwrap();

        manager.reject(&proposal.id, Some("Not needed".to_string())).await.unwrap();

        let proposals = manager.list_proposals().await;
        assert!(proposals.is_empty());
    }

    #[tokio::test]
    async fn test_revert_patch() {
        let dir = tempdir().unwrap();
        let manager = PatchManager::new(dir.path().join("backups"));

        let file_path = dir.path().join("test.txt");
        tokio::fs::write(&file_path, "original").await.unwrap();

        let proposal = manager.propose(
            file_path.clone(),
            "original".to_string(),
            "modified".to_string(),
            None,
            "test".to_string(),
        ).await.unwrap();

        manager.apply(&proposal.id).await.unwrap();

        let result = manager.revert(&proposal.id).await.unwrap();
        assert!(result.success);

        let content = tokio::fs::read_to_string(&file_path).await.unwrap();
        assert_eq!(content, "original");
    }

    #[test]
    fn test_generate_diff() {
        let diff = generate_diff(
            "line1\nline2\nline3",
            "line1\nmodified\nline3",
            &PathBuf::from("/test.txt"),
        );

        assert!(diff.contains("--- a/test.txt"));
        assert!(diff.contains("+++ b/test.txt"));
        assert!(diff.contains("-line2"));
        assert!(diff.contains("+modified"));
    }
}
