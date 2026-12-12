//! 文字與原始碼的約束(CHG-20261207-04 T3 L1):沿用的文字與 `static/` 逐字相同、`text.rs` 沒有多出未登記的文字、
//! 每個字元都有字形、文字只寫在 `text.rs`、只有 `src/ui/` 引用 `egui`、沒有開網址或連線的呼叫。

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};

use eframe::egui::{FontFamily, FontId};
use egui_kittest::Harness;
use studio_app::{text, ui};

const TEXT_RS: &str = include_str!("../src/text.rs");
const HTML: &str = include_str!("../../../static/index.html");
const PROJECT_JS: &str = include_str!("../../../static/project.js");
const TIMELINE_JS: &str = include_str!("../../../static/timeline.js");
const CARGO_LOCK: &str = include_str!("../../../Cargo.lock");
const FONT_LICENSE: &str = include_str!("../assets/fonts/LICENSE");

/// 沿用的文字與它在網頁版的完整寫法(含前後標籤,避免只是剛好出現在別的句子裡)。授權表另外逐列比對。
fn reused() -> Vec<(&'static str, &'static str, String)> {
    let title = |t: &str| format!("<h1 class=\"page-title\">{t}</h1>");
    let card = |t: &str| format!("<span class=\"card-title\">{t}</span>");
    let footer = |t: &str| format!("<a class=\"footer-link\" href=\"#/disclaimer\">{t}</a>");
    let section = |t: &str, b: &str| {
        format!("<h2 class=\"section-title\">{t}</h2>\n      <p>{b}</p>\n    </section>")
    };
    let lane = |t: &str| format!("<span class=\"tl-label\">{t}</span>");
    let button = |t: &str| format!("\">{t}</button>");
    let panel = |t: &str| format!("<h2 class=\"panel-title\">{t}</h2>");
    let [before, after] = text::OPEN_FAILED;
    let open_failed = format!("\"{before}\" + name + \"{after}\" + S.errorText(r)");
    vec![
        (text::APP_TITLE, HTML, title(text::APP_TITLE)),
        (text::WIZARD, HTML, card(text::WIZARD)),
        (text::WIZARD, HTML, title(text::WIZARD)),
        (text::FULL, HTML, card(text::FULL)),
        (text::FULL, HTML, title(text::FULL)),
        (text::SETTINGS, HTML, title(text::SETTINGS)),
        (
            text::SETTINGS,
            HTML,
            format!(
                "id=\"open-settings\" aria-label=\"{}\" title=",
                text::SETTINGS
            ),
        ),
        (text::DISCLAIMER, HTML, title(text::DISCLAIMER)),
        (text::DISCLAIMER, HTML, footer(text::DISCLAIMER)),
        (
            text::BACK,
            HTML,
            format!("<a class=\"back-link\" href=\"#/\">{}</a>", text::BACK),
        ),
        (
            text::BACK_HOME,
            HTML,
            format!(
                "<a class=\"footer-link\" href=\"#/\">{}</a>",
                text::BACK_HOME
            ),
        ),
        (
            text::RECENT,
            HTML,
            format!("<span class=\"recent-label\">{}</span>", text::RECENT),
        ),
        (
            text::OPEN_FULL,
            HTML,
            format!("href=\"#/full\">▸ {}</a>", text::OPEN_FULL),
        ),
        (text::AI_TITLE, HTML, section(text::AI_TITLE, text::AI_BODY)),
        (text::AI_BODY, HTML, format!("<p>{}</p>", text::AI_BODY)),
        (
            text::SPEAKER_TITLE,
            HTML,
            section(text::SPEAKER_TITLE, text::SPEAKER_BODY),
        ),
        (
            text::SPEAKER_BODY,
            HTML,
            format!("<p>{}</p>", text::SPEAKER_BODY),
        ),
        (
            text::LICENSE_TITLE,
            HTML,
            format!("<h2 class=\"section-title\">{}</h2>", text::LICENSE_TITLE),
        ),
        (
            text::LICENSE_HINT,
            HTML,
            format!("<p class=\"section-hint\">{}</p>", text::LICENSE_HINT),
        ),
        (
            text::TIMELINE,
            HTML,
            format!("<h2 class=\"panel-title\">{}</h2>", text::TIMELINE),
        ),
        (text::ZOOM_OUT, HTML, button(text::ZOOM_OUT)),
        (
            text::ZOOM,
            HTML,
            format!("<span class=\"tl-zoom-label\">{}</span>", text::ZOOM),
        ),
        (text::ZOOM_IN, HTML, button(text::ZOOM_IN)),
        (text::LANE_CUES, HTML, lane(text::LANE_CUES)),
        (text::LANE_VOICE, HTML, lane(text::LANE_VOICE)),
        (text::LANE_IMAGES, HTML, lane(text::LANE_IMAGES)),
        (
            text::ASSET_REMOVED,
            PROJECT_JS,
            format!("if (!a) return \"{}\";", text::ASSET_REMOVED),
        ),
        (text::SELECT_PROJECT, HTML, panel(text::SELECT_PROJECT)),
        (text::SCRIPT, HTML, panel(text::SCRIPT)),
        (
            text::PROJECT,
            HTML,
            format!(
                "<span class=\"proj-label\">{}<span class=\"proj-name\">",
                text::PROJECT
            ),
        ),
        (
            text::LIST_FAILED,
            PROJECT_JS,
            format!("\"{}\" + S.errorText(r)", text::LIST_FAILED),
        ),
        (before, PROJECT_JS, open_failed.clone()),
        (after, PROJECT_JS, open_failed),
        (
            text::NOT_SYNTHESIZED,
            TIMELINE_JS,
            format!("\"#\" + no + \"{}\"", text::NOT_SYNTHESIZED),
        ),
        (
            text::NO_SEGMENTS,
            TIMELINE_JS,
            format!("\"tl-empty\", \"{}\"", text::NO_SEGMENTS),
        ),
        (
            text::NO_IMAGES,
            PROJECT_JS,
            format!("el(\"li\", \"muted\", \"{}\")", text::NO_IMAGES),
        ),
    ]
}

