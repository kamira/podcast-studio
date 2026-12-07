//! 字幕常數與切分(`timeline.py` 35~68 行;CHG-20261207-02 T1,L1)。
//!
//! 對應 `features/timeline_rust.feature`「長句切成多段字幕」「切點靠向標點」「切點剛好在一半時取偶數」。
//! 預期值為 Python `timeline.split_cue_text` 的結果;與 Python 的逐案比對在 `crates/parity/tests/timeline_parity.rs`。

use timeline::{CUE_BREAKS, CUE_MAX_CHARS, CUE_SNAP, CUE_TRIM, split_cue_text};

/// `n` 個彼此不同、都不是標點的字(U+4E00 起)。
fn plain(n: usize) -> String {
    (0x4E00u32..)
        .filter_map(char::from_u32)
        .take(n)
        .collect::<String>()
}

/// `n` 個字,其中第 `at` 個(1 起算;切點 = 該字之後)換成指定字元。
fn with_marks(n: usize, marks: &[(usize, char)]) -> String {
    let mut chars: Vec<char> = plain(n).chars().collect();
    for &(at, c) in marks {
        chars[at - 1] = c;
    }
    chars.into_iter().collect()
}

/// 各段字數(碼位)。
fn lens(text: &str) -> Vec<usize> {
    split_cue_text(text)
        .iter()
        .map(|p| p.chars().count())
        .collect()
}

#[test]
fn constants_match_python() {
    assert_eq!(CUE_MAX_CHARS, 24);
    assert_eq!(CUE_SNAP, 4);
    let codes = |set: &[char]| {
        let mut v: Vec<u32> = set.iter().map(|&c| u32::from(c)).collect();
        v.sort_unstable();
        v
    };
    // ，、,;；:：…—　(U+3000)、半形空白、tab
    assert_eq!(
        codes(&CUE_BREAKS),
        [
            0x09, 0x20, 0x2C, 0x3A, 0x3B, 0x2014, 0x2026, 0x3000, 0x3001, 0xFF0C, 0xFF1A, 0xFF1B
        ]
    );
    // 。，、,.;；:：　(U+3000)、半形空白、tab
    assert_eq!(
        codes(&CUE_TRIM),
        [
            0x09, 0x20, 0x2C, 0x2E, 0x3A, 0x3B, 0x3000, 0x3001, 0x3002, 0xFF0C, 0xFF1A, 0xFF1B
        ]
    );
}

#[test]
fn short_text_stays_in_one_piece() {
    assert_eq!(split_cue_text(""), [""]);
    for n in [1, 23, 24] {
        let text = plain(n);
        assert_eq!(split_cue_text(&text), [text.as_str()]);
    }
    // 24 字以內即使有標點也不切
    assert_eq!(lens(&with_marks(24, &[(12, '，')])), [24]);
}

/// 場景「切點剛好在一半時取偶數」:25 字的理想切點 12.5 → 12(0.5 進位會是 13)。
#[test]
fn cut_at_exact_half_rounds_to_even() {
    let text = plain(25);
    let parts = split_cue_text(&text);
    assert_eq!(lens(&text), [12, 13]);
    assert_eq!(parts.concat(), text);
    // 13.5 → 14(取偶數不是一律捨去)
    assert_eq!(lens(&plain(27)), [14, 13]);
}

/// 場景「長句切成多段字幕」:50 字切成 17、16、17。
#[test]
fn long_text_without_punctuation_is_split_evenly() {
    let text = plain(50);
    assert_eq!(lens(&text), [17, 16, 17]);
    assert_eq!(split_cue_text(&text).concat(), text);
    assert_eq!(lens(&plain(48)), [24, 24]);
    assert_eq!(lens(&plain(49)), [16, 17, 16]);
    assert_eq!(lens(&plain(51)), [17, 17, 17]);
    assert_eq!(lens(&plain(73)), [18, 18, 19, 18]);
    assert_eq!(lens(&plain(500)).len(), 21);
}

