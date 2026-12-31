use crate::slash::{CascadeOption, CascadeStep};
use std::collections::HashMap;
use std::process::Stdio;
use std::sync::atomic::{AtomicU64, Ordering};
use thiserror::Error;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::{Child, ChildStdin, ChildStdout, Command};
use tokio::sync::Mutex;

#[derive(Debug, Error)]
pub enum McpError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("MCP process closed stdout")]
    Eof,
    #[error("MCP RPC error {code}: {message}")]
    Rpc { code: i64, message: String },
}

/// Lightweight stdio JSON-RPC 2.0 MCP client for tools, prompts, and cascading `/` pickers.
pub struct McpStdioClient {
    _child: Child,
    stdin: Mutex<ChildStdin>,
    stdout: Mutex<BufReader<ChildStdout>>,
    next_id: AtomicU64,
}

impl McpStdioClient {
    pub async fn spawn(
        program: &str,
        args: &[&str],
        env: &HashMap<String, String>,
    ) -> Result<Self, McpError> {
        let mut cmd = Command::new(program);
        crate::process_util::suppress_console_tokio(&mut cmd);
        cmd.args(args)
            .envs(env)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .kill_on_drop(true);
        let mut child = cmd.spawn()?;
        let stdin = child.stdin.take().ok_or(McpError::Eof)?;
        let stdout = BufReader::new(child.stdout.take().ok_or(McpError::Eof)?);
        Ok(Self {
            _child: child,
            stdin: Mutex::new(stdin),
            stdout: Mutex::new(stdout),
            next_id: AtomicU64::new(1),
        })
    }

    pub async fn request(
        &self,
        method: &str,
        params: serde_json::Value,
    ) -> Result<serde_json::Value, McpError> {
        let id = self.next_id.fetch_add(1, Ordering::Relaxed);
        let payload = serde_json::json!({
            "jsonrpc": "2.0",
            "id": id,
            "method": method,
            "params": params,
        });
        let mut line = serde_json::to_string(&payload)?;
        line.push('\n');

        {
            let mut stdin = self.stdin.lock().await;
            stdin.write_all(line.as_bytes()).await?;
            stdin.flush().await?;
        }

        let mut stdout = self.stdout.lock().await;
        let mut resp_line = String::new();
        loop {
            resp_line.clear();
            let n = stdout.read_line(&mut resp_line).await?;
            if n == 0 {
                return Err(McpError::Eof);
            }
            let val: serde_json::Value = serde_json::from_str(resp_line.trim())?;
            if val.get("id").and_then(|v| v.as_u64()) != Some(id) {
                continue;
            }
            if let Some(err) = val.get("error") {
                return Err(McpError::Rpc {
                    code: err.get("code").and_then(|c| c.as_i64()).unwrap_or(-1),
                    message: err
                        .get("message")
                        .and_then(|m| m.as_str())
                        .unwrap_or("Unknown MCP error")
                        .to_string(),
                });
            }
            return Ok(val.get("result").cloned().unwrap_or(serde_json::Value::Null));
        }
    }

    pub async fn initialize(&self) -> Result<serde_json::Value, McpError> {
        self.request(
            "initialize",
            serde_json::json!({
                "protocolVersion": "2024-11-05",
                "capabilities": {},
                "clientInfo": { "name": "kayriva-rs", "version": env!("CARGO_PKG_VERSION") }
            }),
        )
        .await
    }

    pub async fn list_tools(&self) -> Result<serde_json::Value, McpError> {
        self.request("tools/list", serde_json::json!({})).await
    }

    pub async fn list_prompts(&self) -> Result<serde_json::Value, McpError> {
        self.request("prompts/list", serde_json::json!({})).await
    }

    pub async fn call_tool(
        &self,
        name: &str,
        arguments: serde_json::Value,
    ) -> Result<serde_json::Value, McpError> {
        self.request(
            "tools/call",
            serde_json::json!({
                "name": name,
                "arguments": arguments,
            }),
        )
        .await
    }

    /// Resolves one dynamic cascading `/` picker step (e.g. `mmbridge` `list_projects` -> `list_conversations`).
    pub async fn resolve_cascade_step(
        &self,
        step: &CascadeStep,
        prior_params: &HashMap<String, String>,
    ) -> Result<Vec<CascadeOption>, McpError> {
        let mut args = serde_json::Map::new();
        if let Some(dep) = &step.depends_on {
            if let Some(val) = prior_params.get(dep) {
                args.insert(dep.clone(), serde_json::Value::String(val.clone()));
            }
        }
        let result = self
            .call_tool(&step.resolver_tool, serde_json::Value::Object(args))
            .await?;
        let mut options = Vec::new();
        let items = result
            .get("structuredContent")
            .and_then(|v| v.as_array())
            .or_else(|| result.get("items").and_then(|v| v.as_array()))
            .or_else(|| result.as_array());
        if let Some(list) = items {
            for item in list {
                if let Some(s) = item.as_str() {
                    options.push(CascadeOption {
                        value: s.to_string(),
                        label: s.to_string(),
                        hint: String::new(),
                    });
                } else if let Some(obj) = item.as_object() {
                    let value = obj
                        .get("id")
                        .or_else(|| obj.get("value"))
                        .or_else(|| obj.get("name"))
                        .and_then(|v| v.as_str())
                        .unwrap_or_default()
                        .to_string();
                    if value.is_empty() {
                        continue;
                    }
                    let label = obj
                        .get("title")
                        .or_else(|| obj.get("label"))
                        .or_else(|| obj.get("name"))
                        .and_then(|v| v.as_str())
                        .unwrap_or(&value)
                        .to_string();
                    let hint = obj
                        .get("hint")
                        .or_else(|| obj.get("description"))
                        .and_then(|v| v.as_str())
                        .unwrap_or_default()
                        .to_string();
                    options.push(CascadeOption { value, label, hint });
                }
            }
        }
        Ok(options)
    }
}
