use iced::widget::{markdown, text_editor};
use kayriva_core::{
    extract_interactive_widgets, CatalogModel, ChecklistDeck, DiffSummary, ExtensionEntry,
    FlashcardDeck, HardwareProfile, MindmapDeck, QuizDeck, SseEvent, SubagentResult, TaskSnapshot,
    WorkspaceCheckpoint,
};
use std::collections::BTreeMap;

#[derive(Debug, Clone)]
pub struct QuizWidgetState {
    pub deck: QuizDeck,
    pub current: usize,
    pub answers: Vec<Option<usize>>,
    pub submitted: Vec<bool>,
    pub hint_shown: Vec<bool>,
    pub reveal_progress: f32,
    pub timer_seconds_left: Option<u32>,
    pub timer_running: bool,
    pub finished: bool,
    pub next_topic: String,
    pub next_count: usize,
    pub next_difficulty: String,
}

impl QuizWidgetState {
    pub fn new(deck: QuizDeck) -> Self {
        let len = deck.questions.len();
        let next_topic = deck.topic.clone();
        let next_difficulty = if deck.difficulty.is_empty() {
            "Orta".to_string()
        } else {
            deck.difficulty.clone()
        };
        Self {
            deck,
            current: 0,
            answers: vec![None; len],
            submitted: vec![false; len],
            hint_shown: vec![false; len],
            reveal_progress: 1.0,
            timer_seconds_left: None,
            timer_running: false,
            finished: false,
            next_topic,
            next_count: len.clamp(3, 15),
            next_difficulty,
        }
    }

    pub fn score(&self) -> (usize, usize) {
        let total = self.deck.questions.len();
        let correct = self
            .deck
            .questions
            .iter()
            .enumerate()
            .filter(|(i, q)| {
                self.submitted.get(*i).copied().unwrap_or(false)
                    && self.answers.get(*i).copied().flatten() == Some(q.correct_index)
            })
            .count();
        (correct, total)
    }
}

#[derive(Debug, Clone)]
pub struct FlashcardWidgetState {
    pub deck: FlashcardDeck,
    pub current: usize,
    pub flipped: bool,
    pub known: Vec<Option<bool>>,
}

impl FlashcardWidgetState {
    pub fn new(deck: FlashcardDeck) -> Self {
        let len = deck.cards.len();
        Self {
            deck,
            current: 0,
            flipped: false,
            known: vec![None; len],
        }
    }
}

#[derive(Debug, Clone)]
pub struct ChecklistWidgetState {
    pub deck: ChecklistDeck,
}

impl ChecklistWidgetState {
    pub fn new(deck: ChecklistDeck) -> Self {
        Self { deck }
    }
}

#[derive(Debug, Clone)]
pub struct MindmapWidgetState {
    pub deck: MindmapDeck,
    pub expanded: Vec<bool>,
}

