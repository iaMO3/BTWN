use crate::lan::{DeviceIcon, DeviceKind, DeviceStyle};
use crate::{Between, Command, Mode, Phase, Status};
use eframe::egui::{
    self, Align, Color32, Layout, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, Vec2, pos2, vec2,
};
use serde::{Deserialize, Serialize};
use std::{f32::consts::TAU, time::Duration};

const BLUE: Color32 = Color32::from_rgb(0, 112, 246);
const GREEN: Color32 = Color32::from_rgb(57, 190, 91);
const BACKDROP: u8 = 70;

#[derive(Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Theme {
    #[default]
    System,
    Light,
    Dark,
}

struct Palette {
    motion: bool,
    panel: Color32,
    card: Color32,
    line: Color32,
    text: Color32,
    muted: Color32,
    tint: Color32,
    warning: Color32,
}

impl Palette {
    fn new(dark: bool) -> Self {
        let colors = if dark {
            [
                0x141619, 0x202328, 0x383d44, 0xf3f5f8, 0xabb4c1, 0x303641, 0xffc078,
            ]
        } else {
            [
                0xf5f6f8, 0xffffff, 0xdce0e6, 0x191e29, 0x545e70, 0xe8ebf1, 0x95520c,
            ]
        };
        let [panel, card, line, text, muted, tint, warning] =
            colors.map(|rgb| Color32::from_rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8));
        Self {
            motion: true,
            panel,
            card,
            line,
            text,
            muted,
            tint,
            warning,
        }
    }

    fn visuals(&self, dark: bool) -> egui::Visuals {
        let mut visuals = if dark {
            egui::Visuals::dark()
        } else {
            egui::Visuals::light()
        };
        visuals.panel_fill = self.panel;
        visuals.window_fill = self.card;
        visuals.extreme_bg_color = self.panel;
        visuals.override_text_color = Some(self.text);
        visuals.selection.bg_fill = BLUE;
        visuals.selection.stroke.color = Color32::WHITE;
        for state in [
            &mut visuals.widgets.inactive,
            &mut visuals.widgets.hovered,
            &mut visuals.widgets.active,
        ] {
            state.bg_fill = self.card;
            state.weak_bg_fill = self.card;
            state.bg_stroke = Stroke::new(1.0_f32, self.line);
            state.fg_stroke.color = self.text;
            state.corner_radius = 9.into();
        }
        visuals.widgets.hovered.weak_bg_fill = self.tint;
        visuals.widgets.active.weak_bg_fill = self.tint;
        visuals
    }
}

pub struct View<'a> {
    pub paired: bool,
    pub laptop: bool,
    pub busy: bool,
    pub receiver: &'a str,
    pub shown: Option<&'a Status>,
    pub detail: &'a str,
}

#[derive(Clone, Copy)]
enum Symbol {
    Right,
    Both,
    Sun,
    Moon,
    Gear,
    Pause,
    Sync,
    Tick,
    Drive,
    Wifi,
    Send,
    Receive,
    Folder,
    Shield,
    Alert,
    Clock,
    Monitor,
    Notebook,
    Close,
}

fn symbol(painter: &egui::Painter, center: Pos2, size: f32, color: Color32, icon: Symbol) {
    let stroke = Stroke::new((size * 0.061).max(1.25), color);
    let point = |x: f32, y: f32| center + vec2(x, y) * size;
    let line = |a: (f32, f32), b: (f32, f32)| {
        painter.line_segment([point(a.0, a.1), point(b.0, b.1)], stroke);
    };
    let path = |coords: &[(f32, f32)]| {
        painter.add(egui::Shape::line(
            coords.iter().map(|&(x, y)| point(x, y)).collect(),
            stroke,
        ));
    };
    match icon {
        Symbol::Right | Symbol::Both => {
            line((-0.42, 0.0), (0.40, 0.0));
            path(&[(0.19, -0.22), (0.41, 0.0), (0.19, 0.22)]);
            if matches!(icon, Symbol::Both) {
                path(&[(-0.19, 0.22), (-0.41, 0.0), (-0.19, -0.22)]);
            }
        }
        Symbol::Sun => {
            painter.circle_stroke(center, size * 0.21, stroke);
            for index in 0..8 {
                let v = Vec2::angled(index as f32 * TAU / 8.0);
                painter.line_segment([center + v * size * 0.33, center + v * size * 0.46], stroke);
            }
        }
        Symbol::Moon => {
            path(&[
                (0.35, 0.15),
                (0.24, 0.37),
                (-0.03, 0.43),
                (-0.28, 0.32),
                (-0.42, 0.08),
                (-0.38, -0.18),
                (-0.23, -0.37),
                (0.04, -0.43),
                (-0.06, -0.23),
                (-0.03, 0.0),
                (0.14, 0.15),
                (0.35, 0.15),
            ]);
        }
        Symbol::Gear => {
            let outline = (0..=32)
                .map(|index| {
                    let angle = index as f32 * TAU / 32.0;
                    let radius = if matches!(index % 4, 1 | 2) {
                        0.46
                    } else {
                        0.35
                    };
                    center + Vec2::angled(angle) * size * radius
                })
                .collect();
            painter.add(egui::Shape::line(outline, stroke));
            painter.circle_stroke(center, size * 0.15, stroke);
        }
        Symbol::Pause => {
            line((-0.17, -0.33), (-0.17, 0.33));
            line((0.17, -0.33), (0.17, 0.33));
        }
        Symbol::Sync => {
            for offset in [0.0, TAU / 2.0] {
                let orbit = (0..=12)
                    .map(|i| center + Vec2::angled(offset + 0.5 + i as f32 * 0.18) * size * 0.39)
                    .collect();
                painter.add(egui::Shape::line(orbit, stroke));
                let head = center + Vec2::angled(offset + 2.66) * size * 0.39;
                let tangent = Vec2::angled(offset + 2.66 + TAU / 4.0);
                let normal = tangent.rot90();
                painter.add(egui::Shape::line(
                    vec![
                        head - tangent * size * 0.17 + normal * size * 0.13,
                        head,
                        head - tangent * size * 0.17 - normal * size * 0.13,
                    ],
                    stroke,
                ));
            }
        }
        Symbol::Tick => path(&[(-0.36, -0.02), (-0.12, 0.23), (0.37, -0.24)]),
        Symbol::Drive => {
            painter.rect_stroke(
                Rect::from_center_size(center, vec2(size * 0.83, size * 0.67)),
                3,
                stroke,
                StrokeKind::Inside,
            );
            line((-0.31, 0.1), (0.31, 0.1));
            painter.circle_filled(point(0.22, 0.23), size * 0.045, color);
        }
        Symbol::Wifi => {
            for radius in [0.24, 0.43, 0.62] {
                let points = (0..=18)
                    .map(|i| {
                        let angle = -2.34 + i as f32 * 1.54 / 18.0;
                        point(0.0, 0.30) + Vec2::angled(angle) * size * radius
                    })
                    .collect();
                painter.add(egui::Shape::line(points, stroke));
            }
            painter.circle_filled(point(0.0, 0.30), size * 0.065, color);
        }
        Symbol::Send | Symbol::Receive => {
            path(&[(-0.39, 0.16), (-0.39, 0.37), (0.39, 0.37), (0.39, 0.16)]);
            let direction = if matches!(icon, Symbol::Send) {
                -1.0
            } else {
                1.0
            };
            line((0.0, -0.35 * direction), (0.0, 0.22 * direction));
            path(&[
                (-0.19, 0.01 * direction),
                (0.0, 0.25 * direction),
                (0.19, 0.01 * direction),
            ]);
        }
        Symbol::Folder => path(&[
            (-0.42, 0.30),
            (-0.42, -0.29),
            (-0.08, -0.29),
            (0.05, -0.14),
            (0.42, -0.14),
            (0.42, 0.30),
            (-0.42, 0.30),
        ]),
        Symbol::Shield => {
            path(&[
                (0.0, -0.43),
                (0.36, -0.27),
                (0.32, 0.10),
                (0.0, 0.43),
                (-0.32, 0.10),
                (-0.36, -0.27),
                (0.0, -0.43),
            ]);
            path(&[(-0.15, -0.01), (-0.04, 0.10), (0.17, -0.14)]);
        }
        Symbol::Alert => {
            painter.circle_stroke(center, size * 0.39, stroke);
            line((0.0, -0.2), (0.0, 0.05));
            painter.circle_filled(point(0.0, 0.20), size * 0.04, color);
        }
        Symbol::Clock => {
            painter.circle_stroke(center, size * 0.4, stroke);
            path(&[(0.0, -0.26), (0.0, 0.0), (0.2, 0.12)]);
        }
        Symbol::Monitor => {
            painter.rect_stroke(
                Rect::from_min_max(point(-0.43, -0.33), point(0.43, 0.18)),
                2,
                stroke,
                StrokeKind::Inside,
            );
            line((0.0, 0.18), (0.0, 0.39));
            line((-0.24, 0.39), (0.24, 0.39));
        }
        Symbol::Notebook => {
            painter.rect_stroke(
                Rect::from_min_max(point(-0.35, -0.29), point(0.35, 0.22)),
                2,
                stroke,
                StrokeKind::Inside,
            );
            path(&[
                (-0.46, 0.26),
                (-0.36, 0.36),
                (0.36, 0.36),
                (0.46, 0.26),
                (-0.46, 0.26),
            ]);
        }
        Symbol::Close => {
            line((-0.3, -0.3), (0.3, 0.3));
            line((-0.3, 0.3), (0.3, -0.3));
        }
    }
}

fn icon(ui: &mut egui::Ui, size: f32, color: Color32, shape: Symbol) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(size), Sense::hover());
    symbol(ui.painter(), rect.center(), size, color, shape);
}

fn status_mark(ui: &mut egui::Ui, color: Color32, shape: Symbol) {
    let (rect, _) = ui.allocate_exact_size(vec2(29.0, 29.0), Sense::hover());
    ui.painter()
        .rect_filled(rect, 9, color.gamma_multiply(0.14));
    symbol(ui.painter(), rect.center(), 18.0, color, shape);
}

fn action_button(
    ui: &mut egui::Ui,
    p: &Palette,
    label: &str,
    shape: Symbol,
    prominent: bool,
    size: Vec2,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let enabled = ui.is_enabled();
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, label));
    let hover = if p.motion && enabled {
        ui.ctx().animate_bool_with_time(
            response.id.with("hover"),
            response.hovered() || response.has_focus(),
            0.12,
        )
    } else {
        f32::from(response.hovered() && enabled)
    };
    let fill = if !enabled {
        p.tint.gamma_multiply(0.65)
    } else if prominent {
        BLUE.lerp_to_gamma(Color32::from_rgb(0, 91, 214), hover)
    } else {
        p.tint.lerp_to_gamma(p.line, hover)
    };
    let fg = if !enabled {
        p.muted.gamma_multiply(0.72)
    } else if prominent {
        Color32::WHITE
    } else {
        p.text
    };
    let accent = if prominent || !enabled { fg } else { BLUE };
    ui.painter().rect_filled(rect, 11, fill);
    if response.has_focus() {
        ui.painter()
            .rect_stroke(rect, 11, Stroke::new(1.5_f32, BLUE), StrokeKind::Inside);
    }
    if label.is_empty() {
        symbol(ui.painter(), rect.center(), 20.0, fg, shape);
    } else {
        let font = if prominent && size.y >= 44.0 {
            17.0
        } else {
            14.0
        };
        let galley =
            ui.painter()
                .layout_no_wrap(label.into(), egui::FontId::proportional(font), fg);
        let left = rect.center().x - (galley.size().x + 26.0) * 0.5;
        symbol(
            ui.painter(),
            pos2(left + 8.5, rect.center().y),
            18.0,
            accent,
            shape,
        );
        ui.painter().galley(
            pos2(left + 26.0, rect.center().y - galley.size().y * 0.5),
            galley,
            fg,
        );
    }
    response
}

