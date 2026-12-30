//! Vector icons rendered via `cloud_terrastodon_ui_shell::ShellIcon`.

use cloud_terrastodon_ui_shell::shell_icon::ShellIcon;
use eframe::egui::Color32;
use eframe::egui::Painter;
use eframe::egui::Pos2;
use eframe::egui::Rect;
use eframe::egui::Stroke;
use eframe::egui::StrokeKind;
use eframe::egui::pos2;

/// Crisp monochrome vector icons for the placeholder portal shell template.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum TemplateIcon {
    Home,
    MyNav1,
    MyNav2,
    Overview,
    Settings,
    Explorer,
    Folder,
    Item,
    History,
    Themes,
}

impl TemplateIcon {
    #[must_use]
    pub fn into_shell_icon(self) -> ShellIcon {
        match self {
            Self::Home => ShellIcon::from_vector(paint_home),
            Self::MyNav1 => ShellIcon::from_vector(paint_nav1),
            Self::MyNav2 => ShellIcon::from_vector(paint_nav2),
            Self::Overview => ShellIcon::from_vector(paint_overview),
            Self::Settings => ShellIcon::from_vector(paint_settings),
            Self::Explorer => ShellIcon::from_vector(paint_explorer),
            Self::Folder => ShellIcon::from_vector(paint_folder),
            Self::Item => ShellIcon::from_vector(paint_item),
            Self::History => ShellIcon::from_vector(paint_history),
            Self::Themes => ShellIcon::from_vector(paint_themes),
        }
    }
}

fn pt(rect: Rect, nx: f32, ny: f32) -> Pos2 {
    pos2(
        rect.left() + rect.width() * nx,
        rect.top() + rect.height() * ny,
    )
}

fn stroke_width(rect: Rect) -> f32 {
    (rect.width().min(rect.height()) * 0.10).clamp(1.2, 2.2)
}

fn paint_home(painter: &Painter, rect: Rect, color: Color32) {
    let stroke = Stroke::new(stroke_width(rect), color);
    painter.line_segment([pt(rect, 0.14, 0.50), pt(rect, 0.50, 0.16)], stroke);
    painter.line_segment([pt(rect, 0.50, 0.16), pt(rect, 0.86, 0.50)], stroke);
    painter.line_segment([pt(rect, 0.24, 0.44), pt(rect, 0.24, 0.84)], stroke);
    painter.line_segment([pt(rect, 0.76, 0.44), pt(rect, 0.76, 0.84)], stroke);
    painter.line_segment([pt(rect, 0.24, 0.84), pt(rect, 0.76, 0.84)], stroke);
}

fn paint_nav1(painter: &Painter, rect: Rect, color: Color32) {
    let stroke = Stroke::new(stroke_width(rect), color);
    let outer = Rect::from_min_max(pt(rect, 0.18, 0.18), pt(rect, 0.82, 0.82));
    painter.rect_stroke(outer, 2.5, stroke, StrokeKind::Inside);
    painter.line_segment([pt(rect, 0.34, 0.40), pt(rect, 0.66, 0.40)], stroke);
    painter.line_segment([pt(rect, 0.34, 0.60), pt(rect, 0.58, 0.60)], stroke);
}

fn paint_nav2(painter: &Painter, rect: Rect, color: Color32) {
    let stroke = Stroke::new(stroke_width(rect), color);
    let top_left = Rect::from_min_max(pt(rect, 0.16, 0.16), pt(rect, 0.46, 0.46));
    let top_right = Rect::from_min_max(pt(rect, 0.54, 0.16), pt(rect, 0.84, 0.46));
    let bottom_left = Rect::from_min_max(pt(rect, 0.16, 0.54), pt(rect, 0.46, 0.84));
    let bottom_right = Rect::from_min_max(pt(rect, 0.54, 0.54), pt(rect, 0.84, 0.84));
    for cell in [top_left, top_right, bottom_left, bottom_right] {
        painter.rect_stroke(cell, 1.5, stroke, StrokeKind::Inside);
    }
}

