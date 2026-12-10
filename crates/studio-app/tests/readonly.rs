//! 唯讀開啟專案(CHG-20261207-04 T4 L2、L3):清單、文稿與時間軸、打不開的專案,以及使用者的檔案前後完全相同。
//!
//! 對應 `features/app_shell.feature`「查看專案」「專案打不開」「不動使用者檔案」。全部用 `make_demo` 的合成專案,
//! 以無螢幕的視窗操作;初始化與畫面和正式程式相同([`ui::setup`]、[`App`])。

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use eframe::egui::{
    Color32, Event, Key, MissingGlyphPolicy, Modifiers, MouseWheelSource, MouseWheelUnit, Pos2,
    Shape, TouchPhase, Vec2, accesskit::Role, vec2,
};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use project::ids::SystemClock;
use project::sha256::hex_digest;
use studio_app::state::{Page, State};
use studio_app::ui::{self, App};

#[allow(dead_code)] // 這裡不用命令列的部分
#[path = "../examples/make_demo.rs"]
mod make_demo;
use make_demo::{BROKEN, LONG, SMALL};

const NOTICE: &str = "這個版本只能查看專案,不能修改。";

type Window = Harness<'static, App>;

/// 測試用的暫存目錄,結束時移除。
struct Temp(PathBuf);

impl Temp {
    fn new() -> Self {
        let name = format!(
            "studio-app-readonly-{}-{}",
            std::process::id(),
            project::ids::new_id()
        );
        let dir = std::env::temp_dir().join(name);
        fs::create_dir(&dir).expect("建立暫存目錄");
        Self(dir)
    }