fn secondary(
    ui: &mut egui::Ui,
    p: &Palette,
    label: &str,
    shape: Symbol,
    enabled: bool,
    width: Option<f32>,
) -> bool {
    let desired = ui
        .painter()
        .layout_no_wrap(label.into(), egui::FontId::proportional(14.0), p.text)
        .size()
        .x
        + 44.0;
    let width = width.unwrap_or(desired.max(104.0));
    let height = if ui.ctx().content_rect().height() < 380.0 {
        30.0
    } else {
        37.0
    };
    ui.add_enabled_ui(enabled, |ui| {
        action_button(ui, p, label, shape, false, vec2(width, height)).clicked()
    })
    .inner
}

fn theme_button(
    ui: &mut egui::Ui,
    palette: &Palette,
    label: &str,
    shape: Symbol,
    active: bool,
) -> bool {
    let response =
        action_button(ui, palette, "", shape, active, vec2(40.0, 36.0)).on_hover_text(label);
    response
        .widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Button, true, active, label));
    response.clicked()
}

fn header(app: &mut Between, ui: &mut egui::Ui, p: &Palette, dark: bool) {
    ui.horizontal(|ui| {
        let (tile, _) = ui.allocate_exact_size(Vec2::splat(33.0), Sense::hover());
        ui.painter().rect_filled(tile, 10, BLUE);
        for (x, y) in [(-3.3, -2.4), (3.3, 2.4)] {
            ui.painter().rect_stroke(
                Rect::from_center_size(tile.center() + vec2(x, y), vec2(14.0, 10.5)),
                3,
                Stroke::new(1.8_f32, Color32::WHITE),
                StrokeKind::Middle,
            );
        }
        ui.add_space(3.0);
        ui.label(RichText::new("B T W N").size(20.0).strong());
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if theme_button(ui, p, "Settings", Symbol::Gear, app.settings_open) {
                app.name_draft = app.settings.device_name.clone();
                app.style_draft = app.settings.device_style;
                app.settings_tab = SettingsTab::Device;
                app.settings_open = !app.settings_open;
            }
            let (label, icon) = if dark {
                ("Switch to light appearance", Symbol::Sun)
            } else {
                ("Switch to dark appearance", Symbol::Moon)
            };
            if theme_button(ui, p, label, icon, false) {
                app.settings.theme = if dark { Theme::Light } else { Theme::Dark };
                app.save();
            }
        });
    });
}

fn transfer_method(app: &mut Between, ui: &mut egui::Ui, p: &Palette, compact: bool) {
    let enabled = app.worker.is_none() && app.portable_worker.is_none() && app.command.is_none();
    ui.add_enabled_ui(enabled, |ui| {
        let (rail, _) = ui.allocate_exact_size(
            vec2(ui.available_width(), if compact { 34.0 } else { 44.0 }),
            Sense::hover(),
        );
        ui.painter().rect_filled(rail, 12, p.tint);
        let inner = rail.shrink(3.0);
        let half = inner.width() * 0.5;
        let cell = |index: f32| {
            Rect::from_min_size(
                inner.min + vec2(index * half, 0.0),
                vec2(half, inner.height()),
            )
        };
        let options = [
            (false, "Network", Symbol::Wifi),
            (true, "External drive", Symbol::Drive),
        ];
        let responses = options.map(|(portable, label, shape)| {
            let response = ui.interact(
                cell(if portable { 1.0 } else { 0.0 }),
                ui.make_persistent_id(("transfer-method", portable)),
                Sense::click(),
            );
            if response.clicked() {
                app.portable_mode = portable;
            }
            (response, portable, label, shape)
        });
        let target = if app.portable_mode { 1.0 } else { 0.0 };
        let position = if p.motion {
            ui.ctx()
                .animate_value_with_time(ui.id().with("method-position"), target, 0.16)
        } else {
            target
        };
        ui.painter()
            .rect_filled(cell(position), 9, if enabled { BLUE } else { p.card });
        for (response, portable, label, shape) in responses {
            let active = app.portable_mode == portable;
            response.widget_info(|| {
                egui::WidgetInfo::selected(egui::WidgetType::RadioButton, enabled, active, label)
            });
            if enabled && !active && response.hovered() {
                ui.painter().rect_filled(response.rect, 9, p.card);
            }
            let color = if active && enabled {
                Color32::WHITE
            } else if enabled {
                p.text
            } else {
                p.muted
            };
            let galley = ui.painter().layout_no_wrap(
                label.into(),
                egui::FontId::proportional(if compact { 13.0 } else { 15.5 }),
                color,
            );
            let left = response.rect.center().x - (galley.size().x + 24.0) * 0.5;
            symbol(
                ui.painter(),
                pos2(left + 8.0, response.rect.center().y),
                17.0,
                color,
                shape,
            );
            ui.painter().galley(
                pos2(
                    left + 24.0,
                    response.rect.center().y - galley.size().y * 0.5,
                ),
                galley,
                color,
            );
        }
    });
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SettingsTab {
    Device,
    Transfers,
    Appearance,
}

fn settings_tabs(ui: &mut egui::Ui, p: &Palette, tab: &mut SettingsTab) {
    let compact = ui.available_width() < 350.0;
    let (rail, _) = ui.allocate_exact_size(
        vec2(ui.available_width(), if compact { 53.0 } else { 44.0 }),
        Sense::hover(),
    );
    ui.painter().rect_filled(rail, 12, p.tint);
    let inner = rail.shrink(3.0);
    let width = inner.width() / 3.0;
    let cell = |index: f32| {
        Rect::from_min_size(
            inner.min + vec2(index * width, 0.0),
            vec2(width, inner.height()),
        )
    };
    let tabs = [
        (SettingsTab::Device, "My device", Symbol::Monitor),
        (SettingsTab::Transfers, "Transfers", Symbol::Both),
        (SettingsTab::Appearance, "Appearance", Symbol::Sun),
    ];
    let buttons = tabs.map(|(value, label, shape)| {
        let response = ui.interact(
            cell(value as u8 as f32),
            ui.make_persistent_id(("settings-tab", label)),
            Sense::click(),
        );
        if response.clicked() {
            *tab = value;
        }
        response.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, *tab == value, label)
        });
        (response, value, label, shape)
    });
    let target = *tab as u8 as f32;
    let index = if p.motion {
        ui.ctx()
            .animate_value_with_time(ui.id().with("tab-position"), target, 0.17)
    } else {
        target
    };
    ui.painter().rect_filled(cell(index), 9, BLUE);
    for (response, value, label, shape) in buttons {
        let color = if *tab == value {
            Color32::WHITE
        } else if response.hovered() {
            p.text
        } else {
            p.muted
        };
        let galley = ui.painter().layout_no_wrap(
            label.into(),
            egui::FontId::proportional(if compact { 12.0 } else { 13.0 }),
            color,
        );
        if compact {
            symbol(
                ui.painter(),
                pos2(response.rect.center().x, response.rect.top() + 13.0),
                17.0,
                color,
                shape,
            );
            ui.painter().galley(
                pos2(
                    response.rect.center().x - galley.size().x * 0.5,
                    response.rect.bottom() - galley.size().y - 5.0,
                ),
                galley,
                color,
            );
        } else {
            let left = response.rect.center().x - (galley.size().x + 23.0) * 0.5;
            symbol(
                ui.painter(),
                pos2(left + 8.0, response.rect.center().y),
                17.0,
                color,
                shape,
            );
            ui.painter().galley(
                pos2(
                    left + 23.0,
                    response.rect.center().y - galley.size().y * 0.5,
                ),
                galley,
                color,
            );
        }
        if response.has_focus() {
            ui.painter().rect_stroke(
                response.rect,
                8,
                Stroke::new(1.5_f32, BLUE),
                StrokeKind::Inside,
            );
        }
    }
}

fn choice_surface(
    ui: &egui::Ui,
    p: &Palette,
    rect: Rect,
    response: &egui::Response,
    selected: bool,
) {
    ui.painter().rect_filled(
        rect,
        11,
        if selected {
            p.card.lerp_to_gamma(BLUE, 0.10)
        } else if response.hovered() {
            p.tint
        } else {
            p.panel
        },
    );
    ui.painter().rect_stroke(
        rect,
        11,
        Stroke::new(
            if selected { 1.5_f32 } else { 1.0_f32 },
            if selected || response.has_focus() {
                BLUE
            } else {
                p.line
            },
        ),
        StrokeKind::Inside,
    );
}

