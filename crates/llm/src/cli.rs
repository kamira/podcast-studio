//! 命令列驗收工具 `llm-check` 的邏輯(CHG-20261202-01 代決 11,T4)。
//!
//! 執行檔 `src/bin/llm-check.rs` 只把行程參數、真實清單 [`crate::catalog::CATALOG`]、程式旁的 `models/` 與
//! [`LlamaGenerator`] 交給 [`run`];測試以 [`run`] 注入測試清單與替身推理(真實清單的檔案約 5 GB)。
//!
//! 子命令:
//! - `list`:列出清單與每個檔的狀態(存在、大小相符;不計算 SHA-256)。
//! - `verify`:逐檔串流計算 SHA-256,印「相符 / 不符」。
//! - `generate --role <reason|taiwan> --prompt-file <檔案> [--system-file <檔案>] [--think <on|off>]
//!   [--seed <整數>] [--greedy] [--cpu]`:輸出到 stdout(UTF-8),後端、GPU 卸載層數與量測到 stderr。
//!
//! 每個子命令都接受 `--models-dir <目錄>`;未指定時用程式所在位置的 `models/`(代決 7)。參數以標準函式庫手寫
//! 解析(不引入 `clap`)。只讀模型目錄、提示檔與 system 檔;不讀寫 `projects/`、`config/`、`outputs/`,不取重型
//! 工作鎖(代決 15),不建立任何網路連線。
//!
//! 退出碼:[`EXIT_OK`] 0 = 成功;[`EXIT_FAILURE`] 1 = 模型目錄或模型檔有問題、推理失敗;[`EXIT_USAGE`] 2 = 參數錯誤
//! (含提示檔讀不到)。

use std::ffi::{OsStr, OsString};
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::catalog::ModelEntry;
use crate::chat::Think;
use crate::engine::{BackendInfo, Engine, GenerateOptions, LlamaGenerator, Stats, TextGenerator};
use crate::error::{Error, Result};
use crate::models_dir::ModelsDir;

/// 成功。
pub const EXIT_OK: i32 = 0;
/// 模型目錄或模型檔有問題、推理失敗。
pub const EXIT_FAILURE: i32 = 1;
/// 參數錯誤(含提示檔讀不到)。
pub const EXIT_USAGE: i32 = 2;

/// 用法說明(`help` 印到 stdout;參數錯誤時接在錯誤訊息後印到 stderr)。
pub const USAGE: &str = "\
用法:
  llm-check list     [--models-dir <目錄>]
  llm-check verify   [--models-dir <目錄>]
  llm-check generate --role <reason|taiwan> --prompt-file <檔案> [--system-file <檔案>]
                     [--think <on|off>] [--seed <整數>] [--greedy] [--cpu] [--models-dir <目錄>]
  llm-check help
未指定 --models-dir 時使用程式所在位置的 models 資料夾。
list 檢查檔案存在與大小;verify 另核對 SHA-256;generate 的結果輸出到 stdout,診斷訊息輸出到 stderr。
";

/// `generate` 需要的後端診斷(後端名稱、卸載層數、退回提示與量測)。
pub trait Diagnostics {
    /// 後端狀態。
    fn info(&self) -> BackendInfo;
    /// 最近一次載入與產生的量測。
    fn stats(&self) -> Stats;
}

impl Diagnostics for LlamaGenerator {
    fn info(&self) -> BackendInfo {
        LlamaGenerator::info(self)
    }

    fn stats(&self) -> Stats {
        LlamaGenerator::stats(self)
    }
}

