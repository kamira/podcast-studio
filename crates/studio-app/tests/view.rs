//! 檢視模型(CHG-20261207-04 T4 L1):清單排序、日期與時間格式、沒有音檔的片段、沒有圖片、沒有句子。

use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use jiff::tz::{TimeZone, offset};
use project::Project;
use project::ids::SystemClock;
use project::model::Segment;
use studio_app::track::Kind;
use studio_app::view::{self, ProjectView};
use studio_app::{state::State, timefmt};

/// 2026-12-07 02:30:59 UTC。
const TIME: u64 = 1_796_610_659;

fn at(seconds: u64) -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(seconds)
}

#[test]
fn time_is_month_day_hour_and_minute_in_the_given_zone() {
    let zone = |hours: i8| TimeZone::fixed(offset(hours));
    let show = |time: SystemTime, hours: i8| timefmt::in_zone(time, zone(hours));
    assert_eq!(show(at(TIME), 8).as_deref(), Some("12/07 10:30"));
    assert_eq!(show(at(TIME), 0).as_deref(), Some("12/07 02:30"));
    // 跨日、跨年、個位數補零、秒數不進位
    assert_eq!(show(at(TIME), -5).as_deref(), Some("12/06 21:30"));
    assert_eq!(show(at(0), 8).as_deref(), Some("01/01 08:00"));
    assert_eq!(show(at(0), -1).as_deref(), Some("12/31 23:00"));
    let before_epoch = UNIX_EPOCH - Duration::from_secs(60);
    assert_eq!(show(before_epoch, 0).as_deref(), Some("12/31 23:59"));
    // 超出範圍時沒有文字,不 panic(Windows 的 `SystemTime` 放不下這麼大的值)
    if let Some(far) = UNIX_EPOCH.checked_add(Duration::from_secs(1 << 50)) {
        assert_eq!(show(far, 0), None);
    }
}

/// 用的是這台電腦的時區。CI 機器的時區是 UTC,分不出「本地」與「UTC」,所以另外以指定時區的子程序執行。
#[test]
fn list_time_uses_the_zone_of_this_computer() {
    let output = Command::new(std::env::current_exe().expect("測試執行檔"))
        .args(["--ignored", "--exact", "print_local_time", "--nocapture"])
        .env("TZ", "CST-8")
        .output()
        .expect("執行子程序");
    let stdout = String::from_utf8(output.stdout).expect("UTF-8");
    assert!(stdout.contains("本地時間=12/07 10:30;"), "{stdout}");
}

#[test]
#[ignore = "由 list_time_uses_the_zone_of_this_computer 以子程序執行"]
fn print_local_time() {
    println!("本地時間={};", timefmt::local(at(TIME)).unwrap_or_default());
}

/// 測試用的資料目錄,結束時移除。
struct Root(PathBuf);

impl Root {
    fn new() -> Self {
        let name = format!(
            "studio-app-view-{}-{}",
            std::process::id(),
            project::ids::new_id()
        );
        let dir = std::env::temp_dir().join(name);
        fs::create_dir(&dir).expect("建立暫存目錄");
        Self(dir)
    }

    fn add(&self, name: &str, updated: u64) {
        project::write::create(&self.0, name, "一句話。", None, &SystemClock).expect("建立專案");
        let path = self.0.join("projects").join(name).join("project.json");
        let file = fs::File::options().write(true).open(path).expect("開檔");
        file.set_modified(at(updated)).expect("改時間");
    }
}

impl Drop for Root {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn newest_project_comes_first_and_is_the_recent_one() {
    let root = Root::new();
    for (name, updated) in [("甲", TIME), ("乙", TIME + 60), ("丙", TIME - 60)] {
        root.add(name, updated);
    }
    let list = view::list(&root.0).expect("清單");
    let names: Vec<&str> = list.iter().map(|e| e.name.as_str()).collect();
    assert_eq!(names, ["乙", "甲", "丙"]);
    assert_eq!(list[1].updated, timefmt::local(at(TIME)));
    assert!(list[1].updated.is_some());

    let state = State::new(root.0.clone());
    assert_eq!(state.recent().map(|e| e.name.as_str()), Some("乙"));
    assert_eq!(State::new(root.0.join("沒有")).recent(), None);
}

#[test]
fn opening_returns_the_project_or_the_reason() {
    let root = Root::new();
    root.add("甲", TIME);
    let opened = view::open(&root.0, "甲").expect("開啟");
    assert_eq!(
        (opened.name.as_str(), opened.script.as_str()),
        ("甲", "一句話。")
    );
    // 剛建立的專案沒有音檔:片段標「未合成」,沒有字幕與圖片
    let voice = opened.tracks.voice.blocks();
    assert_eq!(voice.len(), 1);
    assert_eq!(
        (voice[0].text.as_str(), voice[0].kind),
        ("#1 未合成", Kind::Pending)
    );
    assert!(opened.tracks.cues.blocks().is_empty());
    assert!(opened.tracks.images.blocks().is_empty());

    let missing = view::open(&root.0, "乙").expect_err("沒有這個專案");
    assert_eq!(missing, "找不到這個專案");
}

#[test]
fn a_project_without_segments_has_empty_lanes() {
    let view = ProjectView::new(Project::new("空的"));
    assert_eq!((view.name.as_str(), view.script.as_str()), ("空的", ""));
    assert!(view.tracks.voice.blocks().is_empty());
    assert_eq!(view.tracks.duration(), 0.0);

    // 有文稿、沒有句子(文稿還沒存成句子)也照樣顯示文稿
    let mut project = Project::new("文稿");
    project.script = "第一行\n第二行".to_owned();
    assert_eq!(ProjectView::new(project.clone()).script, "第一行\n第二行");
    project.segments = vec![Segment::new("5e000001", "第一行")];
    let voice = ProjectView::new(project).tracks.voice;
    assert_eq!(voice.blocks()[0].text, "#1 未合成");
}
