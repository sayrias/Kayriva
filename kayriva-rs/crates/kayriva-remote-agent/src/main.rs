use axum::{
    body::Body,
    extract::{Path as AxumPath, Query, State},
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use kayriva_core::{download_parallel, DownloadPhase, DownloadProgress, DownloadSpec};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    net::SocketAddr,
    path::{Component, Path, PathBuf},
    process::Stdio,
    sync::Arc,
};
use subtle::ConstantTimeEq;
use tokio::{
    process::{Child, Command},
    sync::{watch, Mutex, RwLock},
    task::JoinHandle,
};

#[derive(Clone, Default)]
struct ModelRuntimeState {
    phase: String,
    active_model: String,
    last_error: String,
    log_tail: Vec<String>,
    upstream_url: Option<String>,
}

impl ModelRuntimeState {
    fn idle() -> Self {
        Self {
            phase: "idle".to_string(),
            active_model: String::new(),
            last_error: String::new(),
            log_tail: Vec::new(),
            upstream_url: None,
        }
    }

    fn push_log(&mut self, line: impl Into<String>) {
        if self.log_tail.len() >= 40 {
            self.log_tail.remove(0);
        }
        self.log_tail.push(line.into());
    }
}

struct DownloadJob {
    rx: watch::Receiver<DownloadProgress>,
    tx: watch::Sender<DownloadProgress>,
    handle: JoinHandle<()>,
}

#[derive(Clone)]
struct AgentState {
    api_key: String,
    label: String,
    allow_roots: Vec<PathBuf>,
    downloads: Arc<RwLock<HashMap<String, DownloadJob>>>,
    runtime: Arc<RwLock<ModelRuntimeState>>,
    child: Arc<Mutex<Option<Child>>>,
    client: reqwest::Client,
}

#[derive(Serialize)]
struct StatusResponse {
    ok: bool,
    agent: &'static str,
    version: &'static str,
    label: String,
    allowed_roots: Vec<String>,
    model_phase: String,
    active_model: String,
    last_error: String,
    log_tail: Vec<String>,
}

#[derive(Deserialize)]
struct DirQuery {
    path: Option<String>,
}

#[derive(Deserialize)]
struct DownloadRequest {
    url: String,
    target_dir: String,
    filename: String,
    #[serde(default)]
    expected_size: u64,
    #[serde(default)]
    sha256: Option<String>,
    #[serde(default = "default_streams")]
    streams: usize,
}

#[derive(Deserialize)]
struct LoadModelRequest {
    model_path: String,
    #[serde(default = "default_context")]
    max_model_len: u32,
    #[serde(default)]
    upstream_url: Option<String>,
}

fn default_streams() -> usize {
    8
}

fn default_context() -> u32 {
    16384
}

fn generate_session_api_key() -> String {
    format!("sk-kayriva-{}", uuid::Uuid::new_v4().simple())
}

fn is_loopback_upstream(raw: &str) -> bool {
    let trimmed = raw.trim().to_ascii_lowercase();
    let Some(rest) = trimmed.strip_prefix("http://") else {
        return false;
    };
    let host_port = rest.split('/').next().unwrap_or("");
    let host = if let Some(after) = host_port.strip_prefix('[') {
        after.split(']').next().unwrap_or("")
    } else {
        host_port.split(':').next().unwrap_or("")
    };
    matches!(host, "127.0.0.1" | "localhost" | "::1")
}

fn is_allowed_download_url(raw: &str) -> bool {
    let trimmed = raw.trim().to_ascii_lowercase();
    let Some(rest) = trimmed.strip_prefix("https://") else {
        return false;
    };
    let host_port = rest.split('/').next().unwrap_or("");
    if host_port.contains('@') {
        return false;
    }
    let host = host_port.split(':').next().unwrap_or("");
    host == "huggingface.co"
        || host == "hf.co"
        || host.ends_with(".huggingface.co")
        || host == "github.com"
        || host.ends_with(".githubusercontent.com")
}

