//! Real web search (DuckDuckGo HTML + optional SearXNG JSON) with SSRF checks.
//! Never fabricates or mocks search results; failures return explicit `Err`.

use serde::{Deserialize, Serialize};
use std::net::IpAddr;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WebSearchResult {
    pub title: String,
    pub url: String,
    pub snippet: String,
}

/// Rejects loopback, private, link-local, credential-bearing, and non-HTTP(S) URLs.
pub fn is_public_web_url(url: &str) -> bool {
    let Ok(parsed) = reqwest::Url::parse(url.trim()) else {
        return false;
    };
    if !matches!(parsed.scheme(), "http" | "https") {
        return false;
    }
    if !parsed.username().is_empty() || parsed.password().is_some() {
        return false;
    }
    let Some(host) = parsed.host_str() else {
        return false;
    };
    let lower = host.trim_matches(['[', ']']).to_ascii_lowercase();
    if lower.is_empty() || lower == "localhost" || lower.ends_with(".local") {
        return false;
    }
    if let Ok(ip) = lower.parse::<IpAddr>() {
        return is_global_ip(ip);
    }
    true
}

fn is_global_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => {
            let o = v4.octets();
            !(v4.is_loopback()
                || v4.is_private()
                || v4.is_link_local()
                || v4.is_unspecified()
                || v4.is_broadcast()
                || v4.is_multicast()
                || o[0] == 100 && (64..=127).contains(&o[1]))
        }
        IpAddr::V6(v6) => {
            !(v6.is_loopback()
                || v6.is_unspecified()
                || v6.is_multicast()
                || (v6.segments()[0] & 0xfe00) == 0xfc00
                || (v6.segments()[0] & 0xffc0) == 0xfe80)
        }
    }
}

fn decode_html_entities(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut rest = raw;
    while let Some(pos) = rest.find('&') {
        out.push_str(&rest[..pos]);
        let after = &rest[pos + 1..];
        if let Some(semi) = after.find(';') {
            let ent = &after[..semi];
            let replaced = match ent {
                "amp" => Some("&".to_string()),
                "lt" => Some("<".to_string()),
                "gt" => Some(">".to_string()),
                "quot" => Some("\"".to_string()),
                "apos" | "#39" | "#x27" | "#X27" => Some("'".to_string()),
                "nbsp" => Some(" ".to_string()),
                _ => ent
                    .strip_prefix("#x")
                    .or_else(|| ent.strip_prefix("#X"))
                    .and_then(|hex| u32::from_str_radix(hex, 16).ok())
                    .and_then(char::from_u32)
                    .map(|c| c.to_string())
                    .or_else(|| {
                        ent.strip_prefix('#')
                            .and_then(|dec| dec.parse::<u32>().ok())
                            .and_then(char::from_u32)
                            .map(|c| c.to_string())
                    }),
            };
            if let Some(ch) = replaced {
                out.push_str(&ch);
                rest = &after[semi + 1..];
                continue;
            }
        }
        out.push('&');
        rest = after;
    }
    out.push_str(rest);
    out
}

fn strip_html_tags(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    let mut in_tag = false;
    for ch in raw.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    decode_html_entities(&out)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn extract_attr<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let lower = tag.to_ascii_lowercase();
    let needle = format!("{name}=");
    let start = lower.find(&needle)? + needle.len();
    let tail = &tag[start..];
    let quote = tail.chars().next()?;
    if quote == '"' || quote == '\'' {
        let end = tail[1..].find(quote)?;
        Some(&tail[1..1 + end])
    } else {
        let end = tail
            .find(|c: char| c.is_whitespace() || c == '>')
            .unwrap_or(tail.len());
        Some(&tail[..end])
    }
}

fn unwrap_ddg_href(raw_href: &str) -> String {
    let decoded = decode_html_entities(raw_href.trim());
    let normalized = if decoded.starts_with("//") {
        format!("https:{decoded}")
    } else {
        decoded
    };
    if let Ok(parsed) = reqwest::Url::parse(&normalized) {
        for (k, v) in parsed.query_pairs() {
            if k == "uddg" && !v.is_empty() {
                return v.into_owned();
            }
        }
    }
    normalized
}

