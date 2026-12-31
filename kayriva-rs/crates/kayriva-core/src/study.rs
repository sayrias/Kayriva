use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuizQuestion {
    pub question: String,
    pub options: Vec<String>,
    pub correct_index: usize,
    #[serde(default)]
    pub explanation: String,
    #[serde(default)]
    pub hint: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuizDeck {
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub topic: String,
    #[serde(default)]
    pub difficulty: String,
    pub questions: Vec<QuizQuestion>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Flashcard {
    pub front: String,
    pub back: String,
    #[serde(default)]
    pub hint: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FlashcardDeck {
    #[serde(default)]
    pub title: String,
    pub cards: Vec<Flashcard>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChecklistItem {
    pub text: String,
    #[serde(default)]
    pub done: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChecklistDeck {
    #[serde(default)]
    pub title: String,
    pub items: Vec<ChecklistItem>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MindmapBranch {
    pub label: String,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub children: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MindmapDeck {
    #[serde(default)]
    pub title: String,
    pub root: String,
    pub branches: Vec<MindmapBranch>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NotebookSectionDraft {
    pub title: String,
    #[serde(default)]
    pub category: String,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub summary: String,
    pub content: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ExtractedWidgets {
    pub clean_markdown: String,
    pub quiz: Option<QuizDeck>,
    pub flashcards: Option<FlashcardDeck>,
    pub checklist: Option<ChecklistDeck>,
    pub mindmap: Option<MindmapDeck>,
    pub note_sections: Vec<NotebookSectionDraft>,
}

fn sanitize_note_section(mut sec: NotebookSectionDraft) -> Option<NotebookSectionDraft> {
    if sec.content.trim().is_empty() && sec.summary.trim().is_empty() {
        return None;
    }
    sec.title = if sec.title.trim().is_empty() {
        "Yeni Bölüm".to_string()
    } else {
        sec.title.trim().to_string()
    };
    sec.category = if sec.category.trim().is_empty() {
        "Araştırma".to_string()
    } else {
        sec.category.trim().to_string()
    };
    sec.summary = if sec.summary.trim().is_empty() {
        sec.content.trim().chars().take(120).collect()
    } else {
        sec.summary.trim().to_string()
    };
    sec.content = if sec.content.trim().is_empty() {
        sec.summary.clone()
    } else {
        sec.content.trim().to_string()
    };
    sec.tags = sec
        .tags
        .into_iter()
        .map(|t| {
            let trimmed = t.trim().to_lowercase();
            if trimmed.starts_with('#') {
                trimmed
            } else {
                format!("#{trimmed}")
            }
        })
        .filter(|t| t.len() > 1)
        .collect();
    Some(sec)
}

/// Derives a fallback structured notebook section when a substantive reply has no explicit fence.
pub fn auto_section_from_reply(prompt: &str, reply: &str) -> Option<NotebookSectionDraft> {
    let cleaned = reply.trim();
    if cleaned.chars().count() < 120 {
        return None;
    }
    let heading = cleaned
        .lines()
        .find_map(|line| {
            let t = line.trim();
            t.strip_prefix("### ")
                .or_else(|| t.strip_prefix("## "))
                .or_else(|| t.strip_prefix("# "))
                .map(|s| s.trim().to_string())
        })
        .filter(|s| !s.is_empty());
    let title = heading.unwrap_or_else(|| {
        let p: String = prompt
            .trim()
            .lines()
            .next()
            .unwrap_or("Araştırma Notu")
            .chars()
            .take(48)
            .collect();
        if p.is_empty() {
            "Araştırma Notu".to_string()
        } else {
            p
        }
    });
    let body_line = cleaned
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty() && !l.starts_with('#'))
        .unwrap_or(cleaned);
    let summary: String = body_line.chars().take(140).collect();
    let tags = extract_notebook_tags(cleaned);
    Some(NotebookSectionDraft {
        title,
        category: "Araştırma".to_string(),
        tags,
        summary,
        content: cleaned.chars().take(6_000).collect(),
    })
}

fn sanitize_quiz(mut deck: QuizDeck) -> Option<QuizDeck> {
    deck.questions.retain(|q| !q.question.trim().is_empty() && q.options.len() >= 2);
    if deck.questions.is_empty() {
        return None;
    }
    for q in &mut deck.questions {
        q.correct_index = q.correct_index.min(q.options.len() - 1);
    }
    if deck.title.trim().is_empty() {
        deck.title = "Etkileşimli Test".to_string();
    }
    Some(deck)
}

fn sanitize_flashcards(mut deck: FlashcardDeck) -> Option<FlashcardDeck> {
    deck.cards
        .retain(|c| !c.front.trim().is_empty() && !c.back.trim().is_empty());
    if deck.cards.is_empty() {
        return None;
    }
    if deck.title.trim().is_empty() {
        deck.title = "Bilgi Kartları".to_string();
    }
    Some(deck)
}

fn sanitize_checklist(mut deck: ChecklistDeck) -> Option<ChecklistDeck> {
    deck.items.retain(|it| !it.text.trim().is_empty());
    if deck.items.is_empty() {
        return None;
    }
    if deck.title.trim().is_empty() {
        deck.title = "Çalışma Listesi".to_string();
    }
    Some(deck)
}

fn sanitize_mindmap(mut deck: MindmapDeck) -> Option<MindmapDeck> {
    if deck.root.trim().is_empty() {
        return None;
    }
    deck.branches.retain(|b| !b.label.trim().is_empty());
    if deck.branches.is_empty() {
        return None;
    }
    if deck.title.trim().is_empty() {
        deck.title = "Kavram Haritası".to_string();
    }
    Some(deck)
}

/// Scans markdown for fenced `kayriva-quiz`, `kayriva-flashcards`, `kayriva-checklist`, and `kayriva-mindmap` JSON blocks.
/// Valid blocks are extracted and removed from `clean_markdown`. Unclosed or invalid fences stay intact.
pub fn extract_interactive_widgets(raw: &str) -> ExtractedWidgets {
    let lines: Vec<&str> = raw.lines().collect();
    let mut clean_lines: Vec<&str> = Vec::with_capacity(lines.len());
    let mut quiz = None;
    let mut flashcards = None;
    let mut checklist = None;
    let mut mindmap = None;
    let mut note_sections = Vec::new();

    let mut i = 0;
    while i < lines.len() {
        let trimmed = lines[i].trim();
        let tag = trimmed
            .strip_prefix("```")
            .map(|rest| rest.trim().to_ascii_lowercase());
        if let Some(kind) = tag.as_deref().filter(|k| {
            matches!(
                *k,
                "kayriva-quiz"
                    | "kayriva-flashcards"
                    | "kayriva-checklist"
                    | "kayriva-mindmap"
                    | "kayriva-note-section"
            )
        }) {
            let mut end_idx = None;
            for (j, line) in lines.iter().enumerate().skip(i + 1) {
                if line.trim().starts_with("```") {
                    end_idx = Some(j);
                    break;
                }
            }
            if let Some(close) = end_idx {
                let body = lines[i + 1..close].join("\n");
                let parsed_ok = match kind {
                    "kayriva-quiz" => serde_json::from_str::<QuizDeck>(&body)
                        .ok()
                        .and_then(sanitize_quiz)
                        .map(|d| quiz = Some(d))
                        .is_some(),
                    "kayriva-flashcards" => serde_json::from_str::<FlashcardDeck>(&body)
                        .ok()
                        .and_then(sanitize_flashcards)
                        .map(|d| flashcards = Some(d))
                        .is_some(),
                    "kayriva-checklist" => serde_json::from_str::<ChecklistDeck>(&body)
                        .ok()
                        .and_then(sanitize_checklist)
                        .map(|d| checklist = Some(d))
                        .is_some(),
                    "kayriva-mindmap" => serde_json::from_str::<MindmapDeck>(&body)
                        .ok()
                        .and_then(sanitize_mindmap)
                        .map(|d| mindmap = Some(d))
                        .is_some(),
                    "kayriva-note-section" => serde_json::from_str::<NotebookSectionDraft>(&body)
                        .ok()
                        .and_then(sanitize_note_section)
                        .map(|s| note_sections.push(s))
                        .is_some(),
                    _ => false,
                };
                if parsed_ok {
                    i = close + 1;
                    continue;
                }
            }
        }
        clean_lines.push(lines[i]);
        i += 1;
    }

    ExtractedWidgets {
        clean_markdown: clean_lines.join("\n").trim().to_string(),
        quiz,
        flashcards,
        checklist,
        mindmap,
        note_sections,
    }
}

pub fn build_quiz_prompt(
    topic: &str,
    count: usize,
    difficulty: &str,
    focus_note: Option<&str>,
) -> String {
    let clean_topic = if topic.trim().is_empty() {
        "Az önce konuştuğumuz konu"
    } else {
        topic.trim()
    };
    let safe_count = count.clamp(1, 20);
    let safe_diff = if difficulty.trim().is_empty() {
        "Orta"
    } else {
        difficulty.trim()
    };
    let focus_line = focus_note
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|s| format!("\nÖzel odak / not: {s}"))
        .unwrap_or_default();

    format!(
        "\"{clean_topic}\" konusunda {safe_count} soruluk, {safe_diff} zorluk seviyesinde çoktan seçmeli etkileşimli bir test hazırla.{focus_line}\n\n\
         Kısa bir giriş cümlesi yaz ve ardından yalnızca tek bir geçerli `kayriva-quiz` JSON kod bloğu döndür. \
         Şema: ```kayriva-quiz\n\
         {{\"title\":\"...\",\"topic\":\"{clean_topic}\",\"difficulty\":\"{safe_diff}\",\"questions\":[{{\"question\":\"...\",\"options\":[\"A seçeneği\",\"B seçeneği\",\"C seçeneği\",\"D seçeneği\"],\"correct_index\":0,\"explanation\":\"Kısa ve öğretici açıklama\"}}]}}\n\
         ```\n\
         Kurallar: `correct_index` 0 tabanlı olmalı, şıklarda A)/B) ön eki kullanma, her sorunun açıklaması net olsun."
    )
}

pub fn build_flashcards_prompt(topic: &str, count: usize) -> String {
    let clean_topic = if topic.trim().is_empty() {
        "Az önce konuştuğumuz konu"
    } else {
        topic.trim()
    };
    let safe_count = count.clamp(1, 20);
    format!(
        "\"{clean_topic}\" konusunda {safe_count} adet etkileşimli bilgi kartı hazırla.\n\n\
         Kısa bir girişten sonra yalnızca tek bir geçerli `kayriva-flashcards` JSON kod bloğu döndür:\n\
         ```kayriva-flashcards\n\
         {{\"title\":\"...\",\"cards\":[{{\"front\":\"Kavram veya soru\",\"back\":\"Net açıklama veya cevap\",\"hint\":\"İsteğe bağlı ipucu\"}}]}}\n\
         ```"
    )
}

pub fn build_checklist_prompt(topic: &str) -> String {
    let clean_topic = if topic.trim().is_empty() {
        "Az önce konuştuğumuz konu"
    } else {
        topic.trim()
    };
    format!(
        "\"{clean_topic}\" için adım adım takip edilebilir bir çalışma/kontrol listesi hazırla.\n\n\
         Kısa bir girişten sonra yalnızca tek bir geçerli `kayriva-checklist` JSON kod bloğu döndür:\n\
         ```kayriva-checklist\n\
         {{\"title\":\"...\",\"items\":[{{\"text\":\"Somut ve uygulanabilir madde\",\"done\":false}}]}}\n\
         ```"
    )
}

pub fn build_mindmap_prompt(topic: &str) -> String {
    let clean_topic = if topic.trim().is_empty() {
        "Az önce konuştuğumuz konu"
    } else {
        topic.trim()
    };
    format!(
        "\"{clean_topic}\" konusunu ana başlık, dallar ve alt kavramlar halinde görsel bir kavram haritasına dönüştür.\n\n\
         Kısa bir girişten sonra yalnızca tek bir geçerli `kayriva-mindmap` JSON kod bloğu döndür:\n\
         ```kayriva-mindmap\n\
         {{\"title\":\"...\",\"root\":\"{clean_topic}\",\"branches\":[{{\"label\":\"Ana dal\",\"note\":\"Kısa özet\",\"children\":[\"Alt kavram 1\",\"Alt kavram 2\"]}}]}}\n\
         ```"
    )
}

pub fn workflow_system_instruction(mode: &str) -> Option<&'static str> {
    match mode {
        "goal" => Some(
            "Hedef (/goal) modu etkin: Görevi sonuna kadar planla, gerekli araç/doğrulama adımlarını uygula ve eksik iş bırakmadan tamamla.",
        ),
        "grill-me" => Some(
            "Tasarım sorgulama (/grill-me) modu etkin: Uygulamaya veya uzun yanıta geçmeden önce belirsizlikleri ve kritik kararları kısa, net sorularla tek tek netleştir.",
        ),
        "boost" => Some(
            "Derin analiz (/boost) modu etkin: Alternatif yaklaşımları, uç durumları, performans ve güvenlik risklerini titizlikle karşılaştır; sonucu doğrulanabilir adımlarla açıkla.",
        ),
        "compact" => Some(
            "Özetleme (/compact) modu etkin: Mevcut konuşmanın kararlarını, tamamlanan adımlarını, açık risklerini ve sıradaki işlerini kısa ve düzenli bir devir özetine sıkıştır.",
        ),
        "teamwork" => Some(
            "Ekip çalışması (/teamwork) modu etkin: Büyük işi araştırma, uygulama ve doğrulama rollerine bölerek ele al; her aşamanın çıktısını netçe özetle.",
        ),
        "learn" => Some(
            "Rehberli öğrenme (/learn) modu etkin: Konuyu Sokratik biçimde adım adım öğret, hemen tüm cevabı vermek yerine kısa kontrol soruları sor; uygun olduğunda `kayriva-quiz` veya `kayriva-flashcards` bloğu üret.",
        ),
        "browser" => Some(
            "Web araştırma (/browser) modu etkin: Güncel bilgileri birincil kaynaklardan doğrula, bağlantıları açıkça ver ve etkin web/tarayıcı MCP araçları varsa öncelikle onları kullan.",
        ),
        "swarm" => Some(
            "Paralel görev (/swarm) modu etkin: Kapsamlı işi bağımsız alt parçalara ayır, `task_plan` aracıyla ilerlemeyi izle ve sonuçları tek bir tutarlı özette birleştir.",
        ),
        "compare" => Some(
            "A/B karşılaştırma (/compare) modu etkin: Aynı isteme kısa, net ve doğrudan karşılaştırılabilir bir yanıt üret.",
        ),
        _ => None,
    }
}

/// Embedded pure-Rust PDF text extractor supporting uncompressed, `FlateDecode`, and `ToUnicode` CMap streams.
// shortcut: scanned image-only PDFs still require external OCR; falls back to pdftotext if empty.
pub fn extract_pdf_text_embedded(bytes: &[u8]) -> Result<String, String> {
    if !bytes.starts_with(b"%PDF-") {
        return Err("Geçersiz PDF başlığı.".to_string());
    }
    let mut decoded_streams: Vec<Vec<u8>> = Vec::new();
    let mut cmap: std::collections::HashMap<Vec<u8>, String> = std::collections::HashMap::new();
    let mut pos = 0usize;
    while let Some(rel) = find_subslice(&bytes[pos..], b"stream") {
        let s_idx = pos + rel;
        // Skip false matches inside dictionary names like `/stream` or `endstream`.
        let prev = if s_idx > 0 { bytes[s_idx - 1] } else { b'\n' };
        let after = s_idx + 6;
        if !(prev == b'\n' || prev == b'\r' || prev == b' ' || prev == b'>') || after >= bytes.len() {
            pos = after;
            continue;
        }
        let data_start = if bytes[after..].starts_with(b"\r\n") {
            after + 2
        } else if bytes[after] == b'\n' || bytes[after] == b'\r' {
            after + 1
        } else {
            pos = after;
            continue;
        };
        let Some(end_rel) = find_subslice(&bytes[data_start..], b"endstream") else {
            break;
        };
        let mut raw_slice = &bytes[data_start..data_start + end_rel];
        while raw_slice.ends_with(b"\n") || raw_slice.ends_with(b"\r") {
            raw_slice = &raw_slice[..raw_slice.len() - 1];
        }
        let decoded = try_zlib_decompress(raw_slice).unwrap_or_else(|| raw_slice.to_vec());
        if find_subslice(&decoded, b"beginbfchar").is_some()
            || find_subslice(&decoded, b"beginbfrange").is_some()
        {
            parse_tounicode_cmap(&decoded, &mut cmap);
        } else if decoded.windows(2).any(|w| w == b"Tj" || w == b"TJ") {
            decoded_streams.push(decoded);
        }
        pos = data_start + end_rel + 9;
    }

    let mut chunks: Vec<String> = Vec::new();
    for decoded in &decoded_streams {
        let txt = extract_pdf_text_operators(decoded, &cmap);
        if !txt.trim().is_empty() {
            chunks.push(txt);
        }
    }
    let joined = chunks.join("\n").trim().to_string();
    if joined.is_empty() {
        Err("Gömülü PDF okuyucu metin çıkaramadı.".to_string())
    } else {
        Ok(joined)
    }
}

fn parse_hex_bytes(hex: &str) -> Vec<u8> {
    let clean: String = hex.chars().filter(|c| c.is_ascii_hexdigit()).collect();
    let mut out = Vec::new();
    for pair in clean.as_bytes().chunks(2) {
        let p = if pair.len() == 2 {
            std::str::from_utf8(pair).unwrap_or("00").to_string()
        } else {
            format!("{}0", pair[0] as char)
        };
        if let Ok(val) = u8::from_str_radix(&p, 16) {
            out.push(val);
        }
    }
    out
}

fn decode_utf16be_hex(bytes: &[u8]) -> String {
    if bytes.len() >= 2 && bytes.len() % 2 == 0 {
        let units: Vec<u16> = bytes
            .chunks_exact(2)
            .map(|c| u16::from_be_bytes([c[0], c[1]]))
            .collect();
        String::from_utf16_lossy(&units)
    } else {
        bytes.iter().map(|&b| b as char).collect()
    }
}

fn extract_angle_tokens(block: &str) -> Vec<Vec<u8>> {
    let mut toks = Vec::new();
    let bytes = block.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'<' {
            i += 1;
            let start = i;
            while i < bytes.len() && bytes[i] != b'>' {
                i += 1;
            }
            if let Ok(s) = std::str::from_utf8(&bytes[start..i]) {
                toks.push(parse_hex_bytes(s));
            }
        }
        i += 1;
    }
    toks
}

fn parse_tounicode_cmap(stream: &[u8], map: &mut std::collections::HashMap<Vec<u8>, String>) {
    let text = String::from_utf8_lossy(stream);
    let mut rest = text.as_ref();
    while let Some(s) = rest.find("beginbfchar") {
        let after = &rest[s + "beginbfchar".len()..];
        let Some(e) = after.find("endbfchar") else { break };
        let toks = extract_angle_tokens(&after[..e]);
        for pair in toks.chunks_exact(2) {
            map.insert(pair[0].clone(), decode_utf16be_hex(&pair[1]));
        }
        rest = &after[e + "endbfchar".len()..];
    }
    let mut rest = text.as_ref();
    while let Some(s) = rest.find("beginbfrange") {
        let after = &rest[s + "beginbfrange".len()..];
        let Some(e) = after.find("endbfrange") else { break };
        let toks = extract_angle_tokens(&after[..e]);
        for triple in toks.chunks_exact(3) {
            if triple[0].len() == triple[1].len()
                && triple[0].len() <= 2
                && triple[2].len() == 2
            {
                let start_code = if triple[0].len() == 2 {
                    u16::from_be_bytes([triple[0][0], triple[0][1]])
                } else {
                    triple[0][0] as u16
                };
                let end_code = if triple[1].len() == 2 {
                    u16::from_be_bytes([triple[1][0], triple[1][1]])
                } else {
                    triple[1][0] as u16
                };
                let dst_start = u16::from_be_bytes([triple[2][0], triple[2][1]]) as u32;
                let span = end_code.saturating_sub(start_code).min(512);
                for offset in 0..=span {
                    let src_code = start_code + offset;
                    let src_key = if triple[0].len() == 2 {
                        src_code.to_be_bytes().to_vec()
                    } else {
                        vec![src_code as u8]
                    };
                    if let Some(ch) = char::from_u32(dst_start + offset as u32) {
                        map.insert(src_key, ch.to_string());
                    }
                }
            }
        }
        rest = &after[e + "endbfrange".len()..];
    }
}

fn decode_with_cmap(raw: &[u8], cmap: &std::collections::HashMap<Vec<u8>, String>) -> String {
    if cmap.is_empty() {
        return decode_pdf_bytes(raw);
    }
    let mut out = String::new();
    let mut i = 0;
    while i < raw.len() {
        if i + 2 <= raw.len() {
            if let Some(mapped) = cmap.get(&raw[i..i + 2]) {
                out.push_str(mapped);
                i += 2;
                continue;
            }
        }
        if let Some(mapped) = cmap.get(&raw[i..i + 1]) {
            out.push_str(mapped);
            i += 1;
            continue;
        }
        out.push(raw[i] as char);
        i += 1;
    }
    out
}

fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

fn try_zlib_decompress(data: &[u8]) -> Option<Vec<u8>> {
    use std::io::Read;
    let mut dec = flate2::read::ZlibDecoder::new(data);
    let mut out = Vec::new();
    // Limit decompressed stream size to 4 MB to avoid zip bombs on untrusted PDFs.
    let n = dec.by_ref().take(4 * 1024 * 1024).read_to_end(&mut out).ok()?;
    if n == 0 {
        None
    } else {
        Some(out)
    }
}

fn decode_pdf_bytes(raw: &[u8]) -> String {
    if raw.starts_with(&[0xfe, 0xff]) && raw.len() >= 4 {
        let u16s: Vec<u16> = raw[2..]
            .chunks_exact(2)
            .map(|c| u16::from_be_bytes([c[0], c[1]]))
            .collect();
        return String::from_utf16_lossy(&u16s);
    }
    // PDFDocEncoding / Latin-1 fallback preserves ASCII + European accents cleanly.
    raw.iter().map(|&b| b as char).collect()
}

fn extract_pdf_text_operators(
    stream: &[u8],
    cmap: &std::collections::HashMap<Vec<u8>, String>,
) -> String {
    let mut out = String::new();
    let mut i = 0usize;
    while i < stream.len() {
        match stream[i] {
            b'(' => {
                let mut buf = Vec::new();
                let mut depth = 1usize;
                i += 1;
                while i < stream.len() && depth > 0 {
                    let b = stream[i];
                    if b == b'\\' && i + 1 < stream.len() {
                        i += 1;
                        match stream[i] {
                            b'n' => buf.push(b'\n'),
                            b'r' => buf.push(b'\r'),
                            b't' => buf.push(b'\t'),
                            b'(' | b')' | b'\\' => buf.push(stream[i]),
                            other => buf.push(other),
                        }
                    } else if b == b'(' {
                        depth += 1;
                        buf.push(b);
                    } else if b == b')' {
                        depth -= 1;
                        if depth > 0 {
                            buf.push(b);
                        }
                    } else {
                        buf.push(b);
                    }
                    i += 1;
                }
                let s = decode_pdf_bytes(&buf);
                if !s.is_empty() {
                    out.push_str(&s);
                }
            }
            b'<' if i + 1 < stream.len() && stream[i + 1] != b'<' => {
                i += 1;
                let start = i;
                while i < stream.len() && stream[i] != b'>' {
                    i += 1;
                }
                let hex_str: String = stream[start..i]
                    .iter()
                    .filter(|b| b.is_ascii_hexdigit())
                    .map(|&b| b as char)
                    .collect();
                let raw = parse_hex_bytes(&hex_str);
                let s = decode_with_cmap(&raw, cmap);
                if !s.is_empty() {
                    out.push_str(&s);
                }
                i += 1;
            }
            b'T' if i + 1 < stream.len() && matches!(stream[i + 1], b'*' | b'd' | b'D') => {
                if !out.ends_with('\n') && !out.is_empty() {
                    out.push('\n');
                }
                i += 2;
            }
            _ => {
                i += 1;
            }
        }
    }
    out
}

// shortcut: OCR fallback is capped to the first 5 pages so scanned PDFs stay responsive.
fn extract_pdf_text_ocr(path: &std::path::Path) -> Option<String> {
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp_dir = std::env::temp_dir().join(format!("kayriva_ocr_{}_{}", std::process::id(), stamp));
    if std::fs::create_dir_all(&tmp_dir).is_err() {
        return None;
    }
    let prefix = tmp_dir.join("page");
    let mut pdftoppm = std::process::Command::new("pdftoppm");
    crate::process_util::suppress_console(&mut pdftoppm);
    let rendered = pdftoppm
        .args(["-png", "-f", "1", "-l", "5"])
        .arg(path)
        .arg(&prefix)
        .output();
    let mut pages = Vec::new();
    if matches!(rendered, Ok(ref o) if o.status.success()) {
        if let Ok(rd) = std::fs::read_dir(&tmp_dir) {
            for ent in rd.flatten() {
                let p = ent.path();
                if p.extension().and_then(|e| e.to_str()) == Some("png") {
                    pages.push(p);
                }
            }
        }
    }
    pages.sort();

    let mut out = String::new();
    for page in pages {
        let mut tess1 = std::process::Command::new("tesseract");
        crate::process_util::suppress_console(&mut tess1);
        let mut res = tess1
            .arg(&page)
            .arg("stdout")
            .args(["-l", "tur+eng"])
            .output();
        if !matches!(res, Ok(ref o) if o.status.success()) {
            let mut tess2 = std::process::Command::new("tesseract");
            crate::process_util::suppress_console(&mut tess2);
            res = tess2
                .arg(&page)
                .arg("stdout")
                .output();
        }
        if let Ok(o) = res {
            if o.status.success() {
                let txt = String::from_utf8_lossy(&o.stdout);
                if !txt.trim().is_empty() {
                    out.push_str(txt.trim());
                    out.push('\n');
                }
            }
        }
        if out.chars().count() >= 16_000 {
            break;
        }
    }
    let _ = std::fs::remove_dir_all(&tmp_dir);
    let trimmed = out.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

/// Extracts readable study text (up to 16,000 chars) from Markdown/text files or PDFs.
/// Uses the embedded pure-Rust PDF extractor first, then `pdftotext`, then bounded OCR (5 pages).
pub fn extract_source_text(path: &std::path::Path) -> Result<String, String> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let raw = if ext == "pdf" {
        let bytes = std::fs::read(path).map_err(|e| format!("PDF okunamadı: {e}"))?;
        let embedded = extract_pdf_text_embedded(&bytes)
            .ok()
            .filter(|s| !s.trim().is_empty());
        let pdftotext = if embedded.is_some() {
            embedded
        } else {
            let mut pdftxt = std::process::Command::new("pdftotext");
            crate::process_util::suppress_console(&mut pdftxt);
            pdftxt
                .arg(path)
                .arg("-")
                .output()
                .ok()
                .filter(|o| o.status.success())
                .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
                .filter(|s| !s.trim().is_empty())
        };
        let ocr = if pdftotext.is_some() {
            pdftotext
        } else {
            extract_pdf_text_ocr(path)
        };
        match ocr {
            Some(txt) => txt,
            None => {
                return Err(
                    "Bu PDF taranmış görüntü içeriyor olabilir; metin çıkarılamadı (OCR için `pdftoppm` ve `tesseract` gerekir)."
                        .to_string(),
                );
            }
        }
    } else {
        std::fs::read_to_string(path).map_err(|e| format!("Dosya okunamadı: {e}"))?
    };
    let clipped: String = raw.trim().chars().take(16_000).collect();
    if clipped.is_empty() {
        return Err("Dosyada aktarılacak metin bulunamadı.".to_string());
    }
    Ok(clipped)
}

/// Combines study notes, quiz analytics, and SM-2 cards into a clean printable Markdown study sheet.
pub fn export_study_sheet_markdown(
    title: &str,
    notes: &str,
    cards: &[crate::storage::SrsCard],
    analytics: &crate::storage::QuizAnalytics,
) -> String {
    let heading = if title.trim().is_empty() {
        "Kayriva Çalışma Föyü"
    } else {
        title.trim()
    };
    let mut out = format!("# {heading}\n\n");
    out.push_str("## Özet İstatistikler\n\n");
    out.push_str(&format!(
        "- Tamamlanan test: **{}**\n- Ortalama başarı: **%{}**\n- Günü gelen kart: **{}**\n",
        analytics.total_quizzes, analytics.avg_percent, analytics.due_srs_count
    ));
    if let Some(weak) = &analytics.weakest_topic {
        out.push_str(&format!("- Öncelikli konu: **{weak}**\n"));
    }
    if !notes.trim().is_empty() {
        out.push_str("\n## Çalışma Notları\n\n");
        out.push_str(notes.trim());
        out.push('\n');
    }
    if !cards.is_empty() {
        out.push_str("\n## Tekrar Kartları\n\n| Kavram | Açıklama | İpucu |\n| --- | --- | --- |\n");
        for c in cards {
            let esc = |s: &str| s.replace('|', "\\|").replace(['\n', '\r'], " ");
            out.push_str(&format!(
                "| {} | {} | {} |\n",
                esc(&c.front),
                esc(&c.back),
                esc(&c.hint)
            ));
        }
    }
    out
}

fn escape_html(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}

/// Exports a chat transcript as clean Markdown, marking pinned messages.
pub fn export_chat_markdown(title: &str, messages: &[(String, String, bool)]) -> String {
    let heading = if title.trim().is_empty() {
        "Kayriva Sohbet"
    } else {
        title.trim()
    };
    let mut out = format!("# {heading}\n\n");
    for (role, content, pinned) in messages {
        let who = if role == "user" { "Kullanıcı" } else { "Kayriva" };
        let pin = if *pinned { " 📌" } else { "" };
        out.push_str(&format!("## {who}{pin}\n\n{}\n\n", content.trim()));
    }
    out
}

/// Exports a chat transcript as a self-contained printable HTML5 document.
pub fn export_chat_html(title: &str, messages: &[(String, String, bool)]) -> String {
    let heading = if title.trim().is_empty() {
        "Kayriva Sohbet"
    } else {
        title.trim()
    };
    let mut body = String::new();
    for (role, content, pinned) in messages {
        let is_user = role == "user";
        let cls = if is_user { "msg user" } else { "msg assistant" };
        let who = if is_user { "Kullanıcı" } else { "Kayriva" };
        let pin = if *pinned { " 📌" } else { "" };
        let safe = escape_html(content.trim()).replace('\n', "<br>");
        body.push_str(&format!(
            "<article class=\"{cls}\"><h2>{who}{pin}</h2><div>{safe}</div></article>\n"
        ));
    }
    format!(
        "<!DOCTYPE html>\n<html lang=\"tr\">\n<head><meta charset=\"utf-8\"><title>{}</title>\
         <style>body{{font-family:system-ui,sans-serif;max-width:860px;margin:2rem auto;padding:0 1rem;color:#1b1e28;background:#f8f9fc;}}\
         h1{{font-size:1.5rem;margin-bottom:1.25rem;}}.msg{{padding:1rem 1.25rem;border-radius:10px;margin-bottom:1rem;background:#fff;border:1px solid #e2e6f0;}}\
         .msg.user{{background:#f0effb;}}.msg h2{{font-size:.9rem;margin:0 0 .5rem;color:#52586b;}}</style>\
         </head>\n<body>\n<h1>{}</h1>\n{body}</body>\n</html>\n",
        escape_html(heading),
        escape_html(heading),
    )
}

/// Extracts sorted unique `#etiket` tags from notebook Markdown (ignoring headings like `### `).
pub fn extract_notebook_tags(content: &str) -> Vec<String> {
    let mut tags = std::collections::BTreeSet::new();
    for raw in content.split_whitespace() {
        let Some(rest) = raw.strip_prefix('#') else {
            continue;
        };
        if rest.is_empty() || rest.starts_with('#') {
            continue;
        }
        let clean: String = rest
            .chars()
            .take_while(|c| c.is_alphanumeric() || *c == '_' || *c == '-')
            .collect();
        if !clean.is_empty() {
            tags.insert(format!("#{}", clean.to_lowercase()));
        }
    }
    tags.into_iter().collect()
}

/// Returns notebook sections matching `query` case-insensitively (split by `##`/`###` headings).
pub fn filter_notebook_sections(content: &str, query: &str) -> String {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return content.to_string();
    }
    let mut sections: Vec<String> = Vec::new();
    let mut cur = String::new();
    for line in content.lines() {
        let is_heading = line.starts_with("## ") || line.starts_with("### ");
        if is_heading && !cur.trim().is_empty() {
            sections.push(cur.trim().to_string());
            cur.clear();
        }
        cur.push_str(line);
        cur.push('\n');
    }
    if !cur.trim().is_empty() {
        sections.push(cur.trim().to_string());
    }
    sections
        .into_iter()
        .filter(|s| s.to_lowercase().contains(&q))
        .collect::<Vec<_>>()
        .join("\n\n")
}
