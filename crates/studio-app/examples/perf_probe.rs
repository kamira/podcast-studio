//! Rust 版效能量測工具(CHG-20261207-04 T5;Guideline §6.1 效能 (1)(2)),只用 `make_demo` 的合成資料;不在產品執行檔內。
//!
//! ```text
//! cargo build --release --locked --offline -p studio-app --bins --examples
//! target/release/examples/perf_probe --root <make_demo 產生的目錄> [--runs 10] [--idle 60] [--app <podcast-studio>]
//! ```
//!
//! - (1) 冷啟動到首頁可操作:每次啟動一個新行程(本工具自己,帶 `--first-frame`),用與正式程式相同的
//!   [`ui::open`] 與 [`ui::App`] 開首頁;第一次畫完之後的下一次繪製時印出一行,隨即關閉視窗。從啟動行程到讀到
//!   那一行的時間就是一次的結果。egui 是即時模式,畫完的那一格就能點。
//! - (2) 閒置記憶體(Q5 (甲):沒有載入語言模型):啟動正式程式 `podcast-studio --root <目錄>`,停在首頁
//!   閒置指定的秒數後,以 macOS 的 `footprint` 量該行程,再結束它。
//!
//! 只量測、不判定(Guideline Q5 目標數字未定)。不清除作業系統的檔案快取,所以第一次與其餘分開列。
#![forbid(unsafe_code)]

use std::env;
use std::ffi::OsString;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use eframe::egui::{Ui, ViewportCommand};
use studio_app::state::State;
use studio_app::text;
use studio_app::ui::{self, App};

/// 子行程畫完第一格之後印出的標記。
const MARK: &str = "FIRST_FRAME";
/// 等子行程畫完第一格的上限。
const START_TIMEOUT: Duration = Duration::from_secs(60);

/// 一組量測值的摘要:第一次與其餘各次分開列。
#[derive(Debug, Clone, PartialEq)]
pub struct Summary {
    pub first: f64,
    /// 第二次以後的中位數;只有一次時為 `None`。
    pub rest_median: Option<f64>,
    pub rest_min: Option<f64>,
    pub rest_max: Option<f64>,
}

/// 中位數;偶數個時取中間兩個的平均。空的回 `None`。
pub fn median(values: &[f64]) -> Option<f64> {
    let mut sorted = values.to_vec();
    sorted.sort_by(f64::total_cmp);
    let n = sorted.len();
    match n {
        0 => None,
        _ if n % 2 == 1 => Some(sorted[n / 2]),
        _ => Some(f64::midpoint(sorted[n / 2 - 1], sorted[n / 2])),
    }
}

/// 第一次與其餘各次的摘要。空的回 `None`。
pub fn summarize(values: &[f64]) -> Option<Summary> {
    let (&first, rest) = values.split_first()?;
    Some(Summary {
        first,
        rest_median: median(rest),
        rest_min: rest.iter().copied().reduce(f64::min),
        rest_max: rest.iter().copied().reduce(f64::max),
    })
}

/// `footprint -f bytes --noCategories` 輸出中的一個行程。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Footprint {
    pub name: String,
    pub pid: u32,
    /// 標題列的 Footprint(位元組)。
    pub footprint: u64,
    /// Auxiliary data 的 phys_footprint(位元組)。
    pub phys_footprint: u64,
}

/// 解析 `footprint -f bytes --noCategories -p <pid>…` 的輸出;格式不符的段落略過。
pub fn parse_footprint(output: &str) -> Vec<Footprint> {
    let mut found = Vec::new();
    let mut current: Option<(String, u32, u64)> = None;
    for line in output.lines() {
        let line = line.trim();
        if let Some(header) = parse_header(line) {
            current = Some(header);
        } else if let Some(value) = line
            .strip_prefix("phys_footprint:")
            .and_then(|rest| bytes_value(rest.trim()))
            && let Some((name, pid, footprint)) = current.take()
        {
            found.push(Footprint {
                name,
                pid,
                footprint,
                phys_footprint: value,
            });
        }
    }
    found
}

/// `名稱 [pid]: 64-bit    Footprint: N B (…)` → (名稱, pid, N)。
fn parse_header(line: &str) -> Option<(String, u32, u64)> {
    let (head, rest) = line.split_once("]:")?;
    let (name, pid) = head.rsplit_once(" [")?;
    let pid = pid.parse().ok()?;
    let after = rest.split_once("Footprint:")?.1.trim();
    let value = bytes_value(after.split(" (").next()?.trim())?;
    Some((name.to_string(), pid, value))
}

