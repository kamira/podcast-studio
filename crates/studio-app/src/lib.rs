//! 桌面視窗程式 `podcast-studio`(CHG-20261207-04,路線圖第 7 筆)。
//!
//! 目前只開一個空白視窗(T1);時間軸的座標計算([`track`])與繪製([`ui::timeline`])由 T2 完成,T4 接到專案畫面。
//!
//! 約束(代決 3、8、9):只有 [`ui`] 可以引用 `egui` / `eframe`;只讀專案、不寫檔;不開監聽埠、不建立連線、不開網址。
#![forbid(unsafe_code)]

pub mod track;
pub mod ui;
