//! 時間軸(字幕、語音、畫面三條軌)的繪製(CHG-20261207-04 T2)。
//!
//! 每一格只排版與繪製看得到的方塊([`crate::track::Lane::visible`]),片段再多也不影響捲動。
//! 顏色沿用 `static/style.css`(`.tl-cue`、`.tl-seg`、`.tl-img`),文字沿用 `static/index.html`。

use eframe::egui::{
    Align, Color32, FontId, Layout, Painter, Rect, ScrollArea, Sense, Stroke, StrokeKind, Ui, pos2,
    scroll_area::ScrollBarVisibility,
    style::ScrollStyle,
    text::{LayoutJob, TextWrapping},
    vec2,
};

use crate::track::{Lane, Tracks, Window, Zoom};

const TITLE: &str = "時間軸";
const ZOOM_OUT: &str = "－";
const ZOOM_LABEL: &str = "縮放";
const ZOOM_IN: &str = "＋";

const LABEL_WIDTH: f32 = 44.0;
const RULER_HEIGHT: f32 = 22.0;
const LANE_HEIGHT: f32 = 48.0;
const BLOCK_MARGIN: f32 = 5.0;
const BLOCK_RADIUS: f32 = 4.0;
const TEXT_PADDING: f32 = 5.0;
const BLOCK_FONT: f32 = 12.0;
const TICK_FONT: f32 = 11.0;

const LINE: Color32 = Color32::from_rgb(0xd0, 0xd5, 0xdd);
const MUTED: Color32 = Color32::from_rgb(0x5d, 0x66, 0x73);
const PANEL: Color32 = Color32::WHITE;

/// 一條軌的名稱與方塊顏色。
struct LaneStyle {
    name: &'static str,
    fill: Color32,
    border: Color32,
    text: Color32,
}

const CUES: LaneStyle = LaneStyle {
    name: "字幕",
    fill: Color32::from_rgb(0xdb, 0xe7, 0xfb),
    border: Color32::from_rgb(0xb7, 0xcd, 0xf3),
    text: Color32::from_rgb(0x1d, 0x4f, 0x9c),
};
const VOICE: LaneStyle = LaneStyle {
    name: "語音",
    fill: Color32::from_rgb(0xe8, 0x89, 0x2b),
    border: Color32::from_rgb(0xe8, 0x89, 0x2b),
    text: Color32::WHITE,
};
const IMAGES: LaneStyle = LaneStyle {
    name: "畫面",
    fill: Color32::from_rgb(0xd7, 0xef, 0xe0),
    border: Color32::from_rgb(0xa9, 0xd8, 0xbb),
    text: Color32::from_rgb(0x1e, 0x6b, 0x3e),
};

/// 時間軸畫面的狀態:縮放與捲動位置。
#[derive(Debug, Default)]
pub struct TimelineView {
    zoom: Zoom,
    /// 可見範圍左緣離時間軸起點的像素。
    left: f32,
}

impl TimelineView {
    pub fn with_zoom(zoom: Zoom) -> Self {
        Self { zoom, left: 0.0 }
    }

    pub fn zoom(&self) -> Zoom {
        self.zoom
    }

    /// 可見範圍左緣的時間(秒)。
    pub fn left_seconds(&self) -> f64 {
        self.zoom.to_seconds(f64::from(self.left))
    }

    /// 畫出標題列(含縮放)與可左右捲動的三條軌。
    pub fn show(&mut self, ui: &mut Ui, tracks: &Tracks) {
        let mut zoom = self.zoom;
        ui.horizontal(|ui| {
            ui.strong(TITLE);
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.button(ZOOM_IN).clicked() {
                    zoom = zoom.larger();
                }
                ui.label(ZOOM_LABEL);
                if ui.button(ZOOM_OUT).clicked() {
                    zoom = zoom.smaller();
                }
            });
        });
        // 縮放後左緣仍停在同一個時間
        let jump = (zoom != self.zoom).then(|| zoom.to_px(self.left_seconds()) as f32);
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
        // 捲軸一直顯示,而且不蓋住軌;一般滑鼠的上下滾輪也能左右捲
        ui.spacing_mut().scroll = ScrollStyle {
            foreground_color: true, // 深色捲軸,在淺色底上才看得清楚
            ..ScrollStyle::solid()
        };
        ui.style_mut().always_scroll_the_only_direction = true;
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
            draw_lane(&painter, rect, style, lane, self.zoom, window);
        }
        painter.rect_stroke(area, 0.0, Stroke::new(1.0, LINE), StrokeKind::Inside);
    }
}

/// 第 `index` 條軌的位置;`area` 含上方的刻度列。
fn lane_rect(area: Rect, index: usize) -> Rect {
    let top = area.top() + RULER_HEIGHT + LANE_HEIGHT * index as f32;
    Rect::from_min_size(pos2(area.left(), top), vec2(area.width(), LANE_HEIGHT))
}

fn draw_lane(
    painter: &Painter,
    rect: Rect,
    style: &LaneStyle,
    lane: &Lane,
    zoom: Zoom,
    window: Window,
) {
    for placed in lane.visible(zoom, window) {
        let block = Rect::from_min_size(
            pos2(rect.left() + placed.x, rect.top() + BLOCK_MARGIN),
            vec2(placed.width, rect.height() - BLOCK_MARGIN * 2.0),
        );
        painter.rect(
            block,
            BLOCK_RADIUS,
            style.fill,
            Stroke::new(1.0, style.border),
            StrokeKind::Inside,
        );
        let room = block.width() - TEXT_PADDING * 2.0;
        if room < BLOCK_FONT {
            continue; // 放不下一個字
        }
        let mut job = LayoutJob::simple_singleline(
            placed.block.text.clone(),
            FontId::proportional(BLOCK_FONT),
            style.text,
        );
        job.wrap = TextWrapping::truncate_at_width(room);
        let galley = painter.layout_job(job);
        let at = pos2(
            block.left() + TEXT_PADDING,
            block.center().y - galley.size().y / 2.0,
        );
        painter.galley(at, galley, style.text);
    }
}
