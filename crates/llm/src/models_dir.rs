//! 模型目錄與完整性檢查(CHG-20261202-01 代決 7、8)。
//!
//! - 目錄決定順序:命令列 `--models-dir <路徑>` → 執行檔所在目錄下的 `models/`。不讀環境變數、不搜尋家目錄或
//!   Ollama 快取。
//! - 每次載入前([`ModelsDir::check`]):檔案存在、是一般檔(不跟隨連結)、位元組數與清單相符。
//! - 完整 SHA-256([`ModelsDir::verify`]):只在驗收工具 `verify` 與使用者第一次放入模型後執行;以
//!   [`READ_CHUNK`] 大小的區塊串流讀取,交給 `project::sha256::Sha256`,不一次載入整檔。
//!
//! 本模組只讀,不建立、不改動任何檔案或目錄。

use std::fs::File;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

use project::sha256::Sha256;

use crate::catalog::ModelEntry;
use crate::error::{Error, Result};

/// SHA-256 串流讀取的區塊大小(1 MiB)。
pub const READ_CHUNK: usize = 1 << 20;

/// 決定模型目錄:有命令列指定時用它,否則為 `exe` 所在目錄下的 `models/`。
pub fn resolve(cli: Option<&Path>, exe: &Path) -> PathBuf {
    match cli {
        Some(dir) => dir.to_path_buf(),
        None => exe.parent().unwrap_or_else(|| Path::new("")).join("models"),
    }
}

/// 目前執行檔所在目錄下的 `models/`;取不到執行檔位置時回 `None`。
pub fn default_dir() -> Option<PathBuf> {
    std::env::current_exe().ok().map(|exe| resolve(None, &exe))
}

/// 已確認存在且是目錄的模型目錄。
#[derive(Debug, Clone)]
pub struct ModelsDir {
    dir: PathBuf,
}

impl ModelsDir {
    /// 開啟模型目錄;不存在或不是目錄時回 [`Error::ModelsDirMissing`]。不建立目錄。
    pub fn open(dir: &Path) -> Result<Self> {
        match std::fs::metadata(dir) {
            Ok(meta) if meta.is_dir() => Ok(Self {
                dir: dir.to_path_buf(),
            }),
            _ => Err(Error::models_dir_missing(dir)),
        }
    }

    /// 模型目錄路徑。
    pub fn path(&self) -> &Path {
        &self.dir
    }

    /// 載入前檢查:存在、是一般檔(不跟隨連結)、位元組數相符;通過時回模型檔路徑。
    pub fn check(&self, entry: &ModelEntry) -> Result<PathBuf> {
        let path = self.dir.join(entry.file_name);
        let meta = match std::fs::symlink_metadata(&path) {
            Ok(meta) => meta,
            Err(e) if e.kind() == io::ErrorKind::NotFound => {
                return Err(Error::ModelMissing {
                    display_name: entry.display_name,
                    file_name: entry.file_name,
                    dir: self.dir.clone(),
                });
            }
            Err(source) => {
                return Err(Error::Io {
                    file_name: entry.file_name,
                    source,
                });
            }
        };
        if !meta.file_type().is_file() {
            return Err(Error::NotRegularFile {
                file_name: entry.file_name,
            });
        }
        if meta.len() != entry.size {
            return Err(Error::SizeMismatch {
                file_name: entry.file_name,
                expected: entry.size,
                actual: meta.len(),
            });
        }
        Ok(path)
    }

    /// 完整核對:先 [`ModelsDir::check`],再串流計算 SHA-256 與清單比對;通過時回模型檔路徑。
    pub fn verify(&self, entry: &ModelEntry) -> Result<PathBuf> {
        let path = self.check(entry)?;
        let io_err = |source| Error::Io {
            file_name: entry.file_name,
            source,
        };
        let mut file = File::open(&path).map_err(io_err)?;
        let hex = hash_reader(&mut file).map_err(io_err)?;
        if hex != entry.sha256 {
            return Err(Error::HashMismatch {
                file_name: entry.file_name,
            });
        }
        Ok(path)
    }
}

/// 以 [`READ_CHUNK`] 大小的區塊串流讀完 `reader`,回 SHA-256 的小寫十六進位字串。
pub fn hash_reader<R: Read + ?Sized>(reader: &mut R) -> io::Result<String> {
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; READ_CHUNK];
    loop {
        let n = match reader.read(&mut buf) {
            Ok(0) => break,
            Ok(n) => n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        };
        hasher.update(&buf[..n]);
    }
    Ok(hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect())
}
