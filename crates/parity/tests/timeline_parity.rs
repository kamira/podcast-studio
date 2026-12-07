//! `timeline.*` 比對單元與以 Python 為錨的預期結果表(CHG-20261207-02 代決 7、10、11;T1、T2)。
//!
//! 表在 `tests/data/timeline_expected.json`:`{單元: {案例 id: {"all": <結果>}}}`,`<結果>` 為協定形式的
//! `{"outcome", "value" | "code" | "class"}`。三平台結果相同,只有 `all` 欄。
//!
//! - macOS / Linux:**Python 實際結果等於表**(表由真轉接器的結果產生,不以 Rust 的結果產生);
//! - 三平台:**Rust 實際結果等於表**——`timeline.py` 頂層 import `project`(再 import `fcntl`),Python 端在 Windows
//!   無法執行(事實 L),Windows 的 Rust 行為因此經由表間接等於 macOS / Linux 上的 Python 行為;
//! - 每個 fixture 案例都有預期,每份 fixture 的案例數以常數寫明;
//! - macOS / Linux:1~500 字每種長度(沒有標點)的 `split_cue_text` 兩邊逐一比對,共 500 筆,不放進 fixture;
//! - macOS / Linux:以真 `parity` 執行檔跑每份 `fixtures/timeline/*.json`,exit 0、最後一行「結論:一致」。
//!
//! 對應 `features/timeline_rust.feature`「長句切成多段字幕」「切點靠向標點」「切點剛好在一半時取偶數」(T1)與
//! 「整個專案的排程與 Python 相同」(T2,fixture 案例 `full_project`)。

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;

use parity::py::{self, Adapter, DEFAULT_TIMEOUT_SECS};
use parity::{Case, Fixture, Outcome, Registry};
use serde_json::Value;

/// 每份 fixture 的(單元、檔名、案例數)。
const FIXTURES: &[(&str, &str, usize)] = &[
    ("timeline.constants", "constants.json", 1),
    ("timeline.split_cue_text", "split_cue_text.json", 66),
    ("timeline.layout", "layout.json", 98),
];

/// 略過 Python 端時印出的原因。
const SKIP_REASON: &str =
    "timeline.py 頂層 import project,在 Windows 無法執行(CHG-20261207-02 事實 L)";

/// 逐一比對的最大字數(= `project` 的片段文字上限 500 字)。
const MAX_PLAIN_CHARS: u32 = 500;

/// 每行最多字元數、同一字元最多連續數(與 `project_parity.rs` 同一上限)。
const MAX_LINE_CHARS: usize = 12000;
const MAX_RUN: usize = 64;

fn manifest() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn fixture_dir() -> PathBuf {
    manifest().join("fixtures").join("timeline")
}

fn table_path() -> PathBuf {
    manifest()
        .join("tests")
        .join("data")
        .join("timeline_expected.json")
}

fn fixture_paths() -> Vec<PathBuf> {
    let mut paths: Vec<PathBuf> = std::fs::read_dir(fixture_dir())
        .unwrap_or_else(|e| panic!("讀不到 fixtures/timeline:{e}"))
        .map(|e| e.expect("讀取目錄項失敗").path())
        .filter(|p| p.extension().is_some_and(|x| x == "json"))
        .collect();
    paths.sort();
    assert!(!paths.is_empty(), "fixtures/timeline 沒有 fixture");
    paths
}

fn fixtures() -> Vec<Fixture> {
    fixture_paths()
        .iter()
        .map(|p| {
            let text = std::fs::read_to_string(p).expect("讀取 fixture 失敗");
            Fixture::parse(&text).unwrap_or_else(|e| panic!("{}:{e}", p.display()))
        })
        .collect()
}

type Table = BTreeMap<String, BTreeMap<String, BTreeMap<String, Value>>>;

fn table() -> Table {
    let text = std::fs::read_to_string(table_path()).expect("讀不到預期結果表");
    serde_json::from_str(&text).expect("預期結果表格式錯誤")
}

/// 表中案例的預期結果(`all` 欄)。
fn expected(table: &Table, unit: &str, id: &str) -> Outcome {
    let mut obj = table[unit][id]["all"]
        .as_object()
        .expect("預期須為物件")
        .clone();
    obj.insert("id".to_string(), Value::String("x".to_string()));
    parity::parse_response(&Value::Object(obj).to_string())
        .expect("預期須為合法結果")
        .outcome
}

fn adapter() -> Adapter {
    Adapter {
        python: py::resolve_python(None, std::env::var_os("PARITY_PYTHON")),
        script: py::adapter_path(),
        timeout: Duration::from_secs(DEFAULT_TIMEOUT_SECS),
    }
}

/// 以 `side` 的結果逐案對照預期表,回傳案例數。
fn assert_matches_table(side: &str, run: impl Fn(&Fixture) -> Vec<Outcome>) -> usize {
    let table = table();
    let mut checked = 0;
    let mut failures = Vec::new();
    for f in fixtures() {
        let got = run(&f);
        assert_eq!(got.len(), f.cases.len(), "{}", f.unit);
        for (c, out) in f.cases.iter().zip(got) {
            let want = expected(&table, &f.unit, &c.id);
            if out != want {
                failures.push(format!(
                    "{} {}:預期 {};{side} {}",
                    f.unit,
                    c.id,
                    want.summary(),
                    out.summary()
                ));
            }
            checked += 1;
        }
    }
    assert!(
        failures.is_empty(),
        "{side} 與預期不同:\n{}",
        failures.join("\n")
    );
    checked
}

