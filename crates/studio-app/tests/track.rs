//! 時間軸的座標計算與繪製(CHG-20261207-04 T2 L1):秒與像素互換、縮放級距、只取看得到的方塊、極大值不 panic;
//! 另以無螢幕的 `egui` 確認只畫看得到的方塊、捲動與縮放有作用。

use std::cell::RefCell;
use std::time::{Duration, Instant};

use eframe::egui::{
    self, Color32, Context, Event, Modifiers, MouseWheelSource, MouseWheelUnit, RawInput, Shape,
    TouchPhase, pos2, vec2,
};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use project::Project;
use project::model::{Asset, Image, Segment};
use studio_app::track::{
    Block, Kind, Lane, MIN_BLOCK_PX, PENDING_PX, Tracks, Window, ZOOMS, Zoom, tick_label,
};
use studio_app::ui;
use studio_app::ui::timeline::TimelineView;

const WINDOW: Window = Window {
    left: 0.0,
    width: 800.0,
};

fn block(start: f64, end: f64) -> Block {
    Block {
        start,
        end,
        text: format!("{start}"),
        kind: Kind::Normal,
    }
}

/// 最小到最大的每一級。
fn every_zoom() -> Vec<Zoom> {
    let mut zoom = Zoom::default();
    for _ in 0..ZOOMS.len() {
        zoom = zoom.smaller();
    }
    let mut all = vec![zoom];
    while all[all.len() - 1].larger() != all[all.len() - 1] {
        all.push(all[all.len() - 1].larger());
        assert!(all.len() <= ZOOMS.len(), "縮放級數比級距表多");
    }
    all
}

/// `count` 個各 1.2 秒、間隔 0.4 秒的片段,每段一個有編號的短句。
fn project_with(count: usize) -> Project {
    let mut project = Project::new("測試");
    project.defaults.speed = 1.0;
    project.segments = (0..count)
        .map(|i| {
            let mut s = Segment::new(format!("{i:08x}"), format!("第{}句", i + 1));
            s.brk = "sentence".to_string();
            s.audio = Some(project::model::Audio {
                id: format!("{:08x}", i + 0x1000_0000),
                seconds: "1.2".parse().expect("數字"),
                key: None,
            });
            s
        })
        .collect();
    project
}

#[test]
fn zoom_levels_match_the_web_version() {
    let levels: Vec<f64> = every_zoom().iter().map(|z| z.px_per_second()).collect();
    assert_eq!(levels, ZOOMS);
    assert_eq!(Zoom::default().px_per_second(), 60.0);
    // 網頁版原始碼的級距表與時間軸最短長度沒有改
    let web = include_str!("../../../static/timeline.js");
    assert!(web.contains("const ZOOMS = [10, 20, 40, 60, 100, 160, 240];"));
    assert!(web.contains("const MIN_SECONDS = 10;"));
    assert!(web.contains("[1, 2, 5, 10, 15, 30, 60, 120, 300].find"));
}

#[test]
fn seconds_and_pixels_convert_both_ways() {
    for zoom in every_zoom() {
        assert_eq!(zoom.to_px(0.0), 0.0);
        assert_eq!(zoom.to_px(1.0), zoom.px_per_second());
        for seconds in [0.001, 0.4, 1.25, 59.999, 3600.0, 360_000.0] {
            let back = zoom.to_seconds(zoom.to_px(seconds));
            assert!((back - seconds).abs() < 1e-9, "{zoom:?} {seconds} → {back}");
        }
    }
}

#[test]
fn ticks_are_at_least_sixty_pixels_apart() {
    let steps: Vec<u64> = every_zoom().iter().map(|z| z.tick_step()).collect();
    assert_eq!(steps, [10, 5, 2, 1, 1, 1, 1]);
    assert_eq!(tick_label(0), "00:00");
    assert_eq!(tick_label(65), "01:05");
    assert_eq!(tick_label(3599), "59:59");
    assert_eq!(tick_label(6000), "100:00");

    let tracks = Tracks::from_project(&project_with(20)); // 31.6 秒
    let ticks = tracks.ticks(Zoom::default(), WINDOW);
    assert_eq!(ticks[0], (0.0, "00:00".to_string()));
    assert_eq!(ticks[13], (780.0, "00:13".to_string()));
    // 捲到中間:左緣外面的那一格也要有,它的文字可能伸進畫面
    let scrolled = Window {
        left: 630.0,
        width: 120.0,
    };
    assert_eq!(
        tracks.ticks(Zoom::default(), scrolled),
        [
            (-30.0, "00:10".to_string()),
            (30.0, "00:11".to_string()),
            (90.0, "00:12".to_string())
        ]
    );
    // 不超過時間軸終點(32 + 2 秒)
    let end = Window {
        left: 33.0 * 60.0,
        width: 800.0,
    };
    let last = tracks.ticks(Zoom::default(), end);
    assert_eq!(last.last().map(|t| t.1.as_str()), Some("00:34"));
}