/// `"123 B"` → 123。
fn bytes_value(text: &str) -> Option<u64> {
    text.strip_suffix(" B")?.trim().parse().ok()
}

/// 位元組換成 MiB(小數一位的字串)。
pub fn mib(bytes: u64) -> String {
    // 記憶體用量遠小於 2^52 位元組,轉成 f64 不會失去精度
    #[allow(clippy::cast_precision_loss)]
    let value = bytes as f64 / (1024.0 * 1024.0);
    format!("{value:.1}")
}

/// 命令列參數。
#[derive(Debug, Clone, PartialEq)]
pub enum Mode {
    /// 量測(預設)。
    Measure {
        root: PathBuf,
        runs: usize,
        idle: u64,
        app: Option<PathBuf>,
    },
    /// 子行程:開首頁,畫完第一格就印出標記並關閉。
    FirstFrame { root: PathBuf },
}

const USAGE: &str =
    "用法:perf_probe --root <目錄> [--runs <次數>] [--idle <秒數>] [--app <podcast-studio 的路徑>]";

/// 解析命令列參數(不含程式名稱)。
///
/// # Errors
/// 參數寫錯時回說明。
pub fn parse_args(args: impl IntoIterator<Item = OsString>) -> Result<Mode, String> {
    let mut root = None;
    let mut runs = None;
    let mut idle = None;
    let mut app = None;
    let mut first = false;
    let mut args = args.into_iter();
    let bad = |what: &str| format!("{what}\n{USAGE}");
    while let Some(arg) = args.next() {
        let flag = arg.to_str().unwrap_or("");
        if flag == "--first-frame" {
            if first {
                return Err(bad("--first-frame 只能寫一次"));
            }
            first = true;
            continue;
        }
        let slot = match flag {
            "--root" => &mut root,
            "--runs" => &mut runs,
            "--idle" => &mut idle,
            "--app" => &mut app,
            _ => return Err(bad(&format!("不認得的參數:{}", arg.to_string_lossy()))),
        };
        let value = args
            .next()
            .filter(|v| !v.is_empty())
            .ok_or_else(|| bad(&format!("{flag} 後面要接一個值")))?;
        if slot.replace(value).is_some() {
            return Err(bad(&format!("{flag} 只能寫一次")));
        }
    }
    let root = PathBuf::from(root.ok_or_else(|| bad("要用 --root 指定資料目錄"))?);
    if first {
        if runs.is_some() || idle.is_some() || app.is_some() {
            return Err(bad("--first-frame 只收 --root"));
        }
        return Ok(Mode::FirstFrame { root });
    }
    let number = |value: Option<OsString>, flag: &str, default: u64| -> Result<u64, String> {
        value.map_or(Ok(default), |v| {
            v.to_str()
                .and_then(|t| t.parse::<u64>().ok())
                .filter(|&n| n > 0)
                .ok_or_else(|| bad(&format!("{flag} 要是正整數")))
        })
    };
    let runs = usize::try_from(number(runs, "--runs", 10)?).map_err(|_| bad("--runs 太大"))?;
    let idle = number(idle, "--idle", 60)?;
    Ok(Mode::Measure {
        root,
        runs,
        idle,
        app: app.map(PathBuf::from),
    })
}

/// 子行程的視窗內容:正式程式的 [`App`],外加畫第幾格的計數。
struct FirstFrame {
    app: App,
    frames: u32,
}

impl eframe::App for FirstFrame {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        self.app.show(ui);
        self.frames += 1;
        if self.frames == 1 {
            // 第一格在這次呼叫之後才畫到視窗上;下一次呼叫時它已經畫完
            ui.ctx().request_repaint();
        } else if self.frames == 2 {
            let mut out = std::io::stdout();
            let _ = writeln!(out, "{MARK}");
            let _ = out.flush();
            ui.ctx().send_viewport_cmd(ViewportCommand::Close);
        }
    }
}

fn first_frame(root: PathBuf) -> ExitCode {
    let app = FirstFrame {
        app: App::new(State::new(root)),
        frames: 0,
    };
    match ui::open(text::APP_TITLE, ui::SIZE, app) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("無法開啟視窗:{message}");
            ExitCode::FAILURE
        }
    }
}

