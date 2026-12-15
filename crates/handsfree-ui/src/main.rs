use eframe::egui::{
    self, Align, Color32, CornerRadius, FontData, FontDefinitions, FontFamily, Frame, Key, Layout,
    Margin, Pos2, Rect, Response, RichText, Sense, Stroke, StrokeKind, Vec2,
};
use handsfree_brain::{
    list_models, plan_action, test_model, test_stt, ModelConfig, ModelPreset, SttConfig, SttMode,
};
use handsfree_driver_linux::LinuxDriver;
use handsfree_protocol::{
    dispatch, DriverPayload, DriverRequest, DriverResponse, ElementRole, MockDriver, ScreenSnapshot,
};
use std::sync::Arc;
use std::time::Instant;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Appearance {
    Dark,
    Light,
}

#[derive(Debug, Clone, Copy)]
struct Theme {
    sidebar: Color32,
    canvas: Color32,
    card: Color32,
    raised: Color32,
    input: Color32,
    hover: Color32,
    hairline: Color32,
    hairline_strong: Color32,
    text_primary: Color32,
    text_secondary: Color32,
    text_muted: Color32,
    accent: Color32,
    accent_hover: Color32,
    accent_soft: Color32,
    accent_ink: Color32,
    sky: Color32,
    ok: Color32,
    ok_soft: Color32,
    warn: Color32,
    warn_soft: Color32,
    err: Color32,
    err_soft: Color32,
}

impl Theme {
    const fn dark() -> Self {
        Self {
            sidebar: Color32::from_rgb(12, 20, 35),
            canvas: Color32::from_rgb(16, 26, 44),
            card: Color32::from_rgb(22, 35, 57),
            raised: Color32::from_rgb(30, 46, 74),
            input: Color32::from_rgb(11, 18, 32),
            hover: Color32::from_rgb(36, 54, 86),
            hairline: Color32::from_rgb(41, 61, 94),
            hairline_strong: Color32::from_rgb(63, 94, 140),
            text_primary: Color32::from_rgb(243, 247, 255),
            text_secondary: Color32::from_rgb(167, 188, 224),
            text_muted: Color32::from_rgb(128, 153, 194),
            accent: Color32::from_rgb(59, 130, 246),
            accent_hover: Color32::from_rgb(75, 144, 255),
            accent_soft: Color32::from_rgb(26, 49, 88),
            accent_ink: Color32::from_rgb(125, 184, 255),
            sky: Color32::from_rgb(56, 189, 248),
            ok: Color32::from_rgb(74, 222, 128),
            ok_soft: Color32::from_rgb(19, 53, 44),
            warn: Color32::from_rgb(251, 191, 36),
            warn_soft: Color32::from_rgb(59, 46, 22),
            err: Color32::from_rgb(248, 113, 113),
            err_soft: Color32::from_rgb(63, 29, 38),
        }
    }

    const fn light() -> Self {
        Self {
            sidebar: Color32::from_rgb(233, 241, 254),
            canvas: Color32::from_rgb(244, 248, 255),
            card: Color32::WHITE,
            raised: Color32::from_rgb(239, 245, 255),
            input: Color32::from_rgb(248, 251, 255),
            hover: Color32::from_rgb(228, 238, 255),
            hairline: Color32::from_rgb(212, 224, 244),
            hairline_strong: Color32::from_rgb(179, 202, 238),
            text_primary: Color32::from_rgb(15, 23, 42),
            text_secondary: Color32::from_rgb(59, 77, 107),
            text_muted: Color32::from_rgb(93, 113, 145),
            accent: Color32::from_rgb(37, 99, 235),
            accent_hover: Color32::from_rgb(29, 78, 216),
            accent_soft: Color32::from_rgb(225, 237, 255),
            accent_ink: Color32::from_rgb(29, 78, 216),
            sky: Color32::from_rgb(14, 165, 233),
            ok: Color32::from_rgb(21, 128, 61),
            ok_soft: Color32::from_rgb(226, 248, 234),
            warn: Color32::from_rgb(180, 83, 9),
            warn_soft: Color32::from_rgb(254, 243, 199),
            err: Color32::from_rgb(220, 38, 38),
            err_soft: Color32::from_rgb(254, 226, 226),
        }
    }

    const fn for_mode(mode: Appearance) -> Self {
        match mode {
            Appearance::Dark => Self::dark(),
            Appearance::Light => Self::light(),
        }
    }
}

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

const QUICK_COMMANDS: [&str; 4] = [
    "Click Compose",
    "Click Search",
    "Scroll down",
    "Type hello world",
];

struct HandsFreeApp {
    appearance: Appearance,
    tab: Tab,
    active_driver: ActiveDriver,
    listening: bool,
    command_input: String,
    inspector_filter: String,
    inspector_notice: Option<(bool, String)>,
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

fn configure_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();

    let sans_candidates = [
        "/usr/share/fonts/truetype/liberation/LiberationSans-Regular.ttf",
        "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
        "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
        "/usr/share/fonts/truetype/ubuntu/Ubuntu-R.ttf",
        "/usr/share/fonts/opentype/inter/Inter-Regular.otf",
    ];
    for path in sans_candidates {
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert("hf_sans".to_owned(), Arc::new(FontData::from_owned(bytes)));
            if let Some(list) = fonts.families.get_mut(&FontFamily::Proportional) {
                list.insert(0, "hf_sans".to_owned());
            }
            break;
        }
    }

    let mono_candidates = [
        "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
        "/usr/share/fonts/truetype/liberation/LiberationMono-Regular.ttf",
        "/usr/share/fonts/truetype/ubuntu/UbuntuMono-R.ttf",
    ];
    for path in mono_candidates {
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert("hf_mono".to_owned(), Arc::new(FontData::from_owned(bytes)));
            if let Some(list) = fonts.families.get_mut(&FontFamily::Monospace) {
                list.insert(0, "hf_mono".to_owned());
            }
            break;
        }
    }

    ctx.set_fonts(fonts);
}