#[test]
fn every_case_has_an_expectation_for_all_platforms() {
    let mut fixture_keys = BTreeSet::new();
    for f in fixtures() {
        for c in &f.cases {
            fixture_keys.insert((f.unit.clone(), c.id.clone()));
        }
    }
    let mut table_keys = BTreeSet::new();
    for (unit, cases) in table() {
        for (id, entry) in cases {
            assert_eq!(
                entry.keys().collect::<Vec<_>>(),
                ["all"],
                "{unit} {id} 只能有 all 欄"
            );
            table_keys.insert((unit.clone(), id));
        }
    }
    assert_eq!(fixture_keys, table_keys, "fixture 案例與預期表必須一一對應");
}

#[test]
fn fixture_case_counts_are_fixed_and_units_are_registered() {
    let found: BTreeMap<String, usize> = fixtures()
        .into_iter()
        .map(|f| (f.unit, f.cases.len()))
        .collect();
    let want: BTreeMap<String, usize> = FIXTURES
        .iter()
        .map(|(u, _, n)| (u.to_string(), *n))
        .collect();
    assert_eq!(found, want, "fixture 與案例數須與 FIXTURES 相同");
    let registry = Registry::builtin();
    for (unit, file, _) in FIXTURES {
        assert!(fixture_dir().join(file).is_file(), "缺少 {file}");
        assert!(registry.contains(unit), "Rust 端沒有登錄 {unit}");
    }
}

/// 守門:fixture 與預期結果表每行 ≤ 12000 字元、同一字元連續 ≤ 64 個(超長的重複內容用 `{"parts"}`)。
#[test]
fn fixture_and_table_lines_stay_short() {
    let mut files = fixture_paths();
    files.push(table_path());
    for path in &files {
        let text = std::fs::read_to_string(path).expect("讀取");
        for (n, line) in text.split('\n').enumerate() {
            let chars: Vec<char> = line.chars().collect();
            let run = chars
                .chunk_by(|a, b| a == b)
                .map(<[char]>::len)
                .max()
                .unwrap_or(0);
            assert!(
                chars.len() <= MAX_LINE_CHARS && run <= MAX_RUN,
                "{} 第 {} 行:{} 字元、同字元連續 {run} 個",
                path.display(),
                n + 1,
                chars.len()
            );
        }
    }
}

#[test]
fn rust_matches_expected_on_this_platform() {
    let registry = Registry::builtin();
    let checked = assert_matches_table("Rust", |f| {
        f.cases
            .iter()
            .map(|c| registry.run(&f.unit, &c.input).expect("已登錄"))
            .collect()
    });
    println!("Rust 等於預期:{checked} 個案例");
}

#[test]
fn python_matches_expected_on_macos_and_linux() {
    if cfg!(windows) {
        println!("略過 Python 端:{SKIP_REASON}");
        return;
    }
    let adapter = adapter();
    let checked = assert_matches_table("Python", |f| {
        py::run(&adapter, &f.unit, &f.cases).unwrap_or_else(|e| panic!("{}:{e}", f.unit))
    });
    println!("Python 等於預期:{checked} 個案例");
}

/// 1~500 字每種長度、沒有標點:Python 與 Rust 的切段逐一相同(字彼此不同,切點位置錯就會不同)。
#[test]
fn split_cue_text_matches_python_for_every_length_up_to_500() {
    if cfg!(windows) {
        println!("略過:{SKIP_REASON}");
        return;
    }
    let cases: Vec<Case> = (1..=MAX_PLAIN_CHARS)
        .map(|n| Case {
            id: format!("len_{n}"),
            input: Value::String(
                (0x4E00..0x4E00 + n)
                    .map(|cp| char::from_u32(cp).expect("漢字碼位"))
                    .collect(),
            ),
        })
        .collect();
    let unit = "timeline.split_cue_text";
    let registry = Registry::builtin();
    let python = py::run(&adapter(), unit, &cases).expect("轉接器失敗");
    assert_eq!(python.len(), 500);
    let mut failures = Vec::new();
    for (case, want) in cases.iter().zip(&python) {
        assert!(matches!(want, Outcome::Ok(_)), "{}:{want:?}", case.id);
        let got = registry.run(unit, &case.input).expect("已登錄");
        if got != *want {
            failures.push(case.id.as_str());
        }
    }
    assert!(
        failures.is_empty(),
        "{} 種長度兩邊不同:{}",
        failures.len(),
        failures.join("、")
    );
    println!("1~500 字逐一相同:{} 筆", cases.len());
}

/// 以真執行檔與真轉接器跑每份 fixture(macOS / Linux)。
#[test]
fn parity_run_timeline_fixtures_exit_0() {
    if cfg!(windows) {
        println!("略過:{SKIP_REASON},改由預期結果表對照");
        return;
    }
    for (unit, file, n) in FIXTURES {
        let out = Command::new(env!("CARGO_BIN_EXE_parity"))
            .args(["run", "--unit", unit, "--fixture"])
            .arg(fixture_dir().join(file))
            .env_remove("PARITY_TEST_SLEEP")
            .output()
            .expect("無法執行 parity");
        let stdout = String::from_utf8(out.stdout).expect("輸出須為 UTF-8");
        assert_eq!(
            out.status.code(),
            Some(0),
            "{unit}:stdout={stdout} stderr={}",
            String::from_utf8_lossy(&out.stderr)
        );
        assert_eq!(stdout.lines().last(), Some("結論:一致"), "{unit}:{stdout}");
        assert!(stdout.contains(&format!("案例數:{n}\n")), "{stdout}");
        assert!(stdout.contains("不一致數:0"), "{stdout}");
    }
}
