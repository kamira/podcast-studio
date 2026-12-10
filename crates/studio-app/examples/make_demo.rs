//! 產生合成專案的測試工具(CHG-20261207-04 T2),供測試、看畫面、量測與驗收使用;不在產品執行檔內。
//!
//! ```text
//! cargo run --release --locked --offline -p studio-app --example make_demo -- <新目錄>
//! ```
//!
//! 在 `<新目錄>/projects/` 寫三個專案:示範專案(小)、長專案(2000 個片段)、壞檔專案(專案檔只有前半)。
//! 只寫到指定的新目錄:目錄已經存在,或上一層不存在,就拒絕。內容全部在程式裡產生,不讀任何既有專案。
//! 只有專案檔,沒有音檔與圖片檔;新視窗不讀它們。
#![forbid(unsafe_code)]

use std::env;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;
use std::process::ExitCode;

use project::Project;
use project::constants::{MAX_SEGMENTS, PROJECT_FILE, PROJECTS_NAME};
use project::ids::SystemClock;
use project::model::{Asset, Audio, Image, Segment};
use project::pystr::char_len;
use project::text::split_segments;

pub const SMALL: &str = "示範專案";
pub const LONG: &str = "長專案";
pub const BROKEN: &str = "壞檔專案";

const SMALL_SCRIPT: &str = "大家好,歡迎收聽今天的節目。這是一個合成的示範專案。\n\
    第二段從這裡開始,用來看看段落之間的停頓。每一句都有自己的編號!\n\
    這一句比較長,文字超過方塊寬度的時候,後面會用刪節號代替,把時間軸放大就看得到更多字。\n\
    節目到這裡結束,謝謝收聽。";

/// 依文稿切出片段,每段給一個假的音檔長度(毫秒)與合成鍵(有鍵的是合成的片段,沒有的是自錄的)。
/// 識別碼固定,每次產生的內容都相同。
fn synthetic(name: &str, script: String, audio_ms: impl Fn(&str) -> usize) -> Project {
    let pieces = split_segments(&script, &[]).expect("合成文稿符合專案上限");
    let mut project = Project::new(name);
    project.segments = pieces
        .into_iter()
        .enumerate()
        .map(|(i, piece)| {
            let ms = audio_ms(&piece.text);
            let mut segment = Segment::new(format!("5e{i:06x}"), piece.text);
            segment.brk = piece.brk;
            segment.audio = Some(Audio {
                id: format!("a0{i:06x}"),
                seconds: format!("{}.{:03}", ms / 1000, ms % 1000)
                    .parse()
                    .expect("合法的數字"),
                key: Some(format!("{i:064x}")),
            });
            segment
        })
        .collect();
    project.script = script;
    project
}

/// 加上圖片;每張從指定的秒數開始,到下一張或節目結束為止。
fn add_images(project: &mut Project, images: &[(&str, f64)]) {
    for (i, (label, start)) in images.iter().enumerate() {
        let asset = format!("c0{i:06x}");
        project.assets.push(Asset {
            id: asset.clone(),
            kind: "image".to_string(),
            ext: "png".to_string(),
            bytes: 1024,
            label: Some(Some((*label).to_string())),
        });
        project.images.push(Image {
            id: format!("d0{i:06x}"),
            asset,
            start: *start,
            end: images.get(i + 1).map(|next| next.1),
        });
    }
}

/// 小專案:幾段文稿、兩張圖片,第二句是自錄的。
pub fn small_project() -> Project {
    let mut project = synthetic(SMALL, SMALL_SCRIPT.to_string(), |text| char_len(text) * 220);
    if let Some(audio) = &mut project.segments[1].audio {
        audio.key = None;
    }
    add_images(&mut project, &[("封面.png", 0.0), ("第二段.png", 8.0)]);
    project
}

/// 片段數到上限(2000)的專案,總長在匯出上限 3600 秒以內。
pub fn long_project() -> Project {
    let script: String = (1..=MAX_SEGMENTS)
        .map(|n| format!("這是第{n}句,合成的測試文字。"))
        .collect();
    let mut project = synthetic(LONG, script, |_| 1400);
    add_images(
        &mut project,
        &[
            ("封面.png", 0.0),
            ("中段.png", 1200.0),
            ("片尾.png", 3000.0),
        ],
    );
    project
}

/// 建立 `root` 並寫入三個專案。
///
/// # Errors
/// `root` 已經存在、上一層不存在或寫入失敗時回說明;已經存在時不動它。
pub fn write(root: &Path) -> Result<(), String> {
    fs::create_dir(root).map_err(|e| match e.kind() {
        ErrorKind::AlreadyExists => {
            format!("「{}」已經存在,請指定新的目錄", root.display())
        }
        _ => format!("無法建立「{}」:{e}", root.display()),
    })?;
    for project in [small_project(), long_project()] {
        project::write::save(root, &project, &SystemClock)
            .map_err(|e| format!("無法寫入「{}」:{e}", project.name))?;
    }
    write_broken(root).map_err(|e| format!("無法寫入「{BROKEN}」:{e}"))
}

/// 只有前半的專案檔,像是寫到一半就中斷。
fn write_broken(root: &Path) -> Result<(), String> {
    let mut project = small_project();
    project.name = BROKEN.to_string();
    let bytes = project.dump_bytes().map_err(|e| e.to_string())?;
    let dir = root.join(PROJECTS_NAME).join(BROKEN);
    fs::create_dir(&dir).map_err(|e| e.to_string())?;
    fs::write(dir.join(PROJECT_FILE), &bytes[..bytes.len() / 2]).map_err(|e| e.to_string())
}

fn main() -> ExitCode {
    let mut args = env::args_os().skip(1);
    let (Some(root), None) = (args.next(), args.next()) else {
        eprintln!("用法:make_demo <新目錄>");
        return ExitCode::from(2);
    };
    let root = Path::new(&root);
    match write(root) {
        Ok(()) => {
            println!(
                "已在「{}」產生 {SMALL}、{LONG}、{BROKEN}",
                root.join(PROJECTS_NAME).display()
            );
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}