/// Parses real DuckDuckGo HTML search result markup into public web sources.
pub fn parse_duckduckgo_html(html: &str) -> Vec<WebSearchResult> {
    let mut results: Vec<WebSearchResult> = Vec::new();
    let mut rest = html;

    while let Some(pos) = rest.find("result__a") {
        let open_start = rest[..pos].rfind('<').unwrap_or(pos);
        let Some(open_end_rel) = rest[open_start..].find('>') else {
            break;
        };
        let open_tag = &rest[open_start..open_start + open_end_rel + 1];
        let after_open = &rest[open_start + open_end_rel + 1..];
        let Some(close_a_rel) = after_open.find("</a>") else {
            break;
        };
        let title = strip_html_tags(&after_open[..close_a_rel]);
        let after_a = &after_open[close_a_rel + 4..];

        let url = extract_attr(open_tag, "href")
            .map(unwrap_ddg_href)
            .unwrap_or_default();

        // Find optional snippet belonging to this result (before next result__a)
        let next_a = after_a.find("result__a").unwrap_or(after_a.len());
        let window = &after_a[..next_a];
        let snippet = if let Some(sn_pos) = window.find("result__snippet") {
            let sn_open_rel = window[sn_pos..].find('>').map(|i| sn_pos + i + 1);
            if let Some(body_start) = sn_open_rel {
                let tail = &window[body_start..];
                let end = tail
                    .find("</a>")
                    .or_else(|| tail.find("</div>"))
                    .unwrap_or(tail.len());
                strip_html_tags(&tail[..end])
            } else {
                String::new()
            }
        } else {
            String::new()
        };

        if !url.is_empty() && is_public_web_url(&url) && !results.iter().any(|r| r.url == url) {
            results.push(WebSearchResult {
                title: if title.is_empty() { url.clone() } else { title },
                url,
                snippet,
            });
        }
        rest = &after_a[next_a..];
    }

    results
}

/// Returns `true` for trivial greetings, acks, continuations, or bare follow-ups that should
/// skip web search even when the Web toggle is on.
pub fn should_skip_web_search(query: &str) -> bool {
    let norm = query
        .trim()
        .to_lowercase()
        .trim_matches(|c: char| !c.is_alphanumeric() && !c.is_whitespace())
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    matches!(
        norm.as_str(),
        "" | "sa"
            | "s a"
            | "slm"
            | "selam"
            | "merhaba"
            | "mrb"
            | "sa naber"
            | "nbr"
            | "naber"
            | "nasılsın"
            | "nasilsin"
            | "hi"
            | "hello"
            | "hey"
            | "ok"
            | "okey"
            | "tamam"
            | "peki"
            | "sonra"
            | "evet"
            | "hayır"
            | "hayir"
            | "olur"
            | "yok"
            | "yes"
            | "no"
            | "teşekkürler"
            | "tesekkurler"
            | "sağol"
            | "sagol"
            | "thanks"
            | "thank you"
            | "devam"
            | "devam et"
            | "tamam devam"
            | "devamını yaz"
            | "devamini yaz"
            | "devamını getir"
            | "devamini getir"
            | "kaldığın yerden devam et"
            | "kaldigin yerden devam et"
            | "continue"
            | "go on"
            | "keep going"
            | "daha detay"
            | "daha detaylı"
            | "daha detayli"
            | "daha fazla"
            | "özetle"
            | "ozetle"
            | "kısalt"
            | "kisalt"
            | "uzat"
            | "tekrar yaz"
            | "yeniden yaz"
            | "örnek ver"
            | "ornek ver"
            | "düzelt"
            | "duzelt"
            | "anlamadım"
            | "anlamadim"
            | "bunu anlat"
            | "bunu açıkla"
            | "bunu acikla"
            | "açıkla"
            | "acikla"
            | "niye"
            | "neden"
            | "nasıl"
            | "nasil"
    )
}

/// Parses Wikipedia OpenSearch / MediaWiki `action=query&list=search` JSON into verified results.
pub fn parse_wikipedia_search_json(lang: &str, json: &serde_json::Value) -> Vec<WebSearchResult> {
    let mut out = Vec::new();
    let Some(items) = json
        .get("query")
        .and_then(|q| q.get("search"))
        .and_then(|s| s.as_array())
    else {
        return out;
    };
    for item in items {
        let Some(title) = item.get("title").and_then(|v| v.as_str()) else {
            continue;
        };
        let snippet_raw = item
            .get("snippet")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let snippet = strip_html_tags(snippet_raw);
        let slug = title.replace(' ', "_");
        let url = format!("https://{lang}.wikipedia.org/wiki/{slug}");
        if is_public_web_url(&url) {
            out.push(WebSearchResult {
                title: title.to_string(),
                url,
                snippet,
            });
        }
    }
    out
}