fn apply_theme(ctx: &egui::Context, mode: Appearance) {
    let t = Theme::for_mode(mode);
    let mut visuals = match mode {
        Appearance::Dark => egui::Visuals::dark(),
        Appearance::Light => egui::Visuals::light(),
    };

    visuals.panel_fill = t.canvas;
    visuals.window_fill = t.card;
    visuals.faint_bg_color = t.raised;
    visuals.extreme_bg_color = t.input;
    visuals.override_text_color = Some(t.text_primary);
    visuals.window_stroke = Stroke::new(1.0_f32, t.hairline);
    visuals.window_corner_radius = CornerRadius::same(12);
    visuals.window_shadow = egui::Shadow::NONE;
    visuals.popup_shadow = egui::Shadow::NONE;

    visuals.selection.bg_fill = t.accent_soft;
    visuals.selection.stroke = Stroke::new(1.0_f32, t.accent);

    visuals.widgets.noninteractive.bg_fill = t.card;
    visuals.widgets.noninteractive.weak_bg_fill = t.raised;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, t.hairline);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, t.text_secondary);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(8);

    visuals.widgets.inactive.bg_fill = t.raised;
    visuals.widgets.inactive.weak_bg_fill = t.raised;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, t.hairline);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, t.text_primary);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(8);
    visuals.widgets.inactive.expansion = 0.0;

    visuals.widgets.hovered.bg_fill = t.hover;
    visuals.widgets.hovered.weak_bg_fill = t.hover;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, t.hairline_strong);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, t.text_primary);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(8);
    visuals.widgets.hovered.expansion = 0.0;

    visuals.widgets.active.bg_fill = t.accent_soft;
    visuals.widgets.active.weak_bg_fill = t.accent_soft;
    visuals.widgets.active.bg_stroke = Stroke::new(1.0_f32, t.accent);
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, t.text_primary);
    visuals.widgets.active.corner_radius = CornerRadius::same(8);
    visuals.widgets.active.expansion = 0.0;

    visuals.widgets.open.bg_fill = t.raised;
    visuals.widgets.open.weak_bg_fill = t.raised;
    visuals.widgets.open.bg_stroke = Stroke::new(1.0_f32, t.accent);
    visuals.widgets.open.fg_stroke = Stroke::new(1.0_f32, t.text_primary);
    visuals.widgets.open.corner_radius = CornerRadius::same(8);

    ctx.set_visuals(visuals);
    ctx.style_mut(|s| {
        s.spacing.item_spacing = Vec2::new(8.0, 8.0);
        s.spacing.button_padding = Vec2::new(12.0, 6.0);
        s.spacing.interact_size = Vec2::new(36.0, 28.0);
        s.spacing.text_edit_width = 240.0;
        s.visuals.text_cursor.stroke = Stroke::new(1.5_f32, t.accent);
    });
}

fn short_preset_label(preset: ModelPreset) -> &'static str {
    match preset {
        ModelPreset::Ollama => "Ollama",
        ModelPreset::LmStudio => "LM Studio",
        ModelPreset::LlamaCpp => "llama.cpp",
        ModelPreset::OpenRouter => "OpenRouter",
        ModelPreset::OpenAi => "OpenAI",
        ModelPreset::Custom => "Custom",
    }
}

fn short_stt_label(mode: SttMode) -> &'static str {
    match mode {
        SttMode::WhisperHttp => "Whisper HTTP",
        SttMode::LocalCli => "Local CLI",
        SttMode::OpenAiApi => "OpenAI API",
    }
}

fn role_label(role: &ElementRole) -> String {
    match role {
        ElementRole::Button => "Button".to_owned(),
        ElementRole::TextField => "Input".to_owned(),
        ElementRole::Link => "Link".to_owned(),
        ElementRole::Checkbox => "Checkbox".to_owned(),
        ElementRole::MenuItem => "Menu".to_owned(),
        ElementRole::Tab => "Tab".to_owned(),
        ElementRole::Slider => "Slider".to_owned(),
        ElementRole::ListItem => "Item".to_owned(),
        ElementRole::Window => "Window".to_owned(),
        ElementRole::StaticText => "Text".to_owned(),
        ElementRole::Other(s) => s.clone(),
    }
}

impl HandsFreeApp {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        configure_fonts(&cc.egui_ctx);
        let appearance = Appearance::Dark;
        apply_theme(&cc.egui_ctx, appearance);

