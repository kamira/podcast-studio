//! 產生合成專案的測試工具(CHG-20261207-04 T2),供測試、看畫面、量測與驗收使用;不在產品執行檔內。
//!
//! ```text
//! cargo run --release --locked --offline -p studio-app --example make_demo -- [--media] <新目錄>
//! ```
//!
//! 在 `<新目錄>/projects/` 寫三個專案:示範專案(小)、長專案(2000 個片段)、壞檔專案(專案檔只有前半)。
//! 只寫到指定的新目錄:目錄已經存在,或上一層不存在,就拒絕。內容全部在程式裡產生,不讀任何既有專案。
//! 預設只有專案檔,沒有音檔與圖片檔;新視窗不讀它們。加 `--media` 時另外替示範專案與長專案寫出合成的
//! 音檔與圖片檔(T5:量網頁版匯出用,見 [`write_media`]);專案檔的內容不變。
#![forbid(unsafe_code)]

use std::env;
use std::fs;
use std::io::{ErrorKind, Write};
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

/// 合成音檔的取樣率(單聲道 16 位元 PCM)。
pub const SAMPLE_RATE: u32 = 16_000;

/// 替 `project` 寫出合成的音檔與圖片檔(T5:網頁版匯出要讀它們),專案檔不動。
///
/// 位置與網頁版相同:`projects/<名稱>/audio/<音檔 id>.wav`(長度等於專案記的秒數)、
/// `projects/<名稱>/assets/<素材 id>.<副檔名>`(一張單色 PNG)。專案目錄要已經存在;檔案已存在就拒絕,不覆寫。
///
/// # Errors
/// 專案目錄不存在、檔案已存在或寫入失敗時回說明。
pub fn write_media(root: &Path, project: &Project) -> Result<(), String> {
    let dir = root.join(PROJECTS_NAME).join(&project.name);
    if !dir.is_dir() {
        return Err(format!("「{}」不存在,請先寫入專案", dir.display()));
    }
    let audio_dir = sub_dir(&dir, "audio")?;
    for segment in &project.segments {
        let Some(audio) = &segment.audio else {
            continue;
        };
        let seconds = audio.seconds.as_f64().ok_or("音檔秒數不是數字")?;
        // 合成資料的秒數都是正的、不超過 3600,轉成取樣數不會溢位
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let samples = (seconds * f64::from(SAMPLE_RATE)).round() as usize;
        create_new(
            &audio_dir.join(format!("{}.wav", audio.id)),
            &wav_bytes(samples),
        )?;
    }
    let assets_dir = sub_dir(&dir, "assets")?;
    for (i, asset) in project.assets.iter().enumerate() {
        // 每張圖一個顏色,看預覽或影片時分得出來
        let shade = u8::try_from(i * 60 % 200).unwrap_or(0);
        let png = png_bytes(320, 180, [40 + shade, 90, 160 - shade / 2]);
        create_new(
            &assets_dir.join(format!("{}.{}", asset.id, asset.ext)),
            &png,
        )?;
    }
    Ok(())
}

/// 專案目錄下的子目錄;已存在就沿用(專案檔寫入時可能已建立)。
fn sub_dir(dir: &Path, name: &str) -> Result<std::path::PathBuf, String> {
    let sub = dir.join(name);
    match fs::create_dir(&sub) {
        Ok(()) => Ok(sub),
        Err(e) if e.kind() == ErrorKind::AlreadyExists && sub.is_dir() => Ok(sub),
        Err(e) => Err(format!("無法建立「{}」:{e}", sub.display())),
    }
}

/// 寫新檔;已存在就拒絕,不覆寫。
fn create_new(path: &Path, bytes: &[u8]) -> Result<(), String> {
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|e| format!("無法寫入「{}」:{e}", path.display()))?;
    file.write_all(bytes)
        .map_err(|e| format!("無法寫入「{}」:{e}", path.display()))
}