fn is_authorized(headers: &HeaderMap, expected_key: &str) -> bool {
    let Some(raw) = headers.get("authorization").and_then(|v| v.to_str().ok()) else {
        return false;
    };
    let Some(token) = raw.strip_prefix("Bearer ").map(str::trim) else {
        return false;
    };
    token.as_bytes().ct_eq(expected_key.as_bytes()).into()
}

fn unauthorized() -> (StatusCode, Json<serde_json::Value>) {
    (
        StatusCode::UNAUTHORIZED,
        Json(serde_json::json!({"error": {"message": "Unauthorized"}})),
    )
}

fn resolve_allowed_path(raw: &str, allow_roots: &[PathBuf]) -> Result<PathBuf, &'static str> {
    if raw.trim().is_empty() || raw.contains('\0') {
        return Err("Invalid path");
    }
    let candidate = Path::new(raw);
    if candidate.components().any(|c| matches!(c, Component::ParentDir)) {
        return Err("Path traversal is not allowed");
    }
    let normalized = candidate
        .canonicalize()
        .unwrap_or_else(|_| candidate.to_path_buf());
    for root in allow_roots {
        let root_norm = root.canonicalize().unwrap_or_else(|_| root.clone());
        if normalized.starts_with(&root_norm) {
            return Ok(normalized);
        }
    }
    Err("Path is outside allowed roots")
}

async fn status(
    State(state): State<AgentState>,
    headers: HeaderMap,
) -> Result<Json<StatusResponse>, (StatusCode, Json<serde_json::Value>)> {
    if !is_authorized(&headers, &state.api_key) {
        return Err(unauthorized());
    }
    let rt = state.runtime.read().await;
    Ok(Json(StatusResponse {
        ok: true,
        agent: "kayriva-remote-agent-rs",
        version: env!("CARGO_PKG_VERSION"),
        label: state.label.clone(),
        allowed_roots: state
            .allow_roots
            .iter()
            .map(|p| p.to_string_lossy().to_string())
            .collect(),
        model_phase: rt.phase.clone(),
        active_model: rt.active_model.clone(),
        last_error: rt.last_error.clone(),
        log_tail: rt.log_tail.clone(),
    }))
}

/// Public readiness probe used by Cloudflare tunnels & health checks (no auth required).
async fn list_openai_models(State(state): State<AgentState>) -> Json<serde_json::Value> {
    let rt = state.runtime.read().await;
    let mut data = Vec::new();
    if rt.phase == "ready" && !rt.active_model.is_empty() {
        data.push(serde_json::json!({
            "id": rt.active_model,
            "object": "model",
            "owned_by": "kayriva-remote-agent-rs",
        }));
    }
    Json(serde_json::json!({
        "object": "list",
        "data": data,
    }))
}

async fn list_dirs(
    State(state): State<AgentState>,
    headers: HeaderMap,
    Query(query): Query<DirQuery>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    if !is_authorized(&headers, &state.api_key) {
        return Err(unauthorized());
    }
    let raw = query
        .path
        .unwrap_or_else(|| state.allow_roots[0].to_string_lossy().to_string());
    let target = resolve_allowed_path(&raw, &state.allow_roots)
        .map_err(|e| (StatusCode::BAD_REQUEST, Json(serde_json::json!({"error": e}))))?;
    let mut dirs = Vec::new();
    if let Ok(mut rd) = tokio::fs::read_dir(&target).await {
        while let Ok(Some(entry)) = rd.next_entry().await {
            if let Ok(ft) = entry.file_type().await {
                if ft.is_dir() {
                    let name = entry.file_name().to_string_lossy().to_string();
                    if !name.starts_with('.') {
                        dirs.push(serde_json::json!({
                            "name": name,
                            "path": entry.path().to_string_lossy().to_string(),
                        }));
                    }
                }
            }
        }
    }
    Ok(Json(serde_json::json!({
        "path": target.to_string_lossy().to_string(),
        "dirs": dirs,
    })))
}

