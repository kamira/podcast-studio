//! 畫面。只有這個模組可以引用 `eframe` / `egui`(代決 3)。

/// 視窗標題(沿用網頁版首頁的文字)。
const WINDOW_TITLE: &str = "Podcast 工作室";

/// 開啟視窗,直到使用者關閉才返回。T1 是空白視窗,還沒有任何內容。
///
/// # Errors
/// 無法建立視窗或繪圖環境時,回傳錯誤說明。
pub fn run() -> Result<(), String> {
    let options = eframe::NativeOptions::default();
    eframe::run_ui_native(WINDOW_TITLE, options, |_ui, _frame| {}).map_err(|err| err.to_string())
}
