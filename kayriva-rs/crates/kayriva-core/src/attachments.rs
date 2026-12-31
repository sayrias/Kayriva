//! Bounded local chat attachments: text/code/Markdown, PDF, and base64 image data URLs.

use crate::study::extract_source_text;
use serde::{Deserialize, Serialize};
use std::path::Path;

pub const MAX_ATTACHMENT_BYTES: u64 = 20 * 1024 * 1024;
pub const MAX_ATTACHMENT_TEXT_CHARS: usize = 48_000;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AttachmentKind {
    Text,
    Pdf,
    Image,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatAttachment {
    pub id: String,
    pub name: String,
    pub path: String,
    pub kind: AttachmentKind,
    pub size_bytes: u64,
    pub mime_type: String,
    pub extracted_text: Option<String>,
    pub data_url: Option<String>,
}

/// Zero-dependency RFC 4648 base64 encoder.
pub fn encode_base64(input: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(((input.len() + 2) / 3) * 4);
    for chunk in input.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[((n >> 18) & 0x3f) as usize] as char);
        out.push(TABLE[((n >> 12) & 0x3f) as usize] as char);
        if chunk.len() > 1 {
            out.push(TABLE[((n >> 6) & 0x3f) as usize] as char);
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(TABLE[(n & 0x3f) as usize] as char);
        } else {
            out.push('=');
        }
    }
    out
}

pub fn is_image_path(path: &Path) -> bool {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    matches!(ext.as_str(), "png" | "jpg" | "jpeg" | "webp" | "bmp" | "gif")
}

fn image_mime_for_ext(ext: &str) -> &'static str {
    match ext {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "bmp" => "image/bmp",
        "gif" => "image/gif",
        _ => "application/octet-stream",
    }
}

/// Loads a local PDF, text/code document, or image into a bounded [`ChatAttachment`].
pub fn load_chat_attachment(path: &Path) -> Result<ChatAttachment, String> {
    if !path.is_file() {
        return Err(format!("Dosya bulunamadı: {}", path.display()));
    }
    let meta = std::fs::metadata(path).map_err(|e| format!("Dosya bilgisi okunamadı: {e}"))?;
    if meta.len() > MAX_ATTACHMENT_BYTES {
        return Err("Ek dosya başına sınır 20 MiB.".to_string());
    }
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "attachment".to_string());
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let id = uuid::Uuid::new_v4().simple().to_string();

    if is_image_path(path) {
        let bytes = std::fs::read(path).map_err(|e| format!("Görsel okunamadı: {e}"))?;
        let mime = image_mime_for_ext(&ext);
        let data_url = format!("data:{mime};base64,{}", encode_base64(&bytes));
        return Ok(ChatAttachment {
            id,
            name,
            path: path.to_string_lossy().to_string(),
            kind: AttachmentKind::Image,
            size_bytes: meta.len(),
            mime_type: mime.to_string(),
            extracted_text: None,
            data_url: Some(data_url),
        });
    }

    if ext == "pdf" {
        let extracted = extract_source_text(path)?;
        let clipped: String = extracted.chars().take(MAX_ATTACHMENT_TEXT_CHARS).collect();
        return Ok(ChatAttachment {
            id,
            name,
            path: path.to_string_lossy().to_string(),
            kind: AttachmentKind::Pdf,
            size_bytes: meta.len(),
            mime_type: "application/pdf".to_string(),
            extracted_text: Some(clipped),
            data_url: None,
        });
    }

    if matches!(ext.as_str(), "docx" | "xlsx" | "pptx") {
        let extracted = extract_office_text(path)?;
        let clipped: String = extracted.chars().take(MAX_ATTACHMENT_TEXT_CHARS).collect();
        return Ok(ChatAttachment {
            id,
            name,
            path: path.to_string_lossy().to_string(),
            kind: AttachmentKind::Text,
            size_bytes: meta.len(),
            mime_type: "application/vnd.openxmlformats".to_string(),
            extracted_text: Some(clipped),
            data_url: None,
        });
    }

    let raw = std::fs::read_to_string(path)
        .map_err(|_| "Dosya UTF-8 metin, PDF, Office (.docx/.xlsx/.pptx) veya desteklenen bir görsel olmalı.".to_string())?;
    let mut clipped: String = raw.chars().take(MAX_ATTACHMENT_TEXT_CHARS).collect();
    if raw.chars().count() > MAX_ATTACHMENT_TEXT_CHARS {
        clipped.push_str("\n[Ek metin kısaltıldı.]");
    }
    Ok(ChatAttachment {
        id,
        name,
        path: path.to_string_lossy().to_string(),
        kind: AttachmentKind::Text,
        size_bytes: meta.len(),
        mime_type: "text/plain".to_string(),
        extracted_text: Some(clipped),
        data_url: None,
    })
}

