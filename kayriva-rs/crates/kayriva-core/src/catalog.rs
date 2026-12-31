use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelPart {
    pub filename: String,
    #[serde(default)]
    pub remote_filename: String,
    #[serde(default)]
    pub sha256: String,
    #[serde(default)]
    pub size_bytes: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ModelMmproj {
    #[serde(default)]
    pub repo: String,
    pub filename: String,
    #[serde(default)]
    pub remote_filename: String,
    #[serde(default)]
    pub revision: String,
    #[serde(default)]
    pub sha256: String,
    #[serde(default)]
    pub size_bytes: u64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CatalogModel {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub repo: String,
    #[serde(default)]
    pub filename: String,
    #[serde(default)]
    pub remote_filename: String,
    #[serde(default)]
    pub quant: String,
    #[serde(default)]
    pub approx_gb: f64,
    #[serde(default)]
    pub params_b: Option<f64>,
    #[serde(default)]
    pub quality: String,
    #[serde(default)]
    pub license: String,
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub brand: String,
    #[serde(default)]
    pub capabilities: Vec<String>,
    #[serde(default)]
    pub size_bytes: u64,
    #[serde(default)]
    pub sha256: String,
    #[serde(default)]
    pub revision: String,
    #[serde(default)]
    pub format: String,
    #[serde(default)]
    pub tier: String,
    #[serde(default)]
    pub parts: Vec<ModelPart>,
    #[serde(default, alias = "projector")]
    pub mmproj: Option<ModelMmproj>,
}

pub fn load_catalog(path: impl AsRef<Path>) -> Result<Vec<CatalogModel>, std::io::Error> {
    let raw = std::fs::read_to_string(path)?;
    let models: Vec<CatalogModel> = serde_json::from_str(&raw)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    Ok(models)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TrustTier {
    Verified,
    Official,
    Community,
    Caution,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrustAssessment {
    pub tier: TrustTier,
    pub label: String,
    pub reason: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ExtensionEntry {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub publisher: String,
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub source: String,
    #[serde(default)]
    pub kind: String,
    #[serde(default)]
    pub package: String,
    #[serde(default)]
    pub entry: String,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub permissions: String,
    #[serde(default)]
    pub trust_origin: String,
    #[serde(default)]
    pub official_verified: bool,
}

#[derive(Debug, Deserialize)]
struct ExtensionCatalogFile {
    #[serde(default)]
    entries: Vec<ExtensionEntry>,
}

pub fn load_extension_catalog(path: impl AsRef<Path>) -> Result<Vec<ExtensionEntry>, std::io::Error> {
    let raw = std::fs::read_to_string(path)?;
    let mut parsed: ExtensionCatalogFile = serde_json::from_str(&raw)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    for entry in &mut parsed.entries {
        entry.trust_origin = "curated".to_string();
        entry.official_verified = true;
    }
    Ok(parsed.entries)
}

fn is_loopback_http(url: &str) -> bool {
    let low = url.trim().to_lowercase();
    let Some(rest) = low.strip_prefix("http://") else {
        return false;
    };
    let host = rest
        .split(['/', ':', '?'])
        .next()
        .unwrap_or("");
    matches!(host, "localhost" | "127.0.0.1" | "[::1]")
}

fn is_official_publisher(publisher: &str, package: &str) -> bool {
    let hay = format!("{} {}", publisher.to_lowercase(), package.to_lowercase());
    const OFFICIAL_ORGS: &[&str] = &[
        "modelcontextprotocol",
        "microsoft",
        "github",
        "anthropic",
        "google",
        "openai",
        "cloudflare",
        "supabase",
        "vercel",
        "stripe",
        "figma",
        "notion",
        "linear",
        "playwright",
    ];
    OFFICIAL_ORGS.iter().any(|org| hay.contains(org))
}

pub fn assess_extension_trust(ext: &ExtensionEntry) -> TrustAssessment {
    let url_low = ext.url.trim().to_lowercase();
    if ext.kind == "http" && url_low.starts_with("http://") && !is_loopback_http(&url_low) {
        return TrustAssessment {
            tier: TrustTier::Caution,
            label: "Dikkat".to_string(),
            reason: "Şifresiz HTTP bağlantısı; yalnızca güvendiğin sunucuları kullan.".to_string(),
        };
    }
    if ext.trust_origin == "curated" {
        return TrustAssessment {
            tier: TrustTier::Verified,
            label: "Doğrulanmış".to_string(),
            reason: "Kayriva küratörlü katalogda doğrulandı.".to_string(),
        };
    }
    if ext.official_verified || is_official_publisher(&ext.publisher, &ext.package) {
        return TrustAssessment {
            tier: TrustTier::Official,
            label: "Resmi".to_string(),
            reason: "Resmi yayıncı veya MCP Dizini doğrulamalı.".to_string(),
        };
    }
    TrustAssessment {
        tier: TrustTier::Community,
        label: "Topluluk".to_string(),
        reason: "Topluluk kaynağı; çalıştırmadan önce izinleri incele.".to_string(),
    }
}

pub fn assess_mcp_spec_trust(
    spec: &serde_json::Value,
    catalog: &[ExtensionEntry],
) -> TrustAssessment {
    if let Some(id) = spec.get("id").and_then(|v| v.as_str()) {
        if let Some(entry) = catalog.iter().find(|e| e.id == id) {
            return assess_extension_trust(entry);
        }
    }
    let transport = spec
        .get("transport")
        .and_then(|v| v.as_str())
        .unwrap_or("stdio")
        .to_lowercase();
    let url = spec
        .get("url")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_lowercase();
    if (transport == "http" || !url.is_empty()) && url.starts_with("http://") && !is_loopback_http(&url)
    {
        return TrustAssessment {
            tier: TrustTier::Caution,
            label: "Dikkat".to_string(),
            reason: "Şifresiz HTTP bağlantısı; yalnızca güvendiğin sunucuları kullan.".to_string(),
        };
    }
    let command = spec
        .get("command")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .trim()
        .to_lowercase();
    let cmd_bin = command.rsplit(['/', '\\']).next().unwrap_or(&command);
    if matches!(cmd_bin, "sh" | "bash" | "cmd" | "curl" | "wget") {
        return TrustAssessment {
            tier: TrustTier::Caution,
            label: "Dikkat".to_string(),
            reason: "Kabuk/indirme komutu yerel kullanıcı yetkinle doğrudan çalışır.".to_string(),
        };
    }
    if url.starts_with("https://")
        || matches!(cmd_bin, "npx" | "uvx" | "python3" | "python" | "docker")
    {
        return TrustAssessment {
            tier: TrustTier::Community,
            label: "Özel".to_string(),
            reason: "Kullanıcı tanımlı bağlantı; yerel izinlerle çalışır.".to_string(),
        };
    }
    TrustAssessment {
        tier: TrustTier::Community,
        label: "Özel".to_string(),
        reason: "Kullanıcı tanımlı bağlantı; çalıştırmadan önce kaynağı doğrula.".to_string(),
    }
}

pub fn load_verified_skill_hashes(path: impl AsRef<Path>) -> HashMap<String, String> {
    let mut map = HashMap::new();
    let Ok(raw) = std::fs::read_to_string(path) else {
        return map;
    };
    let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) else {
        return map;
    };
    let Some(entries) = val.get("entries").and_then(|v| v.as_array()) else {
        return map;
    };
    for ent in entries {
        let Some(id) = ent.get("id").and_then(|v| v.as_str()) else {
            continue;
        };
        if let Some(hash) = ent
            .get("files")
            .and_then(|f| f.get("SKILL.md"))
            .and_then(|h| h.as_str())
        {
            if !hash.trim().is_empty() {
                map.insert(id.to_string(), hash.trim().to_lowercase());
            }
        }
    }
    map
}

pub fn assess_skill_trust(
    skill: &SkillEntry,
    verified_hashes: &HashMap<String, String>,
) -> TrustAssessment {
    if let Some(expected) = verified_hashes.get(&skill.id) {
        let matches = std::fs::read(&skill.path)
            .map(|bytes| hex::encode(Sha256::digest(&bytes)) == expected.to_lowercase())
            .unwrap_or(false);
        return if matches {
            TrustAssessment {
                tier: TrustTier::Verified,
                label: "Doğrulanmış".to_string(),
                reason: "SKILL.md SHA-256 özeti resmi katalogla eşleşti.".to_string(),
            }
        } else {
            TrustAssessment {
                tier: TrustTier::Caution,
                label: "Değiştirilmiş".to_string(),
                reason: "SKILL.md özeti resmi katalogla eşleşmiyor.".to_string(),
            }
        };
    }
    if skill.source == "skills" {
        TrustAssessment {
            tier: TrustTier::Community,
            label: "Yerel".to_string(),
            reason: "Yerel beceri kılavuzu (yalnızca metin).".to_string(),
        }
    } else {
        TrustAssessment {
            tier: TrustTier::Community,
            label: "Harici".to_string(),
            reason: "Harici dizinden yüklendi; içeriği gözden geçir.".to_string(),
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq, Eq)]
pub struct SkillEntry {
    pub id: String,
    pub name: String,
    pub description: String,
    pub category: String,
    pub source: String,
    pub path: String,
}

fn strip_yaml_quotes(s: &str) -> String {
    let t = s.trim();
    if (t.starts_with('"') && t.ends_with('"')) || (t.starts_with('\'') && t.ends_with('\'')) {
        if t.len() >= 2 {
            return t[1..t.len() - 1].trim().to_string();
        }
    }
    t.to_string()
}

fn infer_skill_category(id: &str, description: &str) -> &'static str {
    let hay = format!("{} {}", id.to_lowercase(), description.to_lowercase());
    if hay.contains("design") || hay.contains("ui") || hay.contains("theme") || hay.contains("tasar") || hay.contains("frontend") {
        "Tasarım"
    } else if hay.contains("test") || hay.contains("tdd") || hay.contains("debug") || hay.contains("audit") {
        "Test"
    } else if hay.contains("doc") || hay.contains("belge") || hay.contains("write") || hay.contains("markdown") {
        "Belgeler"
    } else if hay.contains("research") || hay.contains("araşt") || hay.contains("search") {
        "Araştırma"
    } else if hay.contains("mcp") || hay.contains("skill") || hay.contains("plugin") || hay.contains("tool") {
        "Araçlar"
    } else if hay.contains("code") || hay.contains("rust") || hay.contains("python") || hay.contains("flutter") || hay.contains("firebase") {
        "Kod"
    } else {
        "Genel"
    }
}

fn parse_skill_md(path: &Path, source: &str) -> Option<SkillEntry> {
    let raw = std::fs::read_to_string(path).ok()?;
    let fallback_id = path
        .parent()
        .and_then(|p| p.file_name())
        .and_then(|n| n.to_str())
        .unwrap_or("skill")
        .to_string();
    let mut name = fallback_id.clone();
    let mut description = String::new();
    if let Some(rest) = raw.strip_prefix("---\n").or_else(|| raw.strip_prefix("---\r\n")) {
        if let Some(end) = rest.find("\n---") {
            let fm = &rest[..end];
            for line in fm.lines() {
                if let Some(val) = line.strip_prefix("name:") {
                    let v = strip_yaml_quotes(val);
                    if !v.is_empty() {
                        name = v;
                    }
                } else if let Some(val) = line.strip_prefix("description:") {
                    description = strip_yaml_quotes(val);
                }
            }
        }
    }
    if description.is_empty() {
        description = raw
            .lines()
            .skip_while(|l| l.trim().is_empty() || l.trim().starts_with("---") || l.trim().starts_with('#'))
            .next()
            .unwrap_or("Yerel beceri kılavuzu")
            .trim()
            .chars()
            .take(180)
            .collect();
    }
    let id = name
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '-' || c == '_' { c } else { '-' })
        .collect::<String>()
        .trim_matches('-')
        .to_string();
    let id = if id.is_empty() { fallback_id } else { id };
    let category = infer_skill_category(&id, &description).to_string();
    Some(SkillEntry {
        id,
        name,
        description,
        category,
        source: source.to_string(),
        path: path.to_string_lossy().to_string(),
    })
}

/// Scans local skill directories (`<root>/*/SKILL.md` and `<root>/SKILL.md`), deduplicating by id.
pub fn discover_local_skills(roots: &[std::path::PathBuf]) -> Vec<SkillEntry> {
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for root in roots {
        if !root.exists() {
            continue;
        }
        let source = root
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("yerel")
            .to_string();
        let direct = root.join("SKILL.md");
        if direct.is_file() {
            if let Some(entry) = parse_skill_md(&direct, &source) {
                if seen.insert(entry.id.clone()) {
                    out.push(entry);
                }
            }
        }
        if let Ok(entries) = std::fs::read_dir(root) {
            for ent in entries.flatten() {
                let p = ent.path();
                if p.is_dir() {
                    let skill_md = p.join("SKILL.md");
                    if skill_md.is_file() {
                        if let Some(entry) = parse_skill_md(&skill_md, &source) {
                            if seen.insert(entry.id.clone()) {
                                out.push(entry);
                            }
                        }
                    }
                }
            }
        }
    }
    out.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    out
}

fn infer_mcp_category(name: &str, desc: &str) -> String {
    let hay = format!("{} {}", name.to_lowercase(), desc.to_lowercase());
    if hay.contains("sql") || hay.contains("postgres") || hay.contains("sqlite") || hay.contains("database") || hay.contains("db") {
        "Veritabanı".to_string()
    } else if hay.contains("browser") || hay.contains("playwright") || hay.contains("chrome") || hay.contains("web") || hay.contains("poll") {
        "Web".to_string()
    } else if hay.contains("git") || hay.contains("github") || hay.contains("code") {
        "Kod".to_string()
    } else if hay.contains("file") || hay.contains("drive") || hay.contains("storage") {
        "Dosyalar".to_string()
    } else if hay.contains("design") || hay.contains("figma") || hay.contains("canva") {
        "Tasarım".to_string()
    } else if hay.contains("doc") || hay.contains("pdf") || hay.contains("notion") || hay.contains("markdown") {
        "Belgeler".to_string()
    } else if hay.contains("blender") || hay.contains("unreal") || hay.contains("godot") || hay.contains("3d") {
        "3D".to_string()
    } else {
        "MCP Dizini".to_string()
    }
}

/// Parses the official MCP Registry (`https://registry.modelcontextprotocol.io/v0/servers`) JSON response.
pub fn parse_mcp_registry_response(val: &serde_json::Value) -> Vec<ExtensionEntry> {
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let Some(servers) = val.get("servers").and_then(|s| s.as_array()) else {
        return out;
    };
    for item in servers {
        let srv = item.get("server").unwrap_or(item);
        let raw_name = srv.get("name").and_then(|v| v.as_str()).unwrap_or("").trim();
        if raw_name.is_empty() || !seen.insert(raw_name.to_string()) {
            continue;
        }
        let title = srv
            .get("title")
            .and_then(|v| v.as_str())
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(raw_name);
        let description = srv
            .get("description")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let publisher = raw_name
            .split('/')
            .next()
            .unwrap_or("MCP Registry")
            .to_string();
        let source = srv
            .get("websiteUrl")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let mut kind = String::new();
        let mut package = String::new();
        let mut url = String::new();
        if let Some(remotes) = srv.get("remotes").and_then(|v| v.as_array()) {
            if let Some(first_url) = remotes
                .first()
                .and_then(|r| r.get("url"))
                .and_then(|v| v.as_str())
            {
                kind = "http".to_string();
                url = first_url.to_string();
            }
        }
        if kind.is_empty() {
            if let Some(pkgs) = srv.get("packages").and_then(|v| v.as_array()) {
                if let Some(pkg) = pkgs.first() {
                    let reg = pkg
                        .get("registryType")
                        .and_then(|v| v.as_str())
                        .unwrap_or("npm");
                    kind = match reg {
                        "pypi" => "python",
                        "oci" => "docker",
                        _ => "npm",
                    }
                    .to_string();
                    package = pkg
                        .get("identifier")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                }
            }
        }
        if kind.is_empty() {
            continue;
        }
        let category = infer_mcp_category(title, &description);
        let permissions = if kind == "http" {
            format!("Uzak HTTP MCP bağlantısı ({url}). Yalnızca güvendiğin sunucuları ekle.")
        } else {
            format!("Yerel {kind} MCP süreci ({package}) kullanıcı yetkinle çalışır.")
        };
        let official_verified = item
            .get("_meta")
            .and_then(|m| m.get("io.modelcontextprotocol.registry/official"))
            .and_then(|o| o.get("status"))
            .and_then(|s| s.as_str())
            == Some("active");
        out.push(ExtensionEntry {
            id: raw_name.to_string(),
            name: title.to_string(),
            publisher,
            category,
            description,
            source,
            kind,
            package,
            entry: String::new(),
            args: Vec::new(),
            url,
            permissions,
            trust_origin: "registry".to_string(),
            official_verified,
        });
    }
    out
}

/// Fetches live MCP servers from the official Model Context Protocol Registry v0 API.
pub async fn fetch_official_mcp_registry(
    client: &reqwest::Client,
    query: &str,
    limit: usize,
) -> Result<Vec<ExtensionEntry>, String> {
    let lim = limit.clamp(1, 50);
    let mut endpoint = format!("https://registry.modelcontextprotocol.io/v0/servers?limit={lim}");
    let q = query.trim();
    if !q.is_empty() {
        let encoded: String = q
            .bytes()
            .flat_map(|b| match b {
                b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' => {
                    vec![b as char]
                }
                b' ' => vec!['+'],
                _ => format!("%{b:02X}").chars().collect(),
            })
            .collect();
        endpoint.push_str(&format!("&search={encoded}"));
    }
    let resp = client
        .get(&endpoint)
        .header("User-Agent", "Kayriva/1.0")
        .send()
        .await
        .map_err(|e| e.to_string())?;
    if !resp.status().is_success() {
        return Err(format!("MCP Dizini HTTP {}", resp.status()));
    }
    let val: serde_json::Value = resp.json().await.map_err(|e| e.to_string())?;
    Ok(parse_mcp_registry_response(&val))
}

/// Reads standard `{"mcpServers": {...}}` JSON files from local agent configs without copying secret values.
pub fn discover_local_mcp_configs(paths: &[std::path::PathBuf]) -> Vec<serde_json::Value> {
    let mut out = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for path in paths {
        let Ok(raw) = std::fs::read_to_string(path) else {
            continue;
        };
        let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) else {
            continue;
        };
        let Some(servers) = val.get("mcpServers").and_then(|v| v.as_object()) else {
            continue;
        };
        for (name, spec) in servers {
            if !seen.insert(name.to_lowercase()) {
                continue;
            }
            if let Some(url) = spec
                .get("url")
                .or_else(|| spec.get("serverUrl"))
                .and_then(|v| v.as_str())
            {
                out.push(serde_json::json!({
                    "id": name.to_lowercase(),
                    "name": name,
                    "transport": "http",
                    "url": url,
                    "enabled": false,
                }));
            } else if let Some(cmd) = spec.get("command").and_then(|v| v.as_str()) {
                let args: Vec<String> = spec
                    .get("args")
                    .and_then(|v| v.as_array())
                    .map(|arr| {
                        arr.iter()
                            .filter_map(|x| x.as_str().map(String::from))
                            .collect()
                    })
                    .unwrap_or_default();
                out.push(serde_json::json!({
                    "id": name.to_lowercase(),
                    "name": name,
                    "transport": "stdio",
                    "command": cmd,
                    "args": args,
                    "enabled": false,
                }));
            }
        }
    }
    out
}

/// Parses verified `.gguf` variants from a Hugging Face `/api/models/{repo}?blobs=true` JSON response.
pub fn parse_hf_gguf_variants(repo: &str, api_json: &serde_json::Value) -> Vec<CatalogModel> {
    let revision = api_json
        .get("sha")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let license = api_json
        .get("cardData")
        .and_then(|c| c.get("license"))
        .and_then(|v| v.as_str())
        .unwrap_or("unknown")
        .to_string();
    let brand = repo.split('/').next().unwrap_or("community").to_string();
    let mut out = Vec::new();
    let Some(siblings) = api_json.get("siblings").and_then(|v| v.as_array()) else {
        return out;
    };
    for s in siblings {
        let Some(filename) = s.get("rfilename").and_then(|v| v.as_str()) else {
            continue;
        };
        let lower = filename.to_ascii_lowercase();
        if !lower.ends_with(".gguf") || lower.contains("mmproj") {
            continue;
        }
        let lfs = s.get("lfs");
        let size_bytes = lfs
            .and_then(|l| l.get("size"))
            .or_else(|| s.get("size"))
            .and_then(|v| v.as_u64())
            .unwrap_or(0);
        let sha256 = lfs
            .and_then(|l| l.get("sha256"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        let base_name = filename.trim_end_matches(".gguf").trim_end_matches(".GGUF");
        let quant = base_name
            .rsplit(['-', '.'])
            .next()
            .unwrap_or("GGUF")
            .to_string();
        let approx_gb = if size_bytes > 0 {
            (size_bytes as f64 / (1024.0 * 1024.0 * 1024.0) * 100.0).round() / 100.0
        } else {
            0.0
        };
        let id = format!(
            "hf-{}-{}",
            repo.replace('/', "-").to_ascii_lowercase(),
            base_name.to_ascii_lowercase()
        );
        out.push(CatalogModel {
            id,
            name: base_name.to_string(),
            repo: repo.to_string(),
            filename: filename.to_string(),
            remote_filename: filename.to_string(),
            quant,
            approx_gb,
            params_b: None,
            quality: "Hugging Face live".to_string(),
            license: license.clone(),
            category: "Synced".to_string(),
            brand: brand.clone(),
            capabilities: vec!["chat".to_string()],
            size_bytes,
            sha256,
            revision: revision.clone(),
            format: "gguf".to_string(),
            tier: "community".to_string(),
            parts: Vec::new(),
            mmproj: None,
        });
    }
    out
}

/// Fetches verified GGUF file metadata for a Hugging Face `owner/repo` slug.
pub async fn sync_hf_repo_models(
    client: &reqwest::Client,
    repo: &str,
) -> Result<Vec<CatalogModel>, String> {
    let clean = repo.trim();
    let slug = crate::updater::validate_repo_slug(clean)?;
    let url = format!("https://huggingface.co/api/models/{slug}?blobs=true");
    let resp = client
        .get(&url)
        .timeout(std::time::Duration::from_secs(15))
        .header("User-Agent", "Kayriva/2.0 (catalog-sync)")
        .send()
        .await
        .map_err(|e| format!("Hugging Face bağlantı hatası: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("Hugging Face HTTP {} döndürdü.", resp.status()));
    }
    let val: serde_json::Value = resp
        .json()
        .await
        .map_err(|e| format!("Hugging Face JSON hatası: {e}"))?;
    let models = parse_hf_gguf_variants(&slug, &val);
    if models.is_empty() {
        return Err("Bu depoda indirilebilir GGUF dosyası bulunamadı.".to_string());
    }
    Ok(models)
}
