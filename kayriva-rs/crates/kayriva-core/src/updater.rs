//! Bounded GitHub Releases update checker and SHA-256-verified downloader.
//! Never sends credentials, chats, or local paths.

use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::cmp::Ordering;
use std::path::{Path, PathBuf};
use std::time::Duration;

pub const DEFAULT_UPDATE_REPO: &str = "sayrias/Kayriva";
const MAX_ASSET_BYTES: u64 = 512 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SemVer {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
    pub pre: Vec<String>,
    pub raw: String,
}

impl Ord for SemVer {
    fn cmp(&self, other: &Self) -> Ordering {
        (self.major, self.minor, self.patch)
            .cmp(&(other.major, other.minor, other.patch))
            .then_with(|| match (self.pre.is_empty(), other.pre.is_empty()) {
                (true, true) => Ordering::Equal,
                (true, false) => Ordering::Greater,
                (false, true) => Ordering::Less,
                (false, false) => {
                    for (a, b) in self.pre.iter().zip(other.pre.iter()) {
                        if a == b {
                            continue;
                        }
                        match (a.parse::<u64>(), b.parse::<u64>()) {
                            (Ok(na), Ok(nb)) => return na.cmp(&nb),
                            (Ok(_), Err(_)) => return Ordering::Less,
                            (Err(_), Ok(_)) => return Ordering::Greater,
                            (Err(_), Err(_)) => return a.cmp(b),
                        }
                    }
                    self.pre.len().cmp(&other.pre.len())
                }
            })
    }
}

