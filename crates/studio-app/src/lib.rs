//! 桌面視窗程式 `podcast-studio`(CHG-20261207-04,路線圖第 7 筆)。
//!
//! 首頁、精靈與設定的佔位頁、免責說明與授權由 T3 完成;完整模式的專案清單與唯讀檢視由 T4 加入,
//! 屆時才用到時間軸的座標計算([`track`])與繪製([`ui::timeline`])。
//!
//! 約束(代決 3、8、9):只有 [`ui`] 可以引用 `egui` / `eframe`;只讀專案、不寫檔;不開監聽埠、不建立連線、不開網址。
//! 文字都在 [`text`],沿用的部分與網頁版 `static/` 逐字相同。
#![forbid(unsafe_code)]

pub mod state;
pub mod text;
pub mod track;
pub mod ui;
