//! 時間軸(字幕、語音、畫面三條軌)的繪製(CHG-20261207-04 T2、T4)。
//!
//! 每一格只排版與繪製看得到的方塊([`crate::track::Lane::visible`]),片段再多也不影響捲動。
//! 顏色沿用 `static/style.css`(`.tl-cue`、`.tl-seg`、`.tl-seg.is-external`、`.tl-seg.is-pending`、`.tl-img`),文字在 [`crate::text`]。

use eframe::egui::{
    Align, Color32, FontId, Layout, Painter, Rect, ScrollArea, Sense, Shape, Stroke, StrokeKind,
    Ui, pos2,
    scroll_area::ScrollBarVisibility,
    style::ScrollStyle,
    text::{LayoutJob, TextWrapping},
    vec2,
};

use crate::text;
use crate::track::{Kind, Lane, Placed, Tracks, Window, Zoom};

const LABEL_WIDTH: f32 = 44.0;
const RULER_HEIGHT: f32 = 22.0;
const LANE_HEIGHT: f32 = 48.0;
const BLOCK_MARGIN: f32 = 5.0;
const BLOCK_RADIUS: f32 = 4.0;
const TEXT_PADDING: f32 = 5.0;
const BLOCK_FONT: f32 = 12.0;
const TICK_FONT: f32 = 11.0;
const EMPTY_FONT: f32 = 12.0;
const EMPTY_LEFT: f32 = 8.0;

const LINE: Color32 = Color32::from_rgb(0xd0, 0xd5, 0xdd);
const MUTED: Color32 = Color32::from_rgb(0x5d, 0x66, 0x73);
const PANEL: Color32 = Color32::WHITE;

/// 一條軌的名稱、方塊顏色,以及沒有方塊時的說明(空字串是不說明)。
struct LaneStyle {
    name: &'static str,
    block: BlockStyle,
    empty: &'static str,
}

#[derive(Clone, Copy)]
struct BlockStyle {
    fill: Color32,
    border: Color32,
    text: Color32,
}

const CUES: LaneStyle = LaneStyle {
    name: text::LANE_CUES,
    block: BlockStyle {
        fill: Color32::from_rgb(0xdb, 0xe7, 0xfb),
        border: Color32::from_rgb(0xb7, 0xcd, 0xf3),
        text: Color32::from_rgb(0x1d, 0x4f, 0x9c),
    },
    empty: "",
};
const VOICE: LaneStyle = LaneStyle {
    name: text::LANE_VOICE,
    block: BlockStyle {
        fill: Color32::from_rgb(0xe8, 0x89, 0x2b),
        border: Color32::from_rgb(0xe8, 0x89, 0x2b),
        text: Color32::WHITE,
    },
    empty: text::NO_SEGMENTS,
};
const IMAGES: LaneStyle = LaneStyle {
    name: text::LANE_IMAGES,
    block: BlockStyle {
        fill: Color32::from_rgb(0xd7, 0xef, 0xe0),
        border: Color32::from_rgb(0xa9, 0xd8, 0xbb),
        text: Color32::from_rgb(0x1e, 0x6b, 0x3e),
    },
    empty: text::NO_IMAGES,
};
/// 自錄的片段。
const RECORDED: BlockStyle = BlockStyle {
    fill: Color32::from_rgb(0xb8, 0x64, 0x1a),
    border: Color32::from_rgb(0xb8, 0x64, 0x1a),
    text: Color32::WHITE,
};
/// 還沒有合成的片段;框線是虛線。
const PENDING: BlockStyle = BlockStyle {
    fill: Color32::from_rgb(0xff, 0xf4, 0xe0),
    border: Color32::from_rgb(0xb7, 0x79, 0x1f),
    text: Color32::from_rgb(0xb7, 0x79, 0x1f),
};

/// 時間軸畫面的狀態:縮放與捲動位置。
#[derive(Debug, Default)]
pub struct TimelineView {
    zoom: Zoom,
    /// 可見範圍左緣離時間軸起點的像素。
    left: f32,
    /// 下一次繪製時回到開頭。
    rewind: bool,
}