/// 單聲道 16 位元 PCM 的 WAV:`samples` 個取樣的 220 Hz 正弦波。
pub fn wav_bytes(samples: usize) -> Vec<u8> {
    let data = u32::try_from(samples * 2).unwrap_or(u32::MAX - 36);
    let mut out = Vec::with_capacity(44 + samples * 2);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes()); // PCM
    out.extend_from_slice(&1u16.to_le_bytes()); // 單聲道
    out.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    out.extend_from_slice(&(SAMPLE_RATE * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data.to_le_bytes());
    for n in 0..samples {
        #[allow(clippy::cast_precision_loss)]
        let t = n as f64 / f64::from(SAMPLE_RATE);
        // 振幅約 -12 dB;值域在 i16 之內
        #[allow(clippy::cast_possible_truncation)]
        let v = ((2.0 * std::f64::consts::PI * 220.0 * t).sin() * 8000.0).round() as i16;
        out.extend_from_slice(&v.to_le_bytes());
    }
    out
}

/// `width`×`height` 的單色 RGB PNG(不壓縮的 deflate 區塊)。
pub fn png_bytes(width: u32, height: u32, rgb: [u8; 3]) -> Vec<u8> {
    let mut row = vec![0u8]; // 每列開頭的濾波方式:0(不濾波)
    for _ in 0..width {
        row.extend_from_slice(&rgb);
    }
    let raw: Vec<u8> = (0..height).flat_map(|_| row.iter().copied()).collect();

    // zlib:標頭、不壓縮的 deflate 區塊(每塊最多 65535 位元組)、Adler-32
    let mut zlib = vec![0x78, 0x01];
    let blocks: Vec<&[u8]> = raw.chunks(usize::from(u16::MAX)).collect();
    for (i, block) in blocks.iter().enumerate() {
        zlib.push(u8::from(i + 1 == blocks.len()));
        let len = u16::try_from(block.len()).unwrap_or(u16::MAX);
        zlib.extend_from_slice(&len.to_le_bytes());
        zlib.extend_from_slice(&(!len).to_le_bytes());
        zlib.extend_from_slice(block);
    }
    let (mut a, mut b) = (1u32, 0u32);
    for &byte in &raw {
        a = (a + u32::from(byte)) % 65_521;
        b = (b + a) % 65_521;
    }
    zlib.extend_from_slice(&((b << 16) | a).to_be_bytes());

    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&width.to_be_bytes());
    ihdr.extend_from_slice(&height.to_be_bytes());
    ihdr.extend_from_slice(&[8, 2, 0, 0, 0]); // 8 位元、RGB、預設壓縮、預設濾波、不交錯

    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    for (kind, body) in [(b"IHDR", ihdr), (b"IDAT", zlib), (b"IEND", Vec::new())] {
        let len = u32::try_from(body.len()).unwrap_or(u32::MAX);
        out.extend_from_slice(&len.to_be_bytes());
        let start = out.len();
        out.extend_from_slice(kind);
        out.extend_from_slice(&body);
        let crc = crc32(&out[start..]);
        out.extend_from_slice(&crc.to_be_bytes());
    }
    out
}

fn crc32(data: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &byte in data {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            crc = if crc & 1 == 1 {
                (crc >> 1) ^ 0xEDB8_8320
            } else {
                crc >> 1
            };
        }
    }
    !crc
}

fn main() -> ExitCode {
    let mut args: Vec<_> = env::args_os().skip(1).collect();
    let media = args.first().is_some_and(|a| a == "--media");
    if media {
        args.remove(0);
    }
    let [root] = args.as_slice() else {
        eprintln!("用法:make_demo [--media] <新目錄>");
        return ExitCode::from(2);
    };
    let root = Path::new(root);
    let written = write(root).and_then(|()| {
        if media {
            for project in [small_project(), long_project()] {
                write_media(root, &project)?;
            }
        }
        Ok(())
    });
    match written {
        Ok(()) => {
            println!(
                "已在「{}」產生 {SMALL}、{LONG}、{BROKEN}{}",
                root.join(PROJECTS_NAME).display(),
                if media { "(含音檔與圖片)" } else { "" }
            );
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("{message}");
            ExitCode::FAILURE
        }
    }
}
