use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::Path;
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Error)]
pub enum StorageError {
    #[error("SQLite error: {0}")]
    Sql(#[from] rusqlite::Error),
    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
    #[error("Chat not found: {0}")]
    NotFound(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectRecord {
    pub id: String,
    pub title: String,
    pub path: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatRecord {
    pub id: String,
    pub title: String,
    pub project_id: Option<String>,
    pub pinned: bool,
    #[serde(default)]
    pub notebook_id: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NotebookRecord {
    pub id: String,
    pub title: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NotebookSection {
    pub id: String,
    pub notebook_id: String,
    pub title: String,
    pub category: String,
    pub tags: String,
    pub summary: String,
    pub content: String,
    pub source_label: String,
    pub created_unix: i64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SrsCard {
    pub id: String,
    pub front: String,
    pub back: String,
    pub hint: String,
    pub ease: f64,
    pub interval_days: i64,
    pub reps: i64,
    pub due_unix: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuizAnalytics {
    pub total_quizzes: u64,
    pub avg_percent: u64,
    pub weakest_topic: Option<String>,
    pub due_srs_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PromptTemplate {
    pub id: String,
    pub title: String,
    pub content: String,
}

/// SQLite chat/project store 100% schema-compatible with `src/ai_studio/storage.py`.
pub struct HistoryStore {
    conn: Connection,
}

impl HistoryStore {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, StorageError> {
        let conn = Connection::open(path)?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        Self::init(conn)
    }

    pub fn open_in_memory() -> Result<Self, StorageError> {
        let conn = Connection::open_in_memory()?;
        Self::init(conn)
    }

    fn init(conn: Connection) -> Result<Self, StorageError> {
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS projects(
                id TEXT PRIMARY KEY,
                title TEXT NOT NULL,
                path TEXT NOT NULL UNIQUE
            );
            CREATE TABLE IF NOT EXISTS chats(
                id TEXT PRIMARY KEY,
                title TEXT NOT NULL,
                updated TEXT DEFAULT CURRENT_TIMESTAMP
            );
            CREATE TABLE IF NOT EXISTS messages(
                id INTEGER PRIMARY KEY,
                chat_id TEXT NOT NULL REFERENCES chats(id),
                payload TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS prompts(
                id TEXT PRIMARY KEY,
                title TEXT NOT NULL,
                content TEXT NOT NULL
            );
            CREATE TABLE IF NOT EXISTS srs_cards(
                id TEXT PRIMARY KEY,
                front TEXT NOT NULL,
                back TEXT NOT NULL,
                hint TEXT NOT NULL DEFAULT '',
                ease REAL NOT NULL DEFAULT 2.5,
                interval_days INTEGER NOT NULL DEFAULT 0,
                reps INTEGER NOT NULL DEFAULT 0,
                due_unix INTEGER NOT NULL DEFAULT 0
            );
            CREATE TABLE IF NOT EXISTS quiz_results(
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                topic TEXT NOT NULL,
                score INTEGER NOT NULL,
                total INTEGER NOT NULL,
                created_unix INTEGER NOT NULL
            );
            CREATE TABLE IF NOT EXISTS notebooks(
                id TEXT PRIMARY KEY,
                title TEXT NOT NULL,
                updated TEXT DEFAULT CURRENT_TIMESTAMP
            );
            CREATE TABLE IF NOT EXISTS notebook_sections(
                id TEXT PRIMARY KEY,
                notebook_id TEXT NOT NULL,
                title TEXT NOT NULL,
                category TEXT NOT NULL DEFAULT 'Araştırma',
                tags TEXT NOT NULL DEFAULT '',
                summary TEXT NOT NULL DEFAULT '',
                content TEXT NOT NULL,
                source_label TEXT NOT NULL DEFAULT 'Sohbet',
                created_unix INTEGER NOT NULL DEFAULT 0
            );",
        )?;

        let mut cols = HashSet::new();
        {
            let mut stmt = conn.prepare("PRAGMA table_info(chats)")?;
            let rows = stmt.query_map([], |row| row.get::<_, String>(1))?;
            for name in rows {
                cols.insert(name?);
            }
        }
        if !cols.contains("project_id") {
            conn.execute("ALTER TABLE chats ADD COLUMN project_id TEXT", [])?;
        }
        if !cols.contains("pinned") {
            conn.execute(
                "ALTER TABLE chats ADD COLUMN pinned INTEGER NOT NULL DEFAULT 0",
                [],
            )?;
        }
        if !cols.contains("notebook_id") {
            conn.execute("ALTER TABLE chats ADD COLUMN notebook_id TEXT", [])?;
        }

        Ok(Self { conn })
    }

    pub fn create_chat(
        &self,
        title: &str,
        project_id: Option<&str>,
    ) -> Result<String, StorageError> {
        self.create_chat_in_notebook(title, project_id, None)
    }

    pub fn create_chat_in_notebook(
        &self,
        title: &str,
        project_id: Option<&str>,
        notebook_id: Option<&str>,
    ) -> Result<String, StorageError> {
        let id = Uuid::new_v4().simple().to_string();
        self.conn.execute(
            "INSERT INTO chats(id, title, project_id, notebook_id) VALUES(?1, ?2, ?3, ?4)",
            params![id, title, project_id, notebook_id],
        )?;
        Ok(id)
    }

    pub fn list_chats(&self) -> Result<Vec<ChatRecord>, StorageError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, title, project_id, pinned, notebook_id FROM chats ORDER BY updated DESC, rowid DESC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(ChatRecord {
                id: row.get(0)?,
                title: row.get(1)?,
                project_id: row.get(2)?,
                pinned: row.get::<_, i64>(3)? != 0,
                notebook_id: row.get(4)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn list_recent(&self) -> Result<Vec<ChatRecord>, StorageError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, title, project_id, pinned, notebook_id FROM chats
             WHERE project_id IS NULL
             ORDER BY pinned DESC, updated DESC, rowid DESC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(ChatRecord {
                id: row.get(0)?,
                title: row.get(1)?,
                project_id: row.get(2)?,
                pinned: row.get::<_, i64>(3)? != 0,
                notebook_id: row.get(4)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn create_notebook(&self, title: &str) -> Result<NotebookRecord, StorageError> {
        let id = format!("nb-{}", Uuid::new_v4().simple());
        let clean = if title.trim().is_empty() {
            "Adsız Not Defteri"
        } else {
            title.trim()
        };
        self.conn.execute(
            "INSERT INTO notebooks(id, title) VALUES(?1, ?2)",
            params![id, clean],
        )?;
        Ok(NotebookRecord {
            id,
            title: clean.to_string(),
        })
    }

    pub fn list_notebooks(&self) -> Result<Vec<NotebookRecord>, StorageError> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, title FROM notebooks ORDER BY updated DESC, rowid DESC")?;
        let rows = stmt.query_map([], |row| {
            Ok(NotebookRecord {
                id: row.get(0)?,
                title: row.get(1)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn delete_notebook(&self, id: &str) -> Result<(), StorageError> {
        self.conn.execute(
            "DELETE FROM notebook_sections WHERE notebook_id = ?1",
            params![id],
        )?;
        self.conn
            .execute("UPDATE chats SET notebook_id = NULL WHERE notebook_id = ?1", params![id])?;
        self.conn
            .execute("DELETE FROM notebooks WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn rename_notebook(&self, id: &str, title: &str) -> Result<(), StorageError> {
        let clean = title.trim();
        if clean.is_empty() {
            return Ok(());
        }
        let changed = self.conn.execute(
            "UPDATE notebooks SET title = ?1, updated = CURRENT_TIMESTAMP WHERE id = ?2",
            params![clean, id],
        )?;
        if changed == 0 {
            return Err(StorageError::NotFound(id.to_string()));
        }
        Ok(())
    }

    pub fn list_notebook_sections(
        &self,
        notebook_id: &str,
    ) -> Result<Vec<NotebookSection>, StorageError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, notebook_id, title, category, tags, summary, content, source_label, created_unix
             FROM notebook_sections WHERE notebook_id = ?1 ORDER BY rowid DESC",
        )?;
        let rows = stmt.query_map(params![notebook_id], |row| {
            Ok(NotebookSection {
                id: row.get(0)?,
                notebook_id: row.get(1)?,
                title: row.get(2)?,
                category: row.get(3)?,
                tags: row.get(4)?,
                summary: row.get(5)?,
                content: row.get(6)?,
                source_label: row.get(7)?,
                created_unix: row.get(8)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn add_notebook_section(
        &self,
        notebook_id: &str,
        title: &str,
        category: &str,
        tags: &str,
        summary: &str,
        content: &str,
        source_label: &str,
        created_unix: i64,
    ) -> Result<NotebookSection, StorageError> {
        let id = format!("ns-{}", Uuid::new_v4().simple());
        let clean_title = if title.trim().is_empty() {
            "Yeni Bölüm"
        } else {
            title.trim()
        };
        let clean_cat = if category.trim().is_empty() {
            "Araştırma"
        } else {
            category.trim()
        };
        self.conn.execute(
            "INSERT INTO notebook_sections(id, notebook_id, title, category, tags, summary, content, source_label, created_unix)
             VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                id,
                notebook_id,
                clean_title,
                clean_cat,
                tags.trim(),
                summary.trim(),
                content.trim(),
                source_label.trim(),
                created_unix
            ],
        )?;
        self.conn.execute(
            "UPDATE notebooks SET updated = CURRENT_TIMESTAMP WHERE id = ?1",
            params![notebook_id],
        )?;
        Ok(NotebookSection {
            id,
            notebook_id: notebook_id.to_string(),
            title: clean_title.to_string(),
            category: clean_cat.to_string(),
            tags: tags.trim().to_string(),
            summary: summary.trim().to_string(),
            content: content.trim().to_string(),
            source_label: source_label.trim().to_string(),
            created_unix,
        })
    }

    pub fn delete_notebook_section(&self, id: &str) -> Result<(), StorageError> {
        self.conn
            .execute("DELETE FROM notebook_sections WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn pin_chat(&self, id: &str, pinned: bool) -> Result<(), StorageError> {
        let changed = self.conn.execute(
            "UPDATE chats SET pinned = ?1 WHERE id = ?2",
            params![if pinned { 1i64 } else { 0i64 }, id],
        )?;
        if changed == 0 {
            return Err(StorageError::NotFound(id.to_string()));
        }
        Ok(())
    }

    pub fn record_srs_review(
        &self,
        front: &str,
        back: &str,
        hint: &str,
        remembered: bool,
        now_unix: i64,
    ) -> Result<(), StorageError> {
        let key = front.trim().to_lowercase();
        let existing: Option<(f64, i64, i64)> = self
            .conn
            .query_row(
                "SELECT ease, interval_days, reps FROM srs_cards WHERE id = ?1",
                params![key],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .ok();
        let (mut ease, mut interval, mut reps) = existing.unwrap_or((2.5, 0, 0));
        let due_unix = if remembered {
            reps += 1;
            interval = match reps {
                1 => 1,
                2 => 6,
                _ => ((interval.max(1) as f64) * ease).round() as i64,
            };
            ease = (ease + 0.1).min(3.0);
            now_unix + interval * 86_400
        } else {
            reps = 0;
            interval = 0;
            ease = (ease - 0.2).max(1.3);
            now_unix
        };
        self.conn.execute(
            "INSERT INTO srs_cards(id, front, back, hint, ease, interval_days, reps, due_unix)
             VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
             ON CONFLICT(id) DO UPDATE SET
               front = excluded.front,
               back = excluded.back,
               hint = excluded.hint,
               ease = excluded.ease,
               interval_days = excluded.interval_days,
               reps = excluded.reps,
               due_unix = excluded.due_unix",
            params![key, front.trim(), back.trim(), hint.trim(), ease, interval, reps, due_unix],
        )?;
        Ok(())
    }

    pub fn list_due_srs_cards(&self, now_unix: i64) -> Result<Vec<SrsCard>, StorageError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, front, back, hint, ease, interval_days, reps, due_unix
             FROM srs_cards WHERE due_unix <= ?1 ORDER BY due_unix ASC",
        )?;
        let rows = stmt.query_map(params![now_unix], |row| {
            Ok(SrsCard {
                id: row.get(0)?,
                front: row.get(1)?,
                back: row.get(2)?,
                hint: row.get(3)?,
                ease: row.get(4)?,
                interval_days: row.get(5)?,
                reps: row.get(6)?,
                due_unix: row.get(7)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn list_all_srs_cards(&self) -> Result<Vec<SrsCard>, StorageError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, front, back, hint, ease, interval_days, reps, due_unix
             FROM srs_cards ORDER BY due_unix ASC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(SrsCard {
                id: row.get(0)?,
                front: row.get(1)?,
                back: row.get(2)?,
                hint: row.get(3)?,
                ease: row.get(4)?,
                interval_days: row.get(5)?,
                reps: row.get(6)?,
                due_unix: row.get(7)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn import_srs_from_tsv(&self, raw: &str, now_unix: i64) -> Result<usize, StorageError> {
        let mut count = 0usize;
        for (front, back, hint) in parse_anki_tsv(raw) {
            let key = front.trim().to_lowercase();
            self.conn.execute(
                "INSERT OR IGNORE INTO srs_cards(id, front, back, hint, ease, interval_days, reps, due_unix)
                 VALUES(?1, ?2, ?3, ?4, 2.5, 0, 0, ?5)",
                params![key, front.trim(), back.trim(), hint.trim(), now_unix],
            )?;
            count += 1;
        }
        Ok(count)
    }

    pub fn record_quiz_result(
        &self,
        topic: &str,
        score: usize,
        total: usize,
        now_unix: i64,
    ) -> Result<(), StorageError> {
        if total == 0 {
            return Ok(());
        }
        let clean_topic = if topic.trim().is_empty() {
            "Genel"
        } else {
            topic.trim()
        };
        self.conn.execute(
            "INSERT INTO quiz_results(topic, score, total, created_unix) VALUES(?1, ?2, ?3, ?4)",
            params![clean_topic, score as i64, total as i64, now_unix],
        )?;
        Ok(())
    }

    pub fn quiz_analytics_summary(&self, now_unix: i64) -> Result<QuizAnalytics, StorageError> {
        let mut stmt = self
            .conn
            .prepare("SELECT topic, score, total FROM quiz_results")?;
        let mut total_quizzes = 0u64;
        let mut sum_score = 0u64;
        let mut sum_total = 0u64;
        let mut by_topic: std::collections::HashMap<String, (u64, u64)> =
            std::collections::HashMap::new();
        let rows = stmt.query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, i64>(1)?.max(0) as u64,
                row.get::<_, i64>(2)?.max(0) as u64,
            ))
        })?;
        for r in rows {
            let (topic, sc, tot) = r?;
            total_quizzes += 1;
            sum_score += sc;
            sum_total += tot;
            let entry = by_topic.entry(topic).or_insert((0, 0));
            entry.0 += sc;
            entry.1 += tot;
        }
        let avg_percent = if sum_total == 0 {
            0
        } else {
            ((sum_score as f64 / sum_total as f64) * 100.0).round() as u64
        };
        let weakest_topic = by_topic
            .into_iter()
            .filter(|(_, (_, tot))| *tot > 0)
            .min_by(|(_, (sa, ta)), (_, (sb, tb))| {
                (*sa as f64 / *ta as f64)
                    .partial_cmp(&(*sb as f64 / *tb as f64))
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .map(|(t, _)| t);
        let due_srs_count = self.list_due_srs_cards(now_unix)?.len();
        Ok(QuizAnalytics {
            total_quizzes,
            avg_percent,
            weakest_topic,
            due_srs_count,
        })
    }

    pub fn append_message(
        &self,
        chat_id: &str,
        payload: &serde_json::Value,
    ) -> Result<(), StorageError> {
        let json = serde_json::to_string(payload)?;
        self.conn.execute(
            "INSERT INTO messages(chat_id, payload) VALUES(?1, ?2)",
            params![chat_id, json],
        )?;
        self.conn.execute(
            "UPDATE chats SET updated = CURRENT_TIMESTAMP WHERE id = ?1",
            params![chat_id],
        )?;
        Ok(())
    }

    pub fn messages(&self, chat_id: &str) -> Result<Vec<serde_json::Value>, StorageError> {
        let mut stmt = self
            .conn
            .prepare("SELECT payload FROM messages WHERE chat_id = ?1 ORDER BY id ASC")?;
        let rows = stmt.query_map(params![chat_id], |row| row.get::<_, String>(0))?;
        let mut out = Vec::new();
        for raw in rows {
            out.push(serde_json::from_str(&raw?)?);
        }
        Ok(out)
    }

    pub fn create_project(&self, title: &str, path: &str) -> Result<String, StorageError> {
        let id = Uuid::new_v4().simple().to_string();
        self.conn.execute(
            "INSERT INTO projects(id, title, path) VALUES(?1, ?2, ?3)",
            params![id, title, path],
        )?;
        Ok(id)
    }

    pub fn list_projects(&self) -> Result<Vec<ProjectRecord>, StorageError> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, title, path FROM projects ORDER BY rowid DESC")?;
        let rows = stmt.query_map([], |row| {
            Ok(ProjectRecord {
                id: row.get(0)?,
                title: row.get(1)?,
                path: row.get(2)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn list_prompts(&self) -> Result<Vec<PromptTemplate>, StorageError> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, title, content FROM prompts ORDER BY title COLLATE NOCASE ASC")?;
        let rows = stmt.query_map([], |row| {
            Ok(PromptTemplate {
                id: row.get(0)?,
                title: row.get(1)?,
                content: row.get(2)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(Into::into)
    }

    pub fn save_prompt(&self, title: &str, content: &str) -> Result<PromptTemplate, StorageError> {
        let id = format!("pt-{}", Uuid::new_v4().simple());
        let clean_title = title.trim();
        let clean_content = content.trim();
        self.conn.execute(
            "INSERT OR REPLACE INTO prompts(id, title, content) VALUES(?1, ?2, ?3)",
            params![id, clean_title, clean_content],
        )?;
        Ok(PromptTemplate {
            id,
            title: clean_title.to_string(),
            content: clean_content.to_string(),
        })
    }

    pub fn delete_prompt(&self, id: &str) -> Result<(), StorageError> {
        self.conn
            .execute("DELETE FROM prompts WHERE id = ?1", params![id])?;
        Ok(())
    }

    pub fn delete_chat(&self, id: &str) -> Result<(), StorageError> {
        self.conn
            .execute("DELETE FROM messages WHERE chat_id = ?1", params![id])?;
        let changed = self
            .conn
            .execute("DELETE FROM chats WHERE id = ?1", params![id])?;
        if changed == 0 {
            return Err(StorageError::NotFound(id.to_string()));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ModelUsageRow {
    pub model: String,
    pub input: u64,
    pub output: u64,
    pub requests: u64,
    pub seconds: f64,
    pub tok_per_sec: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RecentGeneration {
    pub created: String,
    pub model: String,
    pub input: u64,
    pub output: u64,
    pub seconds: f64,
    pub state: String,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct UsageReport {
    pub total_tokens: u64,
    pub input_tokens: u64,
    pub output_tokens: u64,
    pub requests: u64,
    pub total_seconds: f64,
    pub avg_tok_per_sec: f64,
    pub by_model: Vec<ModelUsageRow>,
    pub recent: Vec<RecentGeneration>,
}

/// Safely reads Python Kayriva's `runtime/usage.sqlite` (`generations` table).
/// Returns an empty report if the file or table does not exist yet.
pub fn load_usage_report(path: &Path, since_iso: Option<&str>) -> UsageReport {
    let Ok(conn) = Connection::open_with_flags(path, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
    else {
        return UsageReport::default();
    };
    let since = since_iso.unwrap_or("");
    let mut report = UsageReport::default();
    if let Ok(mut stmt) = conn.prepare(
        "SELECT model, COALESCE(SUM(input), 0), COALESCE(SUM(output), 0), COUNT(*), COALESCE(SUM(seconds), 0.0)
         FROM generations
         WHERE created >= ?1
         GROUP BY model
         ORDER BY (COALESCE(SUM(input), 0) + COALESCE(SUM(output), 0)) DESC",
    ) {
        if let Ok(rows) = stmt.query_map(params![since], |row| {
            let input = row.get::<_, i64>(1)?.max(0) as u64;
            let output = row.get::<_, i64>(2)?.max(0) as u64;
            let requests = row.get::<_, i64>(3)?.max(0) as u64;
            let seconds = row.get::<_, f64>(4)?.max(0.0);
            let tok_per_sec = if seconds > 0.0 {
                output as f64 / seconds
            } else {
                0.0
            };
            Ok(ModelUsageRow {
                model: row.get::<_, String>(0)?,
                input,
                output,
                requests,
                seconds,
                tok_per_sec,
            })
        }) {
            for item in rows.flatten() {
                report.input_tokens += item.input;
                report.output_tokens += item.output;
                report.requests += item.requests;
                report.total_seconds += item.seconds;
                report.by_model.push(item);
            }
        }
    }
    report.total_tokens = report.input_tokens + report.output_tokens;
    report.avg_tok_per_sec = if report.total_seconds > 0.0 {
        report.output_tokens as f64 / report.total_seconds
    } else {
        0.0
    };

    if let Ok(mut stmt) = conn.prepare(
        "SELECT created, model, COALESCE(input, 0), COALESCE(output, 0), COALESCE(seconds, 0.0), COALESCE(state, '')
         FROM generations
         ORDER BY id DESC
         LIMIT 8",
    ) {
        if let Ok(rows) = stmt.query_map([], |row| {
            Ok(RecentGeneration {
                created: row.get::<_, String>(0)?,
                model: row.get::<_, String>(1)?,
                input: row.get::<_, i64>(2)?.max(0) as u64,
                output: row.get::<_, i64>(3)?.max(0) as u64,
                seconds: row.get::<_, f64>(4)?.max(0.0),
                state: row.get::<_, String>(5)?,
            })
        }) {
            report.recent = rows.flatten().collect();
        }
    }
    report
}

/// Appends a completed generation record matching Python's `runtime/usage.sqlite` schema.
#[allow(clippy::too_many_arguments)]
pub fn record_usage_generation(
    path: &Path,
    created_iso: &str,
    model: &str,
    source: &str,
    input: u64,
    output: u64,
    seconds: f64,
    state: &str,
) -> Result<(), StorageError> {
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let conn = Connection::open(path)?;
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS generations (
            id INTEGER PRIMARY KEY, created TEXT NOT NULL, model TEXT NOT NULL,
            source TEXT NOT NULL, input INTEGER NOT NULL, output INTEGER NOT NULL,
            cached INTEGER NOT NULL, exact INTEGER NOT NULL, seconds REAL NOT NULL,
            state TEXT NOT NULL
        );",
    )?;
    conn.execute(
        "INSERT INTO generations(created, model, source, input, output, cached, exact, seconds, state)
         VALUES(?1, ?2, ?3, ?4, ?5, 0, 1, ?6, ?7)",
        params![
            created_iso,
            model,
            source,
            input as i64,
            output as i64,
            seconds,
            state
        ],
    )?;
    Ok(())
}

/// Reads real host RAM usage `(used_gb, total_gb)` from `/proc/meminfo` on Linux.
#[cfg(target_os = "windows")]
pub fn read_system_memory_gb() -> Option<(f64, f64)> {
    #[repr(C)]
    #[allow(non_snake_case)]
    struct MEMORYSTATUSEX {
        dwLength: u32,
        dwMemoryLoad: u32,
        ullTotalPhys: u64,
        ullAvailPhys: u64,
        ullTotalPageFile: u64,
        ullAvailPageFile: u64,
        ullTotalVirtual: u64,
        ullAvailVirtual: u64,
        ullAvailExtendedVirtual: u64,
    }
    extern "system" {
        fn GlobalMemoryStatusEx(lpBuffer: *mut MEMORYSTATUSEX) -> i32;
    }
    let mut st = MEMORYSTATUSEX {
        dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
        dwMemoryLoad: 0,
        ullTotalPhys: 0,
        ullAvailPhys: 0,
        ullTotalPageFile: 0,
        ullAvailPageFile: 0,
        ullTotalVirtual: 0,
        ullAvailVirtual: 0,
        ullAvailExtendedVirtual: 0,
    };
    let ok = unsafe { GlobalMemoryStatusEx(&mut st) };
    if ok == 0 || st.ullTotalPhys == 0 {
        return None;
    }
    let div = 1024.0 * 1024.0 * 1024.0;
    let total_gb = st.ullTotalPhys as f64 / div;
    let used_gb = st.ullTotalPhys.saturating_sub(st.ullAvailPhys) as f64 / div;
    Some((used_gb, total_gb))
}

#[cfg(not(target_os = "windows"))]
pub fn read_system_memory_gb() -> Option<(f64, f64)> {
    let raw = std::fs::read_to_string("/proc/meminfo").ok()?;
    let mut total_kb: u64 = 0;
    let mut avail_kb: u64 = 0;
    for line in raw.lines() {
        if let Some(rest) = line.strip_prefix("MemTotal:") {
            total_kb = rest.split_whitespace().next()?.parse().ok()?;
        } else if let Some(rest) = line.strip_prefix("MemAvailable:") {
            avail_kb = rest.split_whitespace().next()?.parse().ok()?;
        }
    }
    if total_kb == 0 {
        return None;
    }
    let used_kb = total_kb.saturating_sub(avail_kb);
    let div = 1024.0 * 1024.0;
    Some((used_kb as f64 / div, total_kb as f64 / div))
}

/// Pure-std UTC timestamp `YYYY-MM-DDTHH:MM:SS` for `days` ago (Howard Hinnant civil formula).
pub fn iso_cutoff_days_ago(days: u64) -> String {
    let now_s = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let target_s = now_s.saturating_sub(days.saturating_mul(86_400));
    format_unix_utc_iso(target_s)
}

pub fn format_unix_utc_iso(unix_secs: u64) -> String {
    let days = (unix_secs / 86_400) as i64;
    let secs_of_day = unix_secs % 86_400;
    let h = secs_of_day / 3_600;
    let m = (secs_of_day % 3_600) / 60;
    let s = secs_of_day % 60;

    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let mo = if mp < 10 { mp + 3 } else { mp - 9 };
    let yr = if mo <= 2 { y + 1 } else { y };
    format!("{yr:04}-{mo:02}-{d:02}T{h:02}:{m:02}:{s:02}")
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct HardwareProfile {
    pub source_label: String,
    pub is_remote: bool,
    pub cpu_threads: u32,
    pub ram_total_gb: f64,
    pub ram_used_gb: f64,
    pub ram_free_gb: f64,
    pub gpu_name: Option<String>,
    pub vram_total_gb: f64,
    pub vram_used_gb: f64,
    pub vram_free_gb: f64,
}

impl HardwareProfile {
    /// Dynamic upper bounds `(max_ram_gb, max_vram_gb, max_threads)` for UI sliders.
    /// Ensures `max > min` so iced sliders never panic.
    pub fn slider_bounds(&self) -> (f32, f32, f32) {
        let max_ram = (self.ram_total_gb.ceil() as f32).max(4.0);
        let max_vram = (self.vram_total_gb.ceil() as f32).max(1.0);
        let max_threads = (self.cpu_threads as f32).max(2.0);
        (max_ram, max_vram, max_threads)
    }

    /// Honest, conservative fit estimate based on approximate GGUF file size.
    pub fn estimate_model_fit(&self, approx_gb: f64) -> &'static str {
        if self.vram_total_gb >= 1.0 && approx_gb <= self.vram_total_gb * 0.85 {
            "GPU uyumlu"
        } else if self.vram_total_gb >= 1.0
            && approx_gb <= (self.vram_total_gb + self.ram_total_gb) * 0.82
        {
            "GPU + RAM"
        } else if self.ram_total_gb > 0.0 && approx_gb <= self.ram_total_gb * 0.78 {
            "CPU + RAM"
        } else {
            "Sınırda"
        }
    }
}

fn probe_local_gpu() -> (Option<String>, f64, f64, f64) {
    // 1. NVIDIA via nvidia-smi (if present)
    let mut nvsmi = std::process::Command::new("nvidia-smi");
    crate::process_util::suppress_console(&mut nvsmi);
    if let Ok(out) = nvsmi
        .args([
            "--query-gpu=name,memory.used,memory.total",
            "--format=csv,noheader,nounits",
        ])
        .output()
    {
        if out.status.success() {
            let txt = String::from_utf8_lossy(&out.stdout);
            if let Some(line) = txt.lines().find(|l| !l.trim().is_empty()) {
                let parts: Vec<&str> = line.split(',').map(|s| s.trim()).collect();
                if parts.len() >= 3 {
                    let name = parts[0].to_string();
                    let used_mb = parts[1].parse::<f64>().unwrap_or(0.0);
                    let total_mb = parts[2].parse::<f64>().unwrap_or(0.0);
                    if total_mb > 0.0 {
                        let used = used_mb / 1024.0;
                        let total = total_mb / 1024.0;
                        let free = (total - used).max(0.0);
                        return (Some(name), total, used, free);
                    }
                }
            }
        }
    }
    // 2. AMD sysfs fallback on Linux (does not invent GPU name if unavailable)
    if let Ok(entries) = std::fs::read_dir("/sys/class/drm") {
        for entry in entries.flatten() {
            let dev = entry.path().join("device");
            let total_path = dev.join("mem_info_vram_total");
            if let Ok(raw_total) = std::fs::read_to_string(&total_path) {
                if let Ok(total_bytes) = raw_total.trim().parse::<u64>() {
                    if total_bytes >= 512 * 1024 * 1024 {
                        let used_bytes = std::fs::read_to_string(dev.join("mem_info_vram_used"))
                            .ok()
                            .and_then(|s| s.trim().parse::<u64>().ok())
                            .unwrap_or(0);
                        let div = 1024.0 * 1024.0 * 1024.0;
                        let total = total_bytes as f64 / div;
                        let used = used_bytes as f64 / div;
                        let free = (total - used).max(0.0);
                        return (Some("AMD GPU".to_string()), total, used, free);
                    }
                }
            }
        }
    }
    (None, 0.0, 0.0, 0.0)
}

/// Probes real host CPU threads, `/proc/meminfo` RAM, and NVIDIA/AMD GPU VRAM.
pub fn probe_local_hardware() -> HardwareProfile {
    let cpu_threads = std::thread::available_parallelism()
        .map(|n| n.get() as u32)
        .unwrap_or(1);
    let (ram_used_gb, ram_total_gb) = read_system_memory_gb().unwrap_or((0.0, 0.0));
    let ram_free_gb = (ram_total_gb - ram_used_gb).max(0.0);
    let (gpu_name, vram_total_gb, vram_used_gb, vram_free_gb) = probe_local_gpu();
    HardwareProfile {
        source_label: "Yerel makine".to_string(),
        is_remote: false,
        cpu_threads,
        ram_total_gb,
        ram_used_gb,
        ram_free_gb,
        gpu_name,
        vram_total_gb,
        vram_used_gb,
        vram_free_gb,
    }
}

/// Parses a Remote Agent `/kayriva/v1/status` JSON snapshot into a `HardwareProfile`.
pub fn parse_remote_hardware_status(
    val: &serde_json::Value,
    fallback_label: &str,
) -> HardwareProfile {
    let source_label = val
        .get("label")
        .and_then(|v| v.as_str())
        .filter(|s| !s.trim().is_empty())
        .unwrap_or(fallback_label)
        .to_string();
    let gpu_name = val
        .get("gpu_name")
        .and_then(|v| v.as_str())
        .filter(|s| !s.trim().is_empty())
        .map(|s| s.to_string());
    let vram_total_gb = val.get("vram_total_gb").and_then(|v| v.as_f64()).unwrap_or(0.0).max(0.0);
    let vram_used_gb = val.get("vram_used_gb").and_then(|v| v.as_f64()).unwrap_or(0.0).max(0.0);
    let vram_free_gb = val
        .get("vram_free_gb")
        .and_then(|v| v.as_f64())
        .unwrap_or((vram_total_gb - vram_used_gb).max(0.0))
        .max(0.0);
    let ram_total_gb = val.get("ram_total_gb").and_then(|v| v.as_f64()).unwrap_or(0.0).max(0.0);
    let ram_free_gb = val.get("ram_free_gb").and_then(|v| v.as_f64()).unwrap_or(0.0).max(0.0);
    let ram_used_gb = (ram_total_gb - ram_free_gb).max(0.0);
    let cpu_threads = val
        .get("cpu_threads")
        .and_then(|v| v.as_u64())
        .unwrap_or(8) as u32;
    HardwareProfile {
        source_label,
        is_remote: true,
        cpu_threads: cpu_threads.max(1),
        ram_total_gb,
        ram_used_gb,
        ram_free_gb,
        gpu_name,
        vram_total_gb,
        vram_used_gb,
        vram_free_gb,
    }
}

/// Exports SM-2 spaced-repetition cards as an Anki-importable 3-column TSV (`front\tback\thint`).
pub fn export_srs_to_anki_tsv(cards: &[SrsCard]) -> String {
    fn clean_field(s: &str) -> String {
        s.replace('\t', " ")
            .replace("\r\n", "<br>")
            .replace(['\n', '\r'], "<br>")
    }
    cards
        .iter()
        .map(|c| {
            format!(
                "{}\t{}\t{}",
                clean_field(&c.front),
                clean_field(&c.back),
                clean_field(&c.hint)
            )
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Parses 2- or 3-column Anki TSV rows (`front\tback[\thint]`), restoring `<br>` line breaks.
pub fn parse_anki_tsv(raw: &str) -> Vec<(String, String, String)> {
    let mut out = Vec::new();
    for line in raw.lines() {
        let trimmed = line.trim_end_matches('\r');
        if trimmed.trim().is_empty() || trimmed.trim_start().starts_with('#') {
            continue;
        }
        let parts: Vec<&str> = trimmed.split('\t').collect();
        if parts.len() < 2 {
            continue;
        }
        let front = parts[0].replace("<br>", "\n").trim().to_string();
        let back = parts[1].replace("<br>", "\n").trim().to_string();
        let hint = parts
            .get(2)
            .map(|h| h.replace("<br>", "\n").trim().to_string())
            .unwrap_or_default();
        if !front.is_empty() && !back.is_empty() {
            out.push((front, back, hint));
        }
    }
    out
}