fn identity_settings(app: &mut Between, ui: &mut egui::Ui, p: &Palette, laptop: bool) {
    let fallback_name = crate::default_pc_name(laptop);
    let preview_name = if app.name_draft.trim().is_empty() {
        fallback_name
    } else {
        app.name_draft.trim()
    };
    let (preview, _) = ui.allocate_exact_size(vec2(ui.available_width(), 104.0), Sense::hover());
    let dark = ui.visuals().dark_mode;
    let stage = if dark {
        Color32::from_rgb(33, 44, 64)
    } else {
        Color32::from_rgb(233, 240, 252)
    };
    ui.painter().rect_filled(preview, 16, stage);
    let center = pos2(preview.right() - 67.0, preview.center().y);
    let wash = if dark {
        Color32::from_rgb(44, 65, 98)
    } else {
        Color32::from_rgb(214, 228, 250)
    };
    ui.painter()
        .circle_filled(center, 47.0, stage.lerp_to_gamma(wash, 0.5));
    ui.painter().circle_filled(center, 36.0, wash);
    let current = app.style_draft.icon();
    for shape in [
        DeviceIcon::Monitor,
        DeviceIcon::Notebook,
        DeviceIcon::Tower,
        DeviceIcon::Mini,
    ] {
        let selected = shape == current;
        let reveal = if p.motion {
            ui.ctx()
                .animate_bool_with_time(ui.id().with(("preview", shape as u8)), selected, 0.19)
        } else {
            f32::from(selected)
        };
        if reveal > 0.0 {
            let mut painter = ui.painter().clone();
            painter.multiply_opacity(reveal);
            device(
                &painter,
                center + vec2(0.0, (1.0 - reveal) * 4.0),
                shape,
                0.86 * (0.93 + 0.07 * reveal),
            );
        }
    }
    let mut job = egui::text::LayoutJob::simple_singleline(
        preview_name.to_owned(),
        egui::FontId::proportional(20.0),
        p.text,
    );
    job.wrap.max_width = (preview.width() - 151.0).max(60.0);
    job.wrap.max_rows = 1;
    let name = ui.fonts_mut(|f| f.layout_job(job));
    ui.painter().galley(
        pos2(preview.left() + 19.0, preview.center().y - 22.0),
        name,
        p.text,
    );
    ui.painter().text(
        pos2(preview.left() + 19.0, preview.center().y + 8.0),
        egui::Align2::LEFT_TOP,
        if app.style_draft.kind.is_some() {
            format!("This PC · {}", app.style_draft.label())
        } else {
            "This PC".into()
        },
        egui::FontId::proportional(12.5),
        p.muted,
    );
    ui.add_space(6.0);
    let label = ui.label(RichText::new("Device name").strong());
    ui.add_sized(
        [ui.available_width(), 38.0],
        egui::TextEdit::singleline(&mut app.name_draft)
            .hint_text(fallback_name)
            .margin(egui::Margin::symmetric(12, 8))
            .vertical_align(Align::Center)
            .char_limit(crate::lan::MAX_DEVICE_NAME),
    )
    .labelled_by(label.id);
    ui.add_space(5.0);
    ui.label(RichText::new("Device type").strong());
    let width = (ui.available_width() - 2.0 * ui.spacing().item_spacing.x) / 3.0;
    ui.horizontal(|ui| {
        for (choice, label, shape) in [
            (None, "PC", Symbol::Monitor),
            (Some(DeviceKind::Desktop), "Desktop", Symbol::Monitor),
            (Some(DeviceKind::Laptop), "Laptop", Symbol::Notebook),
        ] {
            let selected = app.style_draft.kind == choice;
            let (rect, response) = ui.allocate_exact_size(vec2(width, 48.0), Sense::click());
            choice_surface(ui, p, rect, &response, selected);
            response.widget_info(|| {
                egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, selected, label)
            });
            symbol(
                ui.painter(),
                pos2(rect.center().x, rect.top() + 14.0),
                17.0,
                if selected { BLUE } else { p.muted },
                shape,
            );
            ui.painter().text(
                pos2(rect.center().x, rect.bottom() - 6.0),
                egui::Align2::CENTER_BOTTOM,
                label,
                egui::FontId::proportional(13.0),
                p.text,
            );
            if response.clicked() {
                app.style_draft.kind = choice;
            }
        }
    });
    ui.add_space(6.0);
    ui.label(RichText::new("Device icon").strong());
    let icons = [
        (DeviceIcon::Auto, "Auto"),
        (DeviceIcon::Monitor, "Monitor"),
        (DeviceIcon::Notebook, "Notebook"),
        (DeviceIcon::Tower, "Tower"),
        (DeviceIcon::Mini, "Mini"),
    ];
    let gap = ui.spacing().item_spacing.x;
    let columns = if ui.available_width() >= 5.0 * 65.0 + 4.0 * gap {
        5
    } else {
        3
    };
    let tile_width = ((ui.available_width() + gap) / columns as f32 - gap).floor();
    for row in icons.chunks(columns) {
        ui.horizontal(|ui| {
            for &(choice, label) in row {
                let selected = choice == app.style_draft.icon;
                let (rect, r) = ui.allocate_exact_size(vec2(tile_width, 65.0), Sense::click());
                choice_surface(ui, p, rect, &r, selected);
                r.widget_info(|| {
                    egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, selected, label)
                });
                let shape = DeviceStyle {
                    icon: choice,
                    ..app.style_draft
                }
                .icon();
                let hover = if p.motion {
                    ui.ctx().animate_bool_with_time(
                        r.id.with("lift"),
                        r.hovered() || r.has_focus(),
                        0.15,
                    )
                } else {
                    0.0
                };
                device(
                    ui.painter(),
                    pos2(r.rect.center().x, r.rect.top() + 25.0 - 2.0 * hover),
                    shape,
                    (tile_width / 155.0).min(0.46) * (1.0 + hover * 0.07),
                );
                if selected {
                    let check = r.rect.right_top() + vec2(-9.5, 9.5);
                    ui.painter().circle_filled(check, 5.5, BLUE);
                    symbol(ui.painter(), check, 7.0, Color32::WHITE, Symbol::Tick);
                }
                ui.painter().text(
                    pos2(r.rect.center().x, r.rect.bottom() - 7.0),
                    egui::Align2::CENTER_BOTTOM,
                    label,
                    egui::FontId::proportional(12.0),
                    p.text,
                );
                if r.clicked() {
                    app.style_draft.icon = choice;
                }
            }
        });
    }
}

fn settings_window(app: &mut Between, context: &egui::Context, p: &Palette, view: &View<'_>) {
    let viewport = context.content_rect().size();
    let padding = if viewport.x < 420.0 || viewport.y < 500.0 {
        12
    } else {
        22
    };
    let inset = 2.0 * f32::from(padding) + 18.0;
    let modal = egui::Modal::new(egui::Id::new("device-settings"))
        .backdrop_color(Color32::from_black_alpha(BACKDROP))
        .frame(
            egui::Frame::popup(&context.style())
                .fill(p.card)
                .stroke(Stroke::new(1.0_f32, p.line))
                .corner_radius(20)
                .inner_margin(padding),
        )
        .show(context, |ui| {
            ui.set_width((viewport.x - inset).clamp(1.0, 445.0));
            ui.set_max_height((viewport.y - inset).max(1.0));
            ui.spacing_mut().item_spacing = vec2(7.0, 8.0);
            ui.spacing_mut().button_padding = vec2(9.0, 5.0);
            ui.horizontal(|ui| {
                status_mark(ui, BLUE, Symbol::Gear);
                ui.label(RichText::new("Settings").size(24.0).strong());
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(format!("BTWN {}", env!("CARGO_PKG_VERSION")))
                            .size(12.0)
                            .color(p.muted),
                    );
                });
            });
            ui.add_space(2.0);
            let previous_tab = app.settings_tab;
            settings_tabs(ui, p, &mut app.settings_tab);
            if previous_tab != app.settings_tab && app.settings_tab == SettingsTab::Transfers {
                app.detect_project_folder();
            }
            ui.add_space(3.0);
            egui::ScrollArea::vertical()
                .id_salt(("settings-content", app.settings_tab as u8))
                .min_scrolled_height(32.0)
                .max_height(
                    (viewport.y - inset - (ui.cursor().top() - ui.max_rect().top()) - 72.0)
                        .clamp(32.0, 480.0),
                )
                .auto_shrink([false, false])
                .show(ui, |ui| match app.settings_tab {
                    SettingsTab::Device => identity_settings(app, ui, p, view.laptop),
                    SettingsTab::Transfers => transfer_settings(app, ui, p, view),
                    SettingsTab::Appearance => appearance_settings(app, ui, p),
                });
            ui.add_space(5.0);
            ui.separator();
            let changed = app.settings.device_name != app.name_draft.trim()
                || app.settings.device_style != app.style_draft;
            ui.allocate_ui_with_layout(
                vec2(ui.available_width(), 40.0),
                Layout::right_to_left(Align::Center),
                |ui| {
                    let label = if changed { "Save changes" } else { "Done" };
                    let valid = !app.name_draft.chars().any(char::is_control);
                    if ui
                        .add_enabled_ui(valid, |ui| {
                            action_button(
                                ui,
                                p,
                                label,
                                Symbol::Tick,
                                true,
                                vec2(if changed { 142.0 } else { 108.0 }, 40.0),
                            )
                            .clicked()
                        })
                        .inner
                    {
                        if changed {
                            app.settings.device_name = app.name_draft.trim().to_owned();
                            app.settings.device_style = app.style_draft;
                            app.save();
                            app.next_poll = std::time::Instant::now();
                        }
                        ui.close();
                    }
                    if changed && secondary(ui, p, "Cancel", Symbol::Close, true, Some(102.0)) {
                        ui.close();
                    }
                },
            );
        });
    if modal.should_close() {
        app.settings_open = false;
    }
}

fn appearance_settings(app: &mut Between, ui: &mut egui::Ui, p: &Palette) {
    ui.horizontal(|ui| {
        status_mark(ui, BLUE, Symbol::Sun);
        ui.label(RichText::new("Window appearance").size(16.0).strong());
    });
    let width = (ui.available_width() - 2.0 * ui.spacing().item_spacing.x) / 3.0;
    ui.horizontal(|ui| {
        for (theme, label) in [
            (Theme::System, "Match Windows"),
            (Theme::Light, "Light"),
            (Theme::Dark, "Dark"),
        ] {
            let selected = app.settings.theme == theme;
            let (tile, response) = ui.allocate_exact_size(vec2(width, 105.0), Sense::click());
            response.widget_info(|| {
                egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, selected, label)
            });
            choice_surface(ui, p, tile, &response, selected);
            let window = Rect::from_center_size(
                pos2(tile.center().x, tile.top() + 42.0),
                vec2(width.min(93.0) - 10.0, 50.0),
            );
            let light = Color32::from_rgb(235, 239, 247);
            let dark = Color32::from_rgb(39, 48, 65);
            let paint = ui.painter();
            paint.rect_filled(window, 5, if theme == Theme::Dark { dark } else { light });
            if theme == Theme::System {
                let right = Rect::from_min_max(pos2(window.center().x, window.top()), window.max);
                paint.with_clip_rect(right).rect_filled(window, 5, dark);
            }
            paint.rect_stroke(window, 5, Stroke::new(1.0_f32, p.line), StrokeKind::Inside);
            for n in 0..3 {
                paint.circle_filled(
                    window.min + vec2(6.0 + n as f32 * 4.0, 5.5),
                    1.05,
                    Color32::GRAY,
                );
            }
            let preview = window.shrink2(vec2(7.0, 0.0));
            paint.rect_filled(
                Rect::from_min_size(
                    preview.min + vec2(0.0, 14.0),
                    vec2(preview.width() * 0.68, 3.0),
                ),
                2,
                Color32::from_rgb(133, 153, 185),
            );
            paint.rect_filled(
                Rect::from_min_size(
                    preview.min + vec2(0.0, 24.0),
                    vec2(preview.width() * 0.44, 6.0),
                ),
                3,
                BLUE,
            );
            paint.text(
                pos2(tile.center().x, tile.bottom() - 10.0),
                egui::Align2::CENTER_BOTTOM,
                label,
                egui::FontId::proportional(13.0),
                p.text,
            );
            if selected {
                let mark = tile.right_top() + vec2(-10.0, 10.0);
                paint.circle_filled(mark, 6.0, BLUE);
                symbol(paint, mark, 8.0, Color32::WHITE, Symbol::Tick);
            }
            if response.clicked() && !selected {
                app.settings.theme = theme;
                app.save();
            }
        }
    });
    ui.add_space(12.0);
    settings_card(p).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        if aligned_option(
            ui,
            p,
            Symbol::Sync,
            "Reduce motion",
            "Windows animation preferences also apply.",
            &mut app.settings.reduce_motion,
        ) {
            app.save();
        }
    });
}

fn settings_card(p: &Palette) -> egui::Frame {
    egui::Frame::new()
        .fill(p.panel)
        .stroke(Stroke::new(1.0_f32, p.line))
        .corner_radius(14)
        .inner_margin(12)
}

fn settings_heading(ui: &mut egui::Ui, p: &Palette, title: &str, shape: Symbol) {
    ui.horizontal(|ui| {
        status_mark(ui, BLUE, shape);
        ui.label(RichText::new(title).size(16.0).color(p.text).strong());
    });
}