impl PartialOrd for SemVer {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Parses strict SemVer (e.g. `v2.0.0-beta.1`, `2.0.0`, `2.0.0-beta.10+build1`).
pub fn parse_semver(input: &str) -> Option<SemVer> {
    let trimmed = input.trim();
    if trimmed.is_empty() || trimmed.len() > 120 {
        return None;
    }
    let no_v = trimmed.strip_prefix('v').unwrap_or(trimmed);
    let (without_build, _) = no_v.split_once('+').unwrap_or((no_v, ""));
    let (core, pre_str) = match without_build.split_once('-') {
        Some((c, p)) => (c, Some(p)),
        None => (without_build, None),
    };
    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts.next()?.parse::<u64>().ok()?;
    let patch = parts.next()?.parse::<u64>().ok()?;
    if parts.next().is_some() {
        return None;
    }
    let pre = match pre_str {
        Some(p) => {
            if p.is_empty() {
                return None;
            }
            let items: Vec<String> = p.split('.').map(|s| s.to_string()).collect();
            if items.iter().any(|s| {
                s.is_empty()
                    || !s
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric())
            }) {
                return None;
            }
            items
        }
        None => Vec::new(),
    };
    Some(SemVer {
        major,
        minor,
        patch,
        pre,
        raw: no_v.to_string(),
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateAsset {
    pub name: String,
    pub url: String,
    pub size: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdateReleaseInfo {
    pub tag: String,
    pub version: String,
    pub html_url: String,
    pub notes_preview: String,
    pub asset: Option<UpdateAsset>,
    pub sha256sums_url: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateCheckOutcome {
    UpToDate { current: String, latest: String },
    Available(UpdateReleaseInfo),
}

pub fn validate_repo_slug(repo: &str) -> Result<String, String> {
    let clean = repo.trim();
    let Some((owner, name)) = clean.split_once('/') else {
        return Err("Güncelleme deposu `sahip/depo` biçiminde olmalı.".to_string());
    };
    let valid_seg = |s: &str| {
        !s.is_empty()
            && s != "."
            && s != ".."
            && s.chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    };
    if !valid_seg(owner) || !valid_seg(name) || name.contains('/') {
        return Err("Geçersiz GitHub depo adı.".to_string());
    }
    Ok(format!("{owner}/{name}"))
}

pub fn select_platform_asset(
    assets: &[UpdateAsset],
    os: &str,
    arch: &str,
    prefer_portable: bool,
) -> Option<UpdateAsset> {
    let arch_matches = |name: &str| {
        let low = name.to_ascii_lowercase();
        match arch {
            "aarch64" | "arm64" => low.contains("aarch64") || low.contains("arm64"),
            _ => low.contains("x86_64") || low.contains("x64") || low.contains("amd64"),
        }
    };
    let find_matching = |pred: &dyn Fn(&str) -> bool| -> Option<UpdateAsset> {
        assets
            .iter()
            .find(|a| {
                let low = a.name.to_ascii_lowercase();
                arch_matches(&low) && pred(&low)
            })
            .cloned()
    };

    if os == "windows" {
        if prefer_portable {
            if let Some(a) = find_matching(&|l| l.ends_with("-portable.exe")) {
                return Some(a);
            }
        }
        if let Some(a) = find_matching(&|l| l.ends_with("-setup.exe")) {
            return Some(a);
        }
        return find_matching(&|l| l.ends_with(".exe"));
    }
    if os == "linux" {
        if let Some(a) = find_matching(&|l| l.ends_with(".appimage")) {
            return Some(a);
        }
        if let Some(a) = find_matching(&|l| l.ends_with(".deb")) {
            return Some(a);
        }
        return find_matching(&|l| l.ends_with(".rpm"));
    }
    None
}

pub fn parse_sha256sums_for(text: &str, asset_name: &str) -> Option<String> {
    for line in text.lines() {
        let mut parts = line.split_whitespace();
        let hash = parts.next()?;
        let name = parts.next()?.trim_start_matches('*');
        if name == asset_name
            && hash.len() == 64
            && hash.chars().all(|c| c.is_ascii_hexdigit())
        {
            return Some(hash.to_ascii_lowercase());
        }
    }
    None
}

/// Checks GitHub Releases for a newer SemVer tag than `current_version`.
pub async fn check_github_update(
    client: &reqwest::Client,
    repo: &str,
    current_version: &str,
    prefer_portable: bool,
) -> Result<UpdateCheckOutcome, String> {
    let slug = validate_repo_slug(repo)?;
    let current = parse_semver(current_version)
        .ok_or_else(|| format!("Geçerli sürüm okunamadı: {current_version}"))?;
    let url = format!("https://api.github.com/repos/{slug}/releases?per_page=10");
    let resp = client
        .get(&url)
        .timeout(Duration::from_secs(12))
        .header("User-Agent", "Kayriva/2.0 (update-check)")
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .map_err(|e| format!("Güncelleme kontrolü başarısız: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("GitHub API HTTP {} döndürdü.", resp.status()));
    }
    let releases: Vec<serde_json::Value> = resp
        .json()
        .await
        .map_err(|e| format!("GitHub yanıtı okunamadı: {e}"))?;

    let mut best: Option<(SemVer, serde_json::Value)> = None;
    for rel in releases {
        if rel.get("draft").and_then(|v| v.as_bool()).unwrap_or(false) {
            continue;
        }
        let Some(tag) = rel.get("tag_name").and_then(|v| v.as_str()) else {
            continue;
        };
        let Some(ver) = parse_semver(tag) else {
            continue;
        };
        if best.as_ref().map(|(bv, _)| &ver > bv).unwrap_or(true) {
            best = Some((ver, rel));
        }
    }

    let Some((latest_ver, rel)) = best else {
        return Ok(UpdateCheckOutcome::UpToDate {
            current: current.raw,
            latest: current_version.to_string(),
        });
    };

    if latest_ver <= current {
        return Ok(UpdateCheckOutcome::UpToDate {
            current: current.raw,
            latest: latest_ver.raw,
        });
    }

    let tag = rel
        .get("tag_name")
        .and_then(|v| v.as_str())
        .unwrap_or(&latest_ver.raw)
        .to_string();
    let html_url = rel
        .get("html_url")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let body = rel
        .get("body")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim();
    let notes_preview: String = body.chars().take(600).collect();

    let mut assets = Vec::new();
    let mut sha256sums_url = None;
    if let Some(arr) = rel.get("assets").and_then(|v| v.as_array()) {
        for item in arr {
            let name = item.get("name").and_then(|v| v.as_str()).unwrap_or("");
            let dl = item
                .get("browser_download_url")
                .and_then(|v| v.as_str())
                .unwrap_or("");
            let size = item.get("size").and_then(|v| v.as_u64()).unwrap_or(0);
            if name.is_empty() || !dl.starts_with("https://") {
                continue;
            }
            if name.eq_ignore_ascii_case("SHA256SUMS.txt") {
                sha256sums_url = Some(dl.to_string());
                continue;
            }
            assets.push(UpdateAsset {
                name: name.to_string(),
                url: dl.to_string(),
                size,
            });
        }
    }

    let os = if cfg!(target_os = "windows") {
        "windows"
    } else if cfg!(target_os = "macos") {
        "macos"
    } else {
        "linux"
    };
    let arch = if cfg!(target_arch = "aarch64") {
        "aarch64"
    } else {
        "x86_64"
    };
    let asset = select_platform_asset(&assets, os, arch, prefer_portable);

    Ok(UpdateCheckOutcome::Available(UpdateReleaseInfo {
        tag,
        version: latest_ver.raw,
        html_url,
        notes_preview,
        asset,
        sha256sums_url,
    }))
}

fn is_allowed_github_url(url: &str) -> bool {
    let Ok(parsed) = reqwest::Url::parse(url) else {
        return false;
    };
    if parsed.scheme() != "https" {
        return false;
    }
    let Some(host) = parsed.host_str() else {
        return false;
    };
    let low = host.to_ascii_lowercase();
    low == "github.com"
        || low.ends_with(".github.com")
        || low == "githubusercontent.com"
        || low.ends_with(".githubusercontent.com")
}

/// Downloads a GitHub release asset to `dest_dir`, verifying `SHA256SUMS.txt` when available.
pub async fn download_verified_update(
    client: &reqwest::Client,
    release: &UpdateReleaseInfo,
    dest_dir: &Path,
) -> Result<(PathBuf, bool), String> {
    let asset = release
        .asset
        .as_ref()
        .ok_or_else(|| "Bu platform için uygun sürüm paketi bulunamadı.".to_string())?;
    if !is_allowed_github_url(&asset.url) {
        return Err("İndirme URL'si güvenilir GitHub alan adında değil.".to_string());
    }
    let safe_name = asset
        .name
        .rsplit(['/', '\\'])
        .next()
        .unwrap_or("kayriva-update");

    let mut expected_sha: Option<String> = None;
    if let Some(sums_url) = &release.sha256sums_url {
        if is_allowed_github_url(sums_url) {
            if let Ok(resp) = client
                .get(sums_url)
                .timeout(Duration::from_secs(12))
                .header("User-Agent", "Kayriva/2.0")
                .send()
                .await
            {
                if resp.status().is_success() {
                    if let Ok(txt) = resp.text().await {
                        expected_sha = parse_sha256sums_for(&txt, &asset.name);
                    }
                }
            }
        }
    }

    tokio::fs::create_dir_all(dest_dir)
        .await
        .map_err(|e| format!("Güncelleme klasörü oluşturulamadı: {e}"))?;
    let dest = dest_dir.join(safe_name);
    let tmp = dest.with_extension("part");

    let resp = client
        .get(&asset.url)
        .timeout(Duration::from_secs(300))
        .header("User-Agent", "Kayriva/2.0")
        .send()
        .await
        .map_err(|e| format!("İndirme hatası: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("İndirme HTTP {} döndürdü.", resp.status()));
    }

    let mut file = tokio::fs::File::create(&tmp)
        .await
        .map_err(|e| format!("Dosya yazılamadı: {e}"))?;
    let mut hasher = Sha256::new();
    let mut written: u64 = 0;
    let mut stream = resp.bytes_stream();
    while let Some(chunk) = stream.next().await {
        let bytes = chunk.map_err(|e| format!("Akış hatası: {e}"))?;
        written = written.saturating_add(bytes.len() as u64);
        if written > MAX_ASSET_BYTES {
            let _ = tokio::fs::remove_file(&tmp).await;
            return Err("Güncelleme dosyası 512 MiB sınırını aştı.".to_string());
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
    let verified = if let Some(exp) = expected_sha {
        if got != exp {
            let _ = tokio::fs::remove_file(&tmp).await;
            return Err("SHA-256 doğrulaması başarısız; indirilen dosya silindi.".to_string());
        }
        true
    } else {
        false
    };

    tokio::fs::rename(&tmp, &dest)
        .await
        .map_err(|e| format!("Dosya taşınamadı: {e}"))?;
    Ok((dest, verified))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateApplyMode {
    WindowsInstaller,
    WindowsPortable,
    LinuxAppImage,
    ManualPackage,
}

/// Classifies a downloaded update package to decide how it can be applied.
pub fn classify_update_package(path: &Path) -> UpdateApplyMode {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();
    if name.ends_with(".exe") {
        if name.contains("setup") || name.contains("installer") {
            UpdateApplyMode::WindowsInstaller
        } else {
            UpdateApplyMode::WindowsPortable
        }
    } else if name.ends_with(".appimage") {
        UpdateApplyMode::LinuxAppImage
    } else {
        UpdateApplyMode::ManualPackage
    }
}

/// Builds a hidden Windows batch script that waits for `pid` to exit, runs NSIS `/S` silently,
/// and relaunches the installed application automatically without clicking through a wizard.
pub fn build_windows_silent_installer_script(
    installer_path: &str,
    target_exe: &str,
    pid: u32,
) -> String {
    format!(
        "@echo off\r\n\
         :waitloop\r\n\
         tasklist /FI \"PID eq {pid}\" 2>NUL | find \"{pid}\" >NUL\r\n\
         if not errorlevel 1 (\r\n\
           timeout /t 1 /nobreak >NUL\r\n\
           goto waitloop\r\n\
         )\r\n\
         start /wait \"\" \"{installer_path}\" /S\r\n\
         start \"\" \"{target_exe}\"\r\n\
         del \"%~f0\" >NUL 2>&1\r\n"
    )
}

/// Launches the verified update installer or schedules an in-place swap & restart.
/// Returns `Ok(true)` when the caller should exit so the update can finish replacing the binary.
pub fn apply_downloaded_update(package_path: &Path) -> Result<bool, String> {
    if !package_path.is_file() {
        return Err(format!("Güncelleme paketi bulunamadı: {}", package_path.display()));
    }
    match classify_update_package(package_path) {
        UpdateApplyMode::WindowsInstaller => {
            #[cfg(target_os = "windows")]
            {
                let target_exe = std::env::current_exe()
                    .map_err(|e| format!("Mevcut uygulama yolu alınamadı: {e}"))?;
                let helper = std::env::temp_dir().join("kayriva_silent_install.cmd");
                let script = build_windows_silent_installer_script(
                    &package_path.to_string_lossy(),
                    &target_exe.to_string_lossy(),
                    std::process::id(),
                );
                std::fs::write(&helper, script)
                    .map_err(|e| format!("Kurulum betiği yazılamadı: {e}"))?;
                let mut cmd = std::process::Command::new("cmd");
                crate::process_util::suppress_console(&mut cmd);
                cmd.args(["/C", &helper.to_string_lossy()])
                    .spawn()
                    .map_err(|e| format!("Sessiz kurulum başlatılamadı: {e}"))?;
                return Ok(true);
            }
            #[cfg(not(target_os = "windows"))]
            {
                Err("Windows kurulum paketi bu işletim sisteminde çalıştırılamaz.".to_string())
            }
        }
        UpdateApplyMode::WindowsPortable => {
            #[cfg(target_os = "windows")]
            {
                let target_exe = std::env::current_exe()
                    .map_err(|e| format!("Mevcut uygulama yolu alınamadı: {e}"))?;
                let helper = std::env::temp_dir().join("kayriva_apply_update.cmd");
                let pkg = package_path.to_string_lossy();
                let dst = target_exe.to_string_lossy();
                let pid = std::process::id();
                let script = format!(
                    "@echo off\r\n\
                     :waitloop\r\n\
                     tasklist /FI \"PID eq {pid}\" 2>NUL | find \"{pid}\" >NUL\r\n\
                     if not errorlevel 1 (\r\n\
                       timeout /t 1 /nobreak >NUL\r\n\
                       goto waitloop\r\n\
                     )\r\n\
                     copy /Y \"{pkg}\" \"{dst}\" >NUL\r\n\
                     if errorlevel 1 exit /b 1\r\n\
                     start \"\" \"{dst}\"\r\n\
                     del \"%~f0\" >NUL 2>&1\r\n"
                );
                std::fs::write(&helper, script)
                    .map_err(|e| format!("Güncelleme betiği yazılamadı: {e}"))?;
                let mut cmd = std::process::Command::new("cmd");
                crate::process_util::suppress_console(&mut cmd);
                cmd.args(["/C", &helper.to_string_lossy()])
                    .spawn()
                    .map_err(|e| format!("Güncelleme yardımcısı başlatılamadı: {e}"))?;
                return Ok(true);
            }
            #[cfg(not(target_os = "windows"))]
            {
                Err("Windows taşınabilir paketi bu işletim sisteminde çalıştırılamaz.".to_string())
            }
        }
        UpdateApplyMode::LinuxAppImage => {
            #[cfg(all(unix, not(target_os = "macos")))]
            {
                use std::os::unix::fs::PermissionsExt;
                let mut perms = std::fs::metadata(package_path)
                    .map_err(|e| format!("Dosya izni okunamadı: {e}"))?
                    .permissions();
                perms.set_mode(0o755);
                let _ = std::fs::set_permissions(package_path, perms);
                let target = std::env::var_os("APPIMAGE")
                    .map(PathBuf::from)
                    .or_else(|| std::env::current_exe().ok())
                    .ok_or_else(|| "Hedef AppImage yolu bulunamadı.".to_string())?;
                if let Err(_) = std::fs::rename(package_path, &target) {
                    let staged = target.with_extension("AppImage.new");
                    std::fs::copy(package_path, &staged)
                        .map_err(|e| format!("AppImage kopyalanamadı: {e}"))?;
                    std::fs::rename(&staged, &target)
                        .map_err(|e| format!("AppImage değiştirilemedi: {e}"))?;
                }
                std::process::Command::new(&target)
                    .spawn()
                    .map_err(|e| format!("Yeni sürüm başlatılamadı: {e}"))?;
                return Ok(true);
            }
            #[cfg(not(all(unix, not(target_os = "macos"))))]
            {
                Err("AppImage bu işletim sisteminde çalıştırılamaz.".to_string())
            }
        }
        UpdateApplyMode::ManualPackage => Ok(false),
    }
}
