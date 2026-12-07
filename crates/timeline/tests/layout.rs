//! 片段長度與排程(`timeline.py` 41~47、71~121 行;CHG-20261207-02 T2,L1)。
//!
//! 對應 `features/timeline_rust.feature`「整個專案的排程與 Python 相同」「沒有音檔的片段不佔時間」「圖片截到總長」
//! 「極大長度不中止程式」。前半為 `tests/test_timeline.py` 的對應案例,預期值為 Python `timeline.layout` 的結果;
//! 與 Python 的逐案比對在 `crates/parity/tests/timeline_parity.rs`。
//!
//! 專案以 JSON 原文經 [`parse_project_json`] 與 [`Project::from_dict`] 建立;驗證不會放行的值(`NaN`、無限大、語速 0)
//! 在建立之後直接改欄位。

use project::Project;
use project::model::Segment;
use project::post::post_key;
use project::validate::parse_project_json;
use timeline::{CUE_MAX_CHARS, Cue, ImageSpan, Layout, SegmentSpan, layout, segment_seconds};

const IMG: &str = "a0a0a0a0a0a0a0a0";
const IMG2: &str = "b0b0b0b0b0b0b0b0";

fn seg_id(i: usize) -> String {
    format!("{:016x}", i + 1)
}

fn img_id(i: usize) -> String {
    format!("{:016x}", i + 0xe000)
}

/// 自錄音檔的片段(沒有 `key`);`extra` 為其他欄位(例:`"speed": 1.0, "break": "sentence"`)。
fn seg(i: usize, text: &str, seconds: &str, extra: &str) -> String {
    format!(
        r#"{{"id": "{}", "text": "{text}", "audio": {{"id": "{:016x}", "seconds": {seconds}}}, {extra}}}"#,
        seg_id(i),
        i + 0xc000
    )
}

/// 還沒有音檔的片段。
fn silent(i: usize, text: &str, extra: &str) -> String {
    format!(r#"{{"id": "{}", "text": "{text}", {extra}}}"#, seg_id(i))
}

/// 合成的片段(有 `key`);`post_seconds` 為後製長度,後製鍵先放假值,由 [`refresh_post`] 補上。
fn synth(i: usize, seconds: &str, post_seconds: Option<&str>, extra: &str) -> String {
    let key = format!("{:x}", i + 1).repeat(64);
    let post = post_seconds.map_or("null".to_string(), |s| {
        format!(
            r#"{{"id": "{0}", "key": "{0}{0}", "seconds": {s}, "trim": 0.5}}"#,
            "0".repeat(32)
        )
    });
    format!(
        r#"{{"id": "{}", "text": "大家好。", "audio": {{"id": "{}", "seconds": {seconds}, "key": "{key}"}}, "post": {post}, {extra}}}"#,
        seg_id(i),
        &key[..32]
    )
}

fn image(i: usize, asset: &str, start: &str, end: &str) -> String {
    format!(
        r#"{{"id": "{}", "asset": "{asset}", "start": {start}, "end": {end}}}"#,
        img_id(i)
    )
}

fn make(segments: &[String], images: &[String]) -> Project {
    let json = format!(
        r#"{{"schema_version": 2, "name": "測試", "segments": [{}], "images": [{}], "assets": [
            {{"id": "{IMG}", "kind": "image", "ext": "png", "bytes": 1}},
            {{"id": "{IMG2}", "kind": "image", "ext": "png", "bytes": 1}}]}}"#,
        segments.join(", "),
        images.join(", ")
    );
    let data = parse_project_json(json.as_bytes()).expect("合成專案須為合法 JSON");
    Project::from_dict(&data).expect("合成專案須通過驗證")
}

/// 讓片段的後製結果符合目前參數(= 仍有效)。
fn refresh_post(segment: &mut Segment) {
    let key = post_key(segment).expect("合成片段");
    let post = segment.post.as_mut().expect("有後製");
    post.id = key[..32].to_string();
    post.key = key;
}

fn spans(out: &Layout) -> Vec<(f64, f64)> {
    out.segments.iter().map(|s| (s.start, s.end)).collect()
}

fn image_spans(out: &Layout) -> Vec<(&str, f64, f64)> {
    out.images
        .iter()
        .map(|m| (m.file.as_str(), m.start, m.end))
        .collect()
}

fn texts(out: &Layout) -> Vec<&str> {
    out.cues.iter().map(|c| c.text.as_str()).collect()
}

