//! 各頁共用的顏色、連結、卡片與圖示(CHG-20261207-04 T3)。
//!
//! 顏色與尺寸沿用 `static/style.css`。圖示(✦、▤、⚙)與隨附字型沒有的「▸」一律用線條與多邊形畫(代決 6)。

use eframe::egui::{
    Align2, Color32, CursorIcon, FontId, Link, Painter, Pos2, Rect, Response, RichText, Role,
    Sense, Shape, Stroke, StrokeKind, Ui, Vec2, WidgetInfo, pos2, vec2,
};

use crate::text;

pub const FG: Color32 = Color32::from_rgb(0x1f, 0x23, 0x28);
pub const MUTED: Color32 = Color32::from_rgb(0x5d, 0x66, 0x73);
pub const LINE: Color32 = Color32::from_rgb(0xd0, 0xd5, 0xdd);
pub const BG: Color32 = Color32::from_rgb(0xf6, 0xf7, 0xf9);
pub const PANEL: Color32 = Color32::WHITE;
pub const ACCENT: Color32 = Color32::from_rgb(0x2f, 0x6f, 0xdd);
pub const ERROR: Color32 = Color32::from_rgb(0xc9, 0x3c, 0x37);

pub const CARD_HEIGHT: f32 = 152.0;
const CARD_RADIUS: f32 = 14.0;
const CARD_ICON: f32 = 30.0;
const CARD_TITLE: f32 = 22.0;
const SETTINGS_BUTTON: f32 = 34.0;

/// 卡片上的圖示。
#[derive(Debug, Clone, Copy)]
pub enum Icon {
    /// ✦
    Star,
    /// ▤
    Lines,
}

/// 換頁用的文字連結,滑鼠移上去或鍵盤走到時有底線。不開網址。
pub fn link(ui: &mut Ui, label: &str, size: f32, color: Color32) -> Response {
    ui.scope(|ui| {
        ui.visuals_mut().hyperlink_color = color;
        ui.add(Link::new(RichText::new(label).size(size)))
    })
    .inner
}

/// 左邊有小三角形(▸)的連結;名稱只有文字。
pub fn arrow_link(ui: &mut Ui, label: &str, size: f32) -> Response {
    let response = link(ui, label, size, ACCENT);
    let tip = response.rect.left_center() - vec2(5.0, 0.0);
    ui.painter().add(Shape::convex_polygon(
        vec![tip, tip + vec2(-6.0, 4.0), tip + vec2(-6.0, -4.0)],
        ACCENT,
        Stroke::NONE,
    ));
    response
}

/// 首頁的大卡片。滑鼠移上去或鍵盤走到時,外框變色並加一圈。
pub fn card(ui: &mut Ui, rect: Rect, name: &'static str, icon: Icon) -> Response {
    let response = button(ui, rect, name);
    let painter = ui.painter();
    let active = response.hovered() || response.has_focus();
    if active {
        painter.rect_filled(
            rect.expand(3.0),
            CARD_RADIUS + 3.0,
            ACCENT.gamma_multiply(0.18),
        );
    }
    painter.rect(
        rect,
        CARD_RADIUS,
        PANEL,
        Stroke::new(1.0, if active { ACCENT } else { LINE }),
        StrokeKind::Inside,
    );
    let center = rect.center();
    let icon_rect = Rect::from_center_size(center - vec2(0.0, 22.0), Vec2::splat(CARD_ICON));
    match icon {
        Icon::Star => draw_star(painter, icon_rect),
        Icon::Lines => draw_lines(painter, icon_rect),
    }
    painter.text(
        center + vec2(0.0, 24.0),
        Align2::CENTER_CENTER,
        name,
        FontId::proportional(CARD_TITLE),
        FG,
    );
    response
}

/// 頁首右邊的設定圖示(⚙);名稱是「設定」。
pub fn settings_button(ui: &mut Ui) -> Response {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(SETTINGS_BUTTON), Sense::hover());
    let response = button(ui, rect, text::SETTINGS);
    let painter = ui.painter();
    if response.hovered() || response.has_focus() {
        let border = if response.has_focus() { ACCENT } else { LINE };
        let border = Stroke::new(1.0, border);
        painter.rect(rect, 6.0, BG, border, StrokeKind::Inside);
    }
    draw_gear(painter, rect.center());
    response.on_hover_text(text::SETTINGS)
}

/// 自己畫內容的按鈕:可以按、可以用 Tab 走到,並登記名稱。
fn button(ui: &Ui, rect: Rect, name: &'static str) -> Response {
    let response = ui.interact(rect, ui.scope_id().with(name), Sense::click());
    response.widget_info(|| WidgetInfo::labeled(Role::Button, true, name));
    response.on_hover_cursor(CursorIcon::PointingHand)
}

/// ✦:一直一橫兩個細長菱形,加上中間的小方塊。
fn draw_star(painter: &Painter, rect: Rect) {
    let c = rect.center();
    let long = rect.width() / 2.0;
    let short = long * 0.26;
    let diamond = |x: f32, y: f32| {
        let points = vec![
            c - vec2(x, 0.0),
            c - vec2(0.0, y),
            c + vec2(x, 0.0),
            c + vec2(0.0, y),
        ];
        Shape::convex_polygon(points, ACCENT, Stroke::NONE)
    };
    painter.add(diamond(long, short));
    painter.add(diamond(short, long));
    painter.rect_filled(
        Rect::from_center_size(c, Vec2::splat(short * 1.5)),
        0.0,
        ACCENT,
    );
}

/// ▤:方框裡三條橫線。
fn draw_lines(painter: &Painter, rect: Rect) {
    let stroke = Stroke::new(2.0, ACCENT);
    let rect = rect.shrink(3.0);
    painter.rect_stroke(rect, 2.0, stroke, StrokeKind::Inside);
    for i in 1..=3 {
        let y = rect.top() + rect.height() * i as f32 / 4.0;
        painter.hline(rect.x_range().shrink(5.0), y, stroke);
    }
}

/// ⚙:兩個圓與八個齒。
fn draw_gear(painter: &Painter, center: Pos2) {
    let stroke = Stroke::new(1.8, FG);
    painter.circle_stroke(center, 6.0, stroke);
    painter.circle_stroke(center, 2.2, Stroke::new(1.4, FG));
    for i in 0..8 {
        let angle = std::f32::consts::TAU * i as f32 / 8.0;
        let direction = vec2(angle.cos(), angle.sin());
        let points = [center + direction * 6.0, center + direction * 9.0];
        painter.line_segment(points, Stroke::new(3.0, FG));
    }
}

/// 左右並排、置中的兩張卡片的位置;窄視窗時一起縮小。
pub fn card_rects(row: Rect) -> [Rect; 2] {
    const GAP: f32 = 32.0;
    const MAX_WIDTH: f32 = 340.0;
    let width = ((row.width() - GAP) / 2.0).clamp(0.0, MAX_WIDTH);
    let size = vec2(width, row.height());
    let left = row.center().x - GAP / 2.0 - width;
    let right = row.center().x + GAP / 2.0;
    [left, right].map(|x| Rect::from_min_size(pos2(x, row.top()), size))
}