async fn scan_gguf_models(root: &Path, depth: usize, out: &mut Vec<serde_json::Value>) {
    if depth == 0 {
        return;
    }
    let Ok(mut rd) = tokio::fs::read_dir(root).await else {
        return;
    };
    while let Ok(Some(entry)) = rd.next_entry().await {
        let path = entry.path();
        let Ok(ft) = entry.file_type().await else {
            continue;
        };
        if ft.is_dir() {
            let name = entry.file_name().to_string_lossy().to_string();
            if !name.starts_with('.') {
                Box::pin(scan_gguf_models(&path, depth - 1, out)).await;
            }
        } else if ft.is_file() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.to_ascii_lowercase().ends_with(".gguf") {
                let size_bytes = entry.metadata().await.map(|m| m.len()).unwrap_or(0);
                out.push(serde_json::json!({
                    "name": name,
                    "path": path.to_string_lossy().to_string(),
                    "size_bytes": size_bytes,
                    "is_mmproj": name.to_ascii_lowercase().contains("mmproj"),
                }));
            }
        }
    }
}

async fn list_local_models(
    State(state): State<AgentState>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    if !is_authorized(&headers, &state.api_key) {
        return Err(unauthorized());
    }
    let mut models = Vec::new();
    for root in &state.allow_roots {
        scan_gguf_models(root, 4, &mut models).await;
    }
    Ok(Json(serde_json::json!({ "models": models })))
}

async fn start_download(
    State(state): State<AgentState>,
    headers: HeaderMap,
    Json(req): Json<DownloadRequest>,
) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    if !is_authorized(&headers, &state.api_key) {
        return Err(unauthorized());
    }
    if req.filename.contains('/') || req.filename.contains('\\') || req.filename.contains("..") {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error": "Invalid filename"})),
        ));
    }
    if !is_allowed_download_url(&req.url) {
        return Err((
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error": "Download URL host is not allowed (HTTPS Hugging Face or GitHub only)"})),
        ));
    }
    {
        let map = state.downloads.read().await;
        let active = map
            .values()
            .filter(|j| matches!(j.rx.borrow().phase, DownloadPhase::Downloading | DownloadPhase::Verifying))
            .count();
        if active >= 4 {
            return Err((
                StatusCode::TOO_MANY_REQUESTS,
                Json(serde_json::json!({"error": "Too many concurrent downloads (max 4)"})),
            ));
        }
    }
    let dir = resolve_allowed_path(&req.target_dir, &state.allow_roots)
        .map_err(|e| (StatusCode::BAD_REQUEST, Json(serde_json::json!({"error": e}))))?;
    let dest = dir.join(&req.filename);
    let job_id = format!(
        "{:x}",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos()
    );
    let (tx, rx) = watch::channel(DownloadProgress {
        phase: DownloadPhase::Downloading,
        done_bytes: 0,
        verify_bytes: 0,
        total_bytes: req.expected_size,
    });
    let spec = DownloadSpec {
        url: req.url,
        dest,
        expected_size: req.expected_size,
        expected_sha256: req.sha256,
        streams: req.streams.clamp(1, 16),
        bearer_token: std::env::var("HF_TOKEN").ok(),
    };
    let client = state.client.clone();
    let tx_task = tx.clone();
    let handle = tokio::spawn(async move {
        if download_parallel(client, spec, tx_task.clone()).await.is_err() {
            let mut last = tx_task.borrow().clone();
            last.phase = DownloadPhase::Failed;
            let _ = tx_task.send(last);
        }
    });
    state
        .downloads
        .write()
        .await
        .insert(job_id.clone(), DownloadJob { rx, tx, handle });
    Ok((
        StatusCode::ACCEPTED,
        Json(serde_json::json!({"job_id": job_id, "status": "running"})),
    ))
}

async fn download_status(
    State(state): State<AgentState>,
    headers: HeaderMap,
    AxumPath(job_id): AxumPath<String>,
) -> Result<Json<DownloadProgress>, (StatusCode, Json<serde_json::Value>)> {
    if !is_authorized(&headers, &state.api_key) {
        return Err(unauthorized());
    }
    let map = state.downloads.read().await;
    let Some(job) = map.get(&job_id) else {
        return Err((
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({"error": "Download job not found"})),
        ));
    };
    let progress = job.rx.borrow().clone();
    Ok(Json(progress))
}