impl MindmapWidgetState {
    pub fn new(deck: MindmapDeck) -> Self {
        let len = deck.branches.len();
        let expanded = (0..len).map(|i| i < 2).collect();
        Self { deck, expanded }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StudyBuilderMode {
    Quiz,
    Flashcards,
    Checklist,
    Mindmap,
}

#[derive(Debug, Clone)]
pub struct StudyBuilderDraft {
    pub open: bool,
    pub mode: StudyBuilderMode,
    pub topic: String,
    pub count: usize,
    pub difficulty: String,
}

impl Default for StudyBuilderDraft {
    fn default() -> Self {
        Self {
            open: false,
            mode: StudyBuilderMode::Quiz,
            topic: String::new(),
            count: 5,
            difficulty: "Orta".to_string(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstalledModel {
    pub id: String,
    pub label: String,
    pub path: String,
    pub size_bytes: u64,
    pub is_remote: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UsagePeriod {
    Live,
    Day,
    Week,
    Month,
    All,
}

#[derive(Debug, Clone, Default)]
pub struct PendingToolCall {
    pub id: String,
    pub name: String,
    pub arguments: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanStep {
    pub title: String,
    pub state: String,
}

#[derive(Debug, Clone)]
pub struct ToolRoundOutcome {
    pub assistant_calls: Vec<serde_json::Value>,
    pub tool_msgs: Vec<serde_json::Value>,
    pub items: Vec<ActivityEntry>,
    pub opened_file: Option<(String, String)>,
    pub plan_steps: Option<Vec<PlanStep>>,
    pub checkpoint: Option<WorkspaceCheckpoint>,
}

#[derive(Debug, Clone, Default)]
pub struct TerminalEntry {
    pub cwd: String,
    pub command: String,
    pub output: String,
}

#[derive(Debug, Clone)]
pub struct McpDraft {
    pub name: String,
    pub transport: String,
    pub endpoint: String,
    pub args: String,
}

impl Default for McpDraft {
    fn default() -> Self {
        Self {
            name: String::new(),
            transport: "stdio".to_string(),
            endpoint: String::new(),
            args: String::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct TeamDraft {
    pub name: String,
    pub role: String,
    pub provider: String,
    pub remote_server: String,
    pub api_model: String,
    pub api_env: String,
    pub api_url: String,
    pub instructions: String,
}

impl Default for TeamDraft {
    fn default() -> Self {
        Self {
            name: String::new(),
            role: String::new(),
            provider: "local".to_string(),
            remote_server: String::new(),
            api_model: String::new(),
            api_env: String::new(),
            api_url: String::new(),
            instructions: String::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SideTab {
    Home,
    Review,
    Files,
    Terminal,
    Tasks,
    Notebook,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsSection {
    General,
    Models,
    Connections,
    Team,
    Usage,
    About,
    Guide,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GeneralSubTab {
    Basic,
    MemorySpeed,
    RemoteGpu,
    Magnitude,
    PrivacyPrompt,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuideSubTab {
    GettingStarted,
    RemoteColab,
    Magnitude,
    ModelsMemory,
    TeamsTools,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionsSubTab {
    Installed,
    Library,
    Skills,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelsViewMode {
    Families,
    Variants,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelsFilter {
    All,
    Installed,
    Uncensored,
    Coding,
    Thinking,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelsSort {
    Recommended,
    MostCapable,
    Smallest,
    NameAZ,
}

#[derive(Debug, Clone)]
pub struct ModelFamilyGroup {
    #[allow(dead_code)]
    pub family_key: String,
    pub title: String,
    pub brand: String,
    pub params_b: Option<f64>,
    #[allow(dead_code)]
    pub category: String,
    pub variants: Vec<CatalogModel>,
    pub default_variant_index: usize,
}

#[derive(Debug, Clone, Default)]
pub struct RemoteServerDraft {
    pub snippet_input: String,
    pub label: String,
    pub base_url: String,
    pub model: String,
    pub api_key_env: String,
    pub session_key: String,
    pub agent: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)]
pub enum ActivityKind {
    FileRead,
    FileEdit,
    FileCreate,
    Command,
    Thinking,
    Tool,
    Web,
    Info,
}

#[derive(Debug, Clone)]
pub struct ActivityEntry {
    pub kind: ActivityKind,
    pub label: String,
    pub target: String,
    pub line_range: Option<String>,
    pub added: Option<usize>,
    pub removed: Option<usize>,
    pub detail: String,
    pub expanded: bool,
    pub done: bool,
}

#[derive(Debug, Clone)]
pub struct ActivityGroup {
    pub title: String,
    pub expanded: bool,
    pub items: Vec<ActivityEntry>,
}

#[derive(Debug, Clone)]
pub struct UiMessage {
    pub role: String,
    pub content: String,
    pub reasoning: String,
    pub reasoning_expanded: bool,
    pub activity_root_expanded: bool,
    pub activity_elapsed_s: f32,
    pub activity_groups: Vec<ActivityGroup>,
    pub plan_steps: Vec<PlanStep>,
    pub quiz: Option<QuizWidgetState>,
    pub flashcards: Option<FlashcardWidgetState>,
    pub checklist: Option<ChecklistWidgetState>,
    pub mindmap: Option<MindmapWidgetState>,
    pub markdown_items: Vec<markdown::Item>,
    pub pinned: bool,
}

impl UiMessage {
    pub fn user(content: impl Into<String>) -> Self {
        let text = content.into();
        let items = markdown::parse(&text).collect();
        Self {
            role: "user".to_string(),
            content: text,
            reasoning: String::new(),
            reasoning_expanded: false,
            activity_root_expanded: false,
            activity_elapsed_s: 0.0,
            activity_groups: Vec::new(),
            plan_steps: Vec::new(),
            quiz: None,
            flashcards: None,
            checklist: None,
            mindmap: None,
            markdown_items: items,
            pinned: false,
        }
    }

    pub fn assistant(content: impl Into<String>, reasoning: impl Into<String>) -> Self {
        let text = content.into();
        let extracted = extract_interactive_widgets(&text);
        let items = markdown::parse(&extracted.clean_markdown).collect();
        Self {
            role: "assistant".to_string(),
            content: text,
            reasoning: reasoning.into(),
            reasoning_expanded: false,
            activity_root_expanded: false,
            activity_elapsed_s: 0.0,
            activity_groups: Vec::new(),
            plan_steps: Vec::new(),
            quiz: extracted.quiz.map(QuizWidgetState::new),
            flashcards: extracted.flashcards.map(FlashcardWidgetState::new),
            checklist: extracted.checklist.map(ChecklistWidgetState::new),
            mindmap: extracted.mindmap.map(MindmapWidgetState::new),
            markdown_items: items,
            pinned: false,
        }
    }

    pub fn reparse(&mut self) {
        let extracted = extract_interactive_widgets(&self.content);
        self.markdown_items = markdown::parse(&extracted.clean_markdown).collect();
        if self.quiz.is_none() {
            self.quiz = extracted.quiz.map(QuizWidgetState::new);
        }
        if self.flashcards.is_none() {
            self.flashcards = extracted.flashcards.map(FlashcardWidgetState::new);
        }
        if self.checklist.is_none() {
            self.checklist = extracted.checklist.map(ChecklistWidgetState::new);
        }
        if self.mindmap.is_none() {
            self.mindmap = extracted.mindmap.map(MindmapWidgetState::new);
        }
    }
}

#[derive(Debug, Clone)]
pub struct ActiveLocalDownload {
    pub model_id: String,
    pub name: String,
    pub phase_label: String,
    pub done_bytes: u64,
    pub total_bytes: u64,
    pub part_index: usize,
    pub part_count: usize,
    pub speed_mb_s: f64,
    pub eta_secs: Option<u64>,
}

#[derive(Debug, Clone)]
pub enum Message {
    // Sidebar / Chats / Projects
    NewChat,
    SelectChat(String),
    DeleteChat(String),
    ChatSearchChanged(String),
    ToggleProjectsExpanded,
    ToggleAddProject,
    ProjectPathDraftChanged(String),
    AddProjectConfirm,
    SelectProject(Option<String>),

    // Window chrome controls
    WindowDrag,
    WindowMinimize,
    WindowToggleMaximize,
    WindowClose,

    // Topbar overlays
    DismissPopovers,
    Noop,
    ToggleModelPicker,
    #[allow(dead_code)]
    ModelPickerSearchChanged(String),
    SelectInstalledModel(String),
    SelectRemoteServer(String),
    SelectQuickModel(String),
    ToggleOverview,
    ToggleSidePane,

    // Chat / Composer / Slash
    #[allow(dead_code)]
    InputChanged(String),
    EditorAction(text_editor::Action),
    SelectSlash(String),
    UseStarterPrompt(String),
    ToggleComposerMenu,
    ToggleProjectPicker,
    TogglePlan,
    ToggleDeepThinking,
    ToggleTools,
    ToggleWebSearch,
    SetWebSearchProvider(String),
    SetWebSearchApiKeyEnv(String),
    SetSearxngUrl(String),
    SetWebResearchPages(u32),
    WebSearchCompleted {
        prompt: String,
        result: Result<Vec<kayriva_core::WebSearchResult>, String>,
        pages: Vec<(String, Result<String, String>)>,
    },
    ToggleAddAttachment,
    AttachmentPathDraftChanged(String),
    AttachFileConfirm,
    RemoveAttachment(String),
    OpenImageViewer(String),
    CloseImageViewer,
    ImageViewerZoom(f32),
    SendPrompt,
    StopStreaming,
    ContinueLastResponse,
    StreamChunk(Result<SseEvent, String>),
    ToggleReasoning(usize),
    ToggleActivityRoot(usize),
    ToggleActivityGroup(usize, usize),
    ToggleActivityItem(usize, usize, usize),
    CopyMessage(usize),
    ForkFromMessage(usize),
    RegenerateFrom(usize),
    ChatScrolled(f32),
    ScrollToBottom,
    OpenLink(markdown::Uri),

    // SidePane
    SelectSideTab(SideTab),
    RefreshDiff,
    DiffLoaded(Result<DiffSummary, String>),
    FileSearchChanged(String),
    OpenWorkspaceFile(String),
    FileLoaded(Result<(String, String), String>),
    TerminalInputChanged(String),
    RunTerminalCommand,
    ClearTerminal,
    TasksRefreshed(Vec<TaskSnapshot>),
    CancelTask(String),

    // Settings overlay
    OpenSettings(SettingsSection),
    CloseSettings,
    DismissNotice,
    SelectGeneralSubTab(GeneralSubTab),
    SelectGuideSubTab(GuideSubTab),
    SaveSettings,
    SetLanguage(String),
    SetBackend(String),
    SetAcceleration(String),
    SetKvCache(String),
    SetMemoryProfile(String),
    SetContext(u32),
    SetMaxTokens(u32),
    SetTemperature(f64),
    SetRamBudget(f64),
    SetVramBudget(f64),
    SetGpuLayers(i32),
    SetThreads(u32),
    SetTaskRounds(u32),
    SetTaskMinutes(u32),
    SetModelResidency(String),
    SetApprovalMode(String),
    SetReplyDisplay(String),
    MmprojPathChanged(String),
    ToggleTransformersEnabled,
    SetUsagePeriod(UsagePeriod),
    RefreshUsage,
    RefreshHardware,
    RemoteHardwareLoaded(Result<HardwareProfile, String>),
    ToggleCheckUpdates,
    ToggleAutoInstallUpdates,
    CheckUpdatesNow,
    UpdateCheckCompleted(Result<kayriva_core::UpdateCheckOutcome, String>),
    DownloadUpdateNow,
    ApplyUpdateNow,
    UpdateDownloadCompleted(Result<(String, bool), String>),
    OpenUpdatesFolder,
    ToggleOffline,
    #[allow(dead_code)]
    SystemPromptChanged(String),
    SystemPromptEditorAction(text_editor::Action),
    ToggleSkill(String),
    SetTeamMode(String),
    SetTeamParallelism(u32),

    // Remote GPU / Magnitude toggles & CRUD
    ToggleRemoteEnabled,
    ToggleMagnitudeEnabled,
    MagnitudeUrlChanged(String),
    MagnitudeModelChanged(String),
    ToggleAddRemoteServer,
    DraftSnippetChanged(String),
    ApplyColabSnippet,
    DraftLabelChanged(String),
    DraftBaseUrlChanged(String),
    DraftModelChanged(String),
    DraftApiKeyEnvChanged(String),
    DraftSessionKeyChanged(String),
    SaveRemoteServerDraft,
    DeleteRemoteServer(String),
    TestRemoteServer(String),
    ScanRemoteModels(String),
    RemoteModelsScanned(Result<Vec<InstalledModel>, String>),
    OpenColabFolder,
    CopyColabPath,
    RemoteActionResult(Result<String, String>),
    LoadRemoteModel,
    UnloadRemoteModel,
    SetEngineInstallBackend(String),
    InstallLocalEngine,
    CheckLocalEngine,
    LocalEngineInstallResult(Result<String, String>),
    LoadLocalModel,
    UnloadLocalModel,
    LocalEngineStarted(Result<kayriva_core::LocalEngineHandle, String>),

    // Models catalog page
    ModelsSearchChanged(String),
    SetModelsFilter(ModelsFilter),
    SetModelsViewMode(ModelsViewMode),
    SetModelsSort(ModelsSort),
    ToggleModelsAdvanced,
    SetModelsBrand(String),
    SetModelsMaxGb(Option<f64>),
    SetModelsTaskFilter(String),
    ResetModelsFilters,
    SelectFamilyVariant(String, usize),
    SetDownloadTarget(String),
    StartRemoteDownload(String),
    CancelLocalDownload,
    LocalDownloadProgress(ActiveLocalDownload),
    DownloadLogLine(String),
    ToggleDownloadLogDrawer,
    ClearDownloadLog,
    LocalModelDownloadCompleted(Result<String, String>),
    HfSyncRepoChanged(String),
    SyncHfCatalog,
    HfCatalogSynced(Result<Vec<kayriva_core::CatalogModel>, String>),
    DeleteInstalledModel(String),
    ToggleAddLocalModel,
    LocalModelPathChanged(String),
    ConfirmAddLocalModel,

    // MCP & Extension Library CRUD
    SelectConnectionsSubTab(ConnectionsSubTab),
    ExtensionSearchChanged(String),
    ExtensionCategoryChanged(String),
    InstallExtension(String),
    FetchMcpRegistry,
    McpRegistryLoaded(Result<Vec<ExtensionEntry>, String>),
    ImportLocalMcpConfigs,
    RefreshSkills,
    SkillSearchChanged(String),
    ToggleAddMcp,
    McpDraftName(String),
    McpDraftTransport(String),
    McpDraftEndpoint(String),
    McpDraftArgs(String),
    SaveMcpServerDraft,
    ToggleMcpServer(usize),
    TestMcpServer(usize),
    RemoveMcpServer(usize),

    // Agentic tool approval, async execution & trust filters
    ToolRoundCompleted(ToolRoundOutcome),
    ApproveToolRound,
    RejectToolRound,
    ToggleOnlyTrustedExtensions,
    ToggleOnlyTrustedSkills,

    // Focus Pomodoro timer & Anki export/import & Study Sheet
    ToggleFocusTimer,
    ResetFocusTimer,
    ExportAnkiTsv,
    ImportAnkiTsv,
    ExportStudySheet,

    // Command palette, prompt templates & git worktree isolation
    ToggleCommandPalette,
    CommandPaletteQueryChanged(String),
    PaletteSelect(Box<Message>),
    SaveComposerAsPromptTemplate,
    InsertPromptTemplate(String),
    DeletePromptTemplate(String),
    CreateSwarmWorktree,
    CleanupSwarmWorktree,
    ExportWorktreePatch,
    SourceImportedToNotebook(Result<(String, String), String>),
    SelectMention(String),
    TogglePinMessage(usize),
    ExportChatMarkdown,
    ExportChatHtml,
    NotebookFilterChanged(String),

    // Gemini-style center Notebooks & auto-sectioned Studio
    ToggleNotebooksExpanded,
    ToggleAddNotebook,
    NotebookTitleDraftChanged(String),
    SelectNotebookPreset(String),
    NotebookInitialNoteChanged(String),
    StartRenameNotebook,
    RenameNotebookDraftChanged(String),
    ConfirmRenameNotebook,
    CancelRenameNotebook,
    CreateNotebookConfirm,
    SelectNotebook(String),
    DeleteNotebook(String),
    ExitNotebookMode,
    ToggleAddNotebookSource,
    NotebookSourceTitleChanged(String),
    NotebookSourceBodyChanged(String),
    NotebookSourcePathChanged(String),
    AddNotebookManualSection,
    ImportPathToNotebookSection,
    NotebookSourceFileLoaded(Result<(String, String), String>),
    ToggleNotebookSectionSelect(String),
    ToggleNotebookSectionExpand(String),
    ClearNotebookSectionSelection,
    DeleteNotebookSection(String),
    SaveMessageAsNotebookSection(usize),
    GenerateFromNotebookSection {
        section_id: Option<String>,
        mode: StudyBuilderMode,
    },

    // Checkpoints, SM-2 spaced repetition, source ingestion, quiz timer
    QuizToggleTimer(usize),
    QuizTimerTick,
    RestoreCheckpoint(String),
    ImportOpenedFileToNotebook,
    StartDueSrsReview,

    // Mindmap, Quiz Hint, Flashcard Shuffle, Notebook grounding & Swarm subagents
    QuizToggleHint(usize),
    FlashcardShuffle(usize),
    MindmapToggleBranch(usize, usize),
    MindmapAskBranch(usize, usize),
    ToggleNotebookContext,
    SwarmRoundCompleted(Vec<SubagentResult>),

    // Notifications, guided learning, workflow modes & Study Notebook
    ToggleDesktopNotifications(bool),
    ToggleGuidedLearning,
    ClearWorkflowMode,
    NotebookEditorAction(text_editor::Action),
    ToggleNotebookEdit,
    SaveNotebook,
    #[allow(dead_code)]
    SaveMessageToNotebook(usize),
    SaveQuizWrongToNotebook(usize),
    GenerateQuizFromNotebook,
    GenerateFlashcardsFromNotebook,

    // Interactive study widgets (Quiz, Flashcards, Checklist)
    AnimTick,
    QuizSelectOption(usize, usize),
    QuizSubmit(usize),
    QuizPrev(usize),
    QuizNext(usize),
    QuizFinish(usize),
    QuizRetryAll(usize),
    QuizRetryWrong(usize),
    QuizNextTopicChanged(usize, String),
    QuizNextCountChanged(usize, usize),
    QuizNextDifficultyChanged(usize, String),
    QuizRequestNew(usize),
    FlashcardPrev(usize),
    FlashcardNext(usize),
    FlashcardFlip(usize),
    FlashcardMark(usize, bool),
    ChecklistToggle(usize, usize),
    ChecklistAskRemaining(usize),
    ToggleStudyBuilder(Option<StudyBuilderMode>),
    StudyBuilderTopicChanged(String),
    StudyBuilderCountChanged(usize),
    StudyBuilderDifficultyChanged(String),
    SubmitStudyBuilder,

    // SidePane File creation & inline editing
    ToggleNewFile,
    NewFilePathChanged(String),
    ConfirmCreateFile,
    ToggleEditFile,
    FileEditorAction(text_editor::Action),
    SaveOpenedFile,

    // Team profile CRUD & collaboration
    ToggleTeamProfileEditor,
    NewTeamProfile,
    TeamDraftName(String),
    TeamDraftRole(String),
    TeamDraftProvider(String),
    TeamDraftRemoteServer(String),
    TeamDraftApiModel(String),
    TeamDraftApiEnv(String),
    TeamDraftApiUrl(String),
    TeamDraftInstructions(String),
    SelectTeamProfile(usize),
    SaveTeamProfile,
    RemoveTeamProfile(usize),
    ToggleTeamMember(String),
    ToggleTeamBridge,
    CopyTeamBridgeSnippet,
}

pub const DEFAULT_SKILLS: &[(&str, &str)] = &[
    ("research", "Araştırma · Birincil kaynakları karşılaştır ve doğrulanmış bilgiyi ayır"),
    ("documents", "Belgeler · Açıklamalar, örnekler ve kaynaklarla düzenli raporlar"),
    ("code-review", "Kod inceleme · Doğruluk, gerileme ve eksik durumları kontrol et"),
    ("planning", "Planlama · Kapsamlı işleri doğrulanabilir adımlara ayır"),
    ("ui-design", "Arayüz tasarımı · Hiyerarşi, boşluk, tipografi ve kontrast"),
    ("data-analysis", "Veri analizi · Tablo/CSV inceleme, birim ve hesap doğrulama"),
    ("debugging", "Hata ayıklama · Kanıt temelli kök neden ve odaklı düzeltme"),
    ("writing", "Yazım · Anlamı koruyarak net metin yazma ve düzenleme"),
];

pub fn family_key_for_model(m: &CatalogModel) -> String {
    if !m.repo.trim().is_empty() {
        let mut key = m.repo.trim().to_lowercase();
        for suffix in ["-i1-gguf", "-imatrix-gguf", "-gguf", "-i1"] {
            if let Some(stripped) = key.strip_suffix(suffix) {
                key = stripped.to_string();
                break;
            }
        }
        return key;
    }
    let mut base = m.name.to_lowercase();
    if let Some(pos) = base.rfind('(') {
        base.truncate(pos);
    }
    base.trim().to_string()
}

pub fn family_title_for_model(m: &CatalogModel) -> String {
    let mut title = m.name.clone();
    if !m.quant.is_empty() {
        let suffix = format!(" ({})", m.quant);
        if title.ends_with(&suffix) {
            title.truncate(title.len() - suffix.len());
        } else if let Some(pos) = title.find(&format!(" {}", m.quant)) {
            title.truncate(pos);
        }
    }
    title.trim().to_string()
}

fn matches_filter(m: &CatalogModel, filter: ModelsFilter) -> bool {
    match filter {
        ModelsFilter::All | ModelsFilter::Installed => true,
        ModelsFilter::Uncensored => {
            let cat = m.category.to_lowercase();
            let name = m.name.to_lowercase();
            cat.contains("uncensored")
                || cat.contains("abliterated")
                || name.contains("uncensored")
                || name.contains("abliterated")
        }
        ModelsFilter::Coding => {
            m.category.to_lowercase().contains("cod")
                || m.name.to_lowercase().contains("code")
                || m.capabilities.iter().any(|c| c.to_lowercase().contains("cod"))
        }
        ModelsFilter::Thinking => {
            m.category.to_lowercase().contains("think")
                || m.category.to_lowercase().contains("reason")
                || m.name.to_lowercase().contains("think")
                || m.name.to_lowercase().contains("r1")
                || m.capabilities
                    .iter()
                    .any(|c| c.to_lowercase().contains("reason") || c.to_lowercase().contains("think"))
        }
    }
}

fn pick_balanced_variant(variants: &[CatalogModel]) -> usize {
    for target in ["Q4_K_M", "Q5_K_M", "Q6_K", "IQ4_XS", "Q4_K_S"] {
        if let Some(idx) = variants
            .iter()
            .position(|v| v.quant.to_ascii_uppercase().contains(target))
        {
            return idx;
        }
    }
    variants.len() / 2
}

pub fn group_and_sort_catalog(
    models: &[CatalogModel],
    query: &str,
    filter: ModelsFilter,
    sort: ModelsSort,
) -> Vec<ModelFamilyGroup> {
    let q = query.trim().to_lowercase();
    let mut map: BTreeMap<String, Vec<CatalogModel>> = BTreeMap::new();

    for m in models {
        if !matches_filter(m, filter) {
            continue;
        }
        if !q.is_empty() {
            let hay = format!("{} {} {} {}", m.name, m.brand, m.repo, m.quant).to_lowercase();
            if !hay.contains(&q) {
                continue;
            }
        }
        map.entry(family_key_for_model(m))
            .or_default()
            .push(m.clone());
    }

    let mut groups: Vec<ModelFamilyGroup> = map
        .into_iter()
        .map(|(key, mut variants)| {
            variants.sort_by(|a, b| {
                a.approx_gb
                    .partial_cmp(&b.approx_gb)
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
            let default_variant_index = pick_balanced_variant(&variants);
            let first = &variants[default_variant_index];
            let title = family_title_for_model(first);
            let brand = first.brand.clone();
            let params_b = variants.iter().filter_map(|v| v.params_b).fold(None, |acc: Option<f64>, p| {
                Some(acc.map_or(p, |cur| cur.max(p)))
            });
            let category = first.category.clone();
            ModelFamilyGroup {
                family_key: key,
                title,
                brand,
                params_b,
                category,
                variants,
                default_variant_index,
            }
        })
        .collect();

    match sort {
        ModelsSort::Recommended => {
            groups.sort_by(|a, b| {
                let pa = a.params_b.unwrap_or(0.0);
                let pb = b.params_b.unwrap_or(0.0);
                pb.partial_cmp(&pa)
                    .unwrap_or(std::cmp::Ordering::Equal)
                    .then_with(|| a.title.cmp(&b.title))
            });
        }
        ModelsSort::MostCapable => {
            groups.sort_by(|a, b| {
                let pa = a.params_b.unwrap_or(0.0);
                let pb = b.params_b.unwrap_or(0.0);
                pb.partial_cmp(&pa).unwrap_or(std::cmp::Ordering::Equal)
            });
        }
        ModelsSort::Smallest => {
            groups.sort_by(|a, b| {
                let sa = a.variants.first().map(|v| v.approx_gb).unwrap_or(0.0);
                let sb = b.variants.first().map(|v| v.approx_gb).unwrap_or(0.0);
                sa.partial_cmp(&sb).unwrap_or(std::cmp::Ordering::Equal)
            });
        }
        ModelsSort::NameAZ => {
            groups.sort_by(|a, b| a.title.to_lowercase().cmp(&b.title.to_lowercase()));
        }
    }

    groups
}