/// 場景「切點靠向標點」:30 字的理想切點是 15,前後各 2 字都有逗號時取較後面的 17。
#[test]
fn cut_snaps_to_nearby_punctuation() {
    assert_eq!(lens(&plain(30)), [15, 15]);
    assert_eq!(lens(&with_marks(30, &[(13, '，'), (17, '，')])), [17, 13]);
    // 較近的優先
    assert_eq!(lens(&with_marks(30, &[(14, '，'), (17, '，')])), [14, 16]);
    // 剛好 4 字:靠過去;5 字:不靠
    assert_eq!(lens(&with_marks(30, &[(11, '，')])), [11, 19]);
    assert_eq!(lens(&with_marks(30, &[(19, '，')])), [19, 11]);
    assert_eq!(lens(&with_marks(30, &[(10, '，')])), [15, 15]);
    assert_eq!(lens(&with_marks(30, &[(20, '，')])), [15, 15]);
}

#[test]
fn only_break_characters_attract_the_cut() {
    for c in CUE_BREAKS {
        assert_eq!(lens(&with_marks(30, &[(13, c)])), [13, 17], "{c:?}");
    }
    // 句號在 CUE_TRIM、不在 CUE_BREAKS;換行與 U+00A0 兩者都不在
    for c in ['。', '.', '！', '？', '\n', '\u{A0}'] {
        assert_eq!(lens(&with_marks(30, &[(13, c)])), [15, 15], "{c:?}");
    }
}

/// 上下限:每段最多 24 字、剩下的字也要裝得進剩下的段數;前一刀靠向標點會移動下一刀的上限。
#[test]
fn bounds_limit_the_cut_and_follow_the_previous_cut() {
    // 48 字只有一種切法,附近的標點不能移動切點
    assert_eq!(lens(&with_marks(48, &[(22, '，')])), [24, 24]);
    // 70 字:第一刀只能在 22~24;標點在 21 不能靠過去,在 22 可以
    assert_eq!(lens(&plain(70)), [23, 24, 23]);
    assert_eq!(lens(&with_marks(70, &[(21, '，')])), [23, 24, 23]);
    // 第一刀靠到 22 後,第二刀上限變成 46(理想切點是 47)
    assert_eq!(lens(&with_marks(70, &[(22, '，')])), [22, 24, 24]);
    // 第二刀的標點在 48:第一刀在 23 時超過上限,第一刀靠到 24 後才到得了
    assert_eq!(lens(&with_marks(70, &[(48, '，')])), [23, 24, 23]);
    assert_eq!(
        lens(&with_marks(70, &[(24, '，'), (48, '，')])),
        [24, 24, 22]
    );
}

#[test]
fn length_and_cuts_count_code_points() {
    // BMP 外字元每個算 1 字(UTF-8 為 4 個位元組)
    let emoji = "😀".repeat(25);
    assert_eq!(lens(&emoji), [12, 13]);
    assert_eq!(split_cue_text(&emoji)[0], "😀".repeat(12));
    assert_eq!(lens(&"𠀀".repeat(24)), [24]);
    // 組合字:基底字與組合記號各算 1 字,切點可能落在兩者中間(Python 相同)
    let combining = "e\u{301}".repeat(15);
    let parts = split_cue_text(&combining);
    assert_eq!(lens(&combining), [15, 15]);
    assert!(parts[1].starts_with('\u{301}'));
    assert_eq!(parts.concat(), combining);
}

/// 1~500 字(沒有標點、逗號相間、每 7 字一個逗號):串接後等於原文,每段 1~24 字,段數為 ceil(字數 ÷ 24)。
#[test]
fn pieces_always_join_back_and_stay_within_limit() {
    for n in 1..=500usize {
        for every in [0, 2, 7] {
            let marks: Vec<(usize, char)> = (1..=n)
                .filter(|i| every != 0 && i % every == 0)
                .map(|i| (i, ','))
                .collect();
            let text = with_marks(n, &marks);
            assert_eq!(
                split_cue_text(&text).concat(),
                text,
                "{n} 字、every={every}"
            );
            let l = lens(&text);
            assert_eq!(l.len(), n.div_ceil(CUE_MAX_CHARS), "{n} 字、every={every}");
            assert!(
                l.iter().all(|x| (1..=CUE_MAX_CHARS).contains(x)),
                "{n} 字、every={every}:{l:?}"
            );
        }
    }
}
