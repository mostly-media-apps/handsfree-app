use handsfree_protocol::{
    ActionResult, Capabilities, DriverError, Modifier, MouseButton, PlatformDriver, ScreenSnapshot,
    ScreenshotResult, ScrollDirection, PROTOCOL_VERSION,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinuxSession {
    Wayland,
    X11,
    Unknown,
}

impl LinuxSession {
    pub fn detect() -> Self {
        match std::env::var("XDG_SESSION_TYPE")
            .unwrap_or_default()
            .to_ascii_lowercase()
            .as_str()
        {
            "wayland" => Self::Wayland,
            "x11" => Self::X11,
            _ => Self::Unknown,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Wayland => "wayland",
            Self::X11 => "x11",
            Self::Unknown => "unknown",
        }
    }
}

/// Starter Linux platform driver.
///
/// Contributor targets:
/// - `read_screen`: AT-SPI2 over D-Bus (`atspi` crate) for active window + interactive controls.
/// - `screenshot`: `xdg-desktop-portal` Screenshot (Wayland) or X11 SHM/XComposite.
/// - `click` / `type_text` / `shortcut` / `scroll`: `libei` / `xdg-desktop-portal` RemoteDesktop
///   (Wayland) or XTest (`x11rb` / `enigo`) on X11.
pub struct LinuxDriver {
    session: LinuxSession,
}

impl Default for LinuxDriver {
    fn default() -> Self {
        Self::new()
    }
}

impl LinuxDriver {
    pub fn new() -> Self {
        Self {
            session: LinuxSession::detect(),
        }
    }

    pub fn session(&self) -> LinuxSession {
        self.session
    }
}

impl PlatformDriver for LinuxDriver {
    fn capabilities(&self) -> Capabilities {
        Capabilities {
            protocol_version: PROTOCOL_VERSION,
            driver: "linux".to_string(),
            platform: "linux".to_string(),
            session: self.session.as_str().to_string(),
            read_screen: false,
            screenshot: false,
            click: false,
            type_text: false,
            shortcut: false,
            scroll: false,
        }
    }

    fn read_screen(&mut self) -> Result<ScreenSnapshot, DriverError> {
        Err(DriverError::unimplemented(
            "linux read_screen is not implemented yet (planned backend: AT-SPI2 over D-Bus)",
        ))
    }

    fn screenshot(&mut self, _max_width: Option<u32>) -> Result<ScreenshotResult, DriverError> {
        Err(DriverError::unimplemented(format!(
            "linux screenshot is not implemented yet for {} (planned: xdg-desktop-portal / X11)",
            self.session.as_str()
        )))
    }

    fn click(
        &mut self,
        _x: f64,
        _y: f64,
        _button: MouseButton,
        _clicks: u8,
    ) -> Result<ActionResult, DriverError> {
        Err(DriverError::unimplemented(format!(
            "linux click is not implemented yet for {} (planned: libei/portal or XTest)",
            self.session.as_str()
        )))
    }

    fn press_element(
        &mut self,
        _snapshot: u64,
        _element_id: u32,
    ) -> Result<ActionResult, DriverError> {
        Err(DriverError::unimplemented(
            "linux press_element is not implemented yet (planned: AT-SPI2 Action interface)",
        ))
    }

    fn type_text(
        &mut self,
        _text: &str,
        _snapshot: Option<u64>,
        _element_id: Option<u32>,
    ) -> Result<ActionResult, DriverError> {
        Err(DriverError::unimplemented(
            "linux type_text is not implemented yet",
        ))
    }

    fn shortcut(&mut self, _key: &str, _modifiers: &[Modifier]) -> Result<ActionResult, DriverError> {
        Err(DriverError::unimplemented(
            "linux shortcut is not implemented yet",
        ))
    }

    fn scroll(
        &mut self,
        _direction: ScrollDirection,
        _amount: i32,
        _point: Option<(f64, f64)>,
    ) -> Result<ActionResult, DriverError> {
        Err(DriverError::unimplemented(
            "linux scroll is not implemented yet",
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_linux_capabilities() {
        let driver = LinuxDriver::new();
        let caps = driver.capabilities();
        assert_eq!(caps.driver, "linux");
        assert_eq!(caps.protocol_version, PROTOCOL_VERSION);
    }
}