async fn cancel_download(
    State(state): State<AgentState>,
    headers: HeaderMap,
    AxumPath(job_id): AxumPath<String>,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    if !is_authorized(&headers, &state.api_key) {
        return Err(unauthorized());
    }
    let map = state.downloads.read().await;
    let Some(job) = map.get(&job_id) else {
        return Err((
            StatusCode::NOT_FOUND,
            Json(serde_json::json!({"error": "Download job not found"})),
        ));
    };
    job.handle.abort();
    let mut last = job.rx.borrow().clone();
    last.phase = DownloadPhase::Failed;
    let _ = job.tx.send(last);
    Ok(Json(serde_json::json!({"job_id": job_id, "status": "cancelled"})))
}

async fn stop_child_process(state: &AgentState) {
    let mut guard = state.child.lock().await;
    if let Some(mut child) = guard.take() {
        let _ = child.kill().await;
    }
}

async fn load_model(
    State(state): State<AgentState>,
    headers: HeaderMap,
    Json(req): Json<LoadModelRequest>,
) -> Result<(StatusCode, Json<serde_json::Value>), (StatusCode, Json<serde_json::Value>)> {
    if !is_authorized(&headers, &state.api_key) {
        return Err(unauthorized());
    }
    let model_path = resolve_allowed_path(&req.model_path, &state.allow_roots)
        .map_err(|e| (StatusCode::BAD_REQUEST, Json(serde_json::json!({"error": e}))))?;
    let model_name = model_path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| req.model_path.clone());

    stop_child_process(&state).await;

    if let Some(upstream) = req.upstream_url.filter(|u| !u.trim().is_empty()) {
        if !is_loopback_upstream(&upstream) {
            return Err((
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({"error": "Upstream URL must point to loopback (127.0.0.1 / localhost / [::1])"})),
            ));
        }
        let mut rt = state.runtime.write().await;
        rt.phase = "ready".to_string();
        rt.active_model = model_name.clone();
        rt.last_error.clear();
        rt.upstream_url = Some(upstream.trim_end_matches('/').to_string());
        rt.push_log(format!("Attached upstream for {model_name}"));
        return Ok((
            StatusCode::ACCEPTED,
            Json(serde_json::json!({"phase": "ready", "active_model": model_name})),
        ));
    }

    let llama_bin = std::env::var("LLAMA_SERVER_BIN").unwrap_or_else(|_| "llama-server".to_string());
    let port: u16 = std::env::var("LLAMA_SERVER_PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(8081);

    {
        let mut rt = state.runtime.write().await;
        rt.phase = "starting".to_string();
        rt.active_model = model_name.clone();
        rt.last_error.clear();
        rt.upstream_url = None;
        rt.push_log(format!("Starting {llama_bin} for {model_name}..."));
    }

    let mut llama_cmd = Command::new(&llama_bin);
    #[cfg(target_os = "windows")]
    llama_cmd.creation_flags(0x0800_0000);
    let child = llama_cmd
        .args([
            "-m",
            &model_path.to_string_lossy(),
            "--host",
            "127.0.0.1",
            "--port",
            &port.to_string(),
            "-c",
            &req.max_model_len.to_string(),
            "--n-gpu-layers",
            "auto",
            "--fit",
            "on",
            "--fit-target",
            "1024",
            "--flash-attn",
            "on",
            "--cache-type-k",
            "q8_0",
            "--cache-type-v",
            "q8_0",
            "--parallel",
            "1",
        ])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn();

    match child {
        Ok(proc) => {
            *state.child.lock().await = Some(proc);
            let upstream = format!("http://127.0.0.1:{port}");
            {
                let mut rt = state.runtime.write().await;
                rt.phase = "starting".to_string();
                rt.upstream_url = Some(upstream.clone());
                rt.push_log(format!("Waiting for {llama_bin} readiness on {upstream}..."));
            }
            let poll_state = state.clone();
            let poll_model = model_name.clone();
            tokio::spawn(async move {
                for _ in 0..360u32 {
                    tokio::time::sleep(std::time::Duration::from_millis(500)).await;
                    if let Some(child_proc) = poll_state.child.lock().await.as_mut() {
                        if let Ok(Some(exit_status)) = child_proc.try_wait() {
                            let mut rt = poll_state.runtime.write().await;
                            rt.phase = "failed".to_string();
                            let msg = format!("Inference server exited early ({exit_status})");
                            rt.last_error = msg.clone();
                            rt.push_log(msg);
                            return;
                        }
                    } else {
                        return;
                    }
                    let health_ok = matches!(
                        poll_state
                            .client
                            .get(format!("{upstream}/health"))
                            .send()
                            .await,
                        Ok(r) if r.status().is_success()
                    ) || matches!(
                        poll_state
                            .client
                            .get(format!("{upstream}/v1/models"))
                            .send()
                            .await,
                        Ok(r) if r.status().is_success()
                    );
                    if health_ok {
                        let mut rt = poll_state.runtime.write().await;
                        if rt.active_model == poll_model && rt.phase == "starting" {
                            rt.phase = "ready".to_string();
                            rt.push_log(format!("Ready: {poll_model}"));
                        }
                        return;
                    }
                }
                let mut rt = poll_state.runtime.write().await;
                if rt.active_model == poll_model && rt.phase == "starting" {
                    rt.phase = "failed".to_string();
                    let msg = "Inference server readiness timed out (180s)".to_string();
                    rt.last_error = msg.clone();
                    rt.push_log(msg);
                }
            });
            Ok((
                StatusCode::ACCEPTED,
                Json(serde_json::json!({"phase": "starting", "active_model": model_name})),
            ))
        }
        Err(err) => {
            let msg = format!("Failed to launch {llama_bin}: {err}");
            let mut rt = state.runtime.write().await;
            rt.phase = "failed".to_string();
            rt.last_error = msg.clone();
            rt.push_log(msg.clone());
            Err((
                StatusCode::INTERNAL_SERVER_ERROR,
                Json(serde_json::json!({"error": {"message": msg}})),
            ))
        }
    }
}

