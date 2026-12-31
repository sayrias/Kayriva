use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use thiserror::Error;
use tokio::io::{AsyncReadExt, AsyncSeekExt, AsyncWriteExt};
use tokio::sync::watch;

#[derive(Debug, Error)]
pub enum DownloadError {
    #[error("HTTP error: {0}")]
    Http(#[from] reqwest::Error),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Incomplete download: got {got} of {expected} bytes")]
    Incomplete { got: u64, expected: u64 },
    #[error("Unexpected Content-Range header: {0}")]
    BadRange(String),
    #[error("SHA-256 mismatch: expected {expected}, got {actual}")]
    ShaMismatch { expected: String, actual: String },
    #[error("Range part {part} failed after {attempts} attempts: {reason}")]
    PartFailed {
        part: usize,
        attempts: usize,
        reason: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DownloadPhase {
    Downloading,
    Verifying,
    Complete,
    Failed,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadProgress {
    pub phase: DownloadPhase,
    pub done_bytes: u64,
    pub verify_bytes: u64,
    pub total_bytes: u64,
}

#[derive(Debug, Clone)]
pub struct DownloadSpec {
    pub url: String,
    pub dest: PathBuf,
    pub expected_size: u64,
    pub expected_sha256: Option<String>,
    pub streams: usize,
    pub bearer_token: Option<String>,
}

fn short_host(url: &str) -> String {
    reqwest::Url::parse(url)
        .ok()
        .and_then(|u| u.host_str().map(|s| s.to_string()))
        .unwrap_or_else(|| url.to_string())
}

fn emit_log(log_tx: Option<&tokio::sync::mpsc::UnboundedSender<String>>, msg: impl Into<String>) {
    if let Some(tx) = log_tx {
        let _ = tx.send(msg.into());
    }
}

/// Download a file using parallel HTTP Range streams with per-part short-read resume
/// and streaming SHA-256 verification.
pub async fn download_parallel(
    client: reqwest::Client,
    spec: DownloadSpec,
    progress: watch::Sender<DownloadProgress>,
) -> Result<(), DownloadError> {
    download_parallel_logged(client, spec, progress, None).await
}

/// Same as `download_parallel`, streaming human-readable HTTP/redirect/error lines to `log_tx`.
pub async fn download_parallel_logged(
    client: reqwest::Client,
    spec: DownloadSpec,
    progress: watch::Sender<DownloadProgress>,
    log_tx: Option<tokio::sync::mpsc::UnboundedSender<String>>,
) -> Result<(), DownloadError> {
    let streams = spec.streams.clamp(1, 16);
    let partial = spec.dest.with_extension("part");
    if let Some(parent) = partial.parent() {
        tokio::fs::create_dir_all(parent).await?;
    }

    let mut total_size = spec.expected_size;
    let mut supports_range = false;
    let mut effective_url = spec.url.clone();
    let origin_host = short_host(&spec.url);
    let skip_head = total_size > 0 && origin_host.contains("huggingface.co");
    if !skip_head {
        emit_log(
            log_tx.as_ref(),
            format!(
                "HEAD {origin_host} → {}",
                spec.dest.file_name().map(|n| n.to_string_lossy()).unwrap_or_default()
            ),
        );
        match apply_auth(
            client
                .head(&spec.url)
                .timeout(std::time::Duration::from_secs(4))
                .header("User-Agent", "Kayriva/2.0"),
            spec.bearer_token.as_deref(),
        )
        .send()
        .await
        {
            Ok(head) => {
                let final_host = short_host(head.url().as_str());
                let status = head.status();
                if status.is_success() {
                    effective_url = head.url().to_string();
                    supports_range = head
                        .headers()
                        .get(reqwest::header::ACCEPT_RANGES)
                        .and_then(|v| v.to_str().ok())
                        .map(|v| v.to_ascii_lowercase().contains("bytes"))
                        .unwrap_or(false);
                    if total_size == 0 {
                        total_size = head
                            .headers()
                            .get(reqwest::header::CONTENT_LENGTH)
                            .and_then(|v| v.to_str().ok())
                            .and_then(|v| v.parse::<u64>().ok())
                            .unwrap_or(0);
                    }
                    if final_host != origin_host {
                        emit_log(
                            log_tx.as_ref(),
                            format!(
                                "Yönlendirildi → {final_host} (HTTP {status}, {:.2} GB, Range: {})",
                                total_size as f64 / (1024.0 * 1024.0 * 1024.0),
                                if supports_range { "evet" } else { "hayır" }
                            ),
                        );
                    } else {
                        emit_log(
                            log_tx.as_ref(),
                            format!(
                                "Bağlandı: {final_host} (HTTP {status}, Range: {})",
                                if supports_range { "evet" } else { "hayır" }
                            ),
                        );
                    }
                } else {
                    emit_log(
                        log_tx.as_ref(),
                        format!("HEAD uyarısı: HTTP {status} ({final_host}) — doğrudan GET denenecek."),
                    );
                }
            }
            Err(e) => {
                emit_log(
                    log_tx.as_ref(),
                    format!("HEAD atlandı ({origin_host}): {e} — GET denenecek."),
                );
            }
        }
    }

    let _ = progress.send(DownloadProgress {
        phase: DownloadPhase::Downloading,
        done_bytes: 0,
        verify_bytes: 0,
        total_bytes: total_size,
    });

    if total_size >= 32 * 1024 * 1024 && supports_range && streams > 1 {
        let f = tokio::fs::OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .open(&partial)
            .await?;
        #[cfg(not(target_os = "windows"))]
        f.set_len(total_size).await?;
        drop(f);

        struct AbortOnDrop(Vec<tokio::task::AbortHandle>);
        impl Drop for AbortOnDrop {
            fn drop(&mut self) {
                for h in &self.0 {
                    h.abort();
                }
            }
        }

        let done = Arc::new(AtomicU64::new(0));
        let span = total_size.div_ceil(streams as u64);
        let mut handles = Vec::with_capacity(streams);
        let mut aborts = Vec::with_capacity(streams);
        emit_log(
            log_tx.as_ref(),
            format!("Paralel indirme başlıyor ({streams} akış) → {}", short_host(&effective_url)),
        );
        for part in 0..streams {
            let start = part as u64 * span;
            if start >= total_size {
                break;
            }
            let end = (start + span - 1).min(total_size - 1);
            let client = client.clone();
            let url = effective_url.clone();
            let path = partial.clone();
            let token = spec.bearer_token.clone();
            let done = done.clone();
            let tx = progress.clone();
            let jh = tokio::spawn(async move {
                fetch_range_part(client, url, path, part, start, end, total_size, token, done, tx).await
            });
            aborts.push(jh.abort_handle());
            handles.push(jh);
        }
        let guard = AbortOnDrop(aborts);
        let mut total_written = 0u64;
        for h in handles {
            total_written += h.await.map_err(|e| DownloadError::PartFailed {
                part: 0,
                attempts: 1,
                reason: e.to_string(),
            })??;
        }
        std::mem::forget(guard);
        if total_written != total_size {
            let _ = tokio::fs::remove_file(&partial).await;
            return Err(DownloadError::Incomplete {
                got: total_written,
                expected: total_size,
            });
        }
    } else {
        let existing = tokio::fs::metadata(&partial)
            .await
            .map(|m| m.len())
            .unwrap_or(0);
        let can_resume = existing > 0 && (total_size == 0 || existing < total_size);
        if total_size > 0 && existing == total_size {
            emit_log(log_tx.as_ref(), "Mevcut .part dosyası tamamlanmış; SHA-256 doğrulanıyor…");
            let _ = progress.send(DownloadProgress {
                phase: DownloadPhase::Downloading,
                done_bytes: existing,
                verify_bytes: 0,
                total_bytes: total_size,
            });
        } else {
            let get_host = short_host(&effective_url);
            emit_log(
                log_tx.as_ref(),
                if can_resume {
                    format!("GET {get_host} (Range: bytes={existing}-)")
                } else {
                    format!("GET {get_host} (tek akış)")
                },
            );
            let mut builder = apply_auth(
                client.get(&effective_url).header("User-Agent", "Kayriva/2.0"),
                spec.bearer_token.as_deref(),
            );
            if can_resume {
                builder = builder.header(reqwest::header::RANGE, format!("bytes={existing}-"));
            }
            let send_res = tokio::time::timeout(
                std::time::Duration::from_secs(20),
                builder.send(),
            )
            .await
            .map_err(|_| {
                emit_log(
                    log_tx.as_ref(),
                    format!("HATA: {get_host} 20 sn içinde yanıt vermedi (ağ/CDN zaman aşımı)."),
                );
                DownloadError::PartFailed {
                    part: 0,
                    attempts: 1,
                    reason: format!("{get_host} 20 sn içinde yanıt vermedi (zaman aşımı)."),
                }
            })?;
            let mut req = send_res?;
            let status = req.status();
            emit_log(log_tx.as_ref(), format!("Yanıt: HTTP {status} ({})", short_host(req.url().as_str())));
            let resumed = can_resume && status == reqwest::StatusCode::PARTIAL_CONTENT;
            if !resumed {
                req = req.error_for_status()?;
            }
            let mut written = if resumed { existing } else { 0u64 };
            let mut out = if resumed {
                tokio::fs::OpenOptions::new()
                    .write(true)
                    .append(true)
                    .open(&partial)
                    .await?
            } else {
                tokio::fs::File::create(&partial).await?
            };
            let mut stream = req.bytes_stream();
            loop {
                let next = tokio::time::timeout(
                    std::time::Duration::from_secs(30),
                    stream.next(),
                )
                .await
                .map_err(|_| {
                    emit_log(log_tx.as_ref(), "HATA: İndirme akışı 30 sn boyunca veri göndermedi.");
                    DownloadError::PartFailed {
                        part: 0,
                        attempts: 1,
                        reason: "İndirme akışı 30 sn boyunca veri göndermedi.".to_string(),
                    }
                })?;
                let Some(chunk) = next else {
                    break;
                };
                let bytes = chunk?;
                out.write_all(&bytes).await?;
                written += bytes.len() as u64;
                let _ = progress.send(DownloadProgress {
                    phase: DownloadPhase::Downloading,
                    done_bytes: written,
                    verify_bytes: 0,
                    total_bytes: total_size.max(written),
                });
            }
            out.flush().await?;
            if spec.expected_size > 0 && written != spec.expected_size {
                return Err(DownloadError::Incomplete {
                    got: written,
                    expected: spec.expected_size,
                });
            }
            total_size = written;
        }
    }

    if let Some(expected_sha) = spec.expected_sha256.as_deref() {
        emit_log(log_tx.as_ref(), "SHA-256 doğrulanıyor…");
        let expected_lower = expected_sha.trim().to_ascii_lowercase();
        let actual = verify_sha256(&partial, total_size, &progress).await?;
        if actual != expected_lower {
            let _ = tokio::fs::remove_file(&partial).await;
            return Err(DownloadError::ShaMismatch {
                expected: expected_lower,
                actual,
            });
        }
    }

    tokio::fs::rename(&partial, &spec.dest).await?;
    emit_log(
        log_tx.as_ref(),
        format!(
            "Tamamlandı: {}",
            spec.dest.file_name().map(|n| n.to_string_lossy()).unwrap_or_default()
        ),
    );
    let _ = progress.send(DownloadProgress {
        phase: DownloadPhase::Complete,
        done_bytes: total_size,
        verify_bytes: total_size,
        total_bytes: total_size,
    });
    Ok(())
}

#[allow(clippy::too_many_arguments)]
async fn fetch_range_part(
    client: reqwest::Client,
    url: String,
    path: PathBuf,
    part: usize,
    start: u64,
    end: u64,
    total_size: u64,
    token: Option<String>,
    done: Arc<AtomicU64>,
    tx: watch::Sender<DownloadProgress>,
) -> Result<u64, DownloadError> {
    let expected_end = end + 1;
    let mut pos = start;
    let mut attempts = 0usize;
    let max_attempts = 6usize;

    let mut file = tokio::fs::OpenOptions::new().write(true).open(&path).await?;
    while pos < expected_end {
        let range_hdr = format!("bytes={pos}-{end}");
        let req = apply_auth(
            client
                .get(&url)
                .timeout(std::time::Duration::from_secs(30))
                .header("User-Agent", "Kayriva/2.0"),
            token.as_deref(),
        )
        .header(reqwest::header::RANGE, range_hdr);
        match req.send().await {
            Ok(resp) if resp.status() == reqwest::StatusCode::PARTIAL_CONTENT => {
                if let Some(cr) = resp
                    .headers()
                    .get(reqwest::header::CONTENT_RANGE)
                    .and_then(|v| v.to_str().ok())
                {
                    let expected_prefix = format!("bytes {pos}-");
                    if !cr.to_ascii_lowercase().starts_with(&expected_prefix) {
                        return Err(DownloadError::BadRange(cr.to_string()));
                    }
                }
                file.seek(std::io::SeekFrom::Start(pos)).await?;
                let mut stream = resp.bytes_stream();
                while let Some(item) = stream.next().await {
                    if pos >= expected_end {
                        break;
                    }
                    match item {
                        Ok(bytes) => {
                            let remain = (expected_end - pos) as usize;
                            let slice = &bytes[..bytes.len().min(remain)];
                            file.write_all(slice).await?;
                            pos += slice.len() as u64;
                            let total_now = done.fetch_add(slice.len() as u64, Ordering::Relaxed) + slice.len() as u64;
                            let _ = tx.send(DownloadProgress {
                                phase: DownloadPhase::Downloading,
                                done_bytes: total_now,
                                verify_bytes: 0,
                                total_bytes: total_size,
                            });
                        }
                        Err(_) => break,
                    }
                }
                if pos < expected_end {
                    attempts += 1;
                    if attempts >= max_attempts {
                        return Err(DownloadError::PartFailed {
                            part,
                            attempts,
                            reason: format!("ended early at {pos}/{expected_end}"),
                        });
                    }
                    tokio::time::sleep(std::time::Duration::from_millis((600 * attempts as u64).min(3500))).await;
                }
            }
            Ok(resp) => {
                attempts += 1;
                if attempts >= max_attempts {
                    return Err(DownloadError::PartFailed {
                        part,
                        attempts,
                        reason: format!("HTTP {}", resp.status()),
                    });
                }
                tokio::time::sleep(std::time::Duration::from_millis((600 * attempts as u64).min(3500))).await;
            }
            Err(e) => {
                attempts += 1;
                if attempts >= max_attempts {
                    return Err(DownloadError::PartFailed {
                        part,
                        attempts,
                        reason: e.to_string(),
                    });
                }
                tokio::time::sleep(std::time::Duration::from_millis((600 * attempts as u64).min(3500))).await;
            }
        }
    }
    file.flush().await?;
    Ok(expected_end - start)
}

async fn verify_sha256(
    path: &Path,
    total_size: u64,
    progress: &watch::Sender<DownloadProgress>,
) -> Result<String, DownloadError> {
    let mut file = tokio::fs::File::open(path).await?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 4 * 1024 * 1024];
    let mut hashed = 0u64;
    loop {
        let n = file.read(&mut buf).await?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        hashed += n as u64;
        let _ = progress.send(DownloadProgress {
            phase: DownloadPhase::Verifying,
            done_bytes: total_size,
            verify_bytes: hashed,
            total_bytes: total_size,
        });
    }
    Ok(hex::encode(hasher.finalize()))
}

fn apply_auth(builder: reqwest::RequestBuilder, token: Option<&str>) -> reqwest::RequestBuilder {
    match token.filter(|t| !t.is_empty()) {
        Some(tok) => builder.bearer_auth(tok),
        None => builder,
    }
}
