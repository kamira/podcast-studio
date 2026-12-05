//! L1 / L3:命令列驗收工具 `llm-check` 的端到端測試(CHG-20261202-01 T4 代決 11;三平台執行)。
//!
//! 兩種層次:
//! - 以建置出的 `llm-check` 執行檔實際執行(`CARGO_BIN_EXE_llm-check`):參數錯誤的繁體中文訊息與 exit code、
//!   `list` / `verify` / `generate` 在假模型目錄(真實清單,檔案缺少或大小不符)的輸出。這些路徑都在初始化推理
//!   後端之前結束,不載入任何模型。
//! - 以 [`llm::cli::run`] 注入測試清單與替身推理(真實清單的檔案約 5 GB):`list` 全部相符的輸出格式、`verify`
//!   對假檔印「相符 / 不符」、`generate` 的 stdout(去除思考段)與 stderr(後端與量測)。
//!
//! 假模型檔只在測試自己排他建立的暫存目錄內建立(數位元組),結束即刪除;不連網。

use std::cell::RefCell;
use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::rc::Rc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use llm::catalog::{CATALOG, ChatTemplate, ModelEntry};
use llm::cli::{self, Diagnostics, EXIT_FAILURE, EXIT_OK, EXIT_USAGE};
use llm::engine::{BackendInfo, GenerateOptions, Stats, TextGenerator};
use llm::error::{Error, Result};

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
            let p = base.join(format!("llm-t4-{tag}-{}-{nanos}-{n}", std::process::id()));
            if std::fs::create_dir(&p).is_ok() {
                return Self(p);
            }
        }
        panic!("無法建立暫存目錄");
    }

    fn path(&self) -> &Path {
        &self.0
    }

    fn file(&self, name: &str, body: &[u8]) -> PathBuf {
        let p = self.0.join(name);
        std::fs::write(&p, body).expect("寫入暫存檔失敗");
        p
    }

    /// 目錄內的檔名(排序),用來確認程式沒有建立任何檔案。
    fn names(&self) -> Vec<String> {
        let mut v: Vec<String> = std::fs::read_dir(&self.0)
            .expect("讀取暫存目錄失敗")
            .map(|e| {
                e.expect("目錄項目")
                    .file_name()
                    .to_string_lossy()
                    .into_owned()
            })
            .collect();
        v.sort();
        v
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

// ---------------------------------------------------------------- 執行檔端到端

fn exe(args: &[&std::ffi::OsStr]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_llm-check"))
        .args(args)
        .output()
        .expect("無法執行 llm-check")
}

fn s(args: &[&str]) -> Vec<OsString> {
    args.iter().map(OsString::from).collect()
}

fn run_exe(args: &[OsString]) -> (i32, String, String) {
    let refs: Vec<&std::ffi::OsStr> = args.iter().map(|a| a.as_os_str()).collect();
    let out = exe(&refs);
    (
        out.status
            .code()
            .expect("llm-check 應正常結束(不是被訊號中止)"),
        String::from_utf8(out.stdout).expect("stdout 應為 UTF-8"),
        String::from_utf8(out.stderr).expect("stderr 應為 UTF-8"),
    )
}

fn with_dir(mut args: Vec<OsString>, dir: &Path) -> Vec<OsString> {
    args.push("--models-dir".into());
    args.push(dir.as_os_str().to_owned());
    args
}

#[test]
fn 沒有參數時印用法並以參數錯誤結束() {
    let (code, out, err) = run_exe(&[]);
    assert_eq!(code, EXIT_USAGE);
    assert!(out.is_empty(), "{out}");
    assert!(err.contains("用法:"), "{err}");
    assert!(
        err.contains("llm-check generate --role <reason|taiwan>"),
        "{err}"
    );
}

#[test]
fn help印用法到stdout() {
    for h in ["help", "--help", "-h"] {
        let (code, out, err) = run_exe(&s(&[h]));
        assert_eq!(code, EXIT_OK, "{h}");
        assert!(out.starts_with("用法:"), "{h}:{out}");
        assert!(err.is_empty(), "{h}:{err}");
    }
}

#[test]
fn 未知子命令() {
    let (code, out, err) = run_exe(&s(&["foo"]));
    assert_eq!(code, EXIT_USAGE);
    assert!(out.is_empty());
    assert!(
        err.starts_with("未知的子命令:foo\n"),
        "訊息應以固定文字開頭:{err}"
    );
    assert!(err.contains("用法:"), "{err}");
}

#[test]
fn generate缺role() {
    let tmp = TempDir::new("norole");
    let prompt = tmp.file("p.txt", "提示".as_bytes());
    let mut args = s(&["generate", "--prompt-file"]);
    args.push(prompt.into_os_string());
    let (code, _, err) = run_exe(&args);
    assert_eq!(code, EXIT_USAGE);
    assert!(
        err.starts_with("generate 需要 --role <reason|taiwan>。\n"),
        "{err}"
    );
}

#[test]
fn generate缺prompt_file() {
    let (code, _, err) = run_exe(&s(&["generate", "--role", "taiwan"]));
    assert_eq!(code, EXIT_USAGE);
    assert!(
        err.starts_with("generate 需要 --prompt-file <檔案>。\n"),
        "{err}"
    );
}

#[test]
fn generate未知角色() {
    let tmp = TempDir::new("badrole");
    let prompt = tmp.file("p.txt", "提示".as_bytes());
    let mut args = s(&["generate", "--role", "reason_heavy", "--prompt-file"]);
    args.push(prompt.into_os_string());
    let (code, _, err) = run_exe(&args);
    assert_eq!(code, EXIT_USAGE);
    assert!(err.starts_with("未知的模型角色:reason_heavy\n"), "{err}");
}

#[test]
fn prompt_file不存在() {
    let tmp = TempDir::new("noprompt");
    let missing = tmp.path().join("沒有這個檔.txt");
    let mut args = s(&["generate", "--role", "taiwan", "--prompt-file"]);
    args.push(missing.clone().into_os_string());
    let (code, out, err) = run_exe(&args);
    assert_eq!(code, EXIT_USAGE);
    assert!(out.is_empty());
    let head = format!("無法讀取提示檔 {}:", missing.display());
    assert!(err.starts_with(&head), "應以「{head}」開頭:{err}");
}

#[test]
fn prompt_file不是utf8() {
    let tmp = TempDir::new("badutf8");
    let prompt = tmp.file("p.txt", &[0xff, 0xfe, 0x41]);
    let mut args = s(&["generate", "--role", "taiwan", "--prompt-file"]);
    args.push(prompt.clone().into_os_string());
    let (code, _, err) = run_exe(&args);
    assert_eq!(code, EXIT_USAGE);
    assert_eq!(
        err,
        format!("提示檔 {} 不是 UTF-8 文字。\n", prompt.display())
    );
}

#[test]
fn think值錯誤() {
    let tmp = TempDir::new("think");
    let prompt = tmp.file("p.txt", "提示".as_bytes());
    let mut args = s(&[
        "generate",
        "--role",
        "reason",
        "--think",
        "maybe",
        "--prompt-file",
    ]);
    args.push(prompt.into_os_string());
    let (code, _, err) = run_exe(&args);
    assert_eq!(code, EXIT_USAGE);
    assert!(
        err.starts_with("--think 只接受 on 或 off,收到:maybe\n"),
        "{err}"
    );
}

#[test]
fn seed值錯誤() {
    let (code, _, err) = run_exe(&s(&["generate", "--seed", "-1"]));
    assert_eq!(code, EXIT_USAGE);
    assert!(
        err.starts_with("--seed 必須是 0 到 4294967295 的整數,收到:-1\n"),
        "{err}"
    );
}

#[test]
fn 選項缺少值() {
    let (code, _, err) = run_exe(&s(&["list", "--models-dir"]));
    assert_eq!(code, EXIT_USAGE);
    assert!(err.starts_with("選項 --models-dir 缺少值。\n"), "{err}");
}

#[test]
fn 選項重複指定() {
    let (code, _, err) = run_exe(&s(&["generate", "--role", "reason", "--role", "taiwan"]));
    assert_eq!(code, EXIT_USAGE);
    assert!(err.starts_with("選項 --role 重複指定。\n"), "{err}");
}

#[test]
fn 子命令不接受的選項() {
    let (code, _, err) = run_exe(&s(&["list", "--role", "reason"]));
    assert_eq!(code, EXIT_USAGE);
    assert!(
        err.starts_with("子命令 list 不接受選項 --role。\n"),
        "{err}"
    );
    let (code, _, err) = run_exe(&s(&["verify", "--bogus"]));
    assert_eq!(code, EXIT_USAGE);
    assert!(
        err.starts_with("子命令 verify 不接受選項 --bogus。\n"),
        "{err}"
    );
}

#[test]
fn 模型目錄不存在() {
    let tmp = TempDir::new("nodir");
    let missing = tmp.path().join("models");
    for sub in ["list", "verify"] {
        let (code, out, err) = run_exe(&with_dir(s(&[sub]), &missing));
        assert_eq!(code, EXIT_FAILURE, "{sub}");
        assert!(out.is_empty(), "{sub}:{out}");
        assert_eq!(
            err,
            format!(
                "找不到模型目錄:{}。請把模型檔放在程式所在位置的 models 資料夾,或以 --models-dir 指定。\n",
                missing.display()
            ),
            "{sub}"
        );
    }
    assert!(!missing.exists(), "不得建立模型目錄");
}

/// 真實清單、假目錄:寫稿為 3 位元組(大小不符)、潤飾不存在。
fn fake_real_dir(tag: &str) -> TempDir {
    let tmp = TempDir::new(tag);
    tmp.file(CATALOG[0].file_name, b"abc");
    tmp
}

fn missing_taiwan_msg(dir: &Path) -> String {
    format!(
        "找不到「潤飾」的模型檔 {},應放在 {}。",
        CATALOG[1].file_name,
        dir.display()
    )
}

fn size_reason_msg() -> String {
    format!(
        "模型檔 {} 的大小不符(應為 5627044224 位元組,實際 3 位元組),檔案可能不完整。",
        CATALOG[0].file_name
    )
}

#[test]
fn list在假目錄的輸出格式() {
    let tmp = fake_real_dir("list");
    let (code, out, err) = run_exe(&with_dir(s(&["list"]), tmp.path()));
    assert_eq!(code, EXIT_FAILURE, "有模型不完整時 exit 1");
    assert!(err.is_empty(), "{err}");
    let expected = format!(
        "模型目錄:{dir}\n\
         reason(寫稿):{f0}\n\
         \x20 清單:5627044224 位元組;SHA-256 {h0};授權 apache-2.0;來源 HauhauCS/Qwen3.5-9B-Uncensored-HauhauCS-Aggressive@0a41c68809d375475f954be12ba7c40efa56c2a9;Ollama 名稱 hf.co/HauhauCS/Qwen3.5-9B-Uncensored-HauhauCS-Aggressive:Q4_K_M\n\
         \x20 狀態:{s0}\n\
         taiwan(潤飾):{f1}\n\
         \x20 清單:4920738272 位元組;SHA-256 {h1};授權 llama3.2;來源 mradermacher/Llama-Breeze2-8B-Instruct-text-only-GGUF@8938b48a0b7a442c4843275ccfc79212d20d0e79;Ollama 名稱 hf.co/mradermacher/Llama-Breeze2-8B-Instruct-text-only-GGUF:Q4_K_M\n\
         \x20 狀態:{s1}\n\
         結論:2 個模型中 0 個存在且大小相符。\n",
        dir = tmp.path().display(),
        f0 = CATALOG[0].file_name,
        h0 = CATALOG[0].sha256,
        s0 = size_reason_msg(),
        f1 = CATALOG[1].file_name,
        h1 = CATALOG[1].sha256,
        s1 = missing_taiwan_msg(tmp.path()),
    );
    assert_eq!(out, expected);
    assert_eq!(tmp.names(), vec![CATALOG[0].file_name.to_string()]);
}

#[test]
fn verify在假目錄印不符() {
    let tmp = fake_real_dir("verify");
    let (code, out, err) = run_exe(&with_dir(s(&["verify"]), tmp.path()));
    assert_eq!(code, EXIT_FAILURE);
    let expected = format!(
        "模型目錄:{dir}\n\
         不符:reason(寫稿){f0}——{s0}\n\
         不符:taiwan(潤飾){f1}——{s1}\n\
         結論:2 個模型中 0 個相符。\n",
        dir = tmp.path().display(),
        f0 = CATALOG[0].file_name,
        s0 = size_reason_msg(),
        f1 = CATALOG[1].file_name,
        s1 = missing_taiwan_msg(tmp.path()),
    );
    assert_eq!(out, expected);
    // 大小不符與不存在時不計算雜湊,stderr 沒有進度行
    assert!(err.is_empty(), "{err}");
}

#[test]
fn generate找不到模型時說明缺哪個檔且不建立檔案() {
    let tmp = fake_real_dir("genmissing");
    let prompt_dir = TempDir::new("genprompt");
    let prompt = prompt_dir.file("p.txt", "請寫一句話。".as_bytes());
    let mut args = with_dir(s(&["generate", "--role", "taiwan"]), tmp.path());
    args.push("--prompt-file".into());
    args.push(prompt.into_os_string());
    let before = tmp.names();
    let (code, out, err) = run_exe(&args);
    assert_eq!(code, EXIT_FAILURE);
    assert!(out.is_empty(), "{out}");
    assert_eq!(err, format!("{}\n", missing_taiwan_msg(tmp.path())));
    assert_eq!(tmp.names(), before, "不得建立任何檔案");
}

// ---------------------------------------------------------------- 注入清單與替身

/// `"abc"` 的 SHA-256。
const ABC_SHA256: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

static TEST_CATALOG: &[ModelEntry] = &[
    ModelEntry {
        role: "reason",
        display_name: "寫稿",
        ollama_name: "test-reason",
        file_name: "reason.gguf",
        size: 3,
        sha256: ABC_SHA256,
        source_repo: "test/reason",
        revision: Some("r1"),
        license: "apache-2.0",
        template: ChatTemplate::Qwen35,
    },
    ModelEntry {
        role: "taiwan",
        display_name: "潤飾",
        ollama_name: "test-taiwan",
        file_name: "taiwan.gguf",
        size: 3,
        sha256: ABC_SHA256,
        source_repo: "test/taiwan",
        revision: None,
        license: "llama3.2",
        template: ChatTemplate::Breeze2,
    },
];

#[derive(Default)]
struct Calls {
    made: Vec<bool>,
    loaded: Vec<&'static str>,
    prompts: Vec<String>,
    opts: Vec<(Option<u32>, bool)>,
}

/// 替身:固定回應 `reply`,記錄呼叫。
struct Fake {
    reply: String,
    calls: Rc<RefCell<Calls>>,
    fallback: Option<String>,
}

impl TextGenerator for Fake {
    fn load(&mut self, entry: &'static ModelEntry, _path: &Path) -> Result<()> {
        self.calls.borrow_mut().loaded.push(entry.role);
        Ok(())
    }

    fn unload(&mut self) {}

    fn generate(
        &mut self,
        prompt: &str,
        opts: &GenerateOptions,
        checkpoint: &mut dyn FnMut() -> Result<()>,
    ) -> Result<String> {
        checkpoint()?;
        let mut c = self.calls.borrow_mut();
        c.prompts.push(prompt.to_string());
        c.opts.push((opts.seed, opts.greedy));
        Ok(self.reply.clone())
    }
}

impl Diagnostics for Fake {
    fn info(&self) -> BackendInfo {
        BackendInfo {
            backend: "CPU".to_string(),
            gpu_layers: 0,
            fallback: self.fallback.clone(),
        }
    }

    fn stats(&self) -> Stats {
        Stats {
            load_secs: 1.5,
            prompt_tokens: 12,
            generated_tokens: 7,
            generate_secs: 0.25,
        }
    }
}

struct Ran {
    code: i32,
    out: String,
    err: String,
    calls: Rc<RefCell<Calls>>,
}

fn run_lib(args: &[OsString], reply: &str, fallback: Option<&str>) -> Ran {
    let calls = Rc::new(RefCell::new(Calls::default()));
    let mut out = Vec::new();
    let mut err = Vec::new();
    let c2 = Rc::clone(&calls);
    let reply = reply.to_string();
    let fallback = fallback.map(str::to_string);
    let code = cli::run(
        args,
        TEST_CATALOG,
        None,
        move |cpu| {
            c2.borrow_mut().made.push(cpu);
            Ok(Fake {
                reply,
                calls: c2,
                fallback,
            })
        },
        &mut out,
        &mut err,
    );
    Ran {
        code,
        out: String::from_utf8(out).expect("UTF-8"),
        err: String::from_utf8(err).expect("UTF-8"),
        calls,
    }
}

fn all_ok_dir(tag: &str) -> TempDir {
    let tmp = TempDir::new(tag);
    for e in TEST_CATALOG {
        tmp.file(e.file_name, b"abc");
    }
    tmp
}

#[test]
fn list全部相符時exit_0() {
    let tmp = all_ok_dir("listok");
    let r = run_lib(&with_dir(s(&["list"]), tmp.path()), "", None);
    assert_eq!(r.code, EXIT_OK);
    let expected = format!(
        "模型目錄:{dir}\n\
         reason(寫稿):reason.gguf\n\
         \x20 清單:3 位元組;SHA-256 {ABC_SHA256};授權 apache-2.0;來源 test/reason@r1;Ollama 名稱 test-reason\n\
         \x20 狀態:存在,大小相符(SHA-256 未檢查,核對請執行 verify)\n\
         taiwan(潤飾):taiwan.gguf\n\
         \x20 清單:3 位元組;SHA-256 {ABC_SHA256};授權 llama3.2;來源 test/taiwan@(未記錄修訂版號);Ollama 名稱 test-taiwan\n\
         \x20 狀態:存在,大小相符(SHA-256 未檢查,核對請執行 verify)\n\
         結論:2 個模型中 2 個存在且大小相符。\n",
        dir = tmp.path().display()
    );
    assert_eq!(r.out, expected);
    assert!(r.err.is_empty(), "{}", r.err);
    assert!(r.calls.borrow().made.is_empty(), "list 不初始化推理後端");
}

#[test]
fn verify對假檔印相符與不符() {
    let tmp = all_ok_dir("verifymix");
    // 潤飾改為同大小但內容不同
    tmp.file("taiwan.gguf", b"abd");
    let r = run_lib(&with_dir(s(&["verify"]), tmp.path()), "", None);
    assert_eq!(r.code, EXIT_FAILURE);
    let expected = format!(
        "模型目錄:{dir}\n\
         相符:reason(寫稿)reason.gguf\n\
         不符:taiwan(潤飾)taiwan.gguf——模型檔 taiwan.gguf 的 SHA-256 不符,請重新下載。\n\
         結論:2 個模型中 1 個相符。\n",
        dir = tmp.path().display()
    );
    assert_eq!(r.out, expected);
    assert_eq!(
        r.err,
        "核對中:reason.gguf(3 位元組)\n核對中:taiwan.gguf(3 位元組)\n"
    );
    assert!(r.calls.borrow().made.is_empty(), "verify 不初始化推理後端");
}

#[test]
fn verify全部相符時exit_0() {
    let tmp = all_ok_dir("verifyok");
    let r = run_lib(&with_dir(s(&["verify"]), tmp.path()), "", None);
    assert_eq!(r.code, EXIT_OK);
    assert!(r.out.ends_with("結論:2 個模型中 2 個相符。\n"), "{}", r.out);
}

#[test]
fn 未指定models_dir時用程式旁的models() {
    let tmp = all_ok_dir("default");
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = cli::run(
        &s(&["list"]),
        TEST_CATALOG,
        Some(tmp.path().to_path_buf()),
        |_| -> Result<Fake> { panic!("list 不初始化推理後端") },
        &mut out,
        &mut err,
    );
    assert_eq!(code, EXIT_OK);
    let out = String::from_utf8(out).unwrap();
    assert!(
        out.starts_with(&format!("模型目錄:{}\n", tmp.path().display())),
        "{out}"
    );
    // 取不到程式位置且未指定時:固定訊息
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = cli::run(
        &s(&["list"]),
        TEST_CATALOG,
        None,
        |_| -> Result<Fake> { panic!("不應初始化") },
        &mut out,
        &mut err,
    );
    assert_eq!(code, EXIT_FAILURE);
    assert_eq!(
        String::from_utf8(err).unwrap(),
        "無法取得程式所在位置,請以 --models-dir 指定模型目錄。\n"
    );
}

fn gen_args(tmp: &TempDir, extra: &[&str]) -> Vec<OsString> {
    let prompt = tmp.file("prompt.txt", "\u{feff}請寫一句話。".as_bytes());
    let mut args = with_dir(s(&["generate"]), tmp.path());
    args.extend(s(extra));
    args.push("--prompt-file".into());
    args.push(prompt.into_os_string());
    args
}

#[test]
fn generate輸出去除思考段並印診斷() {
    let tmp = all_ok_dir("gen");
    let args = gen_args(&tmp, &["--role", "reason", "--think", "on", "--seed", "7"]);
    let r = run_lib(&args, "想一想</think>\n\n  夜市很熱鬧。 \n", None);
    assert_eq!(r.code, EXIT_OK, "{}", r.err);
    assert_eq!(r.out, "夜市很熱鬧。\n");
    assert_eq!(
        r.err,
        format!(
            "模型目錄:{}\n角色:reason(寫稿);模型 reason.gguf\n後端:CPU;GPU 卸載層數:0\n\
             載入 1.50 秒;提示 12 token;產生 7 token / 0.25 秒\n輸出 6 字\n",
            tmp.path().display()
        )
    );
    let calls = r.calls.borrow();
    assert_eq!(calls.made, vec![false]);
    assert_eq!(calls.loaded, vec!["reason"]);
    assert_eq!(calls.opts, vec![(Some(7), false)]);
    // 提示檔開頭的 UTF-8 BOM 去除;think on 時範本以 <think>\n 結尾
    let p = &calls.prompts[0];
    assert!(
        p.contains("<|im_start|>user\n請寫一句話。<|im_end|>\n"),
        "{p}"
    );
    assert!(p.ends_with("<|im_start|>assistant\n<think>\n"), "{p}");
    assert!(
        !p.contains("system"),
        "沒有 --system-file 時不送 system:{p}"
    );
}

#[test]
fn generate的system_file_think_off_greedy與cpu() {
    let tmp = all_ok_dir("gensys");
    let system = tmp.file("system.txt", "你是助理。".as_bytes());
    let mut args = gen_args(
        &tmp,
        &["--role", "reason", "--think", "off", "--greedy", "--cpu"],
    );
    args.push("--system-file".into());
    args.push(system.into_os_string());
    let r = run_lib(
        &args,
        "答案",
        Some("無法使用顯示卡加速(找不到可用的顯示卡),改用 CPU 執行,速度會比較慢。"),
    );
    assert_eq!(r.code, EXIT_OK, "{}", r.err);
    assert_eq!(r.out, "答案\n");
    assert!(
        r.err
            .contains("無法使用顯示卡加速(找不到可用的顯示卡),改用 CPU 執行,速度會比較慢。\n"),
        "{}",
        r.err
    );
    let calls = r.calls.borrow();
    assert_eq!(calls.made, vec![true], "--cpu 傳給推理後端");
    assert_eq!(calls.opts, vec![(None, true)]);
    let p = &calls.prompts[0];
    assert!(
        p.starts_with("<|im_start|>system\n你是助理。<|im_end|>\n"),
        "{p}"
    );
    assert!(
        p.ends_with("<|im_start|>assistant\n<think>\n\n</think>\n\n"),
        "{p}"
    );
}

#[test]
fn generate潤飾角色() {
    let tmp = all_ok_dir("gentw");
    let args = gen_args(&tmp, &["--role", "taiwan"]);
    let r = run_lib(&args, "潤飾後的句子。", None);
    assert_eq!(r.code, EXIT_OK, "{}", r.err);
    assert_eq!(r.out, "潤飾後的句子。\n");
    let calls = r.calls.borrow();
    assert_eq!(calls.loaded, vec!["taiwan"]);
    assert!(calls.prompts[0].contains("Cutting Knowledge Date: December 2023"));
}

#[test]
fn generate模型不存在時不初始化推理後端() {
    let tmp = TempDir::new("gennone");
    let args = gen_args(&tmp, &["--role", "taiwan"]);
    let r = run_lib(&args, "", None);
    assert_eq!(r.code, EXIT_FAILURE);
    assert_eq!(
        r.err,
        format!(
            "找不到「潤飾」的模型檔 taiwan.gguf,應放在 {}。\n",
            tmp.path().display()
        )
    );
    assert!(r.calls.borrow().made.is_empty());
}

#[test]
fn generate推理錯誤以exit_1結束() {
    let tmp = all_ok_dir("generr");
    let args = gen_args(&tmp, &["--role", "taiwan"]);
    let calls = Rc::new(RefCell::new(Calls::default()));
    let mut out = Vec::new();
    let mut err = Vec::new();
    let code = cli::run(
        &args,
        TEST_CATALOG,
        None,
        |_| -> Result<Fake> {
            Err(Error::BackendInit {
                reason: "測試".to_string(),
            })
        },
        &mut out,
        &mut err,
    );
    drop(calls);
    assert_eq!(code, EXIT_FAILURE);
    assert!(out.is_empty());
    assert!(
        String::from_utf8(err)
            .unwrap()
            .ends_with("無法初始化推理引擎:測試\n")
    );
}
