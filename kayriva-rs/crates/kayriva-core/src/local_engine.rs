//! Local `llama.cpp` (`llama-server`) pinned installer, process manager & arg builder.
//! SHA-256 digests and sizes match `engine/releases.json` (`b11412`).

use crate::config::Settings;
use crate::process_util::{suppress_console, suppress_console_tokio};
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub const ENGINE_VERSION: &str = "b11412";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct EnginePackage {
    pub version: &'static str,
    pub os: &'static str,
    pub arch: &'static str,
    pub backend: &'static str,
    pub asset: &'static str,
    pub size: u64,
    pub sha256: &'static str,
    pub runtime_asset: Option<&'static str>,
    pub runtime_size: Option<u64>,
    pub runtime_sha256: Option<&'static str>,
}

const PINNED_PACKAGES: &[EnginePackage] = &[
    EnginePackage {
        version: ENGINE_VERSION,
        os: "linux",
        arch: "x86_64",
        backend: "cpu",
        asset: "llama-b11412-bin-ubuntu-x64.tar.gz",
        size: 17_679_327,
        sha256: "003606fa1b32b7e5a262c17fa66c71492f1db372c08523bf6a9f5caf60d2f9da",
        runtime_asset: None,
        runtime_size: None,
        runtime_sha256: None,
    },
    EnginePackage {
        version: ENGINE_VERSION,
        os: "linux",
        arch: "x86_64",
        backend: "vulkan",
        asset: "llama-b11412-bin-ubuntu-vulkan-x64.tar.gz",
        size: 31_623_834,
        sha256: "2a903ef59be493802f7042e2b9ccdfc80c6269834d5fb0254436f7c4da979c48",
        runtime_asset: None,
        runtime_size: None,
        runtime_sha256: None,
    },
    EnginePackage {
        version: ENGINE_VERSION,
        os: "linux",
        arch: "x86_64",
        backend: "cuda",
        asset: "llama-b11412-bin-ubuntu-cuda-12.8-x64.tar.gz",
        size: 171_724_360,
        sha256: "aadf8bb69bf0f5418b56a1b50545039cc240f946a26ec9bf96ab210bd882340b",
        runtime_asset: Some("cudart-llama-b11412-bin-ubuntu-cuda-12.8-x64.tar.gz"),
        runtime_size: Some(594_377_638),
        runtime_sha256: Some("5b3df8685b5563c6360fd081d524eb5f67bde9cc2f6dbc9745563acc1bc739f2"),
    },
    EnginePackage {
        version: ENGINE_VERSION,
        os: "linux",
        arch: "aarch64",
        backend: "cpu",
        asset: "llama-b11412-bin-ubuntu-arm64.tar.gz",
        size: 13_673_883,
        sha256: "685ead65efbe7e4dd54269154435bd4bcee9ef82efbeabf54d8ac0b32d810917",
        runtime_asset: None,
        runtime_size: None,
        runtime_sha256: None,
    },
    EnginePackage {
        version: ENGINE_VERSION,
        os: "linux",
        arch: "aarch64",
        backend: "vulkan",
        asset: "llama-b11412-bin-ubuntu-vulkan-arm64.tar.gz",
        size: 24_833_595,
        sha256: "80844c01de8d99fe1ac1f50b1734fd23a105e97ef8f5b1751180958efad47df0",
        runtime_asset: None,
        runtime_size: None,
        runtime_sha256: None,
    },
    EnginePackage {
        version: ENGINE_VERSION,
        os: "windows",
        arch: "x86_64",
        backend: "cpu",
        asset: "llama-b11412-bin-win-cpu-x64.zip",
        size: 19_390_552,
        sha256: "fc9931ddbbf79046193f12ca26ac6be67483368486a8996c8a3fd190f70dc156",
        runtime_asset: None,
        runtime_size: None,
        runtime_sha256: None,
    },
    EnginePackage {
        version: ENGINE_VERSION,
        os: "windows",
        arch: "x86_64",
        backend: "vulkan",
        asset: "llama-b11412-bin-win-vulkan-x64.zip",
        size: 33_308_254,
        sha256: "a867ab1e85bf963dead5a84a86707cc387248e82733d0855d153e917014a8c98",
        runtime_asset: None,
        runtime_size: None,
        runtime_sha256: None,
    },
    EnginePackage {
        version: ENGINE_VERSION,
        os: "windows",
        arch: "x86_64",
        backend: "cuda",
        asset: "llama-b11412-bin-win-cuda-12.4-x64.zip",
        size: 264_468_211,
        sha256: "9c154d7b39f4b8911375ac44b54bd389e00cffc3db7437fa08e3244b2b4a6d13",
        runtime_asset: Some("cudart-llama-bin-win-cuda-12.4-x64.zip"),
        runtime_size: Some(391_443_627),
        runtime_sha256: Some("8c79a9b226de4b3cacfd1f83d24f962d0773be79f1e7b75c6af4ded7e32ae1d6"),
    },
    EnginePackage {
        version: ENGINE_VERSION,
        os: "windows",
        arch: "aarch64",
        backend: "cpu",
        asset: "llama-b11412-bin-win-cpu-arm64.zip",
        size: 12_221_636,
        sha256: "81ad66251e1e80140c57f4f5f14dcbc14f5b1768eab2a3f809e0014d69a2638e",
        runtime_asset: None,
        runtime_size: None,
        runtime_sha256: None,
    },
    EnginePackage {
        version: ENGINE_VERSION,
        os: "windows",
        arch: "aarch64",
        backend: "vulkan",
        asset: "llama-b11412-bin-win-vulkan-arm64.zip",
        size: 25_886_144,
        sha256: "4a9d07063725e63109af222dbd5d3c742e3bc8dad0aa60d765dec2a80a27b748",
        runtime_asset: None,
        runtime_size: None,
        runtime_sha256: None,
    },
];