/// 時間軸需要的高度:標題列、刻度列、三條軌與捲軸。寧可多算幾像素,頁面才不會差一點點而能捲動。
pub fn height(ui: &Ui) -> f32 {
    let title = ui.spacing().interact_size.y.max(24.0);
    let bar = ScrollStyle::solid().allocated_width();
    title + ui.spacing().item_spacing.y + RULER_HEIGHT + LANE_HEIGHT * 3.0 + bar + 4.0
}

impl TimelineView {
    pub fn with_zoom(zoom: Zoom) -> Self {
        Self {
            zoom,
            ..Self::default()
        }
    }

    pub fn zoom(&self) -> Zoom {
        self.zoom
    }

    /// 可見範圍左緣的時間(秒)。
    pub fn left_seconds(&self) -> f64 {
        self.zoom.to_seconds(f64::from(self.left))
    }

    /// 回到開頭,縮放不變。換成另一個專案時使用:`egui` 依畫面位置記住捲動區,不會自己歸零。
    pub fn rewind(&mut self) {
        self.rewind = true;
    }

    /// 畫出標題列(含縮放)與可左右捲動的三條軌。上下滾輪也能左右捲。
    pub fn show(&mut self, ui: &mut Ui, tracks: &Tracks) {
        self.show_in_page(ui, tracks, false);
    }

    /// 同 [`Self::show`];`page_scrolls` 表示所在的頁面現在可以上下捲,這時上下滾輪留給頁面。
    pub fn show_in_page(&mut self, ui: &mut Ui, tracks: &Tracks, page_scrolls: bool) {
        let mut zoom = self.zoom;
        ui.horizontal(|ui| {
            ui.strong(text::TIMELINE);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.button(text::ZOOM_IN).clicked() {
                    zoom = zoom.larger();
                }
                ui.label(text::ZOOM);
                if ui.button(text::ZOOM_OUT).clicked() {
                    zoom = zoom.smaller();
                }
            });
        });
        // 縮放後左緣仍停在同一個時間
        let mut jump = (zoom != self.zoom).then(|| zoom.to_px(self.left_seconds()) as f32);
        if std::mem::take(&mut self.rewind) {
            jump = Some(0.0);
        }
        self.zoom = zoom;

        let lanes = [
            (&CUES, &tracks.cues),
            (&VOICE, &tracks.voice),
            (&IMAGES, &tracks.images),
        ];
        let height = RULER_HEIGHT + LANE_HEIGHT * lanes.len() as f32;
        ui.horizontal_top(|ui| {
            ui.spacing_mut().item_spacing.x = 0.0;
            let (labels, _) = ui.allocate_exact_size(vec2(LABEL_WIDTH, height), Sense::hover());
            for (i, (style, _)) in lanes.iter().enumerate() {
                ui.put(
                    lane_rect(labels, i),
                    eframe::egui::Label::new(style.name).selectable(false),
                );
            }
            // 一般滑鼠只有上下滾輪:頁面不需要它時,用來左右捲
            ui.style_mut().always_scroll_the_only_direction = !page_scrolls;
            self.show_lanes(ui, tracks, &lanes, height, jump);
        });
    }

    fn show_lanes(
        &mut self,
        ui: &mut Ui,
        tracks: &Tracks,
        lanes: &[(&LaneStyle, &Lane)],
        height: f32,
        jump: Option<f32>,
    ) {
        // 捲軸一直顯示,而且不蓋住軌
        ui.spacing_mut().scroll = ScrollStyle {
            foreground_color: true, // 深色捲軸,在淺色底上才看得清楚
            ..ScrollStyle::solid()
        };
        let mut area = ScrollArea::horizontal()
            .scroll_bar_visibility(ScrollBarVisibility::AlwaysVisible)
            .auto_shrink([false, true]);
        if let Some(left) = jump {
            area = area.horizontal_scroll_offset(left);
        }
        let width = self.zoom.to_px(tracks.span_seconds()) as f32;
        let output = area.show(ui, |ui| {
            ui.allocate_exact_size(vec2(width, height), Sense::hover());
        });
        self.left = output.state.clamped_offset().x;

        // 捲動區只負責捲軸與位置,內容在這裡依可見範圍畫,座標不受整條時間軸的長度影響
        let mut area = output.inner_rect;
        area.set_height(height);
        let painter = ui.painter_at(area);
        let window = Window {
            left: f64::from(self.left),
            width: f64::from(area.width()),
        };
        painter.rect_filled(area, 0.0, PANEL);
        for (x, label) in tracks.ticks(self.zoom, window) {
            let x = area.left() + x;
            painter.vline(
                x,
                area.top()..=area.top() + RULER_HEIGHT,
                Stroke::new(1.0, LINE),
            );
            let galley = painter.layout_no_wrap(label, FontId::proportional(TICK_FONT), MUTED);
            painter.galley(pos2(x + 3.0, area.top() + 3.0), galley, MUTED);
        }
        for (i, (style, lane)) in lanes.iter().enumerate() {
            let rect = lane_rect(area, i);
            painter.hline(rect.x_range(), rect.top(), Stroke::new(1.0, LINE));
            if lane.blocks().is_empty() && !style.empty.is_empty() {
                let font = FontId::proportional(EMPTY_FONT);
                let galley = painter.layout_no_wrap(style.empty.to_owned(), font, MUTED);
                let x = rect.left() + EMPTY_LEFT - self.left;
                let at = pos2(x, rect.center().y - galley.size().y / 2.0);
                painter.galley(at, galley, MUTED);
            }
            for placed in lane.visible(self.zoom, window) {
                draw_block(&painter, rect, style, placed);
            }
        }
        painter.rect_stroke(area, 0.0, Stroke::new(1.0, LINE), StrokeKind::Inside);
    }
}

