//! 片段長度與排程(Python `timeline.py` 的 `segment_seconds`、`layout` 與內部函式 `_ms`、`_sec`、`_share`、`_cues`)。
//!
//! 起訖一律以整數毫秒累加,最後才換成秒,不累積浮點誤差;數值做法見 CHG-20261207-02 代決 6。

use std::cmp::Ordering;

use project::Project;
use project::model::{Image, Segment};
use project::post::{effective_pause, effective_speed, is_post_fresh};
use project::pystr::{char_len, py_strip};

use crate::cues::{CUE_TRIM, split_cue_text};

/// 一個片段的起訖(秒);沒有音檔的片段起訖相同。
#[derive(Debug, Clone, PartialEq)]
pub struct SegmentSpan {
    /// 片段 id。
    pub id: String,
    pub start: f64,
    pub end: f64,
}

/// 一段字幕(秒)。
#[derive(Debug, Clone, PartialEq)]
pub struct Cue {
    /// 所屬片段的 id。
    pub segment: String,
    pub start: f64,
    pub end: f64,
    /// 顯示文字(去掉頭尾空白與尾端標點)。
    pub text: String,
}

/// 畫面軌的一張圖片(秒)。
#[derive(Debug, Clone, PartialEq)]
pub struct ImageSpan {
    /// 圖片在畫面軌的 id。
    pub id: String,
    /// 圖片素材的 id(不是檔名)。
    pub file: String,
    pub start: f64,
    pub end: f64,
}

/// [`layout`] 的結果;欄位名與 Python 回傳值的鍵相同,時間單位為秒(毫秒精度)。
#[derive(Debug, Clone, PartialEq)]
pub struct Layout {
    /// 依專案的片段順序,每個片段一筆。
    pub segments: Vec<SegmentSpan>,
    pub cues: Vec<Cue>,
    /// 依起點排序。
    pub images: Vec<ImageSpan>,
    /// 總長:最後一個有音檔片段的終點,不含片尾停頓。
    pub duration: f64,
}

/// 秒 → 整數毫秒(Python `_ms`:四捨五入,0.5 進位)。
///
/// 浮點運算的步驟與 Python 相同。超出 `i64` 時飽和、`NaN` 為 0(`as` 的規則;D-1)。
fn to_ms(seconds: f64) -> i64 {
    (seconds * 1000.0 + 0.5).floor() as i64
}

/// 整數毫秒 → 秒(Python `_sec`)。
fn to_sec(ms: i64) -> f64 {
    ms as f64 / 1000.0
}

/// 片段 `start`~`end` 之中,`total` 字的前 `done` 字說完的時間(Python `start + _share(end - start, done, total)`:
/// 四捨五入,0.5 進位)。`done` ≤ `total`、`total` > 0,結果在 `start` 與 `end` 之間。
fn at_char(start: i64, end: i64, done: usize, total: usize) -> i64 {
    let (from, done, total) = (i128::from(start), done as i128, total as i128);
    let span = i128::from(end) - from;
    (from + (2 * span * done + total).div_euclid(2 * total)) as i64
}

/// 一個片段的字幕(Python `_cues`):依字數比例分時間,最後一段的終點固定為片段終點;去完標點是空的就不輸出,
/// 但時間照樣往前推。
fn push_cues(out: &mut Vec<Cue>, segment: &Segment, start: i64, end: i64) {
    let parts = split_cue_text(&segment.text);
    let total = char_len(&segment.text).max(1);
    let (mut from, mut done) = (start, 0);
    for (i, part) in parts.iter().enumerate() {
        done += char_len(part);
        let to = if i + 1 == parts.len() {
            end
        } else {
            at_char(start, end, done, total)
        };
        // 先去頭尾空白,再去尾端標點;之後不再去空白(Python `part.strip().rstrip(CUE_TRIM)`)
        let shown = py_strip(part).trim_end_matches(CUE_TRIM);
        if !shown.is_empty() {
            out.push(Cue {
                segment: segment.id.clone(),
                start: to_sec(from),
                end: to_sec(to),
                text: shown.to_string(),
            });
        }
        from = to;
    }
}

/// 圖片依起點的順序(代決 6;須為全序,否則 `sort_by` 可能 panic):非 `NaN` 比大小(-0.0 與 0.0 相等),
/// `NaN` 排在後面,`NaN` 彼此相等。
fn by_start(a: &Image, b: &Image) -> Ordering {
    match a.start.partial_cmp(&b.start) {
        Some(order) => order,
        // 至少一個是 NaN:false(不是 NaN)排在 true 前面
        None => a.start.is_nan().cmp(&b.start.is_nan()),
    }
}

/// 片段長度(變速前,秒):後製結果仍有效時取後製後長度,否則取合成或自錄的長度。
///
/// 沒有音檔的片段回 `None`(Python 丟例外;CHG-20261207-02 代決 8 D-2)。
pub fn segment_seconds(segment: &Segment) -> Option<f64> {
    let audio = segment.audio.as_ref()?;
    match &segment.post {
        Some(post) if is_post_fresh(segment) => post.seconds.as_f64(),
        _ => audio.seconds.as_f64(),
    }
}

/// 依專案算出片段、字幕、畫面軌的起訖與總長。不讀檔、不改專案。
///
/// - 片段起點 = 前一個有音檔片段的終點 + 該片段之後的停頓;長度 = [`segment_seconds`] ÷ 實際語速。
/// - 沒有音檔的片段長度為 0、放在當下的起點,不出字幕,自己的停頓不計,也不影響後面的片段。
/// - 圖片依起點穩定排序;沒有終點時取總長,超過總長時截到總長;起點不早於總長,或終點不晚於起點時不輸出。
///
/// 匯出端須自行拒絕仍有片段沒有音檔,或總長超過上限的專案。極大長度與非有限值(D-1)不 panic,數值不保證有意義。
pub fn layout(project: &Project) -> Layout {
    let mut segments = Vec::with_capacity(project.segments.len());
    let mut cues = Vec::new();
    let mut cursor = 0_i64; // 最後一個有音檔片段的終點(毫秒)
    let mut pending = 0_i64; // 該片段之後的停頓(毫秒)
    for segment in &project.segments {
        let start = cursor.saturating_add(pending);
        let seconds = segment_seconds(segment);
        let end = seconds.map_or(start, |s| {
            start.saturating_add(to_ms(s / effective_speed(project, segment)))
        });
        segments.push(SegmentSpan {
            id: segment.id.clone(),
            start: to_sec(start),
            end: to_sec(end),
        });
        if seconds.is_some() {
            push_cues(&mut cues, segment, start, end);
            (cursor, pending) = (end, to_ms(effective_pause(project, segment)));
        }
    }
    let duration = cursor;

    let mut sorted: Vec<&Image> = project.images.iter().collect();
    sorted.sort_by(|a, b| by_start(a, b));
    let images = sorted
        .into_iter()
        .filter_map(|image| {
            let start = to_ms(image.start);
            let end = image.end.map_or(duration, |e| to_ms(e).min(duration));
            (start < duration && start < end).then(|| ImageSpan {
                id: image.id.clone(),
                file: image.asset.clone(),
                start: to_sec(start),
                end: to_sec(end),
            })
        })
        .collect();
    Layout {
        segments,
        cues,
        images,
        duration: to_sec(duration),
    }
}
