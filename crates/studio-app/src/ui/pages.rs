//! 各頁的內容(CHG-20261207-04 T3):頁首、頁尾、首頁、佔位頁、免責說明與授權。
//!
//! 每個函式只畫畫面並回報使用者按了要去哪一頁,不改狀態。

use eframe::egui::{
    Align, CentralPanel, FontId, Frame, Label, Layout, Margin, Panel, Rect, RichText, ScrollArea,
    Sense, Stroke, StrokeKind, Ui, UiBuilder, pos2, text::LayoutJob, text::TextFormat, vec2,
};

use super::widgets::{
    ACCENT, BG, CARD_HEIGHT, FG, Icon, LINE, MUTED, PANEL, arrow_link, card, card_rects, link,
    settings_button,
};
use crate::state::{Page, Recent, State};
use crate::text;

const BODY_FONT: f32 = 14.0;
const SMALL_FONT: f32 = 12.0;
const HEADER_HEIGHT: f32 = 34.0;
const CELL_PADDING: f32 = 8.0;
/// 授權表各欄的寬度比例。
const COLUMNS: [f32; 4] = [0.32, 0.18, 0.2, 0.3];
/// 免責頁內文的最大寬度。
const TEXT_WIDTH: f32 = 1000.0;

/// 畫出一整頁;使用者要換頁時回傳目標。
pub fn show(ui: &mut Ui, state: &State) -> Option<Page> {
    let page = state.page;
    let mut go = header(ui, page);
    go = go.or(match page {
        Page::Home | Page::Settings => footer(ui, text::DISCLAIMER, Page::Disclaimer),
        Page::Disclaimer => footer(ui, text::BACK_HOME, Page::Home),
        Page::Wizard | Page::Full => None,
    });
    let body = Frame::NONE.fill(BG).inner_margin(Margin::same(16));
    let body = CentralPanel::default()
        .frame(body)
        .show(ui, |ui| match page {
            Page::Home => home(ui, state.recent.as_ref()),
            Page::Wizard => pending(ui, text::WIZARD_PENDING),
            Page::Settings => pending(ui, text::SETTINGS_PENDING),
            Page::Full => None, // 專案清單與唯讀檢視由 T4 放進來
            Page::Disclaimer => disclaimer(ui),
        });
    go.or(body.inner)
}

fn bar(margin: Margin) -> Frame {
    Frame::NONE.fill(PANEL).inner_margin(margin)
}

/// 頁首:「← 首頁」(首頁沒有)、標題、設定圖示(設定頁沒有)。
fn header(ui: &mut Ui, page: Page) -> Option<Page> {
    let mut go = None;
    Panel::top("header")
        .resizable(false)
        .frame(bar(Margin::symmetric(16, 8)))
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.set_min_height(HEADER_HEIGHT);
                ui.spacing_mut().item_spacing.x = 12.0;
                if page != Page::Home && link(ui, text::BACK, BODY_FONT, ACCENT).clicked() {
                    go = Some(Page::Home);
                }
                ui.label(RichText::new(page.title()).size(18.0).color(FG));
                if page != Page::Settings {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if settings_button(ui).clicked() {
                            go = Some(Page::Settings);
                        }
                    });
                }
            });
        });
    go
}

/// 頁尾:置中的一個連結。
fn footer(ui: &mut Ui, label: &str, target: Page) -> Option<Page> {
    Panel::bottom("footer")
        .resizable(false)
        .frame(bar(Margin::symmetric(16, 8)))
        .show(ui, |ui| {
            let clicked = |ui: &mut Ui| link(ui, label, SMALL_FONT, MUTED).clicked();
            ui.vertical_centered(clicked).inner.then_some(target)
        })
        .inner
}

/// 首頁:兩張卡片與最近的專案,上下左右置中。
fn home(ui: &mut Ui, recent: Option<&Recent>) -> Option<Page> {
    const RECENT_HEIGHT: f32 = 76.0;
    let mut go = None;
    ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
        let content = CARD_HEIGHT + recent.map_or(0.0, |_| RECENT_HEIGHT);
        // 上方至少留 4 像素,卡片外圈才不會被切掉
        ui.add_space(((ui.available_height() - content) / 2.0).max(4.0));
        let size = vec2(ui.available_width(), CARD_HEIGHT);
        let (row, _) = ui.allocate_exact_size(size, Sense::hover());
        let [left, right] = card_rects(row.shrink2(vec2(4.0, 0.0)));
        if card(ui, left, text::WIZARD, Icon::Star).clicked() {
            go = Some(Page::Wizard);
        }
        if card(ui, right, text::FULL, Icon::Lines).clicked() {
            go = Some(Page::Full);
        }
        if let Some(recent) = recent {
            ui.add_space(28.0);
            ui.vertical_centered(|ui| {
                ui.label(recent_line(recent));
                if arrow_link(ui, text::OPEN_FULL, BODY_FONT).clicked() {
                    go = Some(Page::Full);
                }
            });
        }
    });
    go
}