async fn search_wikipedia(
    client: &reqwest::Client,
    lang: &str,
    query: &str,
    limit: usize,
) -> Vec<WebSearchResult> {
    let endpoint = format!("https://{lang}.wikipedia.org/w/api.php");
    let Ok(resp) = client
        .get(&endpoint)
        .query(&[
            ("action", "query"),
            ("list", "search"),
            ("srsearch", query),
            ("srlimit", &limit.to_string()),
            ("format", "json"),
        ])
        .timeout(std::time::Duration::from_secs(10))
        .header("User-Agent", "Kayriva/2.0 (https://github.com/sayrias/Kayriva)")
        .send()
        .await
    else {
        return Vec::new();
    };
    if !resp.status().is_success() {
        return Vec::new();
    }
    let Ok(val) = resp.json::<serde_json::Value>().await else {
        return Vec::new();
    };
    parse_wikipedia_search_json(lang, &val)
}

/// Sanitizes a search query produced by an LLM planner; falls back to `fallback` if empty or noisy.
pub fn sanitize_planned_query(raw: &str, fallback: &str) -> String {
    let first_line = raw
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .unwrap_or("");
    let cleaned = first_line
        .trim_matches(['"', '\'', '`', ' ', '.', ':', ';'])
        .replace("query:", "")
        .replace("Query:", "")
        .replace("Sorgu:", "")
        .trim()
        .trim_matches(['"', '\'', '`'])
        .trim()
        .to_string();
    let word_count = cleaned.split_whitespace().count();
    if cleaned.is_empty()
        || word_count > 10
        || cleaned.len() > 120
        || cleaned.to_lowercase().contains("sorry")
        || cleaned.to_lowercase().contains("üzgünüm")
    {
        return fallback.to_string();
    }
    cleaned
}

/// Strips conversational Turkish/English filler words so search engines receive focused keywords.
pub fn refine_search_query(raw: &str) -> String {
    const FILLER: &[&str] = &[
        "bana", "lütfen", "lutfen", "bul", "bulur", "musun", "misin", "mısın", "ver",
        "ara", "araştır", "arastir", "anlat", "nedir", "hakkında", "hakkinda", "için",
        "icin", "ama", "veya", "ile", "bir", "bi", "şu", "su", "bu", "şey", "sey",
        "olarak", "gibi", "daha", "çok", "cok", "nasıl", "nasil", "neden", "niye",
        "internette", "internetten", "internet", "webde", "webten", "web", "online",
        "googleda", "google'da", "vikipedide", "wikipediada", "bak", "bakar", "söyle",
        "please", "find", "me", "give", "show", "tell", "about", "what", "is", "are",
        "the", "for", "and", "can", "you", "want", "need", "search",
    ];
    let cleaned: Vec<String> = raw
        .split_whitespace()
        .map(|w| {
            w.trim_matches(|c: char| !c.is_alphanumeric() && c != '-' && c != '+')
                .to_string()
        })
        .filter(|w| !w.is_empty())
        .filter(|w| !FILLER.contains(&w.to_lowercase().as_str()))
        .take(8)
        .collect();
    if cleaned.is_empty() {
        raw.trim().to_string()
    } else {
        cleaned.join(" ")
    }
}

/// Resolves a short numbered reply (e.g. `"4"`, `"4."`, `"4)"`, `"4. seçenek"`) against the
/// previous assistant message's numbered list so web search uses the actual chosen topic.
pub fn resolve_contextual_search_query(user_query: &str, prev_assistant: Option<&str>) -> String {
    let trimmed = user_query.trim();
    if let Some(prev) = prev_assistant {
        let lower = trimmed.to_lowercase();
        let cleaned = lower
            .trim_start_matches("seçenek")
            .trim_start_matches("secenek")
            .trim_end_matches("seçenek")
            .trim_end_matches("secenek")
            .trim_end_matches("numara")
            .trim_end_matches("madde")
            .trim_end_matches(['.', ')', ':', ' '])
            .trim();
        if let Ok(num) = cleaned.parse::<usize>() {
            if (1..=20).contains(&num) {
                let prefix_dot = format!("{num}.");
                let prefix_paren = format!("{num})");
                for line in prev.lines() {
                    let l = line.trim();
                    let rest = l
                        .strip_prefix(&prefix_dot)
                        .or_else(|| l.strip_prefix(&prefix_paren));
                    if let Some(body) = rest {
                        let plain = body
                            .replace("**", "")
                            .replace('`', "")
                            .replace('*', "")
                            .trim()
                            .to_string();
                        if !plain.is_empty() {
                            let title = plain
                                .split(':')
                                .next()
                                .unwrap_or(&plain)
                                .split(" — ")
                                .next()
                                .unwrap_or(&plain)
                                .split(" - ")
                                .next()
                                .unwrap_or(&plain)
                                .trim();
                            let words: Vec<&str> = title.split_whitespace().take(10).collect();
                            if !words.is_empty() {
                                return words.join(" ");
                            }
                        }
                    }
                }
            }
        }
    }
    trimmed.to_string()
}