fn paint_overview(painter: &Painter, rect: Rect, color: Color32) {
    let stroke = Stroke::new(stroke_width(rect), color);
    for y in [0.26_f32, 0.50, 0.74] {
        painter.circle_filled(pt(rect, 0.22, y), stroke_width(rect) * 0.8, color);
        painter.line_segment([pt(rect, 0.36, y), pt(rect, 0.84, y)], stroke);
    }
}

fn paint_settings(painter: &Painter, rect: Rect, color: Color32) {
    let stroke = Stroke::new(stroke_width(rect), color);
    for (y, knob_x) in [(0.30_f32, 0.38_f32), (0.70_f32, 0.64_f32)] {
        painter.line_segment([pt(rect, 0.16, y), pt(rect, 0.84, y)], stroke);
        painter.circle_filled(pt(rect, knob_x, y), stroke_width(rect) * 1.4, color);
    }
}

fn paint_explorer(painter: &Painter, rect: Rect, color: Color32) {
    let stroke = Stroke::new(stroke_width(rect), color);
    painter.line_segment([pt(rect, 0.24, 0.20), pt(rect, 0.24, 0.78)], stroke);
    painter.line_segment([pt(rect, 0.24, 0.34), pt(rect, 0.52, 0.34)], stroke);
    painter.line_segment([pt(rect, 0.24, 0.56), pt(rect, 0.52, 0.56)], stroke);
    painter.line_segment([pt(rect, 0.24, 0.78), pt(rect, 0.52, 0.78)], stroke);
    for y in [0.34_f32, 0.56, 0.78] {
        let box_rect = Rect::from_min_max(pt(rect, 0.56, y - 0.08), pt(rect, 0.84, y + 0.08));
        painter.rect_stroke(box_rect, 1.0, stroke, StrokeKind::Inside);
    }
}

fn paint_folder(painter: &Painter, rect: Rect, color: Color32) {
    let stroke = Stroke::new(stroke_width(rect), color);
    let points = [
        pt(rect, 0.14, 0.28),
        pt(rect, 0.42, 0.28),
        pt(rect, 0.50, 0.38),
        pt(rect, 0.86, 0.38),
        pt(rect, 0.86, 0.78),
        pt(rect, 0.14, 0.78),
        pt(rect, 0.14, 0.28),
    ];
    for pair in points.windows(2) {
        painter.line_segment([pair[0], pair[1]], stroke);
    }
}

fn paint_item(painter: &Painter, rect: Rect, color: Color32) {
    let stroke = Stroke::new(stroke_width(rect), color);
    let points = [
        pt(rect, 0.22, 0.16),
        pt(rect, 0.62, 0.16),
        pt(rect, 0.78, 0.32),
        pt(rect, 0.78, 0.84),
        pt(rect, 0.22, 0.84),
        pt(rect, 0.22, 0.16),
    ];
    for pair in points.windows(2) {
        painter.line_segment([pair[0], pair[1]], stroke);
    }
}

fn paint_history(painter: &Painter, rect: Rect, color: Color32) {
    let stroke = Stroke::new(stroke_width(rect), color);
    let radius = rect.width().min(rect.height()) * 0.34;
    painter.circle_stroke(rect.center(), radius, stroke);
    painter.line_segment([rect.center(), pt(rect, 0.50, 0.28)], stroke);
    painter.line_segment([rect.center(), pt(rect, 0.68, 0.56)], stroke);
}

fn paint_themes(painter: &Painter, rect: Rect, color: Color32) {
    let stroke = Stroke::new(stroke_width(rect), color);
    let points = [
        pt(rect, 0.50, 0.14),
        pt(rect, 0.84, 0.50),
        pt(rect, 0.50, 0.86),
        pt(rect, 0.16, 0.50),
        pt(rect, 0.50, 0.14),
    ];
    for pair in points.windows(2) {
        painter.line_segment([pair[0], pair[1]], stroke);
    }
}
