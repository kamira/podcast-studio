//! L1:模型目錄決定順序、載入前檢查的四種錯誤與 SHA-256 核對(CHG-20261202-01 T2;三平台執行)。
//!
//! 一律在測試自己排他建立的系統暫存目錄放假模型檔,結束即刪除(Global Constraints);大小與雜湊刻意不符的案例以
//! 清單中的真實條目(大小約 5 GB)對小檔觸發,雜湊相符 / 不符的案例以測試自建的小型條目觸發。
//! 錯誤訊息逐字比對 CHG「### 錯誤訊息清單」。符號連結案例只在 Unix 執行(Windows 建立符號連結需要權限)。

use std::collections::BTreeMap;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use llm::catalog::{self, ChatTemplate, ModelEntry};
use llm::error::Error;
use llm::models_dir::{self, ModelsDir, READ_CHUNK};

/// 測試排他建立的暫存目錄;`Drop` 時刪除。
struct TempDir(PathBuf);

impl TempDir {
    fn new(tag: &str) -> Self {
        static SEQ: AtomicU32 = AtomicU32::new(0);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let base = std::env::temp_dir();
        for _ in 0..100 {
            let n = SEQ.fetch_add(1, Ordering::Relaxed);
            let p = base.join(format!("llm-t2-{tag}-{}-{nanos}-{n}", std::process::id()));
            // create_dir 在已存在時失敗:確保是自己排他建立的目錄
            if std::fs::create_dir(&p).is_ok() {
                return Self(p);
            }
        }
        panic!("無法建立暫存目錄");
    }

    fn path(&self) -> &Path {
        &self.0
    }

