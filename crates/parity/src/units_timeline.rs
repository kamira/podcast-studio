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
//!
//! `split_cue_text` 的每段最多 24 字,不會達到 `parts` 精簡形式的門檻,結果一律為字串。

use serde_json::{Value, json};

use crate::Outcome;
use crate::units_project::{text_value, type_error};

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
