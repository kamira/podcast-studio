//! L1 / L3:以替身 `TextGenerator` 驗證推理引擎的流程(CHG-20261202-01 T3 代決 9、10、14 (a);三平台執行)。
//!
//! 不載入真實模型:替身依序吐出固定的 token,每吐一個呼叫引擎給的檢查點;時鐘由測試注入,替身每吐一個 token
//! 讓時鐘前進 1 秒,逾時以「發生在第 n 個 token 之後」的因果斷言判斷,不以牆鐘門檻判斷(Global Constraints)。
//! 假模型檔只在測試自己排他建立的暫存目錄內建立(數位元組),清單由測試注入(真實清單的大小約 5 GB)。

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use llm::catalog::{ChatTemplate, ModelEntry};
use llm::chat::Think;
use llm::engine::{Clock, Engine, GenerateOptions, TextGenerator};
use llm::error::Error;
use llm::models_dir::ModelsDir;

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
            let p = base.join(format!("llm-t3-{tag}-{}-{nanos}-{n}", std::process::id()));
            if std::fs::create_dir(&p).is_ok() {
                return Self(p);
            }
        }
        panic!("無法建立暫存目錄");
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// 測試用清單:兩個角色各一個 3 位元組的假模型檔。
static CATALOG: &[ModelEntry] = &[
    ModelEntry {
        role: "reason",
        display_name: "寫稿",
        ollama_name: "test-reason",
        file_name: "reason.gguf",
        size: 3,
        sha256: "-",
        source_repo: "test/test",
        revision: None,
        license: "apache-2.0",
        template: ChatTemplate::Qwen35,
    },
    ModelEntry {
        role: "taiwan",
        display_name: "潤飾",
        ollama_name: "test-taiwan",
        file_name: "taiwan.gguf",
        size: 3,
        sha256: "-",
        source_repo: "test/test",
        revision: None,
        license: "llama3.2",
        template: ChatTemplate::Breeze2,
    },
];

fn models_dir(tmp: &TempDir) -> ModelsDir {
    for e in CATALOG {
        std::fs::write(tmp.path().join(e.file_name), b"abc").expect("寫入假模型檔失敗");
    }
    ModelsDir::open(tmp.path()).expect("開啟模型目錄失敗")
}

/// 測試注入的時鐘:只在替身吐 token 時前進。
#[derive(Clone)]
struct FakeClock(Arc<Mutex<Instant>>);

impl FakeClock {
    fn new() -> Self {
        Self(Arc::new(Mutex::new(Instant::now())))
    }
    fn advance(&self, d: Duration) {
        *self.0.lock().unwrap() += d;
    }
}

impl Clock for FakeClock {
    fn now(&self) -> Instant {
        *self.0.lock().unwrap()
    }
}

/// 替身的共用紀錄。
#[derive(Default)]
struct Log {
    events: Vec<String>,
    /// 同時已載入的模型數的最大值。
    max_loaded: usize,
    loaded: usize,
    /// 最後一次 generate 收到的提示字串。
    last_prompt: String,
    /// 最後一次 generate 實際吐出的 token 數。
    emitted: usize,
}

struct FakeGenerator {
    log: Arc<Mutex<Log>>,
    clock: FakeClock,
    loaded: Option<String>,
    tokens: Vec<&'static str>,
    /// 吐出第 n 個 token 後把這個旗標設為 true(模擬使用者按下取消)。
    cancel_after: Option<(usize, Arc<AtomicBool>)>,
    fail_load: bool,
}

impl FakeGenerator {
    fn new(log: Arc<Mutex<Log>>, clock: FakeClock, tokens: Vec<&'static str>) -> Self {
        Self {
            log,
            clock,
            loaded: None,
            tokens,
            cancel_after: None,
            fail_load: false,
        }
    }
}

impl TextGenerator for FakeGenerator {
    fn load(&mut self, entry: &'static ModelEntry, path: &Path) -> llm::Result<()> {
        assert!(
            path.ends_with(entry.file_name),
            "載入路徑應為模型目錄內的清單檔名"
        );
        if self.fail_load {
            return Err(Error::Load {
                file_name: entry.file_name,
                reason: "替身載入失敗".to_string(),
            });
        }
        let mut log = self.log.lock().unwrap();
        log.events.push(format!("load {}", entry.role));
        log.loaded += 1;
        log.max_loaded = log.max_loaded.max(log.loaded);
        self.loaded = Some(entry.role.to_string());
        Ok(())
    }

    fn unload(&mut self) {
        if self.loaded.take().is_some() {
            let mut log = self.log.lock().unwrap();
            log.events.push("unload".to_string());
            log.loaded -= 1;
        }
    }