        let mut app = Self {
            appearance,
            tab: Tab::Control,
            active_driver: ActiveDriver::Mock,
            listening: false,
            command_input: String::from("Click Compose"),
            inspector_filter: String::new(),
            inspector_notice: None,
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

    fn theme(&self) -> Theme {
        Theme::for_mode(self.appearance)
    }

    fn set_appearance(&mut self, ctx: &egui::Context, mode: Appearance) {
        if self.appearance != mode {
            self.appearance = mode;
            apply_theme(ctx, mode);
        }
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
        let trimmed = phrase.trim().to_owned();
        if trimmed.is_empty() {
            return;
        }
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
                        heard: trimmed,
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

        let (req, source) = match plan_action(&trimmed, &snap, shot.as_ref(), &self.model_cfg) {
            Ok(pair) => pair,
            Err(err) => {
                self.logs.insert(
                    0,
                    LogEntry {
                        heard: trimmed,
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
                        heard: trimmed,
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
                        heard: trimmed,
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

    fn card_frame(&self, pad: i8) -> Frame {
        let t = self.theme();
        Frame::new()
            .fill(t.card)
            .stroke(Stroke::new(1.0_f32, t.hairline))
            .corner_radius(CornerRadius::same(12))
            .inner_margin(Margin::same(pad))
    }

    fn primary_button(&self, label: &str, size: Vec2) -> egui::Button<'static> {
        let t = self.theme();
        egui::Button::new(
            RichText::new(label.to_owned())
                .size(13.0)
                .color(Color32::WHITE),
        )
        .fill(t.accent)
        .stroke(Stroke::new(1.0_f32, t.accent_hover))
        .corner_radius(CornerRadius::same(8))
        .min_size(size)
    }

    fn secondary_button(&self, label: &str, size: Vec2) -> egui::Button<'static> {
        let t = self.theme();
        egui::Button::new(
            RichText::new(label.to_owned())
                .size(12.5)
                .color(t.text_primary),
        )
        .fill(t.raised)
        .stroke(Stroke::new(1.0_f32, t.hairline))
        .corner_radius(CornerRadius::same(8))
        .min_size(size)
    }

    fn paint_brand_mark(ui: &mut egui::Ui, t: Theme) {
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(32.0), Sense::hover());
        let p = ui.painter();
        p.rect_filled(rect, CornerRadius::same(8), t.accent);

        let c = rect.center();
        let stroke = Stroke::new(1.75_f32, Color32::WHITE);
        // Clean flat sound-wave / voice-ring geometric glyph (no glow, no gradient).
        p.line_segment(
            [Pos2::new(c.x - 6.5, c.y - 3.0), Pos2::new(c.x - 6.5, c.y + 3.0)],
            stroke,
        );
        p.line_segment(
            [Pos2::new(c.x - 2.2, c.y - 6.5), Pos2::new(c.x - 2.2, c.y + 6.5)],
            stroke,
        );
        p.line_segment(
            [Pos2::new(c.x + 2.2, c.y - 4.5), Pos2::new(c.x + 2.2, c.y + 4.5)],
            stroke,
        );
        p.circle_filled(Pos2::new(c.x + 6.5, c.y), 2.0, Color32::WHITE);
    }

    fn paint_nav_icon(painter: &egui::Painter, rect: Rect, tab: Tab, color: Color32) {
        let c = rect.center();
        let s = Stroke::new(1.5_f32, color);
        match tab {
            Tab::Control => {
                // Terminal / command chevron + line
                painter.line_segment(
                    [Pos2::new(c.x - 5.0, c.y - 3.5), Pos2::new(c.x - 1.5, c.y)],
                    s,
                );
                painter.line_segment(
                    [Pos2::new(c.x - 1.5, c.y), Pos2::new(c.x - 5.0, c.y + 3.5)],
                    s,
                );
                painter.line_segment(
                    [Pos2::new(c.x + 0.5, c.y + 3.5), Pos2::new(c.x + 5.5, c.y + 3.5)],
                    s,
                );
            }
            Tab::Models => {
                // Stacked layers / model sliders
                painter.line_segment(
                    [Pos2::new(c.x - 5.5, c.y - 3.5), Pos2::new(c.x + 5.5, c.y - 3.5)],
                    s,
                );
                painter.circle_filled(Pos2::new(c.x - 2.0, c.y - 3.5), 2.0, color);
                painter.line_segment(
                    [Pos2::new(c.x - 5.5, c.y + 3.5), Pos2::new(c.x + 5.5, c.y + 3.5)],
                    s,
                );
                painter.circle_filled(Pos2::new(c.x + 2.5, c.y + 3.5), 2.0, color);
            }
            Tab::Inspector => {
                // Rounded target frame
                let box_rect = Rect::from_center_size(c, Vec2::new(11.0, 9.0));
                painter.rect_stroke(box_rect, CornerRadius::same(2), s, StrokeKind::Inside);
                painter.circle_filled(c, 1.5, color);
            }
        }
    }

    fn nav_row(&self, ui: &mut egui::Ui, tab: Tab, label: &str) -> Response {
        let t = self.theme();
        let selected = self.tab == tab;
        let desired = Vec2::new(ui.available_width(), 36.0);
        let (rect, resp) = ui.allocate_exact_size(desired, Sense::click());
        let p = ui.painter();

        if selected {
            p.rect(
                rect,
                CornerRadius::same(8),
                t.card,
                Stroke::new(1.0_f32, t.hairline),
                StrokeKind::Inside,
            );
            let bar = Rect::from_min_size(
                Pos2::new(rect.left() + 4.0, rect.center().y - 8.0),
                Vec2::new(3.0, 16.0),
            );
            p.rect_filled(bar, CornerRadius::same(2), t.accent);
        } else if resp.hovered() {
            p.rect_filled(rect, CornerRadius::same(8), t.hover);
        }

        let icon_color = if selected { t.accent_ink } else { t.text_muted };
        let icon_rect = Rect::from_center_size(
            Pos2::new(rect.left() + 22.0, rect.center().y),
            Vec2::splat(16.0),
        );
        Self::paint_nav_icon(p, icon_rect, tab, icon_color);

        let text_color = if selected {
            t.text_primary
        } else {
            t.text_secondary
        };
        p.text(
            Pos2::new(rect.left() + 38.0, rect.center().y),
            egui::Align2::LEFT_CENTER,
            label,
            egui::FontId::proportional(13.5),
            text_color,
        );

        resp
    }

    fn segmented_pair<T: Copy + PartialEq>(
        &self,
        ui: &mut egui::Ui,
        current: T,
        left: (T, &str),
        right: (T, &str),
    ) -> Option<T> {
        let t = self.theme();
        let mut chosen = None;
        Frame::new()
            .fill(t.input)
            .stroke(Stroke::new(1.0_f32, t.hairline))
            .corner_radius(CornerRadius::same(8))
            .inner_margin(Margin::same(3))
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing = Vec2::new(3.0, 0.0);
                let seg_w = ((ui.available_width() - 3.0) / 2.0).max(56.0);
                ui.horizontal(|ui| {
                    for (val, label) in [left, right] {
                        let active = current == val;
                        let (rect, resp) =
                            ui.allocate_exact_size(Vec2::new(seg_w, 26.0), Sense::click());
                        let p = ui.painter();
                        if active {
                            p.rect(
                                rect,
                                CornerRadius::same(6),
                                t.card,
                                Stroke::new(1.0_f32, t.hairline_strong),
                                StrokeKind::Inside,
                            );
                        } else if resp.hovered() {
                            p.rect_filled(rect, CornerRadius::same(6), t.hover);
                        }
                        p.text(
                            rect.center(),
                            egui::Align2::CENTER_CENTER,
                            label,
                            egui::FontId::proportional(12.0),
                            if active {
                                t.text_primary
                            } else {
                                t.text_muted
                            },
                        );
                        if resp.clicked() {
                            chosen = Some(val);
                        }
                    }
                });
            });
        chosen
    }

    fn status_pill(&self, ui: &mut egui::Ui, ok: bool, text: &str) {
        let t = self.theme();
        let (bg, fg) = if ok {
            (t.ok_soft, t.ok)
        } else {
            (t.warn_soft, t.warn)
        };
        Frame::new()
            .fill(bg)
            .stroke(Stroke::new(1.0_f32, fg.gamma_multiply(0.45)))
            .corner_radius(CornerRadius::same(6))
            .inner_margin(Margin::symmetric(10, 5))
            .show(ui, |ui| {
                ui.label(RichText::new(text).size(12.0).color(fg));
            });
    }

    fn styled_text_edit(
        t: Theme,
        ui: &mut egui::Ui,
        value: &mut String,
        hint: &str,
        width: f32,
        height: f32,
        password: bool,
    ) -> Response {
        let mut edit = egui::TextEdit::singleline(value)
            .hint_text(RichText::new(hint).color(t.text_muted))
            .margin(Margin::symmetric(10, 8))
            .vertical_align(Align::Center);
        if password {
            edit = edit.password(true);
        }
        ui.add_sized([width.max(120.0), height], edit)
    }

    fn render_sidebar(&mut self, ctx: &egui::Context) {
        let t = self.theme();
        egui::SidePanel::left("hf_sidebar")
            .exact_width(224.0)
            .resizable(false)
            .frame(
                Frame::new()
                    .fill(t.sidebar)
                    .stroke(Stroke::new(1.0_f32, t.hairline))
                    .inner_margin(Margin::symmetric(16, 20)),
            )
            .show(ctx, |ui| {
                // Brand row
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(10.0, 0.0);
                    Self::paint_brand_mark(ui, t);
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(0.0, 2.0);
                        ui.label(
                            RichText::new("HandsFree Open")
                                .size(14.5)
                                .color(t.text_primary),
                        );
                        ui.label(
                            RichText::new(format!("Linux · {}", self.linux.session().as_str()))
                                .size(11.5)
                                .color(t.text_muted),
                        );
                    });
                });

