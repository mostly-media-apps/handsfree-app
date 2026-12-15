use eframe::egui::{self, Color32, CornerRadius, Frame, Margin, RichText, Stroke, Vec2};
use handsfree_brain::{
    list_models, plan_action, test_model, test_stt, ModelConfig, ModelPreset, SttConfig, SttMode,
};
use handsfree_driver_linux::LinuxDriver;
use handsfree_protocol::{
    dispatch, DriverPayload, DriverRequest, DriverResponse, MockDriver, ScreenSnapshot,
};
use std::time::Instant;

const BG_CANVAS: Color32 = Color32::from_rgb(245, 247, 250);
const BG_CARD: Color32 = Color32::WHITE;
const BORDER_HAIRLINE: Color32 = Color32::from_rgb(222, 229, 239);
const TEXT_PRIMARY: Color32 = Color32::from_rgb(17, 24, 39);
const TEXT_SECONDARY: Color32 = Color32::from_rgb(75, 85, 101);
const TEXT_MUTED: Color32 = Color32::from_rgb(107, 116, 135);
const ACCENT: Color32 = Color32::from_rgb(37, 99, 235);
const ACCENT_SOFT: Color32 = Color32::from_rgb(235, 243, 255);
const OK_COLOR: Color32 = Color32::from_rgb(22, 163, 74);
const WARN_COLOR: Color32 = Color32::from_rgb(217, 119, 6);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tab {
    Control,
    Models,
    Inspector,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ActiveDriver {
    Mock,
    Linux,
}

struct LogEntry {
    heard: String,
    source: String,
    detail: String,
    ok: bool,
    ms: u128,
}

struct HandsFreeApp {
    tab: Tab,
    active_driver: ActiveDriver,
    listening: bool,
    command_input: String,
    mock: MockDriver,
    linux: LinuxDriver,
    model_cfg: ModelConfig,
    stt_cfg: SttConfig,
    discovered_models: Vec<String>,
    model_status: Option<(bool, String)>,
    stt_status: Option<(bool, String)>,
    last_snapshot: Option<ScreenSnapshot>,
    inspector_error: Option<String>,
    logs: Vec<LogEntry>,
}

impl HandsFreeApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        let mut visuals = egui::Visuals::light();
        visuals.panel_fill = BG_CANVAS;
        visuals.window_fill = BG_CARD;
        visuals.selection.bg_fill = ACCENT_SOFT;
        visuals.selection.stroke = Stroke::new(1.0, ACCENT);
        visuals.widgets.inactive.corner_radius = CornerRadius::same(8);
        visuals.widgets.hovered.corner_radius = CornerRadius::same(8);
        visuals.widgets.active.corner_radius = CornerRadius::same(8);
        cc.egui_ctx.set_visuals(visuals);

        let mut app = Self {
            tab: Tab::Control,
            active_driver: ActiveDriver::Mock,
            listening: false,
            command_input: String::from("Click Compose"),
            mock: MockDriver::new(),
            linux: LinuxDriver::new(),
            model_cfg: ModelConfig::default(),
            stt_cfg: SttConfig::default(),
            discovered_models: Vec::new(),
            model_status: None,
            stt_status: None,
            last_snapshot: None,
            inspector_error: None,
            logs: Vec::new(),
        };
        app.refresh_screen();
        app
    }

    fn dispatch_active(&mut self, req: DriverRequest) -> DriverResponse {
        match self.active_driver {
            ActiveDriver::Mock => dispatch(&mut self.mock, req),
            ActiveDriver::Linux => dispatch(&mut self.linux, req),
        }
    }

    fn refresh_screen(&mut self) {
        match self.dispatch_active(DriverRequest::ReadScreen) {
            DriverResponse::Ok {
                result: DriverPayload::Screen(snap),
                ..
            } => {
                self.last_snapshot = Some(snap);
                self.inspector_error = None;
            }
            DriverResponse::Err { error, .. } => {
                self.inspector_error = Some(error.message);
            }
            _ => {}
        }
    }

    fn run_command(&mut self, phrase: String) {
        let start = Instant::now();
        let snap = match self.dispatch_active(DriverRequest::ReadScreen) {
            DriverResponse::Ok {
                result: DriverPayload::Screen(s),
                ..
            } => {
                self.last_snapshot = Some(s.clone());
                self.inspector_error = None;
                s
            }
            DriverResponse::Err { error, .. } => {
                self.logs.insert(
                    0,
                    LogEntry {
                        heard: phrase,
                        source: "driver".to_string(),
                        detail: error.message,
                        ok: false,
                        ms: start.elapsed().as_millis(),
                    },
                );
                return;
            }
            _ => return,
        };

        let shot = if self.model_cfg.send_screenshot {
            match self.dispatch_active(DriverRequest::Screenshot {
                max_width: Some(1280),
            }) {
                DriverResponse::Ok {
                    result: DriverPayload::Screenshot(s),
                    ..
                } => Some(s),
                _ => None,
            }
        } else {
            None
        };

        let (req, source) = match plan_action(&phrase, &snap, shot.as_ref(), &self.model_cfg) {
            Ok(pair) => pair,
            Err(err) => {
                self.logs.insert(
                    0,
                    LogEntry {
                        heard: phrase,
                        source: "brain".to_string(),
                        detail: err.0,
                        ok: false,
                        ms: start.elapsed().as_millis(),
                    },
                );
                return;
            }
        };

        match self.dispatch_active(req) {
            DriverResponse::Ok {
                result: DriverPayload::Action(act),
                ..
            } => {
                self.logs.insert(
                    0,
                    LogEntry {
                        heard: phrase,
                        source,
                        detail: act.acted,
                        ok: true,
                        ms: start.elapsed().as_millis(),
                    },
                );
                self.refresh_screen();
            }
            DriverResponse::Err { error, .. } => {
                self.logs.insert(
                    0,
                    LogEntry {
                        heard: phrase,
                        source,
                        detail: error.message,
                        ok: false,
                        ms: start.elapsed().as_millis(),
                    },
                );
            }
            _ => {}
        }
    }

    fn card_frame() -> Frame {
        Frame::new()
            .fill(BG_CARD)
            .stroke(Stroke::new(1.0, BORDER_HAIRLINE))
            .corner_radius(CornerRadius::same(12))
            .inner_margin(Margin::same(16))
    }

    fn render_header(&mut self, ui: &mut egui::Ui) {
        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.label(
                    RichText::new("HandsFree Open · Linux")
                        .size(18.0)
                        .strong()
                        .color(TEXT_PRIMARY),
                );
                ui.label(
                    RichText::new(format!(
                        "Apache-2.0 community skeleton · session: {}",
                        self.linux.session().as_str()
                    ))
                    .size(12.0)
                    .color(TEXT_MUTED),
                );
            });

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                let btn_label = if self.listening {
                    "Stop listening"
                } else {
                    "Start listening"
                };
                let btn = egui::Button::new(
                    RichText::new(btn_label)
                        .color(if self.listening { TEXT_PRIMARY } else { Color32::WHITE })
                        .strong(),
                )
                .fill(if self.listening { ACCENT_SOFT } else { ACCENT })
                .min_size(Vec2::new(120.0, 32.0));
                if ui.add(btn).clicked() {
                    self.listening = !self.listening;
                }

                ui.add_space(8.0);
                egui::ComboBox::from_id_salt("driver_selector")
                    .selected_text(match self.active_driver {
                        ActiveDriver::Mock => "Driver: Mock",
                        ActiveDriver::Linux => "Driver: Linux",
                    })
                    .show_ui(ui, |ui| {
                        if ui
                            .selectable_value(&mut self.active_driver, ActiveDriver::Mock, "Mock driver (ready)")
                            .changed()
                        {
                            self.refresh_screen();
                        }
                        if ui
                            .selectable_value(&mut self.active_driver, ActiveDriver::Linux, "Linux driver (AT-SPI2 / Wayland)")
                            .changed()
                        {
                            self.refresh_screen();
                        }
                    });
            });
        });

        ui.add_space(12.0);
        ui.horizontal(|ui| {
            for (tab, label) in [
                (Tab::Control, "Control"),
                (Tab::Models, "Models & STT"),
                (Tab::Inspector, "Screen Inspector"),
            ] {
                let selected = self.tab == tab;
                let button = egui::Button::new(
                    RichText::new(label)
                        .size(13.0)
                        .color(if selected { ACCENT } else { TEXT_SECONDARY }),
                )
                .fill(if selected { ACCENT_SOFT } else { Color32::TRANSPARENT })
                .stroke(if selected {
                    Stroke::new(1.0, ACCENT)
                } else {
                    Stroke::NONE
                })
                .min_size(Vec2::new(0.0, 30.0));
                if ui.add(button).clicked() {
                    self.tab = tab;
                    if tab == Tab::Inspector {
                        self.refresh_screen();
                    }
                }
            }
        });
    }

    fn render_control_tab(&mut self, ui: &mut egui::Ui) {
        Self::card_frame().show(ui, |ui| {
            ui.label(RichText::new("Run a command").size(14.0).strong().color(TEXT_PRIMARY));
            ui.add_space(4.0);
            ui.label(
                RichText::new(
                    "Test the pipeline end to end: type a phrase or connect your STT backend in Models & STT.",
                )
                .size(12.0)
                .color(TEXT_SECONDARY),
            );
            ui.add_space(10.0);

            let mut trigger = false;
            ui.horizontal(|ui| {
                let resp = ui.add_sized(
                    [ui.available_width() - 96.0, 32.0],
                    egui::TextEdit::singleline(&mut self.command_input)
                        .hint_text("Try: Click Compose, Type hello, Scroll down"),
                );
                if resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    trigger = true;
                }
                let run_btn = egui::Button::new(RichText::new("Run").color(Color32::WHITE).strong())
                    .fill(ACCENT)
                    .min_size(Vec2::new(84.0, 32.0));
                if ui.add(run_btn).clicked() {
                    trigger = true;
                }
            });
            if trigger {
                let phrase = self.command_input.clone();
                self.run_command(phrase);
            }

            if self.listening {
                ui.add_space(8.0);
                ui.label(
                    RichText::new(
                        "Mic capture hook: connect PipeWire / cpal audio input to handsfree-brain STT to stream live voice.",
                    )
                    .size(12.0)
                    .color(ACCENT),
                );
            }
        });

        ui.add_space(12.0);
        Self::card_frame().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Action log").size(14.0).strong().color(TEXT_PRIMARY));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if !self.logs.is_empty() && ui.button("Clear").clicked() {
                        self.logs.clear();
                    }
                });
            });
            ui.add_space(8.0);
            if self.logs.is_empty() {
                ui.label(
                    RichText::new("No commands run yet. Try \"Click Compose\" with the Mock driver.")
                        .size(12.5)
                        .color(TEXT_MUTED),
                );
            } else {
                egui::ScrollArea::vertical().max_height(240.0).show(ui, |ui| {
                    for entry in &self.logs {
                        ui.horizontal(|ui| {
                            let color = if entry.ok { OK_COLOR } else { WARN_COLOR };
                            ui.label(RichText::new(if entry.ok { "OK" } else { "ERR" }).size(11.0).strong().color(color));
                            ui.label(RichText::new(format!("\"{}\"", entry.heard)).strong().color(TEXT_PRIMARY));
                            ui.label(RichText::new("->").color(TEXT_MUTED));
                            ui.label(RichText::new(&entry.detail).color(TEXT_SECONDARY));
                            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                                ui.label(
                                    RichText::new(format!("{} · {} ms", entry.source, entry.ms))
                                        .size(11.0)
                                        .color(TEXT_MUTED),
                                );
                            });
                        });
                        ui.separator();
                    }
                });
            }
        });
    }

    fn render_models_tab(&mut self, ui: &mut egui::Ui) {
        Self::card_frame().show(ui, |ui| {
            ui.label(RichText::new("Vision & Action model").size(14.0).strong().color(TEXT_PRIMARY));
            ui.add_space(4.0);
            ui.label(
                RichText::new("Bring your own local Ollama, LM Studio, llama.cpp, or cloud vision model.")
                    .size(12.0)
                    .color(TEXT_SECONDARY),
            );
            ui.add_space(10.0);

            ui.horizontal(|ui| {
                ui.label(RichText::new("Provider").size(12.0).color(TEXT_SECONDARY));
                egui::ComboBox::from_id_salt("model_preset")
                    .selected_text(self.model_cfg.preset.label())
                    .show_ui(ui, |ui| {
                        for preset in ModelPreset::ALL {
                            if ui
                                .selectable_value(&mut self.model_cfg.preset, preset, preset.label())
                                .changed()
                            {
                                self.model_cfg.base_url = preset.default_base_url().to_string();
                                if let Some(first) = preset.suggested_models().first() {
                                    self.model_cfg.model = (*first).to_string();
                                }
                                self.discovered_models.clear();
                                self.model_status = None;
                            }
                        }
                    });
                if ui.button("Refresh models").clicked() {
                    match list_models(&self.model_cfg) {
                        Ok(list) => {
                            let count = list.len();
                            if let Some(first) = list.first() {
                                if self.model_cfg.model.trim().is_empty() {
                                    self.model_cfg.model = first.clone();
                                }
                            }
                            self.discovered_models = list;
                            self.model_status = Some((true, format!("Found {count} models from server")));
                        }
                        Err(e) => self.model_status = Some((false, e.0)),
                    }
                }
            });

            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Base URL").size(12.0).color(TEXT_SECONDARY));
                ui.add_sized(
                    [ui.available_width(), 28.0],
                    egui::TextEdit::singleline(&mut self.model_cfg.base_url),
                );
            });

            ui.add_space(8.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Model").size(12.0).color(TEXT_SECONDARY));
                let mut options: Vec<String> = self
                    .model_cfg
                    .preset
                    .suggested_models()
                    .iter()
                    .map(|s| (*s).to_string())
                    .collect();
                for m in &self.discovered_models {
                    if !options.contains(m) {
                        options.push(m.clone());
                    }
                }
                if !options.is_empty() {
                    egui::ComboBox::from_id_salt("model_dropdown")
                        .selected_text(if self.model_cfg.model.is_empty() {
                            "Choose a model"
                        } else {
                            self.model_cfg.model.as_str()
                        })
                        .show_ui(ui, |ui| {
                            for m in &options {
                                ui.selectable_value(&mut self.model_cfg.model, m.clone(), m);
                            }
                        });
                }
                ui.add_sized(
                    [ui.available_width(), 28.0],
                    egui::TextEdit::singleline(&mut self.model_cfg.model)
                        .hint_text("or type any model ID"),
                );
            });

            if self.model_cfg.preset.needs_api_key() || !self.model_cfg.api_key.is_empty() {
                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("API key").size(12.0).color(TEXT_SECONDARY));
                    ui.add_sized(
                        [ui.available_width(), 28.0],
                        egui::TextEdit::singleline(&mut self.model_cfg.api_key)
                            .password(true)
                            .hint_text("Optional for local servers"),
                    );
                });
            }

            ui.add_space(8.0);
            ui.checkbox(
                &mut self.model_cfg.send_screenshot,
                "Attach screenshot for vision grounding when supported by driver",
            );

            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.button("Test model").clicked() {
                    self.model_status = Some(match test_model(&self.model_cfg) {
                        Ok(msg) => (true, msg),
                        Err(err) => (false, err.0),
                    });
                }
                if let Some((ok, msg)) = &self.model_status {
                    ui.label(
                        RichText::new(msg)
                            .size(12.0)
                            .color(if *ok { OK_COLOR } else { WARN_COLOR }),
                    );
                }
            });
        });

        ui.add_space(12.0);
        Self::card_frame().show(ui, |ui| {
            ui.label(RichText::new("Speech-to-Text (STT)").size(14.0).strong().color(TEXT_PRIMARY));
            ui.add_space(4.0);
            ui.label(
                RichText::new("Plug in whisper.cpp server, faster-whisper, a local CLI, or an OpenAI-compatible STT API.")
                    .size(12.0)
                    .color(TEXT_SECONDARY),
            );
            ui.add_space(10.0);

            ui.horizontal(|ui| {
                ui.label(RichText::new("Backend").size(12.0).color(TEXT_SECONDARY));
                egui::ComboBox::from_id_salt("stt_mode")
                    .selected_text(self.stt_cfg.mode.label())
                    .show_ui(ui, |ui| {
                        for mode in SttMode::ALL {
                            if ui
                                .selectable_value(&mut self.stt_cfg.mode, mode, mode.label())
                                .changed()
                            {
                                self.stt_status = None;
                            }
                        }
                    });
            });

            ui.add_space(8.0);
            match self.stt_cfg.mode {
                SttMode::LocalCli => {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Command").size(12.0).color(TEXT_SECONDARY));
                        ui.add_sized(
                            [ui.available_width(), 28.0],
                            egui::TextEdit::singleline(&mut self.stt_cfg.cli_command)
                                .hint_text("whisper-cli or transcribe-cli"),
                        );
                    });
                }
                SttMode::WhisperHttp | SttMode::OpenAiApi => {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Endpoint").size(12.0).color(TEXT_SECONDARY));
                        ui.add_sized(
                            [ui.available_width(), 28.0],
                            egui::TextEdit::singleline(&mut self.stt_cfg.endpoint),
                        );
                    });
                }
            }

            ui.add_space(8.0);
            ui.horizontal(|ui| {
                if ui.button("Test STT").clicked() {
                    self.stt_status = Some(match test_stt(&self.stt_cfg) {
                        Ok(msg) => (true, msg),
                        Err(err) => (false, err.0),
                    });
                }
                if let Some((ok, msg)) = &self.stt_status {
                    ui.label(
                        RichText::new(msg)
                            .size(12.0)
                            .color(if *ok { OK_COLOR } else { WARN_COLOR }),
                    );
                }
            });
        });
    }

    fn render_inspector_tab(&mut self, ui: &mut egui::Ui) {
        Self::card_frame().show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Screen Inspector").size(14.0).strong().color(TEXT_PRIMARY));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Read Screen").clicked() {
                        self.refresh_screen();
                    }
                });
            });
            ui.add_space(6.0);

            if let Some(err) = &self.inspector_error {
                ui.label(RichText::new(err).size(12.5).color(WARN_COLOR));
                return;
            }

            let Some(snap) = self.last_snapshot.clone() else {
                ui.label(RichText::new("Click Read Screen to inspect controls.").color(TEXT_MUTED));
                return;
            };

            ui.label(
                RichText::new(format!(
                    "{} — {} (snapshot #{}, {} elements)",
                    snap.app,
                    snap.window,
                    snap.stamp,
                    snap.elements.len()
                ))
                .size(12.0)
                .color(TEXT_SECONDARY),
            );
            ui.add_space(8.0);

            egui::ScrollArea::vertical().max_height(320.0).show(ui, |ui| {
                for el in &snap.elements {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(format!("#{}", el.id)).monospace().color(TEXT_MUTED));
                        ui.label(RichText::new(&el.name).strong().color(TEXT_PRIMARY));
                        ui.label(
                            RichText::new(format!(
                                "{:?} · ({:.0}, {:.0}, {:.0}x{:.0})",
                                el.role, el.frame.x, el.frame.y, el.frame.width, el.frame.height
                            ))
                            .size(11.5)
                            .color(TEXT_MUTED),
                        );
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.button("Press").clicked() {
                                let req = DriverRequest::PressElement {
                                    snapshot: snap.stamp,
                                    element_id: el.id,
                                };
                                let resp = self.dispatch_active(req);
                                let (ok, detail) = match resp {
                                    DriverResponse::Ok {
                                        result: DriverPayload::Action(a),
                                        ..
                                    } => (true, a.acted),
                                    DriverResponse::Err { error, .. } => (false, error.message),
                                    _ => (false, "unexpected response".to_string()),
                                };
                                self.logs.insert(
                                    0,
                                    LogEntry {
                                        heard: format!("Press #{} ({})", el.id, el.name),
                                        source: "inspector".to_string(),
                                        detail,
                                        ok,
                                        ms: 0,
                                    },
                                );
                                self.refresh_screen();
                            }
                        });
                    });
                    ui.separator();
                }
            });
        });
    }
}

impl eframe::App for HandsFreeApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default()
            .frame(Frame::new().fill(BG_CANVAS).inner_margin(Margin::same(20)))
            .show(ctx, |ui| {
                self.render_header(ui);
                ui.add_space(14.0);
                egui::ScrollArea::vertical().show(ui, |ui| match self.tab {
                    Tab::Control => self.render_control_tab(ui),
                    Tab::Models => self.render_models_tab(ui),
                    Tab::Inspector => self.render_inspector_tab(ui),
                });
            });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([720.0, 560.0])
            .with_min_inner_size([560.0, 440.0])
            .with_title("HandsFree Open · Linux"),
        ..Default::default()
    };
    eframe::run_native(
        "HandsFree Open · Linux",
        options,
        Box::new(|cc| Ok(Box::new(HandsFreeApp::new(cc)))),
    )
}
