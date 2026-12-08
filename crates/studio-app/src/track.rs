//! 時間軸的座標計算:秒與像素互換、縮放、刻度,以及「畫面上看得到哪些方塊」(CHG-20261207-04 T2)。
//!
//! 與畫面框架無關,不引用 `egui`(代決 3);畫圖在 [`crate::ui::timeline`]。縮放級距、刻度間距、方塊最小寬度與
//! 時間軸最短長度沿用網頁版 `static/timeline.js`。
//!
//! 位置一律以 `f64` 計算,扣掉捲動位置之後才換成畫圖用的 `f32`:長專案放大後整條時間軸有數十萬像素以上,
//! 直接用 `f32` 會失去精度。

use project::Project;

use crate::text;

/// 縮放級距:每秒幾像素。
pub const ZOOMS: [f64; 7] = [10.0, 20.0, 40.0, 60.0, 100.0, 160.0, 240.0];
const DEFAULT_ZOOM: usize = 3;
/// 方塊至少畫這麼寬(像素),很短的片段才看得到。
pub const MIN_BLOCK_PX: f64 = 2.0;
/// 「#n 未合成」最多畫這麼寬(像素):12 級字的「#2000 未合成」加上左右留白。
pub const PENDING_PX: f64 = 96.0;
/// 時間軸至少畫出的秒數。
const MIN_SECONDS: f64 = 10.0;
/// 刻度之間至少隔這麼多像素。
const MIN_TICK_PX: f64 = 60.0;
const TICK_STEPS: [u64; 9] = [1, 2, 5, 10, 15, 30, 60, 120, 300];
const LAST_TICK_STEP: u64 = 600;
/// 秒數上限(約三萬年)。專案檔沒有限制單一音檔的長度,超過時以此計算,避免無限大進入座標。
const MAX_SECONDS: f64 = 1e12;

/// 縮放級距中的一級。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Zoom(usize);

impl Default for Zoom {
    fn default() -> Self {
        Self(DEFAULT_ZOOM)
    }
}

impl Zoom {
    /// 每秒幾像素。
    pub fn px_per_second(self) -> f64 {
        ZOOMS[self.0]
    }

    /// 放大一級;已是最大就不變。
    pub fn larger(self) -> Self {
        Self((self.0 + 1).min(ZOOMS.len() - 1))
    }

    /// 縮小一級;已是最小就不變。
    pub fn smaller(self) -> Self {
        Self(self.0.saturating_sub(1))
    }

    pub fn to_px(self, seconds: f64) -> f64 {
        seconds * self.px_per_second()
    }

    pub fn to_seconds(self, px: f64) -> f64 {
        px / self.px_per_second()
    }

    /// 刻度間距(秒)。
    pub fn tick_step(self) -> u64 {
        TICK_STEPS
            .into_iter()
            .find(|s| self.to_px(*s as f64) >= MIN_TICK_PX)
            .unwrap_or(LAST_TICK_STEP)
    }
}

/// 捲動後看得到的範圍(像素):左緣離時間軸起點多遠、有多寬。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Window {
    pub left: f64,
    pub width: f64,
}

impl Window {
    /// 左緣與右緣;非有限值、負值與極大值收進有效範圍。
    fn edges(self) -> (f64, f64) {
        let left = bounded(self.left);
        (left, left + bounded(self.width))
    }
}

/// 收進 `0..=MAX_SECONDS`;`NaN` 為 0。
fn bounded(value: f64) -> f64 {
    if value.is_nan() {
        0.0
    } else {
        value.clamp(0.0, MAX_SECONDS)
    }
}

/// 方塊的種類,決定顏色;只有語音軌會用到一般以外的種類。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Kind {
    #[default]
    Normal,
    /// 自錄的片段(網頁版 `.tl-seg.is-external`)。
    Recorded,
    /// 還沒有合成的片段(網頁版 `.tl-seg.is-pending`):沒有長度,寬度依文字而定。
    Pending,
}

/// 一個方塊(秒)。
#[derive(Debug, Clone, PartialEq)]
pub struct Block {
    pub start: f64,
    pub end: f64,
    pub text: String,
    pub kind: Kind,
}

impl Block {
    /// 至少佔這麼寬(像素)。
    fn min_px(&self) -> f64 {
        match self.kind {
            Kind::Normal | Kind::Recorded => MIN_BLOCK_PX,
            Kind::Pending => PENDING_PX,
        }
    }
}

/// 看得到的方塊:`x` 是方塊左緣相對於可見範圍左緣的像素(起點在左邊外面時為負)。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Placed<'a> {
    pub block: &'a Block,
    pub x: f32,
    pub width: f32,
}

/// 一條軌:方塊依起點排序。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Lane {
    blocks: Vec<Block>,
    /// `reach[i]` 是前 `i + 1` 個方塊中最晚的終點。圖片可以互相重疊,只看起點找不出「還沒結束的長圖片」。
    reach: Vec<f64>,
    /// 各方塊最小寬度(像素)的最大值。
    min_px: f64,
    /// 最後一個「未合成」方塊的起點(秒)。
    last_pending: Option<f64>,
}

impl Lane {
    /// 依起點穩定排序。非有限值、負值與極大值先收進有效範圍,終點不早於起點。
    pub fn new(mut blocks: Vec<Block>) -> Self {
        for b in &mut blocks {
            b.start = bounded(b.start);
            b.end = bounded(b.end).max(b.start);
        }
        blocks.sort_by(|a, b| a.start.total_cmp(&b.start));
        let reach = blocks
            .iter()
            .scan(0.0_f64, |latest, b| {
                *latest = latest.max(b.end);
                Some(*latest)
            })
            .collect();
        let min_px = blocks.iter().map(Block::min_px).fold(0.0, f64::max);
        let last_pending = blocks.iter().rfind(|b| b.kind == Kind::Pending);
        let last_pending = last_pending.map(|b| b.start);
        Self {
            blocks,
            reach,
            min_px,
            last_pending,
        }
    }