pub fn engine_executable_name() -> &'static str {
    if cfg!(target_os = "windows") {
        "llama-server.exe"
    } else {
        "llama-server"
    }
}

pub fn current_os_key() -> &'static str {
    if cfg!(target_os = "windows") {
        "windows"
    } else if cfg!(target_os = "macos") {
        "macos"
    } else {
        "linux"
    }
}

pub fn current_arch_key() -> &'static str {
    if cfg!(target_arch = "aarch64") {
        "aarch64"
    } else {
        "x86_64"
    }
}

pub fn lookup_engine_package(os: &str, arch: &str, backend: &str) -> Option<EnginePackage> {
    PINNED_PACKAGES
        .iter()
        .copied()
        .find(|p| p.os == os && p.arch == arch && p.backend == backend)
}

fn find_exe_recursive(dir: &Path, target_name: &str, depth: usize) -> Option<PathBuf> {
    if depth == 0 {
        return None;
    }
    let rd = std::fs::read_dir(dir).ok()?;
    for entry in rd.flatten() {
        let path = entry.path();
        if path.is_file() && entry.file_name().to_string_lossy().eq_ignore_ascii_case(target_name) {
            return Some(path);
        }
        if path.is_dir() {
            if let Some(found) = find_exe_recursive(&path, target_name, depth - 1) {
                return Some(found);
            }
        }
    }
    None
}