/// 本筆新增的文字(CHG「## 畫面草稿」);`text.rs` 要多寫一句,先回寫 CHG 再加到這裡。
const NEW: [&str; 9] = [
    "還沒有專案,請先用網頁版建立。",
    "這個版本只能查看專案,不能修改。",
    "精靈還沒有移到這個版本,請先用網頁版。",
    "設定還沒有移到這個版本,請先用網頁版。",
    "無法開啟視窗:",
    "不認得的參數:",
    "--root 後面要接一個目錄",
    "--root 只能寫一次",
    "用法:podcast-studio [--root <目錄>]",
];
const NEW_LICENSES: [[&str; 4]; 3] = [
    [
        "egui、eframe",
        "視窗與畫面",
        "MIT OR Apache-2.0",
        "egui 0.38.0、eframe 0.38.0 套件的 Cargo.toml(license 欄)",
    ],
    [
        "jiff",
        "本地時間",
        "Unlicense OR MIT",
        "jiff 1.1.0 套件的 Cargo.toml(license 欄)",
    ],
    [
        "Noto Sans TC",
        "畫面字型",
        "SIL Open Font License 1.1",
        "crates/studio-app/assets/fonts/LICENSE",
    ],
];

/// Windows 上 git 可能把文字檔換成 CRLF。
fn lf(source: &str) -> String {
    source.replace("\r\n", "\n")
}

/// 把 Rust 原始碼分成「去掉註解的程式」與「字串常值」。只處理本 crate 用到的寫法;遇到原始字串就 panic,不假裝看得懂。
fn split(source: &str) -> (String, Vec<String>) {
    let mut code = String::new();
    let mut literals = Vec::new();
    for line in lf(source).lines() {
        let mut chars = line.chars().peekable();
        while let Some(c) = chars.next() {
            match c {
                '/' if chars.peek() == Some(&'/') => break,
                '/' if chars.peek() == Some(&'*') => panic!("不處理區塊註解:{line}"),
                '"' => {
                    assert!(
                        !code.ends_with(['r', '#', '\'']),
                        "不處理這種字串寫法:{line}"
                    );
                    let mut literal = String::new();
                    loop {
                        match chars.next().unwrap_or_else(|| panic!("字串跨行:{line}")) {
                            '"' => break,
                            '\\' => {
                                literal.push('\\');
                                literal.extend(chars.next());
                            }
                            c => literal.push(c),
                        }
                    }
                    code.push_str("\"\"");
                    literals.push(literal);
                }
                c => code.push(c),
            }
        }
        code.push('\n');
    }
    (code, literals)
}

