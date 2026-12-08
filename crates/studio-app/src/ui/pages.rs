//! 各頁的內容(CHG-20261207-04 T3、T4):頁首、頁尾、首頁、佔位頁、專案清單、唯讀檢視、免責說明與授權。
//!
//! 每個函式只畫畫面並回報使用者要去哪一頁或開啟哪個專案,不改 [`State`]、不讀檔。

use eframe::egui::{
    Align, CentralPanel, FontId, Frame, Label, Layout, Margin, Panel, Rect, RichText, ScrollArea,
    Sense, Stroke, StrokeKind, TextWrapMode, Ui, UiBuilder, pos2, text::LayoutJob,
    text::TextFormat, vec2,
};

use super::timeline::{self, TimelineView};
use super::widgets::{
    ACCENT, BG, CARD_HEIGHT, ERROR, FG, Icon, LINE, MUTED, PANEL, arrow_link, card, card_rects,
    link, settings_button,
};
use crate::state::{Action, Page, State};
use crate::text;
use crate::view::{Entry, ProjectView};

const BODY_FONT: f32 = 14.0;
const SMALL_FONT: f32 = 12.0;
const HEADER_HEIGHT: f32 = 34.0;
const CELL_PADDING: f32 = 8.0;
/// 授權表各欄的寬度比例。
const COLUMNS: [f32; 4] = [0.32, 0.18, 0.2, 0.3];
/// 免責頁內文的最大寬度。
const TEXT_WIDTH: f32 = 1000.0;
/// 專案清單的最大寬度。
const LIST_WIDTH: f32 = 640.0;
/// 文稿框的最小高度;視窗再矮就整頁上下捲。
const SCRIPT_MIN_HEIGHT: f32 = 120.0;

/// 畫出一整頁;使用者要換頁或開啟專案時回傳。`just_opened`:剛換成另一個專案,要從頭顯示。
pub fn show(
    ui: &mut Ui,
    state: &State,
    timeline: &mut TimelineView,
    just_opened: bool,
) -> Option<Action> {
    let page = state.page;
    let mut go = header(ui, page, state.project.as_ref());
    go = go.or(match page {
        Page::Home | Page::Settings => footer(ui, text::DISCLAIMER, Page::Disclaimer),
        Page::Disclaimer => footer(ui, text::BACK_HOME, Page::Home),
        Page::Wizard | Page::Full => None,
    });
    let body = Frame::NONE.fill(BG).inner_margin(Margin::same(16));
    let body = CentralPanel::default()
        .frame(body)
        .show(ui, |ui| match page {
            Page::Home => home(ui, state.recent()),
            Page::Wizard => pending(ui, text::WIZARD_PENDING),
            Page::Settings => pending(ui, text::SETTINGS_PENDING),
            Page::Full => match &state.project {
                Some(project) => {
                    project_view(ui, project, timeline, just_opened);
                    None
                }
                None => project_list(ui, state),
            },
            Page::Disclaimer => disclaimer(ui),
        });
    go.map(Action::Go).or(body.inner)
}

fn bar(margin: Margin) -> Frame {
    Frame::NONE.fill(PANEL).inner_margin(margin)
}

/// 頁首:「← 首頁」(首頁沒有)、標題、開啟中的專案名稱、設定圖示(設定頁沒有)。
fn header(ui: &mut Ui, page: Page, project: Option<&ProjectView>) -> Option<Page> {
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
                        // 剩下的寬度給專案名稱;放不下就截短,不擠到設定圖示
                        if let Some(project) = project {
                            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                                let name = two_colours(text::PROJECT, &project.name);
                                ui.add(Label::new(name).truncate());
                            });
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
fn home(ui: &mut Ui, recent: Option<&Entry>) -> Option<Action> {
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
            go = Some(Action::Go(Page::Wizard));
        }
        if card(ui, right, text::FULL, Icon::Lines).clicked() {
            go = Some(Action::Go(Page::Full));
        }
        if let Some(recent) = recent {
            ui.add_space(28.0);
            ui.vertical_centered(|ui| {
                ui.label(recent_line(recent));
                if arrow_link(ui, text::OPEN_FULL, BODY_FONT).clicked() {
                    go = Some(Action::Open(recent.name.clone()));
                }
            });
        }
    });
    go
}

/// 「最近的專案: 示範專案(12/07 10:30)」。
fn recent_line(recent: &Entry) -> LayoutJob {
    let updated = recent.updated.as_ref();
    let updated = updated.map_or(String::new(), |u| format!("({u})"));
    two_colours(text::RECENT, &format!(" {}{updated}", recent.name))
}

/// 灰色的說明接著一般顏色的內容。
fn two_colours(label: &str, content: &str) -> LayoutJob {
    let format = |color| TextFormat::simple(FontId::proportional(BODY_FONT), color);
    let mut job = LayoutJob::default();
    job.append(label, 0.0, format(MUTED));
    job.append(content, 0.0, format(FG));
    job
}

