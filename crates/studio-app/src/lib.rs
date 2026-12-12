//! 桌面視窗程式 `podcast-studio`(CHG-20261207-04,路線圖第 7 筆)。
//!
//! 首頁、精靈與設定的佔位頁、免責說明與授權,以及完整模式的專案清單與唯讀檢視(文稿、三條軌的時間軸)。
//!
//! 約束(代決 3、8、9):只有 [`ui`] 可以引用 `egui` / `eframe`;只有 [`view`] 讀專案([`project::read`]),不寫檔;不開監聽埠、不建立連線、不開網址。
//! 文字都在 [`text`],沿用的部分與網頁版 `static/` 逐字相同。
#![forbid(unsafe_code)]

pub mod state;
pub mod text;
pub mod timefmt;
pub mod track;
pub mod ui;
pub mod view;
