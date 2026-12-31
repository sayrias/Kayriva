use crate::sse::{SseEvent, SseParser};
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use std::time::Duration;
use thiserror::Error;
use tokio::sync::mpsc;

#[derive(Debug, Error)]
pub enum InferenceError {
    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),
    #[error("HTTP {status}: {message}")]
    HttpStatus { status: u16, message: String },
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatRequest {
    pub model: String,
    pub messages: Vec<serde_json::Value>,
    #[serde(default = "default_temperature")]
    pub temperature: f64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<u32>,
    #[serde(default)]
    pub deep_thinking: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tools: Option<Vec<serde_json::Value>>,
}

fn default_temperature() -> f64 {
    0.6
}

impl ChatRequest {
    pub fn to_openai_payload(&self) -> serde_json::Value {
        let mut obj = serde_json::json!({
            "model": self.model,
            "messages": self.messages,
            "temperature": self.temperature,
            "stream": true,
            "stream_options": { "include_usage": true },
            "chat_template_kwargs": { "enable_thinking": self.deep_thinking },
        });
        if let Some(max_tokens) = self.max_tokens {
            obj["max_tokens"] = serde_json::json!(max_tokens);
        }
        if let Some(tools) = &self.tools {
            if !tools.is_empty() {
                obj["tools"] = serde_json::json!(tools);
                obj["tool_choice"] = serde_json::json!("auto");
            }
        }
        obj
    }
}

fn normalize_openai_base(base_url: &str) -> String {
    let trimmed = base_url.trim().trim_end_matches('/');
    if trimmed.ends_with("/v1") {
        trimmed.to_string()
    } else {
        format!("{trimmed}/v1")
    }
}

fn normalize_agent_root(base_url: &str) -> String {
    let trimmed = base_url.trim().trim_end_matches('/');
    trimmed
        .strip_suffix("/v1")
        .unwrap_or(trimmed)
        .trim_end_matches('/')
        .to_string()
}

fn extract_error_message(body: &str) -> String {
    if let Ok(val) = serde_json::from_str::<serde_json::Value>(body) {
        if let Some(msg) = val
            .get("error")
            .and_then(|e| e.get("message").or(Some(e)))
            .and_then(|m| m.as_str())
        {
            return msg.to_string();
        }
        if let Some(msg) = val.get("message").and_then(|m| m.as_str()) {
            return msg.to_string();
        }
    }
    let trimmed = body.trim();
    if trimmed.is_empty() {
        "Empty error response".to_string()
    } else {
        trimmed.chars().take(400).collect()
    }
}

/// Streams OpenAI-compatible `/chat/completions` SSE events incrementally with zero full-body buffering.
pub async fn stream_chat(
    client: &reqwest::Client,
    base_url: &str,
    api_key: &str,
    req: &ChatRequest,
) -> Result<mpsc::Receiver<Result<SseEvent, InferenceError>>, InferenceError> {
    let url = format!("{}/chat/completions", normalize_openai_base(base_url));
    let mut builder = client.post(url).json(&req.to_openai_payload());
    if !api_key.trim().is_empty() {
        builder = builder.bearer_auth(api_key.trim());
    }
    let resp = builder.send().await?;
    let status = resp.status();
    if !status.is_success() {
        let code = status.as_u16();
        let body = resp.text().await.unwrap_or_default();
        return Err(InferenceError::HttpStatus {
            status: code,
            message: extract_error_message(&body),
        });
    }

    let (tx, rx) = mpsc::channel(64);
    let mut stream = resp.bytes_stream();
    tokio::spawn(async move {
        let mut parser = SseParser::new();
        let mut saw_done = false;
        while let Some(item) = stream.next().await {
            match item {
                Ok(chunk) => {
                    let text = String::from_utf8_lossy(&chunk);
                    for ev in parser.feed(&text) {
                        if matches!(ev, SseEvent::Done) {
                            saw_done = true;
                        }
                        if tx.send(Ok(ev)).await.is_err() {
                            return;
                        }
                    }
                }
                Err(err) => {
                    let _ = tx.send(Err(InferenceError::Http(err))).await;
                    return;
                }
            }
        }
        if !saw_done {
            let _ = tx.send(Ok(SseEvent::Done)).await;
        }
    });
    Ok(rx)
}

/// Client for Kayriva's `/kayriva/v1/*` remote GPU agent API.
#[derive(Clone)]
pub struct RemoteAgentClient {
    client: reqwest::Client,
    root_url: String,
    api_key: String,
}

impl RemoteAgentClient {
    pub fn new(client: reqwest::Client, base_url: impl Into<String>, api_key: impl Into<String>) -> Self {
        Self {
            client,
            root_url: normalize_agent_root(&base_url.into()),
            api_key: api_key.into().trim().to_string(),
        }
    }