#[test]
fn span_leaves_two_seconds_and_is_at_least_ten() {
    assert_eq!(Tracks::default().span_seconds(), 10.0);
    let tracks = Tracks::from_project(&project_with(20));
    assert!((tracks.duration() - 31.6).abs() < 1e-9);
    assert_eq!(tracks.span_seconds(), 34.0);
}

#[test]
fn tracks_use_layout_times_and_web_labels() {
    let mut project = project_with(2);
    project.assets = vec![asset("aaaaaaaa", Some("封面.png")), asset("bbbbbbbb", None)];
    project.images = vec![
        image("cccccccc", "bbbbbbbb", 1.0),
        image("dddddddd", "aaaaaaaa", 0.0),
        image("eeeeeeee", "ffffffff", 2.0),
    ];
    let tracks = Tracks::from_project(&project);
    let voice = tracks.voice.blocks();
    assert_eq!(voice.len(), 2);
    assert_eq!((voice[1].start, voice[1].end), (1.6, 2.8));
    assert_eq!(voice[1].text, "#2 第2句");
    assert_eq!(tracks.cues.blocks()[0].text, "第1句");
    let images: Vec<&str> = tracks
        .images
        .blocks()
        .iter()
        .map(|b| b.text.as_str())
        .collect();
    // 依起點排序;沒有標籤時用檔名,素材不在時沿用網頁版的文字
    assert_eq!(images, ["封面.png", "bbbbbbbb.png", "(素材已移除)"]);
}

fn asset(id: &str, label: Option<&str>) -> Asset {
    Asset {
        id: id.to_string(),
        kind: "image".to_string(),
        ext: "png".to_string(),
        bytes: 1,
        label: label.map(|l| Some(l.to_string())),
    }
}

fn image(id: &str, asset: &str, start: f64) -> Image {
    Image {
        id: id.to_string(),
        asset: asset.to_string(),
        start,
        end: None,
    }
}

/// 沒有 `key` 的音檔是自錄的;沒有音檔的片段是「未合成」,連續幾句疊在同一個位置時只留看得到的最後一句。
#[test]
fn voice_blocks_tell_recorded_and_unsynthesized_segments_apart() {
    let mut project = project_with(6);
    for (i, segment) in project.segments.iter_mut().enumerate() {
        match i {
            1 => {} // 自錄:沒有 key
            2 | 3 | 5 => segment.audio = None,
            _ => segment.audio.as_mut().expect("音檔").key = Some("0".repeat(64)),
        }
    }
    let tracks = Tracks::from_project(&project);
    let got: Vec<(&str, Kind, f64, f64)> = tracks
        .voice
        .blocks()
        .iter()
        .map(|b| (b.text.as_str(), b.kind, b.start, b.end))
        .collect();
    assert_eq!(
        got,
        [
            ("#1 第1句", Kind::Normal, 0.0, 1.2),
            ("#2 第2句", Kind::Recorded, 1.6, 2.8),
            ("#4 未合成", Kind::Pending, 3.2, 3.2),
            ("#5 第5句", Kind::Normal, 3.2, 4.4),
            ("#6 未合成", Kind::Pending, 4.8, 4.8),
        ]
    );
    let others = tracks.cues.blocks().iter().chain(tracks.images.blocks());
    assert!(others.into_iter().all(|b| b.kind == Kind::Normal));
}

/// 「未合成」的方塊沒有長度但有文字的寬度:起點已經捲出左緣時,露出的部分仍要畫。
#[test]
fn unsynthesized_blocks_stay_visible_until_their_text_is_gone() {
    let pending = Block {
        kind: Kind::Pending,
        ..block(10.0, 10.0)
    };
    let lane = Lane::new(vec![block(0.0, 1.0), pending, block(20.0, 21.0)]);
    let kinds = |left: f64| -> Vec<(f64, f32)> {
        let window = Window { left, width: 100.0 };
        lane.visible(Zoom::default(), window)
            .map(|p| (p.block.start, p.x))
            .collect()
    };
    assert_eq!(kinds(0.0), [(0.0, 0.0)]);
    assert_eq!(kinds(590.0), [(10.0, 10.0)]);
    assert_eq!(kinds(640.0), [(10.0, -40.0)]);
    assert_eq!(kinds(800.0), []);
}