/// Computes a simple deterministic relevance score for a search result against `query`.
pub fn score_search_result(query: &str, r: &WebSearchResult) -> i32 {
    let q_low = query.trim().to_lowercase().replace('\u{307}', "");
    let title_low = r.title.to_lowercase().replace('\u{307}', "");
    let snip_low = r.snippet.to_lowercase().replace('\u{307}', "");
    let keywords: Vec<&str> = q_low
        .split_whitespace()
        .filter(|w| w.chars().count() >= 2)
        .collect();
    if keywords.is_empty() {
        return 0;
    }
    let mut score = 0i32;
    if !q_low.is_empty() && title_low.contains(&q_low) {
        score += 10;
    }
    if !q_low.is_empty() && snip_low.contains(&q_low) {
        score += 4;
    }
    for kw in &keywords {
        if title_low.contains(kw) {
            score += 5;
        }
        if snip_low.contains(kw) {
            score += 2;
        }
    }
    score
}

/// Ranks search results by relevance and drops unrelated zero-score hits when relevant hits exist.
pub fn rank_and_filter_results(query: &str, results: Vec<WebSearchResult>) -> Vec<WebSearchResult> {
    let mut scored: Vec<(i32, usize, WebSearchResult)> = results
        .into_iter()
        .enumerate()
        .map(|(i, r)| (score_search_result(query, &r), i, r))
        .collect();
    scored.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    let has_strong = scored.iter().any(|(s, _, _)| *s >= 5);
    let has_any = scored.iter().any(|(s, _, _)| *s > 0);
    scored
        .into_iter()
        .filter(|(s, _, _)| {
            if has_strong {
                *s >= 4
            } else if has_any {
                *s > 0
            } else {
                true
            }
        })
        .map(|(_, _, r)| r)
        .collect()
}

/// Chooses how many top-ranked pages to actually fetch instead of blindly reading `max_cap`.
pub fn adaptive_page_fetch_count(
    query: &str,
    ranked_results: &[WebSearchResult],
    max_cap: usize,
) -> usize {
    if ranked_results.is_empty() || max_cap == 0 {
        return 0;
    }
    let word_count = query.split_whitespace().count();
    let soft_cap = if word_count <= 2 {
        3
    } else if word_count <= 5 {
        5
    } else {
        max_cap
    };
    let hard_cap = max_cap.min(soft_cap).min(ranked_results.len());
    let top_score = score_search_result(query, &ranked_results[0]);
    if top_score <= 0 {
        return ranked_results.len().min(2).min(max_cap);
    }
    let threshold = (top_score / 2).max(2);
    let relevant = ranked_results
        .iter()
        .take(hard_cap)
        .take_while(|r| score_search_result(query, r) >= threshold)
        .count();
    relevant.max(1)
}

/// In-app sliding-window rate limiter for web page fetches (max 10 pages per 30 seconds).
pub fn allow_page_fetch(timestamps: &mut Vec<std::time::Instant>, now: std::time::Instant) -> bool {
    let window = std::time::Duration::from_secs(30);
    timestamps.retain(|t| now.saturating_duration_since(*t) < window);
    if timestamps.len() >= 10 {
        return false;
    }
    timestamps.push(now);
    true
}

/// Resolves how many pages to fetch for a web search query (`0` = smart auto, capped at 10).
pub fn resolve_page_fetch_limit(setting: u32, hit_count: usize) -> usize {
    if setting == 0 {
        hit_count.min(10)
    } else {
        (setting as usize).clamp(1, 10).min(hit_count)
    }
}

/// Returns `true` when the selected web search provider requires an API key env var.
pub fn search_provider_needs_key(provider: &str) -> bool {
    matches!(provider.trim().to_ascii_lowercase().as_str(), "brave" | "tavily")
}