async fn unload_model(
    State(state): State<AgentState>,
    headers: HeaderMap,
) -> Result<Json<serde_json::Value>, (StatusCode, Json<serde_json::Value>)> {
    if !is_authorized(&headers, &state.api_key) {
        return Err(unauthorized());
    }
    stop_child_process(&state).await;
    let mut rt = state.runtime.write().await;
    let prev = rt.active_model.clone();
    *rt = ModelRuntimeState::idle();
    if !prev.is_empty() {
        rt.push_log(format!("Unloaded {prev}"));
    }
    Ok(Json(serde_json::json!({"phase": "idle", "unloaded": prev})))
}

/// Streams `/v1/chat/completions` directly from the loaded upstream with zero buffering stalls.
async fn proxy_chat_completions(
    State(state): State<AgentState>,
    headers: HeaderMap,
    body: bytes::Bytes,
) -> Response {
    if !is_authorized(&headers, &state.api_key) {
        return unauthorized().into_response();
    }
    let upstream_url = {
        let rt = state.runtime.read().await;
        if rt.phase != "ready" {
            None
        } else {
            rt.upstream_url.clone()
        }
    };
    let Some(base) = upstream_url else {
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(serde_json::json!({
                "error": {
                    "message": "No model is loaded yet. Load a model from Kayriva."
                }
            })),
        )
            .into_response();
    };

    let target = format!("{}/v1/chat/completions", base.trim_end_matches('/'));
    let resp = match state
        .client
        .post(target)
        .header(header::CONTENT_TYPE, "application/json")
        .body(body)
        .send()
        .await
    {
        Ok(r) => r,
        Err(err) => {
            return (
                StatusCode::BAD_GATEWAY,
                Json(serde_json::json!({
                    "error": { "message": format!("Upstream inference error: {err}") }
                })),
            )
                .into_response();
        }
    };

    let status = StatusCode::from_u16(resp.status().as_u16()).unwrap_or(StatusCode::BAD_GATEWAY);
    let content_type = resp
        .headers()
        .get(header::CONTENT_TYPE)
        .cloned()
        .unwrap_or_else(|| header::HeaderValue::from_static("text/event-stream"));
    let stream = resp.bytes_stream();
    Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, content_type)
        .body(Body::from_stream(stream))
        .unwrap_or_else(|_| StatusCode::INTERNAL_SERVER_ERROR.into_response())
}