fn transfer_settings(app: &mut Between, ui: &mut egui::Ui, p: &Palette, view: &View<'_>) {
    let automatic = app.settings.projects_folder.is_none();
    let destination = app
        .settings
        .projects_folder
        .clone()
        .or_else(|| app.detected_projects_folder.clone());
    let editable = !view.busy
        && app.portable_worker.is_none()
        && !view
            .shown
            .is_some_and(|state| matches!(state.phase, Phase::Applying | Phase::Receiving));
    settings_card(p).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        settings_heading(ui, p, "Receive project files", Symbol::Folder);
        egui::Frame::new().fill(p.card).corner_radius(10).inner_margin(10).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.horizontal(|ui| {
                icon(ui, 17.0, BLUE, if automatic { Symbol::Sync } else { Symbol::Folder });
                ui.label(RichText::new(if automatic { "Automatic location" } else { "Custom folder" }).strong());
            });
            let path = destination.as_deref().map(crate::storage::windows_path).unwrap_or_else(|| "Detecting project folders".into());
            ui.add(egui::Label::new(RichText::new(&path).size(13.0).color(p.muted)).truncate()).on_hover_text(path);
        });
        ui.label(RichText::new("Existing projects keep their registered folders. New projects use this destination.").size(12.5).color(p.muted));
        ui.horizontal_wrapped(|ui| {
            if secondary(ui, p, "Choose folder", Symbol::Folder, editable, None) {
                let mut dialog = rfd::FileDialog::new().set_title("Choose where to save new projects");
                if let Some(path) = &destination { dialog = dialog.set_directory(path); }
                if let Some(path) = dialog.pick_folder() { app.settings.projects_folder = Some(path); app.save(); }
            }
            if !automatic && secondary(ui, p, "Use automatic", Symbol::Sync, editable, None) {
                app.settings.projects_folder = None;
                app.detect_project_folder();
                app.save();
            }
            if let Ok(paths) = &app.paths {
                let received = paths.home.join("Received");
                if secondary(ui, p, "Open received files", Symbol::Receive, received.is_dir(), None) && let Err(error) = std::process::Command::new("explorer.exe").arg(received).spawn() {
                    app.status = format!("Could not open received files. {error}");
                    app.error = true;
                }
            }
        });
    });
    ui.add_space(7.0);
    settings_card(p).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        settings_heading(ui, p, "Network", Symbol::Wifi);
        egui::Frame::new()
            .fill(p.card)
            .corner_radius(10)
            .inner_margin(10)
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Local network").strong());
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.label(
                            RichText::new(if view.paired { "Paired" } else { "Unpaired" })
                                .color(if view.paired { GREEN } else { p.muted }),
                        );
                    });
                });
                ui.horizontal(|ui| {
                    icon(ui, 16.0, p.muted, Symbol::Shield);
                    ui.label(
                        RichText::new(if view.paired {
                            "Encrypted · Checksums verified"
                        } else {
                            "Pair a PC to enable transfers"
                        })
                        .size(12.5)
                        .color(p.muted),
                    );
                });
                ui.label(
                    RichText::new(format!("Port {}", crate::discovery::PORT))
                        .size(12.5)
                        .color(p.muted),
                );
            });
        if view.laptop {
            ui.label(RichText::new("Discovery timeout").strong());
            let mut timeout = app
                .settings
                .discovery_timeout_ms
                .unwrap_or(crate::discovery::DEFAULT_TIMEOUT_MS);
            if ui
                .add(
                    egui::Slider::new(&mut timeout, 500..=5000)
                        .step_by(50.0)
                        .suffix(" ms"),
                )
                .changed()
            {
                app.settings.discovery_timeout_ms = Some(timeout);
                app.save();
            }
        }
        if view.paired
            && !view.laptop
            && secondary(ui, p, "Export pairing file", Symbol::Send, true, None)
            && let Err(error) = app.export_pair()
        {
            app.error = true;
            app.status = format!("{error:#}");
        }
    });
}

fn card(p: &Palette) -> egui::Frame {
    egui::Frame::new()
        .fill(p.card)
        .stroke(Stroke::new(1.0_f32, p.line))
        .corner_radius(14)
        .inner_margin(egui::Margin::same(17))
}

// Paint the two devices at the current display scale, including the curved wallpaper.
fn device(painter: &egui::Painter, center: Pos2, shape: DeviceIcon, scale: f32) {
    let point = |x: f32, y: f32| center + vec2(x, y) * scale;
    let area =
        |x: f32, y: f32, w: f32, h: f32| Rect::from_min_size(point(x, y), vec2(w, h) * scale);
    let metal = Color32::from_rgb(169, 182, 202);
    let edge = Color32::from_rgb(91, 104, 125);
    if matches!(shape, DeviceIcon::Tower | DeviceIcon::Mini) {
        let tower = shape == DeviceIcon::Tower;
        let (w, h) = if tower { (35.0, 59.0) } else { (67.0, 23.0) };
        let frame = Rect::from_center_size(center, vec2(w, h) * scale);
        painter.add(egui::Shape::ellipse_filled(
            pos2(center.x, frame.bottom() + 2.0 * scale),
            vec2(w * 0.56, 3.5) * scale,
            Color32::from_black_alpha(30),
        ));
        painter.rect_filled(frame, 5, metal);
        painter.rect_stroke(frame, 5, Stroke::new(scale, edge), StrokeKind::Inside);
        let face = frame.shrink(3.0 * scale);
        painter.rect_filled(face, 3, Color32::from_rgb(65, 77, 99));
        if tower {
            for line in 0..4 {
                let y = face.top() + (5.0 + line as f32 * 3.2) * scale;
                painter.line_segment(
                    [
                        pos2(face.left() + 4.0 * scale, y),
                        pos2(face.right() - 4.0 * scale, y),
                    ],
                    Stroke::new(1.15 * scale, edge),
                );
            }
        }
        painter.circle_filled(
            face.right_bottom() - vec2(5.0, 5.0) * scale,
            1.7 * scale,
            Color32::from_rgb(129, 209, 255),
        );
        return;
    }
    let laptop = shape == DeviceIcon::Notebook;
    let bottom = if laptop { 23.0 } else { 33.0 };
    painter.add(egui::Shape::ellipse_filled(
        point(0.0, bottom + 2.0),
        vec2(44.0, 3.0) * scale,
        Color32::from_black_alpha(28),
    ));
    if !laptop {
        painter.rect_filled(area(-5.0, 17.0, 10.0, 15.0), 1, metal);
        painter.rect_filled(area(-16.0, 30.0, 32.0, 3.0), 2, edge);
    }
    let width = if laptop { 81.0 } else { 94.0 };
    let height = if laptop { 47.0 } else { 57.0 };
    let frame = area(-width / 2.0, 20.0 - height, width, height);
    painter.rect_filled(frame, 5, Color32::from_rgb(26, 34, 48));
    painter.rect_stroke(
        frame,
        5,
        Stroke::new(1.3 * scale, metal),
        StrokeKind::Inside,
    );
    let screen = frame.shrink(3.1 * scale);
    let glass = painter.with_clip_rect(screen);
    glass.rect_filled(screen, 0, Color32::from_rgb(42, 47, 112));
    let bands = if laptop {
        [
            (80, 70, 172),
            (121, 107, 216),
            (171, 162, 247),
            (64, 100, 191),
            (33, 65, 137),
        ]
    } else {
        [
            (53, 83, 166),
            (86, 133, 222),
            (144, 194, 251),
            (65, 106, 202),
            (53, 67, 156),
        ]
    };
    for (index, (r, g, b)) in bands.into_iter().enumerate() {
        let mut mesh = egui::Mesh::default();
        let color = Color32::from_rgb(r, g, b);
        for step in 0..=32 {
            let t = step as f32 / 32.0;
            let y = 0.03 + 0.115 * index as f32 + 0.55 * (t * 4.6 + index as f32 * 0.19).sin()
                - 0.21 * t;
            let x = screen.left() + screen.width() * t;
            mesh.colored_vertex(pos2(x, screen.top() + y * screen.height()), color);
            mesh.colored_vertex(pos2(x, screen.bottom() + screen.height()), color);
            if step > 0 {
                let i = 2 * step;
                mesh.add_triangle(i - 2, i - 1, i);
                mesh.add_triangle(i, i - 1, i + 1);
            }
        }
        glass.add(mesh);
    }
    if laptop {
        painter.add(egui::Shape::convex_polygon(
            vec![
                point(-47.0, 20.0),
                point(47.0, 20.0),
                point(42.0, 24.0),
                point(-42.0, 24.0),
            ],
            metal,
            Stroke::NONE,
        ));
        painter.line_segment(
            [point(-11.0, 21.0), point(11.0, 21.0)],
            Stroke::new(scale, edge),
        );
    }
}

#[derive(Clone, Copy)]
enum EndpointIcon {
    Computer(DeviceIcon),
    Drive(bool),
}

#[derive(Clone, Copy)]
struct Endpoint<'a> {
    name: &'a str,
    role: &'a str,
    icon: EndpointIcon,
}

struct ConnectionCard<'a> {
    endpoints: [Endpoint<'a>; 2],
    caption: &'a str,
    color: Color32,
    searching: bool,
    transferring: bool,
    bidirectional: bool,
}

fn drive_device(painter: &egui::Painter, center: Pos2, scale: f32, connected: bool) {
    let frame = Rect::from_center_size(center, vec2(48.0, 62.0) * scale);
    let rim = Color32::from_rgb(160, 176, 198);
    let edge = Color32::from_rgb(81, 94, 113);
    painter.add(egui::Shape::ellipse_filled(
        pos2(center.x, frame.bottom() + 3.0 * scale),
        vec2(29.0, 3.5) * scale,
        Color32::from_black_alpha(30),
    ));
    painter.rect_filled(frame, 8, rim);
    let face = frame.shrink(2.5 * scale);
    painter.rect_filled(face, 6, Color32::from_rgb(57, 70, 91));
    painter.rect_stroke(frame, 8, Stroke::new(scale, edge), StrokeKind::Inside);
    painter.line_segment(
        [
            face.left_top() + vec2(5.0, 4.0) * scale,
            face.right_top() + vec2(-5.0, 4.0) * scale,
        ],
        Stroke::new(scale, Color32::from_rgb(129, 145, 167)),
    );
    for index in 0..4 {
        let y = face.top() + (13.0 + index as f32 * 3.0) * scale;
        painter.line_segment(
            [
                pos2(face.left() + 7.0 * scale, y),
                pos2(face.right() - 7.0 * scale, y),
            ],
            Stroke::new(0.8 * scale, edge),
        );
    }
    painter.rect_filled(
        Rect::from_center_size(
            pos2(center.x, face.bottom() - 2.0 * scale),
            vec2(12.0, 3.0) * scale,
        ),
        1,
        Color32::from_rgb(24, 30, 43),
    );
    painter.circle_filled(
        face.right_bottom() - vec2(7.0, 9.0) * scale,
        2.1 * scale,
        if connected {
            Color32::from_rgb(129, 209, 255)
        } else {
            edge
        },
    );
}

