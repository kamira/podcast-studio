//! 時間軸計算(`timeline.py` 的 Rust 版;CHG-20261207-02,路線圖第 6 筆)。
//!
//! 依 task 逐步加入;本筆沒有任何產品呼叫端,Python 版行為不變。結果須與 Python 逐字相同,
//! 由 `crates/parity` 的 `timeline.*` 單元比對;修改 `timeline.py` 時須一併檢查本 crate。
//!
//! 目前的內容(T1):四個字幕常數與字幕切分 [`split_cue_text`]。片段、字幕時間與畫面軌的排程由 T2 加入。
//!
//! 純計算:不讀寫檔案、不連網、不啟動程序、不看時間、不取亂數;`src/` 不含平台條件編譯(Global Constraints)。
#![forbid(unsafe_code)]

mod cues;

pub use cues::{CUE_BREAKS, CUE_MAX_CHARS, CUE_SNAP, CUE_TRIM, split_cue_text};