fn build_router(state: AgentState) -> Router {
    Router::new()
        .route("/v1/models", get(list_openai_models))
        .route("/v1/chat/completions", post(proxy_chat_completions))
        .route("/kayriva/v1/status", get(status))
        .route("/kayriva/v1/fs/dirs", get(list_dirs))
        .route("/kayriva/v1/models/local", get(list_local_models))
        .route("/kayriva/v1/models/download", post(start_download))
        .route("/kayriva/v1/models/load", post(load_model))
        .route("/kayriva/v1/models/unload", post(unload_model))
        .route("/kayriva/v1/downloads/{job_id}", get(download_status))
        .route("/kayriva/v1/downloads/{job_id}/cancel", post(cancel_download))
        .with_state(state)
}

#[tokio::main]
async fn main() {
    let api_key = match std::env::var("KAYRIVA_AGENT_API_KEY") {
        Ok(v) if !v.trim().is_empty() => v.trim().to_string(),
        _ => {
            let generated = generate_session_api_key();
            println!("Generated session API key (set KAYRIVA_AGENT_API_KEY to override): {generated}");
            generated
        }
    };
    let root = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(8000);
    let state = AgentState {
        api_key,
        label: "Kayriva Rust Agent".to_string(),
        allow_roots: vec![root],
        downloads: Arc::new(RwLock::new(HashMap::new())),
        runtime: Arc::new(RwLock::new(ModelRuntimeState::idle())),
        child: Arc::new(Mutex::new(None)),
        client: reqwest::Client::new(),
    };
    let addr = SocketAddr::from(([127, 0, 0, 1], port));
    println!("kayriva-remote-agent-rs listening on http://{addr}");
    let listener = tokio::net::TcpListener::bind(addr).await.expect("bind");
    axum::serve(listener, build_router(state)).await.expect("serve");
}

#[cfg(test)]
mod tests {
    use super::*;
    use kayriva_core::{stream_chat, ChatRequest, RemoteAgentClient, SseEvent};

    #[test]
    fn constant_time_auth_checks_bearer_token() {
        let mut headers = HeaderMap::new();
        assert!(!is_authorized(&headers, "secret-key"));
        headers.insert("authorization", "Bearer wrong".parse().unwrap());
        assert!(!is_authorized(&headers, "secret-key"));
        headers.insert("authorization", "Bearer secret-key".parse().unwrap());
        assert!(is_authorized(&headers, "secret-key"));
    }

    #[test]
    fn allow_root_blocks_traversal_and_outside_paths() {
        let root = std::env::temp_dir();
        assert!(resolve_allowed_path(&format!("{}/../etc/passwd", root.display()), &[root.clone()]).is_err());
        assert!(resolve_allowed_path("/nonexistent-outside-root", &[root.clone()]).is_err());
        let root_str = root.to_string_lossy().into_owned();
        assert!(resolve_allowed_path(&root_str, &[root]).is_ok());
    }