fn connection(app: &Between, ui: &mut egui::Ui, p: &Palette, view: &View<'_>) {
    let peer = app
        .delivery
        .peer_name
        .as_deref()
        .unwrap_or(crate::default_pc_name(!view.laptop));
    let found = view.paired && app.link_error.is_none() && app.delivery.peer_found;
    let mode = app
        .delivery
        .control
        .mode
        .filter(|_| {
            view.busy
                || view
                    .shown
                    .is_some_and(|s| !matches!(s.phase, Phase::Done | Phase::Failed))
        })
        .unwrap_or(app.mode);
    let endpoints =
        [mode == Mode::LaptopToDesktop, mode != Mode::LaptopToDesktop].map(|is_laptop| {
            let here = is_laptop == view.laptop;
            Endpoint {
                name: if here {
                    app.device_name(view.laptop)
                } else {
                    peer
                },
                role: if here { "This PC" } else { "Paired PC" },
                icon: EndpointIcon::Computer(if here {
                    app.settings.device_style.icon()
                } else {
                    app.delivery.peer_style.icon()
                }),
            }
        });
    let (caption, color) = if found {
        ("Connected", GREEN)
    } else if view.paired {
        ("Searching", p.warning)
    } else {
        ("Unpaired", p.muted)
    };
    draw_connection_card(
        app,
        ui,
        p,
        ConnectionCard {
            endpoints,
            caption,
            color,
            searching: view.paired && !found,
            transferring: found
                && !app.pause.active()
                && view.shown.is_some_and(|s| s.phase == Phase::Receiving),
            bidirectional: mode == Mode::Automatic,
        },
    );
}

fn draw_connection_card(app: &Between, ui: &mut egui::Ui, p: &Palette, card: ConnectionCard<'_>) {
    let dark = ui.visuals().dark_mode;
    let stage = if dark {
        Color32::from_rgb(31, 38, 53)
    } else {
        Color32::from_rgb(232, 238, 249)
    };
    let stage_line = if dark {
        Color32::from_rgb(61, 72, 91)
    } else {
        Color32::from_rgb(204, 215, 232)
    };
    let compact = ui.available_width() < 365.0 || ui.ctx().content_rect().height() < 500.0;
    let tiny = ui.ctx().content_rect().height() < 380.0;
    let height = if tiny {
        117.0
    } else if compact {
        153.0
    } else {
        181.0
    };
    let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), height), Sense::hover());
    let paint = ui.painter();
    paint.rect_filled(rect, 19, stage);
    paint.rect_stroke(
        rect,
        19,
        Stroke::new(1.0_f32, stage_line),
        StrokeKind::Inside,
    );
    paint.text(
        rect.min + vec2(18.0, 18.0),
        egui::Align2::LEFT_TOP,
        "Your devices",
        egui::FontId::proportional(17.0),
        p.text,
    );
    let dot_color = card.color;
    let chip_text = paint.layout_no_wrap(
        card.caption.into(),
        egui::FontId::proportional(12.0),
        p.text,
    );
    let chip = Rect::from_min_size(
        pos2(rect.right() - chip_text.size().x - 44.0, rect.top() + 14.0),
        vec2(chip_text.size().x + 27.0, 25.0),
    );
    paint.rect_filled(chip, 14, p.card);
    let light = pos2(chip.left() + 10.0, chip.center().y);
    let animate = p.motion && ui.is_rect_visible(rect) && !app.settings_open;
    if animate && card.searching {
        let t = ui.input(|i| (i.time / 2.2).fract() as f32);
        paint.circle_stroke(
            light,
            3.3 + 4.0 * t,
            Stroke::new(1.0_f32, dot_color.gamma_multiply(0.6 * (1.0 - t))),
        );
        ui.ctx().request_repaint_after(Duration::from_millis(40));
    }
    paint.circle_filled(light, 3.3, dot_color);
    paint.galley(
        pos2(
            chip.left() + 18.0,
            chip.center().y - chip_text.size().y / 2.0,
        ),
        chip_text,
        p.text,
    );
    let center = pos2(
        rect.center().x,
        rect.top()
            + if tiny {
                57.0
            } else if compact {
                77.0
            } else {
                92.0
            },
    );
    let gap = (rect.width() * 0.25).min(145.0);
    let scale = (rect.width() / 425.0).clamp(0.65, if compact { 0.82 } else { 1.05 });
    paint.line_segment(
        [
            center - vec2(gap - 51.0 * scale, 0.0),
            center + vec2(gap - 51.0 * scale, 0.0),
        ],
        Stroke::new(1.0_f32, stage_line),
    );
    if animate && card.transferring {
        let t = ui.input(|i| (i.time / 1.45).fract() as f32);
        let span = gap - 52.0 * scale;
        let packet = |offset: f32| {
            let at = center + vec2(span * (2.0 * offset - 1.0), 0.0);
            paint.circle_filled(at, 5.0, BLUE.gamma_multiply(0.18));
            paint.circle_filled(at, 2.3, BLUE);
        };
        packet(t);
        if card.bidirectional {
            packet(1.0 - t);
        }
        ui.ctx().request_repaint_after(Duration::from_millis(24));
    }
    paint.circle_filled(center, 15.0, p.card);
    symbol(
        paint,
        center,
        15.0,
        p.muted,
        if card.bidirectional {
            Symbol::Both
        } else {
            Symbol::Right
        },
    );
    for (endpoint, x) in card.endpoints.iter().zip([center.x - gap, center.x + gap]) {
        match endpoint.icon {
            EndpointIcon::Computer(icon) => device(paint, pos2(x, center.y), icon, scale),
            EndpointIcon::Drive(connected) => {
                drive_device(paint, pos2(x, center.y), scale, connected)
            }
        }
        let mut job = egui::text::LayoutJob::simple_singleline(
            endpoint.name.to_owned(),
            egui::FontId::proportional(15.0),
            p.text,
        );
        job.wrap.max_width = gap * 1.8;
        job.wrap.max_rows = 1;
        let text = ui.fonts_mut(|f| f.layout_job(job));
        paint.galley(
            pos2(
                x - text.size().x / 2.0,
                rect.bottom() - if tiny { 38.0 } else { 49.0 },
            ),
            text,
            p.text,
        );
        paint.text(
            pos2(x, rect.bottom() - if tiny { 18.0 } else { 26.0 }),
            egui::Align2::CENTER_TOP,
            endpoint.role,
            egui::FontId::proportional(12.0),
            p.muted,
        );
    }
}

fn direction(app: &mut Between, ui: &mut egui::Ui, p: &Palette, laptop: bool) {
    ui.label(RichText::new("Sync direction").size(16.0).strong());
    egui::Frame::new()
        .fill(p.tint)
        .corner_radius(11)
        .inner_margin(4)
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.x = 3.0;
            let width = (ui.available_width() - 6.0) / 3.0;
            ui.horizontal(|ui| {
                for (mode, label) in [
                    (
                        Mode::DesktopToLaptop,
                        if laptop { "Receive" } else { "Send" },
                    ),
                    (
                        Mode::LaptopToDesktop,
                        if laptop { "Send" } else { "Receive" },
                    ),
                    (Mode::Automatic, "Automatic"),
                ] {
                    let active = app.mode == mode;
                    let compact = width < 110.0;
                    let (rect, response) = ui.allocate_exact_size(
                        vec2(width, if compact { 49.0 } else { 38.0 }),
                        Sense::click(),
                    );
                    response.widget_info(|| {
                        egui::WidgetInfo::selected(
                            egui::WidgetType::RadioButton,
                            ui.is_enabled(),
                            active,
                            label,
                        )
                    });
                    let paint = ui.painter();
                    let enabled = ui.is_enabled();
                    if active || response.hovered() {
                        paint.rect_filled(rect, 8, if active && enabled { BLUE } else { p.card });
                    }
                    let color = if active && enabled {
                        Color32::WHITE
                    } else {
                        p.muted
                    };
                    let shape = match label {
                        "Send" => Symbol::Send,
                        "Receive" => Symbol::Receive,
                        _ => Symbol::Sync,
                    };
                    let galley = paint.layout_no_wrap(
                        label.into(),
                        egui::FontId::proportional(if compact { 12.0 } else { 14.0 }),
                        color,
                    );
                    if compact {
                        symbol(
                            paint,
                            pos2(rect.center().x, rect.top() + 15.0),
                            17.0,
                            color,
                            shape,
                        );
                        paint.galley(
                            pos2(
                                rect.center().x - galley.size().x * 0.5,
                                rect.bottom() - galley.size().y - 4.0,
                            ),
                            galley,
                            color,
                        );
                    } else {
                        let left = rect.center().x - (galley.size().x + 24.0) * 0.5;
                        symbol(paint, pos2(left + 8.0, rect.center().y), 18.0, color, shape);
                        paint.galley(
                            pos2(left + 24.0, rect.center().y - galley.size().y * 0.5),
                            galley,
                            color,
                        );
                    }
                    if response.clicked() {
                        app.mode = mode;
                        app.chosen = true;
                    }
                }
            });
        });
}

fn toggle(ui: &mut egui::Ui, p: &Palette, value: &mut bool, label: &str) -> egui::Response {
    let (rect, mut response) = ui.allocate_exact_size(vec2(47.0, 25.0), Sense::click());
    if response.clicked() {
        *value = !*value;
        response.mark_changed();
    }
    response.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::Checkbox, ui.is_enabled(), *value, label)
    });
    let fraction = if p.motion {
        ui.ctx().animate_bool_responsive(response.id, *value)
    } else {
        f32::from(*value)
    };
    ui.painter().rect_filled(
        rect,
        13,
        if *value && ui.is_enabled() {
            BLUE
        } else {
            p.line
        },
    );
    let x = egui::lerp(rect.left() + 13.0..=rect.right() - 13.0, fraction);
    ui.painter()
        .circle_filled(pos2(x, rect.center().y), 9.2, Color32::WHITE);
    response
}

fn aligned_option(
    ui: &mut egui::Ui,
    p: &Palette,
    shape: Symbol,
    title: &str,
    detail: &str,
    value: &mut bool,
) -> bool {
    let content_width = (ui.available_width() - 47.0 - ui.spacing().item_spacing.x).max(1.0);
    let text_width = (content_width - 42.0).max(1.0);
    let title_galley = ui.painter().layout(
        title.into(),
        egui::FontId::proportional(16.0),
        p.text,
        text_width,
    );
    let detail_galley = ui.painter().layout(
        detail.into(),
        egui::FontId::proportional(12.5),
        p.muted,
        text_width,
    );
    let text_height = title_galley.size().y + 3.0 + detail_galley.size().y;
    let height = (text_height + 4.0).max(42.0);
    let color = if *value && ui.is_enabled() {
        BLUE
    } else {
        p.muted
    };
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(vec2(content_width, height), Sense::hover());
        let icon_center = pos2(rect.left() + 15.0, rect.center().y);
        ui.painter().rect_filled(
            Rect::from_center_size(icon_center, vec2(30.0, 30.0)),
            9,
            color.gamma_multiply(0.14),
        );
        symbol(ui.painter(), icon_center, 18.0, color, shape);
        let top = rect.center().y - text_height * 0.5;
        let left = rect.left() + 42.0;
        let detail_top = top + title_galley.size().y + 3.0;
        ui.painter().galley(pos2(left, top), title_galley, p.text);
        ui.painter()
            .galley(pos2(left, detail_top), detail_galley, p.muted);
        toggle(ui, p, value, title).changed()
    })
    .inner
}