    fn generate(
        &mut self,
        prompt: &str,
        _opts: &GenerateOptions,
        checkpoint: &mut dyn FnMut() -> llm::Result<()>,
    ) -> llm::Result<String> {
        assert!(self.loaded.is_some(), "generate 前應已載入模型");
        {
            let mut log = self.log.lock().unwrap();
            log.events.push("generate".to_string());
            log.last_prompt = prompt.to_string();
            log.emitted = 0;
        }
        let mut out = String::new();
        for (i, t) in self.tokens.iter().enumerate() {
            out.push_str(t);
            self.clock.advance(Duration::from_secs(1));
            self.log.lock().unwrap().emitted = i + 1;
            if let Some((n, flag)) = &self.cancel_after
                && i + 1 == *n
            {
                flag.store(true, Ordering::SeqCst);
            }
            checkpoint()?;
        }
        Ok(out)
    }
}

fn engine(
    tmp: &TempDir,
    tokens: Vec<&'static str>,
) -> (Engine<FakeGenerator>, Arc<Mutex<Log>>, FakeClock) {
    let log = Arc::new(Mutex::new(Log::default()));
    let clock = FakeClock::new();
    let fake = FakeGenerator::new(log.clone(), clock.clone(), tokens);
    let engine = Engine::with_catalog(fake, models_dir(tmp), CATALOG).with_clock(clock.clone());
    (engine, log, clock)
}

fn opts() -> GenerateOptions {
    GenerateOptions::default()
}

#[test]
fn 預設選項對應_python_chat() {
    let o = GenerateOptions::default();
    assert_eq!(o.n_ctx, 16384);
    assert_eq!(o.timeout, Duration::from_secs(1800));
    assert!(o.cancel.is_none());
}

#[test]
fn 產生文字並去除思考段() {
    let tmp = TempDir::new("gen");
    let (mut eng, log, _) = engine(
        &tmp,
        vec!["\n<think>\n想", "一想</think>\n\n", "答案", "\n"],
    );
    let out = eng
        .generate("reason", "題目", "", Think::Unset, &opts())
        .expect("產生文字失敗");
    assert_eq!(out, "答案");
    assert_eq!(log.lock().unwrap().events, ["load reason", "generate"]);
}

#[test]
fn 範本開啟的思考段由引擎補回開始標記後去除() {
    // Qwen3.5 範本在 think 未指定或開啟時以 `<think>\n` 結尾,模型輸出只有結束標記
    let tmp = TempDir::new("prefix");
    let (mut eng, log, _) = engine(&tmp, vec!["推理過程\n</think>\n\n", "正式回答"]);
    let out = eng
        .generate("reason", "題目", "", Think::On, &opts())
        .expect("產生文字失敗");
    assert_eq!(out, "正式回答");
    assert!(log.lock().unwrap().last_prompt.ends_with("<think>\n"));
}

#[test]
fn 同一角色連續產生不重新載入() {
    let tmp = TempDir::new("same");
    let (mut eng, log, _) = engine(&tmp, vec!["好"]);
    eng.generate("taiwan", "a", "", Think::Unset, &opts())
        .unwrap();
    eng.generate("taiwan", "b", "", Think::Unset, &opts())
        .unwrap();
    assert_eq!(
        log.lock().unwrap().events,
        ["load taiwan", "generate", "generate"]
    );
    assert_eq!(eng.loaded_role(), Some("taiwan"));
}

#[test]
fn 切換角色時先釋放前一個模型() {
    let tmp = TempDir::new("switch");
    let (mut eng, log, _) = engine(&tmp, vec!["好"]);
    eng.generate("reason", "a", "", Think::Off, &opts())
        .unwrap();
    eng.generate("taiwan", "b", "", Think::Unset, &opts())
        .unwrap();
    let log = log.lock().unwrap();
    assert_eq!(
        log.events,
        [
            "load reason",
            "generate",
            "unload",
            "load taiwan",
            "generate"
        ]
    );
    assert_eq!(log.max_loaded, 1, "同時最多只有一個已載入模型");
    assert_eq!(eng.loaded_role(), Some("taiwan"));
}

#[test]
fn unload_冪等且不丟錯() {
    let tmp = TempDir::new("unload");
    let (mut eng, log, _) = engine(&tmp, vec!["好"]);
    eng.unload();
    eng.generate("reason", "a", "", Think::Unset, &opts())
        .unwrap();
    eng.unload();
    eng.unload();
    assert_eq!(eng.loaded_role(), None);
    assert_eq!(
        log.lock().unwrap().events,
        ["load reason", "generate", "unload"]
    );
}

#[test]
fn drop_時釋放已載入模型() {
    let tmp = TempDir::new("drop");
    let (mut eng, log, _) = engine(&tmp, vec!["好"]);
    eng.generate("reason", "a", "", Think::Unset, &opts())
        .unwrap();
    drop(eng);
    let log = log.lock().unwrap();
    assert_eq!(log.events.last().map(String::as_str), Some("unload"));
    assert_eq!(log.loaded, 0);
}