    #[tokio::test]
    async fn loopback_agent_status_503_and_sse_proxy_roundtrip() {
        let temp_dir = std::env::temp_dir().join(format!(
            "kayriva_agent_test_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&temp_dir).unwrap();
        let fake_model = temp_dir.join("demo-model.gguf");
        std::fs::write(&fake_model, b"gguf").unwrap();

        // Mock upstream OpenAI SSE server
        let mock_app = Router::new().route(
            "/v1/chat/completions",
            post(|| async {
                let body = "data: {\"choices\":[{\"delta\":{\"reasoning_content\":\"plan \"}}]}\n\n\
                            data: {\"choices\":[{\"delta\":{\"content\":\"merhaba\"}}]}\n\n\
                            data: [DONE]\n\n";
                Response::builder()
                    .status(StatusCode::OK)
                    .header(header::CONTENT_TYPE, "text/event-stream")
                    .body(Body::from(body))
                    .unwrap()
            }),
        );
        let mock_listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let mock_addr = mock_listener.local_addr().unwrap();
        let mock_task = tokio::spawn(async move {
            axum::serve(mock_listener, mock_app).await.unwrap();
        });

        let state = AgentState {
            api_key: "test-secret".to_string(),
            label: "Test GPU".to_string(),
            allow_roots: vec![temp_dir.clone()],
            downloads: Arc::new(RwLock::new(HashMap::new())),
            runtime: Arc::new(RwLock::new(ModelRuntimeState::idle())),
            child: Arc::new(Mutex::new(None)),
            client: reqwest::Client::new(),
        };
        let agent_listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let agent_addr = agent_listener.local_addr().unwrap();
        let agent_task = tokio::spawn(async move {
            axum::serve(agent_listener, build_router(state)).await.unwrap();
        });

        let base_url = format!("http://{agent_addr}");
        let http = reqwest::Client::new();
        let client = RemoteAgentClient::new(http.clone(), &base_url, "test-secret");

        // 1. Public readiness probe works without auth
        let public_models: serde_json::Value = http
            .get(format!("{base_url}/v1/models"))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .unwrap();
        assert_eq!(public_models["object"], "list");

        // 2. Status & local GGUF scan
        let st = client.status().await.unwrap();
        assert_eq!(st["ok"], true);
        assert_eq!(st["model_phase"], "idle");
        let local = client.list_local_models().await.unwrap();
        assert_eq!(local["models"].as_array().unwrap().len(), 1);

        // 3. Idle chat returns HTTP 503 with clear message
        let req = ChatRequest {
            model: "demo-model.gguf".to_string(),
            messages: vec![serde_json::json!({"role": "user", "content": "hi"})],
            temperature: 0.6,
            max_tokens: None,
            deep_thinking: true,
            tools: None,
        };
        let err = stream_chat(&http, &base_url, "test-secret", &req)
            .await
            .expect_err("idle agent must return 503");
        assert!(matches!(err, kayriva_core::InferenceError::HttpStatus { status: 503, .. }));

        // 4. Attach mock upstream via /models/load and stream SSE through proxy
        let loaded = client
            .load_model(serde_json::json!({
                "model_path": fake_model.to_string_lossy(),
                "upstream_url": format!("http://{mock_addr}"),
            }))
            .await
            .unwrap();
        assert_eq!(loaded["phase"], "ready");

        let mut rx = stream_chat(&http, &base_url, "test-secret", &req)
            .await
            .expect("ready proxy should stream");
        let mut events = Vec::new();
        while let Some(ev) = rx.recv().await {
            events.push(ev.unwrap());
        }
        assert_eq!(
            events,
            vec![
                SseEvent::Reasoning("plan ".to_string()),
                SseEvent::Content("merhaba".to_string()),
                SseEvent::Done,
            ]
        );

        // 5. Unload returns to idle
        let unloaded = client.unload_model().await.unwrap();
        assert_eq!(unloaded["phase"], "idle");

        agent_task.abort();
        mock_task.abort();
        let _ = std::fs::remove_dir_all(&temp_dir);
    }

    #[test]
    fn rejects_ssrf_download_and_non_loopback_upstream_urls() {
        assert!(is_allowed_download_url(
            "https://huggingface.co/org/model/resolve/main/model.gguf"
        ));
        assert!(is_allowed_download_url(
            "https://github.com/ggml-org/llama.cpp/releases/download/b1/a.tar.gz"
        ));
        assert!(!is_allowed_download_url(
            "http://169.254.169.254/latest/meta-data/"
        ));
        assert!(!is_allowed_download_url("http://huggingface.co/x.gguf"));
        assert!(!is_allowed_download_url("https://evil.example.com/a.gguf"));

        assert!(is_loopback_upstream("http://127.0.0.1:8081"));
        assert!(is_loopback_upstream("http://localhost:8081/v1"));
        assert!(!is_loopback_upstream("http://169.254.169.254:80"));
        assert!(!is_loopback_upstream("https://remote.example.com"));

        let k1 = generate_session_api_key();
        let k2 = generate_session_api_key();
        assert!(k1.starts_with("sk-kayriva-"));
        assert_ne!(k1, k2);
    }
}