    pub fn blocks(&self) -> &[Block] {
        &self.blocks
    }

    /// 看得到的方塊,依起點排序。以二分搜尋找出範圍,不逐一檢查全部方塊。
    pub fn visible(&self, zoom: Zoom, window: Window) -> impl Iterator<Item = Placed<'_>> {
        let (left, right) = window.edges();
        // 到這裡為止的方塊都在左緣以前結束(很短的方塊會畫得比實際長,所以多留這麼多)
        let from = self
            .reach
            .partition_point(|end| zoom.to_px(*end) + self.min_px <= left);
        let to = self.blocks.partition_point(|b| zoom.to_px(b.start) < right);
        self.blocks
            .get(from..to)
            .unwrap_or_default()
            .iter()
            .filter_map(move |block| {
                let x = zoom.to_px(block.start);
                let width = (zoom.to_px(block.end) - x).max(block.min_px());
                (x + width > left).then_some(Placed {
                    block,
                    x: (x - left) as f32,
                    width: width as f32,
                })
            })
    }
}

/// 字幕、語音、畫面三條軌。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Tracks {
    pub cues: Lane,
    pub voice: Lane,
    pub images: Lane,
    duration: f64,
}

impl Tracks {
    /// 以 [`timeline::layout`] 算出起訖;方塊文字與網頁版相同。
    ///
    /// 沒有長度的片段是「#n 未合成」,放在當下的時間點。連續幾句時都在同一個位置,後一句蓋住前一句(與網頁版相同),
    /// 所以只留最後一句,不必每格畫看不到的方塊。
    pub fn from_project(project: &Project) -> Self {
        let layout = timeline::layout(project);
        // `layout.segments` 與 `project.segments` 同順序,每個片段一筆
        let mut voice: Vec<Block> = Vec::with_capacity(project.segments.len());
        for (i, (span, segment)) in layout.segments.iter().zip(&project.segments).enumerate() {
            let number = i + 1;
            let (text, kind) = if span.end > span.start {
                let recorded = segment.audio.as_ref().is_some_and(|a| a.key.is_none());
                let kind = if recorded {
                    Kind::Recorded
                } else {
                    Kind::Normal
                };
                (format!("#{number} {}", segment.text), kind)
            } else {
                (format!("#{number}{}", text::NOT_SYNTHESIZED), Kind::Pending)
            };
            if kind == Kind::Pending {
                voice.pop_if(|last| last.kind == Kind::Pending && last.start == span.start);
            }
            voice.push(Block {
                start: span.start,
                end: span.end,
                text,
                kind,
            });
        }
        let cues = layout
            .cues
            .into_iter()
            .map(|c| Block {
                start: c.start,
                end: c.end,
                text: c.text,
                kind: Kind::Normal,
            })
            .collect();
        let images = layout
            .images
            .iter()
            .map(|m| Block {
                start: m.start,
                end: m.end,
                text: asset_label(project, &m.file),
                kind: Kind::Normal,
            })
            .collect();
        Self {
            cues: Lane::new(cues),
            voice: Lane::new(voice),
            images: Lane::new(images),
            duration: bounded(layout.duration),
        }
    }

    /// 節目總長(秒)。
    pub fn duration(&self) -> f64 {
        self.duration
    }

    /// 時間軸畫出的秒數:總長再多留 2 秒,至少 10 秒。
    pub fn span_seconds(&self) -> f64 {
        (self.duration.ceil() + 2.0).max(MIN_SECONDS)
    }

    /// 捲動內容的寬度(像素):通常是 [`Self::span_seconds`];最後幾句未合成時,方塊在總長加停頓的位置,
    /// 可能超出,這時加寬到放得下整個方塊(網頁版的方塊也會撐開捲動範圍)。
    pub fn content_px(&self, zoom: Zoom) -> f64 {
        let span = zoom.to_px(self.span_seconds());
        let pending = self.voice.last_pending.map(|s| zoom.to_px(s) + PENDING_PX);
        pending.map_or(span, |end| span.max(end))
    }

    /// 看得到的刻度:相對於可見範圍左緣的像素與文字。包含左緣外面最近的一格,它的文字可能伸進畫面。
    pub fn ticks(&self, zoom: Zoom, window: Window) -> Vec<(f32, String)> {
        let (left, right) = window.edges();
        let step = zoom.tick_step();
        let last = zoom.to_seconds(right).min(self.span_seconds());
        let first = zoom.to_seconds(left) as u64 / step;
        (first..)
            .map(|i| i * step)
            .take_while(|s| *s as f64 <= last)
            .map(|s| ((zoom.to_px(s as f64) - left) as f32, tick_label(s)))
            .collect()
    }
}

/// 圖片的顯示名稱(網頁版 `Store.assetLabel`)。
fn asset_label(project: &Project, id: &str) -> String {
    let Some(asset) = project.assets.iter().find(|a| a.id == id) else {
        return text::ASSET_REMOVED.to_string();
    };
    match &asset.label {
        Some(Some(label)) if !label.is_empty() => label.clone(),
        _ => format!("{}.{}", asset.id, asset.ext),
    }
}

/// 刻度文字 `分:秒`,各至少兩位(網頁版 `fmtSeconds` 去掉尾端的 `.0`)。
pub fn tick_label(seconds: u64) -> String {
    format!("{:02}:{:02}", seconds / 60, seconds % 60)
}