/// Discovers an installed local `llama-server` binary (returns `(backend_label, path)`).
pub fn find_local_engine_binary(
    repo_root: Option<&Path>,
    data_dir: Option<&Path>,
    preferred_backend: &str,
) -> Option<(String, PathBuf)> {
    let exe = engine_executable_name();
    let order = match preferred_backend {
        "cpu" => ["cpu", "vulkan", "cuda"],
        "vulkan" => ["vulkan", "cuda", "cpu"],
        _ => ["cuda", "vulkan", "cpu"],
    };

    for root in [data_dir, repo_root].into_iter().flatten() {
        for backend in order {
            let dir = root.join("engine").join("bin").join(backend);
            let direct = dir.join(exe);
            if direct.is_file() {
                return Some((backend.to_string(), direct));
            }
            if let Some(nested) = find_exe_recursive(&dir, exe, 3) {
                return Some((backend.to_string(), nested));
            }
        }
        let legacy = root.join("engine").join("bin").join(exe);
        if legacy.is_file() {
            return Some(("local".to_string(), legacy));
        }
    }

    if let Ok(path_var) = std::env::var("PATH") {
        for dir in std::env::split_paths(&path_var) {
            let cand = dir.join(exe);
            if cand.is_file() {
                return Some(("PATH".to_string(), cand));
            }
        }
    }
    None
}

/// Builds `llama-server` CLI arguments reflecting Kayriva's Memory & Speed settings.
pub fn build_llama_server_args(
    model_path: &Path,
    host: &str,
    port: u16,
    api_key: &str,
    settings: &Settings,
) -> Vec<String> {
    let gpu_auto_fit = settings.acceleration == "hybrid" && settings.gpu_layers < 0;
    let layers = match settings.acceleration.as_str() {
        "cpu" => "0".to_string(),
        "gpu" => "999".to_string(),
        _ if settings.gpu_layers >= 0 => settings.gpu_layers.to_string(),
        _ => "auto".to_string(),
    };
    let cache = match settings.kv_cache.as_str() {
        "q8_0" => "q8_0",
        "q4_0" => "q4_0",
        _ => "f16",
    };
    let low_mem = settings.memory_profile == "low_memory";
    let ctx = if settings.context == 0 {
        8192
    } else {
        settings.context
    };
    let mut args = vec![
        "--model".to_string(),
        model_path.to_string_lossy().to_string(),
        "--host".to_string(),
        host.to_string(),
        "--port".to_string(),
        port.to_string(),
        "--api-key".to_string(),
        api_key.to_string(),
        "--ctx-size".to_string(),
        ctx.to_string(),
        "--parallel".to_string(),
        "1".to_string(),
        "--threads".to_string(),
        settings.threads.max(1).to_string(),
        "--n-gpu-layers".to_string(),
        layers,
        "--batch-size".to_string(),
        if low_mem { "128" } else { "256" }.to_string(),
        "--ubatch-size".to_string(),
        if low_mem { "32" } else { "128" }.to_string(),
        "--cache-type-k".to_string(),
        cache.to_string(),
        "--cache-type-v".to_string(),
        cache.to_string(),
        "--jinja".to_string(),
        "--offline".to_string(),
        "--no-webui".to_string(),
    ];
    if gpu_auto_fit {
        // Fill GPU VRAM aggressively (256 MiB safety margin) before spilling leftovers to RAM.
        args.push("--fit".to_string());
        args.push("on".to_string());
        args.push("--fit-target".to_string());
        args.push("256".to_string());
    } else if settings.acceleration == "cpu" {
        args.push("--device".to_string());
        args.push("none".to_string());
    }
    if cache != "f16" && settings.acceleration != "cpu" {
        args.push("--flash-attn".to_string());
        args.push("on".to_string());
    }
    if !settings.mmproj_path.trim().is_empty() {
        let p = Path::new(settings.mmproj_path.trim());
        if p.is_file() {
            args.push("--mmproj".to_string());
            args.push(p.to_string_lossy().to_string());
        }
    }
    args
}

