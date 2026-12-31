use serde::{Deserialize, Serialize};
use std::path::{Component, Path, PathBuf};
use thiserror::Error;
use tokio::process::Command;

#[derive(Debug, Error)]
pub enum WorkspaceError {
    #[error("Invalid path: {0}")]
    InvalidPath(String),
    #[error("Path escapes workspace root: {0}")]
    OutsideRoot(String),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("File exceeds size limit ({size} > {limit} bytes)")]
    TooLarge { size: u64, limit: u64 },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileDiffStat {
    pub path: String,
    pub added: u64,
    pub removed: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct DiffSummary {
    pub files: Vec<FileDiffStat>,
    pub total_added: u64,
    pub total_removed: u64,
    pub raw_diff: String,
}

/// Resolves a relative or absolute path strictly inside `root`, blocking `..` traversal
/// and canonical symlink escapes.
pub fn resolve_workspace_path(root: &Path, raw: &str) -> Result<PathBuf, WorkspaceError> {
    if raw.trim().is_empty() || raw.contains('\0') {
        return Err(WorkspaceError::InvalidPath(raw.to_string()));
    }
    let root_canon = root.canonicalize()?;
    let input = Path::new(raw);
    if input.components().any(|c| matches!(c, Component::ParentDir)) {
        return Err(WorkspaceError::OutsideRoot(raw.to_string()));
    }
    let joined = if input.is_absolute() {
        input.to_path_buf()
    } else {
        root_canon.join(input)
    };
    let resolved = if joined.exists() {
        joined.canonicalize()?
    } else if let Some(parent) = joined.parent() {
        if parent.exists() {
            let parent_canon = parent.canonicalize()?;
            let name = joined
                .file_name()
                .ok_or_else(|| WorkspaceError::InvalidPath(raw.to_string()))?;
            parent_canon.join(name)
        } else {
            joined
        }
    } else {
        joined
    };

    if !resolved.starts_with(&root_canon) {
        return Err(WorkspaceError::OutsideRoot(raw.to_string()));
    }
    Ok(resolved)
}

pub async fn read_text_file(
    root: &Path,
    rel_or_abs: &str,
    max_bytes: u64,
) -> Result<String, WorkspaceError> {
    let path = resolve_workspace_path(root, rel_or_abs)?;
    let meta = tokio::fs::metadata(&path).await?;
    if meta.len() > max_bytes {
        return Err(WorkspaceError::TooLarge {
            size: meta.len(),
            limit: max_bytes,
        });
    }
    Ok(tokio::fs::read_to_string(path).await?)
}

pub async fn write_text_file(
    root: &Path,
    rel_or_abs: &str,
    content: &str,
) -> Result<PathBuf, WorkspaceError> {
    let path = resolve_workspace_path(root, rel_or_abs)?;
    if let Some(parent) = path.parent() {
        tokio::fs::create_dir_all(parent).await?;
    }
    tokio::fs::write(&path, content).await?;
    Ok(path)
}

/// Replaces an exact `target` snippet inside a workspace-bounded text file and returns `(path, added_lines, removed_lines)`.
pub async fn edit_text_file(
    root: &Path,
    rel_or_abs: &str,
    target: &str,
    replacement: &str,
) -> Result<(PathBuf, usize, usize), WorkspaceError> {
    if target.is_empty() {
        return Err(WorkspaceError::InvalidPath("Empty edit target".to_string()));
    }
    let path = resolve_workspace_path(root, rel_or_abs)?;
    let current = tokio::fs::read_to_string(&path).await?;
    if !current.contains(target) {
        return Err(WorkspaceError::InvalidPath(format!(
            "Target text not found in {rel_or_abs}"
        )));
    }
    let updated = current.replacen(target, replacement, 1);
    tokio::fs::write(&path, &updated).await?;
    let added = replacement.lines().count().max(usize::from(!replacement.is_empty()));
    let removed = target.lines().count().max(1);
    Ok((path, added, removed))
}

/// Built-in OpenAI-compatible function schemas for local workspace coding tools.
pub fn builtin_coding_tools_schema() -> Vec<serde_json::Value> {
    vec![
        serde_json::json!({
            "type": "function",
            "function": {
                "name": "list_files",
                "description": "List files inside the active project workspace.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "query": { "type": "string", "description": "Optional substring filter." }
                    }
                }
            }
        }),
        serde_json::json!({
            "type": "function",
            "function": {
                "name": "read_file",
                "description": "Read a text file inside the active project workspace.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "path": { "type": "string" }
                    },
                    "required": ["path"]
                }
            }
        }),
        serde_json::json!({
            "type": "function",
            "function": {
                "name": "write_file",
                "description": "Create or overwrite a text file inside the active project workspace.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "path": { "type": "string" },
                        "content": { "type": "string" }
                    },
                    "required": ["path", "content"]
                }
            }
        }),
        serde_json::json!({
            "type": "function",
            "function": {
                "name": "edit_file",
                "description": "Replace an exact text snippet inside an existing workspace file.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "path": { "type": "string" },
                        "target": { "type": "string" },
                        "replacement": { "type": "string" }
                    },
                    "required": ["path", "target", "replacement"]
                }
            }
        }),
        serde_json::json!({
            "type": "function",
            "function": {
                "name": "run_command",
                "description": "Execute a shell command inside the active project directory.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "command": { "type": "string" }
                    },
                    "required": ["command"]
                }
            }
        }),
        serde_json::json!({
            "type": "function",
            "function": {
                "name": "task_plan",
                "description": "Create or update a short user-visible checklist of task steps.",
                "parameters": {
                    "type": "object",
                    "properties": {
                        "steps": {
                            "type": "array",
                            "items": {
                                "type": "object",
                                "properties": {
                                    "title": { "type": "string" },
                                    "state": { "type": "string", "enum": ["pending", "in_progress", "complete"] }
                                },
                                "required": ["title", "state"]
                            }
                        }
                    },
                    "required": ["steps"]
                }
            }
        }),
    ]
}

