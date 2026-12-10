//! 專案清單與唯讀檢視的內容(CHG-20261207-04 T4)。與畫面框架無關,不引用 `egui`(代決 3)。
//!
//! 這是產品程式唯一讀專案的地方,只呼叫 [`project::read`] 的兩個唯讀函式:不建立、不修改、不上鎖,不讀音檔與圖片
//! (代決 8)。錯誤說明用 `crates/project` 的訊息,不含路徑。

use std::path::Path;

use project::{Project, read};

use crate::timefmt;
use crate::track::Tracks;

/// 專案清單的一筆。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub name: String,
    /// 已經排好格式的更新時間,例:`12/07 10:30`;時間超出能表示的範圍時沒有。
    pub updated: Option<String>,
}

/// 唯讀檢視的內容。
#[derive(Debug, Clone, PartialEq)]
pub struct ProjectView {
    pub name: String,
    pub script: String,
    pub tracks: Tracks,
}

impl ProjectView {
    pub fn new(project: Project) -> Self {
        Self {
            tracks: Tracks::from_project(&project),
            name: project.name,
            script: project.script,
        }
    }
}

/// `root` 的專案,最新的在前面;時間相同時依名稱排序。資料目錄或 `projects/` 不存在時是空的。
///
/// # Errors
/// 讀不到清單時回傳原因。
pub fn list(root: &Path) -> Result<Vec<Entry>, String> {
    let mut entries = read::list_projects(root).map_err(|e| e.to_string())?;
    entries.sort_by_key(|e| std::cmp::Reverse(e.updated)); // 原本依名稱排序,穩定排序會保留
    Ok(entries
        .into_iter()
        .map(|e| Entry {
            updated: timefmt::local(e.updated),
            name: e.name,
        })
        .collect())
}

/// 讀取並檢查一個專案。
///
/// # Errors
/// 專案不存在、讀不到或內容不合格式時回傳原因。
pub fn open(root: &Path, name: &str) -> Result<ProjectView, String> {
    let project = read::load(root, name).map_err(|e| e.to_string())?;
    Ok(ProjectView::new(project))
}