/// Parses Brave Search Web API JSON into verified public web results.
pub fn parse_brave_search_json(json: &serde_json::Value) -> Vec<WebSearchResult> {
    let mut out = Vec::new();
    let Some(items) = json
        .get("web")
        .and_then(|w| w.get("results"))
        .and_then(|r| r.as_array())
    else {
        return out;
    };
    for item in items {
        let u = item
            .get("url")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        if !is_public_web_url(&u) {
            continue;
        }
        let title = item
            .get("title")
            .and_then(|v| v.as_str())
            .unwrap_or(&u)
            .trim()
            .to_string();
        let snippet = item
            .get("description")
            .and_then(|v| v.as_str())
            .map(strip_html_tags)
            .unwrap_or_default();
        out.push(WebSearchResult {
            title,
            url: u,
            snippet,
        });
    }
    out
}

/// Parses Tavily Search API JSON into verified public web results.
pub fn parse_tavily_search_json(json: &serde_json::Value) -> Vec<WebSearchResult> {
    let mut out = Vec::new();
    let Some(items) = json.get("results").and_then(|r| r.as_array()) else {
        return out;
    };
    for item in items {
        let u = item
            .get("url")
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .trim()
            .to_string();
        if !is_public_web_url(&u) {
            continue;
        }
        let title = item
            .get("title")
            .and_then(|v| v.as_str())
            .unwrap_or(&u)
            .trim()
            .to_string();
        let snippet = item
            .get("content")
            .and_then(|v| v.as_str())
            .map(strip_html_tags)
            .unwrap_or_default();
        out.push(WebSearchResult {
            title,
            url: u,
            snippet,
        });
    }
    out
}

async fn search_duckduckgo(
    client: &reqwest::Client,
    clean: &str,
    limit: usize,
) -> Vec<WebSearchResult> {
    let endpoints = [
        ("https://html.duckduckgo.com/html/", "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36"),
        ("https://lite.duckduckgo.com/lite/", "Mozilla/5.0 (compatible; Kayriva/2.0; +https://github.com/sayrias/Kayriva)"),
    ];
    for (endpoint, ua) in endpoints {
        let Ok(resp) = client
            .get(endpoint)
            .query(&[("q", clean)])
            .timeout(std::time::Duration::from_secs(10))
            .header("User-Agent", ua)
            .header("Accept-Language", "tr-TR,tr;q=0.9,en-US;q=0.8,en;q=0.7")
            .send()
            .await
        else {
            continue;
        };
        if !resp.status().is_success() {
            continue;
        }
        let Ok(html) = resp.text().await else {
            continue;
        };
        let mut results = parse_duckduckgo_html(&html);
        if !results.is_empty() {
            results.truncate(limit);
            return results;
        }
    }
    Vec::new()
}