/// 執行 `llm-check`,回退出碼。
///
/// - `args`:不含程式名稱的參數。
/// - `catalog`:模型清單(執行檔傳 [`crate::catalog::CATALOG`])。
/// - `default_dir`:未指定 `--models-dir` 時的模型目錄(執行檔傳 [`crate::models_dir::default_dir`] 的結果)。
/// - `make_generator`:建立推理實作,參數為 `--cpu`;只有 `generate` 在模型檔通過檢查後才呼叫。
pub fn run<G, F>(
    args: &[OsString],
    catalog: &'static [ModelEntry],
    default_dir: Option<PathBuf>,
    make_generator: F,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32
where
    G: TextGenerator + Diagnostics,
    F: FnOnce(bool) -> Result<G>,
{
    let cmd = match parse(args, catalog) {
        Ok(cmd) => cmd,
        Err(Usage::Help) => {
            let _ = out.write_all(USAGE.as_bytes());
            return EXIT_OK;
        }
        Err(Usage::Error(msg)) => {
            let _ = writeln!(err, "{msg}");
            let _ = err.write_all(USAGE.as_bytes());
            return EXIT_USAGE;
        }
        Err(Usage::Input(msg)) => {
            let _ = writeln!(err, "{msg}");
            return EXIT_USAGE;
        }
    };
    let Some(dir) = cmd.models_dir.clone().or(default_dir) else {
        let _ = writeln!(err, "{NO_EXE_DIR}");
        return EXIT_FAILURE;
    };
    let dir = match ModelsDir::open(&dir) {
        Ok(d) => d,
        Err(e) => {
            let _ = writeln!(err, "{e}");
            return EXIT_FAILURE;
        }
    };
    let ok = match cmd.action {
        Action::List => list(&dir, catalog, out),
        Action::Verify => verify(&dir, catalog, out, err),
        Action::Generate(g) => generate(&dir, catalog, g, make_generator, out, err),
    };
    if ok { EXIT_OK } else { EXIT_FAILURE }
}

/// 取不到程式所在位置且未指定 `--models-dir`(T4 補記)。
const NO_EXE_DIR: &str = "無法取得程式所在位置,請以 --models-dir 指定模型目錄。";

fn header(dir: &ModelsDir, w: &mut dyn Write) {
    let _ = writeln!(w, "模型目錄:{}", dir.path().display());
}

fn label(e: &ModelEntry) -> String {
    format!("{}({})", e.role, e.display_name)
}

fn list(dir: &ModelsDir, catalog: &[ModelEntry], out: &mut dyn Write) -> bool {
    header(dir, out);
    let mut good = 0;
    for e in catalog {
        let _ = writeln!(out, "{}:{}", label(e), e.file_name);
        let _ = writeln!(
            out,
            "  清單:{} 位元組;SHA-256 {};授權 {};來源 {}@{};Ollama 名稱 {}",
            e.size,
            e.sha256,
            e.license,
            e.source_repo,
            e.revision.unwrap_or("(未記錄修訂版號)"),
            e.ollama_name
        );
        let status = match dir.check(e) {
            Ok(_) => {
                good += 1;
                "存在,大小相符(SHA-256 未檢查,核對請執行 verify)".to_string()
            }
            Err(e) => e.to_string(),
        };
        let _ = writeln!(out, "  狀態:{status}");
    }
    let _ = writeln!(
        out,
        "結論:{} 個模型中 {good} 個存在且大小相符。",
        catalog.len()
    );
    good == catalog.len()
}

fn verify(
    dir: &ModelsDir,
    catalog: &[ModelEntry],
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> bool {
    header(dir, out);
    let mut good = 0;
    for e in catalog {
        // 大小不符或不存在時不計算雜湊(先做便宜的檢查)
        let result = dir.check(e).and_then(|_| {
            let _ = writeln!(err, "核對中:{}({} 位元組)", e.file_name, e.size);
            let _ = err.flush();
            dir.verify(e)
        });
        match result {
            Ok(_) => {
                good += 1;
                let _ = writeln!(out, "相符:{}{}", label(e), e.file_name);
            }
            Err(x) => {
                let _ = writeln!(out, "不符:{}{}——{x}", label(e), e.file_name);
            }
        }
        let _ = out.flush();
    }
    let _ = writeln!(out, "結論:{} 個模型中 {good} 個相符。", catalog.len());
    good == catalog.len()
}

fn generate<G, F>(
    dir: &ModelsDir,
    catalog: &'static [ModelEntry],
    g: GenerateArgs,
    make_generator: F,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> bool
where
    G: TextGenerator + Diagnostics,
    F: FnOnce(bool) -> Result<G>,
{
    let fail = |err: &mut dyn Write, e: Error| {
        let _ = writeln!(err, "{e}");
        false
    };
    let entry = match catalog.iter().find(|e| e.role == g.role) {
        Some(e) => e,
        None => return fail(err, Error::UnknownRole { role: g.role }),
    };
    // 模型檔先做便宜的檢查,不通過就不初始化推理後端
    if let Err(e) = dir.check(entry) {
        return fail(err, e);
    }
    let generator = match make_generator(g.cpu) {
        Ok(x) => x,
        Err(e) => return fail(err, e),
    };
    if let Some(msg) = generator.info().fallback {
        let _ = writeln!(err, "{msg}");
    }
    let mut engine = Engine::with_catalog(generator, dir.clone(), catalog);
    let opts = GenerateOptions {
        seed: g.seed,
        greedy: g.greedy,
        ..GenerateOptions::default()
    };
    let text = match engine.generate(entry.role, &g.prompt, &g.system, g.think, &opts) {
        Ok(t) => t,
        Err(e) => return fail(err, e),
    };
    let info = engine.generator().info();
    let stats = engine.generator().stats();
    let _ = writeln!(err, "模型目錄:{}", dir.path().display());
    let _ = writeln!(err, "角色:{};模型 {}", label(entry), entry.file_name);
    let _ = writeln!(
        err,
        "後端:{};GPU 卸載層數:{}",
        info.backend, info.gpu_layers
    );
    let _ = writeln!(
        err,
        "載入 {:.2} 秒;提示 {} token;產生 {} token / {:.2} 秒",
        stats.load_secs, stats.prompt_tokens, stats.generated_tokens, stats.generate_secs
    );
    let _ = writeln!(err, "輸出 {} 字", text.chars().count());
    let _ = writeln!(out, "{text}");
    let _ = out.flush();
    true
}

// ---------------------------------------------------------------- 參數解析

enum Usage {
    /// `help` / `--help` / `-h`。
    Help,
    /// 參數錯誤(訊息後接用法)。
    Error(String),
    /// 輸入檔讀不到(只印訊息)。
    Input(String),
}

struct Parsed {
    models_dir: Option<PathBuf>,
    action: Action,
}

enum Action {
    List,
    Verify,
    Generate(GenerateArgs),
}

struct GenerateArgs {
    role: String,
    prompt: String,
    system: String,
    think: Think,
    seed: Option<u32>,
    greedy: bool,
    cpu: bool,
}

fn os_str(s: &OsStr) -> String {
    s.to_string_lossy().into_owned()
}

/// 讀 UTF-8 文字檔;開頭的 UTF-8 BOM 去除(Windows 記事本可能加上)。
fn read_text(path: &Path, what: &str) -> std::result::Result<String, Usage> {
    let bytes = std::fs::read(path)
        .map_err(|e| Usage::Input(format!("無法讀取{what} {}:{e}", path.display())))?;
    let text = String::from_utf8(bytes)
        .map_err(|_| Usage::Input(format!("{what} {} 不是 UTF-8 文字。", path.display())))?;
    Ok(match text.strip_prefix('\u{feff}') {
        Some(rest) => rest.to_string(),
        None => text,
    })
}

fn parse(args: &[OsString], catalog: &[ModelEntry]) -> std::result::Result<Parsed, Usage> {
    let Some(first) = args.first() else {
        return Err(Usage::Error("缺少子命令。".to_string()));
    };
    let sub = os_str(first);
    let generate = match sub.as_str() {
        "help" | "--help" | "-h" => return Err(Usage::Help),
        "list" | "verify" => false,
        "generate" => true,
        _ => return Err(Usage::Error(format!("未知的子命令:{sub}"))),
    };

    let mut models_dir: Option<PathBuf> = None;
    let mut role: Option<String> = None;
    let mut prompt_file: Option<PathBuf> = None;
    let mut system_file: Option<PathBuf> = None;
    let mut think: Option<Think> = None;
    let mut seed: Option<u32> = None;
    let mut greedy = false;
    let mut cpu = false;

    let mut it = args[1..].iter();
    while let Some(arg) = it.next() {
        let name = os_str(arg);
        let takes_value = matches!(
            name.as_str(),
            "--models-dir" | "--role" | "--prompt-file" | "--system-file" | "--think" | "--seed"
        );
        let is_flag = matches!(name.as_str(), "--greedy" | "--cpu");
        let allowed = name == "--models-dir" || (generate && (takes_value || is_flag));
        if !allowed {
            return Err(Usage::Error(format!("子命令 {sub} 不接受選項 {name}。")));
        }
        let dup = || Usage::Error(format!("選項 {name} 重複指定。"));
        if is_flag {
            let slot = if name == "--greedy" {
                &mut greedy
            } else {
                &mut cpu
            };
            if *slot {
                return Err(dup());
            }
            *slot = true;
            continue;
        }
        let Some(value) = it.next() else {
            return Err(Usage::Error(format!("選項 {name} 缺少值。")));
        };
        match name.as_str() {
            "--models-dir" => set(&mut models_dir, PathBuf::from(value), dup)?,
            "--prompt-file" => set(&mut prompt_file, PathBuf::from(value), dup)?,
            "--system-file" => set(&mut system_file, PathBuf::from(value), dup)?,
            "--role" => set(&mut role, os_str(value), dup)?,
            "--think" => {
                let v = os_str(value);
                let t = match v.as_str() {
                    "on" => Think::On,
                    "off" => Think::Off,
                    _ => {
                        return Err(Usage::Error(format!("--think 只接受 on 或 off,收到:{v}")));
                    }
                };
                set(&mut think, t, dup)?;
            }
            _ => {
                // --seed
                let v = os_str(value);
                let n = v.parse::<u32>().map_err(|_| {
                    Usage::Error(format!("--seed 必須是 0 到 {} 的整數,收到:{v}", u32::MAX))
                })?;
                set(&mut seed, n, dup)?;
            }
        }
    }

    let action = if !generate {
        if sub == "list" {
            Action::List
        } else {
            Action::Verify
        }
    } else {
        let Some(role) = role else {
            return Err(Usage::Error(
                "generate 需要 --role <reason|taiwan>。".to_string(),
            ));
        };
        if !catalog.iter().any(|e| e.role == role) {
            return Err(Usage::Error(Error::UnknownRole { role }.to_string()));
        }
        let Some(prompt_file) = prompt_file else {
            return Err(Usage::Error(
                "generate 需要 --prompt-file <檔案>。".to_string(),
            ));
        };
        let prompt = read_text(&prompt_file, "提示檔")?;
        let system = match system_file {
            Some(p) => read_text(&p, "system 檔")?,
            None => String::new(),
        };
        Action::Generate(GenerateArgs {
            role,
            prompt,
            system,
            think: think.unwrap_or_default(),
            seed,
            greedy,
            cpu,
        })
    };
    Ok(Parsed { models_dir, action })
}

fn set<T>(
    slot: &mut Option<T>,
    value: T,
    dup: impl Fn() -> Usage,
) -> std::result::Result<(), Usage> {
    if slot.is_some() {
        return Err(dup());
    }
    *slot = Some(value);
    Ok(())
}
