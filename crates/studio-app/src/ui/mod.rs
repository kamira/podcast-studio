//! 畫面。只有這個模組可以引用 `eframe` / `egui`(代決 3)。

pub mod fonts;
pub mod timeline;

use eframe::egui::{Context, Theme, ViewportBuilder};

/// 視窗標題(沿用網頁版首頁的文字)。
const WINDOW_TITLE: &str = "Podcast 工作室";

/// T1 的空白畫面,還沒有任何內容。
struct App;

impl eframe::App for App {
    fn ui(&mut self, _ui: &mut eframe::egui::Ui, _frame: &mut eframe::Frame) {}
}

/// 每個視窗與無螢幕測試共用的初始化:隨附字型、淺色外觀(網頁版只有淺色)。
pub fn setup(ctx: &Context) {
    fonts::install(ctx);
    ctx.set_theme(Theme::Light);
}

/// 開啟視窗並以 [`setup`] 初始化,直到使用者關閉視窗才返回。正式程式與 `examples/ime_check.rs` 都走這裡。
///
/// # Errors
/// 無法建立視窗或繪圖環境時,回傳錯誤說明。
pub fn open(title: &str, size: [f32; 2], app: impl eframe::App + 'static) -> Result<(), String> {
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default().with_inner_size(size),
        ..eframe::NativeOptions::default()
    };
    eframe::run_native(
        title,
        options,
        Box::new(|cc| {
            setup(&cc.egui_ctx);
            Ok(Box::new(app))
        }),
    )
    .map_err(|err| err.to_string())
}

/// 開啟 `podcast-studio` 的視窗。
///
/// # Errors
/// 同 [`open`]。
pub fn run() -> Result<(), String> {
    open(WINDOW_TITLE, [800.0, 600.0], App)
}