/// `src/` 的全部 `.rs` 檔(相對於 `src/` 的路徑,以 `/` 分隔)與內容。
fn sources() -> Vec<(String, String)> {
    fn walk(root: &Path, dir: &Path, out: &mut Vec<(String, String)>) {
        for entry in fs::read_dir(dir).expect("讀 src/") {
            let path: PathBuf = entry.expect("目錄項").path();
            if path.is_dir() {
                walk(root, &path, out);
            } else if path.extension().is_some_and(|e| e == "rs") {
                let name = path.strip_prefix(root).expect("在 src/ 內");
                let name = name.to_str().expect("檔名").replace('\\', "/");
                out.push((name, fs::read_to_string(&path).expect("讀原始碼")));
            }
        }
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut out = Vec::new();
    walk(&root, &root, &mut out);
    for expected in ["main.rs", "state.rs", "text.rs", "view.rs", "ui/mod.rs"] {
        assert!(out.iter().any(|(n, _)| n == expected), "找不到 {expected}");
    }
    out
}

#[test]
fn reused_text_is_identical_to_the_web_version() {
    for (text, source, snippet) in reused() {
        assert!(!text.is_empty());
        assert!(lf(source).contains(&snippet), "static/ 沒有:{snippet}");
    }
}

#[test]
fn license_table_is_the_web_table_without_drawflow_plus_our_components() {
    let html = lf(HTML);
    let table = html
        .split_once("id=\"license-table\">")
        .and_then(|(_, rest)| rest.split_once("</table>"))
        .expect("授權表")
        .0;
    let cells = |tag: &str, row: &str| -> Vec<String> {
        row.split(&format!("<{tag}"))
            .skip(1)
            .map(|c| {
                let c = c.split_once('>').expect("標籤結尾").1;
                c.split_once("</").expect("結尾標籤").0.to_owned()
            })
            .collect()
    };
    let rows: Vec<&str> = table.split("<tr>").skip(1).collect();
    assert_eq!(cells("th", rows[0]), text::LICENSE_HEAD);

    let web: Vec<Vec<String>> = rows[1..].iter().map(|r| cells("td", r)).collect();
    let (drawflow, kept): (Vec<_>, Vec<_>) =
        web.into_iter().partition(|r| r[0].starts_with("Drawflow"));
    assert_eq!(drawflow.len(), 1, "網頁版的 Drawflow 列只有一列");
    assert_eq!(kept, text::LICENSES_FROM_WEB);

    assert_eq!(text::LICENSES_OF_APP, NEW_LICENSES);
}

/// 授權表寫的版本就是鎖檔的版本;字型授權取自隨附的授權檔。
#[test]
fn licenses_of_our_components_match_their_sources() {
    let lock = lf(CARGO_LOCK);
    let [egui, jiff, font] = text::LICENSES_OF_APP;
    for (name, source) in [("egui", egui[3]), ("eframe", egui[3]), ("jiff", jiff[3])] {
        let version = lock
            .split_once(&format!("name = \"{name}\"\nversion = \""))
            .and_then(|(_, rest)| rest.split_once('"'))
            .expect("鎖檔有這個套件")
            .0;
        assert!(source.contains(&format!("{name} {version}")), "{source}");
    }
    let license = lf(FONT_LICENSE);
    assert!(license.contains("licensed under the SIL Open Font License,\nVersion 1.1."));
    assert_eq!(font[2], "SIL Open Font License 1.1");
    let file = font[3].strip_prefix("crates/studio-app/").expect("路徑");
    assert!(Path::new(env!("CARGO_MANIFEST_DIR")).join(file).is_file());
}

/// `text.rs` 的每一句不是沿用就是登記過的新文字,兩邊都沒有多餘的。
#[test]
fn every_text_is_either_reused_or_registered_as_new() {
    let written: BTreeSet<String> = split(TEXT_RS).1.into_iter().collect();
    let tables = text::LICENSES_FROM_WEB.iter().chain(&NEW_LICENSES);
    let known: BTreeSet<String> = reused()
        .iter()
        .map(|(text, _, _)| *text)
        .chain(NEW)
        .chain(text::LICENSE_HEAD)
        .chain(tables.flatten().copied())
        .map(str::to_owned)
        .collect();
    assert_eq!(written, known);
}

#[test]
fn bundled_font_has_every_character_in_text_rs() {
    let harness = Harness::builder()
        .with_context_setup(ui::setup)
        .build_ui(|_ui| {});
    let id = FontId::new(14.0, FontFamily::Proportional);
    let lacking = |text: &str| -> Vec<char> {
        let missing = |f: &mut eframe::egui::epaint::FontsView<'_>| {
            text.chars().filter(|c| !f.has_glyph(&id, *c)).collect()
        };
        harness.ctx.fonts_mut(missing)
    };
    let all = split(TEXT_RS).1.concat();
    assert!(all.contains("免責說明與授權"));
    assert_eq!(lacking(&all), []);
    // 對照:字型真的沒有這些符號,所以要自己畫(代決 6)
    assert_eq!(lacking("✦⚙▸"), ['✦', '⚙', '▸']);
}