    fn url(&self, path: &str) -> String {
        format!("{}{}", self.root_url, path)
    }

    async fn get_json(&self, path: &str) -> Result<serde_json::Value, InferenceError> {
        let mut last_err: Option<InferenceError> = None;
        for attempt in 0..3u64 {
            let mut req = self.client.get(self.url(path));
            if !self.api_key.is_empty() {
                req = req.bearer_auth(&self.api_key);
            }
            match req.send().await {
                Ok(resp) => {
                    let status = resp.status();
                    if status.is_success() {
                        return Ok(resp.json().await?);
                    }
                    let code = status.as_u16();
                    let body = resp.text().await.unwrap_or_default();
                    let err = InferenceError::HttpStatus {
                        status: code,
                        message: extract_error_message(&body),
                    };
                    if matches!(code, 502 | 503 | 530) && attempt < 2 {
                        last_err = Some(err);
                        tokio::time::sleep(Duration::from_millis(200 * (attempt + 1))).await;
                        continue;
                    }
                    return Err(err);
                }
                Err(err) => {
                    if attempt < 2 {
                        last_err = Some(InferenceError::Http(err));
                        tokio::time::sleep(Duration::from_millis(200 * (attempt + 1))).await;
                        continue;
                    }
                    return Err(InferenceError::Http(err));
                }
            }
        }
        Err(last_err.unwrap_or_else(|| InferenceError::HttpStatus {
            status: 503,
            message: "Remote request failed".to_string(),
        }))
    }

    async fn post_json(
        &self,
        path: &str,
        body: serde_json::Value,
    ) -> Result<serde_json::Value, InferenceError> {
        let mut req = self.client.post(self.url(path)).json(&body);
        if !self.api_key.is_empty() {
            req = req.bearer_auth(&self.api_key);
        }
        let resp = req.send().await?;
        let status = resp.status();
        if !status.is_success() {
            let code = status.as_u16();
            let raw = resp.text().await.unwrap_or_default();
            return Err(InferenceError::HttpStatus {
                status: code,
                message: extract_error_message(&raw),
            });
        }
        Ok(resp.json().await?)
    }

    pub async fn status(&self) -> Result<serde_json::Value, InferenceError> {
        self.get_json("/kayriva/v1/status").await
    }

    pub async fn list_dirs(&self, path: Option<&str>) -> Result<serde_json::Value, InferenceError> {
        let mut endpoint = "/kayriva/v1/fs/dirs".to_string();
        if let Some(p) = path {
            if !p.is_empty() {
                endpoint = format!("{endpoint}?path={p}");
            }
        }
        self.get_json(&endpoint).await
    }

    pub async fn list_local_models(&self) -> Result<serde_json::Value, InferenceError> {
        self.get_json("/kayriva/v1/models/local").await
    }

    pub async fn start_download(
        &self,
        body: serde_json::Value,
    ) -> Result<serde_json::Value, InferenceError> {
        self.post_json("/kayriva/v1/models/download", body).await
    }

    pub async fn download_status(&self, job_id: &str) -> Result<serde_json::Value, InferenceError> {
        self.get_json(&format!("/kayriva/v1/downloads/{job_id}")).await
    }

    pub async fn cancel_download(&self, job_id: &str) -> Result<serde_json::Value, InferenceError> {
        self.post_json(
            &format!("/kayriva/v1/downloads/{job_id}/cancel"),
            serde_json::json!({}),
        )
        .await
    }

    pub async fn load_model(
        &self,
        body: serde_json::Value,
    ) -> Result<serde_json::Value, InferenceError> {
        self.post_json("/kayriva/v1/models/load", body).await
    }

