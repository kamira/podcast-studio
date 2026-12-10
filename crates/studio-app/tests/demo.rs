//! 測試工具(CHG-20261207-04 T2 L2):`make_demo` 的專案可由 `project::read` 讀回、壞檔回錯誤、目錄已存在就拒絕;
//! `ime_check` 的畫面有七個步驟,而且每個字都有字形。
//!
//! 注音輸入由使用者在實機操作(代決 12)。這裡只送一般文字,不代表輸入法的測試結果。

use std::cell::RefCell;
use std::fs;
use std::path::{Path, PathBuf};

use eframe::egui::{Event, Key, accesskit::Role, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use ime_check::{ImeCheck, TARGET, make_demo};
use project::constants::MAX_SEGMENTS;
use project::{read, write};
use studio_app::ui;

#[allow(dead_code)] // 兩支工具的 main 在這裡用不到
#[path = "../examples/ime_check.rs"]
mod ime_check;

/// 測試用的暫存目錄,結束時移除。
struct Temp(PathBuf);

impl Temp {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!(
            "studio-app-demo-{name}-{}-{}",
            std::process::id(),
            project::ids::new_id()
        ));
        fs::create_dir(&dir).expect("建立暫存目錄");
        Self(dir)
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn names(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .expect("讀目錄")
        .map(|e| e.expect("目錄項").file_name().into_string().expect("檔名"))
        .collect();
    names.sort();
    names
}

#[test]
fn projects_can_be_read_back_and_the_broken_one_cannot() {
    let temp = Temp::new("read");
    let root = temp.0.join("新目錄");
    make_demo::write(&root).expect("產生合成專案");
    assert_eq!(names(&temp.0), ["新目錄"], "只寫到指定的目錄");
    assert_eq!(names(&root), ["projects"]);

    let mut listed: Vec<String> = read::list_projects(&root)
        .expect("專案清單")
        .into_iter()
        .map(|e| e.name)
        .collect();
    listed.sort();
    let mut want = [make_demo::SMALL, make_demo::LONG, make_demo::BROKEN];
    want.sort_unstable();
    assert_eq!(listed, want);

    let small = read::load(&root, make_demo::SMALL).expect("小專案");
    assert_eq!(small, make_demo::small_project());
    assert!(!small.images.is_empty());

    let long = read::load(&root, make_demo::LONG).expect("2000 片段專案");
    assert_eq!(long, make_demo::long_project());
    assert_eq!(long.segments.len(), MAX_SEGMENTS);
    assert_eq!(MAX_SEGMENTS, 2000);
    // 在匯出長度上限 3600 秒以內,之後量測匯出用得到
    let duration = timeline::layout(&long).duration;
    assert!((3000.0..=3600.0).contains(&duration), "{duration}");

    let error = read::load(&root, make_demo::BROKEN).expect_err("壞檔要回錯誤");
    assert!(!error.to_string().is_empty());
    assert_ne!(error.kind(), project::ErrorKind::NotFound, "{error}");
}

/// 合成專案的片段與文稿一致,和程式建立的專案一樣。
#[test]
fn scripts_split_into_the_same_segments() {
    for project in [make_demo::small_project(), make_demo::long_project()] {
        let pieces = project::text::split_segments(&project.script, &[]).expect("切分文稿");
        let want: Vec<(&str, &str)> = pieces
            .iter()
            .map(|p| (p.text.as_str(), p.brk.as_str()))
            .collect();
        let got: Vec<(&str, &str)> = project
            .segments
            .iter()
            .map(|s| (s.text.as_str(), s.brk.as_str()))
            .collect();
        assert_eq!(got, want);
        assert!(!got.is_empty());
        assert!(project.segments.iter().all(|s| s.audio.is_some()));
    }
}

#[test]
fn an_existing_directory_is_refused_and_left_alone() {
    let temp = Temp::new("exists");
    let empty = temp.0.join("空的");
    fs::create_dir(&empty).expect("建立目錄");
    let used = temp.0.join("有專案");
    fs::create_dir(&used).expect("建立目錄");
    write::create(
        &used,
        "原有專案",
        "原本的內容。",
        None,
        &project::ids::SystemClock,
    )
    .expect("原有專案");
    let file = temp.0.join("檔案");
    fs::write(&file, "原本的內容").expect("寫檔");

    for path in [&empty, &used, &file] {
        let error = make_demo::write(path).expect_err("已存在就拒絕");
        assert!(error.contains("已經存在"), "{error}");
    }
    assert!(names(&empty).is_empty());
    assert_eq!(names(&used.join("projects")), ["原有專案"]);
    assert_eq!(fs::read_to_string(&file).expect("讀檔"), "原本的內容");

    // 上一層不存在時也不代為建立
    assert!(make_demo::write(&temp.0.join("沒有").join("這一層")).is_err());
    assert!(!temp.0.join("沒有").exists());
}

/// `--media`(T5):音檔與圖片寫在網頁版讀的位置,長度與格式正確;專案檔不變,已存在就拒絕。
/// 這裡只寫小專案;長專案的 2000 個音檔由量測時實跑(CI 時間)。
#[test]
fn media_files_sit_where_the_web_version_reads_them() {
    let temp = Temp::new("media");
    let root = temp.0.join("新目錄");
    make_demo::write(&root).expect("產生合成專案");
    let small = make_demo::small_project();
    make_demo::write_media(&root, &small).expect("寫音檔與圖片");

    let dir = root.join("projects").join(make_demo::SMALL);
    let mut want_audio: Vec<String> = small
        .segments
        .iter()
        .map(|s| format!("{}.wav", s.audio.as_ref().expect("每句都有音檔").id))
        .collect();
    want_audio.sort();
    assert_eq!(names(&dir.join("audio")), want_audio);
    for segment in &small.segments {
        let audio = segment.audio.as_ref().expect("音檔");
        let bytes = fs::read(dir.join("audio").join(format!("{}.wav", audio.id))).expect("讀音檔");
        assert_eq!(&bytes[..4], b"RIFF");
        assert_eq!(&bytes[8..16], b"WAVEfmt ");
        let rate = u32::from_le_bytes(bytes[24..28].try_into().expect("4 位元組"));
        assert_eq!(rate, make_demo::SAMPLE_RATE);
        let data = u32::from_le_bytes(bytes[40..44].try_into().expect("4 位元組")) as usize;
        assert_eq!(bytes.len(), 44 + data);
        let seconds = audio.seconds.as_f64().expect("秒數");
        let samples = (seconds * f64::from(make_demo::SAMPLE_RATE)).round() as usize;
        assert_eq!(data, samples * 2, "{}", audio.id);
        assert!(bytes[44..].iter().any(|&b| b != 0), "不是全靜音");
    }

    let mut want_images: Vec<String> = small
        .assets
        .iter()
        .map(|a| format!("{}.{}", a.id, a.ext))
        .collect();
    want_images.sort();
    assert_eq!(names(&dir.join("assets")), want_images);
    for name in &want_images {
        let bytes = fs::read(dir.join("assets").join(name)).expect("讀圖片");
        assert_eq!(&bytes[..8], b"\x89PNG\r\n\x1a\n");
        assert_eq!(&bytes[12..16], b"IHDR");
        assert_eq!(&bytes[bytes.len() - 8..bytes.len() - 4], b"IEND");
    }

    // 專案檔與原本相同;再寫一次就拒絕,檔案不變
    assert_eq!(read::load(&root, make_demo::SMALL).expect("讀回"), small);
    let before = fs::read(dir.join("audio").join(&want_audio[0])).expect("讀音檔");
    assert!(make_demo::write_media(&root, &small).is_err());
    assert_eq!(
        fs::read(dir.join("audio").join(&want_audio[0])).expect("讀音檔"),
        before
    );
    // 專案目錄不存在時不代為建立
    let mut other = make_demo::small_project();
    other.name = "沒有這個專案".to_string();
    assert!(make_demo::write_media(&root, &other).is_err());
    assert!(!root.join("projects").join("沒有這個專案").exists());
}

/// PNG 的每個區塊 CRC 正確,不壓縮的 deflate 內容是預期的像素。
#[test]
fn png_chunks_and_pixels_are_valid() {
    fn crc32(data: &[u8]) -> u32 {
        let mut crc = 0xFFFF_FFFFu32;
        for &b in data {
            crc ^= u32::from(b);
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
    let png = make_demo::png_bytes(300, 250, [10, 20, 30]);
    let mut at = 8;
    let mut idat = Vec::new();
    let mut kinds = Vec::new();
    while at < png.len() {
        let len = u32::from_be_bytes(png[at..at + 4].try_into().expect("長度")) as usize;
        let body = &png[at + 4..at + 8 + len];
        let crc = u32::from_be_bytes(png[at + 8 + len..at + 12 + len].try_into().expect("CRC"));
        assert_eq!(crc32(body), crc);
        kinds.push(String::from_utf8(body[..4].to_vec()).expect("區塊名稱"));
        if &body[..4] == b"IDAT" {
            idat.extend_from_slice(&body[4..]);
        }
        at += 12 + len;
    }
    assert_eq!(kinds, ["IHDR", "IDAT", "IEND"]);
    // zlib 標頭之後是不壓縮的區塊:1 位元組旗標、2 位元組長度、2 位元組長度的補數
    let mut raw = Vec::new();
    let mut i = 2;
    loop {
        let last = idat[i] & 1 == 1;
        let len = usize::from(u16::from_le_bytes([idat[i + 1], idat[i + 2]]));
        assert_eq!(
            u16::from_le_bytes([idat[i + 3], idat[i + 4]]),
            !(len as u16)
        );
        raw.extend_from_slice(&idat[i + 5..i + 5 + len]);
        i += 5 + len;
        if last {
            break;
        }
    }
    assert_eq!(idat.len(), i + 4, "最後是 4 位元組的 Adler-32");
    let row = 1 + 300 * 3;
    assert_eq!(raw.len(), row * 250);
    assert!(
        raw.chunks(row)
            .all(|r| r[0] == 0 && r[1..].chunks(3).all(|p| p == [10, 20, 30]))
    );
    let (mut a, mut b) = (1u32, 0u32);
    for &byte in &raw {
        a = (a + u32::from(byte)) % 65_521;
        b = (b + a) % 65_521;
    }
    assert_eq!(idat[i..], ((b << 16) | a).to_be_bytes());
}

/// `Harness` 遇到沒有字形的字元會 panic,所以這項也檢查畫面上每個字都有字形。
#[test]
fn ime_check_window_explains_seven_steps_and_compares_both_fields() {
    let app = RefCell::new(ImeCheck::default());
    let mut harness = Harness::builder()
        .with_size(vec2(ime_check::SIZE[0], ime_check::SIZE[1]))
        .with_context_setup(ui::setup)
        .build_ui(|ui| app.borrow_mut().show(ui));
    harness.run();
    assert_eq!(ime_check::STEPS.len(), 7);
    for (i, (todo, expect)) in ime_check::STEPS.iter().enumerate() {
        harness.get_by_label(&format!("{}. {todo}", i + 1));
        harness.get_by_label(&format!("應該看到:{expect}"));
    }
    harness.get_by_label_contains(TARGET);
    harness.get_by_label("字幕");
    assert_eq!(harness.get_all_by_label("文字不同").count(), 2);

    for (role, matched) in [(Role::TextInput, 1), (Role::MultilineTextInput, 2)] {
        harness.get_by_role(role).click();
        harness.run();
        harness.event(Event::Text(TARGET.to_owned()));
        harness.run();
        assert_eq!(harness.get_all_by_label("文字相符").count(), matched);
    }
    // 多出來的換行看得見,而且不算相符
    harness.key_press(Key::Enter);
    harness.run();
    harness.get_by_label(&format!("目前內容:「{TARGET}(換行)」,共 9 個字"));
    assert_eq!(harness.get_all_by_label("文字不同").count(), 1);
}