#[test]
fn only_blocks_inside_the_window_are_returned() {
    let zoom = Zoom::default(); // 每秒 60 像素
    let lane = Lane::new(vec![
        block(20.0, 21.0),
        block(0.0, 1.0),
        block(5.0, 6.0),
        block(10.0, 10.0),
    ]);
    let starts = |left: f64, width: f64| -> Vec<f64> {
        lane.visible(zoom, Window { left, width })
            .map(|p| p.block.start)
            .collect()
    };
    assert_eq!(starts(0.0, 800.0), [0.0, 5.0, 10.0], "依起點排序");
    assert_eq!(
        starts(60.0, 240.0),
        Vec::<f64>::new(),
        "剛好貼到邊不算看得到"
    );
    assert_eq!(starts(59.0, 242.0), [0.0, 5.0], "露出一像素就算");
    assert_eq!(starts(601.0, 10.0), [10.0], "長度 0 的片段仍有最小寬度");
    assert_eq!(starts(602.0, 10.0), Vec::<f64>::new());

    let placed: Vec<_> = lane
        .visible(
            zoom,
            Window {
                left: 330.0,
                width: 300.0,
            },
        )
        .map(|p| (p.x, p.width))
        .collect();
    assert_eq!(placed, [(-30.0, 60.0), (270.0, MIN_BLOCK_PX as f32)]);
}

/// 以逐一檢查的結果當對照:各種縮放與位置都不漏、不多(含互相重疊、長短不一的圖片)。
#[test]
fn visible_blocks_match_a_full_scan() {
    let overlapping = (0..300)
        .map(|i| {
            let start = f64::from(i * 37 % 300) * 0.7;
            block(start, start + f64::from(i % 11) * f64::from(i % 5))
        })
        .collect();
    let tracks = Tracks::from_project(&project_with(500));
    for lane in [Lane::new(overlapping), tracks.voice, tracks.cues] {
        for zoom in every_zoom() {
            for step in 0..60 {
                let window = Window {
                    left: f64::from(step) * 331.0,
                    width: 800.0,
                };
                let got: Vec<&Block> = lane.visible(zoom, window).map(|p| p.block).collect();
                let want: Vec<&Block> = lane
                    .blocks()
                    .iter()
                    .filter(|b| {
                        let x = zoom.to_px(b.start);
                        let right = zoom.to_px(b.end).max(x + MIN_BLOCK_PX);
                        right > window.left && x < window.left + window.width
                    })
                    .collect();
                assert_eq!(got, want, "{zoom:?} {window:?}");
            }
        }
    }
}

#[test]
fn extreme_values_do_not_panic_and_stay_finite() {
    let values = [
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::MAX,
        f64::MIN,
        9.3e15,
        -1.0,
        0.0,
    ];
    let mut blocks = Vec::new();
    for start in values {
        for end in values {
            blocks.push(block(start, end));
        }
    }
    let lane = Lane::new(blocks);
    assert_eq!(lane.blocks().len(), values.len() * values.len());
    for b in lane.blocks() {
        assert!(b.start.is_finite() && b.end.is_finite() && 0.0 <= b.start && b.start <= b.end);
    }
    for zoom in every_zoom() {
        for left in values {
            for width in values {
                for p in lane.visible(zoom, Window { left, width }) {
                    assert!(p.x.is_finite() && p.width.is_finite());
                }
            }
        }
    }

    // 專案檔的音檔長度沒有上限:從專案算出來的軌也一樣
    let mut project = project_with(3);
    for s in &mut project.segments {
        s.audio.as_mut().expect("音檔").seconds = "1e300".parse().expect("數字");
    }
    let tracks = Tracks::from_project(&project);
    for zoom in every_zoom() {
        assert!(zoom.to_px(tracks.span_seconds()).is_finite());
        for left in values {
            let window = Window { left, width: 800.0 };
            assert!(tracks.ticks(zoom, window).len() < 100);
        }
    }
    draw(&tracks);
}

/// 無螢幕畫一次,確認畫得出來。
fn draw(tracks: &Tracks) {
    let mut view = TimelineView::default();
    Harness::builder()
        .with_context_setup(ui::setup)
        .build_ui(|ui| view.show(ui, tracks))
        .run();
}