/// 「最近的專案: 示範專案(12/07 10:30)」。
fn recent_line(recent: &Recent) -> LayoutJob {
    let format = |color| TextFormat::simple(FontId::proportional(BODY_FONT), color);
    let mut job = LayoutJob::default();
    job.append(text::RECENT, 0.0, format(MUTED));
    job.append(
        &format!(" {}({})", recent.name, recent.updated),
        0.0,
        format(FG),
    );
    job
}

/// 還沒移過來的功能。
fn pending(ui: &mut Ui, message: &str) -> Option<Page> {
    ui.add_space(8.0);
    ui.label(RichText::new(message).size(BODY_FONT).color(MUTED));
    None
}

fn disclaimer(ui: &mut Ui) -> Option<Page> {
    ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
        let width = ui.available_width().min(TEXT_WIDTH);
        ui.vertical_centered(|ui| {
            ui.set_max_width(width);
            ui.with_layout(Layout::top_down(Align::Min), |ui| {
                section_title(ui, text::AI_TITLE);
                paragraph(ui, text::AI_BODY);
                section_title(ui, text::SPEAKER_TITLE);
                paragraph(ui, text::SPEAKER_BODY);
                section_title(ui, text::LICENSE_TITLE);
                let hint = RichText::new(text::LICENSE_HINT).size(SMALL_FONT);
                ui.label(hint.color(MUTED));
                ui.add_space(8.0);
                license_table(ui);
            });
        });
    });
    None
}

fn section_title(ui: &mut Ui, title: &str) {
    ui.label(RichText::new(title).size(16.0).color(FG));
    ui.add_space(4.0);
}

fn paragraph(ui: &mut Ui, body: &str) {
    let body = RichText::new(body).size(BODY_FONT).color(FG);
    ui.label(body.line_height(Some(24.0)));
    ui.add_space(16.0);
}

fn license_table(ui: &mut Ui) {
    ui.spacing_mut().item_spacing.y = 0.0;
    table_row(ui, &text::LICENSE_HEAD, true);
    for row in text::LICENSES_FROM_WEB.iter().chain(&text::LICENSES_OF_APP) {
        table_row(ui, row, false);
    }
}

/// 一列:每格依欄寬換行,整列高度取最高的一格。
fn table_row(ui: &mut Ui, cells: &[&str; 4], head: bool) {
    let total = ui.available_width();
    let font = FontId::proportional(13.0);
    let mut height = 0.0_f32;
    for (cell, share) in cells.iter().zip(COLUMNS) {
        let wrap = total * share - CELL_PADDING * 2.0;
        let galley = ui
            .painter()
            .layout((*cell).to_owned(), font.clone(), FG, wrap);
        height = height.max(galley.size().y);
    }
    let size = vec2(total, height + CELL_PADDING * 2.0);
    let (row, _) = ui.allocate_exact_size(size, Sense::hover());
    let mut left = row.left();
    for (cell, share) in cells.iter().zip(COLUMNS) {
        let cell_size = vec2(total * share, row.height());
        let rect = Rect::from_min_size(pos2(left, row.top()), cell_size);
        left = rect.right();
        // 相鄰兩格的框線疊在同一條線上
        let border = Stroke::new(1.0, LINE);
        let fill = if head { BG } else { PANEL };
        ui.painter()
            .rect(rect, 0.0, fill, border, StrokeKind::Middle);
        let content = UiBuilder::new()
            .max_rect(rect.shrink(CELL_PADDING))
            .layout(Layout::top_down(Align::Min));
        // 不用會移動版面游標的 `scope_builder`:下一列要從整列的底部開始,不是從這一格的文字底部
        let text = RichText::new(*cell).font(font.clone()).color(FG);
        ui.new_child(content).add(Label::new(text).wrap());
    }
}
