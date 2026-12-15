use handsfree_protocol::{
    DriverRequest, Modifier, MouseButton, ScreenSnapshot, ScreenshotResult, ScrollDirection,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::Path;
use std::process::Command;
use std::time::{Duration, Instant};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ModelPreset {
    Ollama,
    LmStudio,
    LlamaCpp,
    OpenRouter,
    OpenAi,
    Custom,
}

impl ModelPreset {
    pub const ALL: [Self; 6] = [
        Self::Ollama,
        Self::LmStudio,
        Self::LlamaCpp,
        Self::OpenRouter,
        Self::OpenAi,
        Self::Custom,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Ollama => "Ollama (local)",
            Self::LmStudio => "LM Studio (local)",
            Self::LlamaCpp => "llama.cpp server (local)",
            Self::OpenRouter => "OpenRouter",
            Self::OpenAi => "OpenAI",
            Self::Custom => "Custom OpenAI-compatible",
        }
    }

    pub fn default_base_url(self) -> &'static str {
        match self {
            Self::Ollama => "http://127.0.0.1:11434/v1",
            Self::LmStudio => "http://127.0.0.1:1234/v1",
            Self::LlamaCpp => "http://127.0.0.1:8080/v1",
            Self::OpenRouter => "https://openrouter.ai/api/v1",
            Self::OpenAi => "https://api.openai.com/v1",
            Self::Custom => "http://127.0.0.1:8000/v1",
        }
    }

    pub fn suggested_models(self) -> &'static [&'static str] {
        match self {
            Self::Ollama => &["qwen2.5vl:7b", "gemma3:4b", "llama3.2:latest"],
            Self::LmStudio => &["qwen2.5-vl-7b-instruct", "gemma-3-4b-it"],
            Self::LlamaCpp => &["local-model"],
            Self::OpenRouter => &[
                "openai/gpt-4o-mini",
                "google/gemini-2.5-flash",
                "qwen/qwen2.5-vl-72b-instruct",
            ],
            Self::OpenAi => &["gpt-4o-mini", "gpt-4o", "gpt-4.1-mini"],
            Self::Custom => &[],
        }
    }

    pub fn needs_api_key(self) -> bool {
        matches!(self, Self::OpenRouter | Self::OpenAi)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelConfig {
    pub preset: ModelPreset,
    pub base_url: String,
    pub model: String,
    pub api_key: String,
    pub send_screenshot: bool,
}

impl Default for ModelConfig {
    fn default() -> Self {
        Self {
            preset: ModelPreset::Ollama,
            base_url: ModelPreset::Ollama.default_base_url().to_string(),
            model: "qwen2.5vl:7b".to_string(),
            api_key: String::new(),
            send_screenshot: true,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SttMode {
    WhisperHttp,
    LocalCli,
    OpenAiApi,
}

impl SttMode {
    pub const ALL: [Self; 3] = [Self::WhisperHttp, Self::LocalCli, Self::OpenAiApi];

    pub fn label(self) -> &'static str {
        match self {
            Self::WhisperHttp => "Local Whisper HTTP server",
            Self::LocalCli => "Local STT CLI (whisper-cli / transcribe-cli)",
            Self::OpenAiApi => "OpenAI-compatible /audio/transcriptions",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SttConfig {
    pub mode: SttMode,
    pub endpoint: String,
    pub cli_command: String,
    pub model: String,
    pub api_key: String,
}

impl Default for SttConfig {
    fn default() -> Self {
        Self {
            mode: SttMode::WhisperHttp,
            endpoint: "http://127.0.0.1:8080/inference".to_string(),
            cli_command: "whisper-cli".to_string(),
            model: "whisper-1".to_string(),
            api_key: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BrainError(pub String);

impl std::fmt::Display for BrainError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for BrainError {}

fn http_agent(timeout_secs: u64) -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(3))
        .timeout(Duration::from_secs(timeout_secs))
        .build()
}

/// Fetches available model IDs from `GET <base_url>/models` (works with Ollama, LM Studio, OpenRouter, OpenAI).
pub fn list_models(cfg: &ModelConfig) -> Result<Vec<String>, BrainError> {
    let base = cfg.base_url.trim().trim_end_matches('/');
    if base.is_empty() {
        return Err(BrainError("Model base URL is empty".to_string()));
    }
    let url = format!("{base}/models");
    let mut req = http_agent(5).get(&url);
    if !cfg.api_key.trim().is_empty() {
        req = req.set("Authorization", &format!("Bearer {}", cfg.api_key.trim()));
    }
    let resp = req
        .call()
        .map_err(|e| BrainError(format!("Could not reach {url}: {e}")))?;
    let val: Value = resp
        .into_json()
        .map_err(|e| BrainError(format!("Invalid JSON from {url}: {e}")))?;
    Ok(parse_model_ids(&val))
}

pub fn parse_model_ids(val: &Value) -> Vec<String> {
    let mut out = Vec::new();
    if let Some(arr) = val.get("data").and_then(Value::as_array) {
        for item in arr {
            if let Some(id) = item.get("id").and_then(Value::as_str) {
                if !id.is_empty() && !out.iter().any(|x| x == id) {
                    out.push(id.to_string());
                }
            }
        }
    }
    out
}

/// Sends a lightweight chat check to verify the chosen model responds.
pub fn test_model(cfg: &ModelConfig) -> Result<String, BrainError> {
    let base = cfg.base_url.trim().trim_end_matches('/');
    if base.is_empty() || cfg.model.trim().is_empty() {
        return Err(BrainError("Enter both a base URL and a model name".to_string()));
    }
    let url = format!("{base}/chat/completions");
    let body = json!({
        "model": cfg.model.trim(),
        "temperature": 0,
        "max_tokens": 8,
        "messages": [{"role": "user", "content": "Reply with the single word ok."}]
    });
    let start = Instant::now();
    let mut req = http_agent(12)
        .post(&url)
        .set("Content-Type", "application/json");
    if !cfg.api_key.trim().is_empty() {
        req = req.set("Authorization", &format!("Bearer {}", cfg.api_key.trim()));
    }
    let resp = req
        .send_json(body)
        .map_err(|e| BrainError(format!("Model check failed: {e}")))?;
    let val: Value = resp
        .into_json()
        .map_err(|e| BrainError(format!("Invalid model reply: {e}")))?;
    let reply = extract_chat_text(&val).unwrap_or_else(|| "(empty)".to_string());
    Ok(format!(
        "ok — {} replied \"{}\" in {} ms",
        cfg.model.trim(),
        reply.trim(),
        start.elapsed().as_millis()
    ))
}

/// Checks whether the configured STT server or local CLI binary is reachable.
pub fn test_stt(cfg: &SttConfig) -> Result<String, BrainError> {
    match cfg.mode {
        SttMode::LocalCli => {
            let cmd = cfg.cli_command.trim();
            if cmd.is_empty() {
                return Err(BrainError("Enter a local STT command (for example whisper-cli)".to_string()));
            }
            if Path::new(cmd).is_file() {
                return Ok(format!("ok — found executable at {cmd}"));
            }
            let probe = if cfg!(target_os = "windows") { "where" } else { "which" };
            let status = Command::new(probe).arg(cmd).output();
            match status {
                Ok(out) if out.status.success() => {
                    let found = String::from_utf8_lossy(&out.stdout).trim().to_string();
                    Ok(format!("ok — found {found}"))
                }
                _ => Err(BrainError(format!("'{cmd}' was not found on PATH"))),
            }
        }
        SttMode::WhisperHttp | SttMode::OpenAiApi => {
            let endpoint = cfg.endpoint.trim();
            if endpoint.is_empty() {
                return Err(BrainError("Enter an STT endpoint URL".to_string()));
            }
            let health = endpoint
                .trim_end_matches("/inference")
                .trim_end_matches("/audio/transcriptions")
                .trim_end_matches('/');
            let mut req = http_agent(4).get(health);
            if !cfg.api_key.trim().is_empty() {
                req = req.set("Authorization", &format!("Bearer {}", cfg.api_key.trim()));
            }
            match req.call() {
                Ok(r) => Ok(format!("ok — server answered HTTP {}", r.status())),
                Err(ureq::Error::Status(code, _)) if code < 500 => {
                    Ok(format!("ok — endpoint reachable (HTTP {code})"))
                }
                Err(e) => Err(BrainError(format!("STT server unreachable: {e}"))),
            }
        }
    }
}

/// Converts a user phrase + screen snapshot into a `DriverRequest`.
///
/// First tries simple exact local commands (`scroll`, `type`, exact button label) so the skeleton
/// works out of the box even before an LLM is running; otherwise asks the configured OpenAI-compatible
/// LLM/Vision endpoint with a generic open JSON schema.
pub fn plan_action(
    phrase: &str,
    snapshot: &ScreenSnapshot,
    screenshot: Option<&ScreenshotResult>,
    cfg: &ModelConfig,
) -> Result<(DriverRequest, String), BrainError> {
    let trimmed = phrase.trim();
    if trimmed.is_empty() {
        return Err(BrainError("Command is empty".to_string()));
    }

    if let Some(simple) = simple_fallback(trimmed, snapshot) {
        return Ok((simple, "local exact match".to_string()));
    }

    let base = cfg.base_url.trim().trim_end_matches('/');
    if base.is_empty() || cfg.model.trim().is_empty() {
        return Err(BrainError(
            "No exact local match; configure a model in the Models & STT tab".to_string(),
        ));
    }

    let elements_json = serde_json::to_string(&snapshot.elements).unwrap_or_else(|_| "[]".into());
    let prompt = format!(
        "Pick one desktop action for the user request.\n\
         Return ONLY one JSON object matching one of these shapes:\n\
         {{\"op\":\"press_element\",\"snapshot\":{stamp},\"element_id\":<id>}}\n\
         {{\"op\":\"click\",\"x\":<px>,\"y\":<px>}}\n\
         {{\"op\":\"type_text\",\"text\":\"<text>\"}}\n\
         {{\"op\":\"shortcut\",\"key\":\"<key>\",\"modifiers\":[\"ctrl\"]}}\n\
         {{\"op\":\"scroll\",\"direction\":\"down\",\"amount\":3}}\n\n\
         App: {app} | Window: {window}\n\
         Elements: {elements}\n\
         Request: {req}",
        stamp = snapshot.stamp,
        app = snapshot.app,
        window = snapshot.window,
        elements = elements_json,
        req = trimmed
    );

    let user_content = if cfg.send_screenshot {
        if let Some(shot) = screenshot {
            json!([
                {"type": "text", "text": prompt},
                {"type": "image_url", "image_url": {"url": format!("data:{};base64,{}", shot.mime_type, shot.base64)}}
            ])
        } else {
            Value::String(prompt)
        }
    } else {
        Value::String(prompt)
    };

    let body = json!({
        "model": cfg.model.trim(),
        "temperature": 0,
        "max_tokens": 160,
        "messages": [{"role": "user", "content": user_content}]
    });

    let url = format!("{base}/chat/completions");
    let mut req = http_agent(20)
        .post(&url)
        .set("Content-Type", "application/json");
    if !cfg.api_key.trim().is_empty() {
        req = req.set("Authorization", &format!("Bearer {}", cfg.api_key.trim()));
    }
    let resp = req
        .send_json(body)
        .map_err(|e| BrainError(format!("Model request failed: {e}")))?;
    let val: Value = resp
        .into_json()
        .map_err(|e| BrainError(format!("Invalid model response JSON: {e}")))?;
    let text = extract_chat_text(&val)
        .ok_or_else(|| BrainError("Model returned an empty reply".to_string()))?;
    let action = parse_driver_request(&text)?;
    Ok((action, format!("model: {}", cfg.model.trim())))
}

/// Minimal exact-match helper so the skeleton is interactive with `MockDriver` before a model is attached.
pub fn simple_fallback(phrase: &str, snapshot: &ScreenSnapshot) -> Option<DriverRequest> {
    let lower = phrase.trim().to_ascii_lowercase();
    match lower.as_str() {
        "scroll down" => {
            return Some(DriverRequest::Scroll {
                direction: ScrollDirection::Down,
                amount: Some(4),
                x: None,
                y: None,
            })
        }
        "scroll up" => {
            return Some(DriverRequest::Scroll {
                direction: ScrollDirection::Up,
                amount: Some(4),
                x: None,
                y: None,
            })
        }
        "copy" => {
            return Some(DriverRequest::Shortcut {
                key: "c".to_string(),
                modifiers: vec![Modifier::Ctrl],
            })
        }
        "paste" => {
            return Some(DriverRequest::Shortcut {
                key: "v".to_string(),
                modifiers: vec![Modifier::Ctrl],
            })
        }
        _ => {}
    }

    if let Some(rest) = phrase
        .strip_prefix("type ")
        .or_else(|| phrase.strip_prefix("Type "))
    {
        if !rest.trim().is_empty() {
            return Some(DriverRequest::TypeText {
                text: rest.trim().to_string(),
                snapshot: None,
                element_id: None,
            });
        }
    }

    let target_name = lower
        .strip_prefix("click ")
        .or_else(|| lower.strip_prefix("press "))
        .unwrap_or(lower.as_str())
        .trim();

    if let Some(el) = snapshot
        .elements
        .iter()
        .find(|e| e.enabled && e.name.to_ascii_lowercase() == target_name)
    {
        return Some(DriverRequest::PressElement {
            snapshot: snapshot.stamp,
            element_id: el.id,
        });
    }

    if let Some(coords) = lower.strip_prefix("click at ") {
        let parts: Vec<&str> = coords.split(|c| c == ',' || c == ' ').filter(|s| !s.is_empty()).collect();
        if parts.len() == 2 {
            if let (Ok(x), Ok(y)) = (parts[0].parse::<f64>(), parts[1].parse::<f64>()) {
                return Some(DriverRequest::Click {
                    x,
                    y,
                    button: Some(MouseButton::Left),
                    clicks: Some(1),
                });
            }
        }
    }

    None
}

pub fn extract_chat_text(val: &Value) -> Option<String> {
    val.get("choices")?
        .as_array()?
        .first()?
        .get("message")?
        .get("content")?
        .as_str()
        .map(ToString::to_string)
}

pub fn parse_driver_request(raw: &str) -> Result<DriverRequest, BrainError> {
    let start = raw
        .find('{')
        .ok_or_else(|| BrainError(format!("No JSON object in model reply: {raw}")))?;
    let end = raw
        .rfind('}')
        .ok_or_else(|| BrainError(format!("Incomplete JSON object in model reply: {raw}")))?;
    serde_json::from_str::<DriverRequest>(&raw[start..=end])
        .map_err(|e| BrainError(format!("Could not parse model action JSON: {e}")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use handsfree_protocol::{MockDriver, PlatformDriver};

    #[test]
    fn parses_fenced_model_action_json() {
        let fenced = "```json\n{\"op\":\"press_element\",\"snapshot\":1,\"element_id\":2}\n```";
        let req = parse_driver_request(fenced).expect("valid action");
        assert_eq!(
            req,
            DriverRequest::PressElement {
                snapshot: 1,
                element_id: 2
            }
        );
    }

    #[test]
    fn simple_fallback_matches_mock_controls_and_scroll() {
        let mut mock = MockDriver::new();
        let snap = mock.read_screen().expect("snapshot");

        let press = simple_fallback("Click Compose", &snap);
        assert_eq!(
            press,
            Some(DriverRequest::PressElement {
                snapshot: 1,
                element_id: 2
            })
        );

        let typed = simple_fallback("Type hello world", &snap);
        assert_eq!(
            typed,
            Some(DriverRequest::TypeText {
                text: "hello world".to_string(),
                snapshot: None,
                element_id: None
            })
        );
    }

    #[test]
    fn extracts_model_ids_from_openai_list_payload() {
        let payload = json!({
            "data": [
                {"id": "qwen2.5vl:7b"},
                {"id": "gemma3:4b"},
                {"id": "qwen2.5vl:7b"}
            ]
        });
        assert_eq!(parse_model_ids(&payload), vec!["qwen2.5vl:7b", "gemma3:4b"]);
    }
}