/// 啟動一次子行程,回傳從啟動到畫完第一格的毫秒數。
fn cold_start_once(root: &Path) -> Result<f64, String> {
    let exe = env::current_exe().map_err(|e| format!("找不到本工具的路徑:{e}"))?;
    let start = Instant::now();
    let mut child = Command::new(exe)
        .arg("--first-frame")
        .arg("--root")
        .arg(root)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| format!("無法啟動子行程:{e}"))?;
    let stdout = child.stdout.take().ok_or("拿不到子行程的輸出")?;
    let (tx, rx) = mpsc::channel();
    thread::spawn(move || {
        for line in BufReader::new(stdout).lines() {
            let Ok(line) = line else { break };
            if line.trim() == MARK {
                let _ = tx.send(start.elapsed());
            }
        }
    });
    let elapsed = rx.recv_timeout(START_TIMEOUT);
    if elapsed.is_err() {
        let _ = child.kill();
    }
    let status = child.wait().map_err(|e| format!("等子行程結束失敗:{e}"))?;
    let elapsed = elapsed.map_err(|_| format!("子行程沒有在 {START_TIMEOUT:?} 內畫完第一格"))?;
    if !status.success() {
        return Err(format!("子行程結束時回報失敗:{status}"));
    }
    Ok(elapsed.as_secs_f64() * 1000.0)
}

/// `podcast-studio` 的預設位置:與 `target/<profile>/examples/` 同一層的 `target/<profile>/`。
fn default_app() -> Result<PathBuf, String> {
    let exe = env::current_exe().map_err(|e| format!("找不到本工具的路徑:{e}"))?;
    let dir = exe
        .parent()
        .and_then(Path::parent)
        .ok_or("找不到 target 目錄")?;
    Ok(dir.join(format!("podcast-studio{}", env::consts::EXE_SUFFIX)))
}

/// 啟動正式程式,閒置後量記憶體,再結束它。
fn idle_memory(app: &Path, root: &Path, idle: u64) -> Result<(Footprint, String), String> {
    if !app.is_file() {
        return Err(format!(
            "找不到「{}」;請先執行 cargo build --release --locked --offline -p studio-app --bins",
            app.display()
        ));
    }
    let mut child = Command::new(app)
        .arg("--root")
        .arg(root)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .spawn()
        .map_err(|e| format!("無法啟動「{}」:{e}", app.display()))?;
    let pid = child.id();
    thread::sleep(Duration::from_secs(idle));
    let measured = match child.try_wait() {
        Ok(Some(status)) => Err(format!("podcast-studio 在閒置期間結束了:{status}")),
        Ok(None) => Command::new("footprint")
            .args(["-f", "bytes", "--noCategories", "-p"])
            .arg(pid.to_string())
            .output()
            .map_err(|e| format!("無法執行 footprint(只支援 macOS):{e}"))
            .and_then(|out| {
                let raw = String::from_utf8_lossy(&out.stdout).into_owned();
                parse_footprint(&raw)
                    .into_iter()
                    .find(|f| f.pid == pid)
                    .map(|f| (f, raw.clone()))
                    .ok_or_else(|| format!("footprint 的輸出沒有行程 {pid}:\n{raw}"))
            }),
        Err(e) => Err(format!("無法查詢 podcast-studio 的狀態:{e}")),
    };
    let _ = child.kill();
    let _ = child.wait();
    measured
}

fn fmt_ms(value: Option<f64>) -> String {
    value.map_or_else(|| "—".to_string(), |v| format!("{v:.1}"))
}

fn measure(root: &Path, runs: usize, idle: u64, app: Option<PathBuf>) -> Result<(), String> {
    println!("== (1) 冷啟動到首頁可操作:{runs} 次 ==");
    let mut values = Vec::with_capacity(runs);
    for i in 1..=runs {
        let ms = cold_start_once(root)?;
        println!("第 {i} 次:{ms:.1} 毫秒");
        values.push(ms);
    }
    let summary = summarize(&values).ok_or("沒有量到任何一次")?;
    println!(
        "摘要:第一次 {} 毫秒;其餘中位數 {} 毫秒(最小 {}、最大 {})",
        fmt_ms(Some(summary.first)),
        fmt_ms(summary.rest_median),
        fmt_ms(summary.rest_min),
        fmt_ms(summary.rest_max)
    );

    let app = match app {
        Some(app) => app,
        None => default_app()?,
    };
    println!(
        "== (2) 閒置記憶體:{} 在首頁閒置 {idle} 秒 ==",
        app.display()
    );
    let (fp, raw) = idle_memory(&app, root, idle)?;
    println!("footprint 原始輸出:\n{}", raw.trim_end());
    println!(
        "摘要:{} [{}] phys_footprint {} 位元組({} MiB);Footprint {} 位元組({} MiB)",
        fp.name,
        fp.pid,
        fp.phys_footprint,
        mib(fp.phys_footprint),
        fp.footprint,
        mib(fp.footprint)
    );
    Ok(())
}

