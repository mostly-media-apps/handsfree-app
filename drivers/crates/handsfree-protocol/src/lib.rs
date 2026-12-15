use serde::{Deserialize, Serialize};
use std::fmt;

pub const PROTOCOL_VERSION: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

impl Rect {
    pub fn center(self) -> (f64, f64) {
        (self.x + self.width / 2.0, self.y + self.height / 2.0)
    }

    pub fn is_valid(self) -> bool {
        self.x.is_finite()
            && self.y.is_finite()
            && self.width.is_finite()
            && self.height.is_finite()
            && self.width >= 0.0
            && self.height >= 0.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ElementRole {
    Button,
    TextField,
    Link,
    Checkbox,
    MenuItem,
    Tab,
    Slider,
    ListItem,
    Window,
    StaticText,
    Other(String),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct UiElement {
    pub id: u32,
    pub role: ElementRole,
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    pub frame: Rect,
    pub enabled: bool,
    pub focused: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScreenSnapshot {
    pub stamp: u64,
    pub app: String,
    pub window: String,
    pub window_frame: Rect,
    pub elements: Vec<UiElement>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MouseButton {
    Left,
    Right,
    Middle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScrollDirection {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Modifier {
    Ctrl,
    Alt,
    Shift,
    Meta,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Capabilities {
    pub protocol_version: u32,
    pub driver: String,
    pub platform: String,
    pub session: String,
    pub read_screen: bool,
    pub screenshot: bool,
    pub click: bool,
    pub type_text: bool,
    pub shortcut: bool,
    pub scroll: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScreenshotResult {
    pub mime_type: String,
    pub width: u32,
    pub height: u32,
    pub base64: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ActionResult {
    pub acted: String,
    pub next_stamp: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum DriverRequest {
    Capabilities,
    ReadScreen,
    Screenshot {
        #[serde(default)]
        max_width: Option<u32>,
    },
    Click {
        x: f64,
        y: f64,
        #[serde(default)]
        button: Option<MouseButton>,
        #[serde(default)]
        clicks: Option<u8>,
    },
    PressElement {
        snapshot: u64,
        element_id: u32,
    },
    TypeText {
        text: String,
        #[serde(default)]
        snapshot: Option<u64>,
        #[serde(default)]
        element_id: Option<u32>,
    },
    Shortcut {
        key: String,
        #[serde(default)]
        modifiers: Vec<Modifier>,
    },
    Scroll {
        direction: ScrollDirection,
        #[serde(default)]
        amount: Option<i32>,
        #[serde(default)]
        x: Option<f64>,
        #[serde(default)]
        y: Option<f64>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    InvalidRequest,
    Unimplemented,
    PermissionDenied,
    StaleSnapshot,
    ElementNotFound,
    BackendError,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DriverError {
    pub code: ErrorCode,
    pub message: String,
}

impl DriverError {
    pub fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }

    pub fn unimplemented(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::Unimplemented, message)
    }

    pub fn invalid(message: impl Into<String>) -> Self {
        Self::new(ErrorCode::InvalidRequest, message)
    }
}

impl fmt::Display for DriverError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:?}: {}", self.code, self.message)
    }
}

impl std::error::Error for DriverError {}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum DriverPayload {
    Capabilities(Capabilities),
    Screen(ScreenSnapshot),
    Screenshot(ScreenshotResult),
    Action(ActionResult),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum DriverResponse {
    Ok { ok: bool, result: DriverPayload },
    Err { ok: bool, error: DriverError },
}

impl DriverResponse {
    pub fn ok(result: DriverPayload) -> Self {
        Self::Ok { ok: true, result }
    }

    pub fn err(error: DriverError) -> Self {
        Self::Err { ok: false, error }
    }
}

/// Core trait implemented by OS-specific drivers (Linux AT-SPI2/Wayland/X11, Windows UIA/SendInput).
pub trait PlatformDriver {
    fn capabilities(&self) -> Capabilities;
    fn read_screen(&mut self) -> Result<ScreenSnapshot, DriverError>;
    fn screenshot(&mut self, max_width: Option<u32>) -> Result<ScreenshotResult, DriverError>;
    fn click(
        &mut self,
        x: f64,
        y: f64,
        button: MouseButton,
        clicks: u8,
    ) -> Result<ActionResult, DriverError>;
    fn press_element(&mut self, snapshot: u64, element_id: u32)
        -> Result<ActionResult, DriverError>;
    fn type_text(
        &mut self,
        text: &str,
        snapshot: Option<u64>,
        element_id: Option<u32>,
    ) -> Result<ActionResult, DriverError>;
    fn shortcut(&mut self, key: &str, modifiers: &[Modifier]) -> Result<ActionResult, DriverError>;
    fn scroll(
        &mut self,
        direction: ScrollDirection,
        amount: i32,
        point: Option<(f64, f64)>,
    ) -> Result<ActionResult, DriverError>;
}

/// Dispatches one JSON-RPC request against any `PlatformDriver`, validating basic invariants first.
pub fn dispatch<D: PlatformDriver>(driver: &mut D, req: DriverRequest) -> DriverResponse {
    let outcome = match req {
        DriverRequest::Capabilities => Ok(DriverPayload::Capabilities(driver.capabilities())),
        DriverRequest::ReadScreen => driver.read_screen().map(DriverPayload::Screen),
        DriverRequest::Screenshot { max_width } => {
            driver.screenshot(max_width).map(DriverPayload::Screenshot)
        }
        DriverRequest::Click {
            x,
            y,
            button,
            clicks,
        } => {
            if !x.is_finite() || !y.is_finite() {
                Err(DriverError::invalid("click coordinates must be finite"))
            } else {
                let count = clicks.unwrap_or(1).clamp(1, 3);
                driver
                    .click(x, y, button.unwrap_or(MouseButton::Left), count)
                    .map(DriverPayload::Action)
            }
        }
        DriverRequest::PressElement {
            snapshot,
            element_id,
        } => driver
            .press_element(snapshot, element_id)
            .map(DriverPayload::Action),
        DriverRequest::TypeText {
            text,
            snapshot,
            element_id,
        } => {
            if text.is_empty() {
                Err(DriverError::invalid("type_text requires non-empty text"))
            } else {
                driver
                    .type_text(&text, snapshot, element_id)
                    .map(DriverPayload::Action)
            }
        }
        DriverRequest::Shortcut { key, modifiers } => {
            if key.trim().is_empty() {
                Err(DriverError::invalid("shortcut requires a key"))
            } else {
                driver
                    .shortcut(key.trim(), &modifiers)
                    .map(DriverPayload::Action)
            }
        }
        DriverRequest::Scroll {
            direction,
            amount,
            x,
            y,
        } => {
            let point = match (x, y) {
                (Some(px), Some(py)) if px.is_finite() && py.is_finite() => Some((px, py)),
                (None, None) => None,
                _ => {
                    return DriverResponse::err(DriverError::invalid(
                        "scroll point requires finite x and y",
                    ));
                }
            };
            driver
                .scroll(direction, amount.unwrap_or(3).clamp(1, 50), point)
                .map(DriverPayload::Action)
        }
    };

    match outcome {
        Ok(payload) => DriverResponse::ok(payload),
        Err(err) => DriverResponse::err(err),
    }
}

/// Deterministic in-memory driver for local development, CI, and protocol tests.
pub struct MockDriver {
    stamp: u64,
    elements: Vec<UiElement>,
    typed: String,
}

impl Default for MockDriver {
    fn default() -> Self {
        Self::new()
    }
}

impl MockDriver {
    pub fn new() -> Self {
        Self {
            stamp: 1,
            elements: vec![
                UiElement {
                    id: 1,
                    role: ElementRole::TextField,
                    name: "Search".to_string(),
                    value: Some(String::new()),
                    frame: Rect {
                        x: 120.0,
                        y: 64.0,
                        width: 320.0,
                        height: 36.0,
                    },
                    enabled: true,
                    focused: false,
                },
                UiElement {
                    id: 2,
                    role: ElementRole::Button,
                    name: "Compose".to_string(),
                    value: None,
                    frame: Rect {
                        x: 460.0,
                        y: 64.0,
                        width: 110.0,
                        height: 36.0,
                    },
                    enabled: true,
                    focused: false,
                },
            ],
            typed: String::new(),
        }
    }

    pub fn last_typed(&self) -> &str {
        &self.typed
    }
}

impl PlatformDriver for MockDriver {
    fn capabilities(&self) -> Capabilities {
        Capabilities {
            protocol_version: PROTOCOL_VERSION,
            driver: "mock".to_string(),
            platform: std::env::consts::OS.to_string(),
            session: "in-memory".to_string(),
            read_screen: true,
            screenshot: false,
            click: true,
            type_text: true,
            shortcut: true,
            scroll: true,
        }
    }

    fn read_screen(&mut self) -> Result<ScreenSnapshot, DriverError> {
        Ok(ScreenSnapshot {
            stamp: self.stamp,
            app: "MockBrowser".to_string(),
            window: "Inbox".to_string(),
            window_frame: Rect {
                x: 0.0,
                y: 0.0,
                width: 1280.0,
                height: 800.0,
            },
            elements: self.elements.clone(),
        })
    }

    fn screenshot(&mut self, _max_width: Option<u32>) -> Result<ScreenshotResult, DriverError> {
        Err(DriverError::unimplemented(
            "mock driver does not render screenshots",
        ))
    }

    fn click(
        &mut self,
        x: f64,
        y: f64,
        button: MouseButton,
        clicks: u8,
    ) -> Result<ActionResult, DriverError> {
        self.stamp += 1;
        Ok(ActionResult {
            acted: format!("clicked {:?} ({clicks}x) at ({x:.0}, {y:.0})", button),
            next_stamp: self.stamp,
        })
    }

    fn press_element(
        &mut self,
        snapshot: u64,
        element_id: u32,
    ) -> Result<ActionResult, DriverError> {
        if snapshot != self.stamp {
            return Err(DriverError::new(
                ErrorCode::StaleSnapshot,
                format!(
                    "snapshot {snapshot} is stale (current is {}); call read_screen again",
                    self.stamp
                ),
            ));
        }
        let el = self
            .elements
            .iter()
            .find(|e| e.id == element_id)
            .ok_or_else(|| {
                DriverError::new(
                    ErrorCode::ElementNotFound,
                    format!("element {element_id} not in snapshot {snapshot}"),
                )
            })?
            .clone();
        self.stamp += 1;
        Ok(ActionResult {
            acted: format!("pressed {}", el.name),
            next_stamp: self.stamp,
        })
    }

    fn type_text(
        &mut self,
        text: &str,
        snapshot: Option<u64>,
        element_id: Option<u32>,
    ) -> Result<ActionResult, DriverError> {
        if let (Some(snap), Some(id)) = (snapshot, element_id) {
            if snap != self.stamp {
                return Err(DriverError::new(
                    ErrorCode::StaleSnapshot,
                    "stale snapshot for type_text; call read_screen again",
                ));
            }
            let Some(el) = self.elements.iter_mut().find(|e| e.id == id) else {
                return Err(DriverError::new(
                    ErrorCode::ElementNotFound,
                    format!("element {id} not found"),
                ));
            };
            el.value = Some(text.to_string());
            el.focused = true;
        }
        self.typed = text.to_string();
        self.stamp += 1;
        Ok(ActionResult {
            acted: format!("typed {} chars", text.chars().count()),
            next_stamp: self.stamp,
        })
    }

    fn shortcut(&mut self, key: &str, modifiers: &[Modifier]) -> Result<ActionResult, DriverError> {
        self.stamp += 1;
        Ok(ActionResult {
            acted: format!("shortcut {:?}+{key}", modifiers),
            next_stamp: self.stamp,
        })
    }

    fn scroll(
        &mut self,
        direction: ScrollDirection,
        amount: i32,
        _point: Option<(f64, f64)>,
    ) -> Result<ActionResult, DriverError> {
        self.stamp += 1;
        Ok(ActionResult {
            acted: format!("scrolled {:?} by {amount}", direction),
            next_stamp: self.stamp,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_requests_and_rejects_stale_snapshot() {
        let mut driver = MockDriver::new();

        let snap_resp = dispatch(&mut driver, DriverRequest::ReadScreen);
        let stamp = match snap_resp {
            DriverResponse::Ok {
                ok: true,
                result: DriverPayload::Screen(s),
            } => {
                assert_eq!(s.elements.len(), 2);
                s.stamp
            }
            other => panic!("unexpected response: {other:?}"),
        };

        let press_json = format!(r#"{{"op":"press_element","snapshot":{stamp},"element_id":2}}"#);
        let req: DriverRequest = serde_json::from_str(&press_json).expect("valid request json");
        let pressed = dispatch(&mut driver, req);
        assert!(matches!(
            pressed,
            DriverResponse::Ok {
                ok: true,
                result: DriverPayload::Action(_)
            }
        ));

        // Reusing the old stamp must fail with StaleSnapshot.
        let stale = dispatch(
            &mut driver,
            DriverRequest::PressElement {
                snapshot: stamp,
                element_id: 2,
            },
        );
        assert!(matches!(
            stale,
            DriverResponse::Err {
                ok: false,
                error: DriverError {
                    code: ErrorCode::StaleSnapshot,
                    ..
                }
            }
        ));
    }

    #[test]
    fn rejects_empty_text_and_non_finite_coordinates() {
        let mut driver = MockDriver::new();

        let empty = dispatch(
            &mut driver,
            DriverRequest::TypeText {
                text: String::new(),
                snapshot: None,
                element_id: None,
            },
        );
        assert!(matches!(
            empty,
            DriverResponse::Err {
                ok: false,
                error: DriverError {
                    code: ErrorCode::InvalidRequest,
                    ..
                }
            }
        ));

        let bad_click = dispatch(
            &mut driver,
            DriverRequest::Click {
                x: f64::NAN,
                y: 10.0,
                button: None,
                clicks: None,
            },
        );
        assert!(matches!(
            bad_click,
            DriverResponse::Err {
                ok: false,
                error: DriverError {
                    code: ErrorCode::InvalidRequest,
                    ..
                }
            }
        ));
    }
}
