//! 與畫面框架無關的狀態:目前在哪一頁、資料目錄、首頁的最近專案(CHG-20261207-04 T3)。不引用 `egui`(代決 3)。

use std::ffi::OsString;
use std::path::PathBuf;

use crate::text;

/// 視窗裡的頁面。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Page {
    #[default]
    Home,
    /// 佔位頁;第 17 筆換成真的精靈。
    Wizard,
    /// 完整模式;專案清單與唯讀檢視由 T4 放進來。
    Full,
    /// 佔位頁;第 12 筆換成真的設定。
    Settings,
    Disclaimer,
}

impl Page {
    pub const ALL: [Self; 5] = [
        Self::Home,
        Self::Wizard,
        Self::Full,
        Self::Settings,
        Self::Disclaimer,
    ];

    /// 頁首的標題。
    pub fn title(self) -> &'static str {
        match self {
            Self::Home => text::APP_TITLE,
            Self::Wizard => text::WIZARD,
            Self::Full => text::FULL,
            Self::Settings => text::SETTINGS,
            Self::Disclaimer => text::DISCLAIMER,
        }
    }
}

/// 首頁「最近的專案」那一列。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recent {
    pub name: String,
    /// 已經排好格式的更新時間,例:`12/07 10:30`。
    pub updated: String,
}

/// 視窗的狀態。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct State {
    /// 資料目錄,專案在它的 `projects/`。不存在也不建立(代決 7);T4 起讀取。
    pub root: PathBuf,
    pub page: Page,
    /// 沒有專案時是 `None`,首頁不顯示那一列;T4 起由專案清單填入。
    pub recent: Option<Recent>,
}

impl State {
    pub fn new(root: PathBuf) -> Self {
        Self {
            root,
            page: Page::default(),
            recent: None,
        }
    }
}

/// 從命令列參數(不含程式名稱)取得資料目錄:`--root <目錄>`,沒有寫就是目前的工作目錄(代決 7)。
/// 不檢查目錄是否存在。
///
/// # Errors
/// 有其他參數、`--root` 後面沒有目錄,或 `--root` 寫了兩次時,回傳錯誤說明。
pub fn root_from_args(args: impl IntoIterator<Item = OsString>) -> Result<PathBuf, String> {
    let mut args = args.into_iter();
    let mut root = None;
    while let Some(arg) = args.next() {
        if arg != "--root" {
            return Err(format!(
                "{}{}",
                text::UNKNOWN_ARGUMENT,
                arg.to_string_lossy()
            ));
        }
        if root.is_some() {
            return Err(text::ROOT_ONLY_ONCE.to_owned());
        }
        match args.next() {
            Some(value) if !value.is_empty() => root = Some(PathBuf::from(value)),
            _ => return Err(text::ROOT_NEEDS_VALUE.to_owned()),
        }
    }
    Ok(root.unwrap_or_else(|| PathBuf::from(".")))
}