/// 白底、有框線的區塊。
fn panel(margin: Margin) -> Frame {
    let border = Stroke::new(1.0, LINE);
    Frame::NONE
        .fill(PANEL)
        .stroke(border)
        .corner_radius(8)
        .inner_margin(margin)
}

/// 完整模式還沒有開啟專案:打不開的原因(有的話)與專案清單。
fn project_list(ui: &mut Ui, state: &State) -> Option<Action> {
    let mut open = None;
    ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
        let width = ui.available_width().min(LIST_WIDTH);
        ui.vertical_centered(|ui| {
            ui.set_max_width(width);
            panel(Margin::symmetric(12, 10)).show(ui, |ui| {
                ui.set_min_width(ui.available_width());
                ui.with_layout(Layout::top_down(Align::Min), |ui| {
                    section_title(ui, text::SELECT_PROJECT);
                    if let Some(error) = &state.open_error {
                        ui.label(RichText::new(error).size(BODY_FONT).color(ERROR));
                        ui.add_space(4.0);
                    }
                    let note = |ui: &mut Ui, note: &str| {
                        ui.label(RichText::new(note).size(BODY_FONT).color(MUTED));
                    };
                    match &state.projects {
                        Err(error) => note(ui, &format!("{}{error}", text::LIST_FAILED)),
                        Ok(projects) if projects.is_empty() => note(ui, text::NO_PROJECTS),
                        Ok(projects) => {
                            for project in projects {
                                if project_row(ui, project) {
                                    open = Some(Action::Open(project.name.clone()));
                                }
                            }
                        }
                    }
                });
            });
        });
    });
    open
}

/// 清單的一列:左邊是名稱(連結),右邊是更新時間。回傳名稱有沒有被按。
fn project_row(ui: &mut Ui, project: &Entry) -> bool {
    let row = Frame::NONE
        .fill(BG)
        .corner_radius(6)
        .inner_margin(Margin::symmetric(8, 6));
    let row = row.show(ui, |ui| {
        let size = vec2(ui.available_width(), ui.spacing().interact_size.y);
        let right = Layout::right_to_left(Align::Center);
        ui.allocate_ui_with_layout(size, right, |ui| {
            if let Some(updated) = &project.updated {
                ui.label(RichText::new(updated).size(BODY_FONT).color(MUTED));
            }
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                ui.style_mut().wrap_mode = Some(TextWrapMode::Truncate);
                link(ui, &project.name, BODY_FONT, ACCENT).clicked()
            })
            .inner
        })
        .inner
    });
    row.inner
}

/// 唯讀檢視:提示、文稿(自己可以捲動)、時間軸。文稿框填滿剩下的高度;視窗太矮時整頁上下捲。
fn project_view(
    ui: &mut Ui,
    project: &ProjectView,
    timeline: &mut TimelineView,
    just_opened: bool,
) {
    let from_top = |area: ScrollArea| {
        if just_opened {
            area.vertical_scroll_offset(0.0)
        } else {
            area
        }
    };
    let bottom = ui.max_rect().height();
    let page = ScrollArea::vertical().id_salt("page").auto_shrink(false);
    from_top(page).show(ui, |ui| {
        let top = ui.cursor().top();
        let notice = RichText::new(text::READ_ONLY).size(BODY_FONT);
        ui.label(notice.color(MUTED));
        ui.add_space(4.0);
        section_title(ui, text::SCRIPT);

        const MARGIN: i8 = 8;
        const GAP: f32 = 8.0;
        let frame = f32::from(MARGIN) * 2.0 + 2.0; // 上下留白與框線
        let below = GAP + ui.spacing().item_spacing.y * 2.0 + timeline::height(ui);
        let room = bottom - (ui.cursor().top() - top) - frame - below;
        let page_scrolls = room < SCRIPT_MIN_HEIGHT;
        panel(Margin::same(MARGIN)).show(ui, |ui| {
            let height = room.max(SCRIPT_MIN_HEIGHT);
            ui.set_height(height);
            let script = ScrollArea::vertical().id_salt("script").auto_shrink(false);
            from_top(script).max_height(height).show(ui, |ui| {
                let script = RichText::new(&project.script).size(BODY_FONT).color(FG);
                ui.add(Label::new(script.line_height(Some(22.0))).wrap());
            });
        });
        ui.add_space(GAP);
        timeline.show_in_page(ui, &project.tracks, page_scrolls);
    });
}

/// 還沒移過來的功能。
fn pending(ui: &mut Ui, message: &str) -> Option<Action> {
    ui.add_space(8.0);
    ui.label(RichText::new(message).size(BODY_FONT).color(MUTED));
    None
}

fn disclaimer(ui: &mut Ui) -> Option<Action> {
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