async fn download_and_verify_asset(
    client: &reqwest::Client,
    version: &str,
    asset: &str,
    expected_size: u64,
    expected_sha256: &str,
    dest: &Path,
) -> Result<(), String> {
    use futures_util::StreamExt;
    let url = format!("https://github.com/ggml-org/llama.cpp/releases/download/{version}/{asset}");
    let resp = client
        .get(&url)
        .timeout(Duration::from_secs(600))
        .header("User-Agent", "Kayriva/2.0")
        .send()
        .await
        .map_err(|e| format!("İndirme hatası ({asset}): {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("GitHub HTTP {} ({asset})", resp.status()));
    }
    let tmp = dest.with_extension("part");
    let mut file = tokio::fs::File::create(&tmp)
        .await
        .map_err(|e| format!("Dosya yazılamadı: {e}"))?;
    let mut hasher = Sha256::new();
    let mut written: u64 = 0;
    let mut stream = resp.bytes_stream();
    while let Some(chunk) = stream.next().await {
        let bytes = chunk.map_err(|e| format!("Akış hatası: {e}"))?;
        written = written.saturating_add(bytes.len() as u64);
        if written > expected_size.saturating_add(1024 * 1024) {
            let _ = tokio::fs::remove_file(&tmp).await;
            return Err(format!("İndirilen boyut beklenen sınırı aştı ({asset})."));
        }
        hasher.update(&bytes);
        tokio::io::AsyncWriteExt::write_all(&mut file, &bytes)
            .await
            .map_err(|e| format!("Yazma hatası: {e}"))?;
    }
    tokio::io::AsyncWriteExt::flush(&mut file)
        .await
        .map_err(|e| format!("Flush hatası: {e}"))?;
    drop(file);

    let got = hex::encode(hasher.finalize());
    if got != expected_sha256 {
        let _ = tokio::fs::remove_file(&tmp).await;
        return Err(format!("SHA-256 doğrulaması başarısız ({asset})."));
    }
    tokio::fs::rename(&tmp, dest)
        .await
        .map_err(|e| format!("Taşıma hatası: {e}"))?;
    Ok(())
}

async fn extract_archive_to_dir(archive: &Path, dest: &Path) -> Result<(), String> {
    let mut cmd = tokio::process::Command::new("tar");
    suppress_console_tokio(&mut cmd);
    cmd.args(["-xf"])
        .arg(archive)
        .args(["-C"])
        .arg(dest);
    let out = cmd
        .output()
        .await
        .map_err(|e| format!("Arşiv açılamadı (`tar` çalıştırılamadı): {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "Arşiv açma hatası: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(())
}

/// Downloads, SHA-256 verifies, and extracts a pinned `llama.cpp` runtime into `<data_dir>/engine/bin/<backend>`.
pub async fn install_local_engine(
    client: &reqwest::Client,
    data_dir: &Path,
    backend: &str,
) -> Result<PathBuf, String> {
    let os = current_os_key();
    let arch = current_arch_key();
    let pkg = lookup_engine_package(os, arch, backend).ok_or_else(|| {
        format!("{os}-{arch}-{backend} için sabitlenmiş motor paketi bulunamadı.")
    })?;

    let install_dir = data_dir.join("engine").join("bin").join(backend);
    let cache_dir = data_dir.join("engine").join("cache");
    tokio::fs::create_dir_all(&install_dir)
        .await
        .map_err(|e| format!("Motor dizini oluşturulamadı: {e}"))?;
    tokio::fs::create_dir_all(&cache_dir)
        .await
        .map_err(|e| format!("Önbellek dizini oluşturulamadı: {e}"))?;

    let main_archive = cache_dir.join(pkg.asset);
    download_and_verify_asset(
        client,
        pkg.version,
        pkg.asset,
        pkg.size,
        pkg.sha256,
        &main_archive,
    )
    .await?;
    extract_archive_to_dir(&main_archive, &install_dir).await?;
    let _ = tokio::fs::remove_file(&main_archive).await;

    if let (Some(rt_asset), Some(rt_size), Some(rt_sha)) =
        (pkg.runtime_asset, pkg.runtime_size, pkg.runtime_sha256)
    {
        let rt_archive = cache_dir.join(rt_asset);
        download_and_verify_asset(client, pkg.version, rt_asset, rt_size, rt_sha, &rt_archive)
            .await?;
        extract_archive_to_dir(&rt_archive, &install_dir).await?;
        let _ = tokio::fs::remove_file(&rt_archive).await;
    }

    let exe = engine_executable_name();
    let found = find_exe_recursive(&install_dir, exe, 4)
        .ok_or_else(|| format!("Arşiv açıldı ancak {exe} bulunamadı."))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if let Ok(meta) = std::fs::metadata(&found) {
            let mut perms = meta.permissions();
            perms.set_mode(0o755);
            let _ = std::fs::set_permissions(&found, perms);
        }
    }
    Ok(found)
}

#[derive(Clone)]
pub struct LocalEngineHandle {
    pub base_url: String,
    pub api_key: String,
    pub model_path: String,
    pub backend: String,
    child: Arc<Mutex<Option<Child>>>,
}

impl std::fmt::Debug for LocalEngineHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LocalEngineHandle")
            .field("base_url", &self.base_url)
            .field("model_path", &self.model_path)
            .field("backend", &self.backend)
            .finish()
    }
}