/// Parses `git diff --numstat` output lines into structured stats and totals.
pub fn parse_git_numstat(output: &str) -> (Vec<FileDiffStat>, u64, u64) {
    let mut files = Vec::new();
    let mut total_added = 0u64;
    let mut total_removed = 0u64;
    for line in output.lines() {
        let mut parts = line.splitn(3, '\t');
        let (Some(a), Some(r), Some(path)) = (parts.next(), parts.next(), parts.next()) else {
            continue;
        };
        let added = a.parse::<u64>().unwrap_or(0);
        let removed = r.parse::<u64>().unwrap_or(0);
        total_added += added;
        total_removed += removed;
        files.push(FileDiffStat {
            path: path.to_string(),
            added,
            removed,
        });
    }
    (files, total_added, total_removed)
}

pub async fn git_diff_summary(root: &Path) -> Result<DiffSummary, WorkspaceError> {
    let mut numstat_cmd = Command::new("git");
    crate::process_util::suppress_console_tokio(&mut numstat_cmd);
    let numstat = numstat_cmd
        .arg("-C")
        .arg(root)
        .args(["diff", "--numstat"])
        .output()
        .await?;
    let mut diff_cmd = Command::new("git");
    crate::process_util::suppress_console_tokio(&mut diff_cmd);
    let diff = diff_cmd
        .arg("-C")
        .arg(root)
        .arg("diff")
        .output()
        .await?;
    let numstat_str = String::from_utf8_lossy(&numstat.stdout);
    let (files, total_added, total_removed) = parse_git_numstat(&numstat_str);
    Ok(DiffSummary {
        files,
        total_added,
        total_removed,
        raw_diff: String::from_utf8_lossy(&diff.stdout).into_owned(),
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileSnapshot {
    pub rel_path: String,
    pub existed: bool,
    pub previous_content: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkspaceCheckpoint {
    pub id: String,
    pub label: String,
    pub files: Vec<FileSnapshot>,
}

/// Captures prior UTF-8 contents for up to 512 KB files strictly inside `root` before agent edits.
pub fn capture_workspace_checkpoint(
    root: &Path,
    label: impl Into<String>,
    rel_paths: &[&str],
) -> WorkspaceCheckpoint {
    let mut files = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for &rel in rel_paths {
        let trimmed = rel.trim();
        if trimmed.is_empty() || !seen.insert(trimmed.to_string()) {
            continue;
        }
        let Ok(full) = resolve_workspace_path(root, trimmed) else {
            continue;
        };
        if full.is_file() {
            if let Ok(meta) = std::fs::metadata(&full) {
                if meta.len() > 512 * 1024 {
                    continue;
                }
            }
            let prev = std::fs::read_to_string(&full).ok();
            if prev.is_some() {
                files.push(FileSnapshot {
                    rel_path: trimmed.to_string(),
                    existed: true,
                    previous_content: prev,
                });
            }
        } else {
            files.push(FileSnapshot {
                rel_path: trimmed.to_string(),
                existed: false,
                previous_content: None,
            });
        }
    }
    WorkspaceCheckpoint {
        id: uuid::Uuid::new_v4().simple().to_string(),
        label: label.into(),
        files,
    }
}

/// Restores all files captured in `cp` strictly inside `root` and returns the count restored.
pub fn restore_workspace_checkpoint(
    root: &Path,
    cp: &WorkspaceCheckpoint,
) -> Result<usize, WorkspaceError> {
    let mut count = 0usize;
    for snap in &cp.files {
        let full = resolve_workspace_path(root, &snap.rel_path)?;
        if snap.existed {
            if let Some(content) = &snap.previous_content {
                if let Some(parent) = full.parent() {
                    std::fs::create_dir_all(parent)?;
                }
                std::fs::write(&full, content)?;
                count += 1;
            }
        } else if full.is_file() {
            std::fs::remove_file(&full)?;
            count += 1;
        }
    }
    Ok(count)
}

pub fn save_checkpoints(path: &Path, list: &[WorkspaceCheckpoint]) -> Result<(), std::io::Error> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let json = serde_json::to_string_pretty(list)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    std::fs::write(path, json)
}

pub fn load_checkpoints(path: &Path) -> Vec<WorkspaceCheckpoint> {
    std::fs::read_to_string(path)
        .ok()
        .and_then(|raw| serde_json::from_str::<Vec<WorkspaceCheckpoint>>(&raw).ok())
        .unwrap_or_default()
}

/// Creates an isolated Git worktree branch for parallel `/swarm` agent edits without file collisions.
pub fn create_git_worktree(
    repo_root: &Path,
    branch: &str,
    target_dir: &Path,
) -> Result<(), WorkspaceError> {
    let valid_branch = !branch.trim().is_empty()
        && branch
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '/' | '.'));
    if !valid_branch {
        return Err(WorkspaceError::InvalidPath(format!(
            "Invalid branch name: {branch}"
        )));
    }
    let mut cmd = std::process::Command::new("git");
    crate::process_util::suppress_console(&mut cmd);
    let out = cmd
        .arg("-C")
        .arg(repo_root)
        .args(["worktree", "add", "-b", branch])
        .arg(target_dir)
        .output()?;
    if !out.status.success() {
        return Err(WorkspaceError::InvalidPath(
            String::from_utf8_lossy(&out.stderr).trim().to_string(),
        ));
    }
    Ok(())
}

/// Removes a previously created Git worktree cleanly.
pub fn remove_git_worktree(repo_root: &Path, target_dir: &Path) -> Result<(), WorkspaceError> {
    let mut cmd = std::process::Command::new("git");
    crate::process_util::suppress_console(&mut cmd);
    let out = cmd
        .arg("-C")
        .arg(repo_root)
        .args(["worktree", "remove", "--force"])
        .arg(target_dir)
        .output()?;
    if !out.status.success() {
        return Err(WorkspaceError::InvalidPath(
            String::from_utf8_lossy(&out.stderr).trim().to_string(),
        ));
    }
    Ok(())
}

/// Exports uncommitted changes against `HEAD` as a unified Git patch.
pub fn export_git_patch(repo_root: &Path) -> Result<String, WorkspaceError> {
    let mut cmd = std::process::Command::new("git");
    crate::process_util::suppress_console(&mut cmd);
    let out = cmd
        .arg("-C")
        .arg(repo_root)
        .args(["diff", "HEAD"])
        .output()?;
    if !out.status.success() {
        return Err(WorkspaceError::InvalidPath(
            String::from_utf8_lossy(&out.stderr).trim().to_string(),
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}
