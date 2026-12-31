pub mod attachments;
pub mod catalog;
pub mod config;
pub mod downloader;
pub mod inference;
pub mod local_engine;
pub mod mcp;
pub mod process_util;
pub mod slash;
pub mod sse;
pub mod storage;
pub mod study;
pub mod tasks;
pub mod updater;
pub mod web_search;
pub mod workspace;

pub use attachments::{
    encode_base64, extract_office_text, extract_office_xml_text, is_image_path,
    load_chat_attachment, AttachmentKind, ChatAttachment,
};

pub use catalog::{
    assess_extension_trust, assess_mcp_spec_trust, assess_skill_trust,
    discover_local_mcp_configs, discover_local_skills, fetch_official_mcp_registry, load_catalog,
    load_extension_catalog, load_verified_skill_hashes, parse_hf_gguf_variants,
    parse_mcp_registry_response, sync_hf_repo_models, CatalogModel, ExtensionEntry, ModelMmproj,
    ModelPart, SkillEntry, TrustAssessment, TrustTier,
};
pub use config::{parse_colab_snippet, ColabSnippet, RemoteServerEntry, Settings};
pub use downloader::{
    download_parallel, download_parallel_logged, DownloadError, DownloadPhase, DownloadProgress,
    DownloadSpec,
};
pub use inference::{
    complete_chat_once, run_parallel_subagents, stream_chat, ChatRequest, InferenceError,
    RemoteAgentClient, SubagentResult, SubagentSpec,
};
pub use local_engine::{
    build_llama_server_args, current_arch_key, current_os_key, engine_executable_name,
    find_local_engine_binary, install_local_engine, kill_tracked_pid_file, lookup_engine_package,
    start_local_engine, EnginePackage, LocalEngineHandle, ENGINE_VERSION,
};
pub use mcp::{McpError, McpStdioClient};
pub use process_util::{suppress_console, suppress_console_tokio};
pub use slash::{CascadeOption, CascadeStep, SlashItem, SlashKind, SlashRegistry};
pub use sse::{SseEvent, SseParser};
pub use storage::{
    export_srs_to_anki_tsv, format_unix_utc_iso, iso_cutoff_days_ago, load_usage_report,
    parse_anki_tsv, parse_remote_hardware_status, probe_local_hardware, read_system_memory_gb,
    record_usage_generation, ChatRecord, HardwareProfile, HistoryStore, ModelUsageRow,
    NotebookRecord, NotebookSection, ProjectRecord, PromptTemplate, QuizAnalytics,
    RecentGeneration, SrsCard, StorageError, UsageReport,
};
pub use study::{
    auto_section_from_reply, build_checklist_prompt, build_flashcards_prompt,
    build_mindmap_prompt, build_quiz_prompt, export_chat_html, export_chat_markdown,
    export_study_sheet_markdown, extract_interactive_widgets, extract_notebook_tags,
    extract_pdf_text_embedded, extract_source_text, filter_notebook_sections,
    workflow_system_instruction, ChecklistDeck, ChecklistItem, ExtractedWidgets, Flashcard,
    FlashcardDeck, MindmapBranch, MindmapDeck, NotebookSectionDraft, QuizDeck, QuizQuestion,
};
pub use tasks::{send_desktop_notification, TaskKind, TaskRegistry, TaskSnapshot, TaskState};
pub use updater::{
    apply_downloaded_update, build_windows_silent_installer_script, check_github_update,
    classify_update_package, download_verified_update, parse_semver, parse_sha256sums_for,
    select_platform_asset, validate_repo_slug, SemVer, UpdateApplyMode, UpdateAsset,
    UpdateCheckOutcome, UpdateReleaseInfo, DEFAULT_UPDATE_REPO,
};
pub use web_search::{
    adaptive_page_fetch_count, allow_page_fetch, extract_readable_html_text, fetch_page_text,
    format_web_context, is_public_web_url, parse_brave_search_json, parse_duckduckgo_html,
    parse_tavily_search_json, parse_wikipedia_search_json, rank_and_filter_results,
    refine_search_query, resolve_contextual_search_query, resolve_page_fetch_limit,
    sanitize_planned_query, score_search_result, search_provider_needs_key, search_web_real,
    search_web_with_provider, should_skip_web_search, WebSearchResult,
};
pub use workspace::{
    builtin_coding_tools_schema, capture_workspace_checkpoint, create_git_worktree, edit_text_file,
    export_git_patch, git_diff_summary, load_checkpoints, parse_git_numstat, read_text_file,
    remove_git_worktree, resolve_workspace_path, restore_workspace_checkpoint, save_checkpoints,
    write_text_file, DiffSummary, FileDiffStat, FileSnapshot, WorkspaceCheckpoint, WorkspaceError,
};

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use std::path::{Path, PathBuf};

    #[test]
    fn parses_openai_sse_reasoning_content_and_done() {
        let mut parser = SseParser::new();
        let evs = parser.feed(
            "data: {\"choices\":[{\"delta\":{\"reasoning_content\":\"think \"}}]}\n\n\
             data: {\"choices\":[{\"delta\":{\"content\":\"hello\"}}]}\n\n\
             data: [DONE]\n\n",
        );
        assert_eq!(
            evs,
            vec![
                SseEvent::Reasoning("think ".to_string()),
                SseEvent::Content("hello".to_string()),
                SseEvent::Done,
            ]
        );
    }

    #[test]
    fn loads_real_kayriva_catalog_json() {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../models/catalog.json");
        let models = load_catalog(path).expect("catalog.json should deserialize cleanly");
        assert!(models.len() >= 100);
        assert!(models.iter().any(|m| !m.id.is_empty() && !m.name.is_empty()));
    }

    #[tokio::test]
    async fn task_registry_notifies_subscribers_reactively() {
        let reg = TaskRegistry::new();
        let mut rx = reg.subscribe();
        reg.register("t1", "Build core", TaskKind::Command).await;
        let first = rx.recv().await.expect("start event");
        assert_eq!(first.state, TaskState::Running);
        reg.finish("t1", TaskState::Completed, "ok").await;
        let done = rx.recv().await.expect("completion event");
        assert_eq!(done.state, TaskState::Completed);
        assert_eq!(done.summary, "ok");
    }

    #[tokio::test]
    async fn task_registry_runs_and_cancels_background_commands() {
        let reg = TaskRegistry::new();
        let cwd = std::env::temp_dir();
        reg.spawn_background_command("bg-echo", "Echo test", &cwd, "echo kayriva-bg-ok")
            .await;

        let mut finished = None;
        for _ in 0..40 {
            if let Some(snap) = reg.get("bg-echo").await {
                if snap.state != TaskState::Running {
                    finished = Some(snap);
                    break;
                }
            }
            tokio::time::sleep(std::time::Duration::from_millis(25)).await;
        }
        let snap = finished.expect("echo task should finish");
        assert_eq!(snap.state, TaskState::Completed);
        assert!(snap.log_tail.iter().any(|l| l.contains("kayriva-bg-ok")));

        reg.spawn_background_command("bg-sleep", "Sleep test", &cwd, "sleep 10")
            .await;
        assert!(reg.cancel("bg-sleep").await);
        let mut cancelled = None;
        for _ in 0..40 {
            if let Some(snap) = reg.get("bg-sleep").await {
                if snap.state != TaskState::Running {
                    cancelled = Some(snap);
                    break;
                }
            }
            tokio::time::sleep(std::time::Duration::from_millis(25)).await;
        }
        assert_eq!(cancelled.expect("cancelled task").state, TaskState::Cancelled);
    }

    #[test]
    fn settings_merge_preserves_unknown_keys_and_parses_colab_snippet() {
        let dir = std::env::temp_dir().join(format!(
            "kayriva_cfg_test_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let file = dir.join("settings.json");
        std::fs::write(&file, r#"{"future_python_key": "keep-me", "backend": "remote"}"#).unwrap();

        let mut settings = Settings::load_from_file(&file);
        assert_eq!(settings.backend, "remote");
        settings.remote_enabled = true;
        settings.save_to_file(&file).unwrap();

        let raw: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
        assert_eq!(raw["future_python_key"], "keep-me");
        assert_eq!(raw["remote_enabled"], true);
        let _ = std::fs::remove_dir_all(&dir);

        let snippet = parse_colab_snippet(
            r#"Paste this: {"kayriva_colab": 1, "agent": true, "base_url": "https://gpu.sayrias.com/v1", "model": "qwen3-80b", "api_key": "sk-test-ram-only", "label": "Colab A100"}"#,
        )
        .expect("snippet should parse");
        assert_eq!(snippet.base_url, "https://gpu.sayrias.com/v1");
        assert_eq!(snippet.label, "Colab A100");
        assert_eq!(snippet.api_key, "sk-test-ram-only");
        assert!(snippet.agent);
    }

    #[test]
    fn slash_registry_supports_mmbridge_cascading_picker() {
        let reg = SlashRegistry::with_mmbridge_defaults();
        let hits = reg.search("/proj");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].cascade.len(), 3);
        assert_eq!(hits[0].cascade[1].depends_on.as_deref(), Some("project"));
        let mut params = HashMap::new();
        params.insert("project".to_string(), "AI Stuido".to_string());
        params.insert("target".to_string(), "neon".to_string());
        let formatted = SlashRegistry::format_invocation(hits[0], &params);
        assert_eq!(formatted, "/project project=\"AI Stuido\" target=\"neon\"");
    }

    #[test]
    fn storage_roundtrip_matches_python_schema() {
        let store = HistoryStore::open_in_memory().expect("in-memory sqlite");
        let pid = store
            .create_project("Kayriva", "/tmp/kayriva-demo")
            .expect("create project");
        let projects = store.list_projects().expect("list projects");
        assert_eq!(projects.len(), 1);
        assert_eq!(projects[0].id, pid);

        let cid = store
            .create_chat("First chat", Some(&pid))
            .expect("create chat");
        store.pin_chat(&cid, true).expect("pin chat");
        store
            .append_message(&cid, &serde_json::json!({"role": "user", "content": "merhaba"}))
            .expect("append user msg");
        store
            .append_message(
                &cid,
                &serde_json::json!({"role": "assistant", "content": "selam"}),
            )
            .expect("append assistant msg");

        let chats = store.list_chats().expect("list chats");
        assert_eq!(chats.len(), 1);
        assert!(chats[0].pinned);
        assert_eq!(chats[0].project_id.as_deref(), Some(pid.as_str()));
        assert!(store.list_recent().expect("recent").is_empty());

        let msgs = store.messages(&cid).expect("messages");
        assert_eq!(msgs.len(), 2);
        assert_eq!(msgs[1]["content"], "selam");

        store.delete_chat(&cid).expect("delete chat");
        assert!(store.list_chats().expect("empty chats").is_empty());
    }

    #[test]
    fn workspace_blocks_traversal_and_parses_git_numstat() {
        let root = std::env::temp_dir();
        assert!(resolve_workspace_path(&root, "../etc/passwd").is_err());
        assert!(resolve_workspace_path(&root, "/etc/passwd").is_err());
        assert!(resolve_workspace_path(&root, "safe_subdir/file.txt").is_ok());

        let (files, added, removed) =
            parse_git_numstat("12\t3\tsrc/main.rs\n5\t0\tREADME.md\n-\t-\tlogo.png\n");
        assert_eq!(files.len(), 3);
        assert_eq!(added, 17);
        assert_eq!(removed, 3);
        assert_eq!(files[0].path, "src/main.rs");
    }

    #[tokio::test]
    async fn mcp_stdio_client_handles_initialize_list_tools_and_call_tool() {
        let script = r#"
import json, sys
for line in sys.stdin:
    req = json.loads(line)
    rid = req["id"]
    method = req["method"]
    if method == "initialize":
        result = {"protocolVersion": "2024-11-05", "capabilities": {}}
    elif method == "tools/list":
        result = {"tools": [{"name": "list_projects"}]}
    elif method == "tools/call":
        result = {"structuredContent": [{"id": "p1", "title": "AI Stuido"}]}
    else:
        result = {}
    sys.stdout.write(json.dumps({"jsonrpc": "2.0", "id": rid, "result": result}) + "\n")
    sys.stdout.flush()
"#;
        let client = McpStdioClient::spawn("python3", &["-u", "-c", script], &HashMap::new())
            .await
            .expect("spawn mock mcp");
        let init = client.initialize().await.expect("initialize");
        assert_eq!(init["protocolVersion"], "2024-11-05");
        let tools = client.list_tools().await.expect("list_tools");
        assert_eq!(tools["tools"][0]["name"], "list_projects");

        let step = CascadeStep {
            param: "project".to_string(),
            title: "Project".to_string(),
            resolver_tool: "list_projects".to_string(),
            depends_on: None,
        };
        let opts = client
            .resolve_cascade_step(&step, &HashMap::new())
            .await
            .expect("resolve cascade");
        assert_eq!(opts.len(), 1);
        assert_eq!(opts[0].value, "p1");
        assert_eq!(opts[0].label, "AI Stuido");
    }

    #[test]
    fn usage_sqlite_reader_aggregates_real_generations_table() {
        let dir = std::env::temp_dir().join(format!(
            "kayriva_usage_test_{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        let db_path = dir.join("usage.sqlite");
        let conn = rusqlite::Connection::open(&db_path).unwrap();
        conn.execute_batch(
            "CREATE TABLE generations (
                id INTEGER PRIMARY KEY, created TEXT NOT NULL, model TEXT NOT NULL,
                source TEXT NOT NULL, input INTEGER NOT NULL, output INTEGER NOT NULL,
                cached INTEGER NOT NULL, exact INTEGER NOT NULL, seconds REAL NOT NULL,
                state TEXT NOT NULL
            );
            INSERT INTO generations(created,model,source,input,output,cached,exact,seconds,state)
            VALUES('2026-12-22T12:00:00','qwen3-80b','chat',120,300,0,1,2.5,'complete'),
                  ('2026-12-22T13:00:00','llama-70b','chat',80,100,0,1,1.2,'complete');",
        )
        .unwrap();
        drop(conn);

        let report = load_usage_report(&db_path, None);
        assert_eq!(report.input_tokens, 200);
        assert_eq!(report.output_tokens, 400);
        assert_eq!(report.total_tokens, 600);
        assert_eq!(report.requests, 2);
        assert_eq!(report.by_model.len(), 2);
        assert_eq!(report.by_model[0].model, "qwen3-80b");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn loads_real_extensions_catalog_json() {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../extensions/catalog.json");
        let entries = load_extension_catalog(&path).expect("load extensions/catalog.json");
        assert!(
            entries.len() >= 30,
            "expected >= 30 extensions, got {}",
            entries.len()
        );
        let fs = entries
            .iter()
            .find(|e| e.id == "filesystem")
            .expect("filesystem entry");
        assert!(!fs.publisher.is_empty());
        assert!(!fs.category.is_empty());
        assert!(!fs.permissions.is_empty());
    }

    #[test]
    fn usage_report_filters_by_since_iso_and_computes_speed_and_records_new_rows() {
        let dir = std::env::temp_dir().join(format!("kayriva_usage_w35_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let db_path = dir.join("usage.sqlite");

        record_usage_generation(&db_path, "2026-11-01T10:00:00", "old-model", "chat", 100, 200, 4.0, "complete").unwrap();
        record_usage_generation(&db_path, "2026-12-23T12:00:00", "/content/models/new-model.gguf", "chat", 50, 400, 8.0, "complete").unwrap();

        let report = load_usage_report(&db_path, Some("2026-12-20T00:00:00"));
        assert_eq!(report.requests, 1);
        assert_eq!(report.input_tokens, 50);
        assert_eq!(report.output_tokens, 400);
        assert!((report.avg_tok_per_sec - 50.0).abs() < 0.1);
        assert_eq!(report.recent.len(), 2);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn system_ram_telemetry_reads_non_zero_total_on_linux() {
        let (used_gb, total_gb) = read_system_memory_gb().expect("linux /proc/meminfo");
        assert!(total_gb > 0.0);
        assert!(used_gb >= 0.0 && used_gb <= total_gb);
    }

    #[test]
    fn local_hardware_probe_reports_real_ram_and_cpu_threads() {
        let hw = probe_local_hardware();
        assert!(!hw.is_remote);
        assert!(hw.ram_total_gb > 0.0);
        assert!(hw.cpu_threads >= 1);
    }

    #[test]
    fn remote_hardware_status_parses_colab_snapshot_and_slider_bounds() {
        let status = serde_json::json!({
            "label": "Colab A100",
            "gpu_name": "NVIDIA A100-SXM4-80GB",
            "vram_total_gb": 80.0,
            "vram_used_gb": 1.2,
            "vram_free_gb": 78.8,
            "ram_total_gb": 83.5,
            "ram_free_gb": 76.0,
            "cpu_threads": 12
        });
        let hw = parse_remote_hardware_status(&status, "Fallback");
        assert!(hw.is_remote);
        assert_eq!(hw.source_label, "Colab A100");
        assert_eq!(hw.gpu_name.as_deref(), Some("NVIDIA A100-SXM4-80GB"));
        let (max_ram, max_vram, max_threads) = hw.slider_bounds();
        assert_eq!(max_ram, 84.0);
        assert_eq!(max_vram, 80.0);
        assert_eq!(max_threads, 12.0);
    }

    #[test]
    fn hardware_model_fit_classifies_gpu_hybrid_cpu_and_tight() {
        let a100 = HardwareProfile {
            source_label: "A100".to_string(),
            is_remote: true,
            cpu_threads: 12,
            ram_total_gb: 84.0,
            ram_used_gb: 8.0,
            ram_free_gb: 76.0,
            gpu_name: Some("NVIDIA A100".to_string()),
            vram_total_gb: 80.0,
            vram_used_gb: 1.0,
            vram_free_gb: 79.0,
        };
        assert_eq!(a100.estimate_model_fit(16.0), "GPU uyumlu");
        assert_eq!(a100.estimate_model_fit(100.0), "GPU + RAM");
        assert_eq!(a100.estimate_model_fit(180.0), "Sınırda");

        let cpu_only = HardwareProfile {
            gpu_name: None,
            vram_total_gb: 0.0,
            ram_total_gb: 32.0,
            ..a100
        };
        assert_eq!(cpu_only.estimate_model_fit(12.0), "CPU + RAM");
        assert_eq!(cpu_only.estimate_model_fit(40.0), "Sınırda");
    }

    #[test]
    fn catalog_expansion_has_verified_sha256_and_rich_variants() {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../models/catalog.json");
        let models = load_catalog(&path).expect("load models/catalog.json");
        assert!(
            models.len() >= 500,
            "expected expanded catalog >= 500 models, got {}",
            models.len()
        );
        let mut ids = std::collections::HashSet::new();
        for m in &models {
            assert!(ids.insert(&m.id), "duplicate catalog id: {}", m.id);
            assert!(m.size_bytes > 0, "zero size_bytes on {}", m.id);
            let is_hex64 = |s: &str| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit());
            if !m.parts.is_empty() {
                assert!(
                    m.parts.iter().all(|p| is_hex64(&p.sha256)),
                    "invalid part sha256 on {}",
                    m.id
                );
            } else {
                assert!(is_hex64(&m.sha256), "invalid sha256 on {}", m.id);
            }
        }
    }

    #[test]
    fn discovers_skills_from_real_skill_md_frontmatter() {
        let dir = std::env::temp_dir().join(format!("kayriva_skills_w39_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let sdir = dir.join("ui-polish");
        std::fs::create_dir_all(&sdir).unwrap();
        std::fs::write(
            sdir.join("SKILL.md"),
            "---\nname: ui-polish\ndescription: \"Polishes dark mode UI and spacing.\"\n---\n# Body\n",
        )
        .unwrap();

        let skills = discover_local_skills(&[dir.clone()]);
        assert_eq!(skills.len(), 1);
        assert_eq!(skills[0].id, "ui-polish");
        assert_eq!(skills[0].description, "Polishes dark mode UI and spacing.");
        assert_eq!(skills[0].category, "Tasarım");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn parses_official_mcp_registry_json_into_extension_entries() {
        let payload = serde_json::json!({
            "servers": [
                {
                    "server": {
                        "name": "ac.colleague/meeting-polls",
                        "title": "Colleague Meeting Polls",
                        "description": "Create meeting polls.",
                        "websiteUrl": "https://colleague.ac/polls/",
                        "remotes": [{"type": "streamable-http", "url": "https://colleague.ac/polls/mcp"}]
                    }
                },
                {
                    "server": {
                        "name": "io.github.demo/sqlite-helper",
                        "title": "SQLite Helper",
                        "description": "Query local SQLite databases.",
                        "packages": [{"registryType": "npm", "identifier": "@demo/sqlite-mcp"}]
                    }
                }
            ]
        });
        let entries = parse_mcp_registry_response(&payload);
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].kind, "http");
        assert_eq!(entries[0].url, "https://colleague.ac/polls/mcp");
        assert_eq!(entries[1].kind, "npm");
        assert_eq!(entries[1].package, "@demo/sqlite-mcp");
    }

    #[tokio::test]
    async fn workspace_edit_text_file_replaces_exact_target_and_counts_diff() {
        let dir = std::env::temp_dir().join(format!("kayriva_edit_w39_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        write_text_file(&dir, "demo.rs", "fn main() {\n    old();\n}\n")
            .await
            .unwrap();

        let (path, added, removed) = edit_text_file(
            &dir,
            "demo.rs",
            "    old();",
            "    new_a();\n    new_b();",
        )
        .await
        .unwrap();
        assert!(path.ends_with("demo.rs"));
        assert_eq!(added, 2);
        assert_eq!(removed, 1);
        let after = read_text_file(&dir, "demo.rs", 1024).await.unwrap();
        assert!(after.contains("new_a();\n    new_b();"));
        assert!(edit_text_file(&dir, "../escape.rs", "a", "b").await.is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn mcp_trust_classifier_scores_curated_official_https_and_unverified() {
        let curated = ExtensionEntry {
            id: "filesystem".to_string(),
            name: "Filesystem".to_string(),
            publisher: "Model Context Protocol".to_string(),
            kind: "npm".to_string(),
            package: "@modelcontextprotocol/server-filesystem".to_string(),
            trust_origin: "curated".to_string(),
            official_verified: true,
            ..Default::default()
        };
        assert_eq!(assess_extension_trust(&curated).tier, TrustTier::Verified);

        let official = ExtensionEntry {
            id: "io.github.github/github-mcp-server".to_string(),
            name: "GitHub MCP".to_string(),
            publisher: "io.github.github".to_string(),
            kind: "http".to_string(),
            url: "https://mcp.github.com".to_string(),
            trust_origin: "registry".to_string(),
            official_verified: true,
            ..Default::default()
        };
        assert_eq!(assess_extension_trust(&official).tier, TrustTier::Official);

        let plain_http = ExtensionEntry {
            id: "demo-http".to_string(),
            name: "Insecure HTTP".to_string(),
            publisher: "unknown".to_string(),
            kind: "http".to_string(),
            url: "http://example.com/mcp".to_string(),
            trust_origin: "registry".to_string(),
            official_verified: false,
            ..Default::default()
        };
        assert_eq!(assess_extension_trust(&plain_http).tier, TrustTier::Caution);

        let community = ExtensionEntry {
            id: "community/helper".to_string(),
            name: "Helper".to_string(),
            publisher: "some-user".to_string(),
            kind: "npm".to_string(),
            package: "random-mcp-helper".to_string(),
            trust_origin: "registry".to_string(),
            official_verified: false,
            ..Default::default()
        };
        assert_eq!(assess_extension_trust(&community).tier, TrustTier::Community);
    }

    #[test]
    fn skill_trust_verifier_validates_sha256_against_skills_catalog() {
        use sha2::{Digest, Sha256};

        let dir = std::env::temp_dir().join(format!("kayriva_skill_trust_w40_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let md_path = dir.join("SKILL.md");
        let body = b"---\nname: demo-skill\ndescription: test\n---\nGuide body\n";
        std::fs::write(&md_path, body).unwrap();
        let real_hash = hex::encode(Sha256::digest(body));

        let skill = SkillEntry {
            id: "demo-skill".to_string(),
            name: "demo-skill".to_string(),
            description: "test".to_string(),
            category: "Genel".to_string(),
            source: "skills".to_string(),
            path: md_path.to_string_lossy().to_string(),
        };

        let mut matching = HashMap::new();
        matching.insert("demo-skill".to_string(), real_hash);
        assert_eq!(assess_skill_trust(&skill, &matching).tier, TrustTier::Verified);

        let mut mismatch = HashMap::new();
        mismatch.insert("demo-skill".to_string(), "0".repeat(64));
        assert_eq!(assess_skill_trust(&skill, &mismatch).tier, TrustTier::Caution);

        let empty = HashMap::new();
        assert_eq!(assess_skill_trust(&skill, &empty).tier, TrustTier::Community);

        let catalog_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../../extensions/skills/catalog.json");
        let loaded = load_verified_skill_hashes(&catalog_path);
        assert!(loaded.len() >= 4);
        assert!(loaded.contains_key("impeccable"));

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn extract_interactive_widgets_parses_quiz_flashcards_and_checklist_and_strips_fences() {
        let raw = r#"Harika bir konu! Aşağıdaki kartlarla çalışabilirsin:

```kayriva-quiz
{
  "title": "Fizik Mini Test",
  "topic": "Hareket",
  "difficulty": "Orta",
  "questions": [
    {
      "question": "F = m·a hangi yasadır?",
      "options": ["1. Yasa", "2. Yasa", "3. Yasa"],
      "correct_index": 1,
      "explanation": "Net kuvvet kütle ile ivmenin çarpımına eşittir."
    },
    {
      "question": "İvmenin birimi nedir?",
      "options": ["m/s", "m/s²"],
      "correct_index": 99,
      "explanation": "Hızın zamana göre değişimidir."
    }
  ]
}
```

```kayriva-flashcards
{
  "title": "Kavram Kartları",
  "cards": [
    {"front": "Hız", "back": "Birim zamandaki yer değiştirme", "hint": "Vektörel"},
    {"front": "Sürat", "back": "Birim zamanda alınan yol"}
  ]
}
```

```kayriva-checklist
{
  "title": "Tekrar Planı",
  "items": [
    {"text": "Tanımları oku", "done": true},
    {"text": "5 soru çöz"}
  ]
}
```

Başarılar!"#;
        let out = extract_interactive_widgets(raw);
        let quiz = out.quiz.expect("quiz should parse");
        assert_eq!(quiz.title, "Fizik Mini Test");
        assert_eq!(quiz.questions.len(), 2);
        assert_eq!(quiz.questions[0].correct_index, 1);
        assert_eq!(quiz.questions[1].correct_index, 1); // clamped to last option

        let fc = out.flashcards.expect("flashcards should parse");
        assert_eq!(fc.cards.len(), 2);
        assert_eq!(fc.cards[0].front, "Hız");

        let cl = out.checklist.expect("checklist should parse");
        assert_eq!(cl.items.len(), 2);
        assert!(cl.items[0].done);
        assert!(!cl.items[1].done);

        assert!(out.clean_markdown.contains("Harika bir konu!"));
        assert!(out.clean_markdown.contains("Başarılar!"));
        assert!(!out.clean_markdown.contains("kayriva-quiz"));
        assert!(!out.clean_markdown.contains("kayriva-flashcards"));
        assert!(!out.clean_markdown.contains("kayriva-checklist"));
    }

    #[test]
    fn build_quiz_prompt_includes_topic_count_difficulty_and_fence_contract() {
        let p = build_quiz_prompt("Newton Yasaları", 5, "Zor", Some("2. yasa"));
        assert!(p.contains("Newton Yasaları"));
        assert!(p.contains("5"));
        assert!(p.contains("Zor"));
        assert!(p.contains("2. yasa"));
        assert!(p.contains("kayriva-quiz"));
    }

    #[test]
    fn workflow_system_instruction_covers_all_default_slash_modes() {
        let modes = [
            "goal", "grill-me", "boost", "compact", "teamwork", "learn", "browser", "swarm",
        ];
        let mut seen = std::collections::HashSet::new();
        for mode in modes {
            let txt = workflow_system_instruction(mode).expect("mode should have guidance");
            assert!(!txt.trim().is_empty());
            assert!(seen.insert(txt), "guidance should be distinct for {mode}");
        }
        assert!(workflow_system_instruction("unknown-mode").is_none());
    }

    #[test]
    fn settings_defaults_desktop_notifications_true_and_roundtrips() {
        assert!(Settings::default().desktop_notifications);
        let from_empty: Settings = serde_json::from_str("{}").unwrap();
        assert!(from_empty.desktop_notifications);
        let from_false: Settings =
            serde_json::from_str(r#"{"desktop_notifications": false}"#).unwrap();
        assert!(!from_false.desktop_notifications);
    }

    #[test]
    fn extract_interactive_widgets_parses_mindmap_and_quiz_hint() {
        let raw = r#"Kavramları görselleştirdim:
```kayriva-mindmap
{
  "title": "Hücre Yapısı",
  "root": "Hücre",
  "branches": [
    {"label": "Organeller", "note": "Temel işlev birimleri", "children": ["Mitokondri", "Ribozom"]},
    {"label": "Zarsı Yapılar", "children": ["Hücre Zarı"]}
  ]
}
```
```kayriva-quiz
{
  "title": "Hücre Testi",
  "questions": [
    {"question": "Enerji santrali?", "options": ["Mitokondri", "Koful"], "correct_index": 0, "hint": "ATP üretir."}
  ]
}
```"#;
        let out = extract_interactive_widgets(raw);
        let mm = out.mindmap.expect("mindmap should parse");
        assert_eq!(mm.root, "Hücre");
        assert_eq!(mm.branches.len(), 2);
        assert_eq!(mm.branches[0].children.len(), 2);
        let quiz = out.quiz.expect("quiz should parse");
        assert_eq!(quiz.questions[0].hint, "ATP üretir.");
        assert!(!out.clean_markdown.contains("kayriva-mindmap"));
    }

    #[tokio::test]
    async fn run_parallel_subagents_executes_concurrent_workers_and_tracks_registry() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        tokio::spawn(async move {
            for _ in 0..3 {
                if let Ok((mut socket, _)) = listener.accept().await {
                    let mut buf = [0u8; 4096];
                    let n = socket.read(&mut buf).await.unwrap_or(0);
                    let req = String::from_utf8_lossy(&buf[..n]);
                    let reply = if req.contains("Araştırmacı") {
                        "bulgu-arastirma"
                    } else if req.contains("Mimar") {
                        "bulgu-mimar"
                    } else {
                        "bulgu-denetci"
                    };
                    let body = serde_json::json!({
                        "choices": [{"message": {"content": reply}}]
                    })
                    .to_string();
                    let resp = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                        body.len()
                    );
                    let _ = socket.write_all(resp.as_bytes()).await;
                }
            }
        });

        let client = reqwest::Client::new();
        let reg = TaskRegistry::new();
        let specs = vec![
            SubagentSpec {
                id: "s1".into(),
                role: "Araştırmacı".into(),
                system_prompt: "Araştırmacı".into(),
                user_prompt: "soru".into(),
                ..Default::default()
            },
            SubagentSpec {
                id: "s2".into(),
                role: "Mimar".into(),
                system_prompt: "Mimar".into(),
                user_prompt: "soru".into(),
                ..Default::default()
            },
            SubagentSpec {
                id: "s3".into(),
                role: "Denetçi".into(),
                system_prompt: "Denetçi".into(),
                user_prompt: "soru".into(),
                ..Default::default()
            },
        ];
        let results = run_parallel_subagents(
            &client,
            &format!("http://{addr}/v1"),
            "",
            "test-model",
            specs,
            Some(&reg),
        )
        .await;
        assert_eq!(results.len(), 3);
        assert!(results.iter().all(|r| r.ok));
        assert_eq!(results[0].output, "bulgu-arastirma");
        assert_eq!(results[1].output, "bulgu-mimar");
        assert_eq!(results[2].output, "bulgu-denetci");
        let list = reg.list().await;
        assert_eq!(list.len(), 3);
        assert!(list
            .iter()
            .all(|t| t.state == TaskState::Completed && t.kind == TaskKind::Subagent));
    }

    #[test]
    fn workspace_checkpoint_captures_and_restores_modified_and_created_files() {
        let dir = std::env::temp_dir().join(format!("kayriva_cp_w44_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("a.txt"), "v1").unwrap();

        let cp = capture_workspace_checkpoint(&dir, "edit round", &["a.txt", "b_new.txt"]);
        std::fs::write(dir.join("a.txt"), "v2").unwrap();
        std::fs::write(dir.join("b_new.txt"), "new").unwrap();

        let restored = restore_workspace_checkpoint(&dir, &cp).unwrap();
        assert_eq!(restored, 2);
        assert_eq!(std::fs::read_to_string(dir.join("a.txt")).unwrap(), "v1");
        assert!(!dir.join("b_new.txt").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn history_store_sm2_spaced_repetition_and_quiz_analytics_roundtrip() {
        let store = HistoryStore::open_in_memory().unwrap();
        store
            .record_srs_review("Hız", "Yer değiştirme / zaman", "Vektörel", false, 1000)
            .unwrap();
        assert_eq!(store.list_due_srs_cards(1000).unwrap().len(), 1);

        store
            .record_srs_review("Hız", "Yer değiştirme / zaman", "Vektörel", true, 1000)
            .unwrap();
        assert_eq!(store.list_due_srs_cards(1000).unwrap().len(), 0);
        assert_eq!(store.list_due_srs_cards(1000 + 2 * 86_400).unwrap().len(), 1);

        store.record_quiz_result("Fizik", 3, 5, 1000).unwrap();
        store.record_quiz_result("Tarih", 5, 5, 1010).unwrap();
        let stats = store.quiz_analytics_summary(1020).unwrap();
        assert_eq!(stats.total_quizzes, 2);
        assert_eq!(stats.avg_percent, 80);
        assert_eq!(stats.weakest_topic.as_deref(), Some("Fizik"));
    }

    #[tokio::test]
    async fn run_parallel_subagents_routes_workers_to_distinct_per_spec_servers() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        async fn mock_server(reply: &'static str) -> String {
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
            let addr = listener.local_addr().unwrap();
            tokio::spawn(async move {
                if let Ok((mut sock, _)) = listener.accept().await {
                    let mut buf = [0u8; 4096];
                    let _ = sock.read(&mut buf).await;
                    let body = serde_json::json!({
                        "choices": [{"message": {"content": reply}}]
                    })
                    .to_string();
                    let resp = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                        body.len()
                    );
                    let _ = sock.write_all(resp.as_bytes()).await;
                }
            });
            format!("http://{addr}/v1")
        }

        let srv_a = mock_server("from-gpu-A").await;
        let srv_b = mock_server("from-gpu-B").await;
        let client = reqwest::Client::new();
        let specs = vec![
            SubagentSpec {
                id: "w1".into(),
                role: "Araştırmacı".into(),
                system_prompt: "sys".into(),
                user_prompt: "u".into(),
                base_url: Some(srv_a),
                api_key: None,
                model: Some("m-a".into()),
                server_label: Some("GPU-A".into()),
            },
            SubagentSpec {
                id: "w2".into(),
                role: "Denetçi".into(),
                system_prompt: "sys".into(),
                user_prompt: "u".into(),
                base_url: Some(srv_b),
                api_key: None,
                model: Some("m-b".into()),
                server_label: Some("GPU-B".into()),
            },
        ];
        let out = run_parallel_subagents(&client, "http://127.0.0.1:1/v1", "", "m", specs, None).await;
        assert_eq!(out.len(), 2);
        assert!(out[0].ok && out[1].ok);
        assert_eq!(out[0].output, "from-gpu-A");
        assert_eq!(out[1].output, "from-gpu-B");
        assert_eq!(out[0].server_label, "GPU-A");
        assert_eq!(out[1].server_label, "GPU-B");
    }

    #[test]
    fn embedded_pdf_extractor_reads_uncompressed_and_flate_compressed_pdf_streams() {
        let mut pdf1 = Vec::new();
        pdf1.extend_from_slice(b"%PDF-1.4\n1 0 obj\n<< /Length 36 >>\nstream\nBT /F1 12 Tf (Hello Kayriva PDF) Tj ET\nendstream\nendobj\n%%EOF\n");
        let txt1 = extract_pdf_text_embedded(&pdf1).expect("uncompressed pdf should parse");
        assert!(txt1.contains("Hello Kayriva PDF"), "got: {txt1}");

        use std::io::Write;
        let raw_stream = b"BT [(Newton ) -10 (Yasasi)] TJ ET";
        let mut enc = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
        enc.write_all(raw_stream).unwrap();
        let compressed = enc.finish().unwrap();
        let mut pdf2 = Vec::new();
        pdf2.extend_from_slice(b"%PDF-1.4\n1 0 obj\n<< /Filter /FlateDecode >>\nstream\n");
        pdf2.extend_from_slice(&compressed);
        pdf2.extend_from_slice(b"\nendstream\nendobj\n%%EOF\n");
        let txt2 = extract_pdf_text_embedded(&pdf2).expect("flate pdf should parse");
        assert!(txt2.contains("Newton Yasasi"), "got: {txt2}");
    }

    #[test]
    fn checkpoints_persist_to_disk_and_reload_cleanly() {
        let dir = std::env::temp_dir().join(format!("kayriva_cp_persist_w45_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let path = dir.join("checkpoints.json");
        assert!(load_checkpoints(&path).is_empty());

        let cps = vec![
            WorkspaceCheckpoint {
                id: "cp1".into(),
                label: "Tur 1".into(),
                files: vec![FileSnapshot {
                    rel_path: "a.rs".into(),
                    existed: true,
                    previous_content: Some("fn main() {}".into()),
                }],
            },
            WorkspaceCheckpoint {
                id: "cp2".into(),
                label: "Tur 2".into(),
                files: vec![FileSnapshot {
                    rel_path: "new.rs".into(),
                    existed: false,
                    previous_content: None,
                }],
            },
        ];
        save_checkpoints(&path, &cps).unwrap();
        let loaded = load_checkpoints(&path);
        assert_eq!(loaded, cps);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn export_srs_to_anki_tsv_formats_cards_and_escapes_tabs_and_newlines() {
        let cards = vec![
            SrsCard {
                id: "1".into(),
                front: "Hız\tformülü".into(),
                back: "x = v * t\n(sabit hız)".into(),
                hint: "Fizik".into(),
                ease: 2.5,
                interval_days: 1,
                reps: 1,
                due_unix: 0,
            },
            SrsCard {
                id: "2".into(),
                front: "ATP".into(),
                back: "Enerji molekülü".into(),
                hint: "".into(),
                ease: 2.5,
                interval_days: 1,
                reps: 1,
                due_unix: 0,
            },
        ];
        let tsv = export_srs_to_anki_tsv(&cards);
        let lines: Vec<&str> = tsv.lines().collect();
        assert_eq!(lines.len(), 2);
        for line in &lines {
            assert_eq!(line.split('\t').count(), 3, "expected 3 columns: {line}");
        }
        assert!(lines[0].contains("Hız formülü"));
        assert!(lines[0].contains("x = v * t<br>(sabit hız)"));
    }

    #[test]
    fn embedded_pdf_extractor_decodes_tounicode_cmap_bfchar_and_bfrange() {
        let mut pdf = Vec::new();
        pdf.extend_from_slice(
            b"%PDF-1.4\n\
              1 0 obj\n<< /Length 100 >>\nstream\n\
              /CIDInit /ProcSet findresource begin\n\
              2 beginbfchar\n<0001> <011F>\n<0002> <015F>\nendbfchar\n\
              1 beginbfrange\n<0010> <0011> <0041>\nendbfrange\n\
              end\nendstream\nendobj\n\
              2 0 obj\n<< /Length 40 >>\nstream\n\
              BT /F1 12 Tf <0010000100020011> Tj ET\n\
              endstream\nendobj\n%%EOF\n",
        );
        let txt = extract_pdf_text_embedded(&pdf).expect("tounicode pdf should decode");
        assert!(txt.contains("AğşB"), "expected AğşB, got: {txt}");
    }

    #[test]
    fn import_srs_from_tsv_parses_cards_restores_newlines_and_marks_due() {
        let store = HistoryStore::open_in_memory().unwrap();
        let raw = "# yorum\nHız\tx = v*t<br>(sabit)\tFizik\n\nATP\tEnerji\n";
        let count = store.import_srs_from_tsv(raw, 1000).unwrap();
        assert_eq!(count, 2);
        let due = store.list_due_srs_cards(1000).unwrap();
        assert_eq!(due.len(), 2);
        let hiz = due.iter().find(|c| c.front == "Hız").expect("Hız card");
        assert_eq!(hiz.back, "x = v*t\n(sabit)");
        assert_eq!(hiz.hint, "Fizik");
    }

    #[test]
    fn export_study_sheet_markdown_combines_notes_analytics_and_cards() {
        let cards = vec![SrsCard {
            id: "1".into(),
            front: "Newton".into(),
            back: "F = m·a".into(),
            hint: "2. yasa".into(),
            ease: 2.5,
            interval_days: 1,
            reps: 1,
            due_unix: 0,
        }];
        let stats = QuizAnalytics {
            total_quizzes: 2,
            avg_percent: 85,
            weakest_topic: Some("Hareket".into()),
            due_srs_count: 1,
        };
        let md = export_study_sheet_markdown("Fizik Özeti", "Net kuvvet ivme üretir.", &cards, &stats);
        assert!(md.contains("# Fizik Özeti"));
        assert!(md.contains("Net kuvvet ivme üretir."));
        assert!(md.contains("| Kavram | Açıklama | İpucu |"));
        assert!(md.contains("Newton"));
        assert!(md.contains("%85"));
    }

    #[test]
    fn git_worktree_creates_isolated_branch_and_cleans_up() {
        let base = std::env::temp_dir().join(format!("kayriva_wt_w46_{}", std::process::id()));
        let repo = base.join("repo");
        let wt = base.join("wt-swarm");
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&repo).unwrap();
        std::fs::write(repo.join("README.md"), "# demo\n").unwrap();
        let status = |args: &[&str]| {
            std::process::Command::new("git")
                .arg("-C")
                .arg(&repo)
                .args(args)
                .status()
                .unwrap()
                .success()
        };
        assert!(status(&["init"]));
        assert!(status(&["add", "README.md"]));
        assert!(status(&[
            "-c",
            "user.name=Kayriva",
            "-c",
            "user.email=test@kayriva.local",
            "commit",
            "-m",
            "init",
        ]));

        create_git_worktree(&repo, "swarm-test", &wt).expect("worktree should create");
        assert!(wt.join("README.md").exists());
        remove_git_worktree(&repo, &wt).expect("worktree should remove");
        assert!(!wt.exists());
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn history_store_prompt_templates_crud_roundtrip() {
        let store = HistoryStore::open_in_memory().unwrap();
        assert!(store.list_prompts().unwrap().is_empty());

        let saved: PromptTemplate = store
            .save_prompt("Özet şablonu", "Kısa ve maddeli özetle.")
            .expect("save_prompt should succeed");
        assert_eq!(saved.title, "Özet şablonu");
        assert_eq!(saved.content, "Kısa ve maddeli özetle.");

        let listed = store.list_prompts().unwrap();
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0], saved);

        store.delete_prompt(&saved.id).unwrap();
        assert!(store.list_prompts().unwrap().is_empty());
    }

    #[test]
    fn extract_source_text_reports_honest_ocr_hint_for_image_only_pdf() {
        let path = std::env::temp_dir().join(format!(
            "kayriva_empty_pdf_w47_{}.pdf",
            std::process::id()
        ));
        std::fs::write(&path, b"%PDF-1.4\n%%EOF\n").unwrap();
        let res = extract_source_text(&path);
        let _ = std::fs::remove_file(&path);
        let err = res.expect_err("image-only/empty PDF must return OCR hint error");
        let lower = err.to_lowercase();
        assert!(
            lower.contains("taranmış") || lower.contains("ocr"),
            "unexpected error message: {err}"
        );
    }

    #[test]
    fn export_git_patch_returns_unified_diff_for_modified_tracked_file() {
        let base = std::env::temp_dir().join(format!("kayriva_patch_w48_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        std::fs::write(base.join("a.txt"), "hello\n").unwrap();
        let run = |args: &[&str]| {
            std::process::Command::new("git")
                .arg("-C")
                .arg(&base)
                .args(args)
                .status()
                .unwrap()
                .success()
        };
        assert!(run(&["init"]));
        assert!(run(&["add", "a.txt"]));
        assert!(run(&[
            "-c",
            "user.name=Kayriva",
            "-c",
            "user.email=test@kayriva.local",
            "commit",
            "-m",
            "init",
        ]));
        std::fs::write(base.join("a.txt"), "hello\nworld\n").unwrap();

        let patch = export_git_patch(&base).expect("export_git_patch should succeed");
        let _ = std::fs::remove_dir_all(&base);
        assert!(patch.contains("diff --git"));
        assert!(patch.contains("+world"));
    }

    #[test]
    fn export_chat_markdown_and_html_escape_and_mark_pinned() {
        let msgs = vec![
            ("user".to_string(), "Merhaba".to_string(), false),
            (
                "assistant".to_string(),
                "Güvenli çıktı <script>alert(1)</script>".to_string(),
                true,
            ),
        ];
        let md = export_chat_markdown("Demo Sohbet", &msgs);
        assert!(md.contains("# Demo Sohbet"));
        assert!(md.contains("📌"));
        assert!(md.contains("Güvenli çıktı"));

        let html = export_chat_html("Demo Sohbet", &msgs);
        assert!(html.contains("<!DOCTYPE html>"));
        assert!(html.contains("&lt;script&gt;alert(1)&lt;/script&gt;"));
        assert!(!html.contains("<script>alert(1)</script>"));
    }

    #[test]
    fn notebook_tag_extraction_and_section_filtering_work() {
        let content = "### Fizik #fizik #sınav\nF=ma\n\n### Kimya #kimya\nH2O";
        let tags = extract_notebook_tags(content);
        assert_eq!(tags, vec!["#fizik", "#kimya", "#sınav"]);

        let filtered = filter_notebook_sections(content, "#fizik");
        assert!(filtered.contains("Fizik"));
        assert!(!filtered.contains("Kimya"));
    }

    #[test]
    fn history_store_notebooks_sections_and_linked_chats_roundtrip() {
        let store = HistoryStore::open_in_memory().unwrap();
        let nb: NotebookRecord = store
            .create_notebook("Kuantum Fizik")
            .expect("create_notebook should succeed");
        assert_eq!(nb.title, "Kuantum Fizik");
        assert_eq!(store.list_notebooks().unwrap().len(), 1);

        let sec: NotebookSection = store
            .add_notebook_section(
                &nb.id,
                "Dalga Fonksiyonu",
                "Kavram",
                "#fizik #kuantum",
                "Olasılık genliğini tanımlar.",
                "Psi(x,t) mutlak karesi olasılık yoğunluğunu verir.",
                "Sohbet",
                1_700_000_000,
            )
            .expect("add_notebook_section should succeed");
        assert_eq!(store.list_notebook_sections(&nb.id).unwrap().len(), 1);

        let chat_id = store
            .create_chat_in_notebook("Schrödinger sorusu", None, Some(&nb.id))
            .expect("create_chat_in_notebook should succeed");
        let chats = store.list_chats().unwrap();
        let linked = chats.iter().find(|c| c.id == chat_id).expect("linked chat");
        assert_eq!(linked.notebook_id.as_deref(), Some(nb.id.as_str()));

        store.delete_notebook_section(&sec.id).unwrap();
        assert!(store.list_notebook_sections(&nb.id).unwrap().is_empty());

        store.delete_notebook(&nb.id).unwrap();
        assert!(store.list_notebooks().unwrap().is_empty());
    }

    #[test]
    fn extract_interactive_widgets_parses_kayriva_note_section_and_auto_fallback() {
        let reply = "Kısa açıklama.\n\n```kayriva-note-section\n\
            {\"title\":\"Fourier Dönüşümü\",\"category\":\"Araştırma\",\"tags\":[\"#sinyal\",\"#matematik\"],\
            \"summary\":\"Zaman alanını frekans alanına taşır.\",\"content\":\"Sürekli ve ayrık biçimleri vardır.\"}\n\
            ```\n";
        let extracted = extract_interactive_widgets(reply);
        assert!(!extracted.clean_markdown.contains("kayriva-note-section"));
        assert_eq!(extracted.note_sections.len(), 1);
        assert_eq!(extracted.note_sections[0].title, "Fourier Dönüşümü");
        assert_eq!(extracted.note_sections[0].category, "Araştırma");

        let plain = "# Yapay Sinir Ağları\n\n\
            Yapay sinir ağları katmanlı doğrusal olmayan dönüşümlerle örüntü öğrenir. \
            Geri yayılım algoritması kayıp gradyanlarını her ağırlığa dağıtarak optimizasyon yapar.";
        let auto = auto_section_from_reply("Sinir ağları nedir?", plain)
            .expect("substantive reply should produce fallback section");
        assert_eq!(auto.title, "Yapay Sinir Ağları");
        assert_eq!(auto.category, "Araştırma");
    }

    #[test]
    fn history_store_rename_notebook_updates_title() {
        let store = HistoryStore::open_in_memory().unwrap();
        let nb = store.create_notebook("Eski").unwrap();
        store.rename_notebook(&nb.id, "Yeni Başlık").unwrap();
        assert_eq!(store.list_notebooks().unwrap()[0].title, "Yeni Başlık");
    }

    #[test]
    fn web_search_parses_duckduckgo_html_and_rejects_private_urls() {
        let html = r#"
            <div class="result">
              <a class="result__a" href="//duckduckgo.com/l/?uddg=https%3A%2F%2Frust-lang.org%2F&amp;rut=abc">Rust &amp; Friends</a>
              <a class="result__snippet">A fast &amp; reliable language.</a>
            </div>
            <div class="result">
              <a class="result__a" href="http://127.0.0.1:8080/secret">Internal</a>
              <a class="result__snippet">Should be rejected.</a>
            </div>
        "#;
        let parsed = parse_duckduckgo_html(html);
        assert_eq!(parsed.len(), 1);
        assert_eq!(parsed[0].url, "https://rust-lang.org/");
        assert_eq!(parsed[0].title, "Rust & Friends");
        assert!(parsed[0].snippet.contains("reliable"));
        assert!(!is_public_web_url("http://127.0.0.1:8000/v1"));
        assert!(!is_public_web_url("http://192.168.1.5/admin"));
        assert!(is_public_web_url("https://doc.rust-lang.org/book/"));
    }

    #[test]
    fn local_engine_command_applies_memory_and_speed_settings() {
        let mut settings = Settings::default();
        settings.context = 8192;
        settings.threads = 6;
        settings.acceleration = "cpu".to_string();
        settings.kv_cache = "q8_0".to_string();
        settings.memory_profile = "low_memory".to_string();
        let args = build_llama_server_args(
            Path::new("/tmp/model.gguf"),
            "127.0.0.1",
            18080,
            "sk-test",
            &settings,
        );
        assert!(args.windows(2).any(|w| w == ["--ctx-size", "8192"]));
        assert!(args.windows(2).any(|w| w == ["--threads", "6"]));
        assert!(args.windows(2).any(|w| w == ["--n-gpu-layers", "0"]));
        assert!(args.windows(2).any(|w| w == ["--cache-type-k", "q8_0"]));
        assert!(args.windows(2).any(|w| w == ["--device", "none"]));
        assert!(args.windows(2).any(|w| w == ["--batch-size", "128"]));

        // Hybrid auto mode must fill GPU VRAM first with --fit on
        let mut gpu_settings = Settings::default();
        gpu_settings.acceleration = "hybrid".to_string();
        gpu_settings.gpu_layers = -1;
        let gpu_args = build_llama_server_args(
            Path::new("/tmp/model.gguf"),
            "127.0.0.1",
            18080,
            "sk-test",
            &gpu_settings,
        );
        assert!(gpu_args.windows(2).any(|w| w == ["--n-gpu-layers", "auto"]));
        assert!(gpu_args.windows(2).any(|w| w == ["--fit", "on"]));
        assert!(gpu_args.windows(2).any(|w| w == ["--fit-target", "256"]));
    }

    #[test]
    fn local_engine_manifest_contains_pinned_linux_and_windows_packages() {
        let pkg = lookup_engine_package("windows", "x86_64", "cpu")
            .expect("windows x86_64 cpu package pinned");
        assert_eq!(pkg.version, "b11412");
        assert_eq!(pkg.sha256.len(), 64);
        assert!(lookup_engine_package("linux", "x86_64", "vulkan").is_some());
    }

    #[test]
    fn updater_semver_orders_prereleases_and_selects_platform_assets() {
        let v_beta2 = parse_semver("v2.0.0-beta.2").unwrap();
        let v_beta10 = parse_semver("2.0.0-beta.10").unwrap();
        let v_stable = parse_semver("2.0.0").unwrap();
        assert!(v_beta2 < v_beta10);
        assert!(v_beta10 < v_stable);
        assert!(parse_semver("not-a-version").is_none());

        let assets = vec![
            UpdateAsset {
                name: "Kayriva-2.0.0-x86_64.AppImage".into(),
                url: "https://github.com/sayrias/Kayriva/releases/download/v2.0.0/Kayriva-2.0.0-x86_64.AppImage".into(),
                size: 100,
            },
            UpdateAsset {
                name: "Kayriva-2.0.0-x86_64-portable.exe".into(),
                url: "https://github.com/sayrias/Kayriva/releases/download/v2.0.0/Kayriva-2.0.0-x86_64-portable.exe".into(),
                size: 200,
            },
            UpdateAsset {
                name: "Kayriva-2.0.0-x64-Setup.exe".into(),
                url: "https://github.com/sayrias/Kayriva/releases/download/v2.0.0/Kayriva-2.0.0-x64-Setup.exe".into(),
                size: 150,
            },
        ];
        assert_eq!(
            select_platform_asset(&assets, "linux", "x86_64", false).unwrap().name,
            "Kayriva-2.0.0-x86_64.AppImage"
        );
        assert_eq!(
            select_platform_asset(&assets, "windows", "x86_64", true).unwrap().name,
            "Kayriva-2.0.0-x86_64-portable.exe"
        );
        assert_eq!(
            select_platform_asset(&assets, "windows", "x86_64", false).unwrap().name,
            "Kayriva-2.0.0-x64-Setup.exe"
        );
        assert_eq!(
            parse_sha256sums_for(
                "abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789  Kayriva-2.0.0-x86_64.AppImage\n",
                "Kayriva-2.0.0-x86_64.AppImage"
            ),
            Some("abcdef0123456789abcdef0123456789abcdef0123456789abcdef0123456789".to_string())
        );
    }

    #[test]
    fn web_search_extract_readable_html_strips_scripts_and_nav() {
        let html = "<html><head><script>var bad=1;</script><style>.x{color:red}</style></head>\
            <body><nav>Menu</nav><h1>Rust Async</h1><p>Tokio &amp; futures make I/O fast.</p>\
            <footer>Copyright</footer></body></html>";
        let txt = extract_readable_html_text(html, 500);
        assert!(txt.contains("Rust Async"));
        assert!(txt.contains("Tokio & futures"));
        assert!(!txt.contains("var bad"));
        assert!(!txt.contains("Menu"));
        assert!(!txt.contains("Copyright"));
    }

    #[test]
    fn attachments_loads_text_and_image_data_url_with_base64() {
        let dir = std::env::temp_dir().join(format!("kayriva_att_test_{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let txt_path = dir.join("note.md");
        std::fs::write(&txt_path, "# Hello\nAttachment body").unwrap();
        let txt_att = load_chat_attachment(&txt_path).unwrap();
        assert_eq!(txt_att.kind, AttachmentKind::Text);
        assert!(txt_att.extracted_text.unwrap().contains("Attachment body"));

        let img_path = dir.join("pixel.png");
        let png_bytes = [0x89u8, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0x00, 0x00];
        std::fs::write(&img_path, png_bytes).unwrap();
        let img_att = load_chat_attachment(&img_path).unwrap();
        assert_eq!(img_att.kind, AttachmentKind::Image);
        assert!(img_att.data_url.unwrap().starts_with("data:image/png;base64,"));

        assert_eq!(encode_base64(b"Man"), "TWFu");
        assert_eq!(encode_base64(b"Ma"), "TWE=");
        assert_eq!(encode_base64(b"M"), "TQ==");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn office_xml_extractor_reads_docx_and_blocks_doctype_xxe() {
        let xml = r#"<w:document><w:body><w:p><w:r><w:t>Merhaba</w:t></w:r><w:r><w:t> Kayriva</w:t></w:r></w:p></w:body></w:document>"#;
        let text = extract_office_xml_text(xml, false, &[]).unwrap();
        assert!(text.contains("Merhaba"));
        assert!(text.contains("Kayriva"));

        let xxe = r#"<!DOCTYPE foo [<!ENTITY xxe SYSTEM "file:///etc/passwd">]><w:t>&xxe;</w:t>"#;
        assert!(extract_office_xml_text(xxe, false, &[]).is_err());
    }

    #[test]
    fn hf_catalog_parser_extracts_verified_gguf_variants_from_api_json() {
        let api_json = serde_json::json!({
            "id": "example/Demo-7B-GGUF",
            "sha": "abc123def456",
            "cardData": {"license": "apache-2.0"},
            "siblings": [
                {
                    "rfilename": "Demo-7B-Q4_K_M.gguf",
                    "size": 4_500_000_000u64,
                    "lfs": {
                        "sha256": "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
                        "size": 4_500_000_000u64
                    }
                },
                {
                    "rfilename": "README.md",
                    "size": 1200
                }
            ]
        });
        let found = parse_hf_gguf_variants("example/Demo-7B-GGUF", &api_json);
        assert_eq!(found.len(), 1);
        assert_eq!(found[0].filename, "Demo-7B-Q4_K_M.gguf");
        assert_eq!(found[0].revision, "abc123def456");
        assert_eq!(found[0].license, "apache-2.0");
        assert_eq!(found[0].sha256.len(), 64);
    }

    #[test]
    fn web_search_skips_greetings_and_parses_wikipedia_json() {
        assert!(should_skip_web_search("sa"));
        assert!(should_skip_web_search("Merhaba!"));
        assert!(should_skip_web_search("hi"));
        assert!(!should_skip_web_search("Rust async runtime comparison"));

        let val = serde_json::json!({
            "query": {
                "search": [{
                    "title": "Rust (programlama dili)",
                    "snippet": "<span>Rust</span> hızlı bir sistem dilidir."
                }]
            }
        });
        let parsed = parse_wikipedia_search_json("tr", &val);
        assert_eq!(parsed.len(), 1);
        assert_eq!(
            parsed[0].url,
            "https://tr.wikipedia.org/wiki/Rust_(programlama_dili)"
        );
        assert!(parsed[0].snippet.contains("hızlı"));
    }

    #[test]
    fn web_search_providers_parse_brave_tavily_and_key_requirements() {
        assert!(!search_provider_needs_key("auto"));
        assert!(!search_provider_needs_key("duckduckgo"));
        assert!(!search_provider_needs_key("wikipedia"));
        assert!(!search_provider_needs_key("searxng"));
        assert!(search_provider_needs_key("brave"));
        assert!(search_provider_needs_key("tavily"));

        let brave = serde_json::json!({
            "web": {
                "results": [{
                    "title": "Rust Lang",
                    "url": "https://www.rust-lang.org/",
                    "description": "Empowering everyone."
                }]
            }
        });
        let b_res = parse_brave_search_json(&brave);
        assert_eq!(b_res.len(), 1);
        assert_eq!(b_res[0].title, "Rust Lang");

        let tavily = serde_json::json!({
            "results": [{
                "title": "Iced GUI",
                "url": "https://iced.rs/",
                "content": "Cross-platform GUI library."
            }]
        });
        let t_res = parse_tavily_search_json(&tavily);
        assert_eq!(t_res.len(), 1);
        assert_eq!(t_res[0].url, "https://iced.rs/");
    }

    #[test]
    fn updater_classifies_self_apply_package_modes() {
        assert_eq!(
            classify_update_package(Path::new("Kayriva-2.0.0-beta.3-x64-Setup.exe")),
            UpdateApplyMode::WindowsInstaller
        );
        assert_eq!(
            classify_update_package(Path::new("Kayriva-2.0.0-beta.3-x86_64-portable.exe")),
            UpdateApplyMode::WindowsPortable
        );
        assert_eq!(
            classify_update_package(Path::new("Kayriva-2.0.0-beta.3-x86_64.AppImage")),
            UpdateApplyMode::LinuxAppImage
        );
        assert_eq!(
            classify_update_package(Path::new("kayriva_2.0.0~beta.3_amd64.deb")),
            UpdateApplyMode::ManualPackage
        );
    }

    #[test]
    fn page_fetch_rate_limiter_enforces_10_per_30s_and_auto_limit() {
        assert_eq!(resolve_page_fetch_limit(0, 15), 10);
        assert_eq!(resolve_page_fetch_limit(0, 4), 4);
        assert_eq!(resolve_page_fetch_limit(2, 6), 2);
        let base = std::time::Instant::now();
        let mut ts = Vec::new();
        for i in 0..10 {
            assert!(allow_page_fetch(&mut ts, base + std::time::Duration::from_millis(i)));
        }
        assert!(!allow_page_fetch(&mut ts, base + std::time::Duration::from_secs(5)));
        assert!(allow_page_fetch(&mut ts, base + std::time::Duration::from_secs(31)));
    }

    #[test]
    fn contextual_search_resolves_numbered_option_from_previous_reply() {
        let prev = "Hangisini inceleyelim?\n\
                    1. **31 (Sayı)**: Matematiksel özellikleri\n\
                    2. **31 (Tarih)**: Miladi takvim\n\
                    3. **31 (Takvimler)**: Farklı takvimler\n\
                    4. **31 Mart Vakası**: Osmanlı tarihindeki olaylar.\n";
        assert_eq!(resolve_contextual_search_query("4.", Some(prev)), "31 Mart Vakası");
        assert_eq!(resolve_contextual_search_query("4)", Some(prev)), "31 Mart Vakası");
        assert_eq!(resolve_contextual_search_query("seçenek 1", Some(prev)), "31 (Sayı)");
        assert_eq!(resolve_contextual_search_query("Rust async", Some(prev)), "Rust async");
    }

    #[test]
    fn catalog_deserializes_mmproj_for_vision_models() {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../../models/catalog.json");
        let models = load_catalog(path).expect("catalog.json");
        let vision = models
            .iter()
            .find(|m| m.mmproj.is_some())
            .expect("at least one vision model with mmproj");
        let mm = vision.mmproj.as_ref().unwrap();
        assert!(!mm.filename.is_empty());
        assert!(mm.size_bytes > 0);
    }

    #[test]
    fn html_extractor_strips_wikipedia_json_and_boilerplate() {
        let html = "<html><body>\
            <div>İçeriğe atla</div>\
            <div>Vikipedi, özgür ansiklopedi</div>\
            <div>{\"tarz\":{\"wt\":\"[[Pop müzik|pop]]\"}}</div>\
            <p>Rust güvenli ve hızlı bir sistem programlama dilidir.</p>\
            </body></html>";
        let out = extract_readable_html_text(html, 500);
        assert!(out.contains("Rust güvenli ve hızlı"));
        assert!(!out.contains("\"wt\":"));
        assert!(!out.contains("İçeriğe atla"));
    }

    #[test]
    fn relevance_ranking_drops_offtopic_hits_and_adapts_page_fetch_count() {
        let hits = vec![
            WebSearchResult {
                title: "Arredamento Mimarlık".to_string(),
                url: "https://tr.wikipedia.org/wiki/Arredamento".to_string(),
                snippet: "Mimarlık dergisi.".to_string(),
            },
            WebSearchResult {
                title: "Manifold".to_string(),
                url: "https://en.wikipedia.org/wiki/Manifold".to_string(),
                snippet: "In mathematics, a manifold is a topological space.".to_string(),
            },
            WebSearchResult {
                title: "Riemannian manifold".to_string(),
                url: "https://en.wikipedia.org/wiki/Riemannian_manifold".to_string(),
                snippet: "A Riemannian manifold is a smooth manifold.".to_string(),
            },
        ];
        let ranked = rank_and_filter_results("manifold", hits);
        assert_eq!(ranked.len(), 2);
        assert_eq!(ranked[0].title, "Manifold");
        assert_eq!(adaptive_page_fetch_count("manifold", &ranked, 10), 2);
    }

    #[test]
    fn refine_query_strips_filler_and_silent_updater_uses_nsis_s_flag() {
        assert_eq!(
            refine_search_query("bana 3d print uçak modeli bul lütfen"),
            "3d print uçak modeli"
        );
        assert_eq!(
            refine_search_query("please tell me about Rust async"),
            "Rust async"
        );
        assert_eq!(refine_search_query("naber nedir internette araştır"), "naber");
        assert!(should_skip_web_search(&refine_search_query(
            "naber nedir internette araştır"
        )));
        let script = build_windows_silent_installer_script(
            r"C:\updates\Kayriva-Setup.exe",
            r"C:\Apps\Kayriva.exe",
            4242,
        );
        assert!(script.contains("/S"));
        assert!(script.contains("4242"));
        assert!(script.contains(r#"start "" "C:\Apps\Kayriva.exe""#));
    }

    #[test]
    fn web_search_skips_continuations_and_followups() {
        for msg in [
            "devam et",
            "Devam",
            "devamını yaz",
            "kaldığın yerden devam et",
            "continue",
            "daha detay",
            "evet",
            "hayır",
            "özetle",
            "örnek ver",
            "niye",
            "bunu açıkla",
        ] {
            assert!(
                should_skip_web_search(msg),
                "expected web search to skip follow-up: {msg}"
            );
        }
        assert!(!should_skip_web_search("Cessna 172 3d print model"));
        assert!(!should_skip_web_search("31 Mart Vakası"));
    }

    #[test]
    fn sanitize_planned_query_cleans_llm_output_and_falls_back_on_noise() {
        assert_eq!(
            sanitize_planned_query("\"Cessna 172 free 3D print model\"\n", "fallback"),
            "Cessna 172 free 3D print model"
        );
        assert_eq!(
            sanitize_planned_query("Sorgu: Rust iced 0.14 tutorial", "fallback"),
            "Rust iced 0.14 tutorial"
        );
        assert_eq!(
            sanitize_planned_query("Üzgünüm, yardımcı olamam.", "fallback"),
            "fallback"
        );
        assert_eq!(sanitize_planned_query("   ", "fallback"), "fallback");
    }
}
