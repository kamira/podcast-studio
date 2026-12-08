//! 畫面。只有這個模組可以引用 `eframe` / `egui`(代決 3)。

pub mod fonts;

/// 視窗標題(沿用網頁版首頁的文字)。
const WINDOW_TITLE: &str = "Podcast 工作室";

/// T1 的空白畫面,還沒有任何內容。
struct App;

impl eframe::App for App {
    fn ui(&mut self, _ui: &mut eframe::egui::Ui, _frame: &mut eframe::Frame) {}
}

/// 開啟視窗並載入隨附字型,直到使用者關閉視窗才返回。
///
/// # Errors
/// 無法建立視窗或繪圖環境時,回傳錯誤說明。
pub fn run() -> Result<(), String> {
    let options = eframe::NativeOptions::default();
    eframe::run_native(
        WINDOW_TITLE,
        options,
        Box::new(|cc| {
            fonts::install(&cc.egui_ctx);
            Ok(Box::new(App))
        }),
    )
    .map_err(|err| err.to_string())
}