    /// 裝有三個合成專案的資料目錄。
    fn with_demo() -> (Self, PathBuf) {
        let temp = Self::new();
        let root = temp.0.join("資料");
        make_demo::write(&root).expect("產生合成專案");
        (temp, root)
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn window_sized(root: &Path, size: Vec2) -> Window {
    let mut window = Harness::builder()
        .with_size(size)
        .with_max_steps(60) // 滾輪會分成好幾格慢慢捲
        .with_context_setup(ui::setup)
        .build_ui_state(
            |ui, app: &mut App| app.show(ui),
            App::new(State::new(root.to_path_buf())),
        );
    window.run();
    window
}

fn window(root: &Path) -> Window {
    window_sized(root, Vec2::from(ui::SIZE))
}

fn click(window: &mut Window, name: &str) {
    window.get_by_label(name).click();
    window.run();
}

/// 從首頁到專案清單,再開啟專案。
fn open(window: &mut Window, name: &str) {
    if window.query_by_label("← 首頁").is_some() {
        click(window, "← 首頁");
    }
    click(window, "完整模式");
    window.get_by_role_and_label(Role::Link, name).click();
    window.run();
}

fn opened(window: &Window) -> Option<&str> {
    let project = window.state().state.project.as_ref();
    project.map(|p| p.name.as_str())
}

/// 滑鼠停在 `at` 轉滾輪。
fn wheel_at(window: &mut Window, at: Pos2, delta: Vec2, modifiers: Modifiers) {
    window.hover_at(at);
    window.event(Event::MouseWheel {
        unit: MouseWheelUnit::Point,
        delta,
        phase: TouchPhase::Move,
        source: MouseWheelSource::Unknown,
        modifiers,
    });
    window.run();
}

/// 滑鼠停在文稿框裡轉滾輪。
fn wheel_on_script(window: &mut Window, y: f32) {
    let at = window.get_by_label("文稿").rect().left_bottom() + vec2(60.0, 40.0);
    wheel_at(window, at, vec2(0.0, y), Modifiers::NONE);
}

/// 滑鼠停在語音軌上轉滾輪。
fn wheel_on_timeline(window: &mut Window, delta: Vec2) {
    let at = window.get_by_label("語音").rect().right_center() + vec2(200.0, 0.0);
    wheel_at(window, at, delta, Modifiers::NONE);
}

/// 這一格畫出的文字(時間軸的方塊不是元件,只能從畫面取得)。
fn painted(window: &Window) -> Vec<String> {
    fn collect(shape: &Shape, out: &mut Vec<String>) {
        match shape {
            Shape::Vec(shapes) => shapes.iter().for_each(|s| collect(s, out)),
            Shape::Text(text) => out.push(text.galley.job.text.clone()),
            _ => {}
        }
    }
    let mut out = Vec::new();
    for clipped in &window.output().shapes {
        collect(&clipped.shape, &mut out);
    }
    out
}

/// 一個檔案或目錄:種類、大小、修改時間、檔案內容的 SHA-256。
#[derive(Debug, PartialEq)]
struct Item {
    dir: bool,
    len: u64,
    modified: SystemTime,
    sha256: String,
}

/// 整棵目錄(含 `root` 自己、空目錄與 `.lock`)的現況。
fn snapshot(root: &Path) -> BTreeMap<PathBuf, Item> {
    fn walk(path: &Path, out: &mut BTreeMap<PathBuf, Item>) {
        let meta = fs::symlink_metadata(path).expect("中繼資料");
        let sha256 = if meta.is_file() {
            hex_digest(&fs::read(path).expect("讀檔"))
        } else {
            String::new()
        };
        let item = Item {
            dir: meta.is_dir(),
            len: meta.len(),
            modified: meta.modified().expect("修改時間"),
            sha256,
        };
        out.insert(path.to_path_buf(), item);
        if meta.is_dir() {
            for entry in fs::read_dir(path).expect("讀目錄") {
                walk(&entry.expect("目錄項").path(), out);
            }
        }
    }
    let mut out = BTreeMap::new();
    walk(root, &mut out);
    out
}

/// 場景「查看專案」。
#[test]
fn a_project_shows_its_script_and_three_lanes() {
    let (_temp, root) = Temp::with_demo();
    let mut window = window(&root);
    click(&mut window, "完整模式");
    window.get_by_label("選擇專案");
    assert!(window.query_by_label(NOTICE).is_none(), "清單頁沒有這一句");
    for name in [SMALL, LONG, BROKEN] {
        window.get_by_role_and_label(Role::Link, name);
    }
    click(&mut window, SMALL);
    assert_eq!(window.state().state.page, Page::Full);
    assert_eq!(opened(&window), Some(SMALL));
    window.get_by_label(NOTICE);
    window.get_by_label(&format!("專案:{SMALL}"));
    window.get_by_label("文稿");
    window.get_by_label(&make_demo::small_project().script);
    for label in ["時間軸", "縮放", "字幕", "語音", "畫面"] {
        window.get_by_label(label);
    }
    let texts = painted(&window);
    for block in [
        "大家好",
        "#1 大家好,歡迎收聽今天的節目。",
        "封面.png",
        "00:05",
    ] {
        assert!(
            texts.iter().any(|t| t.starts_with(block)),
            "{block} {texts:?}"
        );
    }
    // 只能看:沒有輸入框;按鈕只有設定與縮放
    for role in [Role::TextInput, Role::MultilineTextInput] {
        assert!(window.query_by_role(role).is_none());
    }
    assert_eq!(window.get_all_by_role(Role::Button).count(), 3);
    click(&mut window, "← 首頁");
    assert_eq!(opened(&window), None, "離開後關掉專案");
}

/// 場景「專案打不開」:留在清單並顯示原因;之後仍可開其他專案。
#[test]
fn a_broken_project_stays_on_the_list_with_the_reason() {
    let (_temp, root) = Temp::with_demo();
    let reason = project::read::load(&root, BROKEN)
        .expect_err("壞檔")
        .to_string();
    let mut window = window(&root);
    open(&mut window, BROKEN);
    assert_eq!(window.state().state.page, Page::Full);
    assert_eq!(opened(&window), None);
    let message = format!("無法開啟專案「{BROKEN}」:{reason}");
    window.get_by_label(&message);
    window.get_by_label("選擇專案");
    window.get_by_role_and_label(Role::Link, BROKEN);

    click(&mut window, SMALL);
    assert_eq!(opened(&window), Some(SMALL));
    assert!(window.query_by_label(&message).is_none());
    // 重新進入清單時,舊的錯誤不再顯示
    open(&mut window, BROKEN);
    window.get_by_label(&message);
    click(&mut window, "← 首頁");
    click(&mut window, "完整模式");
    assert!(window.query_by_label(&message).is_none());
}

/// 場景「不動使用者檔案」:以各種方式開啟每個專案、捲動、縮放,前後快照完全相同。
#[test]
fn opening_every_project_leaves_the_data_untouched() {
    let (_temp, root) = Temp::with_demo();
    let projects = root.join("projects");
    // 平常會有的其他東西:鎖檔、空目錄、寫到一半的暫存檔、版本、不是專案的目錄
    fs::write(projects.join(SMALL).join(".lock"), "").expect("鎖檔");
    for dir in ["audio", "tmp", "history"] {
        let dir = projects.join(SMALL).join(dir);
        if !dir.exists() {
            fs::create_dir(dir).expect("子目錄");
        }
    }
    fs::write(projects.join(SMALL).join("tmp").join("half.json"), "{").expect("暫存檔");
    fs::create_dir(projects.join("空目錄")).expect("空目錄");
    let before = snapshot(&root);
    assert!(before.len() > 10, "{}", before.len());

    let mut window = window(&root);
    click(&mut window, "以完整模式開啟");
    for name in [SMALL, LONG, BROKEN] {
        open(&mut window, name);
        assert_eq!(opened(&window), (name != BROKEN).then_some(name));
        if name != BROKEN {
            click(&mut window, "＋");
            wheel_on_timeline(&mut window, vec2(-300.0, 0.0));
            click(&mut window, "設定");
        }
    }
    drop(window);
    assert_eq!(snapshot(&root), before);

    // 對照:快照看得出新增的空目錄,以及大小相同的改寫
    let empty = projects.join("新目錄");
    fs::create_dir(&empty).expect("新目錄");
    assert_ne!(snapshot(&root), before);
    fs::remove_dir(&empty).expect("移除");
    let before = snapshot(&root);
    fs::write(projects.join(SMALL).join("tmp").join("half.json"), "[").expect("改寫");
    assert_ne!(snapshot(&root), before);
}

/// 資料目錄或 `projects/` 不存在:空清單,而且不建立。
#[test]
fn a_missing_projects_directory_is_an_empty_list_and_is_not_created() {
    let temp = Temp::new();
    let empty = temp.0.join("空的");
    fs::create_dir(&empty).expect("建立目錄");
    for root in [empty.clone(), temp.0.join("沒有這個目錄")] {
        let mut window = window(&root);
        assert!(window.query_by_label_contains("最近的專案").is_none());
        click(&mut window, "完整模式");
        window.get_by_label("選擇專案");
        window.get_by_label("還沒有專案,請先用網頁版建立。");
        // 沒有專案時,清單的白底區塊仍是整個寬度,不縮成文字的寬度
        let white = window.output().shapes.iter().any(|c| match &c.shape {
            Shape::Rect(r) => r.fill == Color32::WHITE && (630.0..=650.0).contains(&r.rect.width()),
            _ => false,
        });
        assert!(white);
    }
    let left: Vec<PathBuf> = snapshot(&temp.0).into_keys().collect();
    assert_eq!(left, [temp.0.clone(), empty]);
}

/// 清單讀不到時寫明原因;首頁當作沒有專案(與網頁版相同)。
#[test]
fn an_unreadable_list_is_explained() {
    let temp = Temp::new();
    fs::write(temp.0.join("projects"), "不是目錄").expect("寫檔");
    let reason = project::read::list_projects(&temp.0).expect_err("讀不到");
    let mut window = window(&temp.0);
    assert!(window.query_by_label_contains("最近的專案").is_none());
    click(&mut window, "完整模式");
    window.get_by_label(&format!("無法取得專案清單:{reason}"));
    assert!(window.query_by_label_contains("還沒有專案").is_none());
}

/// 首頁「以完整模式開啟」直接打開最近的專案;其間被刪掉時,到清單並顯示原因。
#[test]
fn the_home_page_opens_the_recent_project_directly() {
    let temp = Temp::new();
    for name in ["舊的", "新的"] {
        project::write::create(&temp.0, name, "一句話。", None, &SystemClock).expect("建立專案");
    }
    let file = |name: &str| temp.0.join("projects").join(name).join("project.json");
    let newest = fs::metadata(file("新的")).and_then(|m| m.modified());
    let older = newest.expect("時間") - std::time::Duration::from_secs(3600);
    let old = fs::File::options().write(true).open(file("舊的"));
    old.and_then(|f| f.set_modified(older)).expect("改時間");

    let mut window = window(&temp.0);
    window.get_by_label_contains("最近的專案: 新的(");
    click(&mut window, "以完整模式開啟");
    assert_eq!(window.state().state.page, Page::Full);
    assert_eq!(opened(&window), Some("新的"));
    window.get_by_label("專案:新的");
    window.get_by_label("一句話。");

    click(&mut window, "← 首頁");
    fs::remove_dir_all(temp.0.join("projects").join("新的")).expect("刪除專案");
    click(&mut window, "以完整模式開啟");
    window.get_by_label("無法開啟專案「新的」:找不到這個專案");
    window.get_by_role_and_label(Role::Link, "舊的");
    assert!(window.query_by_role_and_label(Role::Link, "新的").is_none());
}

/// 每次進入首頁與清單都重新讀取:網頁版剛建立的專案看得到。
#[test]
fn the_list_is_read_again_on_every_visit() {
    let temp = Temp::new();
    let mut window = window(&temp.0);
    let create = |name: &str| {
        project::write::create(&temp.0, name, "一句話。", None, &SystemClock).expect("建立專案");
    };
    create("甲");
    click(&mut window, "完整模式");
    window.get_by_role_and_label(Role::Link, "甲");
    create("乙");
    click(&mut window, "← 首頁");
    window.get_by_label_contains("最近的專案: ");
    click(&mut window, "完整模式");
    window.get_by_role_and_label(Role::Link, "乙");
}

/// 只用鍵盤也能從清單開啟專案。
#[test]
fn keyboard_opens_a_project_from_the_list() {
    let (_temp, root) = Temp::with_demo();
    let mut window = window(&root);
    click(&mut window, "完整模式");
    let mut tabs = 0;
    while !window.get_by_label(SMALL).is_focused() {
        assert!(tabs < 5, "Tab 走不到專案");
        window.key_press(Key::Tab);
        window.run();
        tabs += 1;
    }
    window.key_press(Key::Enter);
    window.run();
    assert_eq!(opened(&window), Some(SMALL));
}

/// 換開專案時,文稿與時間軸都從頭顯示;縮放保留(與網頁版相同)。
#[test]
fn another_project_starts_from_the_beginning() {
    let (_temp, root) = Temp::with_demo();
    let mut second = make_demo::long_project();
    second.name = "另一個長專案".to_owned();
    project::write::save(&root, &second, &SystemClock).expect("另一個專案");

    let mut window = window(&root);
    let script = second.script.clone();
    let top = |window: &Window| window.get_by_label(&script).rect().top();
    open(&mut window, LONG);
    let start = top(&window);
    click(&mut window, "＋");
    wheel_on_script(&mut window, -400.0);
    wheel_on_timeline(&mut window, vec2(-5000.0, 0.0));
    assert!(top(&window) < start - 100.0, "文稿有捲動");
    assert!(
        window.state().timeline().left_seconds() > 10.0,
        "時間軸有捲動"
    );

    for name in ["另一個長專案", LONG] {
        open(&mut window, name);
        assert_eq!(window.state().timeline().left_seconds(), 0.0, "{name}");
        assert!((top(&window) - start).abs() < 1.0, "{name}");
        assert_eq!(window.state().timeline().zoom().px_per_second(), 100.0);
        assert!(painted(&window).iter().any(|t| t.starts_with("#1 ")));
        wheel_on_script(&mut window, -400.0);
        wheel_on_timeline(&mut window, vec2(-5000.0, 0.0));
        assert!(window.state().timeline().left_seconds() > 10.0);
    }
}

/// 視窗太矮時整頁可以上下捲:滑鼠停在時間軸上,上下滾輪捲頁面、不動時間軸;左右捲與 Shift 加滾輪捲時間軸。
#[test]
fn a_short_window_scrolls_the_page_even_over_the_timeline() {
    let (_temp, root) = Temp::with_demo();
    let mut window = window_sized(&root, vec2(800.0, 400.0));
    open(&mut window, LONG);
    let lane = |window: &Window| window.get_by_label("字幕").rect();
    let before = lane(&window);
    assert!(before.top() < 400.0, "時間軸露出一部分:{before:?}");
    assert!(
        window.get_by_label("畫面").rect().bottom() > 400.0,
        "還沒捲到底"
    );

    let at = before.right_center() + vec2(200.0, 0.0);
    wheel_at(&mut window, at, vec2(0.0, -80.0), Modifiers::NONE);
    let after = lane(&window);
    assert!(after.top() < before.top() - 40.0, "{before:?} {after:?}");
    assert_eq!(window.state().timeline().left_seconds(), 0.0);
    // 再捲回來
    wheel_on_timeline(&mut window, vec2(0.0, 300.0));
    assert!((lane(&window).top() - before.top()).abs() < 1.0);

    let at = lane(&window).right_center() + vec2(200.0, 0.0);
    wheel_at(&mut window, at, vec2(-600.0, 0.0), Modifiers::NONE);
    let left = window.state().timeline().left_seconds();
    assert!(left > 1.0, "{left}");
    wheel_at(&mut window, at, vec2(0.0, -600.0), Modifiers::SHIFT);
    assert!(window.state().timeline().left_seconds() > left + 1.0);
    assert!((lane(&window).top() - before.top()).abs() < 1.0);
}

/// 放得下時頁面不會動,上下滾輪左右捲時間軸。
#[test]
fn a_tall_window_turns_the_wheel_into_horizontal_scrolling() {
    let (_temp, root) = Temp::with_demo();
    for size in [
        Vec2::from(ui::SIZE),
        vec2(1400.0, 1000.0),
        vec2(400.0, 700.0),
    ] {
        let mut window = window_sized(&root, size);
        open(&mut window, LONG);
        let bottom = window.get_by_label("畫面").rect().bottom();
        assert!(bottom < size.y, "三條軌都在視窗裡:{size:?} {bottom}");
        let notice = window.get_by_label(NOTICE).rect();
        wheel_on_timeline(&mut window, vec2(0.0, -600.0));
        assert!(window.state().timeline().left_seconds() > 1.0, "{size:?}");
        assert_eq!(window.get_by_label(NOTICE).rect(), notice, "{size:?}");
    }
}

/// 名稱到上限(64 字)時,設定圖示與日期仍在視窗裡;很多專案時清單可以捲動。
#[test]
fn long_names_and_long_lists_fit() {
    let temp = Temp::new();
    let long = "長".repeat(64);
    let names = (0..40).map(|i| format!("專案{i:02}")).chain([long.clone()]);
    for name in names {
        project::write::create(&temp.0, &name, "", None, &SystemClock).expect("建立專案");
    }
    for size in [vec2(400.0, 300.0), Vec2::from(ui::SIZE)] {
        let mut window = window_sized(&temp.0, size);
        click(&mut window, "完整模式");
        let row = window.get_by_role_and_label(Role::Link, &long).rect();
        assert!(row.left() >= 0.0 && row.right() < size.x - 60.0, "{row:?}");
        window.get_by_label("專案00").scroll_to_me();
        window.run();
        let last = window.get_by_label("專案00").rect();
        assert!(last.bottom() < size.y, "{last:?}");
        window.get_by_label(&long).scroll_to_me();
        window.run();
        click(&mut window, &long);
        assert_eq!(opened(&window), Some(long.as_str()));
        let settings = window.get_by_role_and_label(Role::Button, "設定").rect();
        assert!(settings.right() <= size.x, "{settings:?}");
        let title = window.get_by_label(&format!("專案:{long}")).rect();
        assert!(title.right() <= settings.left(), "{title:?} {settings:?}");
        assert!(title.height() < 34.0, "只有一行:{title:?}");
    }
}

/// 專案內容有隨附字型沒有的字時只顯示方框,不會當掉。`Harness` 預設遇到缺字會 panic,這裡改用正式程式的設定。
#[test]
fn characters_without_a_glyph_are_drawn_as_boxes() {
    const LABEL: &str = "表情🎙️、罕用字𪚥、泰文ไทย";
    const ODD: &str = "表情🎙️、罕用字𪚥、泰文ไทย、控制字元\u{7}\t\u{200d}\u{fffd}";
    let temp = Temp::new();
    let mut project = make_demo::small_project();
    project.script = format!("{ODD}\n正常的文字。");
    project.segments[0].text = ODD.to_owned();
    project.assets[0].label = Some(Some(LABEL.to_owned()));
    project::write::save(&temp.0, &project, &SystemClock).expect("寫入專案");

    let mut window: Window = Harness::builder()
        .with_size(Vec2::from(ui::SIZE))
        .allow_missing_glyphs()
        .with_context_setup(ui::setup)
        .build_ui_state(
            |ui, app: &mut App| app.show(ui),
            App::new(State::new(temp.0.clone())),
        );
    window.run();
    open(&mut window, SMALL);
    window.get_by_label(&project.script);
    let texts = painted(&window);
    assert!(texts.iter().any(|t| t == &format!("#1 {ODD}")), "{texts:?}");
    assert!(texts.iter().any(|t| t == LABEL), "{texts:?}");

    // 正式程式用 `egui` 的預設值,`ui::setup` 沒有改它
    let ctx = eframe::egui::Context::default();
    ui::setup(&ctx);
    assert_eq!(ctx.missing_glyph_policy(), MissingGlyphPolicy::Tofu);
}
