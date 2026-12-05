//! 錯誤型別與繁體中文訊息(CHG-20261202-01 代決 7、「### 錯誤訊息清單」)。
//!
//! `Display` 逐字對應 CHG「### 錯誤訊息清單」;`{目錄}` 以 [`std::path::Path::display`] 代入。訊息只含檔名、
//! 目錄、位元組數與原因,不含模型內容。T2 補記的兩則(讀取失敗、推理引擎初始化失敗)與 T3 補記的兩則(取消、產生失敗)同步回寫於該表。

use std::fmt;
use std::path::{Path, PathBuf};

/// `llm` 的錯誤。
#[derive(Debug)]
pub enum Error {
    /// 模型目錄不存在或不是目錄。
    ModelsDirMissing {
        /// 模型目錄。
        dir: PathBuf,
    },
    /// 清單中的檔案不存在。
    ModelMissing {
        /// 角色顯示名(「寫稿」/「潤飾」)。
        display_name: &'static str,
        /// 檔名。
        file_name: &'static str,
        /// 模型目錄。
        dir: PathBuf,
    },
    /// 模型檔不是一般檔(目錄、連結等)。
    NotRegularFile {
        /// 檔名。
        file_name: &'static str,
    },
    /// 位元組數與清單不符。
    SizeMismatch {
        /// 檔名。
        file_name: &'static str,
        /// 清單的位元組數。
        expected: u64,
        /// 實際位元組數。
        actual: u64,
    },
    /// SHA-256 與清單不符(只在完整核對時檢查,代決 8)。
    HashMismatch {
        /// 檔名。
        file_name: &'static str,
    },
    /// 未知的模型角色(與 Python `_role()` 的 `KeyError` 訊息相同)。
    UnknownRole {
        /// 角色鍵。
        role: String,
    },
    /// 讀取模型檔或其中繼資料失敗(T2 補記)。
    Io {
        /// 檔名。
        file_name: &'static str,
        /// 原錯誤。
        source: std::io::Error,
    },
    /// 推理引擎(llama.cpp 後端)初始化失敗(T2 補記)。
    BackendInit {
        /// 原因。
        reason: String,
    },
    /// llama.cpp 載入模型失敗。
    Load {
        /// 檔名。
        file_name: &'static str,
        /// 原因。
        reason: String,
    },
    /// 產生文字超過時限(預設 1800 秒,對應 Python `chat()` 的逾時)。
    Timeout {
        /// 時限秒數。
        secs: u64,
    },
    /// 呼叫端設定了取消旗標(T3 補記)。
    Cancelled,
    /// 產生文字過程中 llama.cpp 回報錯誤(分詞、解碼、context 建立等;T3 補記)。
    Generate {
        /// 原因。
        reason: String,
    },
}

/// `llm` 的結果型別。
pub type Result<T> = std::result::Result<T, Error>;

impl Error {
    pub(crate) fn models_dir_missing(dir: &Path) -> Self {
        Self::ModelsDirMissing {
            dir: dir.to_path_buf(),
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ModelsDirMissing { dir } => write!(
                f,
                "找不到模型目錄:{}。請把模型檔放在程式所在位置的 models 資料夾,或以 --models-dir 指定。",
                dir.display()
            ),
            Self::ModelMissing {
                display_name,
                file_name,
                dir,
            } => write!(
                f,
                "找不到「{display_name}」的模型檔 {file_name},應放在 {}。",
                dir.display()
            ),
            Self::NotRegularFile { file_name } => {
                write!(f, "模型檔 {file_name} 不是一般檔案,已拒絕載入。")
            }
            Self::SizeMismatch {
                file_name,
                expected,
                actual,
            } => write!(
                f,
                "模型檔 {file_name} 的大小不符(應為 {expected} 位元組,實際 {actual} 位元組),檔案可能不完整。"
            ),
            Self::HashMismatch { file_name } => {
                write!(f, "模型檔 {file_name} 的 SHA-256 不符,請重新下載。")
            }
            Self::UnknownRole { role } => write!(f, "未知的模型角色:{role}"),
            Self::Io { file_name, source } => {
                write!(f, "無法讀取模型檔 {file_name}:{source}")
            }
            Self::BackendInit { reason } => write!(f, "無法初始化推理引擎:{reason}"),
            Self::Load { file_name, reason } => write!(f, "無法載入模型 {file_name}:{reason}"),
            Self::Timeout { secs } => write!(f, "模型產生文字逾時({secs} 秒),已中止。"),
            Self::Cancelled => write!(f, "已取消模型產生文字。"),
            Self::Generate { reason } => write!(f, "模型產生文字失敗:{reason}"),
        }
    }
}

impl std::error::Error for Error {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            _ => None,
        }
    }
}