/// 這一格畫出的文字(含空白以外的全部)。
fn painted_texts(output: &egui::FullOutput) -> Vec<String> {
    fn collect(shape: &Shape, out: &mut Vec<String>) {
        match shape {
            Shape::Vec(shapes) => shapes.iter().for_each(|s| collect(s, out)),
            Shape::Text(text) => out.push(text.galley.job.text.clone()),
            _ => {}
        }
    }
    let mut out = Vec::new();
    for clipped in &output.shapes {
        collect(&clipped.shape, &mut out);
    }
    out
}

fn wheel(delta: egui::Vec2) -> Event {
    Event::MouseWheel {
        unit: MouseWheelUnit::Point,
        delta,
        phase: TouchPhase::Move,
        source: MouseWheelSource::Unknown,
        modifiers: Modifiers::NONE,
    }
}

/// 畫出的方塊與它裡面的文字:`(文字, 底色, 文字顏色)`。
fn painted_blocks(output: &egui::FullOutput) -> Vec<(String, Color32, Color32)> {
    fn collect<'a>(shape: &'a Shape, out: &mut Vec<&'a Shape>) {
        match shape {
            Shape::Vec(shapes) => shapes.iter().for_each(|s| collect(s, out)),
            other => out.push(other),
        }
    }
    let mut shapes = Vec::new();
    for clipped in &output.shapes {
        collect(&clipped.shape, &mut shapes);
    }
    let mut out = Vec::new();
    for (i, shape) in shapes.iter().enumerate() {
        let Shape::Text(text) = shape else { continue };
        // 文字所在的方塊:在它之前畫的、包住文字起點的最後一個
        let fill = shapes[..i].iter().rev().find_map(|s| match s {
            Shape::Rect(r) if r.rect.contains(text.pos) => Some(r.fill),
            _ => None,
        });
        let color = text.galley.job.sections[0].format.color;
        out.push((
            text.galley.job.text.clone(),
            fill.unwrap_or_default(),
            color,
        ));
    }
    out
}

/// 三種片段的顏色與網頁版 `static/style.css` 相同。
#[test]
fn voice_colours_match_the_web_version() {
    let css = include_str!("../../../static/style.css");
    for rule in [
        "--c-audio: #e8892b;",
        "--warn: #b7791f;",
        ".tl-seg { background: var(--c-audio); color: #fff; }",
        ".tl-seg.is-external { background: #b8641a; }",
        ".tl-seg.is-pending { background: #fff4e0; color: var(--warn); border: 1px dashed var(--warn); }",
    ] {
        assert!(css.contains(rule), "{rule}");
    }
    let mut project = project_with(3);
    project.segments[0].audio.as_mut().expect("音檔").key = Some("0".repeat(64));
    project.segments[2].audio = None;
    let tracks = Tracks::from_project(&project);
    let view = RefCell::new(TimelineView::default());
    let mut harness = Harness::builder()
        .with_context_setup(ui::setup)
        .build_ui(|ui| view.borrow_mut().show(ui, &tracks));
    harness.run();
    let painted = painted_blocks(harness.output());
    let white = Color32::WHITE;
    for (text, fill, color) in [
        ("#1 第1句", Color32::from_rgb(0xe8, 0x89, 0x2b), white),
        ("#2 第2句", Color32::from_rgb(0xb8, 0x64, 0x1a), white),
        (
            "#3 未合成",
            Color32::from_rgb(0xff, 0xf4, 0xe0),
            Color32::from_rgb(0xb7, 0x79, 0x1f),
        ),
    ] {
        let want = (text.to_owned(), fill, color);
        assert!(painted.contains(&want), "{want:?} 不在 {painted:?}");
    }
}

/// 沒有句子、沒有圖片時,軌上寫明;有內容就不寫。
#[test]
fn empty_lanes_say_so() {
    for (count, want) in [(0, true), (2, false)] {
        let mut project = project_with(count);
        if count > 0 {
            project.assets = vec![asset("aaaaaaaa", None)];
            project.images = vec![image("cccccccc", "aaaaaaaa", 0.0)];
        }
        let tracks = Tracks::from_project(&project);
        let view = RefCell::new(TimelineView::default());
        let mut harness = Harness::builder()
            .with_context_setup(ui::setup)
            .build_ui(|ui| view.borrow_mut().show(ui, &tracks));
        harness.run();
        let texts = painted_texts(harness.output());
        for message in ["還沒有句子", "還沒有圖片"] {
            assert_eq!(texts.iter().any(|t| t == message), want, "{texts:?}");
        }
    }
}