/// 第 `index` 條軌的位置;`area` 含上方的刻度列。
fn lane_rect(area: Rect, index: usize) -> Rect {
    let top = area.top() + RULER_HEIGHT + LANE_HEIGHT * index as f32;
    Rect::from_min_size(pos2(area.left(), top), vec2(area.width(), LANE_HEIGHT))
}

fn draw_block(painter: &Painter, lane: Rect, style: &LaneStyle, placed: Placed<'_>) {
    let kind = placed.block.kind;
    let color = match kind {
        Kind::Normal => style.block,
        Kind::Recorded => RECORDED,
        Kind::Pending => PENDING,
    };
    let mut block = Rect::from_min_size(
        pos2(lane.left() + placed.x, lane.top() + BLOCK_MARGIN),
        vec2(placed.width, lane.height() - BLOCK_MARGIN * 2.0),
    );
    let room = block.width() - TEXT_PADDING * 2.0;
    // 放不下一個字就不寫
    let galley = (room >= BLOCK_FONT).then(|| {
        let font = FontId::proportional(BLOCK_FONT);
        let text = placed.block.text.clone();
        let mut job = LayoutJob::simple_singleline(text, font, color.text);
        job.wrap = TextWrapping::truncate_at_width(room);
        painter.layout_job(job)
    });
    let border = Stroke::new(1.0, color.border);
    if kind == Kind::Pending {
        if let Some(galley) = &galley {
            block.set_width(galley.size().x + TEXT_PADDING * 2.0);
        }
        painter.rect_filled(block, BLOCK_RADIUS, color.fill);
        let edge = block.shrink(0.5);
        let corners = [
            edge.left_top(),
            edge.right_top(),
            edge.right_bottom(),
            edge.left_bottom(),
            edge.left_top(),
        ];
        painter.extend(Shape::dashed_line(&corners, border, 4.0, 3.0));
    } else {
        painter.rect(block, BLOCK_RADIUS, color.fill, border, StrokeKind::Inside);
    }
    if let Some(galley) = galley {
        let y = block.center().y - galley.size().y / 2.0;
        painter.galley(pos2(block.left() + TEXT_PADDING, y), galley, color.text);
    }
}
