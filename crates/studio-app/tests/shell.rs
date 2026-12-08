//! 應用程式殼(CHG-20261207-04 T3 L2、L3):首頁、佔位頁、免責說明與授權、換頁與返回、鍵盤操作、`--root`。
//!
//! 對應 `features/app_shell.feature`「首頁」「還沒移過來的功能」「免責說明與授權」。
//! 與正式程式共用初始化([`ui::setup`])與畫面([`ui::App`]);`Harness` 遇到沒有字形的字元會 panic,
//! 所以漏載入隨附字型或用到字型沒有的符號,這裡都會失敗。

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::Command;

use eframe::egui::{Key, Vec2, accesskit::Role, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use studio_app::state::{Page, State, root_from_args};
use studio_app::text;
use studio_app::ui::{self, App};
use studio_app::view::Entry;

type Window = Harness<'static, App>;

fn window_with(size: Vec2, state: State) -> Window {
    let mut harness = Harness::builder()
        .with_size(size)
        .with_context_setup(ui::setup)
        .build_ui_state(|ui, app: &mut App| app.show(ui), App::new(state));
    harness.run();
    harness
}

/// 剛啟動的視窗。
fn window() -> Window {
    window_with(
        Vec2::from(ui::SIZE),
        State::new(PathBuf::from("沒有這個目錄")),
    )
}

fn click(window: &mut Window, name: &str) {
    window.get_by_label(name).click();
    window.run();
}

fn page(window: &Window) -> Page {
    window.state().state.page
}

/// 場景「首頁」。
#[test]
fn home_has_two_cards_the_settings_icon_and_the_disclaimer_link() {
    let window = window();
    assert_eq!(page(&window), Page::Home);
    window.get_by_label("Podcast 工作室");
    let wizard = window.get_by_role_and_label(Role::Button, "精靈").rect();
    let full = window
        .get_by_role_and_label(Role::Button, "完整模式")
        .rect();
    assert_eq!(wizard.size(), full.size(), "兩張卡片一樣大");
    assert_eq!(wizard.top(), full.top());
    assert!(wizard.right() < full.left(), "精靈在左,完整模式在右");

    let [width, height] = ui::SIZE;
    let settings = window.get_by_role_and_label(Role::Button, "設定").rect();
    assert!(
        settings.left() > width - 80.0 && settings.bottom() < 80.0,
        "設定圖示在右上角:{settings:?}"
    );
    let disclaimer = window.get_by_label("免責說明與授權").rect();
    assert!(
        disclaimer.top() > height - 60.0,
        "免責連結在底部:{disclaimer:?}"
    );
    // 兩張卡片左右對稱,整頁在視窗裡
    assert!(((wizard.left() + full.right()) / 2.0 - width / 2.0).abs() < 1.0);
    // 首頁只有兩張卡片與設定圖示三個按鈕;沒有專案時不顯示「最近的專案」
    assert_eq!(window.get_all_by_role(Role::Button).count(), 3);
    assert!(window.query_by_label_contains("最近的專案").is_none());
    assert!(window.query_by_label("← 首頁").is_none());
}

/// 場景「還沒移過來的功能」。
#[test]
fn unfinished_pages_say_so_and_lead_back_home() {
    for (name, message, target) in [
        (
            "精靈",
            "精靈還沒有移到這個版本,請先用網頁版。",
            Page::Wizard,
        ),
        (
            "設定",
            "設定還沒有移到這個版本,請先用網頁版。",
            Page::Settings,
        ),
    ] {
        let mut window = window();
        click(&mut window, name);
        assert_eq!(page(&window), target);
        window.get_by_label(message);
        click(&mut window, "← 首頁");
        assert_eq!(page(&window), Page::Home);
        window.get_by_role_and_label(Role::Button, "完整模式");
    }
}

/// 場景「免責說明與授權」。
#[test]
fn disclaimer_shows_three_sections_and_the_license_table() {
    let mut window = window();
    click(&mut window, "免責說明與授權");
    assert_eq!(page(&window), Page::Disclaimer);
    for section in ["AI 生成內容聲明", "聲線", "模型與元件授權"] {
        window.get_by_label(section);
    }
    for body in [text::AI_BODY, text::SPEAKER_BODY, text::LICENSE_HINT] {
        window.get_by_label(body);
    }
    for head in ["元件", "用途", "授權", "來源"] {
        window.get_by_label(head);
    }
    for row in text::LICENSES_FROM_WEB.iter().chain(&text::LICENSES_OF_APP) {
        window.get_by_label(row[0]);
        window.get_by_label(row[1]);
        for cell in row {
            assert!(window.query_all_by_label(cell).next().is_some(), "{cell}");
        }
    }
    // 隨附字型的那一列在同一個高度,由左到右
    let mut left = 0.0;
    let name = window.get_by_label("Noto Sans TC").rect();
    for cell in [
        "Noto Sans TC",
        "畫面字型",
        "SIL Open Font License 1.1",
        "crates/studio-app/assets/fonts/LICENSE",
    ] {
        let rect = window.get_by_label(cell).rect();
        assert!((rect.top() - name.top()).abs() < 1.0, "{cell}");
        assert!(rect.left() > left, "{cell}");
        left = rect.left();
    }
    assert!(window.query_by_label_contains("Drawflow").is_none());
    assert!(
        window
            .query_by_label_contains("模型可在設定頁更換")
            .is_none()
    );
    // 來源是文字:可以按的連結只有「← 首頁」與「回到首頁」
    assert_eq!(window.get_all_by_role(Role::Link).count(), 2);

    for back in ["← 首頁", "回到首頁"] {
        click(&mut window, back);
        assert_eq!(page(&window), Page::Home);
        click(&mut window, "免責說明與授權");
    }
}

/// 每一列都夠高:換成兩行的內容不會被下一列蓋住,上下都留有空白。
#[test]
fn license_rows_do_not_overlap() {
    for width in [500.0, ui::SIZE[0], 1400.0] {
        let mut state = State::new(PathBuf::from("."));
        state.page = Page::Disclaimer;
        let window = window_with(vec2(width, 600.0), state);
        let top = |cell: &str| window.get_by_label(cell).rect().top();
        let rows: Vec<&[&str; 4]> = std::iter::once(&text::LICENSE_HEAD)
            .chain(&text::LICENSES_FROM_WEB)
            .chain(&text::LICENSES_OF_APP)
            .collect();
        for pair in rows.windows(2) {
            let next = top(pair[1][0]);
            // 「未知」等重複的格子:只看與這一列同高的那一個
            for cell in pair[0] {
                let rect = window
                    .get_all_by_label(cell)
                    .map(|n| n.rect())
                    .find(|r| (r.top() - top(pair[0][0])).abs() < 1.0)
                    .expect("同一列的格子");
                assert!(
                    rect.bottom() + 12.0 <= next,
                    "{width} {cell}: {rect:?} {next}"
                );
            }
        }
    }
}

/// 視窗放得下最後一列之前要能捲動;捲到底看得到隨附字型。
#[test]
fn disclaimer_scrolls_to_the_last_row() {
    let mut window = window();
    click(&mut window, "免責說明與授權");
    let footer = window.get_by_label("回到首頁").rect();
    assert!(window.get_by_label("Noto Sans TC").rect().top() > footer.top());
    window.get_by_label("Noto Sans TC").scroll_to_me();
    window.run();
    let row = window.get_by_label("Noto Sans TC").rect();
    assert!(row.bottom() < footer.top(), "{row:?} {footer:?}");
}

#[test]
fn every_page_has_its_title_and_the_right_links() {
    for target in Page::ALL {
        let mut state = State::new(PathBuf::from("."));
        state.page = target;
        let mut window = window_with(Vec2::from(ui::SIZE), state);
        assert!(window.query_all_by_label(target.title()).next().is_some());
        assert_eq!(
            window.query_by_label("← 首頁").is_some(),
            target != Page::Home
        );
        let links = window.query_all_by_label("免責說明與授權").count();
        let expected = matches!(target, Page::Home | Page::Settings | Page::Disclaimer);
        assert_eq!(links, usize::from(expected), "{target:?}");
        // 除了設定頁自己,右上角都有設定圖示
        let icon = window.query_by_role_and_label(Role::Button, "設定");
        assert_eq!(icon.is_some(), target != Page::Settings, "{target:?}");
        if let Some(icon) = icon {
            icon.click();
            window.run();
            assert_eq!(page(&window), Page::Settings);
            click(&mut window, "免責說明與授權");
            assert_eq!(page(&window), Page::Disclaimer);
        }
    }
}

/// 沒有專案時的完整模式;有專案的情形在 `readonly.rs`。
#[test]
fn full_mode_opens_and_leads_back_home() {
    let mut window = window();
    click(&mut window, "完整模式");
    assert_eq!(page(&window), Page::Full);
    window.get_by_label("完整模式");
    window.get_by_label("還沒有專案,請先用網頁版建立。");
    click(&mut window, "← 首頁");
    assert_eq!(page(&window), Page::Home);
}

/// 只有一個專案的清單。
fn recent(name: &str) -> Result<Vec<Entry>, String> {
    Ok(vec![Entry {
        name: name.to_owned(),
        updated: Some("12/07 10:30".to_owned()),
    }])
}

/// 真的打開那個專案的情形在 `readonly.rs`;這裡的專案不存在,所以停在完整模式的清單。
#[test]
fn recent_project_is_shown_and_opens_full_mode() {
    let mut state = State::new(PathBuf::from("."));
    state.projects = recent("示範專案");
    let mut window = window_with(Vec2::from(ui::SIZE), state);
    let line = window
        .get_by_label("最近的專案: 示範專案(12/07 10:30)")
        .rect();
    let open = window
        .get_by_role_and_label(Role::Link, "以完整模式開啟")
        .rect();
    assert!(open.top() >= line.bottom());
    assert!(window.query_by_label_contains("以精靈開啟").is_none());
    click(&mut window, "以完整模式開啟");
    assert_eq!(page(&window), Page::Full);
}

/// 卡片、圖示與連結都能用 Tab 走到,按 Enter 或空白鍵操作。
#[test]
fn keyboard_reaches_every_entry() {
    for (name, target) in [
        ("設定", Page::Settings),
        ("精靈", Page::Wizard),
        ("完整模式", Page::Full),
        ("免責說明與授權", Page::Disclaimer),
    ] {
        for key in [Key::Enter, Key::Space] {
            let mut window = window();
            let mut tabs = 0;
            while !window.get_by_label(name).is_focused() {
                assert!(tabs < 4, "Tab 走不到 {name}");
                window.key_press(Key::Tab);
                window.run();
                tabs += 1;
            }
            window.key_press(key);
            window.run();
            assert_eq!(page(&window), target, "{name} {key:?}");
            // 換頁後從「← 首頁」回來,也只用鍵盤
            window.get_by_label("← 首頁").focus();
            window.run();
            window.key_press(key);
            window.run();
            assert_eq!(page(&window), Page::Home);
        }
    }
}

/// 視窗縮得很小或拉得很大,每一頁都畫得出來,卡片不重疊。
#[test]
fn pages_fit_small_and_large_windows() {
    for size in [vec2(320.0, 240.0), vec2(500.0, 900.0), vec2(2000.0, 1200.0)] {
        for target in Page::ALL {
            let mut state = State::new(PathBuf::from("."));
            state.page = target;
            state.projects = recent(&"長".repeat(64));
            let window = window_with(size, state);
            if target == Page::Home {
                let wizard = window.get_by_label("精靈").rect();
                let full = window.get_by_label("完整模式").rect();
                assert!(wizard.right() < full.left());
                assert!(wizard.left() >= 0.0 && full.right() <= size.x, "{size:?}");
            }
        }
    }
}

fn root(args: &[&str]) -> Result<PathBuf, String> {
    root_from_args(args.iter().map(OsString::from))
}

#[test]
fn root_defaults_to_the_working_directory() {
    assert_eq!(root(&[]), Ok(PathBuf::from(".")));
    assert_eq!(
        root(&["--root", "資料 目錄"]),
        Ok(PathBuf::from("資料 目錄"))
    );
    // 以減號開頭的目錄名稱也照收
    assert_eq!(root(&["--root", "--root"]), Ok(PathBuf::from("--root")));
}

#[test]
fn wrong_arguments_are_explained() {
    let missing = Err("--root 後面要接一個目錄".to_owned());
    assert_eq!(root(&["--root"]), missing);
    assert_eq!(root(&["--root", ""]), missing);
    assert_eq!(root(&["專案"]), Err("不認得的參數:專案".to_owned()));
    assert_eq!(
        root(&["--root=專案"]),
        Err("不認得的參數:--root=專案".to_owned())
    );
    let twice = Err("--root 只能寫一次".to_owned());
    assert_eq!(root(&["--root", "a", "--root", "b"]), twice);
}

/// 資料目錄不存在時照樣開啟,而且不建立它(代決 7)。
#[test]
fn a_missing_root_is_not_created() {
    let mut window = window();
    for name in ["完整模式", "← 首頁"] {
        click(&mut window, name);
    }
    assert!(!Path::new("沒有這個目錄").exists());
}

/// 正式執行檔:參數寫錯時不開視窗,印出原因與用法,結束代碼 2。
#[test]
fn the_program_rejects_wrong_arguments_before_opening_a_window() {
    let output = Command::new(env!("CARGO_BIN_EXE_podcast-studio"))
        .arg("--unknown")
        .output()
        .expect("執行 podcast-studio");
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
    let message = String::from_utf8(output.stderr).expect("UTF-8");
    let want = "不認得的參數:--unknown\n用法:podcast-studio [--root <目錄>]\n";
    assert_eq!(message.replace("\r\n", "\n"), want);
}