impl LocalEngineHandle {
    pub fn is_alive(&self) -> bool {
        let Ok(mut guard) = self.child.lock() else {
            return false;
        };
        if let Some(c) = guard.as_mut() {
            matches!(c.try_wait(), Ok(None))
        } else {
            false
        }
    }

    pub fn pid(&self) -> Option<u32> {
        self.child.lock().ok()?.as_ref().map(|c| c.id())
    }

    pub fn save_pid_file(&self, pid_path: &Path) {
        if let Some(pid) = self.pid() {
            if let Some(parent) = pid_path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let _ = std::fs::write(pid_path, pid.to_string());
        }
    }

    pub fn stop(&self) {
        if let Ok(mut guard) = self.child.lock() {
            if let Some(mut c) = guard.take() {
                let _ = c.kill();
                let _ = c.wait();
            }
        }
    }
}

/// Kills a previously tracked `llama-server` PID (handles orphaned VRAM holders on Windows/Unix).
pub fn kill_tracked_pid_file(pid_path: &Path) -> bool {
    let Ok(raw) = std::fs::read_to_string(pid_path) else {
        return false;
    };
    let _ = std::fs::remove_file(pid_path);
    let Ok(pid) = raw.trim().parse::<u32>() else {
        return false;
    };
    if pid == 0 {
        return false;
    }
    #[cfg(target_os = "windows")]
    {
        let mut cmd = Command::new("taskkill");
        suppress_console(&mut cmd);
        return cmd
            .args(["/PID", &pid.to_string(), "/T", "/F"])
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
    }
    #[cfg(not(target_os = "windows"))]
    {
        return Command::new("kill")
            .args(["-9", &pid.to_string()])
            .status()
            .map(|s| s.success())
            .unwrap_or(false);
    }
}

fn pick_free_loopback_port() -> Result<u16, String> {
    let listener = std::net::TcpListener::bind("127.0.0.1:0")
        .map_err(|e| format!("Yerel port ayrılamadı: {e}"))?;
    let port = listener
        .local_addr()
        .map_err(|e| format!("Port okunamadı: {e}"))?
        .port();
    Ok(port)
}