/// 一個片段、語速 1.0 的排程。
fn one(text: &str, seconds: &str) -> Layout {
    layout(&make(&[seg(0, text, seconds, r#""speed": 1.0"#)], &[]))
}

// ---------- 片段 ----------

#[test]
fn segment_length_is_divided_by_speed() {
    // 語速未設 → 預設 1.15:2.3 ÷ 1.15 = 2.0;明定 2.0:3.0 ÷ 2.0 = 1.5
    let out = layout(&make(
        &[
            seg(
                0,
                "大家好。",
                "2.3",
                r#""break": "sentence", "pause_after": 0.0"#,
            ),
            seg(1, "大家好。", "3.0", r#""speed": 2.0"#),
        ],
        &[],
    ));
    assert_eq!(
        out.segments,
        [
            SegmentSpan {
                id: seg_id(0),
                start: 0.0,
                end: 2.0
            },
            SegmentSpan {
                id: seg_id(1),
                start: 2.0,
                end: 3.5
            },
        ]
    );
    assert_eq!(out.duration, 3.5);
}

#[test]
fn segment_starts_after_previous_end_plus_pause() {
    let s = |i, extra: &str| seg(i, "大家好。", "1.0", &format!(r#""speed": 1.0, {extra}"#));
    let out = layout(&make(
        &[
            s(0, r#""break": "sentence""#),  // 句號預設 0.4
            s(1, r#""break": "paragraph""#), // 段落預設 0.8
            s(2, r#""break": "forced""#),    // 強制停頓 = 逗號預設 0.0
            s(3, r#""break": "sentence", "pause_after": 1.5"#),
            s(4, r#""break": "end""#),
        ],
        &[],
    ));
    assert_eq!(
        spans(&out),
        [(0.0, 1.0), (1.4, 2.4), (3.2, 4.2), (4.2, 5.2), (6.7, 7.7)]
    );
}

#[test]
fn duration_excludes_the_last_pause() {
    let out = layout(&make(
        &[seg(
            0,
            "大家好。",
            "1.0",
            r#""speed": 1.0, "break": "sentence", "pause_after": 2.0"#,
        )],
        &[],
    ));
    assert_eq!(spans(&out), [(0.0, 1.0)]);
    assert_eq!(out.duration, 1.0);
}

#[test]
fn times_are_whole_milliseconds_without_accumulated_error() {
    let third = |i| {
        seg(
            i,
            "大家好。",
            "0.3333333333333333",
            r#""speed": 1.0, "break": "forced""#,
        )
    };
    let out = layout(&make(&[third(0), third(1), third(2)], &[]));
    assert_eq!(spans(&out), [(0.0, 0.333), (0.333, 0.666), (0.666, 0.999)]);
    assert_eq!(out.duration, 0.999);
}

/// 秒轉毫秒為 0.5 進位(不是取偶數;也不是 `round(1.0005 * 1000)` 的 1000)。
#[test]
fn half_a_millisecond_rounds_up() {
    for (seconds, want) in [
        ("0.0004", 0.0),
        ("0.0005", 0.001),
        ("0.0015", 0.002),
        ("0.0025", 0.003),
        ("1.0005", 1.001),
        ("2.0005", 2.001),
        ("2", 2.0),
    ] {
        assert_eq!(one("好", seconds).duration, want, "{seconds}");
    }
}

/// 場景「沒有音檔的片段不佔時間」。
#[test]
fn segment_without_audio_takes_no_time() {
    let out = layout(&make(
        &[
            seg(0, "大家好。", "1.0", r#""speed": 1.0, "break": "sentence""#),
            silent(
                1,
                "還沒合成。",
                r#""break": "sentence", "pause_after": 3.0"#,
            ),
            seg(2, "大家好。", "1.0", r#""speed": 1.0"#),
        ],
        &[],
    ));
    // 第二段放在第一段停頓之後、長度 0;第三段只算第一段之後的 0.4
    assert_eq!(spans(&out), [(0.0, 1.0), (1.4, 1.4), (1.4, 2.4)]);
    assert_eq!(texts(&out), ["大家好", "大家好"]);
    assert!(out.cues.iter().all(|c| c.segment != seg_id(1)));
    assert_eq!(out.duration, 2.4);
}

#[test]
fn empty_project_has_zero_duration() {
    let want = Layout {
        segments: vec![],
        cues: vec![],
        images: vec![],
        duration: 0.0,
    };
    assert_eq!(layout(&make(&[], &[image(0, IMG, "0.0", "null")])), want);
}

#[test]
fn trailing_segments_without_audio_do_not_extend_the_duration() {
    let out = layout(&make(
        &[
            silent(0, "還沒合成。", r#""break": "sentence""#),
            seg(
                1,
                "大家好。",
                "1.0",
                r#""speed": 1.0, "break": "paragraph""#,
            ),
            silent(2, "還沒合成。", r#""break": "end""#),
        ],
        &[],
    ));
    assert_eq!(spans(&out), [(0.0, 0.0), (0.0, 1.0), (1.8, 1.8)]);
    assert_eq!(out.duration, 1.0);
}

// ---------- 後製 ----------

#[test]
fn fresh_post_length_is_used_and_stale_post_is_ignored() {
    let mut p = make(
        &[
            synth(0, "2.3", Some("1.84"), r#""pause_after": 0.0"#),
            synth(1, "3.0", Some("2.0"), r#""speed": 2.0, "pause_after": 0.0"#),
            synth(2, "1.0", None, r#""break": "end""#),
        ],
        &[],
    );
    refresh_post(&mut p.segments[0]);
    refresh_post(&mut p.segments[1]);
    p.segments[1].connect = Some(50); // 參數改過 → 後製過期
    // 1.84 ÷ 1.15;過期:3.0 ÷ 2.0;沒有後製:1.0 ÷ 1.15
    assert_eq!(spans(&layout(&p)), [(0.0, 1.6), (1.6, 3.1), (3.1, 3.97)]);
    let seconds: Vec<_> = p.segments.iter().map(segment_seconds).collect();
    assert_eq!(seconds, [Some(1.84), Some(3.0), Some(1.0)]);
}

#[test]
fn recorded_audio_ignores_post() {
    let mut p = make(&[synth(0, "1.5", Some("0.5"), r#""speed": 1.0"#)], &[]);
    refresh_post(&mut p.segments[0]);
    assert_eq!(segment_seconds(&p.segments[0]), Some(0.5));
    p.segments[0].audio.as_mut().expect("有音檔").key = None; // 沒有 key = 自錄音檔
    assert_eq!(segment_seconds(&p.segments[0]), Some(1.5));
    assert_eq!(layout(&p).duration, 1.5);
}

/// D-2 (b):沒有音檔的片段回 `None`(Python 丟例外),留有後製結果時也一樣。
#[test]
fn segment_seconds_is_none_without_audio() {
    assert_eq!(segment_seconds(&Segment::new(seg_id(0), "好")), None);
    let mut p = make(&[synth(0, "1.5", Some("0.5"), r#""speed": 1.0"#)], &[]);
    refresh_post(&mut p.segments[0]);
    p.segments[0].audio = None;
    assert_eq!(segment_seconds(&p.segments[0]), None);
    assert_eq!(layout(&p).duration, 0.0);
}

// ---------- 字幕 ----------

#[test]
fn short_segment_is_one_cue_covering_the_segment() {
    assert_eq!(
        one("今天來聊台灣夜市。", "2.0").cues,
        [Cue {
            segment: seg_id(0),
            start: 0.0,
            end: 2.0,
            text: "今天來聊台灣夜市".to_string()
        }]
    );
}

#[test]
fn cue_times_are_shared_by_character_count() {
    let text = "一二三四五六七八九十".repeat(3);
    let out = layout(&make(
        &[
            seg(0, "大家好。", "1.0", r#""speed": 1.0, "pause_after": 0.5"#),
            seg(1, &text, "3.0", r#""speed": 1.0"#),
        ],
        &[],
    ));
    let cues = &out.cues[1..];
    let times: Vec<_> = cues.iter().map(|c| (c.start, c.end)).collect();
    assert_eq!(times, [(1.5, 3.0), (3.0, 4.5)]); // 15 + 15 字 → 各 1.5 秒
    assert!(cues.iter().all(|c| c.segment == seg_id(1)));
    assert_eq!(texts(&out)[1..].concat(), text);
}

#[test]
fn long_segment_is_cut_after_the_comma_and_hides_it() {
    let out = one(
        "今天我們要聊的是台灣夜市的小吃文化,從士林到饒河街每一攤都有故事。",
        "4.0",
    );
    assert_eq!(
        texts(&out),
        [
            "今天我們要聊的是台灣夜市的小吃文化",
            "從士林到饒河街每一攤都有故事"
        ]
    );
    assert_eq!(out.cues[1].end, 4.0);
}

#[test]
fn very_long_segment_has_contiguous_cues() {
    let out = one(&"台".repeat(100), "10.0");
    assert_eq!(out.cues.len(), 5); // ceil(100 ÷ 24)
    assert_eq!((out.cues[0].start, out.cues[4].end), (0.0, 10.0));
    assert!(out.cues.windows(2).all(|w| w[0].end == w[1].start));
    let lens: Vec<_> = texts(&out).iter().map(|t| t.chars().count()).collect();
    assert!(lens.iter().all(|&n| n <= CUE_MAX_CHARS));
    assert_eq!(lens.iter().sum::<usize>(), 100);
}

/// 分時剛好 .5 毫秒時進位:30 字切成 15 + 15,片段長 1、5、1001 毫秒。
#[test]
fn cue_share_rounds_half_up() {
    let text = "一二三四五六七八九十".repeat(3);
    for (seconds, mid) in [("0.001", 0.001), ("0.005", 0.003), ("1.001", 0.501)] {
        let out = one(&text, seconds);
        assert_eq!(
            (out.cues[0].end, out.cues[1].start),
            (mid, mid),
            "{seconds}"
        );
    }
}

#[test]
fn cue_text_is_stripped_and_empty_cues_are_dropped() {
    // 只有標點:沒有字幕,片段照樣佔時間
    let out = one("，。、", "1.0");
    assert!(out.cues.is_empty());
    assert_eq!(out.duration, 1.0);
    // 去完標點不再去空白:「好」+ 換行 + 逗號 → 「好」+ 換行(事實 N)
    assert_eq!(texts(&one("好\\n，", "1.0")), ["好\n"]);
    // 先去頭尾空白(含 U+00A0),再去尾端標點與 CUE_TRIM 內的空白;頭端標點與句尾「！」保留
    assert_eq!(
        texts(&one("\u{A0}，好，\u{3000}。\u{A0}\\n", "1.0")),
        ["，好"]
    );
    assert_eq!(texts(&one("好\u{A0}。", "1.0")), ["好\u{A0}"]);
    assert_eq!(texts(&one("好！。", "1.0")), ["好！"]);
    // 第一段全是標點:不輸出,但時間照樣往前推(15 + 15 字)
    let out = one(&format!("{}{}", "，".repeat(15), "好".repeat(15)), "3.0");
    assert_eq!(out.cues.len(), 1);
    let only = &out.cues[0];
    assert!(only.start > 0.0);
    assert_eq!(only.end, 3.0);
}

#[test]
fn zero_second_audio_still_has_a_cue() {
    let out = one("好。", "0");
    assert_eq!(
        out.cues,
        [Cue {
            segment: seg_id(0),
            start: 0.0,
            end: 0.0,
            text: "好".to_string()
        }]
    );
    assert_eq!(out.duration, 0.0);
}

// ---------- 畫面軌 ----------

#[test]
fn image_without_end_fills_the_whole_duration() {
    let out = layout(&make(
        &[
            seg(0, "大家好。", "2.0", r#""speed": 1.0, "break": "sentence""#),
            seg(1, "大家好。", "1.0", r#""speed": 1.0"#),
        ],
        &[image(0, IMG, "0.0", "null")],
    ));
    assert_eq!(out.duration, 3.4);
    assert_eq!(
        out.images,
        [ImageSpan {
            id: img_id(0),
            file: IMG.to_string(),
            start: 0.0,
            end: 3.4
        }]
    );
}

/// 場景「圖片截到總長」。
#[test]
fn images_are_clipped_to_the_duration() {
    let out = layout(&make(
        &[seg(0, "大家好。", "5.0", r#""speed": 1.0"#)],
        &[
            image(0, IMG, "0.0", "3.0"),
            image(1, IMG2, "3.0", "9.0"),  // 終點超出 → 截到 5.0
            image(2, IMG, "5.0", "6.0"),   // 起點等於總長 → 不輸出
            image(3, IMG, "7.0", "null"),  // 起點超過總長 → 不輸出
            image(4, IMG, "1e20", "null"), // 極大的起點 → 不輸出
        ],
    ));
    assert_eq!(image_spans(&out), [(IMG, 0.0, 3.0), (IMG2, 3.0, 5.0)]);
}

#[test]
fn images_are_sorted_by_start_and_ties_keep_their_order() {
    let ids = |images: &[String]| -> Vec<String> {
        layout(&make(
            &[seg(0, "大家好。", "4.0", r#""speed": 1.0"#)],
            images,
        ))
        .images
        .into_iter()
        .map(|m| m.id)
        .collect()
    };
    assert_eq!(
        ids(&[
            image(0, IMG2, "2.0", "null"),
            image(1, IMG, "0.0", "2.0"),
            image(2, IMG, "2.0", "3.0"),
        ]),
        [img_id(1), img_id(0), img_id(2)]
    );
    // -0.0 與 0.0 相等,保持原順序
    let signed = [image(0, IMG, "0.0", "1.0"), image(1, IMG, "-0.0", "2.0")];
    assert_eq!(ids(&signed), [img_id(0), img_id(1)]);
}

/// 起點 -0.0 輸出 0.0(不是 -0.0)。
#[test]
fn negative_zero_start_becomes_positive_zero() {
    let p = make(
        &[seg(0, "大家好。", "4.0", r#""speed": 1.0"#)],
        &[image(0, IMG, "-0.0", "null")],
    );
    assert!(p.images[0].start.is_sign_negative());
    let start = layout(&p).images[0].start;
    assert_eq!(start, 0.0);
    assert!(start.is_sign_positive());
}

#[test]
fn layout_does_not_change_the_project() {
    let p = make(
        &[seg(0, "大家好。", "2.0", r#""speed": 1.0"#)],
        &[image(0, IMG, "0.0", "null")],
    );
    let before = p.clone();
    assert_eq!(layout(&p), layout(&p));
    assert_eq!(p, before);
}

// ---------- D-1:極大與非有限值不 panic ----------

/// 場景「極大長度不中止程式」:後製長度 1e306 秒通過驗證,Python 在轉毫秒時丟 `OverflowError`。
#[test]
fn huge_length_does_not_panic() {
    let long = "一二三四五六七八九十".repeat(50);
    for seconds in ["1e16", "1e306"] {
        let mut p = make(
            &[
                synth(0, "1.0", Some(seconds), r#""pause_after": 1.0"#),
                synth(1, "1.0", Some(seconds), r#""pause_after": 1.0"#),
                seg(2, &long, "3.0", r#""speed": 1.0"#),
            ],
            &[image(0, IMG, "0.0", "null")],
        );
        p.segments[0].text = long.clone();
        for s in &mut p.segments[..2] {
            refresh_post(s);
        }
        let out = layout(&p);
        assert_eq!(out.segments.len(), 3, "{seconds}");
        assert!(out.duration > 1e15, "{seconds}");
    }
}

/// 跳過驗證手工組出的 `NaN`、無限大與語速 0:不 panic(數值不保證有意義)。
#[test]
fn non_finite_values_do_not_panic() {
    let long = "一二三四五六七八九十".repeat(5);
    let values = [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 0.0, -1e300];
    for speed in values {
        for pause in values {
            let mut p = make(
                &[
                    seg(0, &long, "1.0", r#""speed": 1.0"#),
                    seg(1, &long, "0.0", r#""speed": 1.0"#),
                    seg(2, &long, "1.0", r#""speed": 1.0"#),
                ],
                &[image(0, IMG, "0.0", "null"), image(1, IMG, "0.0", "1.0")],
            );
            for s in &mut p.segments {
                s.speed = Some(speed);
                s.pause_after = Some(pause);
            }
            p.images[0].start = pause;
            p.images[1].end = Some(speed);
            assert_eq!(layout(&p).segments.len(), 3, "{speed} {pause}");
        }
    }
}

/// 圖片起點含 `NaN`(代決 6 的固定資料:30 張,第 i 張在 i 為 3 的倍數時是 `NaN`,其餘為 `(i * 7) % 30`):
/// 不 panic,非 `NaN` 依起點排序,`NaN` 排在最後且保持原順序。
/// 比較函式寫成 `partial_cmp(..).unwrap_or(Equal)` 時,這組資料會讓 `sort_by` panic。
#[test]
fn nan_image_starts_sort_last_without_panic() {
    let images: Vec<String> = (0..30).map(|i| image(i, IMG, "0.0", "null")).collect();
    let mut p = make(&[seg(0, "大家好。", "60.0", r#""speed": 1.0"#)], &images);
    for (i, m) in p.images.iter_mut().enumerate() {
        m.start = if i % 3 == 0 {
            f64::NAN
        } else {
            ((i * 7) % 30) as f64
        };
    }
    let mut want: Vec<usize> = (0..30).filter(|i| i % 3 != 0).collect();
    want.sort_by_key(|i| (i * 7) % 30); // 20 個起點彼此不同
    want.extend((0..30).filter(|i| i % 3 == 0));
    let got: Vec<String> = layout(&p).images.into_iter().map(|m| m.id).collect();
    assert_eq!(got, want.into_iter().map(img_id).collect::<Vec<_>>());
}
