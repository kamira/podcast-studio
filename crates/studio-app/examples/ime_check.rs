//! 注音測試視窗(CHG-20261207-04 T2、停點 B):使用者照畫面上的七步操作,確認注音輸入、字型與時間軸捲動。
//!
//! ```text
//! cargo run --release --locked --offline -p studio-app --example ime_check
//! ```
//!
//! 與正式程式用同一個開視窗函式與字型([`ui::open`]、[`ui::setup`])。時間軸用 `make_demo` 的 2000 片段專案,
//! 在記憶體產生。不讀寫檔案、不連網;輸入的文字只留在視窗裡,關閉就消失。
#![forbid(unsafe_code)]

use std::process::ExitCode;

use eframe::egui::{FontId, Frame, Margin, RichText, ScrollArea, TextEdit, Ui};
use studio_app::track::Tracks;
use studio_app::ui::{self, timeline::TimelineView};

#[allow(dead_code)] // 這裡只用合成專案,不用命令列與寫檔的部分
#[path = "make_demo.rs"]
pub mod make_demo;

/// 視窗大小:七步說明與輸入框要同時看得到。
pub const SIZE: [f32; 2] = [1100.0, 760.0];
/// 第 4 步做完時兩個輸入框應有的文字。
pub const TARGET: &str = "今天天氣真的很好";
/// 輸入框右邊留給比對結果的寬度。
const RESULT_WIDTH: f32 = 80.0;
const FONT_SAMPLE: &str = "ㄅㄆㄇㄈ ˊˇˋ˙ 繁體中文 ，。「」 かな";

/// 七個步驟:要做什麼、應該看到什麼(CHG-20261207-04「### 注音實測步驟」)。
pub const STEPS: [(&str, &str); 7] = [
    (
        "點一下「單行」的框,用注音打「今天天氣很好」,先不要按 Enter。",
        "打字途中看得到正在組的注音或字。",
    ),
    (
        "還在組字時按 ↓,從候選字裡選出正確的字。",
        "候選字視窗出現在游標旁邊;選完文字正確。",
    ),
    ("按 Enter 確認。", "只確認文字,沒有多出換行或重複的字。"),
    (
        "把游標移到「天氣」後面,插入「真的」,按 Enter 確認。",
        "插在正確位置,右邊顯示「文字相符」。",
    ),
    (
        "在「單行」最後面打幾個注音,不要選字,按 Backspace;再打幾個注音,按 Esc。",
        "Backspace 只刪注音,不刪前面的字;Esc 可以取消(和你平常用的程式一樣就算)。",
    ),
    (
        "在「多行」的框重做第 1 到 4 步,再切到英文打 abc、刪掉,切回注音。",
        "結果和單行一樣,最後顯示「文字相符」。",
    ),
    (
        "看「字型」那一行;再左右捲動下面的時間軸。",
        "字型沒有方框;捲動沒有明顯卡頓。",
    ),
];

/// 視窗內容。
pub struct ImeCheck {
    single: String,
    multi: String,
    tracks: Tracks,
    timeline: TimelineView,
}

impl Default for ImeCheck {
    fn default() -> Self {
        Self {
            single: String::new(),
            multi: String::new(),
            tracks: Tracks::from_project(&make_demo::long_project()),
            timeline: TimelineView::default(),
        }
    }
}

impl ImeCheck {
    pub fn show(&mut self, ui: &mut Ui) {
        Frame::central_panel(ui.style())
            .inner_margin(Margin::same(16))
            .show(ui, |ui| {
                ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
                    ui.heading("注音測試");
                    ui.label("請照順序做七步,每一步記下「是」或「否」。做完把結果告訴 Claude,再關掉視窗。");
                    ui.add_space(8.0);
                    ui.columns_const(|[steps, fields]| {
                        show_steps(steps);
                        self.show_fields(fields);
                    });
                    ui.add_space(12.0);
                    ui.label(format!(
                        "下面是 {} 個片段的時間軸,可以左右捲動。",
                        self.tracks.voice.blocks().len()
                    ));
                    self.timeline.show(ui, &self.tracks);
                });
            });
    }

    fn show_fields(&mut self, ui: &mut Ui) {
        ui.label(RichText::new(format!("請輸入:{TARGET}")).size(18.0));
        ui.add_space(8.0);
        show_field(ui, "單行", &mut self.single, false);
        show_field(ui, "多行", &mut self.multi, true);
        ui.label(RichText::new(format!("字型:{FONT_SAMPLE}")).size(18.0));
    }
}

/// 一個輸入框:右邊是比對結果,下面是目前內容。換行寫成「(換行)」,多出來的換行才看得到。
fn show_field(ui: &mut Ui, name: &str, text: &mut String, multiline: bool) {
    let label = ui.label(name).id;
    ui.horizontal_top(|ui| {
        // 沒有點到的框也要有框線
        let line = ui.visuals().widgets.noninteractive.fg_stroke;
        ui.visuals_mut().widgets.inactive.bg_stroke = line;
        let width = ui.available_width() - RESULT_WIDTH;
        let edit = if multiline {
            TextEdit::multiline(text).desired_rows(3)
        } else {
            TextEdit::singleline(text)
        };
        ui.add(edit.font(FontId::proportional(20.0)).desired_width(width))
            .labelled_by(label);
        ui.strong(if text == TARGET {
            "文字相符"
        } else {
            "文字不同"
        });
    });
    ui.label(format!(
        "目前內容:「{}」,共 {} 個字",
        text.replace('\n', "(換行)"),
        text.chars().count()
    ));
    ui.add_space(8.0);
}

fn show_steps(ui: &mut Ui) {
    for (i, (todo, expect)) in STEPS.iter().enumerate() {
        ui.label(RichText::new(format!("{}. {todo}", i + 1)).strong());
        ui.label(format!("應該看到:{expect}"));
        ui.add_space(6.0);
    }
}

impl eframe::App for ImeCheck {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.show(ui);
    }
}

fn main() -> ExitCode {
    match ui::open("注音測試", SIZE, ImeCheck::default()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("無法開啟視窗:{message}");
            ExitCode::FAILURE
        }
    }
}