/// Spawns a local `llama-server` process on `127.0.0.1` and waits for `/health` readiness.
pub async fn start_local_engine(
    client: reqwest::Client,
    binary: PathBuf,
    backend: String,
    model_path: PathBuf,
    settings: Settings,
) -> Result<LocalEngineHandle, String> {
    if !binary.is_file() {
        return Err(format!("Motor dosyası bulunamadı: {}", binary.display()));
    }
    if !model_path.is_file() {
        return Err(format!("Model dosyası bulunamadı: {}", model_path.display()));
    }
    let port = pick_free_loopback_port()?;
    let api_key = format!("sk-kayriva-{}", uuid::Uuid::new_v4().simple());
    let args = build_llama_server_args(&model_path, "127.0.0.1", port, &api_key, &settings);

    let log_path = std::env::temp_dir().join(format!("kayriva_llama_{port}.log"));
    let log_file = std::fs::File::create(&log_path).ok();
    let stderr_cfg = log_file
        .map(Stdio::from)
        .unwrap_or_else(Stdio::null);

    let mut cmd = Command::new(&binary);
    suppress_console(&mut cmd);
    if let Some(parent) = binary.parent() {
        cmd.current_dir(parent);
    }
    cmd.args(&args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(stderr_cfg);

    let child = cmd
        .spawn()
        .map_err(|e| format!("llama-server başlatılamadı: {e}"))?;
    let child_arc = Arc::new(Mutex::new(Some(child)));
    let base_url = format!("http://127.0.0.1:{port}/v1");
    let health_url = format!("http://127.0.0.1:{port}/health");
    let models_url = format!("{base_url}/models");

    let start = Instant::now();
    let model_bytes = std::fs::metadata(&model_path).map(|m| m.len()).unwrap_or(0);
    let timeout = if model_bytes >= 10 * 1024 * 1024 * 1024 || backend == "cpu" {
        Duration::from_secs(300)
    } else {
        Duration::from_secs(120)
    };
    loop {
        if let Ok(mut guard) = child_arc.lock() {
            if let Some(c) = guard.as_mut() {
                if let Ok(Some(status)) = c.try_wait() {
                    let tail = std::fs::read_to_string(&log_path).unwrap_or_default();
                    let short: String = tail
                        .lines()
                        .rev()
                        .take(6)
                        .collect::<Vec<_>>()
                        .into_iter()
                        .rev()
                        .collect::<Vec<_>>()
                        .join("\n");
                    let _ = std::fs::remove_file(&log_path);
                    return Err(format!(
                        "llama-server erken kapandı ({status}).\n{short}"
                    ));
                }
            }
        }
        let ok_health = client
            .get(&health_url)
            .timeout(Duration::from_secs(2))
            .send()
            .await
            .map(|r| r.status().is_success())
            .unwrap_or(false);
        if ok_health {
            let ok_models = client
                .get(&models_url)
                .bearer_auth(&api_key)
                .timeout(Duration::from_secs(2))
                .send()
                .await
                .map(|r| r.status().is_success())
                .unwrap_or(false);
            if ok_models {
                let _ = std::fs::remove_file(&log_path);
                return Ok(LocalEngineHandle {
                    base_url,
                    api_key,
                    model_path: model_path.to_string_lossy().to_string(),
                    backend,
                    child: child_arc,
                });
            }
        }
        if start.elapsed() >= timeout {
            if let Ok(mut guard) = child_arc.lock() {
                if let Some(mut c) = guard.take() {
                    let _ = c.kill();
                    let _ = c.wait();
                }
            }
            let tail = std::fs::read_to_string(&log_path).unwrap_or_default();
            let short: String = tail
                .lines()
                .rev()
                .take(6)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect::<Vec<_>>()
                .join("\n");
            let _ = std::fs::remove_file(&log_path);
            let secs = timeout.as_secs();
            let hint = if backend == "cpu" {
                "\nİpucu: CPU motoru büyük modellerde çok yavaş yüklenir; NVIDIA GPU varsa Ayarlar → Temel'den CUDA motorunu indirin."
            } else {
                ""
            };
            if short.is_empty() {
                return Err(format!(
                    "llama-server {secs} sn içinde hazır olmadı.{hint}"
                ));
            }
            return Err(format!(
                "llama-server {secs} sn içinde hazır olmadı.\n{short}{hint}"
            ));
        }
        tokio::time::sleep(Duration::from_millis(500)).await;
    }
}
