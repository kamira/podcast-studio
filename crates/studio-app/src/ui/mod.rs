//! 畫面。只有這個模組可以引用 `eframe` / `egui`(代決 3)。

pub mod fonts;
mod pages;
pub mod timeline;
mod widgets;

use std::path::PathBuf;

use eframe::egui::{Context, Theme, Ui, ViewportBuilder};

use crate::state::{Action, State};
use crate::text;
use timeline::TimelineView;

/// `podcast-studio` 視窗一開始的大小。
pub const SIZE: [f32; 2] = [800.0, 600.0];

/// `podcast-studio` 的視窗內容。
pub struct App {
    pub state: State,
    timeline: TimelineView,
    /// 剛換成另一個專案,下一次繪製時文稿與頁面回到開頭。
    just_opened: bool,
}

impl App {
    pub fn new(state: State) -> Self {
        Self {
            state,
            timeline: TimelineView::default(),
            just_opened: false,
        }
    }

    /// 時間軸目前的縮放與捲動位置。
    pub fn timeline(&self) -> &TimelineView {
        &self.timeline
    }

    /// 畫出目前的頁面,並依使用者的操作換頁或開啟專案。
    pub fn show(&mut self, ui: &mut Ui) {
        // 畫面文字不能選取:沒有剪貼簿功能,選取只會讓游標變成輸入的樣子
        ui.style_mut().interaction.selectable_labels = false;
        let just_opened = std::mem::take(&mut self.just_opened);
        if let Some(action) = pages::show(ui, &self.state, &mut self.timeline, just_opened) {
            match action {
                Action::Go(page) => self.state.go(page),
                Action::Open(name) => {
                    self.state.open(&name);
                    self.timeline.rewind();
                    self.just_opened = true;
                }
            }
            ui.request_repaint();
        }
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }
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

/// 開啟 `podcast-studio` 的視窗;`root` 是資料目錄。
///
/// # Errors
/// 同 [`open`]。
pub fn run(root: PathBuf) -> Result<(), String> {
    open(text::APP_TITLE, SIZE, App::new(State::new(root)))
}