                ui.add_space(24.0);
                ui.label(RichText::new("Workspace").size(11.5).color(t.text_muted));
                ui.add_space(6.0);

                ui.spacing_mut().item_spacing = Vec2::new(0.0, 4.0);
                for (tab, label) in [
                    (Tab::Control, "Control"),
                    (Tab::Models, "Models & STT"),
                    (Tab::Inspector, "Screen Inspector"),
                ] {
                    if self.nav_row(ui, tab, label).clicked() {
                        self.tab = tab;
                        if tab == Tab::Inspector {
                            self.refresh_screen();
                        }
                    }
                }

                ui.add_space(24.0);
                ui.label(RichText::new("Driver").size(11.5).color(t.text_muted));
                ui.add_space(6.0);
                if let Some(next_driver) = self.segmented_pair(
                    ui,
                    self.active_driver,
                    (ActiveDriver::Mock, "Mock"),
                    (ActiveDriver::Linux, "Linux"),
                ) {
                    if self.active_driver != next_driver {
                        self.active_driver = next_driver;
                        self.inspector_notice = None;
                        self.refresh_screen();
                    }
                }
                ui.add_space(6.0);
                let driver_caption = match self.active_driver {
                    ActiveDriver::Mock => "Built-in sample desktop",
                    ActiveDriver::Linux => "AT-SPI2 / Wayland bridge",
                };
                ui.label(RichText::new(driver_caption).size(11.5).color(t.text_muted));

