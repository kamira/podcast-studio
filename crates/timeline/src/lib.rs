//! 時間軸計算(`timeline.py` 的 Rust 版;CHG-20261207-02,路線圖第 6 筆)。
//!
//! 本筆沒有任何產品呼叫端,Python 版行為不變。結果須與 Python 逐字相同,
//! 由 `crates/parity` 的 `timeline.*` 單元比對;修改 `timeline.py` 時須一併檢查本 crate。
//!
//! - 字幕切分(T1):四個字幕常數與 [`split_cue_text`]。
//! - 排程(T2):片段長度 [`segment_seconds`];[`layout`] 依專案算出片段、字幕與畫面軌的起訖和總長([`Layout`])。
//!
//! 與 Python 的刻意差異只有兩項(CHG-20261207-02 代決 8):D-1 極大長度與非有限值不 panic、數值不保證有意義;
//! D-2 Python 丟例外的情況以型別表達(缺欄位或型別錯由型別排除,沒有音檔的片段 [`segment_seconds`] 回 `None`)。
//!
//! 純計算:不讀寫檔案、不連網、不啟動程序、不看時間、不取亂數;`src/` 不含平台條件編譯(Global Constraints)。
#![forbid(unsafe_code)]

mod cues;
mod layout;

pub use cues::{CUE_BREAKS, CUE_MAX_CHARS, CUE_SNAP, CUE_TRIM, split_cue_text};
pub use layout::{Cue, ImageSpan, Layout, SegmentSpan, layout, segment_seconds};