/// 文字只寫在 `text.rs`,上面的檢查才涵蓋得到全部;其他檔案的字串常值只能是 ASCII。
#[test]
fn other_files_do_not_contain_text_of_their_own() {
    for (name, source) in sources() {
        if name == "text.rs" {
            continue;
        }
        for literal in split(&source).1 {
            assert!(literal.is_ascii(), "{name} 的文字要移到 text.rs:{literal}");
        }
    }
}

#[test]
fn only_the_ui_module_uses_egui() {
    let uses = |code: &str| code.contains("egui") || code.contains("eframe");
    for (name, source) in sources() {
        let code = split(&source).0;
        if name.starts_with("ui/") {
            continue;
        }
        assert!(!uses(&code), "{name} 引用了 egui / eframe");
    }
    // 對照:檢查看得到真正的引用
    assert!(uses(&split(include_str!("../src/ui/mod.rs")).0));
    assert!(!uses(&split("//! `egui` 只出現在註解").0));
}

/// 只讀專案(代決 8):不呼叫寫入、清理與上鎖的函式,也不自己開檔;讀專案只在 `view.rs`,經 `project::read`。
/// 實際跑過之後檔案沒有變動,由 `readonly.rs` 檢查。
#[test]
fn sources_only_read_projects() {
    let forbidden = [
        "write::",
        "project::write",
        "cleanup",
        "ProjectLock",
        "project::lock",
        "safe_fs",
        "std::fs",
        "fs::",
        "File::",
        "OpenOptions",
        "set_var",
    ];
    for (name, source) in sources() {
        let code = split(&source).0;
        for word in forbidden {
            assert!(!code.contains(word), "{name} 有 {word}");
        }
        if name != "view.rs" {
            assert!(!code.contains("read::"), "{name} 直接讀專案");
        }
    }
}

/// 不開網址、不連線、不啟動其他程式(代決 9)。
#[test]
fn sources_do_not_open_urls_connections_or_processes() {
    let forbidden = [
        "open_url",
        "OpenUrl",
        "Hyperlink",
        "hyperlink(",
        "hyperlink_to",
        "webbrowser",
        "std::net",
        "TcpStream",
        "TcpListener",
        "UdpSocket",
        "process::Command",
        "Command::new",
    ];
    for (name, source) in sources() {
        let (code, literals) = split(&source);
        for word in forbidden {
            assert!(!code.contains(word), "{name} 有 {word}");
        }
        for literal in literals {
            assert!(!literal.contains("://"), "{name} 有網址:{literal}");
        }
    }
}