    /// 目錄內(不遞迴進連結)的名稱 → (型別, 長度) 快照,用來確認檢查前後沒有建立或改動任何檔案。
    fn snapshot(&self) -> BTreeMap<String, (String, u64)> {
        let mut out = BTreeMap::new();
        let mut stack = vec![self.0.clone()];
        while let Some(dir) = stack.pop() {
            for ent in std::fs::read_dir(&dir).expect("讀取暫存目錄失敗") {
                let ent = ent.expect("讀取目錄項目失敗");
                let meta = std::fs::symlink_metadata(ent.path()).expect("讀取中繼資料失敗");
                let kind = if meta.is_dir() {
                    stack.push(ent.path());
                    "dir"
                } else if meta.is_file() {
                    "file"
                } else {
                    "other"
                };
                let rel = ent
                    .path()
                    .strip_prefix(&self.0)
                    .unwrap()
                    .display()
                    .to_string();
                out.insert(rel, (kind.to_string(), meta.len()));
            }
        }
        out
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn write(path: &Path, data: &[u8]) {
    std::fs::write(path, data).expect("寫入假模型檔失敗");
}

/// 測試自建的小型清單條目(大小與雜湊對應 `b"abc"`)。
const ABC: ModelEntry = ModelEntry {
    role: "reason",
    display_name: "寫稿",
    ollama_name: "test",
    file_name: "abc.gguf",
    size: 3,
    sha256: "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
    source_repo: "test/test",
    revision: None,
    license: "apache-2.0",
    template: ChatTemplate::Qwen35,
};

#[test]
fn 命令列指定的目錄優先() {
    let exe = Path::new("install").join("app.exe");
    let cli = Path::new("elsewhere").join("models");
    assert_eq!(models_dir::resolve(Some(&cli), &exe), cli);
}

#[test]
fn 未指定時取執行檔所在目錄下的models() {
    let exe = Path::new("install").join("bin").join("app.exe");
    assert_eq!(
        models_dir::resolve(None, &exe),
        Path::new("install").join("bin").join("models")
    );
}

#[test]
fn 預設目錄以目前執行檔位置推得() {
    let exe = std::env::current_exe().expect("取不到目前執行檔");
    assert_eq!(
        models_dir::default_dir().expect("取不到預設模型目錄"),
        exe.parent().unwrap().join("models")
    );
}

#[test]
fn 模型目錄不存在() {
    let tmp = TempDir::new("nodir");
    let dir = tmp.path().join("models");
    let err = ModelsDir::open(&dir).unwrap_err();
    assert!(matches!(err, Error::ModelsDirMissing { .. }), "{err:?}");
    assert_eq!(
        err.to_string(),
        format!(
            "找不到模型目錄:{}。請把模型檔放在程式所在位置的 models 資料夾,或以 --models-dir 指定。",
            dir.display()
        )
    );
    assert!(!dir.exists(), "不得建立模型目錄");
}

#[test]
fn 模型目錄是一般檔而不是目錄() {
    let tmp = TempDir::new("dirisfile");
    let dir = tmp.path().join("models");
    write(&dir, b"x");
    let err = ModelsDir::open(&dir).unwrap_err();
    assert_eq!(
        err.to_string(),
        format!(
            "找不到模型目錄:{}。請把模型檔放在程式所在位置的 models 資料夾,或以 --models-dir 指定。",
            dir.display()
        )
    );
}

#[test]
fn 找不到潤飾的模型檔時指出檔名與目錄且不建立任何檔案() {
    let tmp = TempDir::new("missing");
    let before = tmp.snapshot();
    let dir = ModelsDir::open(tmp.path()).expect("開啟模型目錄失敗");
    let e = catalog::entry("taiwan").unwrap();
    let err = dir.check(e).unwrap_err();
    assert!(matches!(err, Error::ModelMissing { .. }), "{err:?}");
    assert_eq!(
        err.to_string(),
        format!(
            "找不到「潤飾」的模型檔 Llama-Breeze2-8B-Instruct-text-only.Q4_K_M.gguf,應放在 {}。",
            tmp.path().display()
        )
    );
    assert_eq!(tmp.snapshot(), before, "檢查不得建立或改動任何檔案");
}

#[test]
fn 模型檔是目錄時拒絕載入() {
    let tmp = TempDir::new("isdir");
    let e = catalog::entry("reason").unwrap();
    std::fs::create_dir(tmp.path().join(e.file_name)).unwrap();
    let dir = ModelsDir::open(tmp.path()).unwrap();
    let err = dir.check(e).unwrap_err();
    assert!(matches!(err, Error::NotRegularFile { .. }), "{err:?}");
    assert_eq!(
        err.to_string(),
        "模型檔 Qwen3.5-9B-Uncensored-HauhauCS-Aggressive-Q4_K_M.gguf 不是一般檔案,已拒絕載入。"
    );
}

#[cfg(unix)]
#[test]
fn 模型檔是符號連結時拒絕載入() {
    let tmp = TempDir::new("symlink");
    let e = catalog::entry("reason").unwrap();
    let real = tmp.path().join("real.gguf");
    write(&real, b"x");
    std::os::unix::fs::symlink(&real, tmp.path().join(e.file_name)).unwrap();
    let dir = ModelsDir::open(tmp.path()).unwrap();
    let err = dir.check(e).unwrap_err();
    assert_eq!(
        err.to_string(),
        "模型檔 Qwen3.5-9B-Uncensored-HauhauCS-Aggressive-Q4_K_M.gguf 不是一般檔案,已拒絕載入。"
    );
}

#[test]
fn 寫稿的模型檔大小不符時指出預期與實際位元組數() {
    let tmp = TempDir::new("size");
    let e = catalog::entry("reason").unwrap();
    write(&tmp.path().join(e.file_name), b"0123456789");
    let dir = ModelsDir::open(tmp.path()).unwrap();
    let err = dir.check(e).unwrap_err();
    assert!(matches!(err, Error::SizeMismatch { .. }), "{err:?}");
    assert_eq!(
        err.to_string(),
        "模型檔 Qwen3.5-9B-Uncensored-HauhauCS-Aggressive-Q4_K_M.gguf 的大小不符(應為 5627044224 位元組,實際 10 位元組),檔案可能不完整。"
    );
}

#[test]
fn 大小相符時檢查通過並回傳檔案路徑() {
    let tmp = TempDir::new("sizeok");
    write(&tmp.path().join(ABC.file_name), b"abc");
    let dir = ModelsDir::open(tmp.path()).unwrap();
    assert_eq!(dir.check(&ABC).unwrap(), tmp.path().join("abc.gguf"));
    assert_eq!(dir.path(), tmp.path());
}

#[test]
fn verify雜湊相符() {
    let tmp = TempDir::new("hashok");
    write(&tmp.path().join(ABC.file_name), b"abc");
    let dir = ModelsDir::open(tmp.path()).unwrap();
    assert_eq!(dir.verify(&ABC).unwrap(), tmp.path().join("abc.gguf"));
}

#[test]
fn verify雜湊不符() {
    let tmp = TempDir::new("hashbad");
    write(&tmp.path().join(ABC.file_name), b"abd");
    let dir = ModelsDir::open(tmp.path()).unwrap();
    let err = dir.verify(&ABC).unwrap_err();
    assert!(matches!(err, Error::HashMismatch { .. }), "{err:?}");
    assert_eq!(
        err.to_string(),
        "模型檔 abc.gguf 的 SHA-256 不符,請重新下載。"
    );
}

#[test]
fn verify先檢查大小() {
    let tmp = TempDir::new("hashsize");
    write(&tmp.path().join(ABC.file_name), b"abcd");
    let dir = ModelsDir::open(tmp.path()).unwrap();
    let err = dir.verify(&ABC).unwrap_err();
    assert!(matches!(err, Error::SizeMismatch { .. }), "{err:?}");
}

/// 記錄每次 `read` 收到的緩衝區長度的讀取器。
struct Recording<R> {
    inner: R,
    lens: Vec<usize>,
}

impl<R: Read> Read for Recording<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        self.lens.push(buf.len());
        self.inner.read(buf)
    }
}

#[test]
fn sha256以固定大小的區塊串流讀取() {
    let data: Vec<u8> = (0..(READ_CHUNK * 2 + 123))
        .map(|i| (i % 251) as u8)
        .collect();
    let mut r = Recording {
        inner: io::Cursor::new(data.clone()),
        lens: Vec::new(),
    };
    let hex = models_dir::hash_reader(&mut r).unwrap();
    assert_eq!(hex, project::sha256::hex_digest(&data));
    assert!(r.lens.len() >= 3, "應分多次讀取:{:?}", r.lens);
    assert!(
        r.lens.iter().all(|&n| n == READ_CHUNK),
        "每次讀取的緩衝區都應是固定區塊大小:{:?}",
        r.lens
    );
    const { assert!(READ_CHUNK <= 8 << 20, "區塊不得過大") };
}

#[test]
fn sha256已知值() {
    let mut empty = io::Cursor::new(Vec::<u8>::new());
    assert_eq!(
        models_dir::hash_reader(&mut empty).unwrap(),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
}
