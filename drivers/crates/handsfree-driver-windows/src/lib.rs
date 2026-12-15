use handsfree_protocol::{
    ActionResult, Capabilities, DriverError, Modifier, MouseButton, PlatformDriver, ScreenSnapshot,
    ScreenshotResult, ScrollDirection, PROTOCOL_VERSION,
};

/// Starter Windows platform driver.
///
/// Contributor targets:
/// - `read_screen`: Windows UI Automation (`IUIAutomation` via the official `windows` crate).
/// - `press_element`: `IUIAutomationInvokePattern` / `SelectionItemPattern` / `TogglePattern`,
///   falling back to `SendInput` at the element center.
/// - `screenshot`: Windows Graphics Capture or DXGI Desktop Duplication.
/// - `click` / `type_text` / `shortcut` / `scroll`: Win32 `SendInput` (`KEYEVENTF_UNICODE`).
pub struct WindowsDriver;

impl Default for WindowsDriver {
    fn default() -> Self {
        Self::new()
    }
}

impl WindowsDriver {
    pub fn new() -> Self {
        Self
    }
}

impl PlatformDriver for WindowsDriver {
    fn capabilities(&self) -> Capabilities {
        Capabilities {
            protocol_version: PROTOCOL_VERSION,
            driver: "windows".to_string(),
            platform: "windows".to_string(),
            session: "win32-uia".to_string(),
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
            "windows read_screen is not implemented yet (planned backend: IUIAutomation)",
        ))
    }

    fn screenshot(&mut self, _max_width: Option<u32>) -> Result<ScreenshotResult, DriverError> {
        Err(DriverError::unimplemented(
            "windows screenshot is not implemented yet (planned: Windows Graphics Capture)",
        ))
    }

    fn click(
        &mut self,
        _x: f64,
        _y: f64,
        _button: MouseButton,
        _clicks: u8,
    ) -> Result<ActionResult, DriverError> {
        Err(DriverError::unimplemented(
            "windows click is not implemented yet (planned: Win32 SendInput)",
        ))
    }

    fn press_element(
        &mut self,
        _snapshot: u64,
        _element_id: u32,
    ) -> Result<ActionResult, DriverError> {
        Err(DriverError::unimplemented(
            "windows press_element is not implemented yet (planned: UIA InvokePattern)",
        ))
    }

    fn type_text(
        &mut self,
        _text: &str,
        _snapshot: Option<u64>,
        _element_id: Option<u32>,
    ) -> Result<ActionResult, DriverError> {
        Err(DriverError::unimplemented(
            "windows type_text is not implemented yet (planned: SendInput KEYEVENTF_UNICODE)",
        ))
    }

    fn shortcut(&mut self, _key: &str, _modifiers: &[Modifier]) -> Result<ActionResult, DriverError> {
        Err(DriverError::unimplemented(
            "windows shortcut is not implemented yet (planned: Win32 SendInput)",
        ))
    }

    fn scroll(
        &mut self,
        _direction: ScrollDirection,
        _amount: i32,
        _point: Option<(f64, f64)>,
    ) -> Result<ActionResult, DriverError> {
        Err(DriverError::unimplemented(
            "windows scroll is not implemented yet (planned: MOUSEEVENTF_WHEEL / HWHEEL)",
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_windows_capabilities() {
        let driver = WindowsDriver::new();
        let caps = driver.capabilities();
        assert_eq!(caps.driver, "windows");
        assert_eq!(caps.protocol_version, PROTOCOL_VERSION);
    }
}