fn primary(ui: &mut egui::Ui, p: &Palette, label: &str, shape: Symbol) -> bool {
    let width = ui.available_width();
    action_button(ui, p, label, shape, true, vec2(width, 46.0)).clicked()
}

fn progress(ui: &mut egui::Ui, p: &Palette, state: &Status, paused: bool) {
    if let Some((done, total)) = state.counts.filter(|(_, total)| *total > 0) {
        let fraction = (done as f64 / total as f64).clamp(0.0, 1.0);
        let percent = (fraction * 100.0).round() as u32;
        ui.horizontal(|ui| {
            ui.label(RichText::new("Transfer progress").size(13.0).color(p.muted));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.label(RichText::new(format!("{percent}%")).size(15.0).strong());
            });
        });
        ui.add(
            egui::ProgressBar::new(fraction as f32)
                .desired_height(6.0)
                .fill(BLUE),
        );
    } else {
        let (rect, _) = ui.allocate_exact_size(vec2(ui.available_width(), 7.0), Sense::hover());
        ui.painter().rect_filled(rect, 4, p.tint);
        let width = rect.width() * 0.23;
        let travel = if paused || !p.motion {
            0.5
        } else {
            ui.input(|input| (1.0 - (input.time as f32 * 2.8).cos()) * 0.5)
        };
        let start = rect.left() + (rect.width() - width) * travel;
        ui.painter().rect_filled(
            Rect::from_min_size(pos2(start, rect.top()), vec2(width, rect.height())),
            4,
            BLUE,
        );
        if !paused && p.motion {
            ui.ctx().request_repaint_after(Duration::from_millis(32));
        }
    }
}

fn completed(app: &Between, view: &View<'_>) -> Option<(String, Color32)> {
    let state = view.shown.filter(|state| state.phase == Phase::Done)?;
    let automatic = app.delivery.control.mode == Some(Mode::Automatic);
    let outcomes = if automatic {
        let directions = [&app.delivery.incoming, &app.delivery.outgoing];
        let finished = directions
            .iter()
            .map(|(offer, receipt)| {
                let stage = crate::matching_delivery(offer.as_ref()?, receipt)?;
                (stage.phase == Phase::Done).then_some(stage)
            })
            .collect::<Option<Vec<_>>>();
        let Some(finished) = finished else {
            return Some(("One direction verified".into(), BLUE));
        };
        finished
    } else {
        vec![state]
    };
    let review = outcomes.iter().any(|s| {
        s.outcome
            .as_ref()
            .is_some_and(|o| o.chat_conflicts + o.project_conflicts > 0)
            || s.detail.contains("kept separately")
            || s.detail.contains("saved separately")
    });
    if review {
        return Some((
            "Sync finished with items to review".into(),
            Color32::TRANSPARENT,
        ));
    }
    let verified = outcomes
        .iter()
        .all(|s| s.outcome.as_ref().is_some_and(|o| o.sidebar_verified));
    let title = if !verified {
        "Transfer finished"
    } else if app.delivery.control.projects {
        "Everything selected is synced"
    } else {
        "Chats and sidebar are synced"
    };
    Some((title.into(), GREEN))
}

fn status(app: &Between, ui: &mut egui::Ui, p: &Palette, view: &View<'_>) {
    let state = view.shown;
    let phase = state.map(|s| s.phase);
    let paused = app.pause.active();
    let completion = completed(app, view);
    let failed = app.error || app.link_error.is_some() || phase == Some(Phase::Failed);
    let report = paused
        || failed
        || completion.is_some()
        || phase.is_some()
        || app.delivery.control.mode.is_some()
        || !view.paired;
    if !report {
        ui.horizontal(|ui| {
            icon(
                ui,
                17.0,
                if app.delivery.peer_found {
                    GREEN
                } else {
                    p.muted
                },
                Symbol::Wifi,
            );
            ui.label(
                RichText::new(if app.delivery.peer_found {
                    "Ready to sync"
                } else {
                    "Open BTWN on both computers to connect."
                })
                .size(14.0)
                .color(p.muted),
            );
        });
        return;
    }
    let (title, color) = if paused {
        ("Sync paused".into(), p.warning)
    } else if failed {
        ("Sync needs attention".into(), p.warning)
    } else if let Some((label, color)) = &completion {
        (
            label.clone(),
            if *color == Color32::TRANSPARENT {
                p.warning
            } else {
                *color
            },
        )
    } else {
        let label = match phase {
            Some(Phase::Preparing) => "Checking for changes".into(),
            Some(Phase::Ready) => format!("Waiting for {}", view.receiver),
            Some(Phase::Waiting) => "ChatGPT is still open".into(),
            Some(Phase::Receiving) => format!("{} is receiving", view.receiver),
            Some(Phase::Applying) => format!("{} is updating chats", view.receiver),
            _ => "Status".into(),
        };
        (label, BLUE)
    };
    card(p).show(ui, |ui| {
        ui.set_min_width(ui.available_width());
        ui.horizontal(|ui| {
            let shape = if paused {
                Symbol::Pause
            } else if failed || color == p.warning {
                Symbol::Alert
            } else if completion.is_some() && color == GREEN {
                Symbol::Tick
            } else if matches!(phase, Some(Phase::Waiting | Phase::Ready)) {
                Symbol::Clock
            } else {
                Symbol::Sync
            };
            status_mark(ui, color, shape);
            ui.add(egui::Label::new(RichText::new(title).size(16.0).strong()).wrap());
        });
        ui.add_space(3.0);
        let instruction = if paused && app.error {
            &app.status
        } else if paused && !app.delivery.peer_found {
            if view.laptop {
                "The hosting PC is offline. Reconnect to resume or stop this sync."
            } else {
                "The paired PC is offline. You can resume the job now or stop it."
            }
        } else if paused {
            "Sync is paused. Resume to continue, or stop to start over."
        } else if completion.as_ref().is_some_and(|(_, color)| *color == BLUE) {
            "Waiting for the other direction to finish."
        } else if completion.is_some() && !failed {
            "You can close BTWN and open ChatGPT."
        } else {
            view.detail
        };
        ui.label(RichText::new(instruction).color(p.muted));
        if !paused && !failed && completion.is_some() {
            ui.label(RichText::new(view.detail).color(p.muted).size(12.5));
        }
        if let Some(state) = state.filter(|s| {
            matches!(
                s.phase,
                Phase::Preparing | Phase::Receiving | Phase::Applying
            )
        }) {
            ui.add_space(8.0);
            progress(ui, p, state, paused);
        }
    });
}

fn transfer_active(view: &View<'_>) -> bool {
    view.shown.is_some_and(|s| {
        matches!(
            s.phase,
            Phase::Preparing | Phase::Receiving | Phase::Applying
        )
    })
}

fn network_job_active(app: &Between, view: &View<'_>) -> bool {
    let Some(mode) = app.delivery.control.mode else {
        return false;
    };
    if app.pause.active() || view.busy || transfer_active(view) || mode == Mode::Automatic {
        return true;
    }
    !app.error
        && view
            .shown
            .is_none_or(|status| !matches!(status.phase, Phase::Done | Phase::Failed))
}

fn sync_options(app: &mut Between, ui: &mut egui::Ui, p: &Palette, view: &View<'_>) {
    if !view.paired {
        return;
    }
    let editable = app.command.is_none() && !network_job_active(app, view);
    ui.add_enabled_ui(editable, |ui| {
        direction(app, ui, p, view.laptop);
        ui.add_space(9.0);
        egui::Frame::new()
            .fill(p.card)
            .corner_radius(12)
            .inner_margin(12)
            .show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                if aligned_option(
                    ui,
                    p,
                    Symbol::Folder,
                    "Include project files",
                    "Copy missing files and preserve conflicting versions.",
                    &mut app.settings.projects,
                ) {
                    app.chosen = true;
                    app.save();
                }
            });
    });
}

fn sync_action(app: &mut Between, ui: &mut egui::Ui, p: &Palette, view: &View<'_>) {
    if !view.paired {
        if app.paths.is_err() {
            return;
        }
        let full_width = ui.available_width();
        let result = if primary(ui, p, "Create pairing file", Symbol::Right) {
            app.export_pair()
        } else if secondary(
            ui,
            p,
            "Open pairing file",
            Symbol::Folder,
            true,
            Some(full_width),
        ) {
            app.pair()
        } else {
            Ok(())
        };
        if let Err(error) = result {
            app.status = format!("{error:#}");
            app.error = true;
        }
        return;
    }
    let paused = app.pause.active();
    let available = app.command.is_none() && app.link_error.is_none() && app.delivery.peer_found;
    // The host owns the job and can change it even when the other PC goes offline.
    let can_control = app.command.is_none() && (!view.laptop || available);
    if network_job_active(app, view) {
        ui.horizontal(|ui| {
            let width = ui.available_width() - ui.spacing().item_spacing.x;
            let (label, icon) = if paused {
                ("Resume sync", Symbol::Right)
            } else {
                ("Pause sync", Symbol::Pause)
            };
            if ui
                .add_enabled_ui(can_control, |ui| {
                    action_button(ui, p, label, icon, true, vec2(width * 0.60, 46.0)).clicked()
                })
                .inner
            {
                app.set_control(ui.ctx(), Command::SetPaused(!paused));
            }
            if ui
                .add_enabled_ui(can_control && app.command.is_none(), |ui| {
                    action_button(
                        ui,
                        p,
                        "Stop sync",
                        Symbol::Close,
                        false,
                        vec2(width * 0.40, 46.0),
                    )
                    .clicked()
                })
                .inner
            {
                app.set_control(ui.ctx(), Command::Stop);
            }
        });
    } else {
        ui.add_enabled_ui(available && !view.busy, |ui| {
            if primary(ui, p, "Start sync", Symbol::Sync) {
                app.set_control(
                    ui.ctx(),
                    Command::Start {
                        mode: app.mode,
                        projects: app.settings.projects,
                    },
                );
            }
        });
    }
}

fn dashboard(app: &mut Between, ui: &mut egui::Ui, p: &Palette, view: &View<'_>, dark: bool) {
    let wide = ui.available_width() >= 760.0;
    let short = ui.available_height() < 645.0;
    ui.spacing_mut().item_spacing = vec2(7.0, 6.0);
    header(app, ui, p, dark);
    ui.add_space(if short { 3.0 } else { 10.0 });
    let tiny = ui.ctx().content_rect().height() < 380.0;
    transfer_method(app, ui, p, tiny);
    ui.add_space(if short { 4.0 } else { 12.0 });
    if app.portable_mode {
        egui::ScrollArea::vertical()
            .id_salt("portable-drive-body")
            .show(ui, |ui| {
                portable_dashboard(app, ui, p, view);
            });
        return;
    }
    let dock_action = short && !wide && (view.paired || app.paths.is_ok());
    if dock_action {
        egui::TopBottomPanel::bottom("compact-sync-action")
            .frame(egui::Frame::new().fill(p.panel))
            .show_inside(ui, |ui| {
                ui.add_space(5.0);
                sync_action(app, ui, p, view);
            });
    }
    egui::ScrollArea::vertical()
        .id_salt(("dashboard-body", wide))
        .min_scrolled_height(24.0)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            if wide {
                ui.spacing_mut().item_spacing.x = 20.0;
                ui.columns(2, |cols| {
                    connection(app, &mut cols[0], p, view);
                    cols[0].add_space(8.0);
                    status(app, &mut cols[0], p, view);
                    card(p).show(&mut cols[1], |ui| {
                        ui.spacing_mut().item_spacing.x = 7.0;
                        sync_options(app, ui, p, view);
                        if view.paired {
                            ui.add_space(14.0);
                        }
                        sync_action(app, ui, p, view);
                    });
                });
            } else {
                connection(app, ui, p, view);
                ui.add_space(8.0);
                status(app, ui, p, view);
                ui.add_space(if short { 6.0 } else { 14.0 });
                sync_options(app, ui, p, view);
                if !dock_action {
                    if view.paired {
                        ui.add_space(14.0);
                    }
                    sync_action(app, ui, p, view);
                }
            }
        });
}