    pub async fn unload_model(&self) -> Result<serde_json::Value, InferenceError> {
        self.post_json("/kayriva/v1/models/unload", serde_json::json!({}))
            .await
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubagentSpec {
    pub id: String,
    pub role: String,
    pub system_prompt: String,
    pub user_prompt: String,
    #[serde(default)]
    pub base_url: Option<String>,
    #[serde(default)]
    pub api_key: Option<String>,
    #[serde(default)]
    pub model: Option<String>,
    #[serde(default)]
    pub server_label: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SubagentResult {
    pub id: String,
    pub role: String,
    pub output: String,
    pub ok: bool,
    #[serde(default)]
    pub server_label: String,
    #[serde(default)]
    pub elapsed_ms: u64,
    #[serde(default)]
    pub approx_tokens: usize,
}

/// Performs a single non-streaming OpenAI-compatible `/chat/completions` call and returns assistant text.
pub async fn complete_chat_once(
    client: &reqwest::Client,
    base_url: &str,
    api_key: &str,
    req: &ChatRequest,
) -> Result<String, InferenceError> {
    let url = format!("{}/chat/completions", normalize_openai_base(base_url));
    let mut payload = req.to_openai_payload();
    payload["stream"] = serde_json::json!(false);
    if let Some(obj) = payload.as_object_mut() {
        obj.remove("stream_options");
    }
    let mut builder = client.post(url).json(&payload);
    if !api_key.trim().is_empty() {
        builder = builder.bearer_auth(api_key.trim());
    }
    let resp = builder.send().await?;
    let status = resp.status();
    if !status.is_success() {
        let code = status.as_u16();
        let body = resp.text().await.unwrap_or_default();
        return Err(InferenceError::HttpStatus {
            status: code,
            message: extract_error_message(&body),
        });
    }
    let val: serde_json::Value = resp.json().await?;
    let content = val
        .get("choices")
        .and_then(|c| c.as_array())
        .and_then(|arr| arr.first())
        .and_then(|first| first.get("message"))
        .and_then(|msg| msg.get("content"))
        .and_then(|t| t.as_str())
        .unwrap_or("")
        .trim()
        .to_string();
    Ok(content)
}

/// Runs multiple role-specific subagent completions concurrently (bounded to 3 in parallel),
/// recording each worker inside `TaskRegistry` when supplied and preserving spec ordering.
pub async fn run_parallel_subagents(
    client: &reqwest::Client,
    base_url: &str,
    api_key: &str,
    model: &str,
    specs: Vec<SubagentSpec>,
    registry: Option<&crate::tasks::TaskRegistry>,
) -> Vec<SubagentResult> {
    let mut join_set = tokio::task::JoinSet::new();
    let sem = std::sync::Arc::new(tokio::sync::Semaphore::new(3));
    for (idx, spec) in specs.into_iter().enumerate() {
        let c = client.clone();
        let base = spec
            .base_url
            .clone()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| base_url.to_string());
        let key = spec
            .api_key
            .clone()
            .unwrap_or_else(|| api_key.to_string());
        let mdl = spec
            .model
            .clone()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| model.to_string());
        let srv_label = spec.server_label.clone().unwrap_or_default();
        let reg = registry.cloned();
        let permit_sem = sem.clone();
        join_set.spawn(async move {
            let _permit = permit_sem.acquire_owned().await.ok();
            if let Some(r) = &reg {
                let title = if srv_label.is_empty() {
                    spec.role.clone()
                } else {
                    format!("{} · {}", spec.role, srv_label)
                };
                r.register(&spec.id, &title, crate::tasks::TaskKind::Subagent)
                    .await;
            }
            let req = ChatRequest {
                model: mdl,
                messages: vec![
                    serde_json::json!({"role": "system", "content": spec.system_prompt}),
                    serde_json::json!({"role": "user", "content": spec.user_prompt}),
                ],
                temperature: 0.4,
                max_tokens: Some(700),
                deep_thinking: false,
                tools: None,
            };
            let started = std::time::Instant::now();
            let res = match tokio::time::timeout(
                Duration::from_secs(90),
                complete_chat_once(&c, &base, &key, &req),
            )
            .await
            {
                Ok(Ok(txt)) => {
                    let elapsed_ms = started.elapsed().as_millis() as u64;
                    let approx_tokens = (txt.chars().count() / 4).max(1);
                    if let Some(r) = &reg {
                        r.finish(&spec.id, crate::tasks::TaskState::Completed, "ok")
                            .await;
                    }
                    SubagentResult {
                        id: spec.id,
                        role: spec.role,
                        output: txt,
                        ok: true,
                        server_label: srv_label,
                        elapsed_ms,
                        approx_tokens,
                    }
                }
                Ok(Err(e)) => {
                    let elapsed_ms = started.elapsed().as_millis() as u64;
                    let msg = e.to_string();
                    if let Some(r) = &reg {
                        r.finish(&spec.id, crate::tasks::TaskState::Failed, &msg)
                            .await;
                    }
                    SubagentResult {
                        id: spec.id,
                        role: spec.role,
                        output: msg,
                        ok: false,
                        server_label: srv_label,
                        elapsed_ms,
                        approx_tokens: 0,
                    }
                }
                Err(_) => {
                    let elapsed_ms = started.elapsed().as_millis() as u64;
                    let msg = "Subagent timed out (90s)".to_string();
                    if let Some(r) = &reg {
                        r.finish(&spec.id, crate::tasks::TaskState::Failed, &msg)
                            .await;
                    }
                    SubagentResult {
                        id: spec.id,
                        role: spec.role,
                        output: msg,
                        ok: false,
                        server_label: srv_label,
                        elapsed_ms,
                        approx_tokens: 0,
                    }
                }
            };
            (idx, res)
        });
    }
    let mut ordered = Vec::new();
    while let Some(Ok(item)) = join_set.join_next().await {
        ordered.push(item);
    }
    ordered.sort_by_key(|(i, _)| *i);
    ordered.into_iter().map(|(_, r)| r).collect()
}