/// 共 80 句(約 128 秒,每一級縮放都比視窗寬),最後一句未合成;`pause` 是它前一句之後的停頓,`None` 為預設。
fn project_with_pending_end(pause: Option<f64>) -> Project {
    let mut project = project_with(80);
    project.segments[78].pause_after = pause;
    project.segments[79].audio = None;
    project
}

/// 「#80 未合成」畫在哪裡,以及時間軸畫得到的範圍;沒有畫就是 `None`。
fn painted_pending(output: &egui::FullOutput) -> Option<(egui::Rect, egui::Rect)> {
    let at = output
        .shapes
        .iter()
        .position(|s| matches!(&s.shape, Shape::Text(t) if t.galley.job.text == "#80 未合成"))?;
    let Shape::Text(text) = &output.shapes[at].shape else {
        return None;
    };
    output.shapes[..at]
        .iter()
        .rev()
        .find_map(|s| match &s.shape {
            Shape::Rect(r) if r.rect.contains(text.pos) => Some((r.rect, s.clip_rect)),
            _ => None,
        })
}

/// 內容只在放不下最後的「未合成」方塊時加寬;節目長度與刻度不受影響。
#[test]
fn content_is_widened_only_for_an_unsynthesized_end() {
    let all_done = Tracks::from_project(&project_with(80));
    let mut early = project_with(80);
    early.segments[3].audio = None;
    let early = Tracks::from_project(&early);
    let end = Tracks::from_project(&project_with_pending_end(Some(5.0)));
    for zoom in every_zoom() {
        for tracks in [&Tracks::default(), &all_done, &early] {
            assert_eq!(tracks.content_px(zoom), zoom.to_px(tracks.span_seconds()));
        }
        let start = end.voice.blocks().last().expect("方塊").start;
        assert_eq!(end.content_px(zoom), zoom.to_px(start) + PENDING_PX);
        // 刻度仍停在時間軸終點
        let left = zoom.to_px(end.span_seconds()) - 400.0;
        let ticks = end.ticks(
            zoom,
            Window {
                left,
                width: 2000.0,
            },
        );
        assert!(ticks.iter().all(|(x, _)| *x <= 400.0), "{ticks:?}");
    }
    assert_eq!(end.span_seconds(), end.duration().ceil() + 2.0);
}