#[test]
fn 逾時發生在截止時間所在的_token_之後() {
    let tmp = TempDir::new("timeout");
    let (mut eng, log, _) = engine(&tmp, vec!["一", "二", "三", "四", "五", "六", "七"]);
    let o = GenerateOptions {
        timeout: Duration::from_secs(5),
        ..GenerateOptions::default()
    };
    let err = eng
        .generate("reason", "a", "", Think::Unset, &o)
        .expect_err("應逾時");
    assert!(matches!(err, Error::Timeout { secs: 5 }), "{err:?}");
    assert_eq!(err.to_string(), "模型產生文字逾時(5 秒),已中止。");
    // 每個 token 前進 1 秒:第 5 個 token 之後到達截止時間,不再產生第 6 個
    assert_eq!(log.lock().unwrap().emitted, 5);
    // 逾時後模型仍保留,下一次呼叫可以照常產生
    assert_eq!(eng.loaded_role(), Some("reason"));
}

#[test]
fn 取消旗標在下一個檢查點中止() {
    let tmp = TempDir::new("cancel");
    let log = Arc::new(Mutex::new(Log::default()));
    let clock = FakeClock::new();
    let flag = Arc::new(AtomicBool::new(false));
    let mut fake = FakeGenerator::new(log.clone(), clock.clone(), vec!["一", "二", "三", "四"]);
    fake.cancel_after = Some((2, flag.clone()));
    let mut eng = Engine::with_catalog(fake, models_dir(&tmp), CATALOG).with_clock(clock);
    let o = GenerateOptions {
        cancel: Some(flag),
        ..GenerateOptions::default()
    };
    let err = eng
        .generate("reason", "a", "", Think::Unset, &o)
        .expect_err("應取消");
    assert!(matches!(err, Error::Cancelled), "{err:?}");
    assert_eq!(err.to_string(), "已取消模型產生文字。");
    assert_eq!(log.lock().unwrap().emitted, 2);
}

#[test]
fn 呼叫前已設定取消旗標時不載入模型() {
    let tmp = TempDir::new("precancel");
    let (mut eng, log, _) = engine(&tmp, vec!["一"]);
    let o = GenerateOptions {
        cancel: Some(Arc::new(AtomicBool::new(true))),
        ..GenerateOptions::default()
    };
    let err = eng
        .generate("reason", "a", "", Think::Unset, &o)
        .expect_err("應取消");
    assert!(matches!(err, Error::Cancelled), "{err:?}");
    assert!(log.lock().unwrap().events.is_empty());
}

#[test]
fn 未知角色不載入也不釋放() {
    let tmp = TempDir::new("unknown");
    let (mut eng, log, _) = engine(&tmp, vec!["好"]);
    eng.generate("reason", "a", "", Think::Unset, &opts())
        .unwrap();
    let err = eng
        .generate("reason_heavy", "a", "", Think::Unset, &opts())
        .expect_err("應為未知角色");
    assert_eq!(err.to_string(), "未知的模型角色:reason_heavy");
    assert_eq!(eng.loaded_role(), Some("reason"));
    assert_eq!(log.lock().unwrap().events, ["load reason", "generate"]);
}

#[test]
fn 缺檔時先釋放前一個模型再回錯誤() {
    let tmp = TempDir::new("missing");
    let (mut eng, log, _) = engine(&tmp, vec!["好"]);
    eng.generate("reason", "a", "", Think::Unset, &opts())
        .unwrap();
    std::fs::remove_file(tmp.path().join("taiwan.gguf")).unwrap();
    let err = eng
        .generate("taiwan", "a", "", Think::Unset, &opts())
        .expect_err("應缺檔");
    assert!(matches!(err, Error::ModelMissing { .. }), "{err:?}");
    assert_eq!(eng.loaded_role(), None);
    assert_eq!(
        log.lock().unwrap().events,
        ["load reason", "generate", "unload"]
    );
}

#[test]
fn 載入失敗的訊息含檔名與原因() {
    let tmp = TempDir::new("loadfail");
    let log = Arc::new(Mutex::new(Log::default()));
    let clock = FakeClock::new();
    let mut fake = FakeGenerator::new(log, clock.clone(), vec!["好"]);
    fake.fail_load = true;
    let mut eng = Engine::with_catalog(fake, models_dir(&tmp), CATALOG).with_clock(clock);
    let err = eng
        .generate("reason", "a", "", Think::Unset, &opts())
        .expect_err("應載入失敗");
    assert_eq!(err.to_string(), "無法載入模型 reason.gguf:替身載入失敗");
    assert_eq!(eng.loaded_role(), None);
}