fn drive_tile(
    ui: &mut egui::Ui,
    p: &Palette,
    drive: &crate::portable::DriveInfo,
    selected: bool,
    width: f32,
) -> bool {
    let (rect, response) = ui.allocate_exact_size(vec2(width, 74.0), Sense::click());
    response.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::WidgetType::RadioButton,
            ui.is_enabled(),
            selected,
            drive.display_name(),
        )
    });
    let paint = ui.painter();
    paint.rect_filled(
        rect,
        12,
        if selected {
            p.card.lerp_to_gamma(BLUE, 0.10)
        } else if response.hovered() {
            p.tint
        } else {
            p.card
        },
    );
    paint.rect_stroke(
        rect,
        12,
        Stroke::new(
            if selected { 1.5_f32 } else { 1.0_f32 },
            if selected { BLUE } else { p.line },
        ),
        StrokeKind::Inside,
    );
    let icon_center = pos2(rect.left() + 28.0, rect.center().y);
    paint.rect_filled(
        Rect::from_center_size(icon_center, vec2(36.0, 36.0)),
        9,
        p.tint,
    );
    drive_device(paint, icon_center, 0.43, true);
    let left = rect.left() + 53.0;
    let mut job = egui::text::LayoutJob::simple_singleline(
        drive.label.clone(),
        egui::FontId::proportional(15.0),
        p.text,
    );
    job.wrap.max_width = (rect.right() - left - 31.0).max(12.0);
    job.wrap.max_rows = 1;
    let label = ui.fonts_mut(|fonts| fonts.layout_job(job));
    paint.galley(pos2(left, rect.top() + 11.0), label, p.text);
    let root = drive.root.display().to_string();
    let letter = root.trim_end_matches(['\\', '/']);
    let detail = drive.space.map_or_else(
        || letter.to_owned(),
        |(free, _)| format!("{letter} · {:.1} GB free", free as f64 / 1_000_000_000.0),
    );
    let mut detail_job =
        egui::text::LayoutJob::simple_singleline(detail, egui::FontId::proportional(12.0), p.muted);
    detail_job.wrap.max_width = (rect.right() - left - 31.0).max(12.0);
    detail_job.wrap.max_rows = 1;
    paint.galley(
        pos2(left, rect.top() + 31.0),
        ui.fonts_mut(|fonts| fonts.layout_job(detail_job)),
        p.muted,
    );
    if let Some((free, total)) = drive.space {
        let track = Rect::from_min_max(
            pos2(left, rect.bottom() - 13.0),
            pos2(rect.right() - 31.0, rect.bottom() - 8.0),
        );
        paint.rect_filled(track, 3, p.tint);
        let fraction = (1.0 - free as f64 / total as f64).clamp(0.0, 1.0) as f32;
        if fraction > 0.0 {
            paint.rect_filled(
                Rect::from_min_size(track.min, vec2(track.width() * fraction, track.height())),
                3,
                if selected {
                    BLUE
                } else {
                    p.muted.gamma_multiply(0.60)
                },
            );
        }
    }
    let check = pos2(rect.right() - 16.0, rect.center().y);
    if selected {
        paint.circle_filled(check, 8.5, BLUE);
        symbol(paint, check, 12.0, Color32::WHITE, Symbol::Tick);
    } else {
        paint.circle_stroke(check, 8.5, Stroke::new(1.0_f32, p.line));
    }
    response.clicked()
}

fn portable_destinations(app: &mut Between, ui: &mut egui::Ui, p: &Palette) {
    let enabled = app.portable_worker.is_none() && app.worker.is_none() && app.command.is_none();
    ui.horizontal(|ui| {
        ui.label(RichText::new("Destination").size(17.0).strong());
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if secondary(ui, p, "Browse & export", Symbol::Folder, enabled, None) {
                app.portable_selected_drive = None;
                app.start_portable(ui.ctx(), true);
            }
        });
    });
    if app.portable_drives.is_empty() {
        ui.label(
            RichText::new("Connect an external drive to choose a destination.").color(p.muted),
        );
        return;
    }
    let columns = if ui.available_width() >= 400.0 && app.portable_drives.len() > 1 {
        2
    } else {
        1
    };
    let width = (ui.available_width() - (columns - 1) as f32 * 8.0) / columns as f32;
    let mut chosen = None;
    ui.add_enabled_ui(enabled, |ui| {
        ui.spacing_mut().item_spacing = vec2(8.0, 7.0);
        for group in app.portable_drives.chunks(columns) {
            ui.horizontal(|ui| {
                for drive in group {
                    if drive_tile(
                        ui,
                        p,
                        drive,
                        app.portable_selected_drive.as_ref() == Some(&drive.root),
                        width,
                    ) {
                        chosen = Some(drive.root.clone());
                    }
                }
            });
        }
    });
    if let Some(chosen) = chosen
        && app.portable_selected_drive.as_ref() != Some(&chosen)
    {
        app.portable_selected_drive = Some(chosen);
        app.portable_error = false;
        app.portable_status = "Connect a drive or export your chats to take them with you.".into();
    }
}

fn portable_dashboard(app: &mut Between, ui: &mut egui::Ui, p: &Palette, view: &View<'_>) {
    let busy = app.portable_worker.is_some();
    let selected = app
        .portable_active_drive
        .as_ref()
        .or_else(|| app.portable_pending.as_ref().map(|pending| &pending.drive))
        .or(app.portable_selected_drive.as_ref());
    let detected = !app.portable_drives.is_empty();
    let needs_selection = selected.is_none() && detected;
    let drive_name = selected.map_or_else(
        || {
            if needs_selection {
                "Choose a drive".into()
            } else {
                "External drive".into()
            }
        },
        |root| {
            app.portable_drives
                .iter()
                .find(|drive| &drive.root == root)
                .map_or_else(
                    || {
                        format!(
                            "External drive ({})",
                            root.display().to_string().trim_end_matches(['\\', '/'])
                        )
                    },
                    crate::portable::DriveInfo::display_name,
                )
        },
    );
    let connected = selected.is_some();
    let (caption, color) = if busy {
        ("Transferring", BLUE)
    } else if app.portable_pending.is_some() {
        ("Import ready", GREEN)
    } else if connected {
        ("Connected", GREEN)
    } else if detected {
        ("Drives found", GREEN)
    } else {
        ("No drive", p.muted)
    };
    let pc = Endpoint {
        name: app.device_name(view.laptop),
        role: "This PC",
        icon: EndpointIcon::Computer(app.settings.device_style.icon()),
    };
    let drive = Endpoint {
        name: &drive_name,
        role: if connected {
            "External drive"
        } else if detected {
            "Select destination"
        } else {
            "Connect a USB drive"
        },
        icon: EndpointIcon::Drive(connected || detected),
    };
    draw_connection_card(
        app,
        ui,
        p,
        ConnectionCard {
            endpoints: if app.portable_pending.is_some() {
                [drive, pc]
            } else {
                [pc, drive]
            },
            caption,
            color,
            searching: !connected && !detected,
            transferring: busy
                && app
                    .portable_progress
                    .as_ref()
                    .is_some_and(|state| state.phase == Phase::Receiving),
            bidirectional: false,
        },
    );
    ui.add_space(12.0);
    if app.portable_pending.is_none() && !busy {
        portable_destinations(app, ui, p);
    }
    ui.add_space(10.0);
    let completed = app.portable_status.starts_with("Chats saved to")
        || app
            .portable_status
            .starts_with("Chats imported and verified")
        || app
            .portable_status
            .starts_with("Import finished with items to review");
    if busy || app.portable_error || app.portable_pending.is_some() || completed {
        card(p).show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            let review = app
                .portable_status
                .starts_with("Import finished with items to review");
            let color = if app.portable_error || review {
                p.warning
            } else if busy {
                BLUE
            } else if !connected && !detected {
                p.muted
            } else {
                GREEN
            };
            ui.horizontal(|ui| {
                status_mark(
                    ui,
                    color,
                    if app.portable_error || review {
                        Symbol::Alert
                    } else if busy {
                        Symbol::Sync
                    } else if app
                        .portable_status
                        .starts_with("Chats imported and verified")
                        || app.portable_status.starts_with("Chats saved to")
                    {
                        Symbol::Tick
                    } else {
                        Symbol::Drive
                    },
                );
                ui.label(
                    RichText::new(if app.portable_error {
                        "Transfer needs attention"
                    } else if busy {
                        "Drive transfer in progress"
                    } else if review {
                        "Import finished with items to review"
                    } else if app
                        .portable_status
                        .starts_with("Chats imported and verified")
                    {
                        "Import complete"
                    } else if app.portable_status.starts_with("Chats saved to") {
                        "Export complete"
                    } else if app.portable_pending.is_some() {
                        "Ready to import"
                    } else if needs_selection {
                        "Choose destination"
                    } else if connected {
                        "Ready to export"
                    } else {
                        "Waiting for drive"
                    })
                    .strong(),
                );
            });
            if let Some(pending) = &app.portable_pending
                && !busy
                && !app.portable_error
            {
                ui.label(
                    RichText::new(format!(
                        "Chats from {}. Import begins when Codex is closed.",
                        pending.name()
                    ))
                    .color(p.muted),
                );
            } else {
                ui.label(RichText::new(&app.portable_status).color(p.muted));
            }
            if let Some(state) = &app.portable_progress {
                ui.add_space(6.0);
                progress(ui, p, state, false);
            }
        });
        ui.add_space(10.0);
    }
    ui.add_enabled_ui(
        !busy && !view.busy && app.command.is_none() && app.paths.is_ok(),
        |ui| {
            if app.portable_pending.is_some() {
                if primary(ui, p, "Import chats from drive", Symbol::Receive) {
                    app.start_portable(ui.ctx(), false);
                }
            } else {
                ui.add_enabled_ui(app.portable_selected_drive.is_some(), |ui| {
                    if primary(ui, p, "Export chats to drive", Symbol::Drive) {
                        app.start_portable(ui.ctx(), true);
                    }
                });
            }
        },
    );
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        icon(ui, 17.0, p.muted, Symbol::Shield);
        ui.label(
            RichText::new("Chat files are readable. Keep your drive secure.")
                .size(12.5)
                .color(p.muted),
        );
    });
}