/// 節目最後一句未合成時,方塊在總長加停頓的位置:捲到最右邊要看得到整個方塊。
#[test]
fn an_unsynthesized_last_segment_can_be_scrolled_into_view() {
    let mut failures = Vec::new();
    for pause in [None, Some(5.0)] {
        let tracks = Tracks::from_project(&project_with_pending_end(pause));
        for zoom in every_zoom() {
            let view = RefCell::new(TimelineView::with_zoom(zoom));
            let mut harness = Harness::builder()
                .with_size(vec2(900.0, 320.0))
                .with_max_steps(200) // 滾輪會分成好幾格慢慢捲
                .with_context_setup(ui::setup)
                .build_ui(|ui| view.borrow_mut().show(ui, &tracks));
            harness.run();
            harness.hover_at(pos2(450.0, 150.0));
            harness.event(wheel(vec2(-100_000.0, 0.0)));
            harness.run();
            assert!(view.borrow().left_seconds() > 0.0, "沒有捲動");
            let painted = painted_pending(harness.output());
            // 刻度範圍以外,底色與三條軌的底線仍然畫滿
            if let Some((_, area)) = painted {
                let shapes = || {
                    harness
                        .output()
                        .shapes
                        .iter()
                        .filter(|s| s.clip_rect == area)
                };
                let filled = |s: &egui::epaint::ClippedShape| matches!(&s.shape, Shape::Rect(r) if r.rect == area && r.fill == Color32::WHITE);
                assert!(shapes().any(filled), "底色沒有畫滿");
                let lines = shapes().filter(|s| matches!(&s.shape, Shape::LineSegment { points: [a, b], .. } if a.y == b.y && a.x <= area.left() && b.x >= area.right()));
                assert_eq!(lines.count(), 3, "軌道底線沒有畫滿");
            }
            if !painted.is_some_and(|(block, area)| area.contains_rect(block)) {
                let px = zoom.px_per_second();
                let seen = painted.map(|(block, area)| (block.x_range(), area.x_range()));
                failures.push(format!("停頓 {pause:?}、每秒 {px} 像素:{seen:?}"));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "看不到整個方塊:\n{}",
        failures.join("\n")
    );
}

#[test]
fn drawing_shows_only_what_is_visible_and_follows_scroll_and_zoom() {
    let tracks = Tracks::from_project(&project_with(2000));
    let view = RefCell::new(TimelineView::default());
    let mut harness = Harness::builder()
        .with_size(vec2(900.0, 320.0))
        .with_max_steps(30) // 滾輪會分成好幾格慢慢捲
        .with_context_setup(ui::setup)
        .build_ui(|ui| view.borrow_mut().show(ui, &tracks));
    harness.run();
    for lane in ["時間軸", "縮放", "字幕", "語音", "畫面"] {
        harness.get_by_label(lane);
    }
    let first = painted_texts(harness.output());
    assert!(first.iter().any(|t| t == "#1 第1句"), "{first:?}");
    assert!(first.len() < 80, "2000 個片段只畫看得到的:{}", first.len());

    // 一般滑鼠的上下滾輪也能左右捲
    harness.hover_at(pos2(450.0, 150.0));
    harness.event(wheel(vec2(0.0, -6000.0)));
    harness.run();
    let scrolled = painted_texts(harness.output());
    assert!(!scrolled.iter().any(|t| t == "#1 第1句"));
    assert!(scrolled.iter().any(|t| t.starts_with('#')), "{scrolled:?}");
    assert!(scrolled.len() < 80);

    // 放大後左緣仍是同一個時間:畫面上的第一個片段不變
    let first_segment = |texts: &[String]| {
        texts
            .iter()
            .find(|t| t.starts_with('#'))
            .cloned()
            .expect("語音方塊")
    };
    harness.get_by_label("＋").click();
    harness.run();
    assert_eq!(view.borrow().zoom().px_per_second(), 100.0);
    let zoomed = painted_texts(harness.output());
    assert_eq!(first_segment(&zoomed), first_segment(&scrolled));
    harness.get_by_label("－").click();
    harness.run();
    assert_eq!(view.borrow().zoom(), Zoom::default());
}

/// 量測用,不在 CI 判定(數字取決於機器)。指令見 CHG-20261207-04「#### T2 結果」:
/// 2000 個片段從頭捲到尾,每格的排版與轉成三角形的耗時,不含顯示卡繪製。
#[test]
#[ignore = "量測用:以 release 手動執行"]
fn measure_scrolling_two_thousand_segments() {
    let mut project = project_with(2000);
    for s in &mut project.segments {
        s.text = format!("{},這是合成的測試文字。", s.text);
    }
    let started = Instant::now();
    let tracks = Tracks::from_project(&project);
    println!(
        "算出三條軌:{:.2} 毫秒(字幕 {}、語音 {})",
        millis(started.elapsed()),
        tracks.cues.blocks().len(),
        tracks.voice.blocks().len()
    );
    for zoom in every_zoom() {
        let mut view = TimelineView::with_zoom(zoom);
        let ctx = Context::default();
        ui::setup(&ctx);
        let screen = egui::Rect::from_min_size(pos2(0.0, 0.0), vec2(1400.0, 400.0));
        let frames = 600_u32;
        let total = zoom.to_px(tracks.span_seconds());
        let mut times = Vec::new();
        for frame in 0..frames {
            let mut events = vec![Event::PointerMoved(pos2(700.0, 150.0))];
            events.push(wheel(vec2((-total / f64::from(frames)) as f32, 0.0)));
            let input = RawInput {
                screen_rect: Some(screen),
                time: Some(f64::from(frame) / 60.0),
                events,
                ..RawInput::default()
            };
            let started = Instant::now();
            let output = ctx.run_ui(input, |ui| view.show(ui, &tracks));
            let primitives = ctx.tessellate(output.shapes.clone(), 2.0);
            times.push(started.elapsed());
            assert!(!primitives.is_empty());
            output.drop_without_applying_deltas();
        }
        times.sort();
        let at = |percent: usize| millis(times[(times.len() - 1) * percent / 100]);
        println!(
            "每秒 {:>3} 像素,{frames} 格:中位數 {:.2}、95% {:.2}、最慢 {:.2} 毫秒;停在第 {:.0} 秒",
            zoom.px_per_second(),
            at(50),
            at(95),
            at(100),
            view.left_seconds()
        );
    }
}

fn millis(d: Duration) -> f64 {
    d.as_secs_f64() * 1000.0
}
