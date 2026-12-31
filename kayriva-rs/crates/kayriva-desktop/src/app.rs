use crate::i18n::t;
use crate::icons::{file_type_icon, svg_icon};
use crate::state::{
    ActiveLocalDownload, ActivityEntry, ActivityGroup, ActivityKind, ConnectionsSubTab,
    GeneralSubTab, GuideSubTab,
    InstalledModel, McpDraft, Message, ModelsFilter, ModelsSort, ModelsViewMode, PendingToolCall,
    PlanStep, RemoteServerDraft, SettingsSection, SideTab, StudyBuilderDraft, StudyBuilderMode,
    TeamDraft, TerminalEntry, ToolRoundOutcome, UiMessage, UsagePeriod,
};

pub const WELCOME_TITLE: &str = "Merhaba,\nsana nasıl yardımcı olabilirim?";
pub const WELCOME_SUBTITLE: &str =
    "Bir fikir geliştir, koduna odaklan veya merak ettiğin bir konuyu araştır.";
pub const WELCOME_SUGGESTIONS: &[(&str, &str, &str)] = &[
    (
        "Birlikte kodlayalım",
        "Bir proje fikrim var. Önce gereksinimleri birlikte netleştirelim.",
        "code",
    ),
    (
        "Bir konuyu araştır",
        "Yerel yapay zekâ modellerinde bellek kullanımını araştır.",
        "globe",
    ),
];
use crate::theme;
use crate::views::{
    settings::view_settings_overlay,
    side_pane::view_side_pane,
    study::{
        view_checklist_card, view_flashcard_card, view_mindmap_card, view_quiz_card,
        view_study_builder_bar,
    },
};
use iced::widget::{
    button, column, container, markdown, mouse_area, operation, row, rule, scrollable, space,
    stack, text, text_editor, text_input, Column, Row,
};
use iced::{Alignment, Element, Length, Padding, Size, Subscription, Task, Theme};

const CHAT_SCROLL_ID: &str = "kayriva_chat_scroll";
const EMBEDDED_MODELS_CATALOG: &str = include_str!("../../../../models/catalog.json");
const EMBEDDED_EXTENSIONS_CATALOG: &str = include_str!("../../../../extensions/catalog.json");
const EMBEDDED_SKILLS_CATALOG: &str = include_str!("../../../../extensions/skills/catalog.json");
const EMBEDDED_COLAB_NOTEBOOK: &str =
    include_str!("../../../../colab/Kayriva_Remote_GPU_Server.ipynb");
use kayriva_core::{
    adaptive_page_fetch_count, allow_page_fetch, apply_downloaded_update,
    auto_section_from_reply, build_checklist_prompt, build_flashcards_prompt,
    build_mindmap_prompt, build_quiz_prompt, builtin_coding_tools_schema,
    capture_workspace_checkpoint, check_github_update, complete_chat_once, create_git_worktree,
    discover_local_mcp_configs, discover_local_skills, download_parallel_logged,
    download_verified_update, edit_text_file, export_chat_html, export_chat_markdown,
    export_git_patch, export_srs_to_anki_tsv, export_study_sheet_markdown,
    extract_interactive_widgets, extract_source_text, fetch_official_mcp_registry,
    fetch_page_text, filter_notebook_sections, find_local_engine_binary, format_unix_utc_iso,
    format_web_context, git_diff_summary, install_local_engine, is_image_path,
    iso_cutoff_days_ago, kill_tracked_pid_file, load_catalog, load_chat_attachment, load_checkpoints,
    load_extension_catalog, load_usage_report, load_verified_skill_hashes, parse_colab_snippet,
    parse_remote_hardware_status, probe_local_hardware, read_system_memory_gb, read_text_file,
    record_usage_generation, refine_search_query, remove_git_worktree, resolve_workspace_path,
    restore_workspace_checkpoint, resolve_contextual_search_query, resolve_page_fetch_limit,
    run_parallel_subagents, sanitize_planned_query, save_checkpoints,
    search_web_with_provider, send_desktop_notification, should_skip_web_search,
    start_local_engine, stream_chat,
    sync_hf_repo_models,
    workflow_system_instruction, write_text_file, AttachmentKind, CatalogModel, ChatAttachment,
    ChatRecord, ChatRequest, DiffSummary, DownloadPhase, DownloadProgress, DownloadSpec,
    ExtensionEntry, Flashcard, FlashcardDeck, HardwareProfile, HistoryStore, LocalEngineHandle,
    NotebookRecord, NotebookSection, ProjectRecord, PromptTemplate, QuizAnalytics,
    RemoteAgentClient, RemoteServerEntry, Settings, SkillEntry, SlashItem, SlashKind,
    SlashRegistry, SseEvent, SubagentSpec, TaskRegistry, TaskSnapshot, UpdateCheckOutcome,
    UpdateReleaseInfo, UsageReport, WorkspaceCheckpoint, DEFAULT_UPDATE_REPO,
};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::time::{Instant, SystemTime, UNIX_EPOCH};

pub struct KayrivaApp {
    pub repo_root: Option<PathBuf>,
    pub settings_path: Option<PathBuf>,
    pub settings: Settings,
    pub store: HistoryStore,
    pub projects: Vec<ProjectRecord>,
    pub active_project_id: Option<String>,
    pub projects_expanded: bool,
    pub show_add_project: bool,
    pub project_path_draft: String,
    pub chats: Vec<ChatRecord>,
    pub chat_search: String,
    pub active_chat_id: Option<String>,
    pub messages: Vec<UiMessage>,
    pub input: String,
    pub editor_content: text_editor::Content,
    pub local_download: Option<ActiveLocalDownload>,
    pub local_download_abort: Option<iced::task::Handle>,
    pub download_log: Vec<String>,
    pub download_log_open: bool,
    pub streaming: bool,
    pub stream_abort: Option<iced::task::Handle>,
    pub last_stopped: bool,
    pub status_line: String,
    pub slash_registry: SlashRegistry,
    pub acceleration: String,
    pub kv_cache: String,
    pub memory_profile: String,
    pub installed_models: Vec<InstalledModel>,
    pub remote_scanned_models: Vec<InstalledModel>,
    pub active_installed_id: String,

    // Topbar overlays & side pane
    pub model_picker_open: bool,
    pub model_picker_search: String,
    pub overview_open: bool,
    pub composer_menu_open: bool,
    pub project_picker_open: bool,
    pub show_scroll_to_bottom: bool,
    pub side_pane_open: bool,
    pub side_tab: SideTab,
    pub workspace_root: PathBuf,
    pub workspace_files: Vec<String>,
    pub file_search: String,
    pub opened_file_path: Option<String>,
    pub opened_file_content: String,
    pub opened_file_markdown: Vec<markdown::Item>,
    pub diff_summary: Option<DiffSummary>,
    pub task_registry: TaskRegistry,
    pub tasks_snapshot: Vec<TaskSnapshot>,
    pub terminal_input: String,
    pub terminal_output: String,
    pub terminal_cwd: PathBuf,
    pub terminal_user: String,
    pub terminal_host: String,
    pub terminal_history: Vec<TerminalEntry>,
    pub usage_period: UsagePeriod,
    pub usage_report: UsageReport,
    pub session_input_tokens: u64,
    pub session_output_tokens: u64,
    pub session_requests: u64,
    pub last_tok_per_sec: f64,
    pub last_stream_model: String,
    pub stream_started_at: Option<Instant>,
    pub sys_mem_gb: Option<(f64, f64)>,
    pub local_hardware: HardwareProfile,
    pub remote_hardware: Option<HardwareProfile>,
    pub update_status: String,
    pub update_available: Option<UpdateReleaseInfo>,
    pub update_busy: bool,
    pub update_downloaded_path: Option<String>,
    pub chat_attachments: Vec<ChatAttachment>,
    pub show_add_attachment: bool,
    pub attachment_path_draft: String,
    pub viewer_image_path: Option<String>,
    pub viewer_image_zoom: f32,

    // Settings overlay
    pub settings_open: bool,
    pub settings_section: SettingsSection,
    pub general_sub_tab: GeneralSubTab,
    pub guide_sub_tab: GuideSubTab,

    // Remote GPU (session keys strictly in RAM, never persisted)
    pub remote_session_keys: HashMap<String, String>,
    pub show_add_remote_server: bool,
    pub remote_draft: RemoteServerDraft,
    pub remote_status_note: String,
    pub download_target: String,

    // Models catalog
    pub catalog: Vec<CatalogModel>,
    pub models_search: String,
    pub models_filter: ModelsFilter,
    pub models_view: ModelsViewMode,
    pub models_sort: ModelsSort,
    pub models_advanced_open: bool,
    pub models_brand: String,
    pub models_max_gb: Option<f64>,
    pub models_task_filter: String,
    pub selected_family_variants: HashMap<String, usize>,
    pub show_add_local_model: bool,
    pub local_model_path_draft: String,
    pub hf_sync_repo_draft: String,

    // Local llama.cpp engine management
    pub local_engine_handle: Option<LocalEngineHandle>,
    pub local_engine_status: String,
    pub local_engine_busy: bool,
    pub engine_install_backend: String,
    pub pending_local_prompt: Option<String>,

    // System prompt editor
    pub system_prompt_editor: text_editor::Content,

    // Connections & Extension library
    pub extension_catalog: Vec<ExtensionEntry>,
    pub skills_catalog: Vec<SkillEntry>,
    pub verified_skill_hashes: HashMap<String, String>,
    pub only_trusted_extensions: bool,
    pub only_trusted_skills: bool,
    pub skill_search: String,
    pub mcp_registry_loading: bool,
    pub connections_sub_tab: ConnectionsSubTab,
    pub extension_search: String,
    pub extension_category: String,
    pub show_add_mcp: bool,
    pub mcp_draft: McpDraft,

    // Agentic tool loop & SidePane file editing
    pub pending_tool_calls: BTreeMap<usize, PendingToolCall>,
    pub pending_approval_tools: Vec<PendingToolCall>,
    pub tool_round_count: u32,
    pub study_builder: StudyBuilderDraft,
    pub guided_learning: bool,
    pub active_workflow_mode: Option<String>,
    pub notebook_content: String,
    pub notebook_markdown: Vec<markdown::Item>,
    pub notebook_editor: text_editor::Content,
    pub notebook_editing: bool,
    pub notebook_dirty: bool,
    pub notebook_use_as_context: bool,
    pub notebook_filter: String,
    pub notebooks: Vec<NotebookRecord>,
    pub active_notebook_id: Option<String>,
    pub notebooks_expanded: bool,
    pub show_add_notebook: bool,
    pub notebook_title_draft: String,
    pub notebook_preset: String,
    pub notebook_initial_note_draft: String,
    pub renaming_notebook: bool,
    pub notebook_rename_draft: String,
    pub notebook_sections: Vec<NotebookSection>,
    pub selected_notebook_sections: Vec<String>,
    pub expanded_notebook_sections: Vec<String>,
    pub show_add_notebook_source: bool,
    pub notebook_source_title: String,
    pub notebook_source_body: String,
    pub notebook_source_path: String,
    pub checkpoints: Vec<WorkspaceCheckpoint>,
    pub quiz_analytics: QuizAnalytics,
    pub focus_seconds_left: Option<u32>,
    pub focus_running: bool,
    pub focus_is_break: bool,
    pub command_palette_open: bool,
    pub command_palette_query: String,
    pub prompt_templates: Vec<PromptTemplate>,
    pub active_swarm_worktree: Option<(String, PathBuf)>,
    pub api_history: Vec<serde_json::Value>,
    pub show_new_file: bool,
    pub new_file_path_draft: String,
    pub editing_opened_file: bool,
    pub opened_file_editor: text_editor::Content,
    pub opened_file_dirty: bool,

    // Team drafts & collaboration
    pub team_profile_editor_open: bool,
    pub team_bridge_enabled: bool,
    pub team_draft: TeamDraft,
    pub selected_team_index: Option<usize>,

    // Env overrides
    pub env_remote_url: String,
    pub env_remote_key: String,
    pub env_remote_model: String,
    http: reqwest::Client,
}

impl Drop for KayrivaApp {
    fn drop(&mut self) {
        if let Some(handle) = self.local_engine_handle.take() {
            handle.stop();
            if let Some(rt) = writable_runtime_dir(self.repo_root.as_deref()) {
                let _ = std::fs::remove_file(rt.join("local_engine.pid"));
            }
        }
    }
}

impl KayrivaApp {
    pub fn new() -> (Self, Task<Message>) {
        let repo_root = discover_repo_root();
        let runtime_dir = writable_runtime_dir(repo_root.as_deref());
        let settings_path = runtime_dir.as_ref().map(|d| d.join("settings.json"));
        let settings = settings_path
            .as_deref()
            .map(Settings::load_from_file)
            .unwrap_or_default();

        let catalog = load_catalog_with_fallback(repo_root.as_deref());

        let db_path = resolve_db_path(repo_root.as_deref());
        let store = db_path
            .and_then(|p| {
                if let Some(parent) = p.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                HistoryStore::open(p).ok()
            })
            .unwrap_or_else(|| HistoryStore::open_in_memory().expect("in-memory sqlite"));

        let workspace_root = if !settings.workspace.trim().is_empty()
            && Path::new(&settings.workspace).exists()
        {
            PathBuf::from(&settings.workspace)
        } else {
            repo_root
                .clone()
                .or_else(|| std::env::current_dir().ok())
                .unwrap_or_else(|| PathBuf::from("."))
        };

        let mut app = Self::build(store, settings, catalog, workspace_root);
        app.repo_root = repo_root;
        app.settings_path = settings_path;
        app.env_remote_url = std::env::var("KAYRIVA_REMOTE_URL").unwrap_or_default();
        app.env_remote_key = std::env::var("KAYRIVA_REMOTE_KEY").unwrap_or_default();
        app.env_remote_model = std::env::var("KAYRIVA_REMOTE_MODEL").unwrap_or_default();
        app.refresh_workspace_files();
        app.installed_models = scan_local_installed_models(app.repo_root.as_deref());
        app.refresh_local_engine_status();
        app.extension_catalog = load_extension_catalog_with_fallback(app.repo_root.as_deref());
        app.verified_skill_hashes =
            load_verified_skill_hashes_with_fallback(app.repo_root.as_deref());
        app.skills_catalog = discover_local_skills(&default_skill_roots(app.repo_root.as_deref()));
        app.refresh_usage_report();
        app.local_hardware = probe_local_hardware();
        app.engine_install_backend = preferred_backend_for_hardware(&app.local_hardware);
        app.refresh_local_engine_status();
        app.load_notebook();
        if let Some(cp_path) = app.checkpoints_file_path() {
            app.checkpoints = load_checkpoints(&cp_path);
        }
        app.refresh_quiz_analytics();
        app.status_line = String::new();
        (app, Task::none())
    }

#[cfg(test)]
    pub fn new_in_memory() -> Self {
        let store = HistoryStore::open_in_memory().expect("in-memory sqlite");
        let root = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
        Self::build(store, Settings::default(), Vec::new(), root)
    }

    fn build(
        store: HistoryStore,
        settings: Settings,
        catalog: Vec<CatalogModel>,
        workspace_root: PathBuf,
    ) -> Self {
        let mut slash_registry = SlashRegistry::with_mmbridge_defaults();
        for (trigger, label, description) in [
            ("/goal", "Hedef modu", "Görevi sonuna kadar planla ve doğrula"),
            ("/plan", "Plan modu", "Görev planı modunu aç/kapat"),
            ("/grill-me", "Tasarım sorgula", "Belirsizlikleri kısa sorularla netleştir"),
            ("/boost", "Derin analiz (Boost)", "Derin düşünme ve kapsamlı doğrulama"),
            ("/compact", "Özetle (Compact)", "Konuşmayı kısa devir özetine sıkıştır"),
            ("/teamwork", "Ekip çalışması", "İşi araştırma/uygulama/test rollerine böl"),
            ("/learn", "Rehberli öğrenme", "Sokratik adım adım öğretim modu"),
            ("/browser", "Web araştırma", "Güncel kaynak ve tarayıcı MCP odaklı arama"),
            ("/swarm", "Paralel görev (Swarm)", "Büyük işi alt parçalara bölüp takip et"),
            ("/compare", "Model karşılaştır (A/B)", "Aynı istemi iki model/profilde paralel karşılaştır"),
            ("/quiz", "Etkileşimli test", "Konu, soru sayısı ve zorlukla test oluştur"),
            ("/flashcards", "Bilgi kartları", "Çevrilebilir çalışma kartları oluştur"),
            ("/checklist", "Çalışma listesi", "Adım adım takip edilebilir kontrol listesi"),
            ("/mindmap", "Kavram haritası", "Konuyu dallanmış kavram haritasına dönüştür"),
            ("/diff", "İnceleme (Git diff)", "Sağ panelde değişiklikleri aç"),
            ("/files", "Dosyalar", "Sağ panelde proje dosyalarını aç"),
            ("/terminal", "Terminal", "Sağ panelde yerleşik terminali aç"),
            ("/models", "Modeller", "Model kataloğunu aç"),
            ("/settings", "Ayarlar", "Ayarlar penceresini aç"),
            ("/clear", "Sohbeti temizle", "Görünümü temizle ve yeni sohbet aç"),
        ] {
            slash_registry.register(SlashItem {
                trigger: trigger.to_string(),
                label: label.to_string(),
                description: description.to_string(),
                kind: SlashKind::Builtin,
                server: None,
                cascade: Vec::new(),
            });
        }

        let projects = store.list_projects().unwrap_or_default();
        let notebooks = store.list_notebooks().unwrap_or_default();
        let chats = store.list_chats().unwrap_or_default();
        let prompt_templates = store.list_prompts().unwrap_or_default();
        let active_chat_id = None;
        let messages = Vec::new();
        let download_target = if settings.remote_enabled && !settings.remote_active_server.is_empty()
        {
            settings.remote_active_server.clone()
        } else {
            "local".to_string()
        };

        let initial_cwd = workspace_root.clone();
        let terminal_user = std::env::var("USER")
            .or_else(|_| std::env::var("USERNAME"))
            .unwrap_or_else(|_| "user".to_string());
        let terminal_host = std::env::var("HOSTNAME")
            .ok()
            .filter(|s| !s.is_empty())
            .or_else(|| {
                std::fs::read_to_string("/etc/hostname")
                    .ok()
                    .map(|s| s.trim().to_string())
            })
            .unwrap_or_else(|| "kayriva".to_string());

        let system_prompt_editor = text_editor::Content::with_text(&settings.system_prompt);
        Self {
            repo_root: None,
            settings_path: None,
            settings,
            store,
            projects,
            active_project_id: None,
            projects_expanded: true,
            show_add_project: false,
            project_path_draft: String::new(),
            chats,
            chat_search: String::new(),
            active_chat_id,
            messages,
            input: String::new(),
            editor_content: text_editor::Content::new(),
            local_download: None,
            local_download_abort: None,
            download_log: Vec::new(),
            download_log_open: true,
            streaming: false,
            stream_abort: None,
            last_stopped: false,
            status_line: String::new(),
            slash_registry,
            acceleration: "hybrid".to_string(),
            kv_cache: "f16".to_string(),
            memory_profile: "balanced".to_string(),
            installed_models: Vec::new(),
            remote_scanned_models: Vec::new(),
            active_installed_id: String::new(),
            model_picker_open: false,
            model_picker_search: String::new(),
            overview_open: false,
            composer_menu_open: false,
            project_picker_open: false,
            show_scroll_to_bottom: false,
            side_pane_open: false,
            side_tab: SideTab::Home,
            workspace_root,
            workspace_files: Vec::new(),
            file_search: String::new(),
            opened_file_path: None,
            opened_file_content: String::new(),
            opened_file_markdown: Vec::new(),
            diff_summary: None,
            task_registry: TaskRegistry::new(),
            tasks_snapshot: Vec::new(),
            terminal_input: String::new(),
            terminal_output: String::new(),
            terminal_cwd: initial_cwd,
            terminal_user,
            terminal_host,
            terminal_history: Vec::new(),
            usage_period: UsagePeriod::Live,
            usage_report: UsageReport::default(),
            session_input_tokens: 0,
            session_output_tokens: 0,
            session_requests: 0,
            last_tok_per_sec: 0.0,
            last_stream_model: String::new(),
            stream_started_at: None,
            sys_mem_gb: None,
            local_hardware: HardwareProfile::default(),
            remote_hardware: None,
            update_status: "Güncel sürüm kontrol edilmedi.".to_string(),
            update_available: None,
            update_busy: false,
            update_downloaded_path: None,
            chat_attachments: Vec::new(),
            show_add_attachment: false,
            attachment_path_draft: String::new(),
            viewer_image_path: None,
            viewer_image_zoom: 1.0,
            settings_open: false,
            settings_section: SettingsSection::General,
            general_sub_tab: GeneralSubTab::Basic,
            guide_sub_tab: GuideSubTab::GettingStarted,
            remote_session_keys: HashMap::new(),
            show_add_remote_server: false,
            remote_draft: RemoteServerDraft::default(),
            remote_status_note: String::new(),
            download_target,
            catalog,
            models_search: String::new(),
            models_filter: ModelsFilter::All,
            models_view: ModelsViewMode::Families,
            models_sort: ModelsSort::Recommended,
            models_advanced_open: false,
            models_brand: String::new(),
            models_max_gb: None,
            models_task_filter: String::new(),
            selected_family_variants: HashMap::new(),
            show_add_local_model: false,
            local_model_path_draft: String::new(),
            hf_sync_repo_draft: String::new(),
            local_engine_handle: None,
            local_engine_status: "Kontrol edilmedi".to_string(),
            local_engine_busy: false,
            engine_install_backend: "vulkan".to_string(),
            pending_local_prompt: None,
            system_prompt_editor,
            extension_catalog: Vec::new(),
            skills_catalog: Vec::new(),
            verified_skill_hashes: HashMap::new(),
            only_trusted_extensions: false,
            only_trusted_skills: false,
            skill_search: String::new(),
            mcp_registry_loading: false,
            connections_sub_tab: ConnectionsSubTab::Installed,
            extension_search: String::new(),
            extension_category: String::new(),
            show_add_mcp: false,
            mcp_draft: McpDraft::default(),
            pending_tool_calls: BTreeMap::new(),
            pending_approval_tools: Vec::new(),
            tool_round_count: 0,
            study_builder: StudyBuilderDraft::default(),
            guided_learning: false,
            active_workflow_mode: None,
            notebook_content: String::new(),
            notebook_markdown: Vec::new(),
            notebook_editor: text_editor::Content::new(),
            notebook_editing: false,
            notebook_dirty: false,
            notebook_use_as_context: false,
            notebook_filter: String::new(),
            notebooks,
            active_notebook_id: None,
            notebooks_expanded: true,
            show_add_notebook: false,
            notebook_title_draft: String::new(),
            notebook_preset: String::new(),
            notebook_initial_note_draft: String::new(),
            renaming_notebook: false,
            notebook_rename_draft: String::new(),
            notebook_sections: Vec::new(),
            selected_notebook_sections: Vec::new(),
            expanded_notebook_sections: Vec::new(),
            show_add_notebook_source: false,
            notebook_source_title: String::new(),
            notebook_source_body: String::new(),
            notebook_source_path: String::new(),
            checkpoints: Vec::new(),
            quiz_analytics: QuizAnalytics::default(),
            focus_seconds_left: None,
            focus_running: false,
            focus_is_break: false,
            command_palette_open: false,
            command_palette_query: String::new(),
            prompt_templates,
            active_swarm_worktree: None,
            api_history: Vec::new(),
            show_new_file: false,
            new_file_path_draft: String::new(),
            editing_opened_file: false,
            opened_file_editor: text_editor::Content::new(),
            opened_file_dirty: false,
            team_profile_editor_open: false,
            team_bridge_enabled: false,
            team_draft: TeamDraft::default(),
            selected_team_index: None,
            env_remote_url: String::new(),
            env_remote_key: String::new(),
            env_remote_model: String::new(),
            http: reqwest::Client::builder()
                .user_agent("Kayriva/2.0")
                .connect_timeout(std::time::Duration::from_secs(15))
                .build()
                .unwrap_or_default(),
        }
    }

#[cfg(test)]
    pub fn terminal_prompt_prefix(&self) -> String {
        format!(
            "{}@{}:{}$ ",
            self.terminal_user,
            self.terminal_host,
            self.terminal_cwd.display()
        )
    }

    pub fn active_hardware(&self) -> &HardwareProfile {
        if self.settings.remote_enabled {
            if let Some(ref rh) = self.remote_hardware {
                return rh;
            }
        }
        &self.local_hardware
    }

    fn push_download_log(&mut self, line: impl Into<String>) {
        let now_s = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let h = (now_s / 3600) % 24;
        let m = (now_s / 60) % 60;
        let s = now_s % 60;
        self.download_log.push(format!("[{h:02}:{m:02}:{s:02}] {}", line.into()));
        if self.download_log.len() > 80 {
            let drain = self.download_log.len() - 80;
            self.download_log.drain(0..drain);
        }
    }

    fn spawn_web_search_task(&mut self, prompt: String) -> Task<Message> {
        let prev_assistant = self
            .messages
            .iter()
            .rev()
            .skip(1)
            .find(|m| m.role == "assistant")
            .map(|m| m.content.as_str());
        let contextual = resolve_contextual_search_query(&prompt, prev_assistant);
        let search_query = refine_search_query(&contextual);
        let setting_pages = self.settings.web_research_pages;
        if let Some(last) = self.messages.last_mut().filter(|m| m.role == "assistant") {
            let group = if let Some(existing) = last
                .activity_groups
                .iter_mut()
                .find(|g| g.title.starts_with("Web aranıyor"))
            {
                existing
            } else {
                last.activity_groups.insert(
                    0,
                    ActivityGroup {
                        title: "Web aranıyor…".to_string(),
                        expanded: true,
                        items: vec![ActivityEntry {
                            kind: ActivityKind::Web,
                            label: "Sorgu gönderiliyor".to_string(),
                            target: search_query.clone(),
                            line_range: None,
                            added: None,
                            removed: None,
                            detail: String::new(),
                            expanded: false,
                            done: false,
                        }],
                    },
                );
                &mut last.activity_groups[0]
            };
            if search_query != prompt.trim() {
                group.items.push(ActivityEntry {
                    kind: ActivityKind::Thinking,
                    label: "Sorgu optimize edildi".to_string(),
                    target: format!("\"{search_query}\""),
                    line_range: None,
                    added: None,
                    removed: None,
                    detail: format!(
                        "Ham girdi: {}\nArama sorgusu: {}",
                        prompt.trim(),
                        search_query
                    ),
                    expanded: false,
                    done: true,
                });
            }
        }
        self.status_line = "Web araması yapılıyor…".to_string();
        let client = self.http.clone();
        let offline = self.settings.offline;
        let searx = if self.settings.searxng_url.trim().is_empty() {
            None
        } else {
            Some(self.settings.searxng_url.clone())
        };
        let prov = self.settings.web_search_provider.clone();
        let key_env = if self.settings.web_search_api_key_env.trim().is_empty() {
            None
        } else {
            Some(self.settings.web_search_api_key_env.clone())
        };
        let llm_planner = self.resolve_chat_endpoint();
        let planner_prompt = prompt.clone();
        let q = prompt;
        Task::perform(
            async move {
                let effective_query = if let Some((base, key, model)) = llm_planner {
                    let planner_req = ChatRequest {
                        model,
                        messages: vec![
                            serde_json::json!({
                                "role": "system",
                                "content": "Decide if the user message needs live web search. If NO (greetings, casual chat, continuations, simple math/facts), output ONLY: NONE. Otherwise output ONLY one concise web search query (2 to 6 keywords, same language as the user), no quotes or explanations."
                            }),
                            serde_json::json!({
                                "role": "user",
                                "content": planner_prompt
                            }),
                        ],
                        temperature: 0.0,
                        max_tokens: Some(32),
                        deep_thinking: false,
                        tools: None,
                    };
                    match tokio::time::timeout(
                        std::time::Duration::from_secs(5),
                        complete_chat_once(&client, &base, &key, &planner_req),
                    )
                    .await
                    {
                        Ok(Ok(raw)) => {
                            let clean = raw.trim().to_ascii_uppercase();
                            if clean == "NONE" || clean.starts_with("NONE ") || clean == "YOK" {
                                return (q, Ok(Vec::new()), Vec::new());
                            }
                            sanitize_planned_query(&raw, &search_query)
                        }
                        _ => search_query.clone(),
                    }
                } else {
                    search_query.clone()
                };
                let mut res = search_web_with_provider(
                    &client,
                    &effective_query,
                    10,
                    offline,
                    &prov,
                    searx.as_deref(),
                    key_env.as_deref(),
                )
                .await;
                if res.is_err() {
                    let short_words: Vec<&str> =
                        effective_query.split_whitespace().take(3).collect();
                    if short_words.len() >= 2 && effective_query.split_whitespace().count() > 3 {
                        let shorter = short_words.join(" ");
                        res = search_web_with_provider(
                            &client,
                            &shorter,
                            10,
                            offline,
                            &prov,
                            searx.as_deref(),
                            key_env.as_deref(),
                        )
                        .await;
                    }
                }
                let mut pages = Vec::new();
                if let Ok(ref hits) = res {
                    let max_cap = resolve_page_fetch_limit(setting_pages, hits.len());
                    let page_limit = adaptive_page_fetch_count(&effective_query, hits, max_cap);
                    let mut fetched_at = Vec::new();
                    for h in hits.iter().take(page_limit) {
                        if !allow_page_fetch(&mut fetched_at, std::time::Instant::now()) {
                            break;
                        }
                        let excerpt = fetch_page_text(&client, &h.url, 4_000).await;
                        pages.push((h.url.clone(), excerpt));
                    }
                }
                (q, res, pages)
            },
            |(prompt, result, pages)| Message::WebSearchCompleted {
                prompt,
                result,
                pages,
            },
        )
    }

    fn spawn_chat_stream(&mut self, base_url: String, api_key: String, req: ChatRequest) -> Task<Message> {
        if let Some(prev) = self.stream_abort.take() {
            prev.abort();
        }
        self.last_stopped = false;
        let client = self.http.clone();
        let (task, handle) = Task::run(
            iced::stream::channel(
                64,
                move |mut output: iced::futures::channel::mpsc::Sender<Message>| async move {
                    use iced::futures::SinkExt;
                    match stream_chat(&client, &base_url, &api_key, &req).await {
                        Ok(mut rx) => {
                            while let Some(ev) = rx.recv().await {
                                let mapped = ev.map_err(|e| e.to_string());
                                if output.send(Message::StreamChunk(mapped)).await.is_err() {
                                    break;
                                }
                            }
                        }
                        Err(err) => {
                            let _ = output
                                .send(Message::StreamChunk(Err(err.to_string())))
                                .await;
                        }
                    }
                },
            ),
            |m| m,
        )
        .abortable();
        self.stream_abort = Some(handle);
        task
    }

    fn notebook_file_path(&self) -> Option<PathBuf> {
        if let Some(proj) = self.active_project_path() {
            return Some(proj.join(".kayriva-notebook.md"));
        }
        writable_runtime_dir(self.repo_root.as_deref()).map(|d| d.join("notebook.md"))
    }

    fn load_notebook(&mut self) {
        let Some(path) = self.notebook_file_path() else {
            return;
        };
        if let Ok(raw) = std::fs::read_to_string(path) {
            self.notebook_markdown = markdown::parse(&raw).collect();
            self.notebook_editor = text_editor::Content::with_text(&raw);
            self.notebook_content = raw;
            self.notebook_dirty = false;
        }
    }

    fn append_to_notebook(&mut self, entry: &str) {
        if entry.trim().is_empty() {
            return;
        }
        if !self.notebook_content.trim().is_empty() {
            self.notebook_content.push_str("\n\n---\n\n");
        }
        self.notebook_content.push_str(entry.trim());
        self.notebook_markdown = markdown::parse(&self.notebook_content).collect();
        self.notebook_editor = text_editor::Content::with_text(&self.notebook_content);
        if let Some(path) = self.notebook_file_path() {
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            let _ = std::fs::write(&path, &self.notebook_content);
            self.notebook_dirty = false;
        } else {
            self.notebook_dirty = true;
        }
        self.side_pane_open = true;
        self.side_tab = SideTab::Notebook;
        self.notebook_editing = false;
        self.status_line = "Not defterine kaydedildi".to_string();
    }

    fn checkpoints_file_path(&self) -> Option<PathBuf> {
        if let Some(proj) = self.active_project_path() {
            return Some(proj.join(".kayriva-checkpoints.json"));
        }
        writable_runtime_dir(self.repo_root.as_deref()).map(|d| d.join("checkpoints.json"))
    }

    fn persist_checkpoints(&self) {
        if let Some(path) = self.checkpoints_file_path() {
            let _ = save_checkpoints(&path, &self.checkpoints);
        }
    }

    fn refresh_quiz_analytics(&mut self) {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        if let Ok(stats) = self.store.quiz_analytics_summary(now) {
            self.quiz_analytics = stats;
        }
    }

    pub fn resolve_all_remote_endpoints(&self) -> Vec<(String, String, String, String)> {
        if !self.settings.remote_enabled {
            return Vec::new();
        }
        self.settings
            .remote_servers
            .iter()
            .filter(|s| !s.base_url.trim().is_empty())
            .map(|srv| {
                let model = if !srv.model.trim().is_empty() {
                    srv.model.clone()
                } else {
                    self.settings.remote_model.clone()
                };
                (
                    srv.base_url.clone(),
                    self.resolve_remote_key(srv),
                    model,
                    srv.label.clone(),
                )
            })
            .collect()
    }

    pub fn build_compare_specs(
        &self,
        prompt: &str,
        fallback_url: &str,
        fallback_key: &str,
        fallback_model: &str,
    ) -> Vec<SubagentSpec> {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0);
        let pool = self.resolve_all_remote_endpoints();
        let variants = [
            (
                "model_a",
                "Model A · Analitik",
                "Soruyu yapılandırılmış, net ve analitik bir bakış açısıyla yanıtla.",
            ),
            (
                "model_b",
                "Model B · Alternatif",
                "Soruyu pratik, alternatif ve karşılaştırmalı bir bakış açısıyla yanıtla.",
            ),
        ];
        variants
            .into_iter()
            .enumerate()
            .map(|(i, (slug, role, sys))| {
                let (b_url, b_key, b_mdl, b_label) = if pool.len() >= 2 {
                    let chosen = &pool[i];
                    (chosen.0.clone(), chosen.1.clone(), chosen.2.clone(), chosen.3.clone())
                } else if let Some(first) = pool.first() {
                    (first.0.clone(), first.1.clone(), first.2.clone(), first.3.clone())
                } else {
                    (
                        fallback_url.to_string(),
                        fallback_key.to_string(),
                        fallback_model.to_string(),
                        String::new(),
                    )
                };
                SubagentSpec {
                    id: format!("cmp-{stamp}-{slug}"),
                    role: role.to_string(),
                    system_prompt: sys.to_string(),
                    user_prompt: prompt.to_string(),
                    base_url: Some(b_url),
                    api_key: Some(b_key),
                    model: Some(b_mdl),
                    server_label: if b_label.is_empty() {
                        None
                    } else {
                        Some(b_label)
                    },
                }
            })
            .collect()
    }

    pub fn build_swarm_specs(
        &self,
        prompt: &str,
        fallback_url: &str,
        fallback_key: &str,
        fallback_model: &str,
    ) -> Vec<SubagentSpec> {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_millis())
            .unwrap_or(0);
        let pool = self.resolve_all_remote_endpoints();
        let roles = [
            (
                "research",
                "Araştırmacı",
                "Görevdeki temel kavramları, verileri ve riskleri kısa ve somut maddelerle araştır.",
            ),
            (
                "architect",
                "Mimar / Uygulayıcı",
                "En yalın, sağlam ve uygulanabilir çözüm planını/mimarısını kısaca öner.",
            ),
            (
                "reviewer",
                "Denetçi / Doğrulayıcı",
                "Olası hataları, uç durumları, güvenlik risklerini ve doğrulama kontrollerini kısaca listele.",
            ),
        ];
        roles
            .into_iter()
            .enumerate()
            .map(|(i, (slug, role, sys))| {
                let (b_url, b_key, b_mdl, b_label) = if pool.is_empty() {
                    (
                        fallback_url.to_string(),
                        fallback_key.to_string(),
                        fallback_model.to_string(),
                        String::new(),
                    )
                } else {
                    let chosen = &pool[i % pool.len()];
                    (chosen.0.clone(), chosen.1.clone(), chosen.2.clone(), chosen.3.clone())
                };
                SubagentSpec {
                    id: format!("sub-{stamp}-{slug}"),
                    role: role.to_string(),
                    system_prompt: sys.to_string(),
                    user_prompt: prompt.to_string(),
                    base_url: Some(b_url),
                    api_key: Some(b_key),
                    model: Some(b_mdl),
                    server_label: if b_label.is_empty() {
                        None
                    } else {
                        Some(b_label)
                    },
                }
            })
            .collect()
    }

    fn active_tool_root(&self) -> PathBuf {
        if let Some((_, wt)) = &self.active_swarm_worktree {
            return wt.clone();
        }
        self.active_project_path()
            .unwrap_or_else(|| self.workspace_root.clone())
    }

    fn refresh_hardware_task(&mut self) -> Task<Message> {
        self.local_hardware = probe_local_hardware();
        self.sys_mem_gb = read_system_memory_gb();
        if !self.settings.remote_enabled {
            return Task::none();
        }
        let Some(srv) = self.active_remote_entry() else {
            return Task::none();
        };
        let label = srv.label.clone();
        let client = RemoteAgentClient::new(
            self.http.clone(),
            &srv.base_url,
            self.resolve_remote_key(&srv),
        );
        Task::perform(
            async move {
                client
                    .status()
                    .await
                    .map(|val| parse_remote_hardware_status(&val, &label))
                    .map_err(|e| e.to_string())
            },
            Message::RemoteHardwareLoaded,
        )
    }

    pub fn refresh_usage_report(&mut self) {
        self.sys_mem_gb = read_system_memory_gb();
        let Some(runtime_dir) = writable_runtime_dir(self.repo_root.as_deref()) else {
            return;
        };
        let usage_db = runtime_dir.join("usage.sqlite");
        let cutoff = match self.usage_period {
            UsagePeriod::Day => Some(iso_cutoff_days_ago(1)),
            UsagePeriod::Week => Some(iso_cutoff_days_ago(7)),
            UsagePeriod::Month => Some(iso_cutoff_days_ago(30)),
            UsagePeriod::All | UsagePeriod::Live => None,
        };
        self.usage_report = load_usage_report(&usage_db, cutoff.as_deref());
    }

    pub fn theme(&self) -> Theme {
        theme::kayriva_theme()
    }

    pub fn subscription(&self) -> Subscription<Message> {
        let keys = iced::keyboard::listen().filter_map(|event| match event {
            iced::keyboard::Event::KeyPressed { key, modifiers, .. } => {
                if matches!(key, iced::keyboard::Key::Named(iced::keyboard::key::Named::Escape)) {
                    return Some(Message::DismissPopovers);
                }
                if modifiers.control() {
                    if let iced::keyboard::Key::Character(ref c) = key {
                        match c.as_str() {
                            "n" | "N" => return Some(Message::NewChat),
                            "k" | "K" => return Some(Message::ToggleCommandPalette),
                            "\\" => return Some(Message::ToggleSidePane),
                            _ => {}
                        }
                    }
                }
                None
            }
            _ => None,
        });
        let animating = self
            .messages
            .iter()
            .any(|m| m.quiz.as_ref().is_some_and(|q| q.reveal_progress < 1.0));
        let ticking_timer = self
            .messages
            .iter()
            .any(|m| m.quiz.as_ref().is_some_and(|q| q.timer_running))
            || self.focus_running
            || self.streaming;
        let mut subs = vec![keys];
        if animating {
            subs.push(
                iced::time::every(std::time::Duration::from_millis(16))
                    .map(|_| Message::AnimTick),
            );
        }
        if ticking_timer {
            subs.push(
                iced::time::every(std::time::Duration::from_secs(1))
                    .map(|_| Message::QuizTimerTick),
            );
        }
        Subscription::batch(subs)
    }

    pub fn composer_text(&self) -> String {
        self.editor_content.text().trim_end_matches('\n').to_string()
    }

    pub fn picker_installed_models(&self) -> Vec<InstalledModel> {
        let mut out = self.installed_models.clone();
        if self.settings.remote_enabled {
            out.extend(self.remote_scanned_models.clone());
            if self.remote_scanned_models.is_empty() {
                for srv in &self.settings.remote_servers {
                    let model_name = if srv.model.is_empty() {
                        srv.label.clone()
                    } else {
                        format!(
                            "{} · {}",
                            srv.label,
                            srv.model.rsplit('/').next().unwrap_or(&srv.model)
                        )
                    };
                    out.push(InstalledModel {
                        id: format!("remote-srv:{}", srv.id),
                        label: model_name,
                        path: srv.model.clone(),
                        size_bytes: 0,
                        is_remote: true,
                    });
                }
            }
        }
        out
    }

    fn active_remote_entry(&self) -> Option<&RemoteServerEntry> {
        let id = self.settings.remote_active_server.trim();
        if !id.is_empty() {
            if let Some(found) = self.settings.remote_servers.iter().find(|s| s.id == id) {
                return Some(found);
            }
        }
        self.settings.remote_servers.first()
    }

    fn resolve_remote_key(&self, srv: &RemoteServerEntry) -> String {
        if let Some(k) = self.remote_session_keys.get(&srv.id) {
            if !k.trim().is_empty() {
                return k.trim().to_string();
            }
        }
        if !srv.api_key_env.trim().is_empty() {
            if let Ok(v) = std::env::var(srv.api_key_env.trim()) {
                return v;
            }
        }
        self.env_remote_key.clone()
    }

    fn refresh_local_engine_status(&mut self) {
        let data_dir = user_data_dir();
        if let Some((backend, path)) = find_local_engine_binary(
            self.repo_root.as_deref(),
            data_dir.as_deref(),
            &self.engine_install_backend,
        ) {
            let name = path
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "llama-server".to_string());
            self.local_engine_status = format!("Hazır · {backend} ({name})");
        } else {
            self.local_engine_status = "Kurulu değil".to_string();
        }
    }

    fn resolve_local_gguf_path(&self) -> Option<PathBuf> {
        if !self.settings.model_path.trim().is_empty() {
            let p = PathBuf::from(self.settings.model_path.trim());
            if p.is_file() {
                return Some(p);
            }
        }
        if let Some(m) = self
            .installed_models
            .iter()
            .find(|m| !m.is_remote && m.id == self.active_installed_id)
        {
            let p = PathBuf::from(&m.path);
            if p.is_file() {
                return Some(p);
            }
        }
        self.installed_models
            .iter()
            .find(|m| !m.is_remote && Path::new(&m.path).is_file())
            .map(|m| PathBuf::from(&m.path))
    }

    fn resolve_chat_endpoint(&self) -> Option<(String, String, String)> {
        if self.settings.backend == "remote"
            || (self.settings.remote_enabled && self.env_remote_url.is_empty())
        {
            if let Some(srv) = self.active_remote_entry() {
                if !srv.base_url.trim().is_empty() {
                    let model = if !srv.model.trim().is_empty() {
                        srv.model.clone()
                    } else {
                        self.settings.remote_model.clone()
                    };
                    return Some((srv.base_url.clone(), self.resolve_remote_key(srv), model));
                }
            }
        }
        if !self.env_remote_url.trim().is_empty() {
            return Some((
                self.env_remote_url.clone(),
                self.env_remote_key.clone(),
                self.env_remote_model.clone(),
            ));
        }
        if let Some(handle) = &self.local_engine_handle {
            if handle.is_alive() {
                if let Some(selected_model) = self.resolve_local_gguf_path() {
                    if !same_model_path(&handle.model_path, &selected_model) {
                        return None;
                    }
                }
                return Some((
                    handle.base_url.clone(),
                    handle.api_key.clone(),
                    handle.model_path.clone(),
                ));
            }
        }
        None
    }

    fn start_model_turn(
        &mut self,
        prompt: String,
        base_url: String,
        api_key: String,
        model: String,
        web_context: Option<String>,
    ) -> Task<Message> {
        let mut sys_parts = vec![
            "Dürüstlük ve dosya güvenliği kuralı: Kullanıcının açık onayı ve gerçekten çalışıp onaylanmış bir araç (tool) sonucu olmadan asla dosya oluşturma, değiştirme veya silme; yapılmamış bir dosya işlemini yapılmış gibi yazma; istenmediği hâlde gereksiz proje/dosya önerileri üretme. Kullanıcının dilinde açık ve doğal yanıt ver.".to_string(),
            "Kullanıcı etkileşimli test, bilgi kartı, çalışma listesi veya kavram haritası isterse uygun JSON kod bloğunu (`kayriva-quiz`, `kayriva-flashcards`, `kayriva-checklist` veya `kayriva-mindmap`) kullanabilirsin. `kayriva-quiz`: {\"title\",\"topic\",\"difficulty\",\"questions\":[{\"question\",\"options\":[...],\"correct_index\":0,\"hint\",\"explanation\"}]}".to_string(),
        ];
        if let Some(wctx) = web_context.filter(|s| !s.trim().is_empty()) {
            sys_parts.push(wctx);
        }
        if self.active_notebook_id.is_some() {
            let nb_sources: Vec<&NotebookSection> =
                if !self.selected_notebook_sections.is_empty() {
                    self.notebook_sections
                        .iter()
                        .filter(|s| self.selected_notebook_sections.contains(&s.id))
                        .collect()
                } else {
                    self.notebook_sections.iter().collect()
                };
            if !nb_sources.is_empty() {
                let joined: String = nb_sources
                    .iter()
                    .map(|s| format!("### {} [{}]\n{}", s.title, s.category, s.content))
                    .collect::<Vec<_>>()
                    .join("\n\n")
                    .chars()
                    .take(4_500)
                    .collect();
                sys_parts.push(format!(
                    "Aktif Not Defteri Kaynakları ve Bölümleri (öncelikle bunlara dayan):\n{joined}"
                ));
            }
            sys_parts.push(
                "Not Defteri Modu etkin: Önemli araştırma veya kavram bulgularını sağ panelde otomatik bölüm olarak oluşturmak için yanıtın sonunda bir veya daha fazla `kayriva-note-section` JSON bloğu üretebilirsin. Şema: ```kayriva-note-section\n{\"title\":\"...\",\"category\":\"Araştırma\",\"tags\":[\"#etiket\"],\"summary\":\"1-2 cümle özet\",\"content\":\"Detaylı içerik\"}\n```"
                    .to_string(),
            );
        } else if self.notebook_use_as_context && !self.notebook_content.trim().is_empty() {
            let nb_excerpt: String = self.notebook_content.trim().chars().take(3_000).collect();
            sys_parts.push(format!(
                "Referans Çalışma Notları (öncelikle bunlara dayanarak yanıtla):\n{nb_excerpt}"
            ));
        }
        if let Some(mode) = self.active_workflow_mode.as_deref() {
            if let Some(guide) = workflow_system_instruction(mode) {
                sys_parts.push(guide.to_string());
            }
        }
        if self.guided_learning && self.active_workflow_mode.as_deref() != Some("learn") {
            if let Some(guide) = workflow_system_instruction("learn") {
                sys_parts.push(guide.to_string());
            }
        }
        let mention_ctx = resolve_prompt_mentions(
            &prompt,
            &self.active_tool_root(),
            &self.notebook_content,
        );
        if !mention_ctx.is_empty() {
            sys_parts.push(mention_ctx);
        }
        let mut api_messages: Vec<serde_json::Value> = vec![serde_json::json!({
            "role": "system",
            "content": sys_parts.join("\n\n")
        })];
        let pending_attachments = std::mem::take(&mut self.chat_attachments);
        let history_end = self.messages.len().saturating_sub(1);
        for (idx, m) in self.messages.iter().take(history_end).enumerate() {
            if idx + 1 == history_end && m.role == "user" && !pending_attachments.is_empty() {
                let mut text_blocks = Vec::new();
                let mut img_urls = Vec::new();
                for att in &pending_attachments {
                    if let Some(txt) = &att.extracted_text {
                        text_blocks.push(format!("[Ek dosya: {}]\n{}", att.name, txt));
                    }
                    if att.kind == AttachmentKind::Image {
                        if let Some(url) = &att.data_url {
                            img_urls.push(url.clone());
                        }
                    }
                }
                let combined_text = if text_blocks.is_empty() {
                    m.content.clone()
                } else {
                    format!("{}\n\n{}", m.content, text_blocks.join("\n\n"))
                };
                if img_urls.is_empty() {
                    api_messages.push(serde_json::json!({"role": "user", "content": combined_text}));
                } else {
                    let mut parts = vec![serde_json::json!({"type": "text", "text": combined_text})];
                    for url in img_urls {
                        parts.push(serde_json::json!({
                            "type": "image_url",
                            "image_url": {"url": url}
                        }));
                    }
                    api_messages.push(serde_json::json!({"role": "user", "content": parts}));
                }
            } else {
                api_messages.push(serde_json::json!({"role": m.role, "content": m.content}));
            }
        }
        self.pending_tool_calls.clear();
        self.tool_round_count = 0;
        self.api_history = api_messages.clone();
        if self.active_workflow_mode.as_deref() == Some("compare") {
            let specs = self.build_compare_specs(&prompt, &base_url, &api_key, &model);
            let client = self.http.clone();
            let reg = self.task_registry.clone();
            self.status_line = "A/B karşılaştırma çalışıyor (2/2)…".to_string();
            return Task::perform(
                async move {
                    run_parallel_subagents(&client, &base_url, &api_key, &model, specs, Some(&reg))
                        .await
                },
                Message::SwarmRoundCompleted,
            );
        }
        if matches!(
            self.active_workflow_mode.as_deref(),
            Some("swarm" | "teamwork")
        ) {
            let specs = self.build_swarm_specs(&prompt, &base_url, &api_key, &model);
            let srv_count = self.resolve_all_remote_endpoints().len();
            let client = self.http.clone();
            let reg = self.task_registry.clone();
            self.status_line = if srv_count >= 2 {
                format!("Paralel alt ajanlar {srv_count} uzak sunucuya dağıtıldı (3/3)…")
            } else {
                "Paralel alt ajanlar çalışıyor (3/3)…".to_string()
            };
            return Task::perform(
                async move {
                    run_parallel_subagents(&client, &base_url, &api_key, &model, specs, Some(&reg))
                        .await
                },
                Message::SwarmRoundCompleted,
            );
        }
        let tools = if self.settings.tools_enabled {
            Some(builtin_coding_tools_schema())
        } else {
            None
        };
        if let Some(last) = self.messages.last_mut().filter(|m| m.role == "assistant") {
            let step_label = if self.settings.deep_thinking {
                "Model düşünüyor ve yanıt hazırlıyor…"
            } else {
                "Model yanıtı üretiliyor…"
            };
            if !last
                .activity_groups
                .iter()
                .any(|g| g.title == step_label)
            {
                last.activity_groups.push(ActivityGroup {
                    title: step_label.to_string(),
                    expanded: false,
                    items: vec![ActivityEntry {
                        kind: ActivityKind::Thinking,
                        label: if self.settings.deep_thinking {
                            "Düşünme etkin".to_string()
                        } else {
                            "Bağlam işleniyor".to_string()
                        },
                        target: short_model_basename(&model).to_string(),
                        line_range: None,
                        added: None,
                        removed: None,
                        detail: String::new(),
                        expanded: false,
                        done: false,
                    }],
                });
            }
        }
        let req = ChatRequest {
            model,
            messages: api_messages,
            temperature: self.settings.temperature,
            max_tokens: effective_max_tokens(self.settings.max_tokens),
            deep_thinking: self.settings.deep_thinking,
            tools,
        };
        self.spawn_chat_stream(base_url, api_key, req)
    }

    pub fn active_project_path(&self) -> Option<PathBuf> {
        let pid = self.active_project_id.as_deref()?;
        let proj = self.projects.iter().find(|p| p.id == pid)?;
        let p = PathBuf::from(&proj.path);
        if p.exists() {
            Some(p)
        } else {
            None
        }
    }

    fn refresh_workspace_files(&mut self) {
        let Some(root) = self.active_project_path() else {
            self.workspace_files.clear();
            self.opened_file_path = None;
            self.opened_file_content.clear();
            self.opened_file_markdown.clear();
            return;
        };
        self.workspace_root = root.clone();
        let mut files = Vec::new();
        collect_files(&root, &root, 2, &mut files);
        files.sort();
        self.workspace_files = files;
    }

    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::NewChat => {
                let nb_id = self.active_notebook_id.clone();
                if let Ok(id) = self.store.create_chat_in_notebook(
                    "Yeni sohbet",
                    self.active_project_id.as_deref(),
                    nb_id.as_deref(),
                ) {
                    self.active_chat_id = Some(id);
                    self.messages.clear();
                    self.chats = self.store.list_chats().unwrap_or_default();
                    self.status_line = "Yeni sohbet oluşturuldu".to_string();
                }
                Task::none()
            }
            Message::SelectChat(id) => {
                self.active_chat_id = Some(id.clone());
                self.messages = load_ui_messages(&self.store, &id);
                if let Some(chat) = self.chats.iter().find(|c| c.id == id) {
                    self.active_notebook_id = chat.notebook_id.clone();
                    if let Some(nb) = &self.active_notebook_id {
                        self.notebook_sections = self
                            .store
                            .list_notebook_sections(nb)
                            .unwrap_or_default();
                    } else {
                        self.notebook_sections.clear();
                    }
                    self.selected_notebook_sections.clear();
                }
                self.model_picker_open = false;
                self.overview_open = false;
                Task::none()
            }
            Message::ToggleNotebooksExpanded => {
                self.notebooks_expanded = !self.notebooks_expanded;
                Task::none()
            }
            Message::ToggleAddNotebook => {
                self.show_add_notebook = !self.show_add_notebook;
                if self.show_add_notebook {
                    self.notebook_title_draft.clear();
                    self.notebook_preset.clear();
                    self.notebook_initial_note_draft.clear();
                }
                Task::none()
            }
            Message::NotebookTitleDraftChanged(val) => {
                self.notebook_title_draft = val;
                Task::none()
            }
            Message::SelectNotebookPreset(preset) => {
                self.notebook_preset = preset.clone();
                if self.notebook_title_draft.trim().is_empty() {
                    self.notebook_title_draft = preset;
                }
                Task::none()
            }
            Message::NotebookInitialNoteChanged(val) => {
                self.notebook_initial_note_draft = val;
                Task::none()
            }
            Message::StartRenameNotebook => {
                if let Some(nb) = self
                    .active_notebook_id
                    .as_deref()
                    .and_then(|id| self.notebooks.iter().find(|n| n.id == id))
                {
                    self.notebook_rename_draft = nb.title.clone();
                    self.renaming_notebook = true;
                }
                Task::none()
            }
            Message::RenameNotebookDraftChanged(val) => {
                self.notebook_rename_draft = val;
                Task::none()
            }
            Message::ConfirmRenameNotebook => {
                if let Some(id) = self.active_notebook_id.clone() {
                    let clean = self.notebook_rename_draft.trim().to_string();
                    if !clean.is_empty() && self.store.rename_notebook(&id, &clean).is_ok() {
                        self.notebooks = self.store.list_notebooks().unwrap_or_default();
                        self.status_line = format!("Not defteri adı güncellendi: {clean}");
                    }
                }
                self.renaming_notebook = false;
                Task::none()
            }
            Message::CancelRenameNotebook => {
                self.renaming_notebook = false;
                Task::none()
            }
            Message::CreateNotebookConfirm => {
                let title = self.notebook_title_draft.trim().to_string();
                let title = if title.is_empty() {
                    if !self.notebook_preset.trim().is_empty() {
                        self.notebook_preset.trim().to_string()
                    } else {
                        "Yeni Not Defteri".to_string()
                    }
                } else {
                    title
                };
                match self.store.create_notebook(&title) {
                    Ok(nb) => {
                        let initial = self.notebook_initial_note_draft.trim().to_string();
                        if !initial.is_empty() {
                            let cat = if self.notebook_preset.trim().is_empty() {
                                "Kaynak"
                            } else {
                                self.notebook_preset.trim()
                            };
                            let summary: String = initial.chars().take(140).collect();
                            let tags = kayriva_core::extract_notebook_tags(&initial).join(" ");
                            let now = SystemTime::now()
                                .duration_since(UNIX_EPOCH)
                                .map(|d| d.as_secs() as i64)
                                .unwrap_or(0);
                            let _ = self.store.add_notebook_section(
                                &nb.id,
                                &title,
                                cat,
                                &tags,
                                &summary,
                                &initial,
                                "Başlangıç",
                                now,
                            );
                        }
                        self.notebooks = self.store.list_notebooks().unwrap_or_default();
                        self.active_notebook_id = Some(nb.id.clone());
                        self.notebook_sections = self
                            .store
                            .list_notebook_sections(&nb.id)
                            .unwrap_or_default();
                        self.selected_notebook_sections.clear();
                        self.expanded_notebook_sections.clear();
                        self.active_chat_id = None;
                        self.messages.clear();
                        self.notebook_title_draft.clear();
                        self.notebook_preset.clear();
                        self.notebook_initial_note_draft.clear();
                        self.show_add_notebook = false;
                        self.renaming_notebook = false;
                        self.side_pane_open = true;
                        self.side_tab = SideTab::Notebook;
                        self.status_line = format!("Not defteri oluşturuldu: {}", nb.title);
                    }
                    Err(e) => {
                        self.status_line = format!("Not defteri oluşturulamadı: {e}");
                    }
                }
                Task::none()
            }
            Message::SelectNotebook(id) => {
                self.active_notebook_id = Some(id.clone());
                self.notebook_sections = self
                    .store
                    .list_notebook_sections(&id)
                    .unwrap_or_default();
                self.selected_notebook_sections.clear();
                self.expanded_notebook_sections.clear();
                self.active_chat_id = None;
                self.messages.clear();
                self.show_add_notebook_source = false;
                self.side_pane_open = true;
                self.side_tab = SideTab::Notebook;
                Task::none()
            }
            Message::DeleteNotebook(id) => {
                let _ = self.store.delete_notebook(&id);
                self.notebooks = self.store.list_notebooks().unwrap_or_default();
                self.chats = self.store.list_chats().unwrap_or_default();
                if self.active_notebook_id.as_deref() == Some(id.as_str()) {
                    self.active_notebook_id = None;
                    self.notebook_sections.clear();
                    self.selected_notebook_sections.clear();
                    self.expanded_notebook_sections.clear();
                }
                Task::none()
            }
            Message::ExitNotebookMode => {
                self.active_notebook_id = None;
                self.notebook_sections.clear();
                self.selected_notebook_sections.clear();
                self.expanded_notebook_sections.clear();
                self.show_add_notebook_source = false;
                self.active_chat_id = None;
                self.messages.clear();
                Task::none()
            }
            Message::ToggleAddNotebookSource => {
                self.show_add_notebook_source = !self.show_add_notebook_source;
                Task::none()
            }
            Message::NotebookSourceTitleChanged(v) => {
                self.notebook_source_title = v;
                Task::none()
            }
            Message::NotebookSourceBodyChanged(v) => {
                self.notebook_source_body = v;
                Task::none()
            }
            Message::NotebookSourcePathChanged(v) => {
                self.notebook_source_path = v;
                Task::none()
            }
            Message::AddNotebookManualSection => {
                let Some(nb_id) = self.active_notebook_id.clone() else {
                    return Task::none();
                };
                let body = self.notebook_source_body.trim().to_string();
                if body.is_empty() {
                    self.status_line = "Eklenecek kaynak/not metni boş.".to_string();
                    return Task::none();
                }
                let title = if self.notebook_source_title.trim().is_empty() {
                    body.lines().next().unwrap_or("Kaynak").chars().take(48).collect()
                } else {
                    self.notebook_source_title.trim().to_string()
                };
                let summary: String = body.chars().take(140).collect();
                let tags = kayriva_core::extract_notebook_tags(&body).join(" ");
                let now = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map(|d| d.as_secs() as i64)
                    .unwrap_or(0);
                if self
                    .store
                    .add_notebook_section(&nb_id, &title, "Kaynak", &tags, &summary, &body, "Manuel", now)
                    .is_ok()
                {
                    self.notebook_sections = self.store.list_notebook_sections(&nb_id).unwrap_or_default();
                    self.notebook_source_title.clear();
                    self.notebook_source_body.clear();
                    self.show_add_notebook_source = false;
                    self.status_line = format!("Kaynak eklendi: {title}");
                }
                Task::none()
            }
            Message::ImportPathToNotebookSection => {
                let raw = self.notebook_source_path.trim().to_string();
                if raw.is_empty() || self.active_notebook_id.is_none() {
                    return Task::none();
                }
                let path = PathBuf::from(&raw);
                let label = path
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| raw.clone());
                self.status_line = format!("Kaynak okunuyor: {label}…");
                Task::perform(
                    async move {
                        tokio::task::spawn_blocking(move || {
                            extract_source_text(&path).map(|txt| (label, txt))
                        })
                        .await
                        .map_err(|e| format!("Okuma hatası: {e}"))?
                    },
                    Message::NotebookSourceFileLoaded,
                )
            }
            Message::NotebookSourceFileLoaded(res) => {
                match res {
                    Ok((label, txt)) => {
                        if let Some(nb_id) = self.active_notebook_id.clone() {
                            let summary: String = txt.chars().take(140).collect();
                            let tags = kayriva_core::extract_notebook_tags(&txt).join(" ");
                            let now = SystemTime::now()
                                .duration_since(UNIX_EPOCH)
                                .map(|d| d.as_secs() as i64)
                                .unwrap_or(0);
                            let _ = self.store.add_notebook_section(
                                &nb_id, &label, "Kaynak", &tags, &summary, &txt, "Dosya", now,
                            );
                            self.notebook_sections =
                                self.store.list_notebook_sections(&nb_id).unwrap_or_default();
                            self.notebook_source_path.clear();
                            self.show_add_notebook_source = false;
                            self.status_line = format!("Kaynak bölümlere eklendi: {label}");
                        }
                    }
                    Err(e) => {
                        self.status_line = e;
                    }
                }
                Task::none()
            }
            Message::ToggleNotebookSectionSelect(sec_id) => {
                if let Some(pos) = self
                    .selected_notebook_sections
                    .iter()
                    .position(|id| id == &sec_id)
                {
                    self.selected_notebook_sections.remove(pos);
                } else {
                    self.selected_notebook_sections.push(sec_id);
                }
                Task::none()
            }
            Message::ToggleNotebookSectionExpand(sec_id) => {
                if let Some(pos) = self
                    .expanded_notebook_sections
                    .iter()
                    .position(|id| id == &sec_id)
                {
                    self.expanded_notebook_sections.remove(pos);
                } else {
                    self.expanded_notebook_sections.push(sec_id);
                }
                Task::none()
            }
            Message::ClearNotebookSectionSelection => {
                self.selected_notebook_sections.clear();
                Task::none()
            }
            Message::DeleteNotebookSection(sec_id) => {
                let _ = self.store.delete_notebook_section(&sec_id);
                if let Some(nb_id) = &self.active_notebook_id {
                    self.notebook_sections =
                        self.store.list_notebook_sections(nb_id).unwrap_or_default();
                }
                self.selected_notebook_sections.retain(|id| id != &sec_id);
                self.expanded_notebook_sections.retain(|id| id != &sec_id);
                Task::none()
            }
            Message::SaveMessageAsNotebookSection(idx) => {
                let Some(msg) = self.messages.get(idx).cloned() else {
                    return Task::none();
                };
                if self.active_notebook_id.is_none() {
                    if let Ok(nb) = self.store.create_notebook("Çalışma Defterim") {
                        self.notebooks = self.store.list_notebooks().unwrap_or_default();
                        self.active_notebook_id = Some(nb.id);
                    }
                }
                if let Some(nb_id) = self.active_notebook_id.clone() {
                    let prev_q = idx
                        .checked_sub(1)
                        .and_then(|i| self.messages.get(i))
                        .map(|m| m.content.as_str())
                        .unwrap_or("Not");
                    let draft = auto_section_from_reply(prev_q, &msg.content).unwrap_or(
                        kayriva_core::NotebookSectionDraft {
                            title: prev_q.lines().next().unwrap_or("Not").chars().take(48).collect(),
                            category: "Sohbet".to_string(),
                            tags: kayriva_core::extract_notebook_tags(&msg.content),
                            summary: msg.content.trim().chars().take(140).collect(),
                            content: msg.content.trim().chars().take(6_000).collect(),
                        },
                    );
                    let now = SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .map(|d| d.as_secs() as i64)
                        .unwrap_or(0);
                    let _ = self.store.add_notebook_section(
                        &nb_id,
                        &draft.title,
                        &draft.category,
                        &draft.tags.join(" "),
                        &draft.summary,
                        &draft.content,
                        "Sohbet",
                        now,
                    );
                    self.notebook_sections =
                        self.store.list_notebook_sections(&nb_id).unwrap_or_default();
                    self.side_pane_open = true;
                    self.side_tab = SideTab::Notebook;
                    self.status_line = format!("Bölüm kaydedildi: {}", draft.title);
                }
                Task::none()
            }
            Message::GenerateFromNotebookSection { section_id, mode } => {
                let target_sections: Vec<&NotebookSection> = if let Some(sid) = &section_id {
                    self.notebook_sections
                        .iter()
                        .filter(|s| &s.id == sid)
                        .collect()
                } else if !self.selected_notebook_sections.is_empty() {
                    self.notebook_sections
                        .iter()
                        .filter(|s| self.selected_notebook_sections.contains(&s.id))
                        .collect()
                } else {
                    self.notebook_sections.iter().collect()
                };
                if target_sections.is_empty() {
                    self.status_line = "Önce en az bir bölüm veya kaynak ekleyin.".to_string();
                    return Task::none();
                }
                let titles: Vec<&str> = target_sections.iter().map(|s| s.title.as_str()).collect();
                let topic = titles.join(", ");
                let combined: String = target_sections
                    .iter()
                    .map(|s| format!("### {}\n{}", s.title, s.content))
                    .collect::<Vec<_>>()
                    .join("\n\n")
                    .chars()
                    .take(3_000)
                    .collect();
                let p = match mode {
                    StudyBuilderMode::Quiz => build_quiz_prompt(&topic, 5, "Orta", Some(&combined)),
                    StudyBuilderMode::Flashcards => {
                        build_flashcards_prompt(&format!("{topic}\n\n{combined}"), 6)
                    }
                    StudyBuilderMode::Checklist => {
                        build_checklist_prompt(&format!("{topic}\n\n{combined}"))
                    }
                    StudyBuilderMode::Mindmap => {
                        build_mindmap_prompt(&format!("{topic}\n\n{combined}"))
                    }
                };
                self.input = p.clone();
                self.editor_content = text_editor::Content::with_text(&p);
                self.update(Message::SendPrompt)
            }
            Message::DeleteChat(id) => {
                let _ = self.store.delete_chat(&id);
                self.chats = self.store.list_chats().unwrap_or_default();
                if self.active_chat_id.as_deref() == Some(id.as_str()) {
                    self.active_chat_id = None;
                    self.messages.clear();
                }
                Task::none()
            }
            Message::ChatSearchChanged(val) => {
                self.chat_search = val;
                Task::none()
            }
            Message::ToggleProjectsExpanded => {
                self.projects_expanded = !self.projects_expanded;
                Task::none()
            }
            Message::ToggleAddProject => {
                self.show_add_project = !self.show_add_project;
                Task::none()
            }
            Message::ProjectPathDraftChanged(val) => {
                self.project_path_draft = val;
                Task::none()
            }
            Message::AddProjectConfirm => {
                let raw = self.project_path_draft.trim().to_string();
                if raw.is_empty() {
                    return Task::none();
                }
                let p = PathBuf::from(&raw);
                let title = p
                    .file_name()
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| raw.clone());
                if let Ok(id) = self.store.create_project(&title, &raw) {
                    self.projects = self.store.list_projects().unwrap_or_default();
                    self.active_project_id = Some(id);
                    if p.exists() {
                        self.workspace_root = p;
                        self.refresh_workspace_files();
                    }
                    self.project_path_draft.clear();
                    self.show_add_project = false;
                }
                Task::none()
            }
            Message::SelectProject(id) => {
                self.active_project_id = id.clone();
                self.project_picker_open = false;
                self.diff_summary = None;
                self.refresh_workspace_files();
                if self.active_project_path().is_some() && self.side_pane_open && self.side_tab == SideTab::Review {
                    return self.load_diff_task();
                }
                Task::none()
            }

            // Window chrome controls
            Message::WindowDrag => iced::window::oldest().and_then(iced::window::drag),
            Message::WindowMinimize => {
                iced::window::oldest().and_then(|id| iced::window::minimize(id, true))
            }
            Message::WindowToggleMaximize => {
                iced::window::oldest().and_then(iced::window::toggle_maximize)
            }
            Message::WindowClose => iced::window::oldest().and_then(iced::window::close),

            // Topbar overlays
            Message::DismissPopovers => {
                if self.viewer_image_path.is_some() {
                    self.viewer_image_path = None;
                    return Task::none();
                }
                if self.show_add_attachment {
                    self.show_add_attachment = false;
                    return Task::none();
                }
                if self.command_palette_open {
                    self.command_palette_open = false;
                    return Task::none();
                }
                if self.show_add_notebook {
                    self.show_add_notebook = false;
                    return Task::none();
                }
                if self.show_add_remote_server {
                    self.show_add_remote_server = false;
                    return Task::none();
                }
                if self.settings_open {
                    self.settings_open = false;
                }
                self.overview_open = false;
                self.model_picker_open = false;
                self.composer_menu_open = false;
                self.project_picker_open = false;
                Task::none()
            }
            Message::Noop => Task::none(),
            Message::ToggleModelPicker => {
                self.model_picker_open = !self.model_picker_open;
                if self.model_picker_open {
                    self.overview_open = false;
                    self.composer_menu_open = false;
                    self.project_picker_open = false;
                }
                Task::none()
            }
            Message::ModelPickerSearchChanged(val) => {
                self.model_picker_search = val;
                Task::none()
            }
            Message::SelectInstalledModel(id) => {
                self.active_installed_id = id.clone();
                if let Some(srv_id) = id.strip_prefix("remote-srv:") {
                    return self.update(Message::SelectRemoteServer(srv_id.to_string()));
                }
                if let Some(m) = self.picker_installed_models().into_iter().find(|m| m.id == id) {
                    if m.is_remote {
                        self.settings.remote_model = m.path.clone();
                        self.settings.backend = "remote".to_string();
                    } else {
                        self.settings.model_path = m.path.clone();
                        self.settings.default_model = m.label.clone();
                        self.settings.backend = "gguf".to_string();
                    }
                    self.status_line = m.label;
                }
                self.model_picker_open = false;
                Task::none()
            }
            Message::SelectRemoteServer(id) => {
                if let Some(srv) = self.settings.remote_servers.iter().find(|s| s.id == id).cloned() {
                    self.settings.remote_active_server = srv.id.clone();
                    self.settings.remote_base_url = srv.base_url;
                    self.settings.remote_model = srv.model;
                    self.settings.remote_label = srv.label.clone();
                    self.settings.remote_api_key_env = srv.api_key_env;
                    self.settings.backend = "remote".to_string();
                    self.download_target = srv.id;
                    self.model_picker_open = false;
                    self.remote_hardware = None;
                    self.status_line = format!("Etkin sunucu: {}", srv.label);
                    return self.refresh_hardware_task();
                }
                Task::none()
            }
            Message::SelectQuickModel(id) => {
                self.settings.default_model = id.clone();
                if let Some(inst) = self.installed_models.iter().find(|m| {
                    m.id == id
                        || self
                            .catalog
                            .iter()
                            .find(|c| c.id == id)
                            .is_some_and(|c| {
                                !c.filename.is_empty()
                                    && m.path
                                        .to_ascii_lowercase()
                                        .ends_with(&c.filename.to_ascii_lowercase())
                            })
                }) {
                    self.active_installed_id = inst.id.clone();
                }
                if let Some(p) = &self.settings_path {
                    let _ = self.settings.save_to_file(p);
                }
                self.model_picker_open = false;
                self.status_line = format!("Seçili model: {id}");
                Task::none()
            }
            Message::ToggleOverview => {
                self.overview_open = !self.overview_open;
                if self.overview_open {
                    self.model_picker_open = false;
                    self.composer_menu_open = false;
                    self.project_picker_open = false;
                }
                Task::none()
            }
            Message::ToggleComposerMenu => {
                self.composer_menu_open = !self.composer_menu_open;
                if self.composer_menu_open {
                    self.project_picker_open = false;
                    self.overview_open = false;
                    self.model_picker_open = false;
                }
                Task::none()
            }
            Message::ToggleProjectPicker => {
                self.project_picker_open = !self.project_picker_open;
                if self.project_picker_open {
                    self.composer_menu_open = false;
                    self.overview_open = false;
                    self.model_picker_open = false;
                }
                Task::none()
            }
            Message::ChatScrolled(rel_y) => {
                self.show_scroll_to_bottom = rel_y < 0.96;
                Task::none()
            }
            Message::ScrollToBottom => {
                self.show_scroll_to_bottom = false;
                operation::snap_to(CHAT_SCROLL_ID, operation::RelativeOffset::END)
            }
            Message::CopyMessage(idx) => {
                if let Some(msg) = self.messages.get(idx) {
                    self.status_line = "Mesaj panoya kopyalandı".to_string();
                    return iced::clipboard::write(msg.content.clone());
                }
                Task::none()
            }
            Message::ForkFromMessage(idx) => {
                if self.messages.is_empty() || idx >= self.messages.len() {
                    return Task::none();
                }
                let branch = self.messages[..=idx].to_vec();
                let title = branch
                    .first()
                    .map(|m| format!("Çatal · {}", m.content.chars().take(28).collect::<String>()))
                    .unwrap_or_else(|| "Çatallanan sohbet".to_string());
                if let Ok(new_id) = self
                    .store
                    .create_chat(&title, self.active_project_id.as_deref())
                {
                    for m in &branch {
                        let _ = self.store.append_message(
                            &new_id,
                            &serde_json::json!({
                                "role": m.role,
                                "content": m.content,
                                "reasoning": m.reasoning,
                            }),
                        );
                    }
                    self.active_chat_id = Some(new_id);
                    self.messages = branch;
                    self.chats = self.store.list_chats().unwrap_or_default();
                    self.status_line = "Sohbet çatallandı".to_string();
                }
                Task::none()
            }
            Message::RegenerateFrom(idx) => {
                if let Some(user_prompt) = self.messages[..=idx.min(self.messages.len().saturating_sub(1))]
                    .iter()
                    .rev()
                    .find(|m| m.role == "user")
                    .map(|m| m.content.clone())
                {
                    self.input = user_prompt;
                    return self.update(Message::SendPrompt);
                }
                Task::none()
            }
            Message::ToggleSidePane => {
                self.side_pane_open = !self.side_pane_open;
                if self.side_pane_open && self.side_tab == SideTab::Review {
                    return self.load_diff_task();
                }
                if self.side_pane_open && self.side_tab == SideTab::Files {
                    self.refresh_workspace_files();
                }
                Task::none()
            }

            // Chat / Composer / Slash
            Message::InputChanged(val) => {
                self.input = val;
                Task::none()
            }
            Message::EditorAction(action) => {
                self.editor_content.perform(action);
                self.input = self.composer_text();
                Task::none()
            }
            Message::SelectSlash(trigger) => {
                match trigger.as_str() {
                    "/goal" => {
                        self.input.clear();
                        self.editor_content = text_editor::Content::new();
                        self.active_workflow_mode = Some("goal".to_string());
                        self.settings.task_rounds = self.settings.task_rounds.max(24);
                        self.status_line = "Hedef modu (/goal) etkin".to_string();
                    }
                    "/grill-me" => {
                        self.input.clear();
                        self.editor_content = text_editor::Content::new();
                        self.active_workflow_mode = Some("grill-me".to_string());
                        self.status_line = "Tasarım sorgulama (/grill-me) etkin".to_string();
                    }
                    "/boost" => {
                        self.input.clear();
                        self.editor_content = text_editor::Content::new();
                        self.settings.deep_thinking = true;
                        self.active_workflow_mode = Some("boost".to_string());
                        self.status_line = "Derin analiz (/boost) etkin".to_string();
                    }
                    "/compact" => {
                        self.active_workflow_mode = Some("compact".to_string());
                        if !self.messages.is_empty() {
                            let p = "Mevcut konuşmayı kısa ve net bir devir özeti haline getir (kararlar, tamamlananlar, riskler ve kalan adımlar).";
                            self.input = p.to_string();
                            self.editor_content = text_editor::Content::with_text(p);
                            return self.update(Message::SendPrompt);
                        }
                        self.input.clear();
                        self.editor_content = text_editor::Content::new();
                    }
                    "/teamwork" => {
                        self.input.clear();
                        self.editor_content = text_editor::Content::new();
                        self.active_workflow_mode = Some("teamwork".to_string());
                        self.status_line = "Ekip çalışması (/teamwork) etkin".to_string();
                    }
                    "/learn" => {
                        self.input.clear();
                        self.editor_content = text_editor::Content::new();
                        self.guided_learning = true;
                        self.active_workflow_mode = Some("learn".to_string());
                        self.status_line = "Rehberli öğrenme (/learn) etkin".to_string();
                    }
                    "/browser" => {
                        self.input.clear();
                        self.editor_content = text_editor::Content::new();
                        self.settings.tools_enabled = true;
                        self.active_workflow_mode = Some("browser".to_string());
                        self.status_line = "Web araştırma (/browser) etkin".to_string();
                    }
                    "/swarm" => {
                        self.input.clear();
                        self.editor_content = text_editor::Content::new();
                        self.settings.tools_enabled = true;
                        self.active_workflow_mode = Some("swarm".to_string());
                        self.status_line = "Paralel görev (/swarm) etkin".to_string();
                    }
                    "/compare" => {
                        self.input.clear();
                        self.editor_content = text_editor::Content::new();
                        self.active_workflow_mode = Some("compare".to_string());
                        self.status_line = "Model karşılaştırma (/compare) etkin".to_string();
                    }
                    "/plan" => {
                        self.settings.plan_mode = !self.settings.plan_mode;
                        self.input.clear();
                    }
                    "/quiz" => {
                        self.input.clear();
                        self.editor_content = text_editor::Content::new();
                        self.study_builder.open = true;
                        self.study_builder.mode = StudyBuilderMode::Quiz;
                    }
                    "/flashcards" => {
                        self.input.clear();
                        self.editor_content = text_editor::Content::new();
                        self.study_builder.open = true;
                        self.study_builder.mode = StudyBuilderMode::Flashcards;
                    }
                    "/checklist" => {
                        self.input.clear();
                        self.editor_content = text_editor::Content::new();
                        self.study_builder.open = true;
                        self.study_builder.mode = StudyBuilderMode::Checklist;
                    }
                    "/mindmap" => {
                        self.input.clear();
                        self.editor_content = text_editor::Content::new();
                        self.study_builder.open = true;
                        self.study_builder.mode = StudyBuilderMode::Mindmap;
                    }
                    "/diff" => {
                        self.input.clear();
                        self.side_pane_open = true;
                        self.side_tab = SideTab::Review;
                        return self.load_diff_task();
                    }
                    "/files" => {
                        self.input.clear();
                        self.side_pane_open = true;
                        self.side_tab = SideTab::Files;
                        self.refresh_workspace_files();
                    }
                    "/terminal" => {
                        self.input.clear();
                        self.side_pane_open = true;
                        self.side_tab = SideTab::Terminal;
                    }
                    "/models" => {
                        self.input.clear();
                        self.settings_open = true;
                        self.settings_section = SettingsSection::Models;
                    }
                    "/settings" => {
                        self.input.clear();
                        self.settings_open = true;
                        self.settings_section = SettingsSection::General;
                    }
                    "/clear" => {
                        self.input.clear();
                        return self.update(Message::NewChat);
                    }
                    _ => {
                        self.input = format!("{trigger} ");
                    }
                }
                Task::none()
            }
            Message::UseStarterPrompt(prompt) => {
                self.input = prompt;
                self.update(Message::SendPrompt)
            }
            Message::TogglePlan => {
                self.settings.plan_mode = !self.settings.plan_mode;
                if let Some(p) = &self.settings_path {
                    let _ = self.settings.save_to_file(p);
                }
                Task::none()
            }
            Message::ToggleDeepThinking => {
                self.settings.deep_thinking = !self.settings.deep_thinking;
                if let Some(p) = &self.settings_path {
                    let _ = self.settings.save_to_file(p);
                }
                Task::none()
            }
            Message::ToggleTools => {
                self.settings.tools_enabled = !self.settings.tools_enabled;
                if let Some(p) = &self.settings_path {
                    let _ = self.settings.save_to_file(p);
                }
                Task::none()
            }
            Message::ToggleWebSearch => {
                self.settings.web_search_enabled = !self.settings.web_search_enabled;
                if let Some(p) = &self.settings_path {
                    let _ = self.settings.save_to_file(p);
                }
                Task::none()
            }
            Message::SetWebSearchProvider(val) => {
                self.settings.web_search_provider = val;
                if let Some(p) = &self.settings_path {
                    let _ = self.settings.save_to_file(p);
                }
                Task::none()
            }
            Message::SetWebSearchApiKeyEnv(val) => {
                self.settings.web_search_api_key_env = val;
                if let Some(p) = &self.settings_path {
                    let _ = self.settings.save_to_file(p);
                }
                Task::none()
            }
            Message::SetSearxngUrl(val) => {
                self.settings.searxng_url = val;
                if let Some(p) = &self.settings_path {
                    let _ = self.settings.save_to_file(p);
                }
                Task::none()
            }
            Message::SetWebResearchPages(n) => {
                self.settings.web_research_pages = n.min(10);
                if let Some(p) = &self.settings_path {
                    let _ = self.settings.save_to_file(p);
                }
                Task::none()
            }
            Message::ToggleAddAttachment => {
                self.show_add_attachment = !self.show_add_attachment;
                self.composer_menu_open = false;
                Task::none()
            }
            Message::AttachmentPathDraftChanged(val) => {
                self.attachment_path_draft = val;
                Task::none()
            }
            Message::AttachFileConfirm => {
                let raw = self.attachment_path_draft.trim().trim_matches('"').to_string();
                if raw.is_empty() {
                    return Task::none();
                }
                let p = PathBuf::from(&raw);
                match load_chat_attachment(&p) {
                    Ok(att) => {
                        let name = att.name.clone();
                        self.chat_attachments.push(att);
                        self.attachment_path_draft.clear();
                        self.show_add_attachment = false;
                        self.status_line = format!("Ek dosya eklendi: {name}");
                    }
                    Err(err) => {
                        self.status_line = format!("Ek dosya hatası: {err}");
                    }
                }
                Task::none()
            }
            Message::RemoveAttachment(id) => {
                self.chat_attachments.retain(|a| a.id != id);
                Task::none()
            }
            Message::OpenImageViewer(path) => {
                self.viewer_image_path = Some(path);
                self.viewer_image_zoom = 1.0;
                Task::none()
            }
            Message::CloseImageViewer => {
                self.viewer_image_path = None;
                Task::none()
            }
            Message::ImageViewerZoom(delta) => {
                self.viewer_image_zoom = (self.viewer_image_zoom + delta).clamp(0.25, 3.0);
                Task::none()
            }
            Message::WebSearchCompleted {
                prompt,
                result,
                pages,
            } => {
                let web_ctx = match result {
                    Ok(results) if results.is_empty() => {
                        if let Some(last) = self.messages.last_mut().filter(|m| m.role == "assistant") {
                            last.activity_groups.retain(|g| !g.title.starts_with("Web aranıyor"));
                        }
                        None
                    }
                    Ok(results) => {
                        let mut ctx = format_web_context(&prompt, &results);
                        let eff_ctx = if self.settings.context == 0 {
                            8192usize
                        } else {
                            self.settings.context as usize
                        };
                        let total_web_budget = (eff_ctx * 3 / 2).clamp(3_000, 14_000);
                        let ok_count = pages.iter().filter(|(_, r)| r.is_ok()).count().max(1);
                        let per_page_cap = (total_web_budget / ok_count).clamp(400, 2_800);
                        let mut used_web_chars = ctx.chars().count();
                        if let Some(last) = self.messages.last_mut().filter(|m| m.role == "assistant") {
                            if let Some(group) = last.activity_groups.first_mut() {
                                let ok_pages = pages.iter().filter(|(_, r)| r.is_ok()).count();
                                group.title = if ok_pages > 0 {
                                    format!("Web araması ({} sonuç, {} sayfa okundu)", results.len(), ok_pages)
                                } else {
                                    format!("Web araması ({} sonuç)", results.len())
                                };
                                group.items.retain(|it| it.kind == ActivityKind::Thinking);
                                for r in &results {
                                    group.items.push(ActivityEntry {
                                        kind: ActivityKind::Web,
                                        label: r.title.clone(),
                                        target: r.url.clone(),
                                        line_range: None,
                                        added: None,
                                        removed: None,
                                        detail: r.snippet.clone(),
                                        expanded: false,
                                        done: true,
                                    });
                                }
                                for (purl, pres) in &pages {
                                    match pres {
                                        Ok(excerpt) => {
                                            if used_web_chars < total_web_budget {
                                                let room = total_web_budget - used_web_chars;
                                                let clipped: String = excerpt
                                                    .chars()
                                                    .take(per_page_cap.min(room))
                                                    .collect();
                                                used_web_chars += clipped.chars().count();
                                                ctx.push_str(&format!(
                                                    "\n--- Sayfa içeriği ({purl}) ---\n{clipped}\n"
                                                ));
                                            }
                                            group.items.push(ActivityEntry {
                                                kind: ActivityKind::Web,
                                                label: format!("Sayfa okundu ({} kar.)", excerpt.chars().count()),
                                                target: purl.clone(),
                                                line_range: None,
                                                added: None,
                                                removed: None,
                                                detail: excerpt.chars().take(600).collect(),
                                                expanded: false,
                                                done: true,
                                            });
                                        }
                                        Err(e) => {
                                            group.items.push(ActivityEntry {
                                                kind: ActivityKind::Web,
                                                label: "Sayfa okunamadı".to_string(),
                                                target: purl.clone(),
                                                line_range: None,
                                                added: None,
                                                removed: None,
                                                detail: e.clone(),
                                                expanded: false,
                                                done: true,
                                            });
                                        }
                                    }
                                }
                            }
                        }
                        self.status_line = format!("{} web kaynağı bulundu, yanıt akıyor…", results.len());
                        Some(ctx)
                    }
                    Err(err) => {
                        if let Some(last) = self.messages.last_mut().filter(|m| m.role == "assistant") {
                            if let Some(group) = last.activity_groups.first_mut() {
                                group.title = "Web araması başarısız".to_string();
                                if let Some(entry) = group.items.first_mut() {
                                    entry.label = "Arama yapılamadı".to_string();
                                    entry.detail = err.clone();
                                    entry.done = true;
                                }
                            }
                        }
                        self.status_line = format!("Web araması başarısız: {err}");
                        Some(format!(
                            "Web araması başarısız oldu ({err}). Kullanıcıya gerçek web araması yapılamadığını açıkça söyle ve uydurma bağlantı/kaynak verme."
                        ))
                    }
                };
                if let Some((base_url, api_key, model)) = self.resolve_chat_endpoint() {
                    return self.start_model_turn(prompt, base_url, api_key, model, web_ctx);
                }
                self.streaming = false;
                self.stream_started_at = None;
                if let Some(last) = self.messages.last_mut().filter(|m| m.role == "assistant") {
                    for g in &mut last.activity_groups {
                        for it in &mut g.items {
                            it.done = true;
                        }
                    }
                }
                Task::none()
            }
            Message::ToggleReasoning(idx) => {
                if let Some(msg) = self.messages.get_mut(idx) {
                    msg.reasoning_expanded = !msg.reasoning_expanded;
                }
                Task::none()
            }
            Message::ToggleActivityRoot(idx) => {
                if let Some(msg) = self.messages.get_mut(idx) {
                    msg.activity_root_expanded = !msg.activity_root_expanded;
                }
                Task::none()
            }
            Message::ToggleActivityGroup(msg_idx, grp_idx) => {
                if let Some(grp) = self
                    .messages
                    .get_mut(msg_idx)
                    .and_then(|m| m.activity_groups.get_mut(grp_idx))
                {
                    grp.expanded = !grp.expanded;
                }
                Task::none()
            }
            Message::ToggleActivityItem(msg_idx, grp_idx, item_idx) => {
                if let Some(item) = self
                    .messages
                    .get_mut(msg_idx)
                    .and_then(|m| m.activity_groups.get_mut(grp_idx))
                    .and_then(|g| g.items.get_mut(item_idx))
                {
                    item.expanded = !item.expanded;
                }
                Task::none()
            }
            Message::OpenLink(_uri) => Task::none(),
            Message::SendPrompt => {
                let prompt = self.composer_text().trim().to_string();
                let fallback = self.input.trim().to_string();
                let prompt = if !prompt.is_empty() { prompt } else { fallback };
                if prompt.is_empty() || self.streaming {
                    return Task::none();
                }
                let chat_id = match &self.active_chat_id {
                    Some(id) => id.clone(),
                    None => {
                        let title: String = prompt.chars().take(44).collect();
                        match self.store.create_chat_in_notebook(
                            &title,
                            self.active_project_id.as_deref(),
                            self.active_notebook_id.as_deref(),
                        ) {
                            Ok(id) => {
                                self.active_chat_id = Some(id.clone());
                                self.chats = self.store.list_chats().unwrap_or_default();
                                id
                            }
                            Err(err) => {
                                self.status_line = format!("Kayıt hatası: {err}");
                                return Task::none();
                            }
                        }
                    }
                };
                self.input.clear();
                self.editor_content = text_editor::Content::new();
                self.messages.push(UiMessage::user(&prompt));
                let _ = self.store.append_message(
                    &chat_id,
                    &serde_json::json!({"role": "user", "content": prompt}),
                );

                let Some((base_url, api_key, model)) = self.resolve_chat_endpoint() else {
                    if self.settings.backend == "remote" {
                        let reply = "Aktif bir Uzak GPU veya ortam değişkeni uç noktası yapılandırılmamış.\n\n**Ayarlar → Genel → Uzak GPU** sekmesinden Colab JSON bağlantısını ekleyip etkinleştirin.";
                        self.messages.push(UiMessage::assistant(reply, ""));
                        let _ = self.store.append_message(
                            &chat_id,
                            &serde_json::json!({"role": "assistant", "content": reply}),
                        );
                        self.status_line = "Uzak uç nokta yapılandırılmadı".to_string();
                        return Task::none();
                    }
                    // Local GGUF mode: try auto-starting llama-server if binary & model exist.
                    let data_dir = user_data_dir();
                    let found_bin = find_local_engine_binary(
                        self.repo_root.as_deref(),
                        data_dir.as_deref(),
                        &self.engine_install_backend,
                    );
                    let found_model = self.resolve_local_gguf_path();
                    match (found_bin, found_model) {
                        (Some((backend, bin)), Some(model_path)) => {
                            if let Some(old) = self.local_engine_handle.take() {
                                old.stop();
                                if let Some(rt) = writable_runtime_dir(self.repo_root.as_deref()) {
                                    let _ = std::fs::remove_file(rt.join("local_engine.pid"));
                                }
                            }
                            let mut starting_msg = UiMessage::assistant("", "");
                            starting_msg.activity_root_expanded = true;
                            starting_msg.activity_groups.push(ActivityGroup {
                                title: format!("Yerel motor başlatılıyor · {backend}"),
                                expanded: true,
                                items: vec![ActivityEntry {
                                    kind: ActivityKind::Info,
                                    label: "llama-server yükleniyor".to_string(),
                                    target: model_path
                                        .file_name()
                                        .map(|n| n.to_string_lossy().to_string())
                                        .unwrap_or_default(),
                                    line_range: None,
                                    added: None,
                                    removed: None,
                                    detail: String::new(),
                                    expanded: false,
                                    done: false,
                                }],
                            });
                            self.messages.push(starting_msg);
                            self.streaming = true;
                            self.stream_started_at = Some(Instant::now());
                            self.local_engine_busy = true;
                            self.pending_local_prompt = Some(prompt);
                            self.status_line = "Yerel llama.cpp motoru yükleniyor…".to_string();
                            let client = self.http.clone();
                            let settings = self.settings.clone();
                            return Task::perform(
                                start_local_engine(client, bin, backend, model_path, settings),
                                Message::LocalEngineStarted,
                            );
                        }
                        (None, _) => {
                            let reply = "Yerel `llama.cpp` motoru (`llama-server`) henüz kurulu değil.\n\n**Ayarlar → Genel → Temel → Çalışma motoru kurulumu** altından **İndir** düğmesine tıklayıp motoru kurun (CPU / Vulkan / CUDA), ardından tekrar deneyin.";
                            self.messages.push(UiMessage::assistant(reply, ""));
                            let _ = self.store.append_message(
                                &chat_id,
                                &serde_json::json!({"role": "assistant", "content": reply}),
                            );
                            self.status_line = "Yerel motor kurulu değil".to_string();
                            return Task::none();
                        }
                        (Some(_), None) => {
                            let reply = "Yerel `llama.cpp` motoru hazır, ancak yüklü bir `.gguf` model seçili değil.\n\n**Ayarlar → Modeller** sayfasından bir model indirin veya **+ Yerel model ekle** ile mevcut `.gguf` dosyanızı seçin.";
                            self.messages.push(UiMessage::assistant(reply, ""));
                            let _ = self.store.append_message(
                                &chat_id,
                                &serde_json::json!({"role": "assistant", "content": reply}),
                            );
                            self.status_line = "Yerel GGUF model bulunamadı".to_string();
                            return Task::none();
                        }
                    }
                };

                let do_web_search = (self.settings.web_search_enabled
                    || self.active_workflow_mode.as_deref() == Some("browser"))
                    && !should_skip_web_search(&prompt)
                    && !should_skip_web_search(&refine_search_query(&prompt));

                let mut initial_msg = UiMessage::assistant("", "");
                initial_msg.activity_root_expanded = do_web_search;
                if do_web_search {
                    initial_msg.activity_groups.push(ActivityGroup {
                        title: "Web aranıyor…".to_string(),
                        expanded: true,
                        items: vec![ActivityEntry {
                            kind: ActivityKind::Web,
                            label: "Sorgu gönderiliyor".to_string(),
                            target: prompt.clone(),
                            line_range: None,
                            added: None,
                            removed: None,
                            detail: String::new(),
                            expanded: false,
                            done: false,
                        }],
                    });
                }
                self.messages.push(initial_msg);
                self.streaming = true;
                self.stream_started_at = Some(Instant::now());
                self.last_stream_model = model.clone();

                if do_web_search {
                    return self.spawn_web_search_task(prompt);
                }

                self.status_line = "Yanıt akışı sürüyor…".to_string();
                self.start_model_turn(prompt, base_url, api_key, model, None)
            }
            Message::StreamChunk(result) => {
                match result {
                    Ok(SseEvent::Reasoning(chunk)) => {
                        let last = self.ensure_assistant_tail();
                        let was_empty = last.reasoning.is_empty();
                        last.activity_groups.retain(|g| {
                            !g.title.starts_with("Yerel motor başlatılıyor")
                                && !g.title.starts_with("Yerel motor hazır")
                                && !g.title.starts_with("Model hazırlanıyor")
                                && !g.title.starts_with("Model hazır")
                                && !g.title.starts_with("Model yanıtı üretiliyor")
                                && !g.title.starts_with("Model düşünüyor ve yanıt")
                        });
                        last.reasoning.push_str(&chunk);
                        if was_empty && !last.reasoning.trim().is_empty() {
                            last.activity_root_expanded = true;
                            last.reasoning_expanded = true;
                        }
                    }
                    Ok(SseEvent::Content(chunk)) => {
                        let last = self.ensure_assistant_tail();
                        last.activity_groups.retain(|g| {
                            !g.title.starts_with("Yerel motor başlatılıyor")
                                && !g.title.starts_with("Yerel motor hazır")
                                && !g.title.starts_with("Model hazırlanıyor")
                                && !g.title.starts_with("Model hazır")
                                && !g.title.starts_with("Model yanıtı üretiliyor")
                                && !g.title.starts_with("Model düşünüyor ve yanıt")
                        });
                        last.content.push_str(&chunk);
                        // Split inline <think>...</think> blocks emitted inside content into live reasoning.
                        while let Some(s_pos) = last.content.find("<think>") {
                            let after_open = s_pos + 7;
                            if let Some(rel_close) = last.content[after_open..].find("</think>") {
                                let think_body: String = last.content
                                    .drain(after_open..after_open + rel_close)
                                    .collect();
                                last.content.drain(s_pos..s_pos + 7);
                                if let Some(end_tag) = last.content[s_pos..].find("</think>") {
                                    last.content.drain(s_pos + end_tag..s_pos + end_tag + 8);
                                }
                                if !think_body.trim().is_empty() {
                                    let was_empty = last.reasoning.is_empty();
                                    last.reasoning.push_str(&think_body);
                                    if was_empty {
                                        last.activity_root_expanded = true;
                                        last.reasoning_expanded = true;
                                    }
                                }
                            } else {
                                break;
                            }
                        }
                        last.reparse();
                    }
                    Ok(SseEvent::ToolCallDelta {
                        index,
                        id,
                        name,
                        arguments_delta,
                    }) => {
                        let entry = self.pending_tool_calls.entry(index).or_default();
                        if let Some(i) = id {
                            if !i.is_empty() {
                                entry.id = i;
                            }
                        }
                        if let Some(n) = name {
                            if !n.is_empty() {
                                entry.name = n;
                            }
                        }
                        if let Some(a) = arguments_delta {
                            entry.arguments.push_str(&a);
                        }
                    }
                    Ok(SseEvent::Usage { .. }) => {}
                    Ok(SseEvent::Done) => {
                        let pending = std::mem::take(&mut self.pending_tool_calls);
                        if !pending.is_empty() && self.tool_round_count < self.settings.task_rounds {
                            let calls: Vec<PendingToolCall> = pending.into_values().collect();
                            if tool_needs_approval(&self.settings.approval_mode, &calls) {
                                self.pending_approval_tools = calls;
                                self.status_line = "Araç onayı bekleniyor…".to_string();
                                if self.settings.desktop_notifications {
                                    send_desktop_notification(
                                        "Kayriva · Onay bekleniyor",
                                        "Model bir araç çalıştırmak için onayınızı bekliyor.",
                                    );
                                }
                                return Task::none();
                            }
                            self.tool_round_count += 1;
                            let round = self.tool_round_count;
                            let root = self.active_tool_root();
                            let files = self.workspace_files.clone();
                            self.status_line = "Araçlar çalıştırılıyor…".to_string();
                            return Task::perform(
                                execute_coding_tools_async(root, files, calls, round),
                                Message::ToolRoundCompleted,
                            );
                        }
                        self.streaming = false;
                        self.status_line = "Hazır".to_string();
                        if let Some(nb_id) = self.active_notebook_id.clone() {
                            let (raw_reply, user_prompt) = {
                                let last_a = self
                                    .messages
                                    .last()
                                    .filter(|m| m.role == "assistant")
                                    .map(|m| m.content.clone())
                                    .unwrap_or_default();
                                let last_u = self
                                    .messages
                                    .iter()
                                    .rev()
                                    .find(|m| m.role == "user")
                                    .map(|m| m.content.clone())
                                    .unwrap_or_default();
                                (last_a, last_u)
                            };
                            let parsed = extract_interactive_widgets(&raw_reply);
                            let drafts = if !parsed.note_sections.is_empty() {
                                parsed.note_sections
                            } else {
                                auto_section_from_reply(&user_prompt, &parsed.clean_markdown)
                                    .into_iter()
                                    .collect()
                            };
                            if !drafts.is_empty() {
                                let now = SystemTime::now()
                                    .duration_since(UNIX_EPOCH)
                                    .map(|d| d.as_secs() as i64)
                                    .unwrap_or(0);
                                for d in drafts {
                                    let _ = self.store.add_notebook_section(
                                        &nb_id,
                                        &d.title,
                                        &d.category,
                                        &d.tags.join(" "),
                                        &d.summary,
                                        &d.content,
                                        "Sohbet",
                                        now,
                                    );
                                }
                                self.notebook_sections = self
                                    .store
                                    .list_notebook_sections(&nb_id)
                                    .unwrap_or_default();
                            }
                        }
                        let elapsed = self
                            .stream_started_at
                            .take()
                            .map(|t| t.elapsed().as_secs_f64())
                            .unwrap_or(0.0);
                        let (out_est, in_est) = {
                            let last = self.ensure_assistant_tail();
                            last.activity_elapsed_s = elapsed as f32;
                            for grp in &mut last.activity_groups {
                                for it in &mut grp.items {
                                    it.done = true;
                                }
                            }
                            let o = (last.content.len() as u64 + 3) / 4;
                            let i = 32u64;
                            (o, i)
                        };
                        self.session_input_tokens += in_est;
                        self.session_output_tokens += out_est;
                        self.session_requests += 1;
                        if elapsed > 0.0 {
                            self.last_tok_per_sec = out_est as f64 / elapsed;
                        }
                        if let Some(runtime_dir) = writable_runtime_dir(self.repo_root.as_deref()) {
                            let usage_db = runtime_dir.join("usage.sqlite");
                            let now_s = SystemTime::now()
                                .duration_since(UNIX_EPOCH)
                                .map(|d| d.as_secs())
                                .unwrap_or(0);
                            let created = format_unix_utc_iso(now_s);
                            let _ = record_usage_generation(
                                &usage_db,
                                &created,
                                &self.last_stream_model,
                                "chat",
                                in_est,
                                out_est,
                                elapsed,
                                "complete",
                            );
                        }
                        self.refresh_usage_report();
                        if let (Some(chat_id), Some(last)) =
                            (self.active_chat_id.clone(), self.messages.last())
                        {
                            if last.role == "assistant" {
                                let _ = self.store.append_message(
                                    &chat_id,
                                    &serde_json::json!({
                                        "role": "assistant",
                                        "content": last.content,
                                        "reasoning": last.reasoning,
                                        "activity_elapsed_s": last.activity_elapsed_s,
                                        "activity_groups": serialize_activity_groups(&last.activity_groups),
                                    }),
                                );
                            }
                        }
                        self.stream_abort = None;
                        if self.settings.desktop_notifications {
                            let preview: String = self
                                .messages
                                .last()
                                .map(|m| m.content.trim().chars().take(120).collect())
                                .unwrap_or_default();
                            send_desktop_notification(
                                "Kayriva · Yanıt hazır",
                                if preview.is_empty() {
                                    "Model yanıtı tamamlandı."
                                } else {
                                    &preview
                                },
                            );
                        }
                    }
                    Err(err) => {
                        self.streaming = false;
                        self.stream_abort = None;
                        self.status_line = format!("Akış hatası: {err}");
                        let last = self.ensure_assistant_tail();
                        for g in &mut last.activity_groups {
                            for it in &mut g.items {
                                it.done = true;
                            }
                        }
                        if last.content.is_empty() {
                            last.content = format!("**Hata:** {err}");
                            last.reparse();
                        }
                    }
                }
                Task::none()
            }

            Message::StopStreaming => {
                if let Some(handle) = self.stream_abort.take() {
                    handle.abort();
                }
                if self.streaming {
                    self.streaming = false;
                    self.last_stopped = true;
                    let elapsed = self
                        .stream_started_at
                        .take()
                        .map(|t| t.elapsed().as_secs_f32())
                        .unwrap_or(0.0);
                    if let Some(last) = self.messages.last_mut().filter(|m| m.role == "assistant") {
                        if elapsed > 0.0 {
                            last.activity_elapsed_s = elapsed;
                        }
                        for g in &mut last.activity_groups {
                            for it in &mut g.items {
                                it.done = true;
                            }
                        }
                        let payload = serde_json::json!({
                            "role": "assistant",
                            "content": last.content,
                            "reasoning": last.reasoning,
                            "activity_elapsed_s": last.activity_elapsed_s,
                            "activity_groups": serialize_activity_groups(&last.activity_groups),
                        });
                        if let Some(chat_id) = &self.active_chat_id {
                            let _ = self.store.append_message(chat_id, &payload);
                        }
                    }
                    self.status_line = "Yanıt durduruldu.".to_string();
                }
                Task::none()
            }
            Message::ContinueLastResponse => {
                if self.streaming {
                    return Task::none();
                }
                let Some((base_url, api_key, model)) = self.resolve_chat_endpoint() else {
                    self.status_line = "Devam etmek için aktif bir model seçin.".to_string();
                    return Task::none();
                };
                self.last_stopped = false;
                self.streaming = true;
                self.stream_started_at = Some(Instant::now());
                self.status_line = "Yanıt sürdürülüyor…".to_string();
                let mut api_messages: Vec<serde_json::Value> = vec![serde_json::json!({
                    "role": "system",
                    "content": "Kaldığın yerden devam et; önceki metni tekrarlama."
                })];
                for m in &self.messages {
                    if m.role == "user" || m.role == "assistant" {
                        api_messages.push(serde_json::json!({
                            "role": m.role,
                            "content": m.content,
                        }));
                    }
                }
                api_messages.push(serde_json::json!({
                    "role": "user",
                    "content": "Kaldığın yerden devam et."
                }));
                if let Some(last) = self.messages.last_mut().filter(|m| m.role == "assistant") {
            let step_label = if self.settings.deep_thinking {
                "Model düşünüyor ve yanıt hazırlıyor…"
            } else {
                "Model yanıtı üretiliyor…"
            };
            if !last
                .activity_groups
                .iter()
                .any(|g| g.title == step_label)
            {
                last.activity_groups.push(ActivityGroup {
                    title: step_label.to_string(),
                    expanded: false,
                    items: vec![ActivityEntry {
                        kind: ActivityKind::Thinking,
                        label: if self.settings.deep_thinking {
                            "Düşünme etkin".to_string()
                        } else {
                            "Bağlam işleniyor".to_string()
                        },
                        target: short_model_basename(&model).to_string(),
                        line_range: None,
                        added: None,
                        removed: None,
                        detail: String::new(),
                        expanded: false,
                        done: false,
                    }],
                });
            }
        }
        let req = ChatRequest {
                    model,
                    messages: api_messages,
                    temperature: self.settings.temperature,
                    max_tokens: effective_max_tokens(self.settings.max_tokens),
                    deep_thinking: self.settings.deep_thinking,
                    tools: None,
                };
                self.spawn_chat_stream(base_url, api_key, req)
            }
            // SidePane
            Message::SelectSideTab(tab) => {
                self.side_tab = tab;
                self.side_pane_open = true;
                self.overview_open = false;
                match tab {
                    SideTab::Home => {
                        self.refresh_workspace_files();
                        Task::none()
                    }
                    SideTab::Review => self.load_diff_task(),
                    SideTab::Files => {
                        self.refresh_workspace_files();
                        Task::none()
                    }
                    SideTab::Tasks => {
                        let reg = self.task_registry.clone();
                        Task::perform(async move { reg.list().await }, Message::TasksRefreshed)
                    }
                    SideTab::Terminal => Task::none(),
                    SideTab::Notebook => {
                        if self.notebook_content.is_empty() && !self.notebook_dirty {
                            self.load_notebook();
                        }
                        Task::none()
                    }
                }
            }
            Message::RefreshDiff => self.load_diff_task(),
            Message::DiffLoaded(res) => {
                match res {
                    Ok(summary) => self.diff_summary = Some(summary),
                    Err(err) => self.status_line = format!("Diff hatası: {err}"),
                }
                Task::none()
            }
            Message::FileSearchChanged(val) => {
                self.file_search = val;
                Task::none()
            }
            Message::OpenWorkspaceFile(rel) => {
                let root = self.active_tool_root();
                let abs = root.join(&rel);
                if is_image_path(&abs) && abs.is_file() {
                    self.viewer_image_path = Some(abs.to_string_lossy().to_string());
                    self.viewer_image_zoom = 1.0;
                    return Task::none();
                }
                let rel_clone = rel.clone();
                Task::perform(
                    async move {
                        let text = read_text_file(&root, &rel_clone, 256 * 1024)
                            .await
                            .map_err(|e| e.to_string())?;
                        Ok((rel_clone, text))
                    },
                    Message::FileLoaded,
                )
            }
            Message::FileLoaded(res) => {
                match res {
                    Ok((path, content)) => {
                        self.opened_file_markdown = if path.to_lowercase().ends_with(".md") {
                            markdown::parse(&content).collect()
                        } else {
                            Vec::new()
                        };
                        self.opened_file_editor = text_editor::Content::with_text(&content);
                        self.opened_file_path = Some(path);
                        self.opened_file_content = content;
                        self.editing_opened_file = false;
                        self.opened_file_dirty = false;
                    }
                    Err(err) => self.status_line = format!("Dosya okunamadı: {err}"),
                }
                Task::none()
            }
            Message::ToggleNewFile => {
                self.show_new_file = !self.show_new_file;
                if self.show_new_file {
                    self.side_pane_open = true;
                    self.side_tab = SideTab::Files;
                }
                Task::none()
            }
            Message::NewFilePathChanged(v) => {
                self.new_file_path_draft = v;
                Task::none()
            }
            Message::ConfirmCreateFile => {
                let rel = self.new_file_path_draft.trim().to_string();
                let root = self
                    .active_project_path()
                    .unwrap_or_else(|| self.workspace_root.clone());
                match resolve_workspace_path(&root, &rel) {
                    Ok(full) => {
                        if let Some(parent) = full.parent() {
                            let _ = std::fs::create_dir_all(parent);
                        }
                        if let Err(e) = std::fs::write(&full, "") {
                            self.status_line = format!("Dosya oluşturulamadı: {e}");
                            return Task::none();
                        }
                        self.opened_file_path = Some(rel.clone());
                        self.opened_file_content = String::new();
                        self.opened_file_markdown = Vec::new();
                        self.opened_file_editor = text_editor::Content::new();
                        self.editing_opened_file = true;
                        self.opened_file_dirty = false;
                        self.new_file_path_draft.clear();
                        self.show_new_file = false;
                        self.side_pane_open = true;
                        self.side_tab = SideTab::Files;
                        self.refresh_workspace_files();
                        self.status_line = format!("Oluşturuldu: {rel}");
                        return self.load_diff_task();
                    }
                    Err(e) => {
                        self.status_line = format!("Geçersiz yol: {e}");
                    }
                }
                Task::none()
            }
            Message::ToggleEditFile => {
                if !self.editing_opened_file {
                    self.opened_file_editor =
                        text_editor::Content::with_text(&self.opened_file_content);
                }
                self.editing_opened_file = !self.editing_opened_file;
                Task::none()
            }
            Message::FileEditorAction(action) => {
                let is_edit = action.is_edit();
                self.opened_file_editor.perform(action);
                if is_edit {
                    self.opened_file_dirty = true;
                }
                Task::none()
            }
            Message::SaveOpenedFile => {
                let Some(rel) = self.opened_file_path.clone() else {
                    return Task::none();
                };
                let root = self
                    .active_project_path()
                    .unwrap_or_else(|| self.workspace_root.clone());
                let content = self.opened_file_editor.text();
                match resolve_workspace_path(&root, &rel)
                    .and_then(|p| Ok(std::fs::write(p, &content)?))
                {
                    Ok(_) => {
                        self.opened_file_content = content.clone();
                        self.opened_file_markdown = if rel.to_lowercase().ends_with(".md") {
                            markdown::parse(&content).collect()
                        } else {
                            Vec::new()
                        };
                        self.opened_file_dirty = false;
                        self.editing_opened_file = false;
                        self.status_line = format!("Kaydedildi: {rel}");
                        return self.load_diff_task();
                    }
                    Err(e) => {
                        self.status_line = format!("Kaydedilemedi: {e}");
                    }
                }
                Task::none()
            }
            Message::TerminalInputChanged(val) => {
                self.terminal_input = val;
                Task::none()
            }
            Message::RunTerminalCommand => {
                let cmd = self.terminal_input.trim().to_string();
                if cmd.is_empty() {
                    return Task::none();
                }
                self.terminal_input.clear();
                let cur_cwd_str = self.terminal_cwd.to_string_lossy().to_string();
                if let Some(rest) = cmd.strip_prefix("cd ").or_else(|| (cmd == "cd").then_some("~")) {
                    let target_raw = rest.trim();
                    let next = if target_raw == "~" || target_raw.is_empty() {
                        std::env::var_os("HOME")
                            .map(PathBuf::from)
                            .unwrap_or_else(|| self.terminal_cwd.clone())
                    } else {
                        let p = PathBuf::from(target_raw);
                        if p.is_absolute() {
                            p
                        } else {
                            self.terminal_cwd.join(p)
                        }
                    };
                    if next.is_dir() {
                        self.terminal_cwd = next.canonicalize().unwrap_or(next);
                        self.terminal_history.push(TerminalEntry {
                            cwd: cur_cwd_str,
                            command: cmd,
                            output: String::new(),
                        });
                    } else {
                        let err_msg = format!("cd: {target_raw}: Klasör bulunamadı");
                        self.terminal_history.push(TerminalEntry {
                            cwd: cur_cwd_str,
                            command: cmd,
                            output: err_msg,
                        });
                    }
                    return Task::none();
                }

                let cwd = self.terminal_cwd.clone();
                let cmd_clone = cmd.clone();
                let hist_cwd = cur_cwd_str;
                self.terminal_history.push(TerminalEntry {
                    cwd: hist_cwd,
                    command: cmd.clone(),
                    output: "Çalışıyor…".to_string(),
                });
                let reg = self.task_registry.clone();
                let id = format!(
                    "term-{}",
                    SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_millis()
                );
                let title = format!("Terminal: {cmd}");
                Task::perform(
                    async move {
                        reg.spawn_background_command(&id, title, &cwd, cmd_clone).await;
                        tokio::time::sleep(std::time::Duration::from_millis(250)).await;
                        reg.list().await
                    },
                    Message::TasksRefreshed,
                )
            }
            Message::ClearTerminal => {
                self.terminal_output.clear();
                self.terminal_history.clear();
                Task::none()
            }
            Message::TasksRefreshed(list) => {
                if let Some(latest_term) = list
                    .iter()
                    .filter(|t| t.id.starts_with("term-"))
                    .max_by_key(|t| t.id.clone())
                {
                    let joined = latest_term.log_tail.join("\n");
                    if let Some(last) = self.terminal_history.last_mut() {
                        last.output = joined.clone();
                    }
                    self.terminal_output = joined;
                }
                self.tasks_snapshot = list;
                Task::none()
            }
            Message::CancelTask(id) => {
                let reg = self.task_registry.clone();
                Task::perform(
                    async move {
                        let _ = reg.cancel(&id).await;
                        reg.list().await
                    },
                    Message::TasksRefreshed,
                )
            }

            // Settings
            Message::OpenSettings(sec) => {
                self.settings_open = true;
                self.settings_section = sec;
                self.model_picker_open = false;
                self.overview_open = false;
                self.remote_status_note.clear();
                if sec == SettingsSection::Usage {
                    self.refresh_usage_report();
                }
                Task::none()
            }
            Message::CloseSettings => {
                self.settings_open = false;
                self.remote_status_note.clear();
                Task::none()
            }
            Message::DismissNotice => {
                self.remote_status_note.clear();
                Task::none()
            }
            Message::SelectGeneralSubTab(tab) => {
                self.general_sub_tab = tab;
                self.remote_status_note.clear();
                if tab == GeneralSubTab::MemorySpeed {
                    return self.refresh_hardware_task();
                }
                Task::none()
            }
            Message::SelectGuideSubTab(tab) => {
                self.guide_sub_tab = tab;
                Task::none()
            }
            Message::SaveSettings => {
                if let Some(path) = &self.settings_path {
                    match self.settings.save_to_file(path) {
                        Ok(()) => self.status_line = "Ayarlar kaydedildi".to_string(),
                        Err(e) => self.status_line = format!("Kayıt hatası: {e}"),
                    }
                } else {
                    self.status_line = "Ayarlar bellekte güncellendi".to_string();
                }
                Task::none()
            }
            Message::SetLanguage(lang) => {
                self.settings.language = lang;
                if let Some(path) = &self.settings_path {
                    let _ = self.settings.save_to_file(path);
                }
                Task::none()
            }
            Message::SetBackend(b) => {
                self.settings.backend = b;
                Task::none()
            }
            Message::SetAcceleration(a) => {
                self.settings.acceleration = a.clone();
                self.acceleration = a;
                Task::none()
            }
            Message::SetKvCache(kv) => {
                self.settings.kv_cache = kv.clone();
                self.kv_cache = kv;
                Task::none()
            }
            Message::SetMemoryProfile(p) => {
                self.settings.memory_profile = p.clone();
                self.memory_profile = p;
                Task::none()
            }
            Message::SetRamBudget(v) => {
                self.settings.ram_budget_gb = v;
                Task::none()
            }
            Message::SetVramBudget(v) => {
                self.settings.vram_budget_gb = v;
                Task::none()
            }
            Message::SetGpuLayers(v) => {
                self.settings.gpu_layers = v;
                Task::none()
            }
            Message::SetThreads(v) => {
                self.settings.threads = v;
                Task::none()
            }
            Message::SetTaskRounds(v) => {
                self.settings.task_rounds = v;
                Task::none()
            }
            Message::SetTaskMinutes(v) => {
                self.settings.task_minutes = v;
                Task::none()
            }
            Message::SetModelResidency(v) => {
                self.settings.model_residency = v;
                Task::none()
            }
            Message::SetApprovalMode(v) => {
                self.settings.approval_mode = v;
                Task::none()
            }
            Message::SetReplyDisplay(v) => {
                self.settings.reply_display = v;
                Task::none()
            }
            Message::MmprojPathChanged(v) => {
                self.settings.mmproj_path = v;
                Task::none()
            }
            Message::ToggleTransformersEnabled => {
                self.settings.transformers_enabled = !self.settings.transformers_enabled;
                Task::none()
            }
            Message::SetUsagePeriod(p) => {
                self.usage_period = p;
                self.refresh_usage_report();
                Task::none()
            }
            Message::RefreshUsage => {
                self.refresh_usage_report();
                Task::none()
            }
            Message::RefreshHardware => self.refresh_hardware_task(),
            Message::RemoteHardwareLoaded(res) => {
                match res {
                    Ok(hw) => {
                        self.remote_status_note = format!(
                            "Uzak donanım algılandı: {}",
                            hw.gpu_name.as_deref().unwrap_or(&hw.source_label)
                        );
                        self.remote_hardware = Some(hw);
                    }
                    Err(_) => {
                        self.remote_hardware = None;
                    }
                }
                Task::none()
            }
            Message::ToggleCheckUpdates => {
                self.settings.check_updates_on_startup = !self.settings.check_updates_on_startup;
                Task::none()
            }
            Message::ToggleAutoInstallUpdates => {
                self.settings.auto_install_updates = !self.settings.auto_install_updates;
                Task::none()
            }
            Message::CheckUpdatesNow => {
                if self.settings.offline {
                    self.update_status = "Çevrimdışı modda güncelleme denetlenemez.".to_string();
                    return Task::none();
                }
                let repo = if self.settings.update_repository.trim().is_empty() {
                    DEFAULT_UPDATE_REPO.to_string()
                } else {
                    self.settings.update_repository.clone()
                };
                let client = self.http.clone();
                let cur = env!("CARGO_PKG_VERSION").to_string();
                self.update_busy = true;
                self.update_status = "GitHub sürümleri kontrol ediliyor…".to_string();
                Task::perform(
                    async move { check_github_update(&client, &repo, &cur, false).await },
                    Message::UpdateCheckCompleted,
                )
            }
            Message::UpdateCheckCompleted(res) => {
                self.update_busy = false;
                match res {
                    Ok(UpdateCheckOutcome::UpToDate { current, latest }) => {
                        self.update_available = None;
                        self.update_status = format!("Güncelsiniz (mevcut: v{current}, en yeni: v{latest}).");
                    }
                    Ok(UpdateCheckOutcome::Available(info)) => {
                        let tag = info.tag.clone();
                        let should_auto = self.settings.auto_install_updates
                            && info.asset.is_some()
                            && self.update_downloaded_path.is_none();
                        self.update_status = if should_auto {
                            format!("Yeni sürüm bulundu ({tag}); otomatik indiriliyor…")
                        } else {
                            format!("Yeni sürüm mevcut: {tag}")
                        };
                        self.update_available = Some(info);
                        if should_auto {
                            return Task::done(Message::DownloadUpdateNow);
                        }
                    }
                    Err(err) => {
                        self.update_status = format!("Hata: {err}");
                    }
                }
                Task::none()
            }
            Message::DownloadUpdateNow => {
                let Some(rel) = self.update_available.clone() else {
                    return Task::none();
                };
                let Some(dest_dir) = user_data_dir()
                    .or_else(|| self.repo_root.clone())
                    .map(|d| d.join("updates"))
                else {
                    self.update_status = "İndirme klasörü bulunamadı.".to_string();
                    return Task::none();
                };
                let client = self.http.clone();
                self.update_busy = true;
                self.update_status = "Paket indiriliyor ve SHA-256 doğrulanıyor…".to_string();
                Task::perform(
                    async move {
                        let (path, verified) = download_verified_update(&client, &rel, &dest_dir).await?;
                        Ok((path.to_string_lossy().to_string(), verified))
                    },
                    Message::UpdateDownloadCompleted,
                )
            }
            Message::UpdateDownloadCompleted(res) => {
                self.update_busy = false;
                match res {
                    Ok((path, verified)) => {
                        let tag = if verified {
                            "SHA-256 doğrulandı"
                        } else {
                            "SHA256SUMS bulunamadı"
                        };
                        self.update_status = format!(
                            "İndirildi ({tag}). Şimdi kur ve yeniden başlat düğmesiyle geçebilirsin."
                        );
                        if self.settings.desktop_notifications {
                            send_desktop_notification(
                                "Kayriva · Güncelleme hazır",
                                &format!("Doğrulandı ({tag}); Kur ve yeniden başlat hazır."),
                            );
                        }
                        self.update_downloaded_path = Some(path);
                    }
                    Err(err) => {
                        self.update_status = format!("İndirme hatası: {err}");
                    }
                }
                Task::none()
            }
            Message::ApplyUpdateNow => {
                if let Some(p) = self.update_downloaded_path.clone() {
                    match apply_downloaded_update(Path::new(&p)) {
                        Ok(true) => {
                            self.update_status =
                                "Güncelleme başlatıldı; uygulama yeniden açılıyor…".to_string();
                            return iced::exit();
                        }
                        Ok(false) => {
                            self.update_status =
                                "Bu paket türü (.deb/.rpm) manuel kurulum gerektirir; klasör açılıyor."
                                    .to_string();
                            return Task::done(Message::OpenUpdatesFolder);
                        }
                        Err(err) => {
                            self.update_status = format!("Kurulum hatası: {err}");
                        }
                    }
                }
                Task::none()
            }
            Message::OpenUpdatesFolder => {
                if let Some(p) = &self.update_downloaded_path {
                    if let Some(dir) = Path::new(p).parent() {
                        #[cfg(target_os = "windows")]
                        let _ = std::process::Command::new("explorer").arg(dir).spawn();
                        #[cfg(target_os = "macos")]
                        let _ = std::process::Command::new("open").arg(dir).spawn();
                        #[cfg(all(unix, not(target_os = "macos")))]
                        let _ = std::process::Command::new("xdg-open").arg(dir).spawn();
                    }
                }
                Task::none()
            }
            Message::SetContext(c) => {
                self.settings.context = c;
                Task::none()
            }
            Message::SetMaxTokens(m) => {
                self.settings.max_tokens = m;
                Task::none()
            }
            Message::SetTemperature(t) => {
                self.settings.temperature = t;
                Task::none()
            }
            Message::ToggleOffline => {
                self.settings.offline = !self.settings.offline;
                Task::none()
            }
            Message::SystemPromptChanged(val) => {
                self.settings.system_prompt = val;
                Task::none()
            }
            Message::ToggleSkill(id) => {
                let cur = *self.settings.skill_enabled.get(&id).unwrap_or(&true);
                self.settings.skill_enabled.insert(id, !cur);
                Task::none()
            }
            Message::SetTeamMode(m) => {
                self.settings.team_mode = m;
                Task::none()
            }
            Message::SetTeamParallelism(n) => {
                self.settings.team_parallelism = n;
                Task::none()
            }

            // Remote GPU & Magnitude
            Message::ToggleRemoteEnabled => {
                self.settings.remote_enabled = !self.settings.remote_enabled;
                if !self.settings.remote_enabled {
                    self.download_target = "local".to_string();
                    self.remote_hardware = None;
                    return Task::none();
                }
                self.refresh_hardware_task()
            }
            Message::ToggleMagnitudeEnabled => {
                self.settings.magnitude_enabled = !self.settings.magnitude_enabled;
                Task::none()
            }
            Message::MagnitudeUrlChanged(val) => {
                self.settings.magnitude_url = val;
                Task::none()
            }
            Message::MagnitudeModelChanged(val) => {
                self.settings.magnitude_model = val;
                Task::none()
            }
            Message::ToggleAddRemoteServer => {
                self.show_add_remote_server = !self.show_add_remote_server;
                Task::none()
            }
            Message::DraftSnippetChanged(val) => {
                self.remote_draft.snippet_input = val;
                Task::none()
            }
            Message::ApplyColabSnippet => {
                if let Some(sn) = parse_colab_snippet(&self.remote_draft.snippet_input) {
                    self.remote_draft.label = sn.label;
                    self.remote_draft.base_url = sn.base_url;
                    self.remote_draft.model = sn.model;
                    self.remote_draft.session_key = sn.api_key;
                    self.remote_draft.agent = sn.agent;
                    self.remote_status_note =
                        "Colab kartı okundu (anahtar yalnızca RAM'de tutulur).".to_string();
                } else {
                    self.remote_status_note = "Geçerli bir Colab JSON kartı bulunamadı.".to_string();
                }
                Task::none()
            }
            Message::DraftLabelChanged(val) => {
                self.remote_draft.label = val;
                Task::none()
            }
            Message::DraftBaseUrlChanged(val) => {
                self.remote_draft.base_url = val;
                Task::none()
            }
            Message::DraftModelChanged(val) => {
                self.remote_draft.model = val;
                Task::none()
            }
            Message::DraftApiKeyEnvChanged(val) => {
                self.remote_draft.api_key_env = val;
                Task::none()
            }
            Message::DraftSessionKeyChanged(val) => {
                self.remote_draft.session_key = val;
                Task::none()
            }
            Message::SaveRemoteServerDraft => {
                let base_url = self
                    .remote_draft
                    .base_url
                    .trim()
                    .trim_end_matches('/')
                    .to_string();
                if base_url.is_empty()
                    || (!base_url.starts_with("http://") && !base_url.starts_with("https://"))
                {
                    self.remote_status_note =
                        "Geçerli bir http:// veya https:// sunucu URL'si gerekli.".to_string();
                    return Task::none();
                }
                let id = format!(
                    "srv-{}",
                    SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .unwrap_or_default()
                        .as_millis()
                );
                let label = if self.remote_draft.label.trim().is_empty() {
                    "Remote GPU".to_string()
                } else {
                    self.remote_draft.label.trim().to_string()
                };
                let entry = RemoteServerEntry {
                    id: id.clone(),
                    label: label.clone(),
                    base_url: base_url.clone(),
                    model: self.remote_draft.model.trim().to_string(),
                    api_key_env: self.remote_draft.api_key_env.trim().to_string(),
                    agent: self.remote_draft.agent,
                    last_download_dir: "/content/models".to_string(),
                };
                if !self.remote_draft.session_key.trim().is_empty() {
                    self.remote_session_keys
                        .insert(id.clone(), self.remote_draft.session_key.trim().to_string());
                }
                self.settings.remote_active_server = id.clone();
                self.settings.remote_base_url = entry.base_url.clone();
                self.settings.remote_model = entry.model.clone();
                self.settings.remote_label = entry.label.clone();
                self.settings.remote_enabled = true;
                self.settings.remote_servers.push(entry);
                self.download_target = id.clone();
                self.remote_draft = RemoteServerDraft::default();
                self.show_add_remote_server = false;
                self.remote_status_note = format!("Sunucu eklendi: {label} — test ediliyor…");
                self.update(Message::TestRemoteServer(id))
            }
            Message::DeleteRemoteServer(id) => {
                self.settings.remote_servers.retain(|s| s.id != id);
                self.remote_session_keys.remove(&id);
                if self.settings.remote_active_server == id {
                    self.settings.remote_active_server.clear();
                    self.settings.remote_base_url.clear();
                    self.settings.remote_model.clear();
                    self.settings.remote_label.clear();
                }
                Task::none()
            }
            Message::TestRemoteServer(id) => {
                let Some(srv) = self.settings.remote_servers.iter().find(|s| s.id == id) else {
                    return Task::none();
                };
                let client = RemoteAgentClient::new(
                    self.http.clone(),
                    srv.base_url.clone(),
                    self.resolve_remote_key(srv),
                );
                let label = srv.label.clone();
                self.remote_status_note = format!("{label} test ediliyor…");
                Task::perform(
                    async move {
                        let st = client.status().await.map_err(|e| e.to_string())?;
                        let phase = st
                            .get("model_phase")
                            .and_then(|v| v.as_str())
                            .unwrap_or("ok");
                        Ok(format!("{label} bağlı (durum: {phase})"))
                    },
                    Message::RemoteActionResult,
                )
            }
            Message::ScanRemoteModels(id) => {
                let Some(srv) = self.settings.remote_servers.iter().find(|s| s.id == id) else {
                    return Task::none();
                };
                let client = RemoteAgentClient::new(
                    self.http.clone(),
                    srv.base_url.clone(),
                    self.resolve_remote_key(srv),
                );
                self.remote_status_note = format!("{} modelleri taranıyor…", srv.label);
                Task::perform(
                    async move {
                        let res = client.list_local_models().await.map_err(|e| e.to_string())?;
                        let mut found = Vec::new();
                        if let Some(arr) = res.get("models").and_then(|v| v.as_array()) {
                            for item in arr {
                                if item.get("is_mmproj").and_then(|b| b.as_bool()).unwrap_or(false) {
                                    continue;
                                }
                                let path = item
                                    .get("path")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or_default()
                                    .to_string();
                                let name = item
                                    .get("name")
                                    .and_then(|v| v.as_str())
                                    .unwrap_or(&path)
                                    .to_string();
                                let size_bytes = item
                                    .get("size_bytes")
                                    .and_then(|v| v.as_u64())
                                    .unwrap_or(0);
                                if !path.is_empty() {
                                    found.push(InstalledModel {
                                        id: format!("remote:{path}"),
                                        label: name,
                                        path,
                                        size_bytes,
                                        is_remote: true,
                                    });
                                }
                            }
                        }
                        Ok(found)
                    },
                    Message::RemoteModelsScanned,
                )
            }
            Message::RemoteModelsScanned(res) => {
                match res {
                    Ok(list) => {
                        self.remote_status_note = format!("{} uzak model bulundu.", list.len());
                        self.remote_scanned_models = list;
                    }
                    Err(err) => {
                        self.remote_status_note = format!("Tarama hatası: {err}");
                    }
                }
                Task::none()
            }
            Message::OpenColabFolder => {
                let data_dir = user_data_dir();
                if let Some(nb_path) =
                    ensure_colab_notebook_file(self.repo_root.as_deref(), data_dir.as_deref())
                {
                    if let Some(colab) = nb_path.parent() {
                        #[cfg(target_os = "windows")]
                        let _ = std::process::Command::new("explorer").arg(colab).spawn();
                        #[cfg(target_os = "macos")]
                        let _ = std::process::Command::new("open").arg(colab).spawn();
                        #[cfg(all(unix, not(target_os = "macos")))]
                        let _ = std::process::Command::new("xdg-open").arg(colab).spawn();
                        self.remote_status_note = "colab/ klasörü açıldı.".to_string();
                    }
                }
                Task::none()
            }
            Message::CopyColabPath => {
                let data_dir = user_data_dir();
                if let Some(p) =
                    ensure_colab_notebook_file(self.repo_root.as_deref(), data_dir.as_deref())
                {
                    self.remote_status_note = "Colab defter yolu panoya kopyalandı.".to_string();
                    return iced::clipboard::write(p.to_string_lossy().to_string());
                }
                Task::none()
            }
            Message::SystemPromptEditorAction(action) => {
                self.system_prompt_editor.perform(action);
                self.settings.system_prompt = self.system_prompt_editor.text();
                Task::none()
            }
            Message::SetModelsTaskFilter(t) => {
                self.models_task_filter = t;
                Task::none()
            }
            Message::ResetModelsFilters => {
                self.models_search.clear();
                self.models_filter = ModelsFilter::All;
                self.models_brand.clear();
                self.models_max_gb = None;
                self.models_task_filter.clear();
                Task::none()
            }
            Message::ToggleAddLocalModel => {
                self.show_add_local_model = !self.show_add_local_model;
                Task::none()
            }
            Message::LocalModelPathChanged(v) => {
                self.local_model_path_draft = v;
                Task::none()
            }
            Message::ConfirmAddLocalModel => {
                let raw = self.local_model_path_draft.trim().to_string();
                let path = PathBuf::from(&raw);
                if raw.is_empty() || !path.exists() {
                    self.remote_status_note = "Geçerli bir yerel .gguf dosya yolu girin.".to_string();
                    return Task::none();
                }
                let size_bytes = std::fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
                let label = path
                    .file_stem()
                    .and_then(|s| s.to_str())
                    .unwrap_or("Yerel model")
                    .to_string();
                let entry = InstalledModel {
                    id: raw.clone(),
                    label: label.clone(),
                    path: raw,
                    size_bytes,
                    is_remote: false,
                };
                if !self.installed_models.iter().any(|m| m.id == entry.id) {
                    self.installed_models.insert(0, entry);
                }
                self.active_installed_id = path.to_string_lossy().to_string();
                self.local_model_path_draft.clear();
                self.show_add_local_model = false;
                self.remote_status_note = format!("Yerel model eklendi: {label}");
                Task::none()
            }
            Message::SelectConnectionsSubTab(tab) => {
                self.connections_sub_tab = tab;
                Task::none()
            }
            Message::ExtensionSearchChanged(v) => {
                self.extension_search = v;
                Task::none()
            }
            Message::ExtensionCategoryChanged(v) => {
                self.extension_category = v;
                Task::none()
            }
            Message::FetchMcpRegistry => {
                if self.settings.offline {
                    self.remote_status_note =
                        "Çevrimdışı mod açık: Resmi MCP Dizini'ne bağlanılmadı.".to_string();
                    return Task::none();
                }
                self.mcp_registry_loading = true;
                self.remote_status_note = "Resmi MCP Dizini taranıyor…".to_string();
                let client = self.http.clone();
                let q = self.extension_search.clone();
                Task::perform(
                    async move { fetch_official_mcp_registry(&client, &q, 30).await },
                    Message::McpRegistryLoaded,
                )
            }
            Message::McpRegistryLoaded(res) => {
                self.mcp_registry_loading = false;
                match res {
                    Ok(items) => {
                        let mut added = 0usize;
                        for item in items {
                            if !self.extension_catalog.iter().any(|e| e.id == item.id) {
                                self.extension_catalog.push(item);
                                added += 1;
                            }
                        }
                        self.remote_status_note =
                            format!("Resmi MCP Dizini'nden +{added} sunucu eklendi.");
                    }
                    Err(e) => {
                        self.remote_status_note = format!("MCP Dizini alınamadı: {e}");
                    }
                }
                Task::none()
            }
            Message::ImportLocalMcpConfigs => {
                let mut paths = Vec::new();
                if let Some(root) = &self.repo_root {
                    paths.push(root.join(".mcp.json"));
                }
                if let Some(home) = std::env::var_os("HOME")
                    .or_else(|| std::env::var_os("USERPROFILE"))
                    .map(PathBuf::from)
                {
                    paths.push(home.join(".gemini/antigravity/mcp_config.json"));
                    paths.push(home.join(".claude.json"));
                }
                let found = discover_local_mcp_configs(&paths);
                let mut added = 0usize;
                for spec in found {
                    let name = spec.get("name").and_then(|v| v.as_str()).unwrap_or("");
                    if !self
                        .settings
                        .mcp_servers
                        .iter()
                        .any(|s| s.get("name").and_then(|v| v.as_str()) == Some(name))
                    {
                        self.settings.mcp_servers.push(spec);
                        added += 1;
                    }
                }
                self.remote_status_note = if added > 0 {
                    format!("Yerel yapılandırmalardan +{added} MCP bağlantısı içe aktarıldı (kapalı).")
                } else {
                    "Yeni yerel MCP bağlantısı bulunamadı.".to_string()
                };
                Task::none()
            }
            Message::RefreshSkills => {
                self.skills_catalog =
                    discover_local_skills(&default_skill_roots(self.repo_root.as_deref()));
                self.remote_status_note =
                    format!("{} yerel beceri bulundu.", self.skills_catalog.len());
                Task::none()
            }
            Message::SkillSearchChanged(v) => {
                self.skill_search = v;
                Task::none()
            }
            Message::ToggleDesktopNotifications(val) => {
                self.settings.desktop_notifications = val;
                Task::none()
            }
            Message::ToggleGuidedLearning => {
                self.guided_learning = !self.guided_learning;
                self.composer_menu_open = false;
                self.status_line = if self.guided_learning {
                    "Rehberli öğrenme etkin".to_string()
                } else {
                    "Rehberli öğrenme kapatıldı".to_string()
                };
                Task::none()
            }
            Message::ClearWorkflowMode => {
                self.active_workflow_mode = None;
                self.status_line = String::new();
                Task::none()
            }
            Message::ToggleNotebookEdit => {
                self.notebook_editing = !self.notebook_editing;
                if self.notebook_editing {
                    self.notebook_editor = text_editor::Content::with_text(&self.notebook_content);
                } else {
                    self.notebook_markdown = markdown::parse(&self.notebook_content).collect();
                }
                Task::none()
            }
            Message::NotebookEditorAction(action) => {
                self.notebook_editor.perform(action);
                self.notebook_content = self.notebook_editor.text();
                self.notebook_markdown = markdown::parse(&self.notebook_content).collect();
                self.notebook_dirty = true;
                Task::none()
            }
            Message::SaveNotebook => {
                if let Some(path) = self.notebook_file_path() {
                    if let Some(parent) = path.parent() {
                        let _ = std::fs::create_dir_all(parent);
                    }
                    match std::fs::write(&path, &self.notebook_content) {
                        Ok(_) => {
                            self.notebook_dirty = false;
                            self.status_line = "Not defteri kaydedildi".to_string();
                        }
                        Err(e) => {
                            self.status_line = format!("Not defteri kaydedilemedi: {e}");
                        }
                    }
                }
                Task::none()
            }
            Message::SaveMessageToNotebook(idx) => {
                if let Some(msg) = self.messages.get(idx) {
                    let text_to_save = msg.content.clone();
                    self.append_to_notebook(&text_to_save);
                }
                Task::none()
            }
            Message::SaveQuizWrongToNotebook(idx) => {
                let block = self.messages.get(idx).and_then(|m| m.quiz.as_ref()).map(|q| {
                    let mut lines = vec![format!("### Yanlış Sorular · {}", q.deck.title)];
                    for (qi, question) in q.deck.questions.iter().enumerate() {
                        let ok = q.submitted.get(qi).copied().unwrap_or(false)
                            && q.answers.get(qi).copied().flatten() == Some(question.correct_index);
                        if !ok {
                            let correct_txt = question
                                .options
                                .get(question.correct_index)
                                .map(String::as_str)
                                .unwrap_or("");
                            lines.push(format!("- **Soru:** {}", question.question));
                            lines.push(format!("  - **Doğru cevap:** {correct_txt}"));
                            if !question.explanation.trim().is_empty() {
                                lines.push(format!("  - **Açıklama:** {}", question.explanation));
                            }
                        }
                    }
                    lines.join("\n")
                });
                if let Some(b) = block {
                    self.append_to_notebook(&b);
                }
                Task::none()
            }
            Message::GenerateQuizFromNotebook => {
                let source = filter_notebook_sections(&self.notebook_content, &self.notebook_filter);
                let base = if source.trim().is_empty() {
                    self.notebook_content.trim()
                } else {
                    source.trim()
                };
                let excerpt: String = base.chars().take(1500).collect();
                let topic = if excerpt.is_empty() {
                    "Notlarım"
                } else {
                    "Çalışma notlarım"
                };
                let note = if excerpt.is_empty() {
                    None
                } else {
                    Some(excerpt.as_str())
                };
                let p = build_quiz_prompt(topic, 5, "Orta", note);
                self.input = p.clone();
                self.editor_content = text_editor::Content::with_text(&p);
                self.update(Message::SendPrompt)
            }
            Message::GenerateFlashcardsFromNotebook => {
                let source = filter_notebook_sections(&self.notebook_content, &self.notebook_filter);
                let base = if source.trim().is_empty() {
                    self.notebook_content.trim()
                } else {
                    source.trim()
                };
                let excerpt: String = base.chars().take(1500).collect();
                let topic = if excerpt.is_empty() {
                    "Çalışma notlarım".to_string()
                } else {
                    format!("Aşağıdaki çalışma notları:\n{excerpt}")
                };
                let p = build_flashcards_prompt(&topic, 6);
                self.input = p.clone();
                self.editor_content = text_editor::Content::with_text(&p);
                self.update(Message::SendPrompt)
            }
            Message::NotebookFilterChanged(q) => {
                self.notebook_filter = q;
                Task::none()
            }
            Message::TogglePinMessage(idx) => {
                if let Some(m) = self.messages.get_mut(idx) {
                    m.pinned = !m.pinned;
                    self.status_line = if m.pinned {
                        "Mesaj sabitlendi".to_string()
                    } else {
                        "Mesaj sabitlemesi kaldırıldı".to_string()
                    };
                }
                Task::none()
            }
            Message::ExportChatMarkdown => {
                let title = self
                    .active_chat_id
                    .as_deref()
                    .and_then(|id| self.chats.iter().find(|c| c.id == id))
                    .map(|c| c.title.as_str())
                    .unwrap_or("Kayriva Sohbet");
                let rows: Vec<(String, String, bool)> = self
                    .messages
                    .iter()
                    .map(|m| (m.role.clone(), m.content.clone(), m.pinned))
                    .collect();
                let md = export_chat_markdown(title, &rows);
                let target = self.active_tool_root().join("kayriva-sohbet.md");
                match std::fs::write(&target, &md) {
                    Ok(()) => {
                        self.refresh_workspace_files();
                        self.status_line = format!("Sohbet dışa aktarıldı: {}", target.display());
                    }
                    Err(e) => {
                        self.status_line = format!("Sohbet dışa aktarılamadı: {e}");
                    }
                }
                Task::none()
            }
            Message::ExportChatHtml => {
                let title = self
                    .active_chat_id
                    .as_deref()
                    .and_then(|id| self.chats.iter().find(|c| c.id == id))
                    .map(|c| c.title.as_str())
                    .unwrap_or("Kayriva Sohbet");
                let rows: Vec<(String, String, bool)> = self
                    .messages
                    .iter()
                    .map(|m| (m.role.clone(), m.content.clone(), m.pinned))
                    .collect();
                let html = export_chat_html(title, &rows);
                let target = self.active_tool_root().join("kayriva-sohbet.html");
                match std::fs::write(&target, &html) {
                    Ok(()) => {
                        self.refresh_workspace_files();
                        self.status_line = format!("HTML rapor kaydedildi: {}", target.display());
                    }
                    Err(e) => {
                        self.status_line = format!("HTML rapor kaydedilemedi: {e}");
                    }
                }
                Task::none()
            }
            Message::AnimTick => {
                for m in &mut self.messages {
                    if let Some(q) = &mut m.quiz {
                        if q.reveal_progress < 1.0 {
                            q.reveal_progress = (q.reveal_progress + 0.09).min(1.0);
                        }
                    }
                }
                Task::none()
            }
            Message::QuizSelectOption(msg_idx, opt_idx) => {
                if let Some(q) = self.messages.get_mut(msg_idx).and_then(|m| m.quiz.as_mut()) {
                    let cur = q.current.min(q.deck.questions.len().saturating_sub(1));
                    if !q.finished && !q.submitted.get(cur).copied().unwrap_or(false) {
                        if let Some(slot) = q.answers.get_mut(cur) {
                            *slot = Some(opt_idx);
                        }
                    }
                }
                Task::none()
            }
            Message::QuizSubmit(msg_idx) => {
                if let Some(q) = self.messages.get_mut(msg_idx).and_then(|m| m.quiz.as_mut()) {
                    let cur = q.current.min(q.deck.questions.len().saturating_sub(1));
                    if q.answers.get(cur).copied().flatten().is_some() {
                        if let Some(sub) = q.submitted.get_mut(cur) {
                            *sub = true;
                        }
                        q.reveal_progress = 0.0;
                    }
                }
                Task::none()
            }
            Message::QuizPrev(msg_idx) => {
                if let Some(q) = self.messages.get_mut(msg_idx).and_then(|m| m.quiz.as_mut()) {
                    q.current = q.current.saturating_sub(1);
                    q.reveal_progress = 1.0;
                }
                Task::none()
            }
            Message::QuizNext(msg_idx) => {
                if let Some(q) = self.messages.get_mut(msg_idx).and_then(|m| m.quiz.as_mut()) {
                    if q.current + 1 < q.deck.questions.len() {
                        q.current += 1;
                        q.reveal_progress = 1.0;
                    }
                }
                Task::none()
            }
            Message::QuizFinish(msg_idx) => {
                let record = self.messages.get_mut(msg_idx).and_then(|m| m.quiz.as_mut()).map(|q| {
                    q.finished = true;
                    q.timer_running = false;
                    let (ok, total) = q.score();
                    let topic = if q.deck.topic.trim().is_empty() {
                        q.deck.title.clone()
                    } else {
                        q.deck.topic.clone()
                    };
                    (topic, ok, total)
                });
                if let Some((topic, ok, total)) = record {
                    let now = SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .map(|d| d.as_secs() as i64)
                        .unwrap_or(0);
                    let _ = self.store.record_quiz_result(&topic, ok, total, now);
                    self.refresh_quiz_analytics();
                }
                Task::none()
            }
            Message::QuizToggleTimer(msg_idx) => {
                if let Some(q) = self.messages.get_mut(msg_idx).and_then(|m| m.quiz.as_mut()) {
                    if q.timer_seconds_left.is_none() {
                        q.timer_seconds_left = Some(300);
                        q.timer_running = true;
                    } else if q.timer_seconds_left == Some(0) {
                        q.timer_seconds_left = Some(300);
                        q.timer_running = true;
                    } else {
                        q.timer_running = !q.timer_running;
                    }
                }
                Task::none()
            }
            Message::QuizTimerTick => {
                let mut expired = Vec::new();
                for (mi, msg) in self.messages.iter_mut().enumerate() {
                    if let Some(q) = msg.quiz.as_mut() {
                        if q.timer_running && !q.finished {
                            let left = q.timer_seconds_left.unwrap_or(0).saturating_sub(1);
                            q.timer_seconds_left = Some(left);
                            if left == 0 {
                                q.timer_running = false;
                                q.finished = true;
                                expired.push((mi, q.deck.title.clone(), q.score()));
                            }
                        }
                    }
                }
                if !expired.is_empty() {
                    let now = SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .map(|d| d.as_secs() as i64)
                        .unwrap_or(0);
                    for (_, title, (ok, total)) in &expired {
                        let _ = self.store.record_quiz_result(title, *ok, *total, now);
                    }
                    self.refresh_quiz_analytics();
                    if self.settings.desktop_notifications {
                        send_desktop_notification("Kayriva · Süre doldu", "Test süresi tamamlandı.");
                    }
                }
                if self.focus_running {
                    let left = self.focus_seconds_left.unwrap_or(0).saturating_sub(1);
                    if left == 0 {
                        self.focus_running = false;
                        self.focus_is_break = !self.focus_is_break;
                        self.focus_seconds_left = Some(if self.focus_is_break {
                            5 * 60
                        } else {
                            25 * 60
                        });
                        if self.settings.desktop_notifications {
                            let msg = if self.focus_is_break {
                                "25 dakikalık odak tamamlandı · 5 dk mola zamanı."
                            } else {
                                "Mola bitti · Yeni odak oturumuna hazır."
                            };
                            send_desktop_notification("Kayriva · Pomodoro", msg);
                        }
                    } else {
                        self.focus_seconds_left = Some(left);
                    }
                }
                Task::none()
            }
            Message::ToggleFocusTimer => {
                if self.focus_seconds_left.is_none() || self.focus_seconds_left == Some(0) {
                    self.focus_seconds_left = Some(if self.focus_is_break {
                        5 * 60
                    } else {
                        25 * 60
                    });
                }
                self.focus_running = !self.focus_running;
                Task::none()
            }
            Message::ResetFocusTimer => {
                self.focus_running = false;
                self.focus_is_break = false;
                self.focus_seconds_left = Some(25 * 60);
                Task::none()
            }
            Message::ExportAnkiTsv => {
                match self.store.list_all_srs_cards() {
                    Ok(cards) if !cards.is_empty() => {
                        let tsv = export_srs_to_anki_tsv(&cards);
                        let target = self.active_tool_root().join("kayriva-anki.tsv");
                        match std::fs::write(&target, tsv) {
                            Ok(_) => {
                                self.status_line = format!(
                                    "Anki dışa aktarıldı: {} kart → {}",
                                    cards.len(),
                                    target.display()
                                );
                            }
                            Err(e) => {
                                self.status_line = format!("Anki kaydedilemedi: {e}");
                            }
                        }
                    }
                    Ok(_) => {
                        self.status_line = "Dışa aktarılacak kart yok.".to_string();
                    }
                    Err(e) => {
                        self.status_line = format!("Kartlar okunamadı: {e}");
                    }
                }
                Task::none()
            }
            Message::ImportAnkiTsv => {
                let candidate = self
                    .opened_file_path
                    .as_deref()
                    .filter(|p| p.to_lowercase().ends_with(".tsv"))
                    .map(|p| self.active_tool_root().join(p))
                    .unwrap_or_else(|| self.active_tool_root().join("kayriva-anki.tsv"));
                match std::fs::read_to_string(&candidate) {
                    Ok(raw) => {
                        let now = SystemTime::now()
                            .duration_since(UNIX_EPOCH)
                            .map(|d| d.as_secs() as i64)
                            .unwrap_or(0);
                        match self.store.import_srs_from_tsv(&raw, now) {
                            Ok(n) => {
                                self.refresh_quiz_analytics();
                                self.status_line = format!(
                                    "Anki içe aktarıldı: {n} kart ({})",
                                    candidate.display()
                                );
                            }
                            Err(e) => {
                                self.status_line = format!("Anki içe aktarılamadı: {e}");
                            }
                        }
                    }
                    Err(e) => {
                        self.status_line =
                            format!("TSV dosyası okunamadı ({}): {e}", candidate.display());
                    }
                }
                Task::none()
            }
            Message::ExportStudySheet => {
                let cards = self.store.list_all_srs_cards().unwrap_or_default();
                let title = self
                    .active_project_path()
                    .and_then(|p| p.file_name().map(|n| format!("{} · Çalışma Föyü", n.to_string_lossy())))
                    .unwrap_or_else(|| "Kayriva Çalışma Föyü".to_string());
                let md = export_study_sheet_markdown(
                    &title,
                    &self.notebook_content,
                    &cards,
                    &self.quiz_analytics,
                );
                let target = self.active_tool_root().join("kayriva-calisma-foyu.md");
                match std::fs::write(&target, &md) {
                    Ok(_) => {
                        self.refresh_workspace_files();
                        self.status_line = format!("Çalışma föyü kaydedildi: {}", target.display());
                    }
                    Err(e) => {
                        self.status_line = format!("Çalışma föyü kaydedilemedi: {e}");
                    }
                }
                Task::none()
            }
            Message::ToggleCommandPalette => {
                self.command_palette_open = !self.command_palette_open;
                if self.command_palette_open {
                    self.command_palette_query.clear();
                    self.overview_open = false;
                    self.model_picker_open = false;
                    self.composer_menu_open = false;
                    self.project_picker_open = false;
                }
                Task::none()
            }
            Message::CommandPaletteQueryChanged(q) => {
                self.command_palette_query = q;
                Task::none()
            }
            Message::PaletteSelect(inner) => {
                self.command_palette_open = false;
                self.update(*inner)
            }
            Message::ExportWorktreePatch => {
                let source_root = self.active_tool_root();
                let target_root = self
                    .active_project_path()
                    .unwrap_or_else(|| self.workspace_root.clone());
                match export_git_patch(&source_root) {
                    Ok(patch) if patch.trim().is_empty() => {
                        self.status_line = "Dışa aktarılacak değişiklik yok.".to_string();
                    }
                    Ok(patch) => {
                        let out = target_root.join("kayriva-changes.patch");
                        match std::fs::write(&out, &patch) {
                            Ok(()) => {
                                self.refresh_workspace_files();
                                self.status_line = format!("Yama kaydedildi: {}", out.display());
                            }
                            Err(e) => {
                                self.status_line = format!("Yama kaydedilemedi: {e}");
                            }
                        }
                    }
                    Err(e) => {
                        self.status_line = format!("Yama oluşturulamadı: {e}");
                    }
                }
                Task::none()
            }
            Message::SelectMention(target) => {
                let replaced = if let Some(idx) = self.input.rfind('@') {
                    let prefix = &self.input[..idx];
                    format!("{prefix}@{target} ")
                } else {
                    format!("{} @{target} ", self.input.trim_end())
                };
                self.input = replaced;
                self.editor_content = text_editor::Content::with_text(&self.input);
                Task::none()
            }
            Message::SaveComposerAsPromptTemplate => {
                let content = self.editor_content.text().trim().to_string();
                if content.is_empty() {
                    self.status_line = "Kaydedilecek metin bulunamadı.".to_string();
                    return Task::none();
                }
                let title: String = content
                    .lines()
                    .next()
                    .unwrap_or("Şablon")
                    .chars()
                    .take(40)
                    .collect();
                match self.store.save_prompt(&title, &content) {
                    Ok(_) => {
                        self.prompt_templates = self.store.list_prompts().unwrap_or_default();
                        self.composer_menu_open = false;
                        self.status_line = format!("Şablon kaydedildi: {title}");
                    }
                    Err(e) => {
                        self.status_line = format!("Şablon kaydedilemedi: {e}");
                    }
                }
                Task::none()
            }
            Message::InsertPromptTemplate(id) => {
                if let Some(tpl) = self.prompt_templates.iter().find(|t| t.id == id).cloned() {
                    self.editor_content = text_editor::Content::with_text(&tpl.content);
                    self.input = tpl.content;
                    self.composer_menu_open = false;
                    self.command_palette_open = false;
                }
                Task::none()
            }
            Message::DeletePromptTemplate(id) => {
                if let Err(e) = self.store.delete_prompt(&id) {
                    self.status_line = format!("Şablon silinemedi: {e}");
                } else {
                    self.prompt_templates = self.store.list_prompts().unwrap_or_default();
                }
                Task::none()
            }
            Message::CreateSwarmWorktree => {
                let Some(project_path) = self.active_project_path() else {
                    self.status_line = "İzole dal için önce bir proje seçin.".to_string();
                    return Task::none();
                };
                let stamp = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map(|d| d.as_secs())
                    .unwrap_or(0);
                let branch = format!("kayriva-swarm-{stamp}");
                let wt_path = std::env::temp_dir().join(&branch);
                match create_git_worktree(&project_path, &branch, &wt_path) {
                    Ok(()) => {
                        self.active_swarm_worktree = Some((branch.clone(), wt_path));
                        self.refresh_workspace_files();
                        self.status_line = format!("İzole dal hazır: {branch}");
                        return self.load_diff_task();
                    }
                    Err(e) => {
                        self.status_line = format!("İzole dal açılamadı: {e}");
                    }
                }
                Task::none()
            }
            Message::CleanupSwarmWorktree => {
                if let Some((branch, wt_path)) = self.active_swarm_worktree.take() {
                    if let Some(project_path) = self.active_project_path() {
                        match remove_git_worktree(&project_path, &wt_path) {
                            Ok(()) => {
                                self.status_line = format!("İzole dal temizlendi: {branch}");
                            }
                            Err(e) => {
                                self.status_line = format!("İzole dal temizlenemedi: {e}");
                            }
                        }
                    } else {
                        self.status_line = format!("İzole dal bağlantısı kapatıldı: {branch}");
                    }
                    self.refresh_workspace_files();
                }
                Task::none()
            }
            Message::RestoreCheckpoint(id) => {
                if let Some(cp) = self.checkpoints.iter().find(|c| c.id == id).cloned() {
                    let root = self.active_tool_root();
                    match restore_workspace_checkpoint(&root, &cp) {
                        Ok(n) => {
                            self.checkpoints.retain(|c| c.id != id);
                            self.persist_checkpoints();
                            self.refresh_workspace_files();
                            self.status_line = format!("Geri alındı: {n} dosya ({})", cp.label);
                            return self.load_diff_task();
                        }
                        Err(e) => {
                            self.status_line = format!("Geri alınamadı: {e}");
                        }
                    }
                }
                Task::none()
            }
            Message::ImportOpenedFileToNotebook => {
                if let Some(rel) = self.opened_file_path.clone() {
                    let root = self.active_tool_root();
                    let full = root.join(&rel);
                    self.status_line = format!("Kaynak okunuyor: {rel}…");
                    return Task::perform(
                        async move {
                            tokio::task::spawn_blocking(move || {
                                extract_source_text(&full).map(|txt| (rel, txt))
                            })
                            .await
                            .map_err(|e| format!("Kaynak okuma hatası: {e}"))?
                        },
                        Message::SourceImportedToNotebook,
                    );
                }
                Task::none()
            }
            Message::SourceImportedToNotebook(res) => {
                match res {
                    Ok((rel, txt)) => {
                        let block = format!("### Kaynak: `{rel}`\n\n{txt}");
                        self.append_to_notebook(&block);
                        self.status_line = format!("Not defterine aktarıldı: {rel}");
                    }
                    Err(e) => {
                        self.status_line = e;
                    }
                }
                Task::none()
            }
            Message::StartDueSrsReview => {
                let now = SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map(|d| d.as_secs() as i64)
                    .unwrap_or(0);
                if let Ok(due) = self.store.list_due_srs_cards(now) {
                    if due.is_empty() {
                        self.status_line = "Günü gelen tekrar kartı yok".to_string();
                    } else {
                        let cards: Vec<Flashcard> = due
                            .into_iter()
                            .map(|c| Flashcard {
                                front: c.front,
                                back: c.back,
                                hint: c.hint,
                            })
                            .collect();
                        let deck = FlashcardDeck {
                            title: "Günü Gelen Tekrar Kartları".to_string(),
                            cards,
                        };
                        let mut msg = UiMessage::assistant("Aralıklı tekrar oturumu hazır:", "");
                        msg.flashcards = Some(crate::state::FlashcardWidgetState::new(deck));
                        self.messages.push(msg);
                    }
                }
                Task::none()
            }
            Message::QuizRetryAll(msg_idx) => {
                if let Some(q) = self.messages.get_mut(msg_idx).and_then(|m| m.quiz.as_mut()) {
                    let len = q.deck.questions.len();
                    q.answers = vec![None; len];
                    q.submitted = vec![false; len];
                    q.current = 0;
                    q.finished = false;
                    q.reveal_progress = 1.0;
                }
                Task::none()
            }
            Message::QuizRetryWrong(msg_idx) => {
                if let Some(q) = self.messages.get_mut(msg_idx).and_then(|m| m.quiz.as_mut()) {
                    let mut first_wrong = None;
                    for (i, question) in q.deck.questions.iter().enumerate() {
                        let ok = q.submitted.get(i).copied().unwrap_or(false)
                            && q.answers.get(i).copied().flatten() == Some(question.correct_index);
                        if !ok {
                            if let Some(a) = q.answers.get_mut(i) {
                                *a = None;
                            }
                            if let Some(s) = q.submitted.get_mut(i) {
                                *s = false;
                            }
                            if first_wrong.is_none() {
                                first_wrong = Some(i);
                            }
                        }
                    }
                    q.current = first_wrong.unwrap_or(0);
                    q.finished = false;
                    q.reveal_progress = 1.0;
                }
                Task::none()
            }
            Message::QuizNextTopicChanged(msg_idx, val) => {
                if let Some(q) = self.messages.get_mut(msg_idx).and_then(|m| m.quiz.as_mut()) {
                    q.next_topic = val;
                }
                Task::none()
            }
            Message::QuizNextCountChanged(msg_idx, n) => {
                if let Some(q) = self.messages.get_mut(msg_idx).and_then(|m| m.quiz.as_mut()) {
                    q.next_count = n;
                }
                Task::none()
            }
            Message::QuizNextDifficultyChanged(msg_idx, d) => {
                if let Some(q) = self.messages.get_mut(msg_idx).and_then(|m| m.quiz.as_mut()) {
                    q.next_difficulty = d;
                }
                Task::none()
            }
            Message::QuizRequestNew(msg_idx) => {
                let prompt = self.messages.get(msg_idx).and_then(|m| m.quiz.as_ref()).map(|q| {
                    let (ok, total) = q.score();
                    let note = format!("Önceki test sonucu: {ok}/{total}. Farklı ve yeni sorular üret.");
                    build_quiz_prompt(&q.next_topic, q.next_count, &q.next_difficulty, Some(&note))
                });
                if let Some(p) = prompt {
                    self.input = p.clone();
                    self.editor_content = text_editor::Content::with_text(&p);
                    return self.update(Message::SendPrompt);
                }
                Task::none()
            }
            Message::FlashcardPrev(msg_idx) => {
                if let Some(fc) = self
                    .messages
                    .get_mut(msg_idx)
                    .and_then(|m| m.flashcards.as_mut())
                {
                    fc.current = fc.current.saturating_sub(1);
                    fc.flipped = false;
                }
                Task::none()
            }
            Message::FlashcardNext(msg_idx) => {
                if let Some(fc) = self
                    .messages
                    .get_mut(msg_idx)
                    .and_then(|m| m.flashcards.as_mut())
                {
                    if fc.current + 1 < fc.deck.cards.len() {
                        fc.current += 1;
                        fc.flipped = false;
                    }
                }
                Task::none()
            }
            Message::FlashcardFlip(msg_idx) => {
                if let Some(fc) = self
                    .messages
                    .get_mut(msg_idx)
                    .and_then(|m| m.flashcards.as_mut())
                {
                    fc.flipped = !fc.flipped;
                }
                Task::none()
            }
            Message::FlashcardMark(msg_idx, known) => {
                let reviewed = self
                    .messages
                    .get_mut(msg_idx)
                    .and_then(|m| m.flashcards.as_mut())
                    .and_then(|fc| {
                        let cur = fc.current.min(fc.deck.cards.len().saturating_sub(1));
                        let card = fc.deck.cards.get(cur)?.clone();
                        if let Some(slot) = fc.known.get_mut(cur) {
                            *slot = Some(known);
                        }
                        if cur + 1 < fc.deck.cards.len() {
                            fc.current = cur + 1;
                            fc.flipped = false;
                        }
                        Some(card)
                    });
                if let Some(card) = reviewed {
                    let now = SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .map(|d| d.as_secs() as i64)
                        .unwrap_or(0);
                    let _ = self
                        .store
                        .record_srs_review(&card.front, &card.back, &card.hint, known, now);
                    self.refresh_quiz_analytics();
                }
                Task::none()
            }
            Message::ChecklistToggle(msg_idx, item_idx) => {
                if let Some(cl) = self
                    .messages
                    .get_mut(msg_idx)
                    .and_then(|m| m.checklist.as_mut())
                {
                    if let Some(it) = cl.deck.items.get_mut(item_idx) {
                        it.done = !it.done;
                    }
                }
                Task::none()
            }
            Message::ChecklistAskRemaining(msg_idx) => {
                let remaining: Vec<String> = self
                    .messages
                    .get(msg_idx)
                    .and_then(|m| m.checklist.as_ref())
                    .map(|cl| {
                        cl.deck
                            .items
                            .iter()
                            .filter(|i| !i.done)
                            .map(|i| i.text.clone())
                            .collect()
                    })
                    .unwrap_or_default();
                if !remaining.is_empty() {
                    let p = format!(
                        "Şu kalan çalışma maddelerini sırayla ve örneklerle açıkla:\n- {}",
                        remaining.join("\n- ")
                    );
                    self.input = p.clone();
                    self.editor_content = text_editor::Content::with_text(&p);
                    return self.update(Message::SendPrompt);
                }
                Task::none()
            }
            Message::ToggleStudyBuilder(mode) => {
                self.composer_menu_open = false;
                match mode {
                    Some(m) => {
                        self.study_builder.open = true;
                        self.study_builder.mode = m;
                    }
                    None => {
                        self.study_builder.open = false;
                    }
                }
                Task::none()
            }
            Message::StudyBuilderTopicChanged(v) => {
                self.study_builder.topic = v;
                Task::none()
            }
            Message::StudyBuilderCountChanged(n) => {
                self.study_builder.count = n;
                Task::none()
            }
            Message::StudyBuilderDifficultyChanged(d) => {
                self.study_builder.difficulty = d;
                Task::none()
            }
            Message::QuizToggleHint(msg_idx) => {
                if let Some(q) = self.messages.get_mut(msg_idx).and_then(|m| m.quiz.as_mut()) {
                    let cur = q.current.min(q.deck.questions.len().saturating_sub(1));
                    if let Some(slot) = q.hint_shown.get_mut(cur) {
                        *slot = !*slot;
                    }
                }
                Task::none()
            }
            Message::FlashcardShuffle(msg_idx) => {
                if let Some(fc) = self
                    .messages
                    .get_mut(msg_idx)
                    .and_then(|m| m.flashcards.as_mut())
                {
                    let len = fc.deck.cards.len();
                    if len > 1 {
                        let seed = SystemTime::now()
                            .duration_since(UNIX_EPOCH)
                            .map(|d| d.as_nanos() as usize)
                            .unwrap_or(1);
                        let mut x = seed | 1;
                        for i in (1..len).rev() {
                            x ^= x << 13;
                            x ^= x >> 7;
                            x ^= x << 17;
                            let j = x % (i + 1);
                            fc.deck.cards.swap(i, j);
                            fc.known.swap(i, j);
                        }
                    }
                    fc.current = 0;
                    fc.flipped = false;
                }
                Task::none()
            }
            Message::MindmapToggleBranch(msg_idx, branch_idx) => {
                if let Some(mm) = self
                    .messages
                    .get_mut(msg_idx)
                    .and_then(|m| m.mindmap.as_mut())
                {
                    if let Some(slot) = mm.expanded.get_mut(branch_idx) {
                        *slot = !*slot;
                    }
                }
                Task::none()
            }
            Message::MindmapAskBranch(msg_idx, branch_idx) => {
                let prompt = self
                    .messages
                    .get(msg_idx)
                    .and_then(|m| m.mindmap.as_ref())
                    .and_then(|mm| {
                        let br = mm.deck.branches.get(branch_idx)?;
                        Some(format!(
                            "\"{} → {}\" dalını ({}) örneklerle ayrıntılı ve anlaşılır biçimde açıkla.",
                            mm.deck.root,
                            br.label,
                            br.children.join(", ")
                        ))
                    });
                if let Some(p) = prompt {
                    self.input = p.clone();
                    self.editor_content = text_editor::Content::with_text(&p);
                    return self.update(Message::SendPrompt);
                }
                Task::none()
            }
            Message::ToggleNotebookContext => {
                self.notebook_use_as_context = !self.notebook_use_as_context;
                self.status_line = if self.notebook_use_as_context {
                    "Not defteri sohbet bağlamına eklendi".to_string()
                } else {
                    "Not defteri bağlamdan çıkarıldı".to_string()
                };
                Task::none()
            }
            Message::SwarmRoundCompleted(results) => {
                let count = results.len();
                let is_compare = self.active_workflow_mode.as_deref() == Some("compare");
                let mut items = Vec::with_capacity(count);
                let mut synth_parts = Vec::with_capacity(count);
                let mut cmp_rows = Vec::with_capacity(count);
                for res in &results {
                    let target = if res.server_label.is_empty() {
                        res.role.clone()
                    } else {
                        format!("{} · {}", res.role, res.server_label)
                    };
                    let tok_s = if res.elapsed_ms > 0 {
                        (res.approx_tokens as f64) / (res.elapsed_ms as f64 / 1000.0)
                    } else {
                        0.0
                    };
                    let perf = if res.elapsed_ms > 0 {
                        Some(format!("{} ms · {:.1} tok/sn", res.elapsed_ms, tok_s))
                    } else {
                        None
                    };
                    items.push(ActivityEntry {
                        kind: ActivityKind::Info,
                        label: if res.ok { "Tamamlandı" } else { "Hata" }.to_string(),
                        target,
                        line_range: perf,
                        added: None,
                        removed: None,
                        detail: res.output.clone(),
                        expanded: false,
                        done: true,
                    });
                    synth_parts.push(format!("### {}\n{}", res.role, res.output));
                    let srv_txt = if res.server_label.is_empty() {
                        "Aktif"
                    } else {
                        res.server_label.as_str()
                    };
                    let status_txt = if res.ok { "Başarılı" } else { "Hata" };
                    cmp_rows.push(format!(
                        "| {} | {} | {} ms | {:.1} tok/sn | {} |",
                        res.role, srv_txt, res.elapsed_ms, tok_s, status_txt
                    ));
                }
                {
                    let last = self.ensure_assistant_tail();
                    last.activity_root_expanded = true;
                    last.activity_groups.push(ActivityGroup {
                        title: if is_compare {
                            format!("Model karşılaştırma ({count})")
                        } else {
                            format!("Alt ajanlar ({count})")
                        },
                        expanded: true,
                        items,
                    });
                    if is_compare {
                        let md = format!(
                            "| Model / Rol | Sunucu | Süre | ~Tok/sn | Durum |\n| --- | --- | --- | --- | --- |\n{}\n\n{}",
                            cmp_rows.join("\n"),
                            synth_parts.join("\n\n")
                        );
                        last.content = md;
                        last.reparse();
                    }
                }
                if is_compare {
                    self.streaming = false;
                    self.status_line = "A/B karşılaştırma tamamlandı".to_string();
                    return Task::none();
                }
                if count > 0 {
                    self.api_history.push(serde_json::json!({
                        "role": "system",
                        "content": format!(
                            "Paralel alt ajanların raporları (bunları sentezleyip kullanıcıya tek ve tutarlı bir yanıt ver):\n\n{}",
                            synth_parts.join("\n\n")
                        )
                    }));
                }
                if let Some((base_url, api_key, model)) = self.resolve_chat_endpoint() {
                    if let Some(last) = self.messages.last_mut().filter(|m| m.role == "assistant") {
            let step_label = if self.settings.deep_thinking {
                "Model düşünüyor ve yanıt hazırlıyor…"
            } else {
                "Model yanıtı üretiliyor…"
            };
            if !last
                .activity_groups
                .iter()
                .any(|g| g.title == step_label)
            {
                last.activity_groups.push(ActivityGroup {
                    title: step_label.to_string(),
                    expanded: false,
                    items: vec![ActivityEntry {
                        kind: ActivityKind::Thinking,
                        label: if self.settings.deep_thinking {
                            "Düşünme etkin".to_string()
                        } else {
                            "Bağlam işleniyor".to_string()
                        },
                        target: short_model_basename(&model).to_string(),
                        line_range: None,
                        added: None,
                        removed: None,
                        detail: String::new(),
                        expanded: false,
                        done: false,
                    }],
                });
            }
        }
        let req = ChatRequest {
                        model,
                        messages: self.api_history.clone(),
                        temperature: self.settings.temperature,
                        max_tokens: effective_max_tokens(self.settings.max_tokens),
                        deep_thinking: self.settings.deep_thinking,
                        tools: if self.settings.tools_enabled {
                            Some(builtin_coding_tools_schema())
                        } else {
                            None
                        },
                    };
                    self.status_line = "Alt ajan raporları birleştiriliyor…".to_string();
                    return self.spawn_chat_stream(base_url, api_key, req);
                }
                self.streaming = false;
                self.status_line = "Alt ajanlar tamamlandı".to_string();
                Task::none()
            }
            Message::SubmitStudyBuilder => {
                let prompt = match self.study_builder.mode {
                    StudyBuilderMode::Quiz => build_quiz_prompt(
                        &self.study_builder.topic,
                        self.study_builder.count,
                        &self.study_builder.difficulty,
                        None,
                    ),
                    StudyBuilderMode::Flashcards => {
                        build_flashcards_prompt(&self.study_builder.topic, self.study_builder.count)
                    }
                    StudyBuilderMode::Checklist => {
                        build_checklist_prompt(&self.study_builder.topic)
                    }
                    StudyBuilderMode::Mindmap => {
                        build_mindmap_prompt(&self.study_builder.topic)
                    }
                };
                self.study_builder.open = false;
                self.input = prompt.clone();
                self.editor_content = text_editor::Content::with_text(&prompt);
                self.update(Message::SendPrompt)
            }
            Message::ToggleOnlyTrustedExtensions => {
                self.only_trusted_extensions = !self.only_trusted_extensions;
                Task::none()
            }
            Message::ToggleOnlyTrustedSkills => {
                self.only_trusted_skills = !self.only_trusted_skills;
                Task::none()
            }
            Message::ApproveToolRound => {
                let calls = std::mem::take(&mut self.pending_approval_tools);
                if calls.is_empty() {
                    return Task::none();
                }
                self.tool_round_count += 1;
                let round = self.tool_round_count;
                let root = self.active_tool_root();
                let files = self.workspace_files.clone();
                self.status_line = "Araçlar çalıştırılıyor…".to_string();
                Task::perform(
                    execute_coding_tools_async(root, files, calls, round),
                    Message::ToolRoundCompleted,
                )
            }
            Message::RejectToolRound => {
                let calls = std::mem::take(&mut self.pending_approval_tools);
                if calls.is_empty() {
                    return Task::none();
                }
                self.tool_round_count += 1;
                let mut assistant_calls = Vec::new();
                let mut tool_msgs = Vec::new();
                let mut items = Vec::new();
                for (idx, tc) in calls.into_iter().enumerate() {
                    let call_id = if tc.id.is_empty() {
                        format!("call_rej_{}_{}", self.tool_round_count, idx)
                    } else {
                        tc.id
                    };
                    assistant_calls.push(serde_json::json!({
                        "id": call_id,
                        "type": "function",
                        "function": { "name": tc.name, "arguments": tc.arguments }
                    }));
                    tool_msgs.push(serde_json::json!({
                        "role": "tool",
                        "tool_call_id": call_id,
                        "content": "User declined tool execution.",
                    }));
                    items.push(ActivityEntry {
                        kind: ActivityKind::Tool,
                        label: "Reddedildi".to_string(),
                        target: tc.name,
                        line_range: None,
                        added: None,
                        removed: None,
                        detail: "Kullanıcı araç çalışmasını onaylamadı.".to_string(),
                        expanded: false,
                        done: true,
                    });
                }
                let last_content = {
                    let last = self.ensure_assistant_tail();
                    last.activity_root_expanded = true;
                    last.activity_groups.push(ActivityGroup {
                        title: "Araç isteği reddedildi".to_string(),
                        expanded: true,
                        items,
                    });
                    last.content.clone()
                };
                self.api_history.push(serde_json::json!({
                    "role": "assistant",
                    "content": last_content,
                    "tool_calls": assistant_calls,
                }));
                self.api_history.extend(tool_msgs);
                if let Some((base_url, api_key, model)) = self.resolve_chat_endpoint() {
                    if let Some(last) = self.messages.last_mut().filter(|m| m.role == "assistant") {
            let step_label = if self.settings.deep_thinking {
                "Model düşünüyor ve yanıt hazırlıyor…"
            } else {
                "Model yanıtı üretiliyor…"
            };
            if !last
                .activity_groups
                .iter()
                .any(|g| g.title == step_label)
            {
                last.activity_groups.push(ActivityGroup {
                    title: step_label.to_string(),
                    expanded: false,
                    items: vec![ActivityEntry {
                        kind: ActivityKind::Thinking,
                        label: if self.settings.deep_thinking {
                            "Düşünme etkin".to_string()
                        } else {
                            "Bağlam işleniyor".to_string()
                        },
                        target: short_model_basename(&model).to_string(),
                        line_range: None,
                        added: None,
                        removed: None,
                        detail: String::new(),
                        expanded: false,
                        done: false,
                    }],
                });
            }
        }
        let req = ChatRequest {
                        model,
                        messages: self.api_history.clone(),
                        temperature: self.settings.temperature,
                        max_tokens: effective_max_tokens(self.settings.max_tokens),
                        deep_thinking: self.settings.deep_thinking,
                        tools: if self.settings.tools_enabled {
                            Some(builtin_coding_tools_schema())
                        } else {
                            None
                        },
                    };
                    self.status_line = "Yanıt devam ediyor…".to_string();
                    return self.spawn_chat_stream(base_url, api_key, req);
                }
                self.streaming = false;
                self.status_line = "Araç isteği reddedildi".to_string();
                Task::none()
            }
            Message::ToolRoundCompleted(outcome) => {
                if let Some(cp) = outcome.checkpoint {
                    self.checkpoints.push(cp);
                    if self.checkpoints.len() > 12 {
                        let drop_n = self.checkpoints.len() - 12;
                        self.checkpoints.drain(0..drop_n);
                    }
                    self.persist_checkpoints();
                }
                self.refresh_workspace_files();
                if let Some((rel, content)) = outcome.opened_file {
                    self.opened_file_markdown = if rel.to_lowercase().ends_with(".md") {
                        markdown::parse(&content).collect()
                    } else {
                        Vec::new()
                    };
                    self.opened_file_editor = text_editor::Content::with_text(&content);
                    self.opened_file_path = Some(rel);
                    self.opened_file_content = content;
                    self.editing_opened_file = false;
                    self.opened_file_dirty = false;
                    self.side_pane_open = true;
                    self.side_tab = SideTab::Files;
                }
                let item_count = outcome.items.len();
                let last_content = {
                    let last = self.ensure_assistant_tail();
                    if let Some(steps) = outcome.plan_steps {
                        last.plan_steps = steps;
                    }
                    if item_count > 0 {
                        last.activity_root_expanded = true;
                        last.activity_groups.push(ActivityGroup {
                            title: format!("Araçlar çalıştırıldı ({item_count})"),
                            expanded: true,
                            items: outcome.items,
                        });
                    }
                    last.content.clone()
                };
                self.api_history.push(serde_json::json!({
                    "role": "assistant",
                    "content": last_content,
                    "tool_calls": outcome.assistant_calls,
                }));
                self.api_history.extend(outcome.tool_msgs);
                if let Some((base_url, api_key, model)) = self.resolve_chat_endpoint() {
                    if let Some(last) = self.messages.last_mut().filter(|m| m.role == "assistant") {
            let step_label = if self.settings.deep_thinking {
                "Model düşünüyor ve yanıt hazırlıyor…"
            } else {
                "Model yanıtı üretiliyor…"
            };
            if !last
                .activity_groups
                .iter()
                .any(|g| g.title == step_label)
            {
                last.activity_groups.push(ActivityGroup {
                    title: step_label.to_string(),
                    expanded: false,
                    items: vec![ActivityEntry {
                        kind: ActivityKind::Thinking,
                        label: if self.settings.deep_thinking {
                            "Düşünme etkin".to_string()
                        } else {
                            "Bağlam işleniyor".to_string()
                        },
                        target: short_model_basename(&model).to_string(),
                        line_range: None,
                        added: None,
                        removed: None,
                        detail: String::new(),
                        expanded: false,
                        done: false,
                    }],
                });
            }
        }
        let req = ChatRequest {
                        model,
                        messages: self.api_history.clone(),
                        temperature: self.settings.temperature,
                        max_tokens: effective_max_tokens(self.settings.max_tokens),
                        deep_thinking: self.settings.deep_thinking,
                        tools: if self.settings.tools_enabled {
                            Some(builtin_coding_tools_schema())
                        } else {
                            None
                        },
                    };
                    self.status_line = "Araç sonuçları işleniyor…".to_string();
                    return self.spawn_chat_stream(base_url, api_key, req);
                }
                self.streaming = false;
                self.status_line = "Hazır".to_string();
                self.load_diff_task()
            }
            Message::InstallExtension(id) => {
                let Some(ext) = self.extension_catalog.iter().find(|e| e.id == id).cloned() else {
                    return Task::none();
                };
                let already = self
                    .settings
                    .mcp_servers
                    .iter()
                    .any(|s| s.get("id").and_then(|v| v.as_str()) == Some(ext.id.as_str()));
                if already {
                    self.remote_status_note = format!("{} zaten ekli.", ext.name);
                    return Task::none();
                }
                let spec = if ext.kind == "http" || !ext.url.is_empty() {
                    serde_json::json!({
                        "id": ext.id,
                        "name": ext.name,
                        "transport": "http",
                        "url": ext.url,
                        "enabled": true,
                    })
                } else {
                    let cmd = match ext.kind.as_str() {
                        "npm" => "npx",
                        "python" => "uvx",
                        _ => ext.entry.as_str(),
                    };
                    let mut args = Vec::new();
                    if ext.kind == "npm" {
                        args.push("-y".to_string());
                        if !ext.package.is_empty() {
                            args.push(ext.package.clone());
                        }
                    } else if ext.kind == "python" && !ext.package.is_empty() {
                        args.push(ext.package.clone());
                    }
                    args.extend(ext.args.iter().cloned());
                    serde_json::json!({
                        "id": ext.id,
                        "name": ext.name,
                        "transport": "stdio",
                        "command": cmd,
                        "args": args,
                        "enabled": true,
                    })
                };
                self.settings.mcp_servers.push(spec);
                self.remote_status_note = format!("{} eklendi · Bağlantılarım sekmesinde görebilirsin.", ext.name);
                Task::none()
            }
            Message::TestMcpServer(idx) => {
                if let Some(spec) = self.settings.mcp_servers.get(idx) {
                    let name = spec.get("name").and_then(|v| v.as_str()).unwrap_or("MCP");
                    let transport = spec.get("transport").and_then(|v| v.as_str()).unwrap_or("stdio");
                    self.remote_status_note = format!("{name} ({transport}) hazır — ilk çağrıda bağlanır.");
                }
                Task::none()
            }
            Message::ToggleTeamProfileEditor => {
                self.team_profile_editor_open = !self.team_profile_editor_open;
                Task::none()
            }
            Message::NewTeamProfile => {
                self.selected_team_index = None;
                self.team_draft = TeamDraft::default();
                self.team_profile_editor_open = true;
                Task::none()
            }
            Message::TeamDraftRemoteServer(v) => {
                self.team_draft.remote_server = v;
                Task::none()
            }
            Message::TeamDraftApiModel(v) => {
                self.team_draft.api_model = v;
                Task::none()
            }
            Message::TeamDraftApiEnv(v) => {
                self.team_draft.api_env = v;
                Task::none()
            }
            Message::TeamDraftApiUrl(v) => {
                self.team_draft.api_url = v;
                Task::none()
            }
            Message::ToggleTeamMember(name) => {
                let mut selected: Vec<String> = self
                    .settings
                    .team_selected
                    .split(',')
                    .map(|s| s.trim().to_string())
                    .filter(|s| !s.is_empty())
                    .collect();
                if let Some(pos) = selected.iter().position(|n| n == &name) {
                    selected.remove(pos);
                } else {
                    selected.push(name);
                }
                self.settings.team_selected = selected.join(",");
                Task::none()
            }
            Message::ToggleTeamBridge => {
                self.team_bridge_enabled = !self.team_bridge_enabled;
                self.remote_status_note = if self.team_bridge_enabled {
                    "MCP görev köprüsü etkinleştirildi.".to_string()
                } else {
                    "MCP görev köprüsü kapatıldı.".to_string()
                };
                Task::none()
            }
            Message::CopyTeamBridgeSnippet => {
                let snippet = serde_json::json!({
                    "mcpServers": {
                        "kayriva": {
                            "command": "kayriva-mcp",
                            "args": ["--bridge"]
                        }
                    }
                })
                .to_string();
                self.remote_status_note = "MCP köprü JSON yapılandırması panoya kopyalandı.".to_string();
                iced::clipboard::write(snippet)
            }
            Message::DeleteInstalledModel(id) => {
                if let Some(idx) = self.installed_models.iter().position(|m| m.id == id) {
                    let removed = self.installed_models.remove(idx);
                    let _ = std::fs::remove_file(&removed.path);
                    self.status_line = format!("Silindi: {}", removed.label);
                }
                Task::none()
            }
            Message::LoadRemoteModel => {
                let Some(srv) = self.active_remote_entry() else {
                    self.remote_status_note = "Önce bir uzak sunucu seçin.".to_string();
                    return Task::none();
                };
                let model = if !srv.model.is_empty() {
                    srv.model.clone()
                } else {
                    self.settings.remote_model.clone()
                };
                if model.is_empty() {
                    self.remote_status_note = "Sunucuda yüklenecek model yolu yok.".to_string();
                    return Task::none();
                }
                let client = RemoteAgentClient::new(
                    self.http.clone(),
                    srv.base_url.clone(),
                    self.resolve_remote_key(srv),
                );
                let ctx = self.settings.context;
                self.remote_status_note = "Model uzak GPU'da yükleniyor…".to_string();
                Task::perform(
                    async move {
                        client
                            .load_model(serde_json::json!({
                                "model_path": model,
                                "max_model_len": ctx,
                            }))
                            .await
                            .map_err(|e| e.to_string())?;
                        Ok("Uzak model yükleme başlatıldı.".to_string())
                    },
                    Message::RemoteActionResult,
                )
            }
            Message::UnloadRemoteModel => {
                let Some(srv) = self.active_remote_entry() else {
                    return Task::none();
                };
                let client = RemoteAgentClient::new(
                    self.http.clone(),
                    srv.base_url.clone(),
                    self.resolve_remote_key(srv),
                );
                Task::perform(
                    async move {
                        client.unload_model().await.map_err(|e| e.to_string())?;
                        Ok("Uzak GPU belleği boşaltıldı.".to_string())
                    },
                    Message::RemoteActionResult,
                )
            }
            Message::SetEngineInstallBackend(b) => {
                self.engine_install_backend = b;
                self.refresh_local_engine_status();
                Task::none()
            }
            Message::CheckLocalEngine => {
                self.refresh_local_engine_status();
                self.status_line = format!("Yerel motor: {}", self.local_engine_status);
                Task::none()
            }
            Message::InstallLocalEngine => {
                let Some(data_dir) = user_data_dir().or_else(|| self.repo_root.clone()) else {
                    self.local_engine_status = "Yazılabilir dizin bulunamadı".to_string();
                    return Task::none();
                };
                let backend = self.engine_install_backend.clone();
                let client = self.http.clone();
                self.local_engine_busy = true;
                self.local_engine_status = format!("İndiriliyor ({backend})…");
                self.push_download_log(format!("Motor indirme başladı: llama.cpp ({backend})"));
                self.status_line = format!("llama.cpp ({backend}) indiriliyor ve SHA-256 doğrulanıyor…");
                Task::perform(
                    async move {
                        let path = install_local_engine(&client, &data_dir, &backend).await?;
                        Ok(format!("Kuruldu · {backend} ({})", path.display()))
                    },
                    Message::LocalEngineInstallResult,
                )
            }
            Message::LocalEngineInstallResult(res) => {
                self.local_engine_busy = false;
                match res {
                    Ok(msg) => {
                        self.refresh_local_engine_status();
                        self.push_download_log(msg.clone());
                        self.status_line = msg.clone();
                        if self.settings.desktop_notifications {
                            send_desktop_notification("Kayriva", msg);
                        }
                    }
                    Err(err) => {
                        self.local_engine_status = format!("Hata: {err}");
                        self.push_download_log(format!("Motor indirme hatası: {err}"));
                        self.status_line = format!("Motor indirme hatası: {err}");
                    }
                }
                Task::none()
            }
            Message::LoadLocalModel => {
                let data_dir = user_data_dir();
                let Some((backend, bin)) = find_local_engine_binary(
                    self.repo_root.as_deref(),
                    data_dir.as_deref(),
                    &self.engine_install_backend,
                ) else {
                    self.local_engine_status = "Kurulu değil — Temel sekmesinden indirin".to_string();
                    self.status_line = self.local_engine_status.clone();
                    return Task::none();
                };
                let Some(model_path) = self.resolve_local_gguf_path() else {
                    self.status_line = "Yüklü yerel GGUF model bulunamadı.".to_string();
                    return Task::none();
                };
                if let Some(existing) = &self.local_engine_handle {
                    if existing.is_alive() && same_model_path(&existing.model_path, &model_path) {
                        let name = short_model_basename(&existing.model_path).to_string();
                        self.local_engine_status = format!("Çalışıyor · {} ({name})", existing.backend);
                        self.status_line = format!("Model zaten bellekte hazır: {name}");
                        return Task::none();
                    }
                }
                if let Some(old) = self.local_engine_handle.take() {
                    old.stop();
                    if let Some(rt) = writable_runtime_dir(self.repo_root.as_deref()) {
                        let _ = std::fs::remove_file(rt.join("local_engine.pid"));
                    }
                }
                self.local_engine_busy = true;
                self.local_engine_status = format!("Yükleniyor ({backend})…");
                self.status_line = "Yerel model belleğe yükleniyor…".to_string();
                let client = self.http.clone();
                let settings = self.settings.clone();
                Task::perform(
                    start_local_engine(client, bin, backend, model_path, settings),
                    Message::LocalEngineStarted,
                )
            }
            Message::UnloadLocalModel => {
                let mut stopped = false;
                if let Some(handle) = self.local_engine_handle.take() {
                    handle.stop();
                    stopped = true;
                }
                if let Some(rt) = writable_runtime_dir(self.repo_root.as_deref()) {
                    if kill_tracked_pid_file(&rt.join("local_engine.pid")) {
                        stopped = true;
                    }
                }
                if stopped {
                    self.refresh_local_engine_status();
                    self.local_hardware = probe_local_hardware();
                    self.status_line = "Yerel model bellekten boşaltıldı.".to_string();
                } else {
                    self.status_line = "Çalışan yerel model yok.".to_string();
                }
                Task::none()
            }
            Message::LocalEngineStarted(res) => {
                self.local_engine_busy = false;
                let pending = self.pending_local_prompt.take();
                match res {
                    Ok(handle) => {
                        if let Some(rt) = writable_runtime_dir(self.repo_root.as_deref()) {
                            handle.save_pid_file(&rt.join("local_engine.pid"));
                        }
                        let base = handle.base_url.clone();
                        let key = handle.api_key.clone();
                        let model = handle.model_path.clone();
                        let backend = handle.backend.clone();
                        self.local_engine_handle = Some(handle);
                        self.local_hardware = probe_local_hardware();
                        self.local_engine_status = format!(
                            "Çalışıyor · {backend} ({})",
                            short_model_basename(&model)
                        );
                        self.status_line = format!("Yerel motor hazır: {}", short_model_basename(&model));
                        if let Some(last) = self.messages.last_mut().filter(|m| m.role == "assistant") {
                            last.activity_groups.retain(|g| {
                                !g.title.starts_with("Yerel motor başlatılıyor")
                                    && !g.title.starts_with("Yerel motor hazır")
                            });
                        }
                        if let Some(prompt) = pending {
                            let do_web = (self.settings.web_search_enabled
                                || self.active_workflow_mode.as_deref() == Some("browser"))
                                && !should_skip_web_search(&prompt)
                                && !should_skip_web_search(&refine_search_query(&prompt));
                            if do_web {
                                return self.spawn_web_search_task(prompt);
                            }
                            return self.start_model_turn(prompt, base, key, model, None);
                        }
                    }
                    Err(err) => {
                        self.refresh_local_engine_status();
                        self.status_line = format!("Yerel motor hatası: {err}");
                        if pending.is_some() {
                            self.streaming = false;
                            self.stream_started_at = None;
                            if let Some(last) = self.messages.last_mut().filter(|m| m.role == "assistant") {
                                for g in &mut last.activity_groups {
                                    for it in &mut g.items {
                                        it.done = true;
                                    }
                                }
                                last.content = format!("Yerel `llama-server` başlatılamadı:\n\n{err}");
                                last.reparse();
                            }
                        }
                    }
                }
                Task::none()
            }
            Message::RemoteActionResult(res) => {
                match res {
                    Ok(msg) => {
                        self.remote_status_note = msg.clone();
                        self.status_line = msg;
                    }
                    Err(err) => {
                        self.remote_status_note = format!("Hata: {err}");
                        self.status_line = format!("Uzak hata: {err}");
                    }
                }
                Task::none()
            }

            // Models catalog
            Message::ModelsSearchChanged(val) => {
                self.models_search = val;
                Task::none()
            }
            Message::SetModelsFilter(f) => {
                self.models_filter = f;
                Task::none()
            }
            Message::SetModelsViewMode(m) => {
                self.models_view = m;
                Task::none()
            }
            Message::SetModelsSort(s) => {
                self.models_sort = s;
                Task::none()
            }
            Message::ToggleModelsAdvanced => {
                self.models_advanced_open = !self.models_advanced_open;
                Task::none()
            }
            Message::SetModelsBrand(b) => {
                self.models_brand = b;
                Task::none()
            }
            Message::SetModelsMaxGb(max) => {
                self.models_max_gb = max;
                Task::none()
            }
            Message::SelectFamilyVariant(key, idx) => {
                self.selected_family_variants.insert(key, idx);
                Task::none()
            }
            Message::ToggleAddMcp => {
                self.show_add_mcp = !self.show_add_mcp;
                Task::none()
            }
            Message::McpDraftName(v) => {
                self.mcp_draft.name = v;
                Task::none()
            }
            Message::McpDraftTransport(v) => {
                self.mcp_draft.transport = v;
                Task::none()
            }
            Message::McpDraftEndpoint(v) => {
                self.mcp_draft.endpoint = v;
                Task::none()
            }
            Message::McpDraftArgs(v) => {
                self.mcp_draft.args = v;
                Task::none()
            }
            Message::SaveMcpServerDraft => {
                let name = self.mcp_draft.name.trim().to_string();
                let endpoint = self.mcp_draft.endpoint.trim().to_string();
                if name.is_empty() || endpoint.is_empty() {
                    self.status_line = "Bağlantı adı ve komut/URL gerekli.".to_string();
                    return Task::none();
                }
                let entry = if self.mcp_draft.transport == "http" {
                    serde_json::json!({
                        "name": name,
                        "transport": "http",
                        "url": endpoint,
                        "enabled": true,
                    })
                } else {
                    let args: Vec<String> = self
                        .mcp_draft
                        .args
                        .split_whitespace()
                        .map(String::from)
                        .collect();
                    serde_json::json!({
                        "name": name,
                        "transport": "stdio",
                        "command": endpoint,
                        "args": args,
                        "enabled": true,
                    })
                };
                self.settings.mcp_servers.push(entry);
                self.mcp_draft = McpDraft::default();
                self.show_add_mcp = false;
                self.status_line = "MCP bağlantısı eklendi.".to_string();
                Task::none()
            }
            Message::ToggleMcpServer(idx) => {
                if let Some(entry) = self.settings.mcp_servers.get_mut(idx) {
                    let cur = entry
                        .get("enabled")
                        .and_then(|v| v.as_bool())
                        .unwrap_or(false);
                    if let Some(obj) = entry.as_object_mut() {
                        obj.insert("enabled".to_string(), serde_json::Value::Bool(!cur));
                    }
                }
                Task::none()
            }
            Message::RemoveMcpServer(idx) => {
                if idx < self.settings.mcp_servers.len() {
                    self.settings.mcp_servers.remove(idx);
                }
                Task::none()
            }
            Message::TeamDraftName(v) => {
                self.team_draft.name = v;
                Task::none()
            }
            Message::TeamDraftRole(v) => {
                self.team_draft.role = v;
                Task::none()
            }
            Message::TeamDraftProvider(v) => {
                self.team_draft.provider = v;
                Task::none()
            }
            Message::TeamDraftInstructions(v) => {
                self.team_draft.instructions = v;
                Task::none()
            }
            Message::SelectTeamProfile(idx) => {
                if let Some(p) = self.settings.team_profiles.get(idx) {
                    self.selected_team_index = Some(idx);
                    self.team_draft.name = p.get("name").and_then(|v| v.as_str()).unwrap_or_default().to_string();
                    self.team_draft.role = p.get("role").and_then(|v| v.as_str()).unwrap_or_default().to_string();
                    self.team_draft.provider = p.get("provider").and_then(|v| v.as_str()).unwrap_or("local").to_string();
                    self.team_draft.remote_server = p.get("remote_server").and_then(|v| v.as_str()).unwrap_or_default().to_string();
                    self.team_draft.api_model = p.get("api_model").and_then(|v| v.as_str()).unwrap_or_default().to_string();
                    self.team_draft.api_env = p.get("api_env").and_then(|v| v.as_str()).unwrap_or_default().to_string();
                    self.team_draft.api_url = p.get("api_url").and_then(|v| v.as_str()).unwrap_or_default().to_string();
                    self.team_draft.instructions = p.get("instructions").and_then(|v| v.as_str()).unwrap_or_default().to_string();
                }
                Task::none()
            }
            Message::SaveTeamProfile => {
                let name = self.team_draft.name.trim().to_string();
                if name.is_empty() {
                    return Task::none();
                }
                let profile = serde_json::json!({
                    "name": name,
                    "role": self.team_draft.role.trim(),
                    "provider": self.team_draft.provider,
                    "remote_server": self.team_draft.remote_server.trim(),
                    "api_model": self.team_draft.api_model.trim(),
                    "api_env": self.team_draft.api_env.trim(),
                    "api_url": self.team_draft.api_url.trim(),
                    "instructions": self.team_draft.instructions.trim(),
                });
                if let Some(idx) = self.selected_team_index {
                    if let Some(slot) = self.settings.team_profiles.get_mut(idx) {
                        *slot = profile;
                    }
                } else {
                    self.settings.team_profiles.push(profile);
                    self.selected_team_index = Some(self.settings.team_profiles.len() - 1);
                }
                self.status_line = "Asistan profili kaydedildi.".to_string();
                Task::none()
            }
            Message::RemoveTeamProfile(idx) => {
                if idx < self.settings.team_profiles.len() {
                    self.settings.team_profiles.remove(idx);
                    self.selected_team_index = None;
                    self.team_draft = TeamDraft::default();
                }
                Task::none()
            }
            Message::SetDownloadTarget(t) => {
                self.download_target = t;
                Task::none()
            }
            Message::StartRemoteDownload(model_id) => {
                let Some(model) = self.catalog.iter().find(|m| m.id == model_id).cloned() else {
                    return Task::none();
                };
                let rev = if model.revision.is_empty() {
                    "main".to_string()
                } else {
                    model.revision.clone()
                };
                let file = if !model.remote_filename.is_empty() {
                    model.remote_filename.clone()
                } else {
                    model.filename.clone()
                };
                let url = format!("https://huggingface.co/{}/resolve/{rev}/{file}", model.repo);

                if self.download_target == "local" || self.settings.remote_servers.is_empty() {
                    let _ = &url;
                    let data_dir = user_data_dir();
                    let Some(models_dir) = resolve_writable_models_dir(
                        self.repo_root.as_deref(),
                        data_dir.as_deref(),
                    ) else {
                        self.remote_status_note = "Yazılabilir model klasörü bulunamadı.".to_string();
                        return Task::none();
                    };
                    if let Some(prev) = self.local_download_abort.take() {
                        prev.abort();
                    }
                    let specs = build_local_download_specs(&model, &models_dir);
                    let total_all: u64 = specs.iter().map(|s| s.expected_size).sum();
                    let part_count = specs.len().max(1);
                    let client = self.http.clone();
                    let name = model.name.clone();
                    let mid = model.id.clone();
                    self.local_download = Some(ActiveLocalDownload {
                        model_id: mid.clone(),
                        name: name.clone(),
                        phase_label: "Bağlanılıyor…".to_string(),
                        done_bytes: 0,
                        total_bytes: total_all,
                        part_index: 1,
                        part_count,
                        speed_mb_s: 0.0,
                        eta_secs: None,
                    });
                    self.remote_status_note.clear();
                    self.status_line = format!("{name} indiriliyor…");
                    self.push_download_log(format!("Yerel model indirme başladı: {name} ({part_count} dosya, {:.2} GB)", total_all as f64 / (1024.0 * 1024.0 * 1024.0)));
                    self.download_log_open = true;
                    let (task, handle) = Task::run(
                        iced::stream::channel(
                            32,
                            move |mut out: iced::futures::channel::mpsc::Sender<Message>| async move {
                                use iced::futures::SinkExt;
                                let started = std::time::Instant::now();
                                let mut completed_bytes: u64 = 0;
                                let mut emitted_nonzero = false;
                                for (idx, spec) in specs.into_iter().enumerate() {
                                    let part_size = spec.expected_size;
                                    let (tx, mut rx) = tokio::sync::watch::channel(DownloadProgress {
                                        phase: DownloadPhase::Downloading,
                                        done_bytes: 0,
                                        verify_bytes: 0,
                                        total_bytes: part_size,
                                    });
                                    let (log_tx, mut log_rx) = tokio::sync::mpsc::unbounded_channel::<String>();
                                    let dl_client = client.clone();
                                    let mut dl_fut = Box::pin(download_parallel_logged(dl_client, spec, tx, Some(log_tx)));
                                    let mut last_emit = std::time::Instant::now();
                                    let res = loop {
                                        tokio::select! {
                                            r = &mut dl_fut => {
                                                while let Ok(line) = log_rx.try_recv() {
                                                    let _ = out.send(Message::DownloadLogLine(line)).await;
                                                }
                                                break r;
                                            }
                                            maybe_log = log_rx.recv() => {
                                                if let Some(line) = maybe_log {
                                                    let _ = out.send(Message::DownloadLogLine(line)).await;
                                                }
                                            }
                                            changed = rx.changed() => {
                                                if changed.is_ok() {
                                                    let snap = rx.borrow().clone();
                                                    let cur_bytes = completed_bytes.saturating_add(match snap.phase {
                                                        DownloadPhase::Verifying => snap.verify_bytes,
                                                        _ => snap.done_bytes,
                                                    });
                                                    let force_first = !emitted_nonzero && cur_bytes > 0;
                                                    if force_first || last_emit.elapsed() >= std::time::Duration::from_millis(200) {
                                                        last_emit = std::time::Instant::now();
                                                        if cur_bytes > 0 {
                                                            emitted_nonzero = true;
                                                        }
                                                        let elapsed = started.elapsed().as_secs_f64().max(0.1);
                                                        let speed_bps = cur_bytes as f64 / elapsed;
                                                        let speed_mb_s = speed_bps / (1024.0 * 1024.0);
                                                        let eta_secs = if matches!(snap.phase, DownloadPhase::Downloading)
                                                            && speed_mb_s >= 0.1
                                                            && total_all > cur_bytes
                                                        {
                                                            Some(((total_all - cur_bytes) as f64 / speed_bps).ceil() as u64)
                                                        } else {
                                                            None
                                                        };
                                                        let phase_label = match snap.phase {
                                                            DownloadPhase::Verifying => "SHA-256 doğrulanıyor…",
                                                            DownloadPhase::Complete => "Tamamlandı",
                                                            DownloadPhase::Failed => "Hata",
                                                            DownloadPhase::Downloading if cur_bytes == 0 => "Bağlanılıyor…",
                                                            DownloadPhase::Downloading => "İndiriliyor…",
                                                        };
                                                        let _ = out.send(Message::LocalDownloadProgress(ActiveLocalDownload {
                                                            model_id: mid.clone(),
                                                            name: name.clone(),
                                                            phase_label: phase_label.to_string(),
                                                            done_bytes: cur_bytes,
                                                            total_bytes: total_all.max(cur_bytes),
                                                            part_index: idx + 1,
                                                            part_count,
                                                            speed_mb_s,
                                                            eta_secs,
                                                        })).await;
                                                    }
                                                }
                                            }
                                        }
                                    };
                                    if let Err(e) = res {
                                        let _ = out.send(Message::LocalModelDownloadCompleted(Err(e.to_string()))).await;
                                        return;
                                    }
                                    completed_bytes = completed_bytes.saturating_add(part_size);
                                }
                                let _ = out.send(Message::LocalModelDownloadCompleted(Ok(format!("İndirildi: {name}")))).await;
                            },
                        ),
                        |m| m,
                    )
                    .abortable();
                    self.local_download_abort = Some(handle);
                    return task;
                }

                let Some(srv) = self
                    .settings
                    .remote_servers
                    .iter()
                    .find(|s| s.id == self.download_target)
                    .or_else(|| self.active_remote_entry())
                else {
                    self.remote_status_note = "Uzak sunucu bulunamadı.".to_string();
                    return Task::none();
                };
                let target_dir = if srv.last_download_dir.is_empty() {
                    "/content/models".to_string()
                } else {
                    srv.last_download_dir.clone()
                };
                let client = RemoteAgentClient::new(
                    self.http.clone(),
                    srv.base_url.clone(),
                    self.resolve_remote_key(srv),
                );
                let label = srv.label.clone();
                self.remote_status_note = format!("{} → {label} indiriliyor…", model.name);
                Task::perform(
                    async move {
                        client
                            .start_download(serde_json::json!({
                                "repo": model.repo,
                                "url": url,
                                "target_dir": target_dir,
                                "filename": model.filename,
                                "expected_size": model.size_bytes,
                                "sha256": if model.sha256.is_empty() { None } else { Some(model.sha256) },
                            }))
                            .await
                            .map_err(|e| e.to_string())?;
                        Ok(format!("{} uzak indirme başlatıldı ({label}).", model.name))
                    },
                    Message::RemoteActionResult,
                )
            }
            Message::CancelLocalDownload => {
                if let Some(handle) = self.local_download_abort.take() {
                    handle.abort();
                }
                self.local_download = None;
                self.push_download_log("Yerel model indirmesi kullanıcı tarafından iptal edildi.");
                self.remote_status_note = "Yerel model indirmesi iptal edildi.".to_string();
                self.status_line = self.remote_status_note.clone();
                Task::none()
            }
            Message::DownloadLogLine(line) => {
                self.push_download_log(line);
                Task::none()
            }
            Message::ToggleDownloadLogDrawer => {
                self.download_log_open = !self.download_log_open;
                Task::none()
            }
            Message::ClearDownloadLog => {
                self.download_log.clear();
                Task::none()
            }
            Message::LocalDownloadProgress(snap) => {
                self.local_download = Some(snap);
                Task::none()
            }
            Message::LocalModelDownloadCompleted(res) => {
                self.local_download_abort = None;
                self.local_download = None;
                match res {
                    Ok(msg) => {
                        self.installed_models = scan_local_installed_models(self.repo_root.as_deref());
                        self.push_download_log(msg.clone());
                        if self.settings.mmproj_path.trim().is_empty() {
                            if let Some(mm_inst) = self
                                .installed_models
                                .iter()
                                .find(|m| m.label.to_ascii_lowercase().starts_with("mmproj"))
                            {
                                self.settings.mmproj_path = mm_inst.path.clone();
                                if let Some(p) = &self.settings_path {
                                    let _ = self.settings.save_to_file(p);
                                }
                            }
                        }
                        self.remote_status_note = msg.clone();
                        self.status_line = msg.clone();
                        if self.settings.desktop_notifications {
                            send_desktop_notification("Kayriva", msg);
                        }
                    }
                    Err(err) => {
                        let m = format!("Yerel indirme hatası: {err}");
                        self.push_download_log(m.clone());
                        self.remote_status_note = m.clone();
                        self.status_line = m;
                    }
                }
                Task::none()
            }
            Message::HfSyncRepoChanged(val) => {
                self.hf_sync_repo_draft = val;
                Task::none()
            }
            Message::SyncHfCatalog => {
                let repo = self.hf_sync_repo_draft.trim().to_string();
                if repo.is_empty() {
                    return Task::none();
                }
                let client = self.http.clone();
                self.remote_status_note = format!("Hugging Face taranıyor: {repo}…");
                Task::perform(
                    async move { sync_hf_repo_models(&client, &repo).await },
                    Message::HfCatalogSynced,
                )
            }
            Message::HfCatalogSynced(res) => {
                match res {
                    Ok(models) => {
                        let mut added = 0usize;
                        for m in models {
                            if !self.catalog.iter().any(|existing| existing.id == m.id) {
                                self.catalog.push(m);
                                added += 1;
                            }
                        }
                        self.hf_sync_repo_draft.clear();
                        self.remote_status_note = format!("{added} yeni GGUF varyantı kataloğa eklendi.");
                        self.status_line = self.remote_status_note.clone();
                    }
                    Err(err) => {
                        self.remote_status_note = format!("Katalog senkron hatası: {err}");
                    }
                }
                Task::none()
            }
        }
    }

    fn ensure_assistant_tail(&mut self) -> &mut UiMessage {
        let needs_new = self
            .messages
            .last()
            .map(|m| m.role != "assistant")
            .unwrap_or(true);
        if needs_new {
            self.messages.push(UiMessage::assistant("", ""));
        }
        self.messages.last_mut().expect("assistant tail exists")
    }

    fn load_diff_task(&self) -> Task<Message> {
        let Some(root) = self
            .active_swarm_worktree
            .as_ref()
            .map(|(_, p)| p.clone())
            .or_else(|| self.active_project_path())
        else {
            return Task::none();
        };
        Task::perform(
            async move { git_diff_summary(&root).await.map_err(|e| e.to_string()) },
            Message::DiffLoaded,
        )
    }

    pub fn view(&self) -> Element<'_, Message> {
        let chat_card = container(self.view_center())
            .width(Length::Fill)
            .height(Length::Fill)
            .style(theme::workspace_card_style);

        let mut panes_row = Row::new()
            .spacing(8)
            .width(Length::Fill)
            .height(Length::Fill)
            .push(chat_card);
        if self.side_pane_open {
            panes_row = panes_row.push(view_side_pane(self));
        }

        let panes_wrap = container(panes_row)
            .width(Length::Fill)
            .height(Length::Fill)
            .padding(Padding {
                top: 0.0,
                right: 8.0,
                bottom: 8.0,
                left: 0.0,
            });

        let body_row = row![self.view_sidebar(), panes_wrap]
            .height(Length::Fill)
            .width(Length::Fill);

        let framed = container(column![self.view_unified_header(), body_row])
            .width(Length::Fill)
            .height(Length::Fill)
            .style(theme::window_frame_style);

        let mut root_stack = stack![framed];
        if self.settings_open {
            root_stack = root_stack.push(view_settings_overlay(self));
        }
        if self.show_add_notebook {
            root_stack = root_stack.push(self.view_add_notebook_modal());
        }
        if self.command_palette_open {
            root_stack = root_stack.push(self.view_command_palette());
        }
        if let Some(img_path) = &self.viewer_image_path {
            root_stack = root_stack.push(self.view_image_viewer_modal(img_path));
        }
        root_stack.into()
    }

    fn view_image_viewer_modal<'a>(&'a self, img_path: &'a str) -> Element<'a, Message> {
        let lang = &self.settings.language;
        let name = Path::new(img_path)
            .file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| img_path.to_string());
        let zoom_pct = (self.viewer_image_zoom * 100.0).round() as i32;
        let img_w = (760.0 * self.viewer_image_zoom).clamp(240.0, 1800.0);
        let handle = iced::widget::image::Handle::from_path(img_path);

        let modal = container(
            column![
                row![
                    svg_icon("file", "#cbb8f4", 16.0),
                    text(name)
                        .size(13.5)
                        .font(theme::FONT_UI_SEMIBOLD)
                        .color(theme::TEXT_PRIMARY),
                    space::horizontal(),
                    button(text("-").size(13))
                        .padding([3, 9])
                        .style(theme::secondary_button_style)
                        .on_press(Message::ImageViewerZoom(-0.25)),
                    text(format!("{zoom_pct}%"))
                        .size(11.5)
                        .color(theme::TEXT_MUTED),
                    button(text("+").size(13))
                        .padding([3, 9])
                        .style(theme::secondary_button_style)
                        .on_press(Message::ImageViewerZoom(0.25)),
                    button(svg_icon("close", "#a4aec4", 14.0))
                        .padding([4, 6])
                        .style(theme::ghost_button_style(false))
                        .on_press(Message::CloseImageViewer),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
                rule::horizontal(1),
                scrollable(
                    container(
                        iced::widget::image(handle)
                            .width(Length::Fixed(img_w))
                            .content_fit(iced::ContentFit::Contain),
                    )
                    .width(Length::Fill)
                    .align_x(Alignment::Center)
                    .padding(8),
                )
                .height(Length::Fixed(520.0)),
                row![
                    text(t(lang, "Görsel görüntüleyici"))
                        .size(11)
                        .color(theme::TEXT_DIM),
                    space::horizontal(),
                    text(img_path).size(10.5).color(theme::TEXT_DIM),
                ],
            ]
            .spacing(10),
        )
        .padding(16)
        .max_width(960)
        .width(Length::Fill)
        .style(theme::settings_overlay_style);

        mouse_area(
            container(mouse_area(modal).on_press(Message::Noop))
                .width(Length::Fill)
                .height(Length::Fill)
                .align_x(Alignment::Center)
                .align_y(Alignment::Center)
                .padding(24)
                .style(|_t| container::Style {
                    background: Some(iced::Background::Color(iced::Color::from_rgba(
                        0.0, 0.0, 0.0, 0.72,
                    ))),
                    ..Default::default()
                }),
        )
        .on_press(Message::CloseImageViewer)
        .into()
    }

    fn view_unified_header(&self) -> Element<'_, Message> {
        let lang = &self.settings.language;
        let chat_title = self
            .active_chat_id
            .as_deref()
            .and_then(|id| self.chats.iter().find(|c| c.id == id))
            .map(|c| c.title.as_str())
            .unwrap_or_else(|| t(lang, "Yeni sohbet"));

        let active_nb = self
            .active_notebook_id
            .as_deref()
            .and_then(|id| self.notebooks.iter().find(|n| n.id == id));

        let left_brand = mouse_area(
            container(
                row![
                    svg_icon("kayriva", "#cbb8f4", 19.0),
                    text("Kayriva")
                        .size(14.5)
                        .font(theme::FONT_UI_SEMIBOLD)
                        .color(theme::TEXT_PRIMARY),
                    container(
                        text(format!("v{}", env!("CARGO_PKG_VERSION")))
                            .size(9.5)
                            .font(theme::FONT_UI_MEDIUM)
                            .color(theme::TEXT_MUTED),
                    )
                    .padding([2, 6])
                    .style(theme::badge_style),
                    space::horizontal(),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
            )
            .width(Length::Fixed(260.0))
            .height(Length::Fill)
            .padding([0, 16])
            .align_y(Alignment::Center),
        )
        .on_press(Message::WindowDrag);

        let mut right_left = Row::new().spacing(8).align_y(Alignment::Center);
        if let Some(nb) = active_nb {
            right_left = right_left
                .push(
                    button(
                        row![
                            svg_icon("book", "#cbb8f4", 13.0),
                            text(&nb.title)
                                .size(12.5)
                                .font(theme::FONT_UI_SEMIBOLD)
                                .color(theme::ACCENT),
                        ]
                        .spacing(6)
                        .align_y(Alignment::Center),
                    )
                    .padding([3, 9])
                    .style(theme::pill_button_style(true))
                    .on_press(Message::SelectNotebook(nb.id.clone())),
                )
                .push(
                    button(text(t(lang, "Çık")).size(11).font(theme::FONT_UI_MEDIUM))
                        .padding([3, 8])
                        .style(theme::ghost_button_style(false))
                        .on_press(Message::ExitNotebookMode),
                );
        } else {
            right_left = right_left.push(
                text(chat_title)
                    .size(13.5)
                    .font(theme::FONT_UI_SEMIBOLD)
                    .color(theme::TEXT_PRIMARY),
            );
        }

        let drag_gap = mouse_area(
            space::horizontal()
                .width(Length::Fill)
                .height(Length::Fill),
        )
        .on_press(Message::WindowDrag);

        let action_btn = if active_nb.is_some() {
            button(
                row![
                    svg_icon("plus", "#cbb8f4", 12.5),
                    text(t(lang, "Kaynak ekle"))
                        .size(11.5)
                        .font(theme::FONT_UI_MEDIUM),
                ]
                .spacing(5)
                .align_y(Alignment::Center),
            )
            .padding([5, 10])
            .style(theme::secondary_button_style)
            .on_press(Message::ToggleAddNotebookSource)
        } else {
            button(svg_icon(
                "overview",
                if self.overview_open { "#cbb8f4" } else { "#a4aec4" },
                15.0,
            ))
            .width(Length::Fixed(30.0))
            .height(Length::Fixed(30.0))
            .padding(7)
            .style(theme::pill_button_style(self.overview_open))
            .on_press(Message::ToggleOverview)
        };

        let pane_btn = button(svg_icon(
            "panel-right",
            if self.side_pane_open { "#cbb8f4" } else { "#a4aec4" },
            15.0,
        ))
        .width(Length::Fixed(30.0))
        .height(Length::Fixed(30.0))
        .padding(7)
        .style(theme::pill_button_style(self.side_pane_open))
        .on_press(Message::ToggleSidePane);

        fn win_btn<'a>(
            glyph: Element<'a, Message>,
            is_close: bool,
            msg: Message,
        ) -> Element<'a, Message> {
            button(
                container(glyph)
                    .center_x(Length::Fill)
                    .center_y(Length::Fill),
            )
            .width(Length::Fixed(40.0))
            .height(Length::Fixed(44.0))
            .padding(0)
            .style(theme::window_control_button_style(is_close))
            .on_press(msg)
            .into()
        }
        let min_glyph: Element<'_, Message> = container(space::horizontal())
            .width(Length::Fixed(10.0))
            .height(Length::Fixed(1.5))
            .style(|_t| container::Style {
                background: Some(iced::Background::Color(iced::Color::from_rgb8(
                    0xc5, 0xcd, 0xe0,
                ))),
                ..Default::default()
            })
            .into();
        let max_glyph: Element<'_, Message> = container(space::horizontal())
            .width(Length::Fixed(10.0))
            .height(Length::Fixed(10.0))
            .style(|_t| container::Style {
                border: iced::Border {
                    color: iced::Color::from_rgb8(0xc5, 0xcd, 0xe0),
                    width: 1.25,
                    radius: 1.5.into(),
                },
                ..Default::default()
            })
            .into();
        let close_glyph: Element<'_, Message> = svg_icon("close", "#d8deec", 13.0).into();

        let right_bar = container(
            row![
                container(right_left).padding(Padding {
                    top: 0.0,
                    right: 8.0,
                    bottom: 0.0,
                    left: 6.0,
                }),
                drag_gap,
                row![action_btn, pane_btn]
                    .spacing(6)
                    .align_y(Alignment::Center),
                container(space::horizontal().width(8.0)),
                container(rule::vertical(1)).height(Length::Fixed(16.0)),
                container(space::horizontal().width(4.0)),
                win_btn(min_glyph, false, Message::WindowMinimize),
                win_btn(max_glyph, false, Message::WindowToggleMaximize),
                win_btn(close_glyph, true, Message::WindowClose),
            ]
            .height(Length::Fill)
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .align_y(Alignment::Center);

        row![left_brand, right_bar]
            .height(Length::Fixed(44.0))
            .width(Length::Fill)
            .align_y(Alignment::Center)
            .into()
    }

    fn view_add_notebook_modal(&self) -> Element<'_, Message> {
        let lang = &self.settings.language;
        let presets = ["Ders & Sınav", "Araştırma", "Proje Dokümantasyonu", "Kitap Özeti"];
        let mut preset_row = Row::new().spacing(6);
        for p in presets {
            let active = self.notebook_preset == p;
            preset_row = preset_row.push(
                button(text(t(lang, p)).size(11.5).font(theme::FONT_UI_MEDIUM))
                    .padding([5, 10])
                    .style(theme::pill_button_style(active))
                    .on_press(Message::SelectNotebookPreset(p.to_string())),
            );
        }

        let modal = container(
            column![
                row![
                    svg_icon("book", "#cbb8f4", 18.0),
                    text(t(lang, "Yeni not defteri"))
                        .size(16)
                        .font(theme::FONT_UI_SEMIBOLD)
                        .color(theme::TEXT_PRIMARY),
                    space::horizontal(),
                    button(svg_icon("close", "#828da6", 14.0))
                        .padding([4, 6])
                        .style(theme::ghost_button_style(false))
                        .on_press(Message::DismissPopovers),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
                text(t(lang, "Konu başlığını gir, bir tür seç ve istersen başlangıç notunu ekle."))
                    .size(12.5)
                    .color(theme::TEXT_MUTED),
                text_input(t(lang, "Not defteri adı…"), &self.notebook_title_draft)
                    .on_input(Message::NotebookTitleDraftChanged)
                    .on_submit(Message::CreateNotebookConfirm)
                    .size(13.5)
                    .padding([9, 12])
                    .style(theme::input_style),
                column![
                    text(t(lang, "Şablon türü"))
                        .size(11.5)
                        .font(theme::FONT_UI_SEMIBOLD)
                        .color(theme::TEXT_DIM),
                    preset_row,
                ]
                .spacing(6),
                text_input(
                    t(lang, "İsteğe bağlı ilk kaynak / özet notu…"),
                    &self.notebook_initial_note_draft,
                )
                .on_input(Message::NotebookInitialNoteChanged)
                .size(12.5)
                .padding([9, 12])
                .style(theme::input_style),
                row![
                    space::horizontal(),
                    button(text(t(lang, "İptal")).size(12.5).font(theme::FONT_UI_MEDIUM))
                        .padding([7, 14])
                        .style(theme::ghost_button_style(false))
                        .on_press(Message::DismissPopovers),
                    button(text(t(lang, "Oluştur")).size(12.5).font(theme::FONT_UI_SEMIBOLD))
                        .padding([7, 18])
                        .style(theme::primary_button_style)
                        .on_press(Message::CreateNotebookConfirm),
                ]
                .spacing(8),
            ]
            .spacing(12),
        )
        .padding(20)
        .max_width(480)
        .width(Length::Fill)
        .style(theme::settings_overlay_style);

        mouse_area(
            container(mouse_area(modal).on_press(Message::Noop))
                .width(Length::Fill)
                .height(Length::Fill)
                .align_x(Alignment::Center)
                .align_y(Alignment::Center)
                .padding(24)
                .style(|_t| container::Style {
                    background: Some(iced::Background::Color(iced::Color::from_rgba(
                        0.0, 0.0, 0.0, 0.58,
                    ))),
                    ..Default::default()
                }),
        )
        .on_press(Message::DismissPopovers)
        .into()
    }

    fn view_sidebar(&self) -> Element<'_, Message> {
        let lang = &self.settings.language;
        let new_btn = button(
            row![
                svg_icon("plus", "#e8ecf5", 14.0),
                text(t(lang, "Yeni sohbet")).size(13).color(theme::TEXT_PRIMARY),
                space::horizontal(),
                text("Ctrl N").size(11).color(theme::TEXT_DIM),
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        )
        .width(Length::Fill)
        .padding([8, 12])
        .style(theme::new_chat_button_style)
        .on_press(Message::NewChat);

        let search = container(
            row![
                svg_icon("search", "#636b7e", 14.0),
                text_input(t(lang, "Sohbetlerde ara…"), &self.chat_search)
                    .on_input(Message::ChatSearchChanged)
                    .size(13)
                    .padding([6, 4])
                    .style(theme::borderless_input_style),
            ]
            .spacing(6)
            .align_y(Alignment::Center),
        )
        .padding([2, 10])
        .width(Length::Fill)
        .style(theme::search_box_container_style);

        let nb_icon = if self.notebooks_expanded {
            "chevron-down"
        } else {
            "chevron-right"
        };
        let nb_header = button(
            row![
                svg_icon(nb_icon, "#a4aec4", 13.0),
                text(t(lang, "Not defterleri"))
                    .size(12)
                    .font(theme::FONT_UI_SEMIBOLD)
                    .color(theme::TEXT_MUTED),
            ]
            .spacing(5)
            .align_y(Alignment::Center),
        )
        .padding([3, 4])
        .style(theme::ghost_button_style(false))
        .on_press(Message::ToggleNotebooksExpanded);

        let mut nb_section = Column::new().spacing(3);
        nb_section = nb_section.push(nb_header);
        if self.notebooks_expanded {
            nb_section = nb_section.push(
                button(
                    row![
                        svg_icon("plus", "#b8a6f2", 13.0),
                        text(t(lang, "Yeni not defteri"))
                            .size(12.5)
                            .font(theme::FONT_UI_MEDIUM)
                            .color(theme::TEXT_SECONDARY),
                    ]
                    .spacing(7)
                    .align_y(Alignment::Center),
                )
                .width(Length::Fill)
                .padding([6, 10])
                .style(theme::sidebar_item_style(false))
                .on_press(Message::ToggleAddNotebook),
            );
            for nb in &self.notebooks {
                let active = self.active_notebook_id.as_deref() == Some(nb.id.as_str());
                let open_btn = button(
                    row![
                        svg_icon("book", if active { "#cbb8f4" } else { "#a4aec4" }, 13.5),
                        text(&nb.title).size(13).font(theme::FONT_UI_MEDIUM),
                    ]
                    .spacing(7)
                    .align_y(Alignment::Center),
                )
                .width(Length::Fill)
                .padding([6, 10])
                .style(theme::sidebar_item_style(active))
                .on_press(Message::SelectNotebook(nb.id.clone()));
                let del_btn = button(svg_icon("close", "#828da6", 11.0))
                    .padding([5, 6])
                    .style(theme::ghost_button_style(false))
                    .on_press(Message::DeleteNotebook(nb.id.clone()));
                nb_section = nb_section.push(row![open_btn, del_btn].align_y(Alignment::Center));
            }
        }

        let proj_icon = if self.projects_expanded {
            "chevron-down"
        } else {
            "chevron-right"
        };
        let proj_header = row![
            button(
                row![
                    svg_icon(proj_icon, "#8f98ad", 13.0),
                    text(t(lang, "Projeler")).size(12).color(theme::TEXT_MUTED),
                ]
                .spacing(5)
                .align_y(Alignment::Center),
            )
            .padding([3, 4])
            .style(theme::ghost_button_style(false))
            .on_press(Message::ToggleProjectsExpanded),
            space::horizontal(),
            button(svg_icon("plus", "#8f98ad", 14.0))
                .padding([4, 6])
                .style(theme::ghost_button_style(false))
                .on_press(Message::ToggleAddProject),
        ]
        .align_y(Alignment::Center);

        let mut proj_section = Column::new().spacing(4);
        proj_section = proj_section.push(proj_header);
        if self.show_add_project {
            proj_section = proj_section.push(
                row![
                    text_input(t(lang, "Klasör yolu…"), &self.project_path_draft)
                        .on_input(Message::ProjectPathDraftChanged)
                        .on_submit(Message::AddProjectConfirm)
                        .size(13)
                        .padding([5, 8])
                        .style(theme::input_style),
                    button(text(t(lang, "Ekle")).size(11))
                        .padding([5, 8])
                        .style(theme::primary_button_style)
                        .on_press(Message::AddProjectConfirm),
                ]
                .spacing(4),
            );
        }
        if self.projects_expanded {
            if self.projects.is_empty() {
                proj_section = proj_section.push(
                    container(text(t(lang, "Proje yok")).size(12).color(theme::TEXT_DIM))
                        .padding([4, 8]),
                );
            } else {
                for p in &self.projects {
                    let active = self.active_project_id.as_deref() == Some(p.id.as_str());
                    proj_section = proj_section.push(
                        button(
                            row![
                                svg_icon("folder", "#8f98ad", 14.0),
                                text(&p.title).size(12),
                            ]
                            .spacing(7)
                            .align_y(Alignment::Center),
                        )
                        .width(Length::Fill)
                        .padding([6, 10])
                        .style(theme::sidebar_item_style(active))
                        .on_press(Message::SelectProject(Some(p.id.clone()))),
                    );
                }
            }
        }

        let q = self.chat_search.trim().to_lowercase();
        let mut chat_list = Column::new().spacing(2).width(Length::Fill);
        let mut shown = 0usize;
        for chat in &self.chats {
            if !q.is_empty() && !chat.title.to_lowercase().contains(&q) {
                continue;
            }
            shown += 1;
            let active = self.active_chat_id.as_deref() == Some(chat.id.as_str());
            let select_btn = button(
                row![
                    svg_icon("chat", if active { "#cbb8f4" } else { "#636b7e" }, 13.0),
                    text(&chat.title).size(13),
                ]
                .spacing(7)
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .padding([7, 10])
            .style(theme::sidebar_item_style(active))
            .on_press(Message::SelectChat(chat.id.clone()));
            let del_btn = button(svg_icon("close", "#636b7e", 11.0))
                .padding([6, 6])
                .style(theme::ghost_button_style(false))
                .on_press(Message::DeleteChat(chat.id.clone()));
            chat_list = chat_list.push(row![select_btn, del_btn].align_y(Alignment::Center));
        }
        if shown == 0 {
            chat_list = chat_list.push(
                container(
                    text(if q.is_empty() {
                        t(lang, "Henüz sohbet yok")
                    } else {
                        t(lang, "Sonuç bulunamadı")
                    })
                    .size(12)
                    .color(theme::TEXT_DIM),
                )
                .padding([6, 8]),
            );
        }

        let footer = column![
            rule::horizontal(1),
            button(
                row![
                    svg_icon("settings", "#8f98ad", 15.0),
                    text(t(lang, "Ayarlar")).size(13).color(theme::TEXT_SECONDARY),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .padding([7, 10])
            .style(theme::sidebar_item_style(false))
            .on_press(Message::OpenSettings(SettingsSection::General)),
        ]
        .spacing(8);

        container(
            column![
                new_btn,
                search,
                nb_section,
                proj_section,
                container(text(t(lang, "Sohbetler")).size(12).color(theme::TEXT_MUTED)).padding([6, 4]),
                scrollable(chat_list).height(Length::Fill),
                footer,
            ]
            .spacing(10)
            .padding(Padding {
                top: 4.0,
                right: 12.0,
                bottom: 12.0,
                left: 12.0,
            }),
        )
        .width(260)
        .height(Length::Fill)
        .style(theme::sidebar_style)
        .into()
    }

    fn view_center(&self) -> Element<'_, Message> {
        let lang = &self.settings.language;
        let active_nb = self
            .active_notebook_id
            .as_deref()
            .and_then(|id| self.notebooks.iter().find(|n| n.id == id));

        let mut center = Column::new().width(Length::Fill).height(Length::Fill);

        let mut msg_col = Column::new()
            .spacing(16)
            .padding([24, 28])
            .width(Length::Fill)
            .align_x(Alignment::Center);

        if let (Some(nb), true) = (active_nb, self.messages.is_empty()) {
            let nb_id = nb.id.clone();
            let nb_chats: Vec<&ChatRecord> = self
                .chats
                .iter()
                .filter(|c| c.notebook_id.as_deref() == Some(nb_id.as_str()))
                .collect();

            let mut home = Column::new()
                .spacing(18)
                .max_width(720)
                .width(Length::Fill);

            home = home.push(
                row![
                    row![
                        container(svg_icon("book", "#cbb8f4", 24.0))
                            .padding(10)
                            .style(theme::card_style),
                        column![
                            if self.renaming_notebook {
                                Element::from(
                                    row![
                                        text_input("Yeni ad…", &self.notebook_rename_draft)
                                            .on_input(Message::RenameNotebookDraftChanged)
                                            .on_submit(Message::ConfirmRenameNotebook)
                                            .size(14)
                                            .padding([6, 10])
                                            .width(Length::Fixed(240.0))
                                            .style(theme::input_style),
                                        button(text("Kaydet").size(11.5).font(theme::FONT_UI_MEDIUM))
                                            .padding([6, 10])
                                            .style(theme::primary_button_style)
                                            .on_press(Message::ConfirmRenameNotebook),
                                        button(text("İptal").size(11.5).font(theme::FONT_UI_MEDIUM))
                                            .padding([6, 10])
                                            .style(theme::ghost_button_style(false))
                                            .on_press(Message::CancelRenameNotebook),
                                    ]
                                    .spacing(6)
                                    .align_y(Alignment::Center),
                                )
                            } else {
                                Element::from(
                                    row![
                                        text(&nb.title)
                                            .size(28)
                                            .font(theme::FONT_UI_SEMIBOLD)
                                            .color(theme::TEXT_PRIMARY),
                                        button(text("Adı değiştir").size(11).font(theme::FONT_UI_MEDIUM))
                                            .padding([3, 8])
                                            .style(theme::ghost_button_style(false))
                                            .on_press(Message::StartRenameNotebook),
                                    ]
                                    .spacing(10)
                                    .align_y(Alignment::Center),
                                )
                            },
                            text(format!(
                                "{} bölüm/kaynak · {} sohbet",
                                self.notebook_sections.len(),
                                nb_chats.len()
                            ))
                            .size(12.5)
                            .color(theme::TEXT_MUTED),
                        ]
                        .spacing(3),
                    ]
                    .spacing(12)
                    .align_y(Alignment::Center),
                    space::horizontal(),
                    button(
                        row![
                            svg_icon("plus", "#cbb8f4", 13.0),
                            text("Kaynak ekle").size(12.5).font(theme::FONT_UI_MEDIUM),
                        ]
                        .spacing(6)
                        .align_y(Alignment::Center),
                    )
                    .padding([8, 14])
                    .style(theme::secondary_button_style)
                    .on_press(Message::ToggleAddNotebookSource),
                ]
                .align_y(Alignment::Center),
            );

            if self.show_add_notebook_source {
                home = home.push(
                    container(
                        column![
                            text("Not defterine kaynak veya not ekle")
                                .size(13)
                                .font(theme::FONT_UI_SEMIBOLD)
                                .color(theme::TEXT_PRIMARY),
                            row![
                                text_input(
                                    "PDF / Markdown / metin dosya yolu…",
                                    &self.notebook_source_path,
                                )
                                .on_input(Message::NotebookSourcePathChanged)
                                .on_submit(Message::ImportPathToNotebookSection)
                                .size(12.5)
                                .padding([7, 10])
                                .style(theme::input_style),
                                button(text("Dosyayı ekle").size(12).font(theme::FONT_UI_MEDIUM))
                                    .padding([7, 12])
                                    .style(theme::primary_button_style)
                                    .on_press(Message::ImportPathToNotebookSection),
                            ]
                            .spacing(8),
                            rule::horizontal(1),
                            text_input("Bölüm başlığı…", &self.notebook_source_title)
                                .on_input(Message::NotebookSourceTitleChanged)
                                .size(12.5)
                                .padding([7, 10])
                                .style(theme::input_style),
                            text_input(
                                "Kaynak veya çalışma notu metnini yapıştır (#etiket ekleyebilirsin)…",
                                &self.notebook_source_body,
                            )
                            .on_input(Message::NotebookSourceBodyChanged)
                            .size(12.5)
                            .padding([8, 10])
                            .style(theme::input_style),
                            row![
                                space::horizontal(),
                                button(text("İptal").size(12).font(theme::FONT_UI_MEDIUM))
                                    .padding([6, 12])
                                    .style(theme::ghost_button_style(false))
                                    .on_press(Message::ToggleAddNotebookSource),
                                button(text("Bölüm olarak ekle").size(12).font(theme::FONT_UI_MEDIUM))
                                    .padding([6, 12])
                                    .style(theme::primary_button_style)
                                    .on_press(Message::AddNotebookManualSection),
                            ]
                            .spacing(8),
                        ]
                        .spacing(9),
                    )
                    .padding(16)
                    .width(Length::Fill)
                    .style(theme::card_style),
                );
            }

            home = home.push(
                row![
                    button(
                        row![
                            svg_icon("sparkles", "#cbb8f4", 13.5),
                            text("Bölümlerden test").size(12.5).font(theme::FONT_UI_MEDIUM),
                        ]
                        .spacing(6)
                        .align_y(Alignment::Center),
                    )
                    .padding([8, 14])
                    .style(theme::secondary_button_style)
                    .on_press(Message::GenerateFromNotebookSection {
                        section_id: None,
                        mode: StudyBuilderMode::Quiz,
                    }),
                    button(
                        row![
                            svg_icon("layers", "#cbb8f4", 13.5),
                            text("Bilgi kartları").size(12.5).font(theme::FONT_UI_MEDIUM),
                        ]
                        .spacing(6)
                        .align_y(Alignment::Center),
                    )
                    .padding([8, 14])
                    .style(theme::secondary_button_style)
                    .on_press(Message::GenerateFromNotebookSection {
                        section_id: None,
                        mode: StudyBuilderMode::Flashcards,
                    }),
                    button(
                        row![
                            svg_icon("fork", "#cbb8f4", 13.5),
                            text("Kavram haritası").size(12.5).font(theme::FONT_UI_MEDIUM),
                        ]
                        .spacing(6)
                        .align_y(Alignment::Center),
                    )
                    .padding([8, 14])
                    .style(theme::secondary_button_style)
                    .on_press(Message::GenerateFromNotebookSection {
                        section_id: None,
                        mode: StudyBuilderMode::Mindmap,
                    }),
                ]
                .spacing(10),
            );

            let mut hist_col = Column::new().spacing(6).push(
                text("Önceki sohbetler")
                    .size(12.5)
                    .font(theme::FONT_UI_SEMIBOLD)
                    .color(theme::TEXT_MUTED),
            );
            if nb_chats.is_empty() {
                hist_col = hist_col.push(
                    row![
                        svg_icon("chat", "#828da6", 14.0),
                        text("Bu not defterindeki sohbetler burada gösterilir.")
                            .size(12.5)
                            .color(theme::TEXT_DIM),
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center),
                );
            } else {
                for ch in nb_chats {
                    hist_col = hist_col.push(
                        button(
                            row![
                                svg_icon("chat", "#a4aec4", 14.0),
                                text(&ch.title)
                                    .size(13)
                                    .font(theme::FONT_UI_MEDIUM)
                                    .color(theme::TEXT_PRIMARY),
                            ]
                            .spacing(8)
                            .align_y(Alignment::Center),
                        )
                        .width(Length::Fill)
                        .padding([9, 12])
                        .style(theme::secondary_button_style)
                        .on_press(Message::SelectChat(ch.id.clone())),
                    );
                }
            }
            home = home.push(hist_col);
            msg_col = msg_col.push(container(home).padding([48, 16]).max_width(720));
        } else if self.messages.is_empty() {
            let mut sug_row = Row::new().spacing(12).width(Length::Fill);
            for (title, prompt, icon_name) in WELCOME_SUGGESTIONS {
                sug_row = sug_row.push(starter_card(
                    t(lang, title),
                    t(lang, prompt),
                    icon_name,
                ));
            }
            let links = row![
                button(
                    row![
                        svg_icon("models", "#8f98ad", 14.0),
                        text(t(lang, "Modelini seçerek başla"))
                            .size(12)
                            .color(theme::TEXT_MUTED),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center),
                )
                .padding([5, 10])
                .style(theme::ghost_button_style(false))
                .on_press(Message::OpenSettings(SettingsSection::Models)),
                button(
                    row![
                        svg_icon("book", "#8f98ad", 14.0),
                        text(t(lang, "İstemler")).size(12).color(theme::TEXT_MUTED),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center),
                )
                .padding([5, 10])
                .style(theme::ghost_button_style(false))
                .on_press(Message::OpenSettings(SettingsSection::Guide)),
            ]
            .spacing(10)
            .align_y(Alignment::Center);

            let hero = container(
                column![
                    svg_icon("kayriva", "#cbb8f4", 44.0),
                    text(t(lang, WELCOME_TITLE))
                        .size(32)
                        .font(theme::FONT_UI_SEMIBOLD)
                        .color(theme::TEXT_PRIMARY)
                        .align_x(Alignment::Center),
                    text(t(lang, WELCOME_SUBTITLE))
                        .size(14)
                        .color(theme::TEXT_MUTED)
                        .align_x(Alignment::Center),
                    container(sug_row).padding([12, 0]).width(Length::Fill),
                    links,
                ]
                .spacing(14)
                .align_x(Alignment::Center),
            )
            .padding([54, 16])
            .max_width(680);
            msg_col = msg_col.push(hero);
        } else {
            let mut stream_col = Column::new().spacing(14).max_width(820).width(Length::Fill);
            for (idx, msg) in self.messages.iter().enumerate() {
                if msg.role == "user" {
                    stream_col = stream_col.push(
                        row![
                            space::horizontal(),
                            container(text(&msg.content).size(14).color(theme::TEXT_PRIMARY))
                                .padding([10, 14])
                                .max_width(680)
                                .style(theme::user_bubble_style),
                        ]
                        .width(Length::Fill),
                    );
                } else {
                    let mut assistant_col = Column::new().spacing(10).width(Length::Fill);
                    let is_streaming_here = self.streaming && idx + 1 == self.messages.len();
                    if is_streaming_here
                        && msg.reasoning.is_empty()
                        && msg.activity_groups.is_empty()
                    {
                        let secs = self
                            .stream_started_at
                            .map(|t| t.elapsed().as_secs())
                            .unwrap_or(0);
                        let live_lbl = if secs > 0 {
                            format!("Çalışıyor… · {secs} sn")
                        } else {
                            "Çalışıyor…".to_string()
                        };
                        assistant_col = assistant_col.push(
                            text(live_lbl)
                                .size(12.5)
                                .font(theme::FONT_UI_MEDIUM)
                                .color(theme::TEXT_MUTED),
                        );
                    }
                    if !msg.reasoning.is_empty() || !msg.activity_groups.is_empty() {
                        let total_steps: usize =
                            msg.activity_groups.iter().map(|g| g.items.len()).sum();
                        let done_steps: usize = msg
                            .activity_groups
                            .iter()
                            .flat_map(|g| g.items.iter())
                            .filter(|i| i.done)
                            .count();
                        let summary_label = if self.streaming && idx + 1 == self.messages.len() {
                            let secs = self
                                .stream_started_at
                                .map(|t| t.elapsed().as_secs())
                                .unwrap_or(0);
                            if secs > 0 {
                                format!("Çalışıyor… · {secs} sn")
                            } else {
                                "Çalışıyor…".to_string()
                            }
                        } else if msg.activity_elapsed_s >= 1.0 {
                            format!("{:.0} sn çalışıldı", msg.activity_elapsed_s)
                        } else if total_steps > 0 {
                            format!("{total_steps} adım çalıştırıldı")
                        } else {
                            "Düşünme süreci".to_string()
                        };
                        let root_chev = if msg.activity_root_expanded {
                            "chevron-down"
                        } else {
                            "chevron-right"
                        };
                        let mut root_header = row![
                            text(summary_label)
                                .size(12.5)
                                .font(theme::FONT_UI_MEDIUM)
                                .color(theme::TEXT_MUTED),
                            svg_icon(root_chev, "#636b7e", 12.0),
                        ]
                        .spacing(5)
                        .align_y(Alignment::Center);
                        if total_steps > 0 {
                            root_header = root_header
                                .push(space::horizontal().width(Length::Fixed(8.0)))
                                .push(
                                    row![
                                        svg_icon(
                                            if done_steps == total_steps {
                                                "check-circle"
                                            } else {
                                                "clock"
                                            },
                                            if done_steps == total_steps {
                                                "#4ade80"
                                            } else {
                                                "#b8a6f2"
                                            },
                                            12.0,
                                        ),
                                        text(format!("{done_steps}/{total_steps} adım"))
                                            .size(11.5)
                                            .color(theme::TEXT_DIM),
                                    ]
                                    .spacing(4)
                                    .align_y(Alignment::Center),
                                );
                        }

                        let mut log_col = Column::new().spacing(4).push(
                            button(root_header)
                                .padding([2, 4])
                                .style(theme::ghost_button_style(false))
                                .on_press(Message::ToggleActivityRoot(idx)),
                        );

                        if msg.activity_root_expanded {
                            let mut nested = Column::new()
                                .spacing(6)
                                .padding(Padding {
                                    top: 4.0,
                                    right: 0.0,
                                    bottom: 2.0,
                                    left: 14.0,
                                });
                            for (g_idx, grp) in msg.activity_groups.iter().enumerate() {
                                let g_chev = if grp.expanded {
                                    "chevron-down"
                                } else {
                                    "chevron-right"
                                };
                                nested = nested.push(
                                    button(
                                        row![
                                            text(&grp.title)
                                                .size(12.5)
                                                .font(theme::FONT_UI_MEDIUM)
                                                .color(theme::TEXT_SECONDARY),
                                            svg_icon(g_chev, "#636b7e", 12.0),
                                        ]
                                        .spacing(5)
                                        .align_y(Alignment::Center),
                                    )
                                    .padding([2, 4])
                                    .style(theme::ghost_button_style(false))
                                    .on_press(Message::ToggleActivityGroup(idx, g_idx)),
                                );

                                if grp.expanded {
                                    let mut items_col = Column::new()
                                        .spacing(3)
                                        .padding(Padding {
                                            top: 2.0,
                                            right: 0.0,
                                            bottom: 2.0,
                                            left: 16.0,
                                        });
                                    for (i_idx, act) in grp.items.iter().enumerate() {
                                        let icon_el = match act.kind {
                                            ActivityKind::FileRead
                                            | ActivityKind::FileEdit
                                            | ActivityKind::FileCreate => {
                                                file_type_icon(&act.target, 13.0)
                                            }
                                            ActivityKind::Command => {
                                                svg_icon("terminal", "#94a3b8", 13.0)
                                            }
                                            ActivityKind::Thinking => {
                                                svg_icon("thinking", "#b8a6f2", 13.0)
                                            }
                                            ActivityKind::Tool => {
                                                svg_icon("tools", "#a78bfa", 13.0)
                                            }
                                            ActivityKind::Web => svg_icon("globe", "#60a5fa", 13.0),
                                            ActivityKind::Info => svg_icon(
                                                if act.done { "check-circle" } else { "clock" },
                                                if act.done { "#4ade80" } else { "#b8a6f2" },
                                                12.5,
                                            ),
                                        };
                                        let mut item_row = row![
                                            text(&act.label).size(12).color(theme::TEXT_MUTED),
                                            icon_el,
                                            text(&act.target)
                                                .size(12)
                                                .font(theme::FONT_MONO)
                                                .color(theme::TEXT_SECONDARY),
                                        ]
                                        .spacing(6)
                                        .align_y(Alignment::Center);
                                        if let Some(lr) = &act.line_range {
                                            item_row = item_row.push(
                                                text(lr)
                                                    .size(11)
                                                    .font(theme::FONT_MONO)
                                                    .color(theme::TEXT_DIM),
                                            );
                                        }
                                        if let Some(add) = act.added {
                                            item_row = item_row.push(
                                                text(format!("+{add}"))
                                                    .size(11)
                                                    .font(theme::FONT_MONO)
                                                    .color(theme::DIFF_ADD),
                                            );
                                        }
                                        if let Some(rem) = act.removed {
                                            item_row = item_row.push(
                                                text(format!("-{rem}"))
                                                    .size(11)
                                                    .font(theme::FONT_MONO)
                                                    .color(theme::DIFF_DEL),
                                            );
                                        }
                                        if !act.detail.is_empty() {
                                            item_row = item_row.push(svg_icon(
                                                if act.expanded {
                                                    "chevron-down"
                                                } else {
                                                    "chevron-right"
                                                },
                                                "#636b7e",
                                                11.0,
                                            ));
                                        }
                                        let main_item_btn = button(item_row)
                                            .padding([3, 6])
                                            .style(theme::ghost_button_style(false))
                                            .on_press(Message::ToggleActivityItem(
                                                idx, g_idx, i_idx,
                                            ));
                                        if matches!(
                                            act.kind,
                                            ActivityKind::FileRead
                                                | ActivityKind::FileEdit
                                                | ActivityKind::FileCreate
                                        ) {
                                            items_col = items_col.push(
                                                row![
                                                    main_item_btn,
                                                    button(svg_icon("folder", "#636b7e", 11.5))
                                                        .padding([2, 4])
                                                        .style(theme::ghost_button_style(false))
                                                        .on_press(Message::OpenWorkspaceFile(
                                                            act.target.clone(),
                                                        )),
                                                ]
                                                .spacing(2)
                                                .align_y(Alignment::Center),
                                            );
                                        } else {
                                            items_col = items_col.push(main_item_btn);
                                        }
                                        if act.expanded && !act.detail.is_empty() {
                                            items_col = items_col.push(
                                                container(
                                                    text(&act.detail)
                                                        .size(11.5)
                                                        .font(theme::FONT_MONO)
                                                        .color(theme::TEXT_MUTED),
                                                )
                                                .padding([8, 10])
                                                .width(Length::Fill)
                                                .style(theme::reasoning_box_style),
                                            );
                                        }
                                    }
                                    nested = nested.push(items_col);
                                }
                            }
                            if !msg.reasoning.is_empty() {
                                let arrow = if msg.reasoning_expanded {
                                    "chevron-down"
                                } else {
                                    "chevron-right"
                                };
                                let thinking_label = if msg.activity_elapsed_s >= 1.0 {
                                    format!(
                                        "{:.0} saniye düşünüldü · {} karakter",
                                        msg.activity_elapsed_s,
                                        msg.reasoning.chars().count()
                                    )
                                } else {
                                    format!("Düşünme · {} karakter", msg.reasoning.chars().count())
                                };
                                nested = nested.push(
                                    button(
                                        row![
                                            svg_icon("thinking", "#b8a6f2", 13.0),
                                            text(thinking_label)
                                                .size(12)
                                                .font(theme::FONT_UI_MEDIUM)
                                                .color(theme::ACCENT),
                                            svg_icon(arrow, "#b8a6f2", 11.0),
                                        ]
                                        .spacing(5)
                                        .align_y(Alignment::Center),
                                    )
                                    .padding([2, 4])
                                    .style(theme::ghost_button_style(false))
                                    .on_press(Message::ToggleReasoning(idx)),
                                );
                                if msg.reasoning_expanded {
                                    nested = nested.push(
                                        container(
                                            text(&msg.reasoning)
                                                .size(12)
                                                .color(theme::TEXT_MUTED),
                                        )
                                        .padding(10)
                                        .width(Length::Fill)
                                        .style(theme::reasoning_box_style),
                                    );
                                }
                            }
                            log_col = log_col.push(nested);
                        }
                        assistant_col = assistant_col.push(log_col);
                    }
                    if !msg.plan_steps.is_empty() {
                        let done_n = msg
                            .plan_steps
                            .iter()
                            .filter(|s| s.state == "complete")
                            .count();
                        let mut plan_col = Column::new().spacing(5).push(
                            row![
                                svg_icon("plan", "#b8a6f2", 13.0),
                                text(format!("Görev adımları ({done_n}/{})", msg.plan_steps.len()))
                                    .size(12)
                                    .font(theme::FONT_UI_SEMIBOLD)
                                    .color(theme::TEXT_PRIMARY),
                            ]
                            .spacing(6)
                            .align_y(Alignment::Center),
                        );
                        for st in &msg.plan_steps {
                            let (ico, col_hex) = match st.state.as_str() {
                                "complete" => ("check-circle", "#4ade80"),
                                "in_progress" => ("clock", "#b8a6f2"),
                                _ => ("clock", "#636b7e"),
                            };
                            plan_col = plan_col.push(
                                row![
                                    svg_icon(ico, col_hex, 12.0),
                                    text(&st.title).size(12).color(if st.state == "complete" {
                                        theme::TEXT_MUTED
                                    } else {
                                        theme::TEXT_SECONDARY
                                    }),
                                ]
                                .spacing(6)
                                .align_y(Alignment::Center),
                            );
                        }
                        assistant_col = assistant_col.push(
                            container(plan_col)
                                .padding([10, 12])
                                .width(Length::Fill)
                                .style(theme::card_style),
                        );
                    }
                    let md_settings = markdown::Settings::with_style(
                        markdown::Style::from_palette(theme::kayriva_theme().palette()),
                    );
                    assistant_col = assistant_col.push(
                        markdown::view(&msg.markdown_items, md_settings).map(Message::OpenLink),
                    );
                    if let Some(quiz) = &msg.quiz {
                        assistant_col = assistant_col.push(view_quiz_card(idx, quiz));
                    }
                    if let Some(fc) = &msg.flashcards {
                        assistant_col = assistant_col.push(view_flashcard_card(idx, fc));
                    }
                    if let Some(cl) = &msg.checklist {
                        assistant_col = assistant_col.push(view_checklist_card(idx, cl));
                    }
                    if let Some(mm) = &msg.mindmap {
                        assistant_col = assistant_col.push(view_mindmap_card(idx, mm));
                    }
                    let touched_files = msg.activity_groups.iter().flat_map(|g| g.items.iter()).any(|i| {
                        matches!(i.kind, ActivityKind::FileEdit | ActivityKind::FileCreate)
                    });
                    let mut actions = row![
                        button(
                            row![
                                svg_icon("copy", "#636b7e", 13.0),
                                text("Kopyala").size(11).color(theme::TEXT_DIM),
                            ]
                            .spacing(4)
                            .align_y(Alignment::Center),
                        )
                        .padding([3, 7])
                        .style(theme::ghost_button_style(false))
                        .on_press(Message::CopyMessage(idx)),
                        button(
                            row![
                                svg_icon("fork", "#636b7e", 13.0),
                                text("Çatalla").size(11).color(theme::TEXT_DIM),
                            ]
                            .spacing(4)
                            .align_y(Alignment::Center),
                        )
                        .padding([3, 7])
                        .style(theme::ghost_button_style(false))
                        .on_press(Message::ForkFromMessage(idx)),
                        button(
                            row![
                                svg_icon("refresh", "#636b7e", 13.0),
                                text("Yeniden").size(11).color(theme::TEXT_DIM),
                            ]
                            .spacing(4)
                            .align_y(Alignment::Center),
                        )
                        .padding([3, 7])
                        .style(theme::ghost_button_style(false))
                        .on_press(Message::RegenerateFrom(idx)),
                        button(
                            row![
                                svg_icon("book", "#a4aec4", 12.5),
                                text("Bölüm kaydet").size(11).color(theme::TEXT_DIM),
                            ]
                            .spacing(4)
                            .align_y(Alignment::Center),
                        )
                        .padding([3, 7])
                        .style(theme::ghost_button_style(false))
                        .on_press(Message::SaveMessageAsNotebookSection(idx)),
                        button(
                            row![
                                svg_icon(
                                    "sparkles",
                                    if msg.pinned { "#b8a6f2" } else { "#636b7e" },
                                    12.5,
                                ),
                                text(if msg.pinned { "Sabitli" } else { "Sabitle" })
                                    .size(11)
                                    .color(if msg.pinned {
                                        theme::ACCENT
                                    } else {
                                        theme::TEXT_DIM
                                    }),
                            ]
                            .spacing(4)
                            .align_y(Alignment::Center),
                        )
                        .padding([3, 7])
                        .style(theme::ghost_button_style(msg.pinned))
                        .on_press(Message::TogglePinMessage(idx)),
                    ]
                    .spacing(4)
                    .align_y(Alignment::Center);
                    if idx + 1 == self.messages.len() && !self.streaming && self.last_stopped {
                        actions = actions.push(
                            button(
                                row![
                                    svg_icon("send", "#cbb8f4", 12.0),
                                    text("Devam et").size(11).color(theme::ACCENT),
                                ]
                                .spacing(4)
                                .align_y(Alignment::Center),
                            )
                            .padding([3, 8])
                            .style(theme::ghost_button_style(true))
                            .on_press(Message::ContinueLastResponse),
                        );
                    }
                    if touched_files {
                        actions = actions.push(
                            button(
                                row![
                                    svg_icon("review", "#b8a6f2", 12.5),
                                    text("İncele").size(11).color(theme::ACCENT),
                                ]
                                .spacing(4)
                                .align_y(Alignment::Center),
                            )
                            .padding([3, 7])
                            .style(theme::ghost_button_style(false))
                            .on_press(Message::SelectSideTab(SideTab::Review)),
                        );
                    }
                    if !is_streaming_here && !msg.content.trim().is_empty() {
                        assistant_col = assistant_col.push(actions);
                    }
                    stream_col = stream_col.push(assistant_col);
                }
            }
            // Extra bottom breathing room so the last answer never hugs the composer.
            stream_col = stream_col.push(space().height(Length::Fixed(36.0)));
            msg_col = msg_col.push(stream_col);
        }

        let chat_scroll = scrollable(msg_col)
            .id(CHAT_SCROLL_ID)
            .style(theme::scrollbar_style)
            .on_scroll(|vp| Message::ChatScrolled(vp.relative_offset().y))
            .height(Length::Fill)
            .width(Length::Fill);

        let mut base_body = Column::new().width(Length::Fill).height(Length::Fill);
        base_body = base_body.push(chat_scroll);
        base_body = base_body.push(self.view_composer());
        if !self.status_line.trim().is_empty() {
            base_body = base_body.push(
                container(text(&self.status_line).size(11).color(theme::TEXT_DIM))
                    .padding([2, 24])
                    .width(Length::Fill),
            );
        }

        // Zero-shift floating overlays layered above the chat canvas.
        let mut layers = stack![base_body];

        let any_popover = self.overview_open
            || self.model_picker_open
            || self.composer_menu_open
            || self.project_picker_open;
        if any_popover {
            layers = layers.push(
                mouse_area(
                    space::horizontal()
                        .width(Length::Fill)
                        .height(Length::Fill),
                )
                .on_press(Message::DismissPopovers),
            );
        }

        if self.overview_open {
            layers = layers.push(
                container(mouse_area(self.view_overview_card()).on_press(Message::Noop))
                    .width(Length::Fill)
                    .align_x(Alignment::End),
            );
        }

        if self.show_scroll_to_bottom {
            layers = layers.push(
                container(
                    button(svg_icon("arrow-down", "#e8ecf5", 16.0))
                        .width(Length::Fixed(34.0))
                        .height(Length::Fixed(34.0))
                        .padding(8)
                        .style(theme::scroll_bottom_button_style)
                        .on_press(Message::ScrollToBottom),
                )
                .width(Length::Fill)
                .height(Length::Fill)
                .align_x(Alignment::Center)
                .align_y(Alignment::End)
                .padding(iced::Padding {
                    top: 0.0,
                    right: 0.0,
                    bottom: 128.0,
                    left: 0.0,
                }),
            );
        }

        if self.input.starts_with('/') {
            layers = layers.push(
                container(self.view_slash_palette())
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .align_x(Alignment::Center)
                    .align_y(Alignment::End)
                    .padding(iced::Padding {
                        top: 0.0,
                        right: 24.0,
                        bottom: 128.0,
                        left: 24.0,
                    }),
            );
        } else if let Some(mq) = extract_active_mention(&self.input) {
            layers = layers.push(
                container(self.view_mention_palette(mq))
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .align_x(Alignment::Center)
                    .align_y(Alignment::End)
                    .padding(iced::Padding {
                        top: 0.0,
                        right: 24.0,
                        bottom: 128.0,
                        left: 24.0,
                    }),
            );
        } else if self.model_picker_open {
            layers = layers.push(
                container(mouse_area(self.view_model_picker_card()).on_press(Message::Noop))
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .align_x(Alignment::Center)
                    .align_y(Alignment::End)
                    .padding(iced::Padding {
                        top: 0.0,
                        right: 24.0,
                        bottom: 84.0,
                        left: 24.0,
                    }),
            );
        } else if self.composer_menu_open {
            layers = layers.push(
                container(mouse_area(self.view_composer_menu()).on_press(Message::Noop))
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .align_x(Alignment::Center)
                    .align_y(Alignment::End)
                    .padding(iced::Padding {
                        top: 0.0,
                        right: 24.0,
                        bottom: 118.0,
                        left: 24.0,
                    }),
            );
        } else if self.project_picker_open {
            layers = layers.push(
                container(mouse_area(self.view_project_picker()).on_press(Message::Noop))
                    .width(Length::Fill)
                    .height(Length::Fill)
                    .align_x(Alignment::Center)
                    .align_y(Alignment::End)
                    .padding(iced::Padding {
                        top: 0.0,
                        right: 24.0,
                        bottom: 120.0,
                        left: 24.0,
                    }),
            );
        }

        center = center.push(layers);
        center.width(Length::Fill).height(Length::Fill).into()
    }

    fn view_model_picker_card(&self) -> Element<'_, Message> {
        let installed = self.picker_installed_models();
        let mut list = Column::new().spacing(3);

        if installed.is_empty() {
            list = list.push(
                container(
                    text("Yüklü model yok.")
                        .size(12)
                        .color(theme::TEXT_MUTED),
                )
                .padding([8, 6]),
            );
        } else {
            for m in installed {
                let active = self.active_installed_id == m.id
                    || (!self.settings.remote_model.is_empty() && m.path == self.settings.remote_model);
                let size_txt = if m.size_bytes > 0 {
                    format!("{:.1} GB", m.size_bytes as f64 / (1024.0 * 1024.0 * 1024.0))
                } else if m.is_remote {
                    "Uzak".to_string()
                } else {
                    String::new()
                };
                list = list.push(
                    button(
                        row![
                            svg_icon(
                                "models",
                                if active { "#cbb8f4" } else { "#636b7e" },
                                13.0,
                            ),
                            text(m.label).size(12).color(theme::TEXT_PRIMARY),
                            space::horizontal(),
                            text(size_txt).size(10).color(theme::TEXT_DIM),
                        ]
                        .spacing(7)
                        .align_y(Alignment::Center),
                    )
                    .width(Length::Fill)
                    .padding([6, 9])
                    .style(theme::sidebar_item_style(active))
                    .on_press(Message::SelectInstalledModel(m.id)),
                );
            }
        }

        let card = container(
            column![
                text("Yüklü modeller").size(11).color(theme::TEXT_DIM),
                scrollable(list)
                    .style(theme::scrollbar_style)
                    .height(Length::Shrink),
                rule::horizontal(1),
                button(text("Tüm modeller →").size(11).color(theme::ACCENT))
                    .width(Length::Fill)
                    .padding([5, 8])
                    .style(theme::ghost_button_style(false))
                    .on_press(Message::OpenSettings(SettingsSection::Models)),
            ]
            .spacing(6),
        )
        .padding(10)
        .width(Length::Fixed(290.0))
        .style(theme::overview_card_style);

        container(row![card, space::horizontal()])
            .max_width(820)
            .width(Length::Fill)
            .into()
    }

    fn view_overview_card(&self) -> Element<'_, Message> {
        let active_diff = self.diff_summary.as_ref().filter(|d| d.total_added > 0 || d.total_removed > 0);
        let task_count = self.tasks_snapshot.len();

        let lang = &self.settings.language;
        let card = container(
            column![
                text(t(lang, "Genel bakış")).size(12).color(theme::TEXT_MUTED),
                button(
                    row![
                        svg_icon("diff", "#8f98ad", 14.0),
                        text(t(lang, "İnceleme")).size(13).color(theme::TEXT_PRIMARY),
                        space::horizontal(),
                        if let Some(d) = active_diff {
                            row![
                                text(format!("+{}", d.total_added))
                                    .size(11)
                                    .font(theme::FONT_MONO)
                                    .color(theme::DIFF_ADD),
                                text(format!("-{}", d.total_removed))
                                    .size(11)
                                    .font(theme::FONT_MONO)
                                    .color(theme::DIFF_DEL),
                            ]
                            .spacing(6)
                        } else {
                            row![]
                        },
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center),
                )
                .width(Length::Fill)
                .padding([6, 9])
                .style(theme::ghost_button_style(false))
                .on_press(Message::SelectSideTab(SideTab::Review)),
                button(
                    row![
                        svg_icon("folder", "#8f98ad", 14.0),
                        text(t(lang, "Dosyalar")).size(13).color(theme::TEXT_PRIMARY),
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center),
                )
                .width(Length::Fill)
                .padding([6, 9])
                .style(theme::ghost_button_style(false))
                .on_press(Message::SelectSideTab(SideTab::Files)),
                button(
                    row![
                        svg_icon("terminal", "#8f98ad", 14.0),
                        text("Terminal").size(13).color(theme::TEXT_PRIMARY),
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center),
                )
                .width(Length::Fill)
                .padding([6, 9])
                .style(theme::ghost_button_style(false))
                .on_press(Message::SelectSideTab(SideTab::Terminal)),
                button(
                    row![
                        svg_icon("tools", "#8f98ad", 14.0),
                        text(t(lang, "Bağlantılar / MCP")).size(13).color(theme::TEXT_PRIMARY),
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center),
                )
                .width(Length::Fill)
                .padding([6, 9])
                .style(theme::ghost_button_style(false))
                .on_press(Message::OpenSettings(SettingsSection::Connections)),
                rule::horizontal(1),
                button(
                    row![
                        svg_icon("clock", "#8f98ad", 14.0),
                        text(t(lang, "Arka plan görevleri")).size(12).color(theme::TEXT_SECONDARY),
                        space::horizontal(),
                        container(text(task_count.to_string()).size(11).color(theme::TEXT_PRIMARY))
                            .padding([2, 7])
                            .style(theme::badge_style),
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center),
                )
                .width(Length::Fill)
                .padding([6, 9])
                .style(theme::ghost_button_style(false))
                .on_press(Message::SelectSideTab(SideTab::Tasks)),
                rule::horizontal(1),
                button(
                    row![
                        svg_icon("file", "#8f98ad", 13.5),
                        text(t(lang, "Sohbeti dışa aktar (.md)"))
                            .size(12)
                            .color(theme::TEXT_SECONDARY),
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center),
                )
                .width(Length::Fill)
                .padding([5, 9])
                .style(theme::ghost_button_style(false))
                .on_press(Message::ExportChatMarkdown),
                button(
                    row![
                        svg_icon("globe", "#8f98ad", 13.5),
                        text(t(lang, "Sohbeti dışa aktar (.html)"))
                            .size(12)
                            .color(theme::TEXT_SECONDARY),
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center),
                )
                .width(Length::Fill)
                .padding([5, 9])
                .style(theme::ghost_button_style(false))
                .on_press(Message::ExportChatHtml),
            ]
            .spacing(3),
        )
        .padding(10)
        .width(Length::Fixed(260.0))
        .style(theme::overview_card_style);

        row![space::horizontal(), container(card).padding([8, 22])].into()
    }

    fn view_command_palette(&self) -> Element<'_, Message> {
        let q = self.command_palette_query.trim().to_lowercase();
        let mut results = Column::new().spacing(3).width(Length::Fill);

        let quick_actions: Vec<(&str, &str, Message)> = vec![
            ("Yeni sohbet", "Hızlı", Message::NewChat),
            (
                "Not defteri",
                "Panel",
                Message::SelectSideTab(SideTab::Notebook),
            ),
            ("Tekrarı başlat", "SRS", Message::StartDueSrsReview),
            ("Çalışma föyü (.md)", "Dışa aktar", Message::ExportStudySheet),
            ("Anki (.tsv) dışa aktar", "Dışa aktar", Message::ExportAnkiTsv),
            ("Anki (.tsv) içe aktar", "İçe aktar", Message::ImportAnkiTsv),
            ("İzole dal aç (Worktree)", "Git", Message::CreateSwarmWorktree),
            (
                "Ayarlar",
                "Menü",
                Message::OpenSettings(SettingsSection::General),
            ),
            (
                "Modeller",
                "Menü",
                Message::OpenSettings(SettingsSection::Models),
            ),
            (
                "Bağlantılar / MCP",
                "Menü",
                Message::OpenSettings(SettingsSection::Connections),
            ),
            (
                "Model karşılaştır (A/B)",
                "Mod",
                Message::SelectSlash("/compare".into()),
            ),
            (
                "Yama (.patch) dışa aktar",
                "Git",
                Message::ExportWorktreePatch,
            ),
            (
                "Sohbeti dışa aktar (.md)",
                "Dışa aktar",
                Message::ExportChatMarkdown,
            ),
            (
                "Sohbeti dışa aktar (.html)",
                "Dışa aktar",
                Message::ExportChatHtml,
            ),
        ];

        for (label, tag, msg) in quick_actions {
            if q.is_empty()
                || label.to_lowercase().contains(&q)
                || tag.to_lowercase().contains(&q)
            {
                results = results.push(
                    button(
                        row![
                            svg_icon("sparkles", "#b8a6f2", 13.0),
                            text(label).size(12.5).color(theme::TEXT_PRIMARY),
                            space::horizontal(),
                            text(tag).size(10.5).color(theme::TEXT_DIM),
                        ]
                        .spacing(8)
                        .align_y(Alignment::Center),
                    )
                    .width(Length::Fill)
                    .padding([6, 10])
                    .style(theme::ghost_button_style(false))
                    .on_press(Message::PaletteSelect(Box::new(msg))),
                );
            }
        }

        for tpl in &self.prompt_templates {
            if q.is_empty()
                || tpl.title.to_lowercase().contains(&q)
                || tpl.content.to_lowercase().contains(&q)
            {
                results = results.push(
                    button(
                        row![
                            svg_icon("book", "#b8a6f2", 13.0),
                            text(&tpl.title).size(12.5).color(theme::TEXT_PRIMARY),
                            space::horizontal(),
                            text("Şablon").size(10.5).color(theme::TEXT_DIM),
                        ]
                        .spacing(8)
                        .align_y(Alignment::Center),
                    )
                    .width(Length::Fill)
                    .padding([6, 10])
                    .style(theme::ghost_button_style(false))
                    .on_press(Message::PaletteSelect(Box::new(
                        Message::InsertPromptTemplate(tpl.id.clone()),
                    ))),
                );
            }
        }

        let slash_query = if q.starts_with('/') { q.as_str() } else { "" };
        for item in self.slash_registry.search(slash_query) {
            if q.is_empty()
                || item.trigger.to_lowercase().contains(&q)
                || item.label.to_lowercase().contains(&q)
            {
                results = results.push(
                    button(
                        row![
                            text(&item.trigger).size(12).color(theme::ACCENT),
                            text(&item.label).size(12).color(theme::TEXT_SECONDARY),
                            space::horizontal(),
                            text("Komut").size(10.5).color(theme::TEXT_DIM),
                        ]
                        .spacing(8)
                        .align_y(Alignment::Center),
                    )
                    .width(Length::Fill)
                    .padding([5, 10])
                    .style(theme::ghost_button_style(false))
                    .on_press(Message::PaletteSelect(Box::new(Message::SelectSlash(
                        item.trigger.clone(),
                    )))),
                );
            }
        }

        let mut file_hits = 0usize;
        for f in &self.workspace_files {
            if file_hits >= 6 {
                break;
            }
            if !q.is_empty() && f.to_lowercase().contains(&q) {
                file_hits += 1;
                results = results.push(
                    button(
                        row![
                            svg_icon("file", "#8f98ad", 13.0),
                            text(f).size(12).color(theme::TEXT_SECONDARY),
                            space::horizontal(),
                            text("Dosya").size(10.5).color(theme::TEXT_DIM),
                        ]
                        .spacing(8)
                        .align_y(Alignment::Center),
                    )
                    .width(Length::Fill)
                    .padding([5, 10])
                    .style(theme::ghost_button_style(false))
                    .on_press(Message::PaletteSelect(Box::new(
                        Message::OpenWorkspaceFile(f.clone()),
                    ))),
                );
            }
        }

        let modal = container(
            column![
                row![
                    svg_icon("search", "#b8a6f2", 14.0),
                    text_input(
                        "Komut, /mod, şablon veya dosya ara… (Esc)",
                        &self.command_palette_query,
                    )
                    .on_input(Message::CommandPaletteQueryChanged)
                    .size(13)
                    .padding([7, 8])
                    .style(theme::borderless_input_style),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
                rule::horizontal(1),
                scrollable(results)
                    .height(Length::Shrink)
                    .style(theme::scrollbar_style),
            ]
            .spacing(8),
        )
        .padding(12)
        .max_width(520)
        .max_height(420)
        .width(Length::Fill)
        .style(theme::overview_card_style);

        mouse_area(
            container(mouse_area(modal).on_press(Message::Noop))
                .width(Length::Fill)
                .height(Length::Fill)
                .align_x(Alignment::Center)
                .align_y(Alignment::Start)
                .padding(Padding {
                    top: 84.0,
                    right: 24.0,
                    bottom: 24.0,
                    left: 24.0,
                }),
        )
        .on_press(Message::DismissPopovers)
        .into()
    }

    fn view_mention_palette(&self, query: &str) -> Element<'_, Message> {
        let q = query.trim().to_lowercase();
        let mut list = Column::new().spacing(3);
        if q.is_empty() || "not".contains(&q) {
            list = list.push(
                button(
                    row![
                        svg_icon("book", "#b8a6f2", 13.0),
                        text("@not").size(12.5).color(theme::ACCENT),
                        text("Çalışma notlarını bağlama ekle")
                            .size(12)
                            .color(theme::TEXT_SECONDARY),
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center),
                )
                .width(Length::Fill)
                .padding([5, 10])
                .style(theme::ghost_button_style(false))
                .on_press(Message::SelectMention("not".to_string())),
            );
        }
        let mut hits = 0usize;
        for f in &self.workspace_files {
            if hits >= 8 {
                break;
            }
            if q.is_empty() || f.to_lowercase().contains(&q) {
                hits += 1;
                list = list.push(
                    button(
                        row![
                            svg_icon("file", "#8f98ad", 13.0),
                            text(format!("@{f}")).size(12).color(theme::TEXT_PRIMARY),
                        ]
                        .spacing(8)
                        .align_y(Alignment::Center),
                    )
                    .width(Length::Fill)
                    .padding([5, 10])
                    .style(theme::ghost_button_style(false))
                    .on_press(Message::SelectMention(f.clone())),
                );
            }
        }
        if hits == 0 && !(q.is_empty() || "not".contains(&q)) {
            list = list.push(
                text("Eşleşen dosya veya @not bulunamadı")
                    .size(12)
                    .color(theme::TEXT_MUTED),
            );
        }
        container(list)
            .padding(10)
            .max_width(820)
            .width(Length::Fill)
            .style(theme::overview_card_style)
            .into()
    }

    fn view_slash_palette(&self) -> Element<'_, Message> {
        let hits = self.slash_registry.search(&self.input);
        let mut list = Column::new().spacing(4);
        if hits.is_empty() {
            list = list.push(
                text("Eşleşen komut bulunamadı")
                    .size(12)
                    .color(theme::TEXT_MUTED),
            );
        } else {
            for item in hits {
                let cascade_hint = if item.cascade.is_empty() {
                    String::new()
                } else {
                    format!(
                        "[{}]",
                        item.cascade
                            .iter()
                            .map(|s| s.param.as_str())
                            .collect::<Vec<_>>()
                            .join(" → ")
                    )
                };
                list = list.push(
                    button(
                        row![
                            text(&item.trigger).size(13).color(theme::ACCENT),
                            text(&item.label).size(13).color(theme::TEXT_PRIMARY),
                            space::horizontal(),
                            text(cascade_hint).size(11).color(theme::TEXT_DIM),
                        ]
                        .spacing(8)
                        .align_y(Alignment::Center),
                    )
                    .width(Length::Fill)
                    .padding([6, 10])
                    .style(theme::ghost_button_style(false))
                    .on_press(Message::SelectSlash(item.trigger.clone())),
                );
            }
        }

        let card = container(list)
            .padding(10)
            .max_width(820)
            .width(Length::Fill)
            .style(theme::overview_card_style);
        row![space::horizontal(), card, space::horizontal()]
            .padding([0, 24])
            .into()
    }

    fn view_composer(&self) -> Element<'_, Message> {
        let lang = &self.settings.language;
        let active_proj = self
            .active_project_id
            .as_deref()
            .and_then(|id| self.projects.iter().find(|p| p.id == id))
            .map(|p| p.title.as_str())
            .unwrap_or_else(|| t(lang, "Projesiz sohbet"));

        let context_strip = container(
            row![
                button(
                    row![
                        svg_icon("folder", "#8f98ad", 14.0),
                        text(active_proj).size(12).color(theme::TEXT_SECONDARY),
                        svg_icon("chevron-down", "#636b7e", 11.0),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center),
                )
                .padding([3, 7])
                .style(theme::ghost_button_style(self.project_picker_open))
                .on_press(Message::ToggleProjectPicker),
                text(t(lang, "·  Bu bilgisayar")).size(11).color(theme::TEXT_DIM),
                space::horizontal(),
                button(
                    row![
                        svg_icon(
                            "book",
                            if self.active_notebook_id.is_some() {
                                "#b8a6f2"
                            } else {
                                "#a4aec4"
                            },
                            13.0,
                        ),
                        text(t(lang, "Not defteri")).size(12).color(
                            if self.active_notebook_id.is_some() {
                                theme::ACCENT
                            } else {
                                theme::TEXT_MUTED
                            }
                        ),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center),
                )
                .padding([3, 8])
                .style(theme::ghost_button_style(self.active_notebook_id.is_some()))
                .on_press(if let Some(first) = self.notebooks.first() {
                    Message::SelectNotebook(first.id.clone())
                } else {
                    Message::CreateNotebookConfirm
                }),
                button(
                    row![
                        svg_icon("folder", "#8f98ad", 13.0),
                        text(t(lang, "Proje dosyaları")).size(12).color(theme::TEXT_MUTED),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center),
                )
                .padding([3, 8])
                .style(theme::ghost_button_style(false))
                .on_press(Message::SelectSideTab(SideTab::Files)),
            ]
            .spacing(7)
            .align_y(Alignment::Center),
        )
        .max_width(820)
        .width(Length::Fill);

        let editor = text_editor(&self.editor_content)
            .placeholder(t(lang, "Bir şey sor..."))
            .on_action(Message::EditorAction)
            .key_binding(|key_press| match key_press.key.as_ref() {
                iced::keyboard::Key::Named(iced::keyboard::key::Named::Enter)
                    if !key_press.modifiers.shift() =>
                {
                    Some(text_editor::Binding::Custom(Message::SendPrompt))
                }
                _ => text_editor::Binding::from_key_press(key_press),
            })
            .min_height(38.0)
            .max_height(150.0)
            .padding(Padding {
                top: 4.0,
                right: 4.0,
                bottom: 4.0,
                left: 4.0,
            })
            .style(theme::borderless_editor_style);

        let composer_text = self.composer_text();
        let ready_to_send = !composer_text.trim().is_empty() && !self.streaming;
        let send_btn = if self.streaming {
            button(svg_icon("stop", "#0d0f13", 13.0))
                .width(Length::Fixed(32.0))
                .height(Length::Fixed(32.0))
                .padding(9)
                .style(theme::circle_send_button_style(true))
                .on_press(Message::StopStreaming)
        } else {
            button(svg_icon(
                "send",
                if ready_to_send { "#0d0f13" } else { "#636b7e" },
                15.0,
            ))
            .width(Length::Fixed(32.0))
            .height(Length::Fixed(32.0))
            .padding(8)
            .style(theme::circle_send_button_style(ready_to_send))
            .on_press(Message::SendPrompt)
        };

        let model_trigger_label = if let Some(srv) =
            self.active_remote_entry().filter(|_| self.settings.remote_enabled)
        {
            if srv.model.is_empty() {
                srv.label.clone()
            } else {
                srv.model
                    .rsplit('/')
                    .next()
                    .unwrap_or(&srv.model)
                    .to_string()
            }
        } else if !self.active_installed_id.is_empty() {
            self.picker_installed_models()
                .into_iter()
                .find(|m| m.id == self.active_installed_id)
                .map(|m| m.label)
                .unwrap_or_else(|| "Model seç".to_string())
        } else {
            t(lang, "Model seç").to_string()
        };

        let mut controls = row![
            button(svg_icon(
                "plus",
                if self.composer_menu_open { "#b8a6f2" } else { "#8f98ad" },
                14.0,
            ))
            .width(Length::Fixed(28.0))
            .height(Length::Fixed(28.0))
            .padding(6)
            .style(theme::ghost_button_style(self.composer_menu_open))
            .on_press(Message::ToggleComposerMenu),
            button(
                row![
                    text(model_trigger_label).size(12),
                    svg_icon("chevron-down", "#636b7e", 11.0),
                ]
                .spacing(5)
                .align_y(Alignment::Center),
            )
            .padding([4, 8])
            .style(theme::compact_model_trigger_style(self.model_picker_open))
            .on_press(Message::ToggleModelPicker),
        ]
        .spacing(4)
        .align_y(Alignment::Center);

        if self.settings.plan_mode {
            controls = controls.push(
                container(text("Plan").size(11).color(theme::ACCENT))
                    .padding([2, 7])
                    .style(theme::accent_badge_style),
            );
        }
        if self.settings.deep_thinking {
            controls = controls.push(
                container(text("Derin düşünme").size(11).color(theme::ACCENT))
                    .padding([2, 7])
                    .style(theme::accent_badge_style),
            );
        }
        if self.guided_learning {
            controls = controls.push(
                container(text("Öğrenme").size(11).color(theme::ACCENT))
                    .padding([2, 7])
                    .style(theme::accent_badge_style),
            );
        }
        if self.settings.web_search_enabled {
            controls = controls.push(
                container(text("Web").size(11).color(theme::ACCENT))
                    .padding([2, 7])
                    .style(theme::accent_badge_style),
            );
        }
        if let Some(mode) = &self.active_workflow_mode {
            controls = controls.push(
                button(
                    row![
                        text(format!("/{mode}")).size(11).color(theme::ACCENT),
                        svg_icon("close", "#cbb8f4", 10.0),
                    ]
                    .spacing(4)
                    .align_y(Alignment::Center),
                )
                .padding([2, 7])
                .style(theme::ghost_button_style(true))
                .on_press(Message::ClearWorkflowMode),
            );
        }
        controls = controls.push(space::horizontal());
        controls = controls.push(send_btn);

        let composer_box = container(column![editor, controls].spacing(6).padding([10, 12]))
            .max_width(820)
            .width(Length::Fill)
            .style(theme::composer_style);

        let mut wrap = Column::new()
            .spacing(6)
            .padding([6, 24])
            .width(Length::Fill)
            .align_x(Alignment::Center);

        if !self.pending_approval_tools.is_empty() {
            let names: Vec<String> = self
                .pending_approval_tools
                .iter()
                .map(|c| {
                    let arg_v: serde_json::Value =
                        serde_json::from_str(&c.arguments).unwrap_or_default();
                    let target = arg_v
                        .get("path")
                        .or_else(|| arg_v.get("command"))
                        .and_then(|v| v.as_str())
                        .unwrap_or("");
                    if target.is_empty() {
                        c.name.clone()
                    } else {
                        format!("{} ({target})", c.name)
                    }
                })
                .collect();
            let summary = names.join(", ");
            let bar = container(
                row![
                    svg_icon("shield", "#efb366", 14.0),
                    column![
                        text("Araç onayı bekleniyor")
                            .size(12)
                            .font(theme::FONT_UI_SEMIBOLD)
                            .color(theme::TEXT_PRIMARY),
                        text(summary)
                            .size(11)
                            .font(theme::FONT_MONO)
                            .color(theme::TEXT_MUTED),
                    ]
                    .spacing(2)
                    .width(Length::Fill),
                    button(text("Reddet").size(12).font(theme::FONT_UI_MEDIUM))
                        .padding([5, 11])
                        .style(theme::danger_button_style)
                        .on_press(Message::RejectToolRound),
                    button(text("Onayla").size(12).font(theme::FONT_UI_MEDIUM))
                        .padding([5, 12])
                        .style(theme::primary_button_style)
                        .on_press(Message::ApproveToolRound),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
            )
            .padding([9, 12])
            .max_width(820)
            .width(Length::Fill)
            .style(theme::card_style);
            wrap = wrap.push(bar);
        }

        if !self.chat_attachments.is_empty() {
            let mut chips = Row::new().spacing(6).align_y(Alignment::Center);
            for att in &self.chat_attachments {
                let chip_label = match att.kind {
                    AttachmentKind::Image => format!("🖼 {}", att.name),
                    AttachmentKind::Pdf => format!("📄 {}", att.name),
                    AttachmentKind::Text => format!("📎 {}", att.name),
                };
                let open_msg = if att.kind == AttachmentKind::Image {
                    Message::OpenImageViewer(att.path.clone())
                } else {
                    Message::Noop
                };
                chips = chips.push(
                    container(
                        row![
                            button(text(chip_label).size(11).color(theme::TEXT_PRIMARY))
                                .padding([2, 4])
                                .style(theme::ghost_button_style(false))
                                .on_press(open_msg),
                            button(svg_icon("close", "#828da6", 10.0))
                                .padding([2, 3])
                                .style(theme::ghost_button_style(false))
                                .on_press(Message::RemoveAttachment(att.id.clone())),
                        ]
                        .spacing(2)
                        .align_y(Alignment::Center),
                    )
                    .padding([2, 6])
                    .style(theme::accent_badge_style),
                );
            }
            wrap = wrap.push(
                container(chips)
                    .max_width(820)
                    .width(Length::Fill),
            );
        }

        if self.show_add_attachment {
            wrap = wrap.push(
                container(
                    row![
                        svg_icon("file", "#cbb8f4", 13.5),
                        text_input(
                            "PDF, Markdown, metin veya görsel dosya yolu…",
                            &self.attachment_path_draft,
                        )
                        .on_input(Message::AttachmentPathDraftChanged)
                        .on_submit(Message::AttachFileConfirm)
                        .size(12.5)
                        .padding([6, 10])
                        .width(Length::Fill)
                        .style(theme::input_style),
                        button(text(t(lang, "Ekle")).size(12).font(theme::FONT_UI_MEDIUM))
                            .padding([6, 12])
                            .style(theme::primary_button_style)
                            .on_press(Message::AttachFileConfirm),
                        button(svg_icon("close", "#828da6", 12.0))
                            .padding([5, 7])
                            .style(theme::ghost_button_style(false))
                            .on_press(Message::ToggleAddAttachment),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center),
                )
                .padding([8, 10])
                .max_width(820)
                .width(Length::Fill)
                .style(theme::card_style),
            );
        }

        if self.study_builder.open {
            wrap = wrap.push(view_study_builder_bar(&self.study_builder));
        }

        wrap = wrap.push(context_strip).push(composer_box);
        wrap.into()
    }

    fn view_composer_menu(&self) -> Element<'_, Message> {
        let lang = &self.settings.language;
        let mode_tile = |icon: &'static str, label: &'static str, active: bool, msg: Message| {
            button(
                row![
                    svg_icon(
                        icon,
                        if active { "#cbb8f4" } else { "#a4aec4" },
                        14.0,
                    ),
                    text(t(lang, label))
                        .size(12)
                        .font(theme::FONT_UI_MEDIUM)
                        .color(if active {
                            theme::TEXT_PRIMARY
                        } else {
                            theme::TEXT_SECONDARY
                        }),
                ]
                .spacing(7)
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .padding([8, 10])
            .style(theme::pill_button_style(active))
            .on_press(msg)
        };

        let study_tile = |icon: &'static str, label: &'static str, sub: &'static str, mode: StudyBuilderMode| {
            let active = self.study_builder.open && self.study_builder.mode == mode;
            button(
                row![
                    svg_icon(icon, "#cbb8f4", 15.0),
                    column![
                        text(t(lang, label))
                            .size(12)
                            .font(theme::FONT_UI_SEMIBOLD)
                            .color(theme::TEXT_PRIMARY),
                        text(sub).size(10.5).color(theme::TEXT_DIM),
                    ]
                    .spacing(1),
                ]
                .spacing(8)
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .padding([8, 10])
            .style(theme::secondary_button_style)
            .on_press(Message::ToggleStudyBuilder(Some(if active { mode } else { mode })))
        };

        let mut card_col = Column::new().spacing(10);
        card_col = card_col.push(
            column![
                text(t(lang, "Modlar"))
                    .size(11)
                    .font(theme::FONT_UI_SEMIBOLD)
                    .color(theme::TEXT_DIM),
                row![
                    mode_tile("plan", "Plan modu", self.settings.plan_mode, Message::TogglePlan),
                    mode_tile(
                        "thinking",
                        "Derin düşünme",
                        self.settings.deep_thinking,
                        Message::ToggleDeepThinking,
                    ),
                ]
                .spacing(6),
                row![
                    mode_tile("tools", "Araçlar", self.settings.tools_enabled, Message::ToggleTools),
                    mode_tile(
                        "book",
                        "Öğrenme",
                        self.guided_learning,
                        Message::ToggleGuidedLearning,
                    ),
                ]
                .spacing(6),
                mode_tile(
                    "globe",
                    "Web araması",
                    self.settings.web_search_enabled,
                    Message::ToggleWebSearch,
                ),
            ]
            .spacing(6),
        );

        card_col = card_col.push(rule::horizontal(1));
        card_col = card_col.push(
            column![
                text(t(lang, "Çalışma araçları"))
                    .size(11)
                    .font(theme::FONT_UI_SEMIBOLD)
                    .color(theme::TEXT_DIM),
                row![
                    study_tile("sparkles", "Test", "/quiz", StudyBuilderMode::Quiz),
                    study_tile("layers", "Bilgi kartları", "/flashcards", StudyBuilderMode::Flashcards),
                ]
                .spacing(6),
                row![
                    study_tile("plan", "Liste", "/checklist", StudyBuilderMode::Checklist),
                    study_tile("fork", "Harita", "/mindmap", StudyBuilderMode::Mindmap),
                ]
                .spacing(6),
            ]
            .spacing(6),
        );

        card_col = card_col.push(rule::horizontal(1));
        let mut quick_row = row![
            button(
                row![
                    svg_icon("file", "#cbb8f4", 13.5),
                    text(t(lang, "Ek dosya")).size(12).font(theme::FONT_UI_MEDIUM),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .padding([8, 10])
            .style(theme::secondary_button_style)
            .on_press(Message::ToggleAddAttachment),
            button(
                row![
                    svg_icon("folder", "#a4aec4", 13.5),
                    text(t(lang, "Dosyalar")).size(12).font(theme::FONT_UI_MEDIUM),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .padding([8, 10])
            .style(theme::secondary_button_style)
            .on_press(Message::SelectSideTab(SideTab::Files)),
            button(
                row![
                    svg_icon("plus", "#cbb8f4", 13.5),
                    text(t(lang, "Şablon")).size(12).font(theme::FONT_UI_MEDIUM),
                ]
                .spacing(6)
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .padding([8, 10])
            .style(theme::secondary_button_style)
            .on_press(Message::SaveComposerAsPromptTemplate),
        ]
        .spacing(6);
        if self.active_notebook_id.is_some() {
            quick_row = quick_row.push(
                button(
                    row![
                        svg_icon("book", "#cbb8f4", 13.5),
                        text(t(lang, "Kaynak")).size(12).font(theme::FONT_UI_MEDIUM),
                    ]
                    .spacing(5)
                    .align_y(Alignment::Center),
                )
                .padding([7, 10])
                .style(theme::primary_button_style)
                .on_press(Message::ToggleAddNotebookSource),
            );
        }
        card_col = card_col.push(quick_row);

        if !self.prompt_templates.is_empty() {
            let mut tpl_col = Column::new().spacing(2);
            for tpl in self.prompt_templates.iter().take(4) {
                tpl_col = tpl_col.push(
                    row![
                        button(
                            text(&tpl.title)
                                .size(11.5)
                                .font(theme::FONT_UI_MEDIUM)
                                .color(theme::TEXT_SECONDARY),
                        )
                        .width(Length::Fill)
                        .padding([4, 8])
                        .style(theme::ghost_button_style(false))
                        .on_press(Message::InsertPromptTemplate(tpl.id.clone())),
                        button(svg_icon("close", "#828da6", 10.5))
                            .padding([4, 6])
                            .style(theme::ghost_button_style(false))
                            .on_press(Message::DeletePromptTemplate(tpl.id.clone())),
                    ]
                    .spacing(2)
                    .align_y(Alignment::Center),
                );
            }
            card_col = card_col.push(tpl_col);
        }

        let card = container(card_col)
            .padding(12)
            .width(Length::Fixed(396.0))
            .style(theme::overview_card_style);

        container(row![card, space::horizontal()])
            .max_width(820)
            .width(Length::Fill)
            .into()
    }

    fn view_project_picker(&self) -> Element<'_, Message> {
        let mut col = Column::new().spacing(3);
        col = col.push(
            button(
                row![
                    svg_icon("chat", "#8f98ad", 13.0),
                    text("Projesiz sohbet").size(12).color(theme::TEXT_PRIMARY),
                ]
                .spacing(7)
                .align_y(Alignment::Center),
            )
            .width(Length::Fill)
            .padding([6, 9])
            .style(theme::sidebar_item_style(self.active_project_id.is_none()))
            .on_press(Message::SelectProject(None)),
        );
        for p in &self.projects {
            let active = self.active_project_id.as_deref() == Some(p.id.as_str());
            col = col.push(
                button(
                    row![
                        svg_icon("folder", if active { "#cbb8f4" } else { "#8f98ad" }, 13.0),
                        text(&p.title).size(12).color(theme::TEXT_PRIMARY),
                    ]
                    .spacing(7)
                    .align_y(Alignment::Center),
                )
                .width(Length::Fill)
                .padding([6, 9])
                .style(theme::sidebar_item_style(active))
                .on_press(Message::SelectProject(Some(p.id.clone()))),
            );
        }
        let card = container(col)
            .padding(8)
            .width(Length::Fixed(260.0))
            .style(theme::overview_card_style);
        container(row![card, space::horizontal()])
            .max_width(820)
            .width(Length::Fill)
            .into()
    }
}

fn starter_card<'a>(title: &'a str, prompt: &'a str, icon_name: &'a str) -> Element<'a, Message> {
    button(
        row![
            svg_icon(icon_name, "#cbb8f4", 18.0),
            column![
                text(title).size(13).color(theme::TEXT_PRIMARY),
                text(prompt).size(11).color(theme::TEXT_MUTED),
            ]
            .spacing(3),
        ]
        .spacing(12)
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .padding([14, 16])
    .style(theme::starter_card_style)
    .on_press(Message::UseStarterPrompt(prompt.to_string()))
    .into()
}

fn load_catalog_with_fallback(repo_root: Option<&Path>) -> Vec<CatalogModel> {
    if let Some(models) = repo_root.and_then(|r| load_catalog(r.join("models").join("catalog.json")).ok()) {
        if !models.is_empty() {
            return models;
        }
    }
    serde_json::from_str::<Vec<CatalogModel>>(EMBEDDED_MODELS_CATALOG).unwrap_or_default()
}

fn load_extension_catalog_with_fallback(repo_root: Option<&Path>) -> Vec<ExtensionEntry> {
    if let Some(entries) =
        repo_root.and_then(|r| load_extension_catalog(r.join("extensions").join("catalog.json")).ok())
    {
        if !entries.is_empty() {
            return entries;
        }
    }
    #[derive(serde::Deserialize)]
    struct EmbeddedExtFile {
        #[serde(default)]
        entries: Vec<ExtensionEntry>,
    }
    let mut parsed =
        serde_json::from_str::<EmbeddedExtFile>(EMBEDDED_EXTENSIONS_CATALOG).unwrap_or(EmbeddedExtFile {
            entries: Vec::new(),
        });
    for entry in &mut parsed.entries {
        entry.trust_origin = "curated".to_string();
        entry.official_verified = true;
    }
    parsed.entries
}

fn load_verified_skill_hashes_with_fallback(repo_root: Option<&Path>) -> HashMap<String, String> {
    if let Some(root) = repo_root {
        let loaded = load_verified_skill_hashes(root.join("extensions").join("skills").join("catalog.json"));
        if !loaded.is_empty() {
            return loaded;
        }
    }
    let mut map = HashMap::new();
    let Ok(val) = serde_json::from_str::<serde_json::Value>(EMBEDDED_SKILLS_CATALOG) else {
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

fn resolve_user_data_dir(
    env_localappdata: Option<&Path>,
    env_xdg: Option<&Path>,
    env_home: Option<&Path>,
    legacy_exists: bool,
) -> Option<PathBuf> {
    if let Some(local) = env_localappdata.filter(|p| !p.as_os_str().is_empty()) {
        return Some(local.join("Kayriva"));
    }
    if legacy_exists {
        if let Some(home) = env_home.filter(|p| !p.as_os_str().is_empty()) {
            return Some(home.join(".kayriva-rs"));
        }
    }
    if let Some(xdg) = env_xdg.filter(|p| !p.as_os_str().is_empty()) {
        return Some(xdg.join("kayriva"));
    }
    env_home
        .filter(|p| !p.as_os_str().is_empty())
        .map(|h| h.join(".kayriva-rs"))
}

fn user_data_dir() -> Option<PathBuf> {
    #[cfg(target_os = "windows")]
    let localappdata = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    #[cfg(not(target_os = "windows"))]
    let localappdata: Option<PathBuf> = None;

    let xdg = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from);
    let home = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from);
    let legacy_exists = home
        .as_ref()
        .map(|h| h.join(".kayriva-rs").exists())
        .unwrap_or(false);
    resolve_user_data_dir(
        localappdata.as_deref(),
        xdg.as_deref(),
        home.as_deref(),
        legacy_exists,
    )
}

fn is_dir_writable(dir: &Path) -> bool {
    if std::fs::create_dir_all(dir).is_err() {
        return false;
    }
    let probe = dir.join(format!(".kayriva_write_probe_{}", std::process::id()));
    match std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(&probe)
    {
        Ok(_) => {
            let _ = std::fs::remove_file(&probe);
            true
        }
        Err(_) => false,
    }
}

fn writable_runtime_dir(repo_root: Option<&Path>) -> Option<PathBuf> {
    if let Some(root) = repo_root {
        let rt = root.join("runtime");
        if is_dir_writable(&rt) {
            return Some(rt);
        }
    }
    user_data_dir()
}

fn resolve_writable_models_dir(
    repo_root: Option<&Path>,
    data_dir: Option<&Path>,
) -> Option<PathBuf> {
    if let Some(root) = repo_root {
        let models = root.join("models");
        if is_dir_writable(&models) {
            return Some(models);
        }
    }
    data_dir.map(|d| d.join("models"))
}

fn ensure_colab_notebook_file(
    repo_root: Option<&Path>,
    data_dir: Option<&Path>,
) -> Option<PathBuf> {
    if let Some(root) = repo_root {
        let existing = root.join("colab").join("Kayriva_Remote_GPU_Server.ipynb");
        if existing.is_file() {
            return Some(existing);
        }
    }
    let target = data_dir?.join("colab").join("Kayriva_Remote_GPU_Server.ipynb");
    if !target.is_file() {
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent).ok()?;
        }
        std::fs::write(&target, EMBEDDED_COLAB_NOTEBOOK).ok()?;
    }
    Some(target)
}

fn build_local_download_specs(model: &CatalogModel, models_dir: &Path) -> Vec<DownloadSpec> {
    let rev = if model.revision.is_empty() {
        "main"
    } else {
        model.revision.as_str()
    };
    let mut specs: Vec<DownloadSpec> = if !model.parts.is_empty() {
        model
            .parts
            .iter()
            .map(|part| {
                let remote_file = if !part.remote_filename.is_empty() {
                    part.remote_filename.as_str()
                } else {
                    part.filename.as_str()
                };
                DownloadSpec {
                    url: format!(
                        "https://huggingface.co/{}/resolve/{rev}/{remote_file}",
                        model.repo
                    ),
                    dest: models_dir.join(&part.filename),
                    expected_size: part.size_bytes,
                    expected_sha256: if part.sha256.is_empty() {
                        None
                    } else {
                        Some(part.sha256.clone())
                    },
                    streams: 4,
                    bearer_token: None,
                }
            })
            .collect()
    } else {
        let remote_file = if !model.remote_filename.is_empty() {
            model.remote_filename.as_str()
        } else {
            model.filename.as_str()
        };
        vec![DownloadSpec {
            url: format!(
                "https://huggingface.co/{}/resolve/{rev}/{remote_file}",
                model.repo
            ),
            dest: models_dir.join(&model.filename),
            expected_size: model.size_bytes,
            expected_sha256: if model.sha256.is_empty() {
                None
            } else {
                Some(model.sha256.clone())
            },
            streams: 4,
            bearer_token: None,
        }]
    };
    if let Some(mm) = &model.mmproj {
        if !mm.filename.is_empty() {
            let mm_repo = if mm.repo.is_empty() {
                model.repo.as_str()
            } else {
                mm.repo.as_str()
            };
            let mm_rev = if mm.revision.is_empty() {
                rev
            } else {
                mm.revision.as_str()
            };
            let mm_remote = if mm.remote_filename.is_empty() {
                mm.filename.as_str()
            } else {
                mm.remote_filename.as_str()
            };
            specs.push(DownloadSpec {
                url: format!("https://huggingface.co/{mm_repo}/resolve/{mm_rev}/{mm_remote}"),
                dest: models_dir.join(&mm.filename),
                expected_size: mm.size_bytes,
                expected_sha256: if mm.sha256.is_empty() {
                    None
                } else {
                    Some(mm.sha256.clone())
                },
                streams: 4,
                bearer_token: None,
            });
        }
    }
    specs
}

fn scan_local_installed_models(repo_root: Option<&Path>) -> Vec<InstalledModel> {
    let mut found = Vec::new();
    let mut seen = std::collections::HashSet::new();
    let mut dirs = Vec::new();
    if let Some(root) = repo_root {
        dirs.push(root.join("models"));
    }
    let data_dir = user_data_dir();
    if let Some(extra) = resolve_writable_models_dir(repo_root, data_dir.as_deref()) {
        if !dirs.contains(&extra) {
            dirs.push(extra);
        }
    }
    if let Some(d) = data_dir.map(|p| p.join("models")) {
        if !dirs.contains(&d) {
            dirs.push(d);
        }
    }
    for models_dir in dirs {
        let Ok(rd) = std::fs::read_dir(&models_dir) else {
            continue;
        };
        for entry in rd.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let canon = path.canonicalize().unwrap_or_else(|_| path.clone());
            if !seen.insert(canon) {
                continue;
            }
            let name = entry.file_name().to_string_lossy().to_string();
            let lower = name.to_ascii_lowercase();
            if !lower.ends_with(".gguf") || lower.contains("mmproj") {
                continue;
            }
            let size_bytes = entry.metadata().map(|m| m.len()).unwrap_or(0);
            found.push(InstalledModel {
                id: format!("local:{}", path.display()),
                label: name.trim_end_matches(".gguf").to_string(),
                path: path.to_string_lossy().to_string(),
                size_bytes,
                is_remote: false,
            });
        }
    }
    found.sort_by(|a, b| a.label.cmp(&b.label));
    found
}

fn collect_files(root: &Path, dir: &Path, depth: usize, out: &mut Vec<String>) {
    if depth == 0 {
        return;
    }
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in rd.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.starts_with('.') || name == "target" || name == "node_modules" || name == "__pycache__" {
            continue;
        }
        let path = entry.path();
        if path.is_dir() {
            collect_files(root, &path, depth - 1, out);
        } else if let Ok(rel) = path.strip_prefix(root) {
            out.push(rel.to_string_lossy().to_string());
        }
    }
}

fn discover_repo_root() -> Option<PathBuf> {
    if let Ok(env_root) = std::env::var("AI_STUDIO_ROOT") {
        let p = PathBuf::from(env_root);
        if p.join("models").join("catalog.json").exists() {
            return Some(p);
        }
    }
    if let Ok(mut cur) = std::env::current_dir() {
        for _ in 0..5 {
            if cur.join("models").join("catalog.json").exists() {
                return Some(cur);
            }
            if !cur.pop() {
                break;
            }
        }
    }
    if let Ok(mut exe_dir) = std::env::current_exe() {
        exe_dir.pop();
        let bundled_share = exe_dir.join("..").join("share").join("kayriva");
        if bundled_share.join("models").join("catalog.json").exists() {
            return Some(bundled_share);
        }
        for _ in 0..5 {
            if exe_dir.join("models").join("catalog.json").exists() {
                return Some(exe_dir);
            }
            if !exe_dir.pop() {
                break;
            }
        }
    }
    None
}

fn default_skill_roots(repo_root: Option<&Path>) -> Vec<PathBuf> {
    let mut roots = Vec::new();
    if let Some(root) = repo_root {
        roots.push(root.join("extensions").join("skills"));
    }
    if let Some(home) = std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
    {
        roots.push(home.join(".gemini/config/skills"));
        roots.push(home.join(".claude/skills"));
        roots.push(home.join(".codex/skills"));
    }
    roots
}

fn preferred_backend_for_hardware(hw: &HardwareProfile) -> String {
    if let Some(name) = &hw.gpu_name {
        let low = name.to_ascii_lowercase();
        if low.contains("nvidia")
            || low.contains("rtx")
            || low.contains("gtx")
            || low.contains("quadro")
            || low.contains("tesla")
        {
            return "cuda".to_string();
        }
        if hw.vram_total_gb >= 0.5 {
            return "vulkan".to_string();
        }
    }
    "cpu".to_string()
}

fn same_model_path(running: &str, selected: &Path) -> bool {
    let norm = |s: &str| {
        let p = Path::new(s)
            .canonicalize()
            .map(|c| c.to_string_lossy().to_string())
            .unwrap_or_else(|_| s.to_string());
        p.replace('\\', "/").to_ascii_lowercase()
    };
    norm(running) == norm(&selected.to_string_lossy())
}

fn short_model_basename(raw: &str) -> &str {
    raw.rsplit(['/', '\\']).next().unwrap_or(raw)
}

fn effective_max_tokens(raw: u32) -> Option<u32> {
    if raw == 0 {
        None
    } else {
        Some(raw)
    }
}

fn activity_kind_to_str(k: ActivityKind) -> &'static str {
    match k {
        ActivityKind::FileRead => "file_read",
        ActivityKind::FileEdit => "file_edit",
        ActivityKind::FileCreate => "file_create",
        ActivityKind::Command => "command",
        ActivityKind::Thinking => "thinking",
        ActivityKind::Tool => "tool",
        ActivityKind::Web => "web",
        ActivityKind::Info => "info",
    }
}

fn activity_kind_from_str(s: &str) -> ActivityKind {
    match s {
        "file_read" => ActivityKind::FileRead,
        "file_edit" => ActivityKind::FileEdit,
        "file_create" => ActivityKind::FileCreate,
        "command" => ActivityKind::Command,
        "thinking" => ActivityKind::Thinking,
        "web" => ActivityKind::Web,
        "info" => ActivityKind::Info,
        _ => ActivityKind::Tool,
    }
}

fn serialize_activity_groups(groups: &[ActivityGroup]) -> serde_json::Value {
    let arr: Vec<serde_json::Value> = groups
        .iter()
        .map(|g| {
            let items: Vec<serde_json::Value> = g
                .items
                .iter()
                .map(|it| {
                    serde_json::json!({
                        "kind": activity_kind_to_str(it.kind),
                        "label": it.label,
                        "target": it.target,
                        "line_range": it.line_range,
                        "added": it.added,
                        "removed": it.removed,
                        "detail": it.detail,
                        "done": true,
                    })
                })
                .collect();
            serde_json::json!({
                "title": g.title,
                "items": items,
            })
        })
        .collect();
    serde_json::Value::Array(arr)
}

fn deserialize_activity_groups(val: &serde_json::Value) -> Vec<ActivityGroup> {
    let Some(arr) = val.as_array() else {
        return Vec::new();
    };
    arr.iter()
        .filter_map(|g| {
            let title = g.get("title")?.as_str()?.to_string();
            let items = g
                .get("items")
                .and_then(|x| x.as_array())
                .map(|list| {
                    list.iter()
                        .map(|it| ActivityEntry {
                            kind: it
                                .get("kind")
                                .and_then(|x| x.as_str())
                                .map(activity_kind_from_str)
                                .unwrap_or(ActivityKind::Tool),
                            label: it
                                .get("label")
                                .and_then(|x| x.as_str())
                                .unwrap_or("Adım")
                                .to_string(),
                            target: it
                                .get("target")
                                .and_then(|x| x.as_str())
                                .unwrap_or("")
                                .to_string(),
                            line_range: it
                                .get("line_range")
                                .and_then(|x| x.as_str())
                                .map(|s| s.to_string()),
                            added: it.get("added").and_then(|x| x.as_u64()).map(|n| n as usize),
                            removed: it
                                .get("removed")
                                .and_then(|x| x.as_u64())
                                .map(|n| n as usize),
                            detail: it
                                .get("detail")
                                .and_then(|x| x.as_str())
                                .unwrap_or("")
                                .to_string(),
                            expanded: false,
                            done: true,
                        })
                        .collect()
                })
                .unwrap_or_default();
            Some(ActivityGroup {
                title,
                expanded: false,
                items,
            })
        })
        .collect()
}

fn load_ui_messages(store: &HistoryStore, chat_id: &str) -> Vec<UiMessage> {
    store
        .messages(chat_id)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|v| {
            let role = v.get("role")?.as_str()?;
            let content = v
                .get("content")
                .and_then(|c| c.as_str())
                .unwrap_or_default();
            let reasoning = v
                .get("reasoning")
                .and_then(|r| r.as_str())
                .unwrap_or_default();
            if role == "user" {
                Some(UiMessage::user(content))
            } else if role == "assistant" {
                let mut msg = UiMessage::assistant(content, reasoning);
                if let Some(el) = v.get("activity_elapsed_s").and_then(|x| x.as_f64()) {
                    msg.activity_elapsed_s = el as f32;
                }
                if let Some(groups_val) = v.get("activity_groups") {
                    let restored = deserialize_activity_groups(groups_val);
                    if !restored.is_empty() {
                        msg.activity_groups = restored;
                    }
                }
                if msg.activity_groups.is_empty() {
                    if let Some(arr) = v.get("activities").and_then(|a| a.as_array()) {
                    let mut items = Vec::new();
                    for ev in arr {
                        let label = ev
                            .get("label")
                            .and_then(|x| x.as_str())
                            .unwrap_or("Adım")
                            .to_string();
                        let target = ev
                            .get("target")
                            .or_else(|| ev.get("path"))
                            .and_then(|x| x.as_str())
                            .unwrap_or("")
                            .to_string();
                        let detail = ev
                            .get("detail")
                            .and_then(|x| x.as_str())
                            .unwrap_or("")
                            .to_string();
                        let kind = if target.contains('.') {
                            ActivityKind::FileRead
                        } else {
                            ActivityKind::Tool
                        };
                        items.push(ActivityEntry {
                            kind,
                            label,
                            target,
                            line_range: None,
                            added: None,
                            removed: None,
                            detail,
                            expanded: false,
                            done: true,
                        });
                    }
                    if !items.is_empty() {
                        msg.activity_groups.push(ActivityGroup {
                            title: "Önceki adımlar".to_string(),
                            expanded: false,
                            items,
                        });
                    }
                }
                }
                Some(msg)
            } else {
                None
            }
        })
        .collect()
}

pub fn resolve_db_path(repo_root: Option<&Path>) -> Option<PathBuf> {
    if let Some(root) = repo_root {
        let rt = root.join("runtime");
        if is_dir_writable(&rt) {
            let python_db = rt.join("chats.sqlite");
            if python_db.exists() {
                return Some(python_db);
            }
            let legacy_db = rt.join("history.db");
            if legacy_db.exists() {
                return Some(legacy_db);
            }
            return Some(python_db);
        }
    }
    user_data_dir().map(|d| d.join("chats.sqlite"))
}

pub fn default_window_size() -> Size {
    Size::new(1320.0, 860.0)
}

fn tool_needs_approval(mode: &str, calls: &[PendingToolCall]) -> bool {
    match mode {
        "automatic" => false,
        "ask" => !calls.is_empty(),
        _ => calls
            .iter()
            .any(|c| matches!(c.name.as_str(), "write_file" | "edit_file" | "run_command")),
    }
}

async fn execute_coding_tools_async(
    root: PathBuf,
    workspace_files: Vec<String>,
    calls: Vec<PendingToolCall>,
    round: u32,
) -> ToolRoundOutcome {
    let mut_paths: Vec<String> = calls
        .iter()
        .filter(|c| matches!(c.name.as_str(), "write_file" | "edit_file"))
        .filter_map(|c| {
            serde_json::from_str::<serde_json::Value>(&c.arguments)
                .ok()
                .and_then(|v| v.get("path").and_then(|p| p.as_str()).map(String::from))
        })
        .collect();
    let checkpoint = if !mut_paths.is_empty() {
        let refs: Vec<&str> = mut_paths.iter().map(String::as_str).collect();
        Some(capture_workspace_checkpoint(
            &root,
            format!("Tur {round} ({} dosya)", refs.len()),
            &refs,
        ))
    } else {
        None
    };

    let mut assistant_calls = Vec::new();
    let mut tool_msgs = Vec::new();
    let mut items = Vec::new();
    let mut opened_file = None;
    let mut plan_steps = None;

    for (idx, tc) in calls.into_iter().enumerate() {
        let call_id = if tc.id.is_empty() {
            format!("call_{round}_{idx}")
        } else {
            tc.id.clone()
        };
        assistant_calls.push(serde_json::json!({
            "id": call_id,
            "type": "function",
            "function": { "name": tc.name, "arguments": tc.arguments }
        }));
        let args: serde_json::Value = serde_json::from_str(&tc.arguments).unwrap_or_default();
        let (result_txt, act_item) = match tc.name.as_str() {
            "write_file" => {
                let rel = args.get("path").and_then(|v| v.as_str()).unwrap_or("").trim();
                let content = args.get("content").and_then(|v| v.as_str()).unwrap_or("");
                let existed = root.join(rel).exists();
                match write_text_file(&root, rel, content).await {
                    Ok(_) => {
                        let lines = content.lines().count().max(usize::from(!content.is_empty()));
                        opened_file = Some((rel.to_string(), content.to_string()));
                        (
                            format!("OK: wrote {rel} ({} bytes)", content.len()),
                            ActivityEntry {
                                kind: if existed {
                                    ActivityKind::FileEdit
                                } else {
                                    ActivityKind::FileCreate
                                },
                                label: if existed { "Düzenlendi" } else { "Oluşturuldu" }
                                    .to_string(),
                                target: rel.to_string(),
                                line_range: Some(format!("#L1-{lines}")),
                                added: Some(lines),
                                removed: Some(0),
                                detail: format!("Kaydedildi: {rel} ({} bayt)", content.len()),
                                expanded: false,
                                done: true,
                            },
                        )
                    }
                    Err(e) => (
                        format!("ERR: {e}"),
                        ActivityEntry {
                            kind: ActivityKind::FileCreate,
                            label: "Engellendi".to_string(),
                            target: rel.to_string(),
                            line_range: None,
                            added: None,
                            removed: None,
                            detail: e.to_string(),
                            expanded: false,
                            done: true,
                        },
                    ),
                }
            }
            "edit_file" => {
                let rel = args.get("path").and_then(|v| v.as_str()).unwrap_or("").trim();
                let target = args.get("target").and_then(|v| v.as_str()).unwrap_or("");
                let replacement = args.get("replacement").and_then(|v| v.as_str()).unwrap_or("");
                match edit_text_file(&root, rel, target, replacement).await {
                    Ok((_, add, rem)) => {
                        if let Ok(updated) = read_text_file(&root, rel, 256 * 1024).await {
                            opened_file = Some((rel.to_string(), updated));
                        }
                        (
                            format!("OK: edited {rel} (+{add} -{rem})"),
                            ActivityEntry {
                                kind: ActivityKind::FileEdit,
                                label: "Düzenlendi".to_string(),
                                target: rel.to_string(),
                                line_range: None,
                                added: Some(add),
                                removed: Some(rem),
                                detail: format!("+{add} -{rem} satır güncellendi."),
                                expanded: false,
                                done: true,
                            },
                        )
                    }
                    Err(e) => (
                        format!("ERR: {e}"),
                        ActivityEntry {
                            kind: ActivityKind::FileEdit,
                            label: "Hata".to_string(),
                            target: rel.to_string(),
                            line_range: None,
                            added: None,
                            removed: None,
                            detail: e.to_string(),
                            expanded: false,
                            done: true,
                        },
                    ),
                }
            }
            "read_file" => {
                let rel = args.get("path").and_then(|v| v.as_str()).unwrap_or("").trim();
                match read_text_file(&root, rel, 256 * 1024).await {
                    Ok(content) => {
                        let lines = content.lines().count();
                        let clipped: String = content.chars().take(12_000).collect();
                        (
                            clipped,
                            ActivityEntry {
                                kind: ActivityKind::FileRead,
                                label: "İncelendi".to_string(),
                                target: rel.to_string(),
                                line_range: Some(format!("#L1-{lines}")),
                                added: None,
                                removed: None,
                                detail: format!("{lines} satır okundu."),
                                expanded: false,
                                done: true,
                            },
                        )
                    }
                    Err(e) => (
                        format!("ERR: {e}"),
                        ActivityEntry {
                            kind: ActivityKind::FileRead,
                            label: "Hata".to_string(),
                            target: rel.to_string(),
                            line_range: None,
                            added: None,
                            removed: None,
                            detail: e.to_string(),
                            expanded: false,
                            done: true,
                        },
                    ),
                }
            }
            "list_files" => {
                let q = args
                    .get("query")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .to_lowercase();
                let list: Vec<String> = workspace_files
                    .iter()
                    .filter(|p| q.is_empty() || p.to_lowercase().contains(&q))
                    .take(120)
                    .cloned()
                    .collect();
                let count = list.len();
                (
                    list.join("\n"),
                    ActivityEntry {
                        kind: ActivityKind::Tool,
                        label: "Listelendi".to_string(),
                        target: format!("{count} dosya"),
                        line_range: None,
                        added: None,
                        removed: None,
                        detail: list.iter().take(20).cloned().collect::<Vec<_>>().join("\n"),
                        expanded: false,
                        done: true,
                    },
                )
            }
            "run_command" => {
                let cmd = args
                    .get("command")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    .trim();
                let out = tokio::time::timeout(
                    std::time::Duration::from_secs(30),
                    tokio::process::Command::new("sh")
                        .arg("-c")
                        .arg(cmd)
                        .current_dir(&root)
                        .output(),
                )
                .await;
                let (txt, detail) = match out {
                    Ok(Ok(o)) => {
                        let stdout = String::from_utf8_lossy(&o.stdout);
                        let stderr = String::from_utf8_lossy(&o.stderr);
                        let merged = format!("{stdout}{stderr}");
                        let clipped: String = merged.chars().take(8_000).collect();
                        (clipped.clone(), clipped)
                    }
                    Ok(Err(e)) => (format!("ERR: {e}"), e.to_string()),
                    Err(_) => (
                        "ERR: command timed out after 30s".to_string(),
                        "Komut 30 sn zaman aşımına uğradı.".to_string(),
                    ),
                };
                (
                    txt,
                    ActivityEntry {
                        kind: ActivityKind::Command,
                        label: "Çalıştırıldı".to_string(),
                        target: cmd.chars().take(48).collect(),
                        line_range: None,
                        added: None,
                        removed: None,
                        detail,
                        expanded: false,
                        done: true,
                    },
                )
            }
            "task_plan" => {
                let mut parsed = Vec::new();
                if let Some(arr) = args.get("steps").and_then(|v| v.as_array()) {
                    for s in arr.iter().take(16) {
                        let title = s
                            .get("title")
                            .and_then(|v| v.as_str())
                            .unwrap_or("")
                            .trim();
                        if title.is_empty() {
                            continue;
                        }
                        let state = s
                            .get("state")
                            .and_then(|v| v.as_str())
                            .unwrap_or("pending")
                            .to_string();
                        parsed.push(PlanStep {
                            title: title.to_string(),
                            state,
                        });
                    }
                }
                let count = parsed.len();
                let done = parsed.iter().filter(|s| s.state == "complete").count();
                plan_steps = Some(parsed);
                (
                    format!("OK: plan updated ({done}/{count} complete)"),
                    ActivityEntry {
                        kind: ActivityKind::Info,
                        label: "Plan güncellendi".to_string(),
                        target: format!("{done}/{count} adım"),
                        line_range: None,
                        added: None,
                        removed: None,
                        detail: String::new(),
                        expanded: false,
                        done: true,
                    },
                )
            }
            _ => (
                format!("ERR: unknown tool {}", tc.name),
                ActivityEntry {
                    kind: ActivityKind::Tool,
                    label: "Bilinmeyen araç".to_string(),
                    target: tc.name.clone(),
                    line_range: None,
                    added: None,
                    removed: None,
                    detail: tc.arguments,
                    expanded: false,
                    done: true,
                },
            ),
        };
        items.push(act_item);
        tool_msgs.push(serde_json::json!({
            "role": "tool",
            "tool_call_id": call_id,
            "content": result_txt,
        }));
    }

    ToolRoundOutcome {
        assistant_calls,
        tool_msgs,
        items,
        opened_file,
        plan_steps,
        checkpoint,
    }
}

fn extract_active_mention(input: &str) -> Option<&str> {
    if input.ends_with(char::is_whitespace) {
        return None;
    }
    let last = input.split_whitespace().last()?;
    last.strip_prefix('@')
}

fn resolve_prompt_mentions(prompt: &str, root: &Path, notebook: &str) -> String {
    let mut seen = Vec::new();
    let mut sections = Vec::new();
    for raw in prompt.split_whitespace() {
        let Some(token) = raw.strip_prefix('@') else {
            continue;
        };
        let clean = token.trim_end_matches(|c: char| matches!(c, '.' | ',' | ';' | ':' | ')' | ']'));
        if clean.is_empty() || seen.contains(&clean.to_string()) {
            continue;
        }
        if seen.len() >= 3 {
            break;
        }
        if clean.eq_ignore_ascii_case("not") {
            let excerpt: String = notebook.trim().chars().take(4_000).collect();
            if !excerpt.is_empty() {
                sections.push(format!("### Bağlam: `@not`\n\n{excerpt}"));
                seen.push(clean.to_string());
            }
            continue;
        }
        if let Ok(full) = resolve_workspace_path(root, clean) {
            if let Ok(txt) = std::fs::read_to_string(&full) {
                let excerpt: String = txt.trim().chars().take(4_000).collect();
                if !excerpt.is_empty() {
                    sections.push(format!("### Bağlam: `@{clean}`\n\n{excerpt}"));
                    seen.push(clean.to_string());
                }
            }
        }
    }
    sections.join("\n\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::group_and_sort_catalog;

    #[test]
    fn new_chat_search_project_and_delete_work() {
        let mut app = KayrivaApp::new_in_memory();
        let _ = app.update(Message::ProjectPathDraftChanged("/tmp/demo-proj".to_string()));
        let _ = app.update(Message::AddProjectConfirm);
        assert_eq!(app.projects.len(), 1);
        let _ = app.update(Message::NewChat);
        assert_eq!(app.chats.len(), 1);
        let id = app.active_chat_id.clone().expect("active chat id");
        let _ = app.update(Message::ChatSearchChanged("yeni".to_string()));
        assert_eq!(app.chat_search, "yeni");
        let _ = app.update(Message::DeleteChat(id));
        assert!(app.chats.is_empty());
        assert!(app.active_chat_id.is_none());
    }

    #[test]
    fn settings_overlay_navigation_and_colab_snippet_ram_only() {
        let mut app = KayrivaApp::new_in_memory();
        let _ = app.update(Message::OpenSettings(SettingsSection::General));
        assert!(app.settings_open);
        let _ = app.update(Message::SelectGeneralSubTab(GeneralSubTab::RemoteGpu));
        assert_eq!(app.general_sub_tab, GeneralSubTab::RemoteGpu);
        let _ = app.update(Message::ToggleAddRemoteServer);
        let _ = app.update(Message::DraftSnippetChanged(
            r#"{"kayriva_colab":1,"agent":true,"base_url":"https://gpu.example.com/v1","model":"qwen","api_key":"sk-ram","label":"A100"}"#.to_string(),
        ));
        let _ = app.update(Message::ApplyColabSnippet);
        assert_eq!(app.remote_draft.label, "A100");
        assert_eq!(app.remote_draft.session_key, "sk-ram");
        let _ = app.update(Message::SaveRemoteServerDraft);
        assert_eq!(app.settings.remote_servers.len(), 1);
        let sid = app.settings.remote_servers[0].id.clone();
        assert_eq!(app.remote_session_keys.get(&sid).map(String::as_str), Some("sk-ram"));
        let json = serde_json::to_string(&app.settings).unwrap();
        assert!(!json.contains("sk-ram"));
        let _ = app.update(Message::CloseSettings);
        assert!(!app.settings_open);
    }

    #[test]
    fn catalog_grouping_filtering_and_sorting_work() {
        let models = vec![
            CatalogModel {
                id: "qwen-q8".to_string(),
                name: "Qwen3 80B Uncensored (Q8_0)".to_string(),
                repo: "org/qwen3-80b".to_string(),
                quant: "Q8_0".to_string(),
                approx_gb: 84.0,
                params_b: Some(80.0),
                category: "uncensored".to_string(),
                brand: "Qwen".to_string(),
                ..Default::default()
            },
            CatalogModel {
                id: "qwen-q4".to_string(),
                name: "Qwen3 80B Uncensored (Q4_K_M)".to_string(),
                repo: "org/qwen3-80b".to_string(),
                quant: "Q4_K_M".to_string(),
                approx_gb: 48.0,
                params_b: Some(80.0),
                category: "uncensored".to_string(),
                brand: "Qwen".to_string(),
                ..Default::default()
            },
            CatalogModel {
                id: "small-coder".to_string(),
                name: "Small Coder 7B (Q4_K_M)".to_string(),
                repo: "org/small-coder".to_string(),
                quant: "Q4_K_M".to_string(),
                approx_gb: 4.5,
                params_b: Some(7.0),
                category: "coding".to_string(),
                brand: "Small".to_string(),
                ..Default::default()
            },
        ];

        let groups = group_and_sort_catalog(&models, "", ModelsFilter::Uncensored, ModelsSort::MostCapable);
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].variants.len(), 2);
        assert_eq!(groups[0].variants[0].id, "qwen-q4");

        let by_small = group_and_sort_catalog(&models, "", ModelsFilter::All, ModelsSort::Smallest);
        assert_eq!(by_small[0].family_key, "org/small-coder");
    }

    #[test]
    fn overlays_slash_palette_and_streaming_work() {
        let mut app = KayrivaApp::new_in_memory();
        let _ = app.update(Message::ToggleModelPicker);
        assert!(app.model_picker_open);
        let _ = app.update(Message::ToggleOverview);
        assert!(app.overview_open);
        assert!(!app.model_picker_open);
        let _ = app.update(Message::SelectSideTab(SideTab::Files));
        assert!(app.side_pane_open);
        assert_eq!(app.side_tab, SideTab::Files);
        let _ = app.update(Message::InputChanged("/project".to_string()));
        let hits = app.slash_registry.search(&app.input);
        assert!(hits.iter().any(|h| h.trigger == "/project"));

        let _ = app.update(Message::NewChat);
        let _ = app.update(Message::StreamChunk(Ok(SseEvent::Reasoning("plan".to_string()))));
        let _ = app.update(Message::StreamChunk(Ok(SseEvent::Content("**ok**".to_string()))));
        let _ = app.update(Message::StreamChunk(Ok(SseEvent::Done)));
        assert_eq!(app.messages.len(), 1);
        assert_eq!(app.messages[0].reasoning, "plan");
        assert!(!app.messages[0].markdown_items.is_empty());
    }

    #[test]
    fn discovers_python_chats_sqlite_before_fallback() {
        let dir = std::env::temp_dir().join(format!(
            "kayriva_db_discover_{}",
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let runtime = dir.join("runtime");
        std::fs::create_dir_all(&runtime).unwrap();
        let chats_db = runtime.join("chats.sqlite");
        let store = HistoryStore::open(&chats_db).expect("create chats.sqlite");
        store.create_chat("Gerçek sohbet", None).unwrap();
        drop(store);

        let discovered = resolve_db_path(Some(&dir)).expect("should discover chats.sqlite");
        assert_eq!(discovered, chats_db);
        let reopened = HistoryStore::open(&discovered).unwrap();
        assert_eq!(reopened.list_chats().unwrap().len(), 1);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn svg_icons_cover_all_kayriva_ui_symbols() {
        for name in [
            "kayriva",
            "plus",
            "search",
            "folder",
            "chat",
            "settings",
            "models",
            "overview",
            "panel-right",
            "plan",
            "thinking",
            "tools",
            "send",
            "code",
            "globe",
            "book",
            "diff",
            "terminal",
            "clock",
            "file",
        ] {
            let markup = crate::icons::icon_svg_markup(name, "#c4b6ee");
            assert!(markup.starts_with("<svg ") && markup.ends_with("</svg>"));
            assert!(
                markup.contains("<path")
                    || markup.contains("<rect")
                    || markup.contains("<circle")
                    || markup.contains("<polyline"),
                "icon {name} missing svg primitive"
            );
        }
    }

    #[test]
    fn welcome_copy_matches_python_kayriva() {
        assert_eq!(WELCOME_TITLE, "Merhaba,\nsana nasıl yardımcı olabilirim?");
        assert_eq!(WELCOME_SUGGESTIONS.len(), 2);
    }

    #[test]
    fn side_pane_defaults_to_home_and_no_hardcoded_diff_without_project() {
        let app = KayrivaApp::new_in_memory();
        assert_eq!(app.side_tab, SideTab::Home);
        assert!(app.active_project_path().is_none());
        assert!(app.diff_summary.is_none());
    }

    #[test]
    fn fork_chat_from_message_creates_branched_history() {
        let mut app = KayrivaApp::new_in_memory();
        let _ = app.update(Message::NewChat);
        let original_id = app.active_chat_id.clone().expect("original chat");
        app.messages.push(UiMessage::user("soru 1"));
        app.messages.push(UiMessage::assistant("cevap 1", ""));
        app.messages.push(UiMessage::user("soru 2"));

        let _ = app.update(Message::ForkFromMessage(1));
        let forked_id = app.active_chat_id.clone().expect("forked chat");
        assert_ne!(original_id, forked_id);
        assert_eq!(app.messages.len(), 2);
        assert_eq!(app.store.messages(&forked_id).unwrap().len(), 2);
    }

    #[test]
    fn scroll_to_bottom_button_tracks_viewport_offset() {
        let mut app = KayrivaApp::new_in_memory();
        assert!(!app.show_scroll_to_bottom);
        let _ = app.update(Message::ChatScrolled(0.45));
        assert!(app.show_scroll_to_bottom);
        let _ = app.update(Message::ChatScrolled(0.99));
        assert!(!app.show_scroll_to_bottom);
    }

    #[test]
    fn composer_plus_menu_and_project_picker_toggle_cleanly() {
        let mut app = KayrivaApp::new_in_memory();
        let _ = app.update(Message::ToggleComposerMenu);
        assert!(app.composer_menu_open);
        let _ = app.update(Message::ToggleProjectPicker);
        assert!(app.project_picker_open);
        assert!(!app.composer_menu_open);
    }

    #[test]
    fn dismiss_popovers_closes_all_open_menus() {
        let mut app = KayrivaApp::new_in_memory();
        app.overview_open = true;
        app.model_picker_open = true;
        app.composer_menu_open = true;
        app.project_picker_open = true;
        let _ = app.update(Message::DismissPopovers);
        assert!(!app.overview_open);
        assert!(!app.model_picker_open);
        assert!(!app.composer_menu_open);
        assert!(!app.project_picker_open);
    }

    #[test]
    fn installed_models_only_excludes_undownloaded_catalog_entries() {
        let mut app = KayrivaApp::new_in_memory();
        app.catalog.push(CatalogModel {
            id: "undownloaded-1".to_string(),
            name: "Undownloaded Model".to_string(),
            ..Default::default()
        });
        app.catalog.push(CatalogModel {
            id: "undownloaded-2".to_string(),
            name: "Another Catalog Model".to_string(),
            ..Default::default()
        });
        app.installed_models.push(InstalledModel {
            id: "local-1".to_string(),
            label: "Qwen3 8B Q4_K_M".to_string(),
            path: "/models/qwen3-8b.gguf".to_string(),
            size_bytes: 5_000_000_000,
            is_remote: false,
        });
        let list = app.picker_installed_models();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].id, "local-1");
    }

    #[test]
    fn multiline_composer_editor_preserves_newlines_and_clears_on_send() {
        let mut app = KayrivaApp::new_in_memory();
        app.editor_content = text_editor::Content::with_text("satır 1\nsatır 2");
        assert_eq!(app.composer_text(), "satır 1\nsatır 2");
        let _ = app.update(Message::SendPrompt);
        assert!(app.composer_text().is_empty());
        assert_eq!(app.messages[0].content, "satır 1\nsatır 2");
    }

    #[test]
    fn side_pane_home_back_navigation_works() {
        let mut app = KayrivaApp::new_in_memory();
        let _ = app.update(Message::SelectSideTab(SideTab::Terminal));
        assert!(app.side_pane_open);
        assert_eq!(app.side_tab, SideTab::Terminal);
        let _ = app.update(Message::SelectSideTab(SideTab::Home));
        assert!(app.side_pane_open);
        assert_eq!(app.side_tab, SideTab::Home);
    }

    #[test]
    fn svg_icons_use_crisp_stroke_weight_2_0() {
        let markup = crate::icons::icon_svg_markup("settings", "#c4b6ee");
        assert!(markup.contains(r#"stroke-width="2.0""#));
    }

    #[test]
    fn terminal_cd_updates_cwd_and_formats_prompt() {
        let mut app = KayrivaApp::new_in_memory();
        let temp = std::env::temp_dir();
        let _ = app.update(Message::TerminalInputChanged(format!("cd {}", temp.display())));
        let _ = app.update(Message::RunTerminalCommand);
        assert_eq!(app.terminal_cwd, temp);
        assert!(app.terminal_prompt_prefix().contains('$'));
    }

    #[test]
    fn memory_and_speed_sliders_and_dropdowns_update_settings() {
        let mut app = KayrivaApp::new_in_memory();
        let _ = app.update(Message::SetRamBudget(16.0));
        let _ = app.update(Message::SetVramBudget(12.0));
        let _ = app.update(Message::SetGpuLayers(32));
        let _ = app.update(Message::SetThreads(8));
        let _ = app.update(Message::SetModelResidency("always".to_string()));
        let _ = app.update(Message::SetApprovalMode("ask".to_string()));
        let _ = app.update(Message::SetReplyDisplay("stream".to_string()));
        assert_eq!(app.settings.ram_budget_gb, 16.0);
        assert_eq!(app.settings.vram_budget_gb, 12.0);
        assert_eq!(app.settings.gpu_layers, 32);
        assert_eq!(app.settings.threads, 8);
        assert_eq!(app.settings.model_residency, "always");
        assert_eq!(app.settings.approval_mode, "ask");
        assert_eq!(app.settings.reply_display, "stream");
    }

    #[test]
    fn usage_page_switches_periods_and_tracks_about_toggles() {
        let mut app = KayrivaApp::new_in_memory();
        let _ = app.update(Message::SetUsagePeriod(crate::state::UsagePeriod::Week));
        assert_eq!(app.usage_period, crate::state::UsagePeriod::Week);
        let initial = app.settings.check_updates_on_startup;
        let _ = app.update(Message::ToggleCheckUpdates);
        assert_eq!(app.settings.check_updates_on_startup, !initial);
    }

    #[test]
    fn switching_settings_section_clears_stale_notice() {
        let mut app = KayrivaApp::new_in_memory();
        app.remote_status_note = "Geçerli bir Colab JSON kartı bulunamadı.".to_string();
        let _ = app.update(Message::OpenSettings(SettingsSection::Models));
        assert!(app.remote_status_note.is_empty());

        app.remote_status_note = "Uyarı".to_string();
        let _ = app.update(Message::DismissNotice);
        assert!(app.remote_status_note.is_empty());
    }

    #[test]
    fn models_advanced_brand_and_size_filter_and_variant_picker_work() {
        let mut app = KayrivaApp::new_in_memory();
        let _ = app.update(Message::SetModelsBrand("Qwen".to_string()));
        assert_eq!(app.models_brand, "Qwen");
        let _ = app.update(Message::SetModelsMaxGb(Some(50.0)));
        assert_eq!(app.models_max_gb, Some(50.0));
        let _ = app.update(Message::SelectFamilyVariant("org/qwen3-80b".to_string(), 1));
        assert_eq!(app.selected_family_variants.get("org/qwen3-80b"), Some(&1));
    }

    #[test]
    fn mcp_server_add_toggle_and_remove_update_settings() {
        let mut app = KayrivaApp::new_in_memory();
        let _ = app.update(Message::McpDraftName("Blender".to_string()));
        let _ = app.update(Message::McpDraftTransport("stdio".to_string()));
        let _ = app.update(Message::McpDraftEndpoint("blender-mcp".to_string()));
        let _ = app.update(Message::SaveMcpServerDraft);
        assert_eq!(app.settings.mcp_servers.len(), 1);
        assert_eq!(app.settings.mcp_servers[0]["enabled"], true);

        let _ = app.update(Message::ToggleMcpServer(0));
        assert_eq!(app.settings.mcp_servers[0]["enabled"], false);

        let _ = app.update(Message::RemoveMcpServer(0));
        assert!(app.settings.mcp_servers.is_empty());
    }

    #[test]
    fn remote_add_modal_closes_before_settings_on_escape() {
        let mut app = KayrivaApp::new_in_memory();
        let _ = app.update(Message::OpenSettings(SettingsSection::General));
        let _ = app.update(Message::SelectGeneralSubTab(GeneralSubTab::RemoteGpu));
        let _ = app.update(Message::ToggleAddRemoteServer);
        assert!(app.show_add_remote_server);
        assert!(app.settings_open);

        let _ = app.update(Message::DismissPopovers);
        assert!(!app.show_add_remote_server, "child modal must close first");
        assert!(app.settings_open, "Settings modal must remain open");
    }

    #[test]
    fn system_prompt_multiline_editor_updates_settings() {
        let mut app = KayrivaApp::new_in_memory();
        app.system_prompt_editor = text_editor::Content::new();
        let _ = app.update(Message::SystemPromptEditorAction(
            text_editor::Action::Edit(text_editor::Edit::Insert('A')),
        ));
        let _ = app.update(Message::SystemPromptEditorAction(
            text_editor::Action::Edit(text_editor::Edit::Enter),
        ));
        let _ = app.update(Message::SystemPromptEditorAction(
            text_editor::Action::Edit(text_editor::Edit::Insert('B')),
        ));
        assert_eq!(app.settings.system_prompt, "A\nB");
    }

    #[test]
    fn connections_catalog_install_adds_mcp_server_and_team_edit_toggle_works() {
        let mut app = KayrivaApp::new_in_memory();
        app.extension_catalog.push(kayriva_core::ExtensionEntry {
            id: "filesystem".to_string(),
            name: "Filesystem".to_string(),
            publisher: "MCP".to_string(),
            category: "Dosyalar".to_string(),
            description: "Local files".to_string(),
            source: String::new(),
            kind: "npm".to_string(),
            package: "@modelcontextprotocol/server-filesystem".to_string(),
            entry: String::new(),
            args: vec!["{workspace}".to_string()],
            url: String::new(),
            permissions: "Read/write".to_string(),
            ..Default::default()
        });
        let _ = app.update(Message::InstallExtension("filesystem".to_string()));
        assert_eq!(app.settings.mcp_servers.len(), 1);
        assert_eq!(app.settings.mcp_servers[0]["name"], "Filesystem");

        let before = app.team_profile_editor_open;
        let _ = app.update(Message::ToggleTeamProfileEditor);
        assert_eq!(app.team_profile_editor_open, !before);
    }

    #[test]
    fn nested_activity_log_toggles_root_group_and_item_independently() {
        let mut app = KayrivaApp::new_in_memory();
        let mut msg = UiMessage::assistant("Tamamlandı", "Düşünme");
        msg.activity_groups.push(crate::state::ActivityGroup {
            title: "Dosyalar incelendi ve düzenlendi".to_string(),
            expanded: true,
            items: vec![crate::state::ActivityEntry {
                kind: crate::state::ActivityKind::FileEdit,
                label: "Düzenlendi".to_string(),
                target: "app.rs".to_string(),
                line_range: Some("#L1-40".to_string()),
                added: Some(55),
                removed: Some(0),
                detail: "diff details".to_string(),
                expanded: false,
                done: true,
            }],
        });
        app.messages.push(msg);

        let _ = app.update(Message::ToggleActivityRoot(0));
        assert!(app.messages[0].activity_root_expanded);
        let _ = app.update(Message::ToggleActivityGroup(0, 0));
        assert!(!app.messages[0].activity_groups[0].expanded);
        let _ = app.update(Message::ToggleActivityItem(0, 0, 0));
        assert!(app.messages[0].activity_groups[0].items[0].expanded);
    }

    #[test]
    fn file_type_icon_maps_extensions_to_distinct_colors() {
        assert_eq!(crate::icons::file_type_meta("app.rs"), ("file-rust", "#f97316"));
        assert_eq!(crate::icons::file_type_meta("window.py"), ("file-python", "#2dd4bf"));
        assert_eq!(crate::icons::file_type_meta("catalog.json"), ("file-json", "#f59e0b"));
        assert_eq!(crate::icons::file_type_meta("README.md"), ("file-markdown", "#60a5fa"));
    }

    #[test]
    fn side_pane_create_and_save_file_updates_workspace_and_opens_preview() {
        let dir = std::env::temp_dir().join(format!("kayriva_create_w39_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut app = KayrivaApp::new_in_memory();
        let pid = app.store.create_project("Demo", &dir.to_string_lossy()).unwrap();
        app.projects = app.store.list_projects().unwrap();
        app.active_project_id = Some(pid);

        let _ = app.update(Message::ToggleNewFile);
        let _ = app.update(Message::NewFilePathChanged("hello.rs".to_string()));
        let _ = app.update(Message::ConfirmCreateFile);
        assert!(dir.join("hello.rs").exists());
        assert_eq!(app.opened_file_path.as_deref(), Some("hello.rs"));
        assert_eq!(app.side_tab, SideTab::Files);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn tool_call_delta_accumulates_and_executes_write_file_into_nested_log() {
        let dir = std::env::temp_dir().join(format!("kayriva_tool_w39_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut app = KayrivaApp::new_in_memory();
        let pid = app.store.create_project("Demo", &dir.to_string_lossy()).unwrap();
        app.projects = app.store.list_projects().unwrap();
        app.active_project_id = Some(pid);
        app.settings.approval_mode = "automatic".to_string();
        app.messages.push(UiMessage::assistant("", ""));

        let _ = app.update(Message::StreamChunk(Ok(SseEvent::ToolCallDelta {
            index: 0,
            id: Some("call_1".to_string()),
            name: Some("write_file".to_string()),
            arguments_delta: Some(r#"{"path":"created.py","#.to_string()),
        })));
        let _ = app.update(Message::StreamChunk(Ok(SseEvent::ToolCallDelta {
            index: 0,
            id: None,
            name: None,
            arguments_delta: Some(r#""content":"print('ok')\n"}"#.to_string()),
        })));
        assert_eq!(app.pending_tool_calls.len(), 1);
        let calls: Vec<PendingToolCall> = app.pending_tool_calls.values().cloned().collect();
        let _ = app.update(Message::StreamChunk(Ok(SseEvent::Done)));
        assert_eq!(app.tool_round_count, 1);

        let outcome = execute_coding_tools_async(dir.clone(), Vec::new(), calls, 1).await;
        let _ = app.update(Message::ToolRoundCompleted(outcome));

        assert!(dir.join("created.py").exists());
        assert_eq!(app.opened_file_path.as_deref(), Some("created.py"));
        assert!(app.messages[0]
            .activity_groups
            .iter()
            .flat_map(|g| g.items.iter())
            .any(|i| i.kind == ActivityKind::FileCreate && i.target == "created.py"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn approval_mode_ask_queues_write_tool_for_user_confirmation() {
        let dir = std::env::temp_dir().join(format!("kayriva_approval_w40_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut app = KayrivaApp::new_in_memory();
        let pid = app.store.create_project("Demo", &dir.to_string_lossy()).unwrap();
        app.projects = app.store.list_projects().unwrap();
        app.active_project_id = Some(pid);
        app.settings.approval_mode = "ask".to_string();
        app.messages.push(UiMessage::assistant("", ""));

        let _ = app.update(Message::StreamChunk(Ok(SseEvent::ToolCallDelta {
            index: 0,
            id: Some("call_ask_1".to_string()),
            name: Some("write_file".to_string()),
            arguments_delta: Some(r#"{"path":"blocked.txt","content":"no"}"#.to_string()),
        })));
        let _ = app.update(Message::StreamChunk(Ok(SseEvent::Done)));

        assert_eq!(app.pending_approval_tools.len(), 1);
        assert!(!dir.join("blocked.txt").exists());

        let _ = app.update(Message::RejectToolRound);
        assert!(app.pending_approval_tools.is_empty());
        assert!(app.api_history.iter().any(|m| {
            m.get("role").and_then(|v| v.as_str()) == Some("tool")
                && m.get("content")
                    .and_then(|v| v.as_str())
                    .map(|s| s.contains("declined"))
                    .unwrap_or(false)
        }));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn async_tool_round_completed_updates_log_plan_and_opens_file() {
        let mut app = KayrivaApp::new_in_memory();
        app.messages.push(UiMessage::assistant("", ""));
        let outcome = ToolRoundOutcome {
            assistant_calls: vec![serde_json::json!({
                "id": "call_ok_1",
                "type": "function",
                "function": { "name": "write_file", "arguments": "{}" }
            })],
            tool_msgs: vec![serde_json::json!({
                "role": "tool",
                "tool_call_id": "call_ok_1",
                "content": "OK"
            })],
            items: vec![ActivityEntry {
                kind: ActivityKind::FileCreate,
                label: "Oluşturuldu".to_string(),
                target: "notes.md".to_string(),
                line_range: Some("#L1-2".to_string()),
                added: Some(2),
                removed: Some(0),
                detail: "Kaydedildi".to_string(),
                expanded: false,
                done: true,
            }],
            opened_file: Some(("notes.md".to_string(), "# Hello\nWorld\n".to_string())),
            plan_steps: Some(vec![PlanStep {
                title: "Adım 1".to_string(),
                state: "complete".to_string(),
            }]),
            checkpoint: None,
        };

        let _ = app.update(Message::ToolRoundCompleted(outcome));
        let last = app.messages.last().unwrap();
        assert_eq!(last.activity_groups.len(), 1);
        assert_eq!(last.plan_steps.len(), 1);
        assert_eq!(last.plan_steps[0].state, "complete");
        assert_eq!(app.opened_file_path.as_deref(), Some("notes.md"));
        assert!(app.side_pane_open);
    }

    #[test]
    fn quiz_widget_submit_reveals_answer_navigates_and_finishes() {
        let mut app = KayrivaApp::new_in_memory();
        let md = r#"Mini test:
```kayriva-quiz
{
  "title": "Tarih Testi",
  "topic": "Cumhuriyet",
  "difficulty": "Orta",
  "questions": [
    {"question": "Q1", "options": ["A1", "B1"], "correct_index": 0, "explanation": "Exp 1"},
    {"question": "Q2", "options": ["A2", "B2"], "correct_index": 0, "explanation": "Exp 2"}
  ]
}
```"#;
        app.messages.push(UiMessage::assistant(md, ""));
        let q = app.messages[0].quiz.as_ref().expect("quiz parsed");
        assert_eq!(q.current, 0);
        assert!(!q.finished);

        let _ = app.update(Message::QuizSelectOption(0, 1)); // wrong
        let _ = app.update(Message::QuizSubmit(0));
        let q = app.messages[0].quiz.as_ref().unwrap();
        assert!(q.submitted[0]);
        assert_eq!(q.answers[0], Some(1));
        assert!(q.reveal_progress < 1.0);

        for _ in 0..40 {
            let _ = app.update(Message::AnimTick);
        }
        assert!((app.messages[0].quiz.as_ref().unwrap().reveal_progress - 1.0).abs() < 0.001);

        let _ = app.update(Message::QuizNext(0));
        assert_eq!(app.messages[0].quiz.as_ref().unwrap().current, 1);

        let _ = app.update(Message::QuizSelectOption(0, 0)); // correct
        let _ = app.update(Message::QuizSubmit(0));
        let _ = app.update(Message::QuizFinish(0));
        let q = app.messages[0].quiz.as_ref().unwrap();
        assert!(q.finished);
        assert_eq!(q.score(), (1, 2));

        let _ = app.update(Message::QuizRetryWrong(0));
        let q = app.messages[0].quiz.as_ref().unwrap();
        assert!(!q.finished);
        assert!(!q.submitted[0]);
        assert!(q.submitted[1]);
        assert_eq!(q.current, 0);
    }

    #[test]
    fn flashcard_flip_mastery_and_checklist_toggle_update_state() {
        let mut app = KayrivaApp::new_in_memory();
        let md = r#"
```kayriva-flashcards
{"title": "Kartlar", "cards": [{"front": "Ön", "back": "Arka"}]}
```
```kayriva-checklist
{"title": "Liste", "items": [{"text": "Görev 1", "done": false}]}
```"#;
        app.messages.push(UiMessage::assistant(md, ""));

        let _ = app.update(Message::FlashcardFlip(0));
        let _ = app.update(Message::FlashcardMark(0, true));
        let _ = app.update(Message::ChecklistToggle(0, 0));

        let fc = app.messages[0].flashcards.as_ref().unwrap();
        assert!(fc.flipped);
        assert_eq!(fc.known[0], Some(true));
        let cl = app.messages[0].checklist.as_ref().unwrap();
        assert!(cl.deck.items[0].done);
    }

    #[test]
    fn default_slash_workflows_register_and_activate_modes() {
        let mut app = KayrivaApp::new_in_memory();
        for cmd in [
            "/goal",
            "/grill-me",
            "/boost",
            "/compact",
            "/teamwork",
            "/learn",
            "/browser",
            "/swarm",
        ] {
            assert!(
                app.slash_registry.search(cmd).iter().any(|i| i.trigger == cmd),
                "missing default slash command {cmd}"
            );
        }

        let _ = app.update(Message::SelectSlash("/boost".to_string()));
        assert!(app.settings.deep_thinking);
        assert_eq!(app.active_workflow_mode.as_deref(), Some("boost"));

        let _ = app.update(Message::SelectSlash("/learn".to_string()));
        assert!(app.guided_learning);
        assert_eq!(app.active_workflow_mode.as_deref(), Some("learn"));

        let _ = app.update(Message::ClearWorkflowMode);
        assert!(app.active_workflow_mode.is_none());
    }

    #[test]
    fn notebook_save_from_message_and_quiz_wrong_persists_markdown() {
        let dir = std::env::temp_dir().join(format!("kayriva_nb_w42_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut app = KayrivaApp::new_in_memory();
        let pid = app.store.create_project("Study", &dir.to_string_lossy()).unwrap();
        app.projects = app.store.list_projects().unwrap();
        app.active_project_id = Some(pid);

        let md = r#"Harika özet notu.
```kayriva-quiz
{
  "title": "Demo",
  "questions": [{"question": "2+2?", "options": ["3", "4"], "correct_index": 1, "explanation": "Temel toplama"}]
}
```"#;
        app.messages.push(UiMessage::assistant(md, ""));
        let _ = app.update(Message::QuizSelectOption(0, 0));
        let _ = app.update(Message::QuizSubmit(0));
        let _ = app.update(Message::SaveMessageToNotebook(0));
        let _ = app.update(Message::SaveQuizWrongToNotebook(0));

        assert!(app.notebook_content.contains("Harika özet notu."));
        assert!(app.notebook_content.contains("2+2?"));
        assert!(app.notebook_content.contains("4"));
        assert_eq!(app.side_tab, SideTab::Notebook);
        assert!(app.side_pane_open);
        assert!(dir.join(".kayriva-notebook.md").exists());
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn mindmap_branch_toggle_quiz_hint_and_flashcard_shuffle_work() {
        let mut app = KayrivaApp::new_in_memory();
        let md = r#"
```kayriva-mindmap
{"title": "Harita", "root": "Ana", "branches": [{"label": "Dal 1", "children": ["Alt 1"]}, {"label": "Dal 2", "children": []}]}
```
```kayriva-quiz
{"title": "T", "questions": [{"question": "Q", "options": ["A", "B"], "correct_index": 0, "hint": "İpucu metni"}]}
```
```kayriva-flashcards
{"title": "K", "cards": [{"front": "1", "back": "a"}, {"front": "2", "back": "b"}, {"front": "3", "back": "c"}]}
```"#;
        app.messages.push(UiMessage::assistant(md, ""));
        let initial_expanded = app.messages[0].mindmap.as_ref().unwrap().expanded[0];
        let _ = app.update(Message::MindmapToggleBranch(0, 0));
        assert_eq!(
            app.messages[0].mindmap.as_ref().unwrap().expanded[0],
            !initial_expanded
        );

        let _ = app.update(Message::QuizToggleHint(0));
        assert!(app.messages[0].quiz.as_ref().unwrap().hint_shown[0]);

        let _ = app.update(Message::FlashcardShuffle(0));
        let fc = app.messages[0].flashcards.as_ref().unwrap();
        assert_eq!(fc.current, 0);
        assert_eq!(fc.deck.cards.len(), 3);
    }

    #[test]
    fn swarm_round_completed_logs_subagents_and_notebook_context_flag_toggles() {
        let mut app = KayrivaApp::new_in_memory();
        assert!(!app.notebook_use_as_context);
        let _ = app.update(Message::ToggleNotebookContext);
        assert!(app.notebook_use_as_context);

        app.messages.push(UiMessage::assistant("", ""));
        let _ = app.update(Message::SwarmRoundCompleted(vec![
            kayriva_core::SubagentResult {
                id: "s1".to_string(),
                role: "Araştırmacı".to_string(),
                output: "Örnek bulgu".to_string(),
                ok: true,
                ..Default::default()
            },
            kayriva_core::SubagentResult {
                id: "s2".to_string(),
                role: "Denetçi".to_string(),
                output: "Risk yok".to_string(),
                ok: true,
                ..Default::default()
            },
        ]));
        let grp = app.messages[0]
            .activity_groups
            .iter()
            .find(|g| g.title.contains("Alt ajanlar"))
            .expect("swarm activity group");
        assert_eq!(grp.items.len(), 2);
    }

    #[test]
    fn multi_server_pool_distributes_swarm_specs_round_robin() {
        let mut app = KayrivaApp::new_in_memory();
        app.settings.remote_enabled = true;
        app.settings.remote_servers = vec![
            RemoteServerEntry {
                id: "g1".to_string(),
                label: "GPU-1".to_string(),
                base_url: "https://g1.example/v1".to_string(),
                model: "qwen-a".to_string(),
                ..Default::default()
            },
            RemoteServerEntry {
                id: "g2".to_string(),
                label: "GPU-2".to_string(),
                base_url: "https://g2.example/v1".to_string(),
                model: "qwen-b".to_string(),
                ..Default::default()
            },
        ];
        assert_eq!(app.resolve_all_remote_endpoints().len(), 2);
        let specs = app.build_swarm_specs("test", "http://fallback", "", "m");
        assert_eq!(specs.len(), 3);
        assert_eq!(specs[0].server_label.as_deref(), Some("GPU-1"));
        assert_eq!(specs[1].server_label.as_deref(), Some("GPU-2"));
        assert_eq!(specs[2].server_label.as_deref(), Some("GPU-1"));
    }

    #[test]
    fn quiz_timer_countdown_auto_finishes_and_srs_review_starts_deck() {
        let mut app = KayrivaApp::new_in_memory();
        let md = r#"```kayriva-quiz
{"title": "T", "topic": "Fizik", "questions": [{"question": "Q1", "options": ["A", "B"], "correct_index": 0}]}
```"#;
        app.messages.push(UiMessage::assistant(md, ""));
        let _ = app.update(Message::QuizToggleTimer(0));
        let q = app.messages[0].quiz.as_ref().unwrap();
        assert!(q.timer_running);
        assert_eq!(q.timer_seconds_left, Some(300));

        app.messages[0].quiz.as_mut().unwrap().timer_seconds_left = Some(1);
        let _ = app.update(Message::QuizTimerTick);
        let q = app.messages[0].quiz.as_ref().unwrap();
        assert_eq!(q.timer_seconds_left, Some(0));
        assert!(!q.timer_running);
        assert!(q.finished);

        app.store
            .record_srs_review("İvme", "Hız değişimi", "", false, 1)
            .unwrap();
        let before = app.messages.len();
        let _ = app.update(Message::StartDueSrsReview);
        assert_eq!(app.messages.len(), before + 1);
        assert!(app.messages.last().unwrap().flashcards.is_some());
    }

    #[test]
    fn focus_pomodoro_timer_toggles_ticks_and_switches_to_break() {
        let mut app = KayrivaApp::new_in_memory();
        let _ = app.update(Message::ToggleFocusTimer);
        assert!(app.focus_running);
        assert_eq!(app.focus_seconds_left, Some(25 * 60));
        assert!(!app.focus_is_break);

        app.focus_seconds_left = Some(1);
        let _ = app.update(Message::QuizTimerTick);
        assert!(!app.focus_running);
        assert!(app.focus_is_break);
        assert_eq!(app.focus_seconds_left, Some(5 * 60));
    }

    #[test]
    fn export_anki_tsv_writes_file_from_srs_store() {
        let dir = std::env::temp_dir().join(format!("kayriva_anki_w45_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let mut app = KayrivaApp::new_in_memory();
        let pid = app.store.create_project("Anki", &dir.to_string_lossy()).unwrap();
        app.projects = app.store.list_projects().unwrap();
        app.active_project_id = Some(pid);
        app.store
            .record_srs_review("İvme", "Birim zamandaki hız değişimi", "m/s²", true, 100)
            .unwrap();

        let _ = app.update(Message::ExportAnkiTsv);
        let out = dir.join("kayriva-anki.tsv");
        assert!(out.exists());
        let txt = std::fs::read_to_string(&out).unwrap();
        assert!(txt.contains("İvme"));
        assert!(txt.contains("Birim zamandaki hız değişimi"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn import_anki_tsv_and_export_study_sheet_work_end_to_end() {
        let dir = std::env::temp_dir().join(format!("kayriva_sheet_w46_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("kayriva-anki.tsv"),
            "Kuvvet\tF = m·a\tFizik\n",
        )
        .unwrap();

        let mut app = KayrivaApp::new_in_memory();
        let pid = app.store.create_project("Foy", &dir.to_string_lossy()).unwrap();
        app.projects = app.store.list_projects().unwrap();
        app.active_project_id = Some(pid);
        app.notebook_content = "Ders notu".to_string();

        let _ = app.update(Message::ImportAnkiTsv);
        assert_eq!(app.quiz_analytics.due_srs_count, 1);

        let _ = app.update(Message::ExportStudySheet);
        let sheet = dir.join("kayriva-calisma-foyu.md");
        assert!(sheet.exists());
        let txt = std::fs::read_to_string(&sheet).unwrap();
        assert!(txt.contains("Ders notu"));
        assert!(txt.contains("Kuvvet"));
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn reset_focus_timer_restores_25_minute_focus_state() {
        let mut app = KayrivaApp::new_in_memory();
        app.focus_running = true;
        app.focus_is_break = true;
        app.focus_seconds_left = Some(42);
        let _ = app.update(Message::ResetFocusTimer);
        assert!(!app.focus_running);
        assert!(!app.focus_is_break);
        assert_eq!(app.focus_seconds_left, Some(25 * 60));
    }

    #[test]
    fn command_palette_opens_filters_and_dismisses_on_escape() {
        let mut app = KayrivaApp::new_in_memory();
        assert!(!app.command_palette_open);
        let _ = app.update(Message::ToggleCommandPalette);
        assert!(app.command_palette_open);
        let _ = app.update(Message::CommandPaletteQueryChanged("not".into()));
        assert_eq!(app.command_palette_query, "not");
        let _ = app.update(Message::DismissPopovers);
        assert!(!app.command_palette_open);
    }

    #[test]
    fn prompt_template_save_insert_and_delete_roundtrip() {
        let mut app = KayrivaApp::new_in_memory();
        app.editor_content = text_editor::Content::with_text("Kod inceleme kontrol listesi");
        app.input = "Kod inceleme kontrol listesi".to_string();

        let _ = app.update(Message::SaveComposerAsPromptTemplate);
        assert_eq!(app.prompt_templates.len(), 1);
        let id = app.prompt_templates[0].id.clone();

        app.editor_content = text_editor::Content::new();
        app.input.clear();
        let _ = app.update(Message::InsertPromptTemplate(id.clone()));
        assert!(app.editor_content.text().contains("Kod inceleme"));

        let _ = app.update(Message::DeletePromptTemplate(id));
        assert!(app.prompt_templates.is_empty());
    }

    #[test]
    fn swarm_worktree_state_redirects_active_tool_root() {
        let mut app = KayrivaApp::new_in_memory();
        let tmp = std::env::temp_dir().join(format!("kayriva_wt_route_{}", std::process::id()));
        app.active_swarm_worktree = Some(("swarm-test".into(), tmp.clone()));
        assert_eq!(app.active_tool_root(), tmp);
    }

    #[test]
    fn palette_select_closes_command_palette_and_dispatches_inner_action() {
        let mut app = KayrivaApp::new_in_memory();
        let _ = app.update(Message::ToggleCommandPalette);
        assert!(app.command_palette_open);
        assert!(!app.side_pane_open);

        let _ = app.update(Message::PaletteSelect(Box::new(Message::ToggleSidePane)));
        assert!(!app.command_palette_open);
        assert!(app.side_pane_open);
    }

    #[test]
    fn source_imported_to_notebook_appends_text_asynchronously() {
        let mut app = KayrivaApp::new_in_memory();
        let _ = app.update(Message::SourceImportedToNotebook(Ok((
            "ders.pdf".into(),
            "Termodinamik özeti".into(),
        ))));
        assert!(app.notebook_content.contains("ders.pdf"));
        assert!(app.notebook_content.contains("Termodinamik özeti"));
    }

    #[test]
    fn composer_at_mention_autocomplete_and_context_expansion_work() {
        let dir = std::env::temp_dir().join(format!("kayriva_mention_w48_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("README.md"), "# Kayriva Readme").unwrap();

        let mut app = KayrivaApp::new_in_memory();
        app.input = "bak @READ".to_string();
        app.editor_content = text_editor::Content::with_text("bak @READ");
        assert_eq!(extract_active_mention(&app.input), Some("READ"));

        let _ = app.update(Message::SelectMention("README.md".into()));
        assert!(app.input.contains("@README.md"));

        let expanded = resolve_prompt_mentions(
            "@not @README.md @../etc/passwd",
            &dir,
            "Önemli ders notu",
        );
        let _ = std::fs::remove_dir_all(&dir);
        assert!(expanded.contains("Önemli ders notu"));
        assert!(expanded.contains("Kayriva Readme"));
        assert!(!expanded.contains("root:"));
    }

    #[test]
    fn compare_mode_builds_two_ab_specs_across_remote_servers() {
        let mut app = KayrivaApp::new_in_memory();
        app.settings.remote_enabled = true;
        app.settings.remote_servers = vec![
            RemoteServerEntry {
                id: "s1".into(),
                label: "GPU A".into(),
                base_url: "https://a.example/v1".into(),
                model: "model-a".into(),
                ..Default::default()
            },
            RemoteServerEntry {
                id: "s2".into(),
                label: "GPU B".into(),
                base_url: "https://b.example/v1".into(),
                model: "model-b".into(),
                ..Default::default()
            },
        ];
        let specs = app.build_compare_specs("Rust vs C++", "http://fallback", "", "m0");
        assert_eq!(specs.len(), 2);
        assert_ne!(specs[0].base_url, specs[1].base_url);
    }

    #[test]
    fn compare_round_completed_renders_timing_and_speed_table() {
        let mut app = KayrivaApp::new_in_memory();
        app.active_workflow_mode = Some("compare".to_string());
        app.messages.push(UiMessage::user("Rust vs C++"));
        let _ = app.update(Message::SwarmRoundCompleted(vec![
            kayriva_core::SubagentResult {
                id: "a".into(),
                role: "Model A · Analitik".into(),
                output: "Cevap A".into(),
                ok: true,
                server_label: "GPU-1".into(),
                elapsed_ms: 500,
                approx_tokens: 25,
            },
            kayriva_core::SubagentResult {
                id: "b".into(),
                role: "Model B · Alternatif".into(),
                output: "Cevap B".into(),
                ok: true,
                server_label: "GPU-2".into(),
                elapsed_ms: 1000,
                approx_tokens: 40,
            },
        ]));
        let last = app.messages.last().expect("assistant reply");
        assert!(!app.streaming);
        assert!(last.content.contains("| Model / Rol |"));
        assert!(last.content.contains("500 ms"));
        assert!(last.content.contains("50.0 tok/sn"));
        assert!(last.content.contains("Cevap A"));
        assert!(last.content.contains("Cevap B"));
    }

    #[test]
    fn pin_message_and_export_chat_md_and_html_write_files() {
        let dir = std::env::temp_dir().join(format!("kayriva_export_w49_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        let mut app = KayrivaApp::new_in_memory();
        let pid = app
            .store
            .create_project("ExportProj", &dir.to_string_lossy())
            .unwrap();
        app.projects = app.store.list_projects().unwrap();
        app.active_project_id = Some(pid);
        app.messages.push(UiMessage::user("Soru"));
        app.messages
            .push(UiMessage::assistant("Önemli yanıt", ""));

        let _ = app.update(Message::TogglePinMessage(1));
        assert!(app.messages[1].pinned);

        let _ = app.update(Message::ExportChatMarkdown);
        let _ = app.update(Message::ExportChatHtml);
        let md = std::fs::read_to_string(dir.join("kayriva-sohbet.md")).unwrap();
        let html = std::fs::read_to_string(dir.join("kayriva-sohbet.html")).unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        assert!(md.contains("📌"));
        assert!(md.contains("Önemli yanıt"));
        assert!(html.contains("<!DOCTYPE html>"));
        assert!(html.contains("Önemli yanıt"));
    }

    #[test]
    fn notebook_filter_narrows_sections_for_quiz_generation() {
        let mut app = KayrivaApp::new_in_memory();
        app.notebook_content = "### Fizik #fizik\nF=ma\n\n### Tarih #tarih\n1453".to_string();
        let _ = app.update(Message::NotebookFilterChanged("#fizik".to_string()));
        assert_eq!(app.notebook_filter, "#fizik");
        let filtered = filter_notebook_sections(&app.notebook_content, &app.notebook_filter);
        assert!(filtered.contains("Fizik"));
        assert!(!filtered.contains("Tarih"));
    }

    #[test]
    fn notebook_workspace_create_select_add_source_and_section_study_generation() {
        let mut app = KayrivaApp::new_in_memory();
        let _ = app.update(Message::NotebookTitleDraftChanged("Termodinamik".into()));
        let _ = app.update(Message::CreateNotebookConfirm);
        let nb_id = app.active_notebook_id.clone().expect("active notebook");
        assert!(app.side_pane_open);
        assert_eq!(app.side_tab, SideTab::Notebook);

        let _ = app.update(Message::NotebookSourceTitleChanged("Entropi".into()));
        let _ = app.update(Message::NotebookSourceBodyChanged(
            "Düzensizlik ölçüsüdür #termo".into(),
        ));
        let _ = app.update(Message::AddNotebookManualSection);
        assert_eq!(app.notebook_sections.len(), 1);
        let sec_id = app.notebook_sections[0].id.clone();

        let _ = app.update(Message::ToggleNotebookSectionSelect(sec_id.clone()));
        assert_eq!(app.selected_notebook_sections, vec![sec_id.clone()]);

        let _ = app.update(Message::GenerateFromNotebookSection {
            section_id: Some(sec_id),
            mode: StudyBuilderMode::Quiz,
        });
        assert!(app.messages.iter().any(|m| m.content.contains("Entropi")));
        assert_eq!(app.active_notebook_id.as_deref(), Some(nb_id.as_str()));
    }

    #[test]
    fn stream_done_in_active_notebook_auto_creates_structured_section() {
        let mut app = KayrivaApp::new_in_memory();
        let nb = app.store.create_notebook("Sinyal İşleme").unwrap();
        app.notebooks = app.store.list_notebooks().unwrap();
        let _ = app.update(Message::SelectNotebook(nb.id.clone()));

        app.messages.push(UiMessage::user("FFT nedir?"));
        let reply = "FFT hızlı Fourier dönüşümüdür.\n\n```kayriva-note-section\n\
            {\"title\":\"Hızlı Fourier (FFT)\",\"category\":\"Araştırma\",\"tags\":[\"#fft\"],\
            \"summary\":\"O(N log N) karmaşıklıklı DFT algoritması.\",\"content\":\"Ayrık Fourier dönüşümünü hızlandırır.\"}\n\
            ```\n";
        app.messages.push(UiMessage::assistant(reply, ""));
        app.streaming = true;

        let _ = app.update(Message::StreamChunk(Ok(SseEvent::Done)));
        assert!(!app.streaming);
        assert_eq!(app.notebook_sections.len(), 1);
        assert_eq!(app.notebook_sections[0].title, "Hızlı Fourier (FFT)");
        assert_eq!(app.notebook_sections[0].category, "Araştırma");
    }

    #[test]
    fn notebook_creation_modal_preset_initial_note_and_rename_work() {
        let mut app = KayrivaApp::new_in_memory();
        let _ = app.update(Message::ToggleAddNotebook);
        assert!(app.show_add_notebook);
        let _ = app.update(Message::SelectNotebookPreset("Ders & Sınav".into()));
        let _ = app.update(Message::NotebookInitialNoteChanged("İlk konu özeti".into()));
        let _ = app.update(Message::CreateNotebookConfirm);
        assert!(!app.show_add_notebook);
        assert_eq!(app.notebook_sections.len(), 1);
        assert_eq!(app.notebook_sections[0].category, "Ders & Sınav");

        let _ = app.update(Message::StartRenameNotebook);
        let _ = app.update(Message::RenameNotebookDraftChanged("Fizik 101".into()));
        let _ = app.update(Message::ConfirmRenameNotebook);
        assert_eq!(app.notebooks[0].title, "Fizik 101");
    }

    #[test]
    fn i18n_translates_core_ui_strings_between_english_and_turkish() {
        assert_eq!(crate::i18n::t("en", "Yeni sohbet"), "New chat");
        assert_eq!(crate::i18n::t("tr", "Yeni sohbet"), "Yeni sohbet");
        assert_eq!(crate::i18n::t("en", "Not defterleri"), "Notebooks");
        assert_eq!(crate::i18n::t("en", "Ayarlar"), "Settings");
        assert!(crate::i18n::t("en", WELCOME_TITLE)
            .to_lowercase()
            .contains("how can i help"));
    }

    #[test]
    fn embedded_app_window_icon_builds_valid_rgba_icon() {
        assert!(crate::icons::app_window_icon().is_some());
    }

    #[test]
    fn language_switch_updates_settings_immediately() {
        let mut app = KayrivaApp::new_in_memory();
        let _ = app.update(Message::SetLanguage("en".into()));
        assert_eq!(app.settings.language, "en");
        let _ = app.update(Message::SetLanguage("tr".into()));
        assert_eq!(app.settings.language, "tr");
    }

    #[test]
    fn embedded_catalog_fallback_loads_verified_models_and_extensions() {
        let models = load_catalog_with_fallback(None);
        assert!(
            models.len() > 600,
            "expected >600 embedded models, got {}",
            models.len()
        );
        let extensions = load_extension_catalog_with_fallback(None);
        assert!(!extensions.is_empty(), "expected non-empty embedded extensions");
        let skill_hashes = load_verified_skill_hashes_with_fallback(None);
        assert!(!skill_hashes.is_empty(), "expected non-empty embedded skill hashes");
    }

    #[test]
    fn user_data_dir_resolves_windows_localappdata_and_xdg() {
        let win = resolve_user_data_dir(
            Some(Path::new(r"C:\Users\Alice\AppData\Local")),
            None,
            Some(Path::new("/home/alice")),
            false,
        );
        assert_eq!(
            win,
            Some(PathBuf::from(r"C:\Users\Alice\AppData\Local").join("Kayriva"))
        );

        let xdg = resolve_user_data_dir(
            None,
            Some(Path::new("/tmp/xdg-data")),
            Some(Path::new("/home/alice")),
            false,
        );
        assert_eq!(xdg, Some(PathBuf::from("/tmp/xdg-data").join("kayriva")));

        let legacy = resolve_user_data_dir(
            None,
            Some(Path::new("/tmp/xdg-data")),
            Some(Path::new("/home/alice")),
            true,
        );
        assert_eq!(
            legacy,
            Some(PathBuf::from("/home/alice").join(".kayriva-rs"))
        );
    }

    #[test]
    fn writable_models_dir_falls_back_to_user_data_when_repo_missing_or_readonly() {
        let data_dir = PathBuf::from("/tmp/kayriva-portable-data");
        assert_eq!(
            resolve_writable_models_dir(None, Some(&data_dir)),
            Some(data_dir.join("models"))
        );
    }

    #[test]
    fn activity_groups_persist_and_reload_and_frame_has_no_outer_border() {
        let store = HistoryStore::open_in_memory().expect("in-memory store");
        let cid = store.create_chat("Log test", None).expect("chat");
        let groups = vec![ActivityGroup {
            title: "Web araması · 1 sonuç".to_string(),
            expanded: false,
            items: vec![ActivityEntry {
                kind: ActivityKind::Web,
                label: "Arama yapıldı".to_string(),
                target: "rust".to_string(),
                line_range: Some("1 kaynak".to_string()),
                added: None,
                removed: None,
                detail: "https://www.rust-lang.org/".to_string(),
                expanded: false,
                done: true,
            }],
        }];
        let payload = serde_json::json!({
            "role": "assistant",
            "content": "Yanıt",
            "reasoning": "Düşünce",
            "activity_elapsed_s": 2.4,
            "activity_groups": serialize_activity_groups(&groups),
        });
        store.append_message(&cid, &payload).expect("append");
        let loaded = load_ui_messages(&store, &cid);
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].activity_groups.len(), 1);
        assert_eq!(loaded[0].activity_groups[0].title, "Web araması · 1 sonuç");
        assert_eq!(loaded[0].activity_groups[0].items.len(), 1);
        assert!(loaded[0].activity_groups[0].items[0].done);
        assert_eq!(loaded[0].activity_groups[0].items[0].kind, ActivityKind::Web);
        assert_eq!(effective_max_tokens(0), None);
        assert_eq!(effective_max_tokens(2048), Some(2048));
        assert_eq!(
            theme::window_frame_style(&iced::Theme::Dark).border.width,
            0.0
        );
    }

    #[test]
    fn family_key_merges_gguf_and_i1_gguf_repos() {
        let mut a = CatalogModel::default();
        a.repo = "mradermacher/Qwen3-8B-Jailbroken-GGUF".to_string();
        let mut b = CatalogModel::default();
        b.repo = "mradermacher/Qwen3-8B-Jailbroken-i1-GGUF".to_string();
        assert_eq!(
            crate::state::family_key_for_model(&a),
            crate::state::family_key_for_model(&b)
        );
    }

    #[test]
    fn build_local_download_specs_supports_single_and_split_gguf_parts() {
        let mut split = CatalogModel::default();
        split.repo = "org/Big-70B-GGUF".to_string();
        split.revision = "rev1".to_string();
        split.parts = vec![
            kayriva_core::ModelPart {
                filename: "Big-00001-of-00002.gguf".to_string(),
                remote_filename: String::new(),
                sha256: "aaa".to_string(),
                size_bytes: 100,
            },
            kayriva_core::ModelPart {
                filename: "Big-00002-of-00002.gguf".to_string(),
                remote_filename: "sub/Big-00002-of-00002.gguf".to_string(),
                sha256: String::new(),
                size_bytes: 200,
            },
        ];
        let specs = build_local_download_specs(&split, Path::new("/tmp/models"));
        assert_eq!(specs.len(), 2);
        assert!(specs[0].url.ends_with("/resolve/rev1/Big-00001-of-00002.gguf"));
        assert_eq!(specs[0].expected_sha256.as_deref(), Some("aaa"));
        assert!(specs[1].url.ends_with("/resolve/rev1/sub/Big-00002-of-00002.gguf"));
        assert_eq!(specs[1].expected_sha256, None);

        split.mmproj = Some(kayriva_core::ModelMmproj {
            repo: "org/Big-70B-GGUF".to_string(),
            filename: "mmproj-Big-F16.gguf".to_string(),
            remote_filename: String::new(),
            revision: "rev1".to_string(),
            sha256: "bbb".to_string(),
            size_bytes: 50,
        });
        let with_mm = build_local_download_specs(&split, Path::new("/tmp/models"));
        assert_eq!(with_mm.len(), 3);
        assert!(with_mm[2].url.ends_with("/resolve/rev1/mmproj-Big-F16.gguf"));
        assert_eq!(with_mm[2].expected_sha256.as_deref(), Some("bbb"));
    }
}