/// Runs a real HTTP web search using the selected provider (`auto`, `duckduckgo`, `wikipedia`,
/// `searxng`, `brave`, `tavily`). API keys are read strictly from environment variables.
pub async fn search_web_with_provider(
    client: &reqwest::Client,
    query: &str,
    count: usize,
    offline: bool,
    provider: &str,
    searx_url: Option<&str>,
    api_key_env: Option<&str>,
) -> Result<Vec<WebSearchResult>, String> {
    if offline {
        return Err("Çevrimdışı modda web araması kapalı.".to_string());
    }
    let clean = query.trim();
    if clean.is_empty() {
        return Err("Arama sorgusu boş.".to_string());
    }
    let limit = count.clamp(1, 10);
    let prov = provider.trim().to_ascii_lowercase();

    match prov.as_str() {
        "searxng" => {
            let base = searx_url
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .ok_or_else(|| "SearXNG URL ayarlanmamış (Ayarlar → Temel).".to_string())?;
            return search_web_real(client, clean, limit, offline, Some(base)).await;
        }
        "brave" => {
            let env_name = api_key_env
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or("BRAVE_API_KEY");
            let key = std::env::var(env_name)
                .ok()
                .map(|v| v.trim().to_string())
                .filter(|v| !v.is_empty())
                .ok_or_else(|| {
                    format!("Brave Search için ortam değişkeni bulunamadı: {env_name}")
                })?;
            let resp = client
                .get("https://api.search.brave.com/res/v1/web/search")
                .query(&[("q", clean), ("count", &limit.to_string())])
                .timeout(std::time::Duration::from_secs(12))
                .header("Accept", "application/json")
                .header("X-Subscription-Token", key)
                .send()
                .await
                .map_err(|e| format!("Brave Search bağlantı hatası: {e}"))?;
            if !resp.status().is_success() {
                return Err(format!("Brave Search HTTP {} hatası.", resp.status()));
            }
            let body: serde_json::Value = resp
                .json()
                .await
                .map_err(|e| format!("Brave Search JSON hatası: {e}"))?;
            let mut results = parse_brave_search_json(&body);
            if results.is_empty() {
                return Err("Brave Search bu sorgu için sonuç döndürmedi.".to_string());
            }
            results.truncate(limit);
            return Ok(results);
        }
        "tavily" => {
            let env_name = api_key_env
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .unwrap_or("TAVILY_API_KEY");
            let key = std::env::var(env_name)
                .ok()
                .map(|v| v.trim().to_string())
                .filter(|v| !v.is_empty())
                .ok_or_else(|| format!("Tavily için ortam değişkeni bulunamadı: {env_name}"))?;
            let resp = client
                .post("https://api.tavily.com/search")
                .timeout(std::time::Duration::from_secs(12))
                .json(&serde_json::json!({
                    "api_key": key,
                    "query": clean,
                    "max_results": limit,
                }))
                .send()
                .await
                .map_err(|e| format!("Tavily bağlantı hatası: {e}"))?;
            if !resp.status().is_success() {
                return Err(format!("Tavily HTTP {} hatası.", resp.status()));
            }
            let body: serde_json::Value = resp
                .json()
                .await
                .map_err(|e| format!("Tavily JSON hatası: {e}"))?;
            let mut results = parse_tavily_search_json(&body);
            if results.is_empty() {
                return Err("Tavily bu sorgu için sonuç döndürmedi.".to_string());
            }
            results.truncate(limit);
            return Ok(results);
        }
        "wikipedia" => {
            let mut wiki = search_wikipedia(client, "tr", clean, limit).await;
            let tr_strong = wiki.iter().filter(|r| score_search_result(clean, r) >= 5).count();
            if tr_strong < 2 {
                let en = search_wikipedia(client, "en", clean, limit).await;
                for item in en {
                    if !wiki.iter().any(|r| r.url == item.url) {
                        wiki.push(item);
                    }
                }
            }
            let mut ranked = rank_and_filter_results(clean, wiki);
            if ranked.is_empty() {
                return Err("Wikipedia bu sorgu için sonuç döndürmedi.".to_string());
            }
            ranked.truncate(limit);
            return Ok(ranked);
        }
        "duckduckgo" => {
            let ddg = search_duckduckgo(client, clean, limit).await;
            if ddg.is_empty() {
                return Err(
                    "DuckDuckGo sonuç döndürmedi (bot doğrulaması veya boş yanıt).".to_string(),
                );
            }
            let mut ranked = rank_and_filter_results(clean, ddg);
            ranked.truncate(limit);
            return Ok(ranked);
        }
        _ => {
            if let Some(base) = searx_url.map(str::trim).filter(|s| !s.is_empty()) {
                return search_web_real(client, clean, limit, offline, Some(base)).await;
            }
            let ddg = search_duckduckgo(client, clean, limit).await;
            if !ddg.is_empty() {
                let mut ranked = rank_and_filter_results(clean, ddg);
                ranked.truncate(limit);
                return Ok(ranked);
            }
            let mut wiki = search_wikipedia(client, "tr", clean, limit).await;
            let tr_strong = wiki.iter().filter(|r| score_search_result(clean, r) >= 5).count();
            if tr_strong < 2 {
                let en = search_wikipedia(client, "en", clean, limit).await;
                for item in en {
                    if !wiki.iter().any(|r| r.url == item.url) {
                        wiki.push(item);
                    }
                }
            }
            let mut ranked = rank_and_filter_results(clean, wiki);
            if !ranked.is_empty() {
                ranked.truncate(limit);
                return Ok(ranked);
            }
            Err(
                "Arama sonucu alınamadı (DuckDuckGo ve Wikipedia boş döndü; Ayarlar → Temel'den başka motor veya API seçebilirsin)."
                    .to_string(),
            )
        }
    }
}

