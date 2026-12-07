//! `timeline.*` 的 Rust 比對單元(CHG-20261207-02 代決 10);Python 端對應單元在 `py/adapter.py`
//! (只在單元函式內延後 `import timeline`,Windows 上無法載入,三平台以預期結果表
//! `tests/data/timeline_expected.json` 斷言 Rust,見 `tests/timeline_parity.rs`)。
//!
//! 結果逐字比對,沒有容許誤差(代決 7)。輸入格式不符 → `error type`。
//!
//! | 單元 | 輸入 | 接受時的值 |
//! |------|------|------------|
//! | `timeline.constants` | 忽略 | `{"cue_max_chars", "cue_snap", "cue_breaks", "cue_trim"}`(字元集合為排序後的碼位) |
//! | `timeline.split_cue_text` | 字串或 `{"parts": [片段…]}`([`text_value`]) | `{"value": [各段文字…]}` |
//! | `timeline.layout` | `{"project": 專案}`;`project.segments[].text` 可為字串或 `{"parts"}` | `{"value": 排程, "repr"}`(鍵同 Python `layout()` 的回傳值) |
//!
//! `timeline.layout` 兩邊都先以 `Project::from_dict`(Python `Project.from_dict`)驗證專案(代決 4),驗證失敗回
//! `{"class", "errors"}`;`repr` 為鍵排序的 Python `json.dumps` 寫法,連 `1.0` 與 `1`、`0.0` 與 `-0.0` 一起比對。
//!
//! 每段字幕最多 24 字,不會達到 `parts` 精簡形式的門檻,結果中的文字一律為字串。

use project::Project;
use serde_json::{Value, json};
use timeline::Layout;

use crate::Outcome;
use crate::units_project::{error_result, text_value, type_error, value_result};

fn sorted_codes(chars: &[char]) -> Vec<u32> {
    let mut codes: Vec<u32> = chars.iter().map(|&c| u32::from(c)).collect();
    codes.sort_unstable();
    codes
}

/// `timeline.constants`:忽略輸入,回 `timeline.py` 的四個常數(與轉接器的 `timeline_constants` 同一組鍵)。
pub fn timeline_constants(_input: &Value) -> Outcome {
    Outcome::Ok(json!({
        "cue_max_chars": timeline::CUE_MAX_CHARS,
        "cue_snap": timeline::CUE_SNAP,
        "cue_breaks": sorted_codes(&timeline::CUE_BREAKS),
        "cue_trim": sorted_codes(&timeline::CUE_TRIM),
    }))
}

/// `timeline.split_cue_text`:輸入為字串或 `{"parts"}`。
pub fn timeline_split_cue_text(input: &Value) -> Outcome {
    match text_value(input) {
        Some(text) => Outcome::Ok(json!({"value": timeline::split_cue_text(&text)})),
        None => type_error(),
    }
}

/// `timeline.layout` 的輸入 `{"project"}` → 交給 `Project::from_dict` 的專案(片段文字的 `{"parts"}` 在驗證前展開);
/// 缺 `project` 或 `parts` 不合格回 `None`(→ `error type`)。
fn project_data(input: &Value) -> Option<Value> {
    let mut data = input.as_object()?.get("project")?.clone();
    if let Some(segments) = data.get_mut("segments").and_then(Value::as_array_mut) {
        for segment in segments {
            if let Some(t) = segment.get_mut("text")
                && t.is_object()
            {
                *t = Value::String(text_value(t)?);
            }
        }
    }
    Some(data)
}

/// 排程的 JSON 值(鍵同 Python `layout()` 的回傳值)。
fn layout_value(out: &Layout) -> Value {
    let segments: Vec<Value> = out
        .segments
        .iter()
        .map(|s| json!({"id": s.id, "start": s.start, "end": s.end}))
        .collect();
    let cues: Vec<Value> = out
        .cues
        .iter()
        .map(|c| json!({"segment": c.segment, "start": c.start, "end": c.end, "text": c.text}))
        .collect();
    let images: Vec<Value> = out
        .images
        .iter()
        .map(|m| json!({"id": m.id, "file": m.file, "start": m.start, "end": m.end}))
        .collect();
    json!({"segments": segments, "cues": cues, "images": images, "duration": out.duration})
}

/// `timeline.layout`:驗證專案後計算排程。
pub fn timeline_layout(input: &Value) -> Outcome {
    let Some(data) = project_data(input) else {
        return type_error();
    };
    match Project::from_dict(&data) {
        Ok(p) => value_result(layout_value(&timeline::layout(&p))),
        Err(e) => error_result(&e),
    }
}