                // Bottom footer anchored cleanly
                ui.with_layout(Layout::bottom_up(Align::LEFT), |ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(0.0, 8.0);
                    ui.label(
                        RichText::new("Apache-2.0 · v0.1.0")
                            .size(11.0)
                            .monospace()
                            .color(t.text_muted),
                    );
                    if let Some(next_mode) = self.segmented_pair(
                        ui,
                        self.appearance,
                        (Appearance::Dark, "Dark"),
                        (Appearance::Light, "Light"),
                    ) {
                        self.set_appearance(ctx, next_mode);
                    }
                    ui.label(RichText::new("Appearance").size(11.5).color(t.text_muted));
                });
            });
    }

    fn render_page_header(&mut self, ui: &mut egui::Ui) {
        let t = self.theme();
        let (title, subtitle) = match self.tab {
            Tab::Control => (
                "Control",
                "Run spoken or typed commands against the active desktop driver",
            ),
            Tab::Models => (
                "Models & STT",
                "Bring your own local or cloud vision model and speech backend",
            ),
            Tab::Inspector => (
                "Screen Inspector",
                "Inspect live accessibility controls and trigger actions directly",
            ),
        };

        ui.horizontal(|ui| {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(0.0, 2.0);
                ui.label(RichText::new(title).size(22.0).color(t.text_primary));
                ui.label(RichText::new(subtitle).size(12.5).color(t.text_secondary));
            });

            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                match self.tab {
                    Tab::Control => {
                        let btn = if self.listening {
                            egui::Button::new(
                                RichText::new("Stop listening")
                                    .size(13.0)
                                    .color(t.accent_ink),
                            )
                            .fill(t.accent_soft)
                            .stroke(Stroke::new(1.0_f32, t.accent))
                            .corner_radius(CornerRadius::same(8))
                            .min_size(Vec2::new(124.0, 34.0))
                        } else {
                            self.primary_button("Start listening", Vec2::new(124.0, 34.0))
                        };
                        if ui.add(btn).clicked() {
                            self.listening = !self.listening;
                        }

                        ui.add_space(4.0);
                        // Signature live status dot pill
                        let dot_color = if self.listening { t.sky } else { t.ok };
                        let status_text = if self.listening { "Listening" } else { "Ready" };
                        Frame::new()
                            .fill(t.card)
                            .stroke(Stroke::new(1.0_f32, t.hairline))
                            .corner_radius(CornerRadius::same(8))
                            .inner_margin(Margin::symmetric(10, 7))
                            .show(ui, |ui| {
                                ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                                    ui.spacing_mut().item_spacing = Vec2::new(6.0, 0.0);
                                    let (dot_rect, _) =
                                        ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                                    ui.painter().circle_filled(dot_rect.center(), 3.5, dot_color);
                                    ui.label(
                                        RichText::new(status_text)
                                            .size(12.0)
                                            .color(t.text_secondary),
                                    );
                                });
                            });
                    }
                    Tab::Models => {
                        let summary = format!(
                            "{} · {}",
                            short_preset_label(self.model_cfg.preset),
                            if self.model_cfg.model.is_empty() {
                                "unset"
                            } else {
                                self.model_cfg.model.as_str()
                            }
                        );
                        Frame::new()
                            .fill(t.card)
                            .stroke(Stroke::new(1.0_f32, t.hairline))
                            .corner_radius(CornerRadius::same(8))
                            .inner_margin(Margin::symmetric(10, 7))
                            .show(ui, |ui| {
                                ui.label(
                                    RichText::new(summary)
                                        .size(11.5)
                                        .monospace()
                                        .color(t.text_secondary),
                                );
                            });
                    }
                    Tab::Inspector => {
                        if ui
                            .add(self.secondary_button("Refresh screen", Vec2::new(116.0, 34.0)))
                            .clicked()
                        {
                            self.inspector_notice = None;
                            self.refresh_screen();
                        }
                    }
                }
            });
        });
    }

    fn render_control_tab(&mut self, ui: &mut egui::Ui) {
        let t = self.theme();

        // Card 1: Command runner
        self.card_frame(16).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            let mut trigger_phrase: Option<String> = None;

            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(8.0, 0.0);
                let input_w = (ui.available_width() - 96.0).max(160.0);
                let resp = Self::styled_text_edit(
                    t,
                    ui,
                    &mut self.command_input,
                    "Try Click Compose, Scroll down, or Type hello",
                    input_w,
                    38.0,
                    false,
                );
                if resp.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                    trigger_phrase = Some(self.command_input.clone());
                }
                if ui
                    .add(self.primary_button("Run", Vec2::new(88.0, 38.0)))
                    .clicked()
                {
                    trigger_phrase = Some(self.command_input.clone());
                }
            });

            ui.add_space(12.0);
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                ui.label(RichText::new("Quick try").size(12.0).color(t.text_muted));
                for sample in QUICK_COMMANDS {
                    let chip = egui::Button::new(
                        RichText::new(sample).size(12.0).color(t.text_secondary),
                    )
                    .fill(t.raised)
                    .stroke(Stroke::new(1.0_f32, t.hairline))
                    .corner_radius(CornerRadius::same(6))
                    .min_size(Vec2::new(0.0, 26.0));
                    if ui.add(chip).clicked() {
                        self.command_input = sample.to_owned();
                        trigger_phrase = Some(sample.to_owned());
                    }
                }
            });

            if self.listening {
                ui.add_space(12.0);
                Frame::new()
                    .fill(t.accent_soft)
                    .stroke(Stroke::new(1.0_f32, t.accent.gamma_multiply(0.55)))
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(Margin::symmetric(12, 8))
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(8.0, 0.0);
                            let (dot_rect, _) =
                                ui.allocate_exact_size(Vec2::splat(8.0), Sense::hover());
                            ui.painter().circle_filled(dot_rect.center(), 3.5, t.sky);
                            ui.label(
                                RichText::new(
                                    "Mic capture hook armed · connect PipeWire or cpal audio input to handsfree-brain STT for live voice",
                                )
                                .size(12.0)
                                .color(t.accent_ink),
                            );
                        });
                    });
            }

            if let Some(phrase) = trigger_phrase {
                self.run_command(phrase);
            }
        });

        ui.add_space(16.0);

        // Card 2: Full-height Action Log (eliminates dead empty space)
        let remaining_h = ui.available_height().max(180.0);
        self.card_frame(16).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.set_min_height((remaining_h - 32.0).max(148.0));

            ui.horizontal(|ui| {
                ui.label(RichText::new("Action log").size(14.0).color(t.text_primary));
                let run_count = match self.logs.len() {
                    0 => "Empty".to_owned(),
                    1 => "1 run".to_owned(),
                    n => format!("{n} runs"),
                };
                ui.label(
                    RichText::new(run_count)
                        .size(11.5)
                        .monospace()
                        .color(t.text_muted),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if !self.logs.is_empty()
                        && ui
                            .add(self.secondary_button("Clear", Vec2::new(64.0, 26.0)))
                            .clicked()
                    {
                        self.logs.clear();
                    }
                    if let Some(snap) = &self.last_snapshot {
                        ui.label(
                            RichText::new(format!(
                                "{} · {} controls",
                                snap.app,
                                snap.elements.len()
                            ))
                            .size(11.5)
                            .monospace()
                            .color(t.text_muted),
                        );
                    }
                });
            });

            ui.add_space(10.0);
            let divider_rect = ui.allocate_space(Vec2::new(ui.available_width(), 1.0)).1;
            ui.painter()
                .line_segment([divider_rect.left_center(), divider_rect.right_center()], Stroke::new(1.0_f32, t.hairline));
            ui.add_space(10.0);

            if self.logs.is_empty() {
                let empty_h = (ui.available_height() - 16.0).max(96.0);
                ui.allocate_ui_with_layout(
                    Vec2::new(ui.available_width(), empty_h),
                    Layout::centered_and_justified(egui::Direction::TopDown),
                    |ui| {
                        ui.vertical_centered(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(0.0, 6.0);
                            ui.label(
                                RichText::new("No commands run yet")
                                    .size(14.0)
                                    .color(t.text_primary),
                            );
                            ui.label(
                                RichText::new(
                                    "Click one of the quick commands above or type a phrase to trace the pipeline",
                                )
                                .size(12.5)
                                .color(t.text_muted),
                            );
                        });
                    },
                );
            } else {
                let scroll_h = ui.available_height().max(120.0);
                egui::ScrollArea::vertical()
                    .max_height(scroll_h)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(0.0, 6.0);
                        for entry in &self.logs {
                            Frame::new()
                                .fill(t.raised)
                                .stroke(Stroke::new(1.0_f32, t.hairline))
                                .corner_radius(CornerRadius::same(8))
                                .inner_margin(Margin::symmetric(12, 9))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        ui.spacing_mut().item_spacing = Vec2::new(8.0, 0.0);
                                        let (badge_bg, badge_fg, badge_txt) = if entry.ok {
                                            (t.ok_soft, t.ok, "OK")
                                        } else {
                                            (t.err_soft, t.err, "ERR")
                                        };
                                        Frame::new()
                                            .fill(badge_bg)
                                            .corner_radius(CornerRadius::same(5))
                                            .inner_margin(Margin::symmetric(7, 2))
                                            .show(ui, |ui| {
                                                ui.label(
                                                    RichText::new(badge_txt)
                                                        .size(11.0)
                                                        .monospace()
                                                        .color(badge_fg),
                                                );
                                            });

                                        ui.label(
                                            RichText::new(format!("\"{}\"", entry.heard))
                                                .size(13.0)
                                                .color(t.text_primary),
                                        );
                                        ui.label(
                                            RichText::new("->").size(12.0).color(t.text_muted),
                                        );
                                        ui.label(
                                            RichText::new(&entry.detail)
                                                .size(12.5)
                                                .color(t.text_secondary),
                                        );

                                        ui.with_layout(
                                            Layout::right_to_left(Align::Center),
                                            |ui| {
                                                ui.label(
                                                    RichText::new(format!(
                                                        "{} · {} ms",
                                                        entry.source, entry.ms
                                                    ))
                                                    .size(11.5)
                                                    .monospace()
                                                    .color(t.text_muted),
                                                );
                                            },
                                        );
                                    });
                                });
                        }
                    });
            }
        });
    }

    fn render_models_tab(&mut self, ui: &mut egui::Ui) {
        let t = self.theme();

        egui::ScrollArea::vertical()
            .auto_shrink([false, false])
            .show(ui, |ui| {
                // Card 1: Vision & Action model
                self.card_frame(20).show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.label(
                        RichText::new("Vision & Action model")
                            .size(15.0)
                            .color(t.text_primary),
                    );
                    ui.add_space(2.0);
                    ui.label(
                        RichText::new(
                            "Connect Ollama, LM Studio, llama.cpp, or any OpenAI-compatible endpoint",
                        )
                        .size(12.5)
                        .color(t.text_secondary),
                    );

                    ui.add_space(16.0);
                    ui.label(RichText::new("Provider").size(12.0).color(t.text_muted));
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                        for preset in ModelPreset::ALL {
                            let active = self.model_cfg.preset == preset;
                            let pill = egui::Button::new(
                                RichText::new(short_preset_label(preset)).size(12.5).color(
                                    if active {
                                        t.accent_ink
                                    } else {
                                        t.text_secondary
                                    },
                                ),
                            )
                            .fill(if active { t.accent_soft } else { t.raised })
                            .stroke(Stroke::new(
                                1.0_f32,
                                if active { t.accent } else { t.hairline },
                            ))
                            .corner_radius(CornerRadius::same(8))
                            .min_size(Vec2::new(0.0, 30.0));
                            if ui.add(pill).clicked() && !active {
                                self.model_cfg.preset = preset;
                                self.model_cfg.base_url = preset.default_base_url().to_string();
                                if let Some(first) = preset.suggested_models().first() {
                                    self.model_cfg.model = (*first).to_string();
                                } else {
                                    self.model_cfg.model.clear();
                                }
                                self.discovered_models.clear();
                                self.model_status = None;
                            }
                        }
                    });

                    ui.add_space(16.0);
                    ui.label(RichText::new("Base URL").size(12.0).color(t.text_muted));
                    ui.add_space(6.0);
                    let full_w = ui.available_width();
                    Self::styled_text_edit(
                        t,
                        ui,
                        &mut self.model_cfg.base_url,
                        "http://127.0.0.1:11434/v1",
                        full_w,
                        34.0,
                        false,
                    );

                    ui.add_space(14.0);
                    ui.label(RichText::new("Model ID").size(12.0).color(t.text_muted));
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(8.0, 0.0);
                        let field_w = (ui.available_width() - 132.0).max(160.0);
                        Self::styled_text_edit(
                            t,
                            ui,
                            &mut self.model_cfg.model,
                            "Type or select a model ID",
                            field_w,
                            34.0,
                            false,
                        );
                        if ui
                            .add(self.secondary_button("Refresh models", Vec2::new(124.0, 34.0)))
                            .clicked()
                        {
                            match list_models(&self.model_cfg) {
                                Ok(list) => {
                                    let count = list.len();
                                    if let Some(first) = list.first() {
                                        if self.model_cfg.model.trim().is_empty() {
                                            self.model_cfg.model = first.clone();
                                        }
                                    }
                                    self.discovered_models = list;
                                    self.model_status = Some((
                                        true,
                                        format!("Found {count} models on server"),
                                    ));
                                }
                                Err(e) => self.model_status = Some((false, e.0)),
                            }
                        }
                    });

                    let mut suggestions: Vec<String> = self
                        .model_cfg
                        .preset
                        .suggested_models()
                        .iter()
                        .map(|s| (*s).to_string())
                        .collect();
                    for m in &self.discovered_models {
                        if !suggestions.contains(m) {
                            suggestions.push(m.clone());
                        }
                    }
                    if !suggestions.is_empty() {
                        ui.add_space(8.0);
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                            for m in &suggestions {
                                let selected = self.model_cfg.model == *m;
                                let chip = egui::Button::new(
                                    RichText::new(m).size(11.5).monospace().color(if selected {
                                        t.accent_ink
                                    } else {
                                        t.text_muted
                                    }),
                                )
                                .fill(if selected { t.accent_soft } else { t.input })
                                .stroke(Stroke::new(
                                    1.0_f32,
                                    if selected { t.accent } else { t.hairline },
                                ))
                                .corner_radius(CornerRadius::same(6))
                                .min_size(Vec2::new(0.0, 24.0));
                                if ui.add(chip).clicked() {
                                    self.model_cfg.model = m.clone();
                                }
                            }
                        });
                    }

                    if self.model_cfg.preset.needs_api_key() || !self.model_cfg.api_key.is_empty() {
                        ui.add_space(14.0);
                        ui.label(RichText::new("API key").size(12.0).color(t.text_muted));
                        ui.add_space(6.0);
                        let w = ui.available_width();
                        Self::styled_text_edit(
                            t,
                            ui,
                            &mut self.model_cfg.api_key,
                            "Paste your provider API key",
                            w,
                            34.0,
                            true,
                        );
                    }

                    ui.add_space(14.0);
                    ui.checkbox(
                        &mut self.model_cfg.send_screenshot,
                        RichText::new(
                            "Attach screenshot for vision grounding when supported by driver",
                        )
                        .size(12.5)
                        .color(t.text_secondary),
                    );

                    ui.add_space(16.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(10.0, 8.0);
                        if ui
                            .add(self.primary_button("Test model", Vec2::new(108.0, 34.0)))
                            .clicked()
                        {
                            self.model_status = Some(match test_model(&self.model_cfg) {
                                Ok(msg) => (true, msg),
                                Err(err) => (false, err.0),
                            });
                        }
                        if let Some((ok, msg)) = &self.model_status {
                            self.status_pill(ui, *ok, msg);
                        }
                    });
                });

                ui.add_space(16.0);

                // Card 2: Speech-to-Text
                self.card_frame(20).show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    ui.label(
                        RichText::new("Speech-to-Text")
                            .size(15.0)
                            .color(t.text_primary),
                    );
                    ui.add_space(2.0);
                    ui.label(
                        RichText::new(
                            "Plug in whisper.cpp server, faster-whisper, a local CLI, or an OpenAI-compatible API",
                        )
                        .size(12.5)
                        .color(t.text_secondary),
                    );

                    ui.add_space(16.0);
                    ui.label(RichText::new("Backend").size(12.0).color(t.text_muted));
                    ui.add_space(6.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
                        for mode in SttMode::ALL {
                            let active = self.stt_cfg.mode == mode;
                            let pill = egui::Button::new(
                                RichText::new(short_stt_label(mode)).size(12.5).color(
                                    if active {
                                        t.accent_ink
                                    } else {
                                        t.text_secondary
                                    },
                                ),
                            )
                            .fill(if active { t.accent_soft } else { t.raised })
                            .stroke(Stroke::new(
                                1.0_f32,
                                if active { t.accent } else { t.hairline },
                            ))
                            .corner_radius(CornerRadius::same(8))
                            .min_size(Vec2::new(0.0, 30.0));
                            if ui.add(pill).clicked() && !active {
                                self.stt_cfg.mode = mode;
                                self.stt_status = None;
                            }
                        }
                    });

                    ui.add_space(14.0);
                    let w = ui.available_width();
                    match self.stt_cfg.mode {
                        SttMode::LocalCli => {
                            ui.label(RichText::new("CLI command").size(12.0).color(t.text_muted));
                            ui.add_space(6.0);
                            Self::styled_text_edit(
                                t,
                                ui,
                                &mut self.stt_cfg.cli_command,
                                "whisper-cli or transcribe-cli",
                                w,
                                34.0,
                                false,
                            );
                        }
                        SttMode::WhisperHttp | SttMode::OpenAiApi => {
                            ui.label(RichText::new("Endpoint").size(12.0).color(t.text_muted));
                            ui.add_space(6.0);
                            Self::styled_text_edit(
                                t,
                                ui,
                                &mut self.stt_cfg.endpoint,
                                "http://127.0.0.1:8178/inference",
                                w,
                                34.0,
                                false,
                            );
                        }
                    }

                    ui.add_space(16.0);
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(10.0, 8.0);
                        if ui
                            .add(self.secondary_button("Test STT", Vec2::new(96.0, 34.0)))
                            .clicked()
                        {
                            self.stt_status = Some(match test_stt(&self.stt_cfg) {
                                Ok(msg) => (true, msg),
                                Err(err) => (false, err.0),
                            });
                        }
                        if let Some((ok, msg)) = &self.stt_status {
                            self.status_pill(ui, *ok, msg);
                        }
                    });
                });
            });
    }

    fn render_inspector_tab(&mut self, ui: &mut egui::Ui) {
        let t = self.theme();
        let remaining_h = ui.available_height().max(240.0);

        self.card_frame(16).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.set_min_height((remaining_h - 32.0).max(208.0));

            if let Some(err) = &self.inspector_error {
                self.status_pill(ui, false, err);
                ui.add_space(12.0);
                ui.label(
                    RichText::new(
                        "Switch to Mock in the sidebar to test locally, or verify AT-SPI2 accessibility is enabled for this Linux session",
                    )
                    .size(12.5)
                    .color(t.text_secondary),
                );
                return;
            }

            let Some(snap) = self.last_snapshot.clone() else {
                ui.label(
                    RichText::new("Click Refresh screen to read the active window controls")
                        .size(13.0)
                        .color(t.text_muted),
                );
                return;
            };

            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("{} — {}", snap.app, snap.window))
                        .size(14.5)
                        .color(t.text_primary),
                );
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!(
                            "snapshot #{} · {} controls",
                            snap.stamp,
                            snap.elements.len()
                        ))
                        .size(11.5)
                        .monospace()
                        .color(t.text_muted),
                    );
                });
            });

            if let Some((ok, note)) = &self.inspector_notice {
                ui.add_space(8.0);
                self.status_pill(ui, *ok, note);
            }

            ui.add_space(12.0);
            let search_w = ui.available_width();
            Self::styled_text_edit(
                t,
                ui,
                &mut self.inspector_filter,
                "Filter controls by name or role",
                search_w,
                34.0,
                false,
            );

            ui.add_space(12.0);
            let filter = self.inspector_filter.trim().to_lowercase();
            let scroll_h = ui.available_height().max(160.0);
            let mut pressed_target: Option<(u32, String)> = None;

            egui::ScrollArea::vertical()
                .max_height(scroll_h)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(0.0, 6.0);
                    let mut shown = 0usize;
                    for el in &snap.elements {
                        let role_str = role_label(&el.role);
                        if !filter.is_empty()
                            && !el.name.to_lowercase().contains(&filter)
                            && !role_str.to_lowercase().contains(&filter)
                        {
                            continue;
                        }
                        shown += 1;

                        Frame::new()
                            .fill(t.raised)
                            .stroke(Stroke::new(1.0_f32, t.hairline))
                            .corner_radius(CornerRadius::same(8))
                            .inner_margin(Margin::symmetric(12, 8))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing = Vec2::new(8.0, 0.0);
                                    ui.add_sized(
                                        [32.0, 20.0],
                                        egui::Label::new(
                                            RichText::new(format!("#{}", el.id))
                                                .size(11.5)
                                                .monospace()
                                                .color(t.text_muted),
                                        ),
                                    );
                                    ui.label(
                                        RichText::new(&el.name)
                                            .size(13.0)
                                            .color(t.text_primary),
                                    );
                                    Frame::new()
                                        .fill(t.accent_soft)
                                        .corner_radius(CornerRadius::same(5))
                                        .inner_margin(Margin::symmetric(7, 2))
                                        .show(ui, |ui| {
                                            ui.label(
                                                RichText::new(&role_str)
                                                    .size(11.0)
                                                    .color(t.accent_ink),
                                            );
                                        });

                                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                        if ui
                                            .add(self.secondary_button(
                                                "Press",
                                                Vec2::new(62.0, 26.0),
                                            ))
                                            .clicked()
                                        {
                                            pressed_target = Some((el.id, el.name.clone()));
                                        }
                                        ui.add_space(6.0);
                                        ui.label(
                                            RichText::new(format!(
                                                "{:.0}, {:.0} · {:.0}x{:.0}",
                                                el.frame.x,
                                                el.frame.y,
                                                el.frame.width,
                                                el.frame.height
                                            ))
                                            .size(11.5)
                                            .monospace()
                                            .color(t.text_muted),
                                        );
                                    });
                                });
                            });
                    }

                    if shown == 0 {
                        ui.add_space(16.0);
                        ui.label(
                            RichText::new("No matching controls")
                                .size(13.0)
                                .color(t.text_muted),
                        );
                    }
                });

            if let Some((el_id, el_name)) = pressed_target {
                let req = DriverRequest::PressElement {
                    snapshot: snap.stamp,
                    element_id: el_id,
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
                self.inspector_notice = Some((ok, format!("#{el_id} ({el_name}) -> {detail}")));
                self.logs.insert(
                    0,
                    LogEntry {
                        heard: format!("Press #{el_id} ({el_name})"),
                        source: "inspector".to_string(),
                        detail,
                        ok,
                        ms: 0,
                    },
                );
                self.refresh_screen();
            }
        });
    }
}

impl eframe::App for HandsFreeApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.render_sidebar(ctx);

        let t = self.theme();
        egui::CentralPanel::default()
            .frame(Frame::new().fill(t.canvas).inner_margin(Margin::same(24)))
            .show(ctx, |ui| {
                self.render_page_header(ui);
                ui.add_space(16.0);
                match self.tab {
                    Tab::Control => self.render_control_tab(ui),
                    Tab::Models => self.render_models_tab(ui),
                    Tab::Inspector => self.render_inspector_tab(ui),
                }
            });
    }
}

fn main() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([920.0, 620.0])
            .with_min_inner_size([740.0, 500.0])
            .with_title("HandsFree Open · Linux"),
        ..Default::default()
    };
    eframe::run_native(
        "HandsFree Open · Linux",
        options,
        Box::new(|cc| Ok(Box::new(HandsFreeApp::new(cc)))),
    )
}