fn decode_xml_entities(raw: &str) -> String {
    raw.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
}

/// Extracts readable text from Office XML (`word/document.xml`, `ppt/slides/slide*.xml`, `xl/*`).
/// Rejects `<!DOCTYPE` and `<!ENTITY` declarations to block XXE.
pub fn extract_office_xml_text(
    xml: &str,
    is_shared_strings: bool,
    shared: &[String],
) -> Result<String, String> {
    let probe = xml.replace('\0', "");
    if probe.contains("<!DOCTYPE") || probe.contains("<!ENTITY") {
        return Err("Belgede desteklenmeyen XML bildirimi (DOCTYPE/ENTITY) var.".to_string());
    }
    let mut out = Vec::new();
    let mut rest = xml;
    while let Some(pos) = rest.find('<') {
        let after_lt = &rest[pos + 1..];
        let Some(end_gt) = after_lt.find('>') else {
            break;
        };
        let tag_body = &after_lt[..end_gt];
        rest = &after_lt[end_gt + 1..];

        let tag_name = tag_body
            .split_whitespace()
            .next()
            .unwrap_or("")
            .trim_end_matches('/');
        let local = tag_name.rsplit(':').next().unwrap_or(tag_name);
        if !tag_body.ends_with('/') && matches!(local, "t" | "v") && !is_shared_strings {
            let close_pat = format!("</{tag_name}>");
            if let Some(close_pos) = rest.find(&close_pat) {
                let inner = decode_xml_entities(&rest[..close_pos]).trim().to_string();
                if !inner.is_empty() {
                    if local == "v" {
                        if let Ok(idx) = inner.parse::<usize>() {
                            if let Some(s) = shared.get(idx) {
                                out.push(s.clone());
                            } else {
                                out.push(inner);
                            }
                        } else {
                            out.push(inner);
                        }
                    } else {
                        out.push(inner);
                    }
                }
                rest = &rest[close_pos + close_pat.len()..];
            }
        } else if is_shared_strings && !tag_body.ends_with('/') && local == "t" {
            let close_pat = format!("</{tag_name}>");
            if let Some(close_pos) = rest.find(&close_pat) {
                out.push(decode_xml_entities(&rest[..close_pos]));
                rest = &rest[close_pos + close_pat.len()..];
            }
        }
    }
    Ok(if is_shared_strings {
        out.join("\u{0}")
    } else {
        out.join("\n")
    })
}

fn read_u16_le(bytes: &[u8], off: usize) -> Option<u16> {
    Some(u16::from_le_bytes(bytes.get(off..off + 2)?.try_into().ok()?))
}

fn read_u32_le(bytes: &[u8], off: usize) -> Option<u32> {
    Some(u32::from_le_bytes(bytes.get(off..off + 4)?.try_into().ok()?))
}

