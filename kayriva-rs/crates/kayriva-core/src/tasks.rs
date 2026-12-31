use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::Path;
use std::process::Stdio;
use std::sync::Arc;
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Command;
use tokio::sync::{broadcast, watch, RwLock};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskKind {
    Command,
    Download,
    Subagent,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskState {
    Running,
    Completed,
    Failed,
    Cancelled,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TaskSnapshot {
    pub id: String,
    pub title: String,
    pub kind: TaskKind,
    pub state: TaskState,
    pub summary: String,
    #[serde(default)]
    pub log_tail: Vec<String>,
}

const MAX_LOG_TAIL: usize = 60;

/// Reactive registry for background tasks and isolated subagents (no polling).
#[derive(Clone)]
pub struct TaskRegistry {
    inner: Arc<RwLock<HashMap<String, TaskSnapshot>>>,
    cancels: Arc<RwLock<HashMap<String, watch::Sender<bool>>>>,
    events: broadcast::Sender<TaskSnapshot>,
}

impl Default for TaskRegistry {
    fn default() -> Self {
        Self::new()
    }
}

impl TaskRegistry {
    pub fn new() -> Self {
        let (events, _) = broadcast::channel(256);
        Self {
            inner: Arc::new(RwLock::new(HashMap::new())),
            cancels: Arc::new(RwLock::new(HashMap::new())),
            events,
        }
    }

    pub fn subscribe(&self) -> broadcast::Receiver<TaskSnapshot> {
        self.events.subscribe()
    }

    pub async fn register(
        &self,
        id: impl Into<String>,
        title: impl Into<String>,
        kind: TaskKind,
    ) -> TaskSnapshot {
        let snap = TaskSnapshot {
            id: id.into(),
            title: title.into(),
            kind,
            state: TaskState::Running,
            summary: String::new(),
            log_tail: Vec::new(),
        };
        self.inner
            .write()
            .await
            .insert(snap.id.clone(), snap.clone());
        let _ = self.events.send(snap.clone());
        snap
    }

    pub async fn append_log(&self, id: &str, line: impl Into<String>) {
        let mut map = self.inner.write().await;
        if let Some(entry) = map.get_mut(id) {
            if entry.log_tail.len() >= MAX_LOG_TAIL {
                entry.log_tail.remove(0);
            }
            entry.log_tail.push(line.into());
            let _ = self.events.send(entry.clone());
        }
    }

    pub async fn finish(
        &self,
        id: &str,
        state: TaskState,
        summary: impl Into<String>,
    ) -> Option<TaskSnapshot> {
        self.cancels.write().await.remove(id);
        let mut map = self.inner.write().await;
        let entry = map.get_mut(id)?;
        entry.state = state;
        entry.summary = summary.into();
        let snap = entry.clone();
        let _ = self.events.send(snap.clone());
        Some(snap)
    }

    pub async fn cancel(&self, id: &str) -> bool {
        let sender = self.cancels.read().await.get(id).cloned();
        if let Some(tx) = sender {
            let _ = tx.send(true);
            return true;
        }
        false
    }

    pub async fn get(&self, id: &str) -> Option<TaskSnapshot> {
        self.inner.read().await.get(id).cloned()
    }

    pub async fn list(&self) -> Vec<TaskSnapshot> {
        self.inner.read().await.values().cloned().collect()
    }

    /// Spawns a cancellable shell command in the background and streams stdout/stderr lines
    /// into `log_tail` while notifying subscribers reactively.
    pub async fn spawn_background_command(
        &self,
        id: impl Into<String>,
        title: impl Into<String>,
        cwd: &Path,
        command: impl Into<String>,
    ) -> TaskSnapshot {
        let task_id = id.into();
        let snap = self.register(&task_id, title, TaskKind::Command).await;
        let (cancel_tx, mut cancel_rx) = watch::channel(false);
        self.cancels.write().await.insert(task_id.clone(), cancel_tx);

        let reg = self.clone();
        let cwd = cwd.to_path_buf();
        let cmd_str = command.into();

        tokio::spawn(async move {
            let mut cmd = if cfg!(windows) {
                let mut c = Command::new("cmd");
                c.args(["/C", &cmd_str]);
                c
            } else {
                let mut c = Command::new("bash");
                c.args(["-lc", &cmd_str]);
                c
            };
            crate::process_util::suppress_console_tokio(&mut cmd);
            cmd.current_dir(&cwd)
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .kill_on_drop(true);

            let mut child = match cmd.spawn() {
                Ok(c) => c,
                Err(err) => {
                    reg.finish(&task_id, TaskState::Failed, format!("spawn error: {err}"))
                        .await;
                    return;
                }
            };

            let stdout = child.stdout.take();
            let stderr = child.stderr.take();
            let reg_out = reg.clone();
            let id_out = task_id.clone();
            let out_task = tokio::spawn(async move {
                if let Some(pipe) = stdout {
                    let mut lines = BufReader::new(pipe).lines();
                    while let Ok(Some(line)) = lines.next_line().await {
                        reg_out.append_log(&id_out, line).await;
                    }
                }
            });
            let reg_err = reg.clone();
            let id_err = task_id.clone();
            let err_task = tokio::spawn(async move {
                if let Some(pipe) = stderr {
                    let mut lines = BufReader::new(pipe).lines();
                    while let Ok(Some(line)) = lines.next_line().await {
                        reg_err.append_log(&id_err, line).await;
                    }
                }
            });

            tokio::select! {
                status = child.wait() => {
                    let _ = out_task.await;
                    let _ = err_task.await;
                    match status {
                        Ok(s) if s.success() => {
                            reg.finish(&task_id, TaskState::Completed, "exit 0").await;
                        }
                        Ok(s) => {
                            reg.finish(
                                &task_id,
                                TaskState::Failed,
                                format!("exit {}", s.code().unwrap_or(-1)),
                            )
                            .await;
                        }
                        Err(e) => {
                            reg.finish(&task_id, TaskState::Failed, e.to_string()).await;
                        }
                    }
                }
                _ = cancel_rx.changed() => {
                    let _ = child.kill().await;
                    let _ = out_task.await;
                    let _ = err_task.await;
                    reg.finish(&task_id, TaskState::Cancelled, "cancelled").await;
                }
            }
        });

        snap
    }
}

/// Fires a non-blocking OS desktop notification when available (`notify-send` on Linux, `osascript` on macOS).
/// Disabled during `cargo test` so automated runs never emit desktop popups.
pub fn send_desktop_notification(title: impl Into<String>, body: impl Into<String>) {
    #[cfg(test)]
    {
        let _ = (title.into(), body.into());
        return;
    }
    #[cfg(not(test))]
    {
        let title = title.into();
        let body = body.into();
        let Ok(handle) = tokio::runtime::Handle::try_current() else {
            return;
        };
        handle.spawn(async move {
            #[cfg(target_os = "linux")]
            {
                let _ = tokio::process::Command::new("notify-send")
                    .args(["-a", "Kayriva", &title, &body])
                    .output()
                    .await;
            }
            #[cfg(target_os = "macos")]
            {
                let script = format!("display notification {:?} with title {:?}", body, title);
                let _ = tokio::process::Command::new("osascript")
                    .args(["-e", &script])
                    .output()
                    .await;
            }
            #[cfg(target_os = "windows")]
            {
                let safe_title = title.replace('\'', "''").replace('<', "").replace('>', "");
                let safe_body = body.replace('\'', "''").replace('<', "").replace('>', "");
                let ps = format!(
                    "[Windows.UI.Notifications.ToastNotificationManager, Windows.UI.Notifications, ContentType = WindowsRuntime] > $null; \
                     $t = [Windows.UI.Notifications.ToastNotificationManager]::GetTemplateContent([Windows.UI.Notifications.ToastTemplateType]::ToastText02); \
                     $nodes = $t.GetElementsByTagName('text'); \
                     $nodes.Item(0).AppendChild($t.CreateTextNode('{safe_title}')) > $null; \
                     $nodes.Item(1).AppendChild($t.CreateTextNode('{safe_body}')) > $null; \
                     $toast = [Windows.UI.Notifications.ToastNotification]::new($t); \
                     [Windows.UI.Notifications.ToastNotificationManager]::CreateToastNotifier('Kayriva').Show($toast)"
                );
                let mut ps_cmd = tokio::process::Command::new("powershell");
                crate::process_util::suppress_console_tokio(&mut ps_cmd);
                let _ = ps_cmd
                    .args(["-NoProfile", "-WindowStyle", "Hidden", "-Command", &ps])
                    .output()
                    .await;
            }
        });
    }
}