/// Runs a real HTTP web search (SearXNG if configured, else DuckDuckGo HTML with Wikipedia API fallback).
/// Never fabricates results; returns explicit `Err` when offline or when no provider returns real hits.
pub async fn search_web_real(
    client: &reqwest::Client,
    query: &str,
    count: usize,
    offline: bool,
    searx_url: Option<&str>,
) -> Result<Vec<WebSearchResult>, String> {
    if offline {
        return Err("Çevrimdışı modda web araması kapalı.".to_string());
    }
    let clean = query.trim();
    if clean.is_empty() {
        return Err("Arama sorgusu boş.".to_string());
    }
    let limit = count.clamp(1, 10);

    if let Some(base) = searx_url.map(str::trim).filter(|s| !s.is_empty()) {
        let url = format!("{}/search", base.trim_end_matches('/'));
        let resp = client
            .get(&url)
            .query(&[("q", clean), ("format", "json")])
            .timeout(std::time::Duration::from_secs(12))
            .header("User-Agent", "Kayriva/2.0 (desktop research)")
            .send()
            .await
            .map_err(|e| format!("SearXNG bağlantı hatası: {e}"))?;
        if !resp.status().is_success() {
            return Err(format!("SearXNG HTTP {} hatası.", resp.status()));
        }
        let body: serde_json::Value = resp
            .json()
            .await
            .map_err(|e| format!("SearXNG JSON hatası: {e}"))?;
        let mut results = Vec::new();
        if let Some(items) = body.get("results").and_then(|v| v.as_array()) {
            for item in items {
                let u = item
                    .get("url")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .trim()
                    .to_string();
                if !is_public_web_url(&u) {
                    continue;
                }
                let t = item
                    .get("title")
                    .and_then(|v| v.as_str())
                    .unwrap_or(&u)
                    .trim()
                    .to_string();
                let s = item
                    .get("content")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .trim()
                    .to_string();
                results.push(WebSearchResult {
                    title: t,
                    url: u,
                    snippet: s,
                });
                if results.len() >= limit {
                    break;
                }
            }
        }
        if results.is_empty() {
            return Err("SearXNG bu sorgu için sonuç döndürmedi.".to_string());
        }
        return Ok(results);
    }

    let ddg_res = client
        .get("https://html.duckduckgo.com/html/")
        .query(&[("q", clean)])
        .timeout(std::time::Duration::from_secs(10))
        .header(
            "User-Agent",
            "Mozilla/5.0 (compatible; Kayriva/2.0; +https://github.com/sayrias/Kayriva)",
        )
        .send()
        .await;
    if let Ok(resp) = ddg_res {
        if resp.status().is_success() {
            if let Ok(html) = resp.text().await {
                let mut results = parse_duckduckgo_html(&html);
                if !results.is_empty() {
                    results.truncate(limit);
                    return Ok(results);
                }
            }
        }
    }

    // Fallback to official open Wikipedia search JSON API when DuckDuckGo challenges or returns empty.
    let mut wiki = search_wikipedia(client, "tr", clean, limit).await;
    if wiki.is_empty() {
        wiki = search_wikipedia(client, "en", clean, limit).await;
    }
    if !wiki.is_empty() {
        wiki.truncate(limit);
        return Ok(wiki);
    }

    Err(
        "Arama sonucu alınamadı (DuckDuckGo ve Wikipedia boş döndü; istersen Ayarlar → Temel'den SearXNG URL ekleyebilirsin)."
            .to_string(),
    )
}

/// Formats verified search results for injection into the outgoing system prompt.
pub fn format_web_context(query: &str, results: &[WebSearchResult]) -> String {
    let mut out = format!(
        "Aşağıdaki kaynaklar \"{query}\" sorgusu için gerçekten web aramasından alındı. Yalnızca bu kaynaklara ve URL'lere atıf yap; uydurma bağlantı ekleme:\n"
    );
    for (idx, r) in results.iter().enumerate() {
        out.push_str(&format!(
            "\n[{}] {}\nURL: {}\nÖzet: {}\n",
            idx + 1,
            r.title,
            r.url,
            if r.snippet.is_empty() { "(özet yok)" } else { &r.snippet }
        ));
    }
    out
}