fn main() -> ExitCode {
    match parse_args(env::args_os().skip(1)) {
        Ok(Mode::FirstFrame { root }) => first_frame(root),
        Ok(Mode::Measure {
            root,
            runs,
            idle,
            app,
        }) => match measure(&root, runs, idle, app) {
            Ok(()) => ExitCode::SUCCESS,
            Err(message) => {
                eprintln!("{message}");
                ExitCode::FAILURE
            }
        },
        Err(message) => {
            eprintln!("{message}");
            ExitCode::from(2)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\
======================================================================
podcast-studio [4242]: 64-bit    Footprint: 52428800 B (16384 bytes per page)
======================================================================

Auxiliary data:
    phys_footprint: 53477376 B
    phys_footprint_peak: 60000000 B

======================================================================
Python [77]: 64-bit    Footprint: 1605992 B (16384 bytes per page)
======================================================================

Auxiliary data:
    phys_footprint: 1622376 B
    phys_footprint_peak: 1638760 B

======================================================================
Summary Footprint: 54034792 B
======================================================================
";

    fn args(list: &[&str]) -> Vec<OsString> {
        list.iter().map(OsString::from).collect()
    }

    #[test]
    fn median_of_odd_and_even_counts() {
        assert_eq!(median(&[3.0, 1.0, 2.0]), Some(2.0));
        assert_eq!(median(&[4.0, 1.0, 3.0, 2.0]), Some(2.5));
        assert_eq!(median(&[7.5]), Some(7.5));
        assert_eq!(median(&[]), None);
    }

    #[test]
    fn the_first_run_is_listed_apart_from_the_rest() {
        let s = summarize(&[900.0, 120.0, 100.0, 140.0]).expect("有值");
        assert_eq!(s.first, 900.0);
        assert_eq!(s.rest_median, Some(120.0));
        assert_eq!(s.rest_min, Some(100.0));
        assert_eq!(s.rest_max, Some(140.0));

        let one = summarize(&[50.0]).expect("有值");
        assert_eq!(one.first, 50.0);
        assert_eq!(one.rest_median, None);
        assert_eq!(one.rest_min, None);
        assert_eq!(one.rest_max, None);

        assert_eq!(summarize(&[]), None);
    }

    #[test]
    fn footprint_output_is_parsed_per_process() {
        let got = parse_footprint(SAMPLE);
        assert_eq!(
            got,
            [
                Footprint {
                    name: "podcast-studio".to_string(),
                    pid: 4242,
                    footprint: 52_428_800,
                    phys_footprint: 53_477_376,
                },
                Footprint {
                    name: "Python".to_string(),
                    pid: 77,
                    footprint: 1_605_992,
                    phys_footprint: 1_622_376,
                },
            ]
        );
        assert!(parse_footprint("").is_empty());
        assert!(parse_footprint("footprint: error\n").is_empty());
    }

    #[test]
    fn bytes_are_shown_in_mib() {
        assert_eq!(mib(52_428_800), "50.0");
        assert_eq!(mib(1_622_376), "1.5");
        assert_eq!(mib(0), "0.0");
    }

    #[test]
    fn arguments_have_defaults_and_reject_mistakes() {
        assert_eq!(
            parse_args(args(&["--root", "/tmp/demo"])),
            Ok(Mode::Measure {
                root: PathBuf::from("/tmp/demo"),
                runs: 10,
                idle: 60,
                app: None,
            })
        );
        assert_eq!(
            parse_args(args(&[
                "--runs",
                "3",
                "--idle",
                "5",
                "--app",
                "/x/podcast-studio",
                "--root",
                "/d"
            ])),
            Ok(Mode::Measure {
                root: PathBuf::from("/d"),
                runs: 3,
                idle: 5,
                app: Some(PathBuf::from("/x/podcast-studio")),
            })
        );
        assert_eq!(
            parse_args(args(&["--first-frame", "--root", "/d"])),
            Ok(Mode::FirstFrame {
                root: PathBuf::from("/d")
            })
        );
        for bad in [
            &[][..],
            &["--root"][..],
            &["--root", "/d", "--runs", "0"][..],
            &["--root", "/d", "--runs", "x"][..],
            &["--root", "/d", "--idle"][..],
            &["--root", "/d", "--other"][..],
            &["--root", "/d", "--root", "/e"][..],
            &["--first-frame"][..],
        ] {
            assert!(parse_args(args(bad)).is_err(), "{bad:?}");
        }
    }
}
