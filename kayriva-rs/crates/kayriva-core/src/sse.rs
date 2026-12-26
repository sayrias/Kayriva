use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SseEvent {
    Content(String),
    Reasoning(String),
    ToolCallDelta {
        index: usize,
        id: Option<String>,
        name: Option<String>,
        arguments_delta: Option<String>,
    },
    Usage {
        prompt_tokens: u64,
        completion_tokens: u64,
    },
    Done,
}

/// Incremental OpenAI-compatible Server-Sent Events parser.
#[derive(Default)]
pub struct SseParser {
    buffer: String,
    data_lines: Vec<String>,
}

impl SseParser {
    pub fn new() -> Self {
        Self::default()
    }

    /// Feed a raw UTF-8 chunk and return any complete events extracted.
    pub fn feed(&mut self, chunk: &str) -> Vec<SseEvent> {
        self.buffer.push_str(chunk);
        let mut events = Vec::new();
        while let Some(pos) = self.buffer.find('\n') {
            let line = self.buffer[..pos].trim_end_matches('\r').to_string();
            self.buffer.drain(..=pos);
            if line.is_empty() {
                if !self.data_lines.is_empty() {
                    let payload = self.data_lines.join("\n");
                    self.data_lines.clear();
                    events.extend(Self::parse_payload(&payload));
                }
            } else if let Some(rest) = line.strip_prefix("data:") {
                self.data_lines.push(rest.trim_start().to_string());
            }
        }
        events
    }

    pub fn finish(&mut self) -> Vec<SseEvent> {
        if !self.buffer.is_empty() {
            let tail = std::mem::take(&mut self.buffer);
            let line = tail.trim_end_matches('\r');
            if let Some(rest) = line.strip_prefix("data:") {
                self.data_lines.push(rest.trim_start().to_string());
            }
        }
        if self.data_lines.is_empty() {
            return Vec::new();
        }
        let payload = self.data_lines.join("\n");
        self.data_lines.clear();
        Self::parse_payload(&payload)
    }

    fn parse_payload(payload: &str) -> Vec<SseEvent> {
        if payload == "[DONE]" {
            return vec![SseEvent::Done];
        }
        let Ok(value) = serde_json::from_str::<Value>(payload) else {
            return Vec::new();
        };
        let mut out = Vec::new();
        if let Some(choices) = value.get("choices").and_then(Value::as_array) {
            if let Some(delta) = choices.first().and_then(|c| c.get("delta")) {
                if let Some(r) = delta
                    .get("reasoning_content")
                    .or_else(|| delta.get("reasoning"))
                    .and_then(Value::as_str)
                {
                    if !r.is_empty() {
                        out.push(SseEvent::Reasoning(r.to_string()));
                    }
                }
                if let Some(c) = delta.get("content").and_then(Value::as_str) {
                    if !c.is_empty() {
                        out.push(SseEvent::Content(c.to_string()));
                    }
                }
                if let Some(calls) = delta.get("tool_calls").and_then(Value::as_array) {
                    for tc in calls {
                        let idx = tc.get("index").and_then(Value::as_u64).unwrap_or(0) as usize;
                        let id = tc.get("id").and_then(Value::as_str).map(str::to_string);
                        let fn_obj = tc.get("function");
                        let name = fn_obj
                            .and_then(|f| f.get("name"))
                            .and_then(Value::as_str)
                            .map(str::to_string);
                        let arguments_delta = fn_obj
                            .and_then(|f| f.get("arguments"))
                            .and_then(Value::as_str)
                            .map(str::to_string);
                        out.push(SseEvent::ToolCallDelta {
                            index: idx,
                            id,
                            name,
                            arguments_delta,
                        });
                    }
                }
            }
        }
        if let Some(usage) = value.get("usage") {
            let prompt_tokens = usage.get("prompt_tokens").and_then(Value::as_u64).unwrap_or(0);
            let completion_tokens = usage
                .get("completion_tokens")
                .and_then(Value::as_u64)
                .unwrap_or(0);
            if prompt_tokens > 0 || completion_tokens > 0 {
                out.push(SseEvent::Usage {
                    prompt_tokens,
                    completion_tokens,
                });
            }
        }
        out
    }
}