/// Minimal pure-Rust ZIP entry reader (Stored=0 and Deflate=8 via existing `flate2`).
fn extract_zip_entries(data: &[u8]) -> Result<Vec<(String, Vec<u8>)>, String> {
    use flate2::read::DeflateDecoder;
    use std::io::Read;

    let min_eocd = 22usize;
    if data.len() < min_eocd {
        return Err("Geçersiz Office/ZIP dosyası.".to_string());
    }
    let search_start = data.len().saturating_sub(65_535 + min_eocd);
    let eocd_off = (search_start..=data.len() - min_eocd)
        .rev()
        .find(|&i| read_u32_le(data, i) == Some(0x0605_4b50))
        .ok_or_else(|| "ZIP son dizin kaydı bulunamadı.".to_string())?;
    let entry_count = read_u16_le(data, eocd_off + 10).unwrap_or(0) as usize;
    if entry_count > 5_000 {
        return Err("Office belgesi çok fazla iç dosya içeriyor (maks 5000).".to_string());
    }
    let cd_off = read_u32_le(data, eocd_off + 16).unwrap_or(0) as usize;
    let mut pos = cd_off;
    let mut total_uncompressed: u64 = 0;
    let mut out = Vec::new();

    for _ in 0..entry_count {
        if read_u32_le(data, pos) != Some(0x0201_4b50) {
            break;
        }
        let method = read_u16_le(data, pos + 10).unwrap_or(0);
        let comp_size = read_u32_le(data, pos + 20).unwrap_or(0) as usize;
        let uncomp_size = read_u32_le(data, pos + 24).unwrap_or(0) as u64;
        let name_len = read_u16_le(data, pos + 28).unwrap_or(0) as usize;
        let extra_len = read_u16_le(data, pos + 30).unwrap_or(0) as usize;
        let comment_len = read_u16_le(data, pos + 32).unwrap_or(0) as usize;
        let local_off = read_u32_le(data, pos + 42).unwrap_or(0) as usize;
        let name = String::from_utf8_lossy(
            data.get(pos + 46..pos + 46 + name_len).unwrap_or(&[]),
        )
        .to_string();
        pos += 46 + name_len + extra_len + comment_len;

        let interesting = name == "word/document.xml"
            || name == "xl/sharedStrings.xml"
            || (name.starts_with("xl/worksheets/sheet") && name.ends_with(".xml"))
            || (name.starts_with("ppt/slides/slide") && name.ends_with(".xml"));
        if !interesting {
            continue;
        }
        total_uncompressed = total_uncompressed.saturating_add(uncomp_size);
        if uncomp_size > 8_000_000 || total_uncompressed > 64_000_000 {
            return Err("Office belgesi açılmış boyut sınırını aşıyor (64 MB).".to_string());
        }
        if read_u32_le(data, local_off) != Some(0x0403_4b50) {
            continue;
        }
        let l_name_len = read_u16_le(data, local_off + 26).unwrap_or(0) as usize;
        let l_extra_len = read_u16_le(data, local_off + 28).unwrap_or(0) as usize;
        let data_start = local_off + 30 + l_name_len + l_extra_len;
        let Some(slice) = data.get(data_start..data_start + comp_size) else {
            continue;
        };
        let bytes = match method {
            0 => slice.to_vec(),
            8 => {
                let dec = DeflateDecoder::new(slice);
                let mut decoded = Vec::new();
                dec.take(8_000_001)
                    .read_to_end(&mut decoded)
                    .map_err(|e| format!("ZIP açma hatası: {e}"))?;
                decoded
            }
            _ => continue,
        };
        out.push((name, bytes));
    }
    Ok(out)
}

/// Extracts readable text from `.docx`, `.xlsx`, or `.pptx` files in pure Rust.
pub fn extract_office_text(path: &Path) -> Result<String, String> {
    let data = std::fs::read(path).map_err(|e| format!("Office dosyası okunamadı: {e}"))?;
    let mut entries = extract_zip_entries(&data)?;
    entries.sort_by(|a, b| a.0.cmp(&b.0));

    let mut shared = Vec::new();
    for (name, bytes) in &entries {
        if name == "xl/sharedStrings.xml" {
            let xml = String::from_utf8_lossy(bytes);
            let joined = extract_office_xml_text(&xml, true, &[])?;
            shared = joined.split('\u{0}').map(|s| s.to_string()).collect();
        }
    }

    let mut parts = Vec::new();
    for (name, bytes) in entries {
        if name == "xl/sharedStrings.xml" {
            continue;
        }
        let xml = String::from_utf8_lossy(&bytes);
        let text = extract_office_xml_text(&xml, false, &shared)?;
        if !text.trim().is_empty() {
            parts.push(text);
        }
    }
    let out = parts.join("\n\n");
    if out.trim().is_empty() {
        return Err("Office belgesinde okunabilir metin bulunamadı.".to_string());
    }
    Ok(out)
}