/// Strips non-content blocks (`script`, `style`, `nav`, `footer`, `noscript`, `svg`, `header`)
/// and extracts clean readable plain text up to `max_chars`.
pub fn extract_readable_html_text(html: &str, max_chars: usize) -> String {
    let lower = html.to_ascii_lowercase();
    let skip_tags = ["script", "style", "nav", "footer", "noscript", "svg", "header"];
    let mut cleaned = String::with_capacity(html.len());
    let mut idx = 0usize;
    let bytes = html.as_bytes();
    let low_bytes = lower.as_bytes();

    while idx < bytes.len() {
        if bytes[idx] == b'<' {
            let mut matched_skip = false;
            for tag in skip_tags {
                let open = format!("<{tag}");
                if low_bytes[idx..].starts_with(open.as_bytes()) {
                    let after = idx + open.len();
                    let boundary = after >= low_bytes.len()
                        || matches!(low_bytes[after], b'>' | b' ' | b'\n' | b'\r' | b'\t' | b'/');
                    if boundary {
                        let close = format!("</{tag}>");
                        if let Some(rel_end) = lower[after..].find(&close) {
                            idx = after + rel_end + close.len();
                        } else {
                            idx = bytes.len();
                        }
                        cleaned.push(' ');
                        matched_skip = true;
                        break;
                    }
                }
            }
            if matched_skip {
                continue;
            }
            if let Some(rel_gt) = html[idx..].find('>') {
                cleaned.push('\n');
                idx += rel_gt + 1;
                continue;
            }
        }
        let ch = html[idx..].chars().next().unwrap();
        cleaned.push(ch);
        idx += ch.len_utf8();
    }

    let decoded = decode_html_entities(&cleaned);
    let mut lines = Vec::new();
    let mut total = 0usize;
    for line in decoded.lines() {
        let norm = line.split_whitespace().collect::<Vec<_>>().join(" ");
        if norm.is_empty() {
            continue;
        }
        let low = norm.to_lowercase().replace('\u{307}', "");
        if matches!(
            low.as_str(),
            "içeriğe atla"
                | "icerige atla"
                | "vikipedi, özgür ansiklopedi"
                | "jump to content"
                | "from wikipedia, the free encyclopedia"
        ) || norm.contains("\"wt\":")
            || norm.contains("{\"parts\":")
            || norm.contains("data-mw")
            || (norm.contains("[[") && norm.contains("]]"))
        {
            continue;
        }
        let len = norm.chars().count();
        if total + len > max_chars {
            let remain = max_chars.saturating_sub(total);
            if remain > 0 {
                lines.push(norm.chars().take(remain).collect::<String>());
            }
            break;
        }
        total += len + 1;
        lines.push(norm);
    }
    lines.join("\n")
}

/// Fetches a public HTML, plain-text, or PDF URL with per-hop SSRF validation and bounded size.
pub async fn fetch_page_text(
    client: &reqwest::Client,
    url: &str,
    max_chars: usize,
) -> Result<String, String> {
    use futures_util::StreamExt;
    let mut current = url.trim().to_string();
    let no_redir = reqwest::Client::builder()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .unwrap_or_else(|_| client.clone());

    for _ in 0..4 {
        if !is_public_web_url(&current) {
            return Err("Kaynak okuma yalnızca genel web adresleri içindir.".to_string());
        }
        let resp = no_redir
            .get(&current)
            .header("User-Agent", "Kayriva/2.0 (desktop research)")
            .send()
            .await
            .map_err(|e| format!("Sayfa bağlantı hatası: {e}"))?;
        if resp.status().is_redirection() {
            let Some(loc) = resp.headers().get(reqwest::header::LOCATION).and_then(|v| v.to_str().ok()) else {
                return Err("Geçersiz yönlendirme yanıtı.".to_string());
            };
            let base = reqwest::Url::parse(&current).map_err(|_| "Geçersiz URL.".to_string())?;
            let next = base.join(loc).map_err(|_| "Geçersiz yönlendirme URL'si.".to_string())?;
            current = next.to_string();
            continue;
        }
        if !resp.status().is_success() {
            return Err(format!("Sayfa HTTP {} döndürdü.", resp.status()));
        }
        let ctype = resp
            .headers()
            .get(reqwest::header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok())
            .unwrap_or("")
            .to_ascii_lowercase();
        let is_pdf = ctype.contains("application/pdf");
        let is_text = ctype.contains("text/html")
            || ctype.contains("text/plain")
            || ctype.contains("application/xhtml");
        if !is_pdf && !is_text {
            return Err("Desteklenmeyen sayfa içerik türü.".to_string());
        }
        let limit_bytes = if is_pdf { 8_000_000 } else { 750_000 };
        let mut buf = Vec::new();
        let mut stream = resp.bytes_stream();
        while let Some(chunk) = stream.next().await {
            let piece = chunk.map_err(|e| format!("Akış okuma hatası: {e}"))?;
            buf.extend_from_slice(&piece);
            if buf.len() >= limit_bytes {
                break;
            }
        }
        let text = if is_pdf {
            crate::study::extract_pdf_text_embedded(&buf)?
        } else {
            let raw = String::from_utf8_lossy(&buf);
            extract_readable_html_text(&raw, max_chars)
        };
        if text.trim().is_empty() {
            return Err("Sayfadan okunabilir metin çıkarılamadı.".to_string());
        }
        return Ok(text.chars().take(max_chars).collect());
    }
    Err("Çok fazla yönlendirme (maks 4).".to_string())
}
