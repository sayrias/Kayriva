use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SlashKind {
    Builtin,
    Skill,
    McpServer,
    McpTool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CascadeOption {
    pub value: String,
    pub label: String,
    #[serde(default)]
    pub hint: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CascadeStep {
    pub param: String,
    pub title: String,
    /// Optional MCP tool name used to populate choices dynamically (e.g. `list_projects`, `list_conversations`).
    #[serde(default)]
    pub resolver_tool: String,
    /// Optional previous parameter name forwarded to the resolver (e.g. `project`).
    #[serde(default)]
    pub depends_on: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SlashItem {
    pub trigger: String,
    pub label: String,
    pub description: String,
    pub kind: SlashKind,
    #[serde(default)]
    pub server: Option<String>,
    #[serde(default)]
    pub cascade: Vec<CascadeStep>,
}

/// Universal `/` command registry supporting cascading Skills & MCP selectors
/// (e.g. `/mmbridge` -> `list_projects` -> `list_conversations(project)` -> `list_targets`).
#[derive(Default)]
pub struct SlashRegistry {
    items: Vec<SlashItem>,
}

impl SlashRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, item: SlashItem) {
        self.items.push(item);
    }

    pub fn search(&self, query: &str) -> Vec<&SlashItem> {
        let q = query.trim().trim_start_matches('/').to_ascii_lowercase();
        if q.is_empty() {
            return self.items.iter().collect();
        }
        self.items
            .iter()
            .filter(|item| {
                item.trigger.to_ascii_lowercase().contains(&q)
                    || item.label.to_ascii_lowercase().contains(&q)
                    || item.description.to_ascii_lowercase().contains(&q)
            })
            .collect()
    }

    pub fn with_mmbridge_defaults() -> Self {
        let mut reg = Self::new();
        reg.register(SlashItem {
            trigger: "/project".to_string(),
            label: "Proje / Sohbet seç".to_string(),
            description: "Çoklu Model (mmbridge) proje ve sohbet seçicisi".to_string(),
            kind: SlashKind::McpTool,
            server: Some("mmbridge".to_string()),
            cascade: vec![
                CascadeStep {
                    param: "project".to_string(),
                    title: "Proje seç".to_string(),
                    resolver_tool: "list_projects".to_string(),
                    depends_on: None,
                },
                CascadeStep {
                    param: "conversation_id".to_string(),
                    title: "Sohbet seç".to_string(),
                    resolver_tool: "list_conversations".to_string(),
                    depends_on: Some("project".to_string()),
                },
                CascadeStep {
                    param: "target".to_string(),
                    title: "Model seç".to_string(),
                    resolver_tool: "list_targets".to_string(),
                    depends_on: None,
                },
            ],
        });
        reg
    }

    pub fn format_invocation(item: &SlashItem, params: &HashMap<String, String>) -> String {
        if params.is_empty() {
            return item.trigger.clone();
        }
        let mut parts: Vec<String> = params
            .iter()
            .map(|(k, v)| format!("{k}=\"{v}\""))
            .collect();
        parts.sort();
        format!("{} {}", item.trigger, parts.join(" "))
    }
}
