//! 與畫面框架無關的狀態:目前在哪一頁、資料目錄、專案清單、開啟中的專案(CHG-20261207-04 T3、T4)。不引用 `egui`(代決 3)。

use std::ffi::OsString;
use std::path::PathBuf;

use crate::text;
use crate::view::{self, Entry, ProjectView};

/// 視窗裡的頁面。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Page {
    #[default]
    Home,
    /// 佔位頁;第 17 筆換成真的精靈。
    Wizard,
    /// 完整模式:沒有開啟專案時是專案清單,開啟後是唯讀檢視。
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

/// 使用者在畫面上的操作。
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Action {
    Go(Page),
    /// 以完整模式開啟這個名稱的專案。
    Open(String),
}

/// 視窗的狀態。
#[derive(Debug, Clone, PartialEq)]
pub struct State {
    /// 資料目錄,專案在它的 `projects/`。不存在也不建立(代決 7)。
    pub root: PathBuf,
    pub page: Page,
    /// 專案清單,最新的在前面;讀不到時是錯誤說明。
    pub projects: Result<Vec<Entry>, String>,
    /// 完整模式開啟中的專案。
    pub project: Option<ProjectView>,
    /// 上一次打不開專案的說明(整句),顯示在清單頁。
    pub open_error: Option<String>,
}

impl State {
    /// 首頁;讀一次專案清單。
    pub fn new(root: PathBuf) -> Self {
        Self {
            projects: view::list(&root),
            root,
            page: Page::default(),
            project: None,
            open_error: None,
        }
    }

    /// 首頁「最近的專案」。清單讀不到時也當作沒有,與網頁版相同。
    pub fn recent(&self) -> Option<&Entry> {
        self.projects.as_ref().ok()?.first()
    }

    /// 換頁。離開時關掉開啟中的專案;首頁與清單每次進入都重新讀取,網頁版剛改過的內容才看得到。
    pub fn go(&mut self, page: Page) {
        self.page = page;
        self.project = None;
        self.open_error = None;
        if matches!(page, Page::Home | Page::Full) {
            self.projects = view::list(&self.root);
        }
    }

    /// 以完整模式開啟專案;打不開時留在清單並記下原因。
    pub fn open(&mut self, name: &str) {
        self.go(Page::Full);
        match view::open(&self.root, name) {
            Ok(project) => self.project = Some(project),
            Err(error) => {
                let [before, after] = text::OPEN_FAILED;
                self.open_error = Some(format!("{before}{name}{after}{error}"));
            }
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