pub fn draw(app: &mut Between, context: &egui::Context, _frame: &eframe::Frame, view: View<'_>) {
    if app.applied_theme != Some(app.settings.theme) {
        let theme = match app.settings.theme {
            Theme::System => egui::SystemTheme::SystemDefault,
            Theme::Light => egui::SystemTheme::Light,
            Theme::Dark => egui::SystemTheme::Dark,
        };
        context.send_viewport_cmd(egui::ViewportCommand::SetTheme(theme));
        app.applied_theme = Some(app.settings.theme);
    }
    let dark = match app.settings.theme {
        Theme::Light => false,
        Theme::Dark => true,
        Theme::System => context.system_theme().unwrap_or(egui::Theme::Dark) == egui::Theme::Dark,
    };
    let mut p = Palette::new(dark);
    p.motion = !app.settings.reduce_motion;
    #[cfg(windows)]
    {
        let caption = if app.settings_open {
            p.panel
                .lerp_to_gamma(Color32::BLACK, f32::from(BACKDROP) / 255.0)
        } else {
            p.panel
        };
        p.motion &= !app.window_appearance.update(_frame, caption, p.text);
    }
    let motion_time = if p.motion { 0.17 } else { 0.0 };
    if context.style().animation_time != motion_time {
        context.all_styles_mut(|style| style.animation_time = motion_time);
    }
    context.set_visuals_of(
        if dark {
            egui::Theme::Dark
        } else {
            egui::Theme::Light
        },
        p.visuals(dark),
    );
    if app.settings.theme == Theme::System {
        context.set_theme(egui::ThemePreference::System);
    } else {
        context.set_theme(if dark {
            egui::Theme::Dark
        } else {
            egui::Theme::Light
        });
    }
    let viewport = context.content_rect().size();
    let margin = if viewport.x < 430.0 || viewport.y < 500.0 {
        12
    } else {
        25
    };
    egui::CentralPanel::default()
        .frame(egui::Frame::new().fill(p.panel).inner_margin(margin))
        .show(context, |ui| {
            let available = ui.available_width();
            let width = available.min(if available >= 760.0 { 1060.0 } else { 620.0 });
            ui.vertical_centered(|ui| {
                ui.allocate_ui_with_layout(
                    vec2(width, ui.available_height()),
                    Layout::top_down(Align::Min),
                    |ui| {
                        ui.set_width(width);
                        dashboard(app, ui, &p, &view, dark);
                    },
                );
            });
        });
    if app.settings_open {
        settings_window(app, context, &p, &view);
    }
}

pub fn window_icon() -> egui::IconData {
    let pixels = crate::brand::pixels(64);
    egui::IconData {
        rgba: pixels,
        width: 64,
        height: 64,
    }
}

#[cfg(test)]
mod layout_tests {
    use super::*;

    #[test]
    fn portable_card_shows_pc_and_connected_drive_at_different_sizes() {
        let mut app = Between::from_paths(Err(anyhow::anyhow!("Offline UI fixture")));
        app.portable_mode = true;
        app.settings.reduce_motion = true;
        app.settings.device_name = "Office PC".into();
        app.portable_drives.push(crate::portable::DriveInfo {
            root: std::path::PathBuf::from("I:\\"),
            label: "Test USB".into(),
            space: Some((30_000_000_000, 64_000_000_000)),
        });
        app.portable_drives.push(crate::portable::DriveInfo {
            root: std::path::PathBuf::from("J:\\"),
            label: "Second drive".into(),
            space: None,
        });
        app.portable_selected_drive = Some(std::path::PathBuf::from("I:\\"));
        let context = egui::Context::default();
        let frame = eframe::Frame::_new_kittest();
        for (width, height, theme) in [(548.0, 640.0, Theme::Dark), (320.0, 320.0, Theme::Light)] {
            app.settings.theme = theme;
            let screen = Rect::from_min_size(Pos2::ZERO, vec2(width, height));
            let mut output = egui::FullOutput::default();
            for _ in 0..5 {
                output = context.run(
                    egui::RawInput {
                        screen_rect: Some(screen),
                        ..Default::default()
                    },
                    |ctx| {
                        draw(
                            &mut app,
                            ctx,
                            &frame,
                            View {
                                paired: false,
                                laptop: false,
                                busy: false,
                                receiver: "",
                                shown: None,
                                detail: "",
                            },
                        );
                    },
                );
            }
            for label in ["Your devices", "Connected", "Office PC", "Test USB (I:)"] {
                assert!(output.shapes.iter().any(|clipped| {
                    matches!(&clipped.shape, egui::Shape::Text(text) if text.galley.job.text == label && screen.intersect(clipped.clip_rect).expand(1.0).contains_rect(Rect::from_min_size(text.pos, text.galley.size())))
                }), "{label} missing or clipped at {width}x{height}");
            }
        }
    }

    #[test]
    fn drive_tiles_select_the_exact_export_destination() {
        let mut app = Between::from_paths(Err(anyhow::anyhow!("Offline UI fixture")));
        app.portable_drives = vec![
            crate::portable::DriveInfo {
                root: std::path::PathBuf::from("H:\\"),
                label: "First drive".into(),
                space: None,
            },
            crate::portable::DriveInfo {
                root: std::path::PathBuf::from("I:\\"),
                label: "Second drive".into(),
                space: None,
            },
        ];
        let context = egui::Context::default();
        let mut palette = Palette::new(true);
        palette.motion = false;
        let screen = Rect::from_min_size(Pos2::ZERO, vec2(548.0, 640.0));
        let frame = |app: &mut Between, events| {
            context.run(
                egui::RawInput {
                    screen_rect: Some(screen),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default()
                        .show(ctx, |ui| portable_destinations(app, ui, &palette));
                },
            )
        };
        for (name, root) in [("Second drive", "I:\\"), ("First drive", "H:\\")] {
            let output = frame(&mut app, vec![]);
            let center = output
                .shapes
                .iter()
                .find_map(|shape| {
                    if let egui::Shape::Text(text) = &shape.shape
                        && text.galley.job.text == name
                    {
                        Some(text.pos + text.galley.size() * 0.5)
                    } else {
                        None
                    }
                })
                .expect("Drive tile is visible");
            for pressed in [true, false] {
                let _ = frame(
                    &mut app,
                    vec![
                        egui::Event::PointerMoved(center),
                        egui::Event::PointerButton {
                            pos: center,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: egui::Modifiers::NONE,
                        },
                    ],
                );
            }
            assert_eq!(
                app.portable_selected_drive.as_deref(),
                Some(std::path::Path::new(root))
            );
        }
    }

    #[test]
    fn transfer_method_can_switch_in_both_directions() {
        let mut app = Between::from_paths(Err(anyhow::anyhow!("Offline UI fixture")));
        let context = egui::Context::default();
        let mut palette = Palette::new(true);
        palette.motion = false;
        let screen = Rect::from_min_size(Pos2::ZERO, vec2(548.0, 640.0));
        let frame = |app: &mut Between, events| {
            context.run(
                egui::RawInput {
                    screen_rect: Some(screen),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default()
                        .show(ctx, |ui| transfer_method(app, ui, &palette, false));
                },
            )
        };
        for (label, expected) in [("External drive", true), ("Network", false)] {
            let output = frame(&mut app, vec![]);
            let center = output
                .shapes
                .iter()
                .find_map(|shape| {
                    if let egui::Shape::Text(text) = &shape.shape
                        && text.galley.job.text == label
                    {
                        Some(text.pos + text.galley.size() * 0.5)
                    } else {
                        None
                    }
                })
                .expect("Visible transfer method");
            for pressed in [true, false] {
                let _ = frame(
                    &mut app,
                    vec![
                        egui::Event::PointerMoved(center),
                        egui::Event::PointerButton {
                            pos: center,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: egui::Modifiers::NONE,
                        },
                    ],
                );
            }
            assert_eq!(app.portable_mode, expected);
        }
    }

    #[test]
    fn controls_fit_after_resizing_the_dashboard_and_settings() {
        let mut app = Between::from_paths(Err(anyhow::anyhow!("Offline UI fixture")));
        let context = egui::Context::default();
        let frame = eframe::Frame::_new_kittest();
        app.settings.reduce_motion = true;
        app.delivery.peer_found = true;
        app.delivery.control.mode = Some(Mode::DesktopToLaptop);
        for (width, height, joined_pair) in [
            (548.0, 640.0, false),
            (320.0, 320.0, true),
            (360.0, 680.0, false),
            (800.0, 480.0, true),
            (1280.0, 500.0, false),
        ] {
            let screen = Rect::from_min_size(Pos2::ZERO, vec2(width, height));
            let mut settings_anchor: Option<(f32, f32)> = None;
            for (tab, phase, paused, expected) in [
                (None, Phase::Done, false, "Start sync"),
                (None, Phase::Receiving, false, "Pause sync"),
                (None, Phase::Receiving, true, "Resume sync"),
                (Some(SettingsTab::Device), Phase::Done, false, "My device"),
                (
                    Some(SettingsTab::Transfers),
                    Phase::Done,
                    false,
                    "Receive project files",
                ),
                (
                    Some(SettingsTab::Appearance),
                    Phase::Done,
                    false,
                    "Window appearance",
                ),
            ] {
                let status = Status::new("layout", phase, "Checking the selected changes.");
                app.pause.set(paused);
                app.settings_open = tab.is_some();
                if let Some(tab) = tab {
                    app.settings_tab = tab;
                }
                let mut output = egui::FullOutput::default();
                for _ in 0..5 {
                    output = context.run(
                        egui::RawInput {
                            screen_rect: Some(screen),
                            ..Default::default()
                        },
                        |ctx| {
                            draw(
                                &mut app,
                                ctx,
                                &frame,
                                View {
                                    paired: true,
                                    laptop: joined_pair,
                                    busy: false,
                                    receiver: "PC 2",
                                    shown: Some(&status),
                                    detail: &status.detail,
                                },
                            );
                        },
                    );
                }
                let label = |name: &str| {
                    output
                        .shapes
                        .iter()
                        .find_map(|clipped| {
                            if let egui::Shape::Text(t) = &clipped.shape
                                && t.galley.job.text == name
                            {
                                let rect = Rect::from_min_size(t.pos, t.galley.size());
                                assert!(
                                    screen
                                        .intersect(clipped.clip_rect)
                                        .expand(1.0)
                                        .contains_rect(rect),
                                    "{name} clipped at {screen:?}, text={rect:?}, clip={:?}",
                                    clipped.clip_rect
                                );
                                return Some(rect);
                            }
                            None
                        })
                        .unwrap_or_else(|| panic!("{name} is missing at {screen:?}"))
                };
                label(expected);
                if app.settings_open {
                    let anchor = (label("Settings").top(), label("Done").top());
                    if let Some(previous) = settings_anchor {
                        assert!(
                            (previous.0 - anchor.0).abs() < 3.0
                                && (previous.1 - anchor.1).abs() < 3.0,
                            "Settings moved between tabs at {width}x{height}: {previous:?} versus {anchor:?}"
                        );
                    }
                    settings_anchor = Some(anchor);
                } else {
                    label("Network");
                    label("External drive");
                    let devices = label("Your devices");
                    label("PC 1");
                    label("PC 2");
                    if width >= 810.0 {
                        assert!(label("Sync direction").left() > devices.right());
                    }
                }
            }
        }
    }
}
