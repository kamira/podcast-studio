//! 字幕常數與切分(Python `timeline.py` 的 `CUE_*` 與 `split_cue_text`)。
//!
//! 字數與切點一律以 Unicode 碼位計(Python `len(str)` 與字串索引),不以位元組計。

use std::cmp::Reverse;

use project::pystr::char_len;

/// 每段字幕最多字數。
pub const CUE_MAX_CHARS: usize = 24;
/// 切點可以為了靠向標點而移動的最大字數。
pub const CUE_SNAP: usize = 4;
/// 切點優先放在這些字元之後(Python 為 `frozenset`,順序沒有意義)。
pub const CUE_BREAKS: [char; 12] = [
    '，', '、', ',', ';', '；', ':', '：', '…', '—', '\u{3000}', ' ', '\t',
];
/// 字幕顯示文字去掉的尾端字元(Python `str.rstrip` 的字元集合,順序沒有意義)。
pub const CUE_TRIM: [char; 12] = [
    '。', '，', '、', ',', '.', ';', '；', ':', '：', '\u{3000}', ' ', '\t',
];

/// Python `round(num / den)`(`den` > 0):最接近的整數,剛好一半時取偶數。
///
/// 以整數運算,不經浮點;片段文字最多 500 字,在這個範圍內與 Python 的浮點除法結果相同
/// (1~500 字逐一比對見 `crates/parity/tests/timeline_parity.rs`)。
fn div_round_half_even(num: usize, den: usize) -> usize {
    let (q, r) = (num / den, num % den);
    let up = 2 * r > den || (2 * r == den && q % 2 == 1);
    q + usize::from(up)
}

/// 把片段文字切成每段 ≤ [`CUE_MAX_CHARS`] 字的字幕文字(原文不增刪,串接後等於原文;空字串回一段空字串)。
///
/// 超過上限時切成 ceil(字數 ÷ 上限) 段;切點取平均分配的理想位置,前後 [`CUE_SNAP`] 字內有 [`CUE_BREAKS`] 時
/// 移到最近的一個之後,等距取較後面的。
pub fn split_cue_text(text: &str) -> Vec<&str> {
    let n_chars = char_len(text);
    if n_chars <= CUE_MAX_CHARS {
        return vec![text];
    }
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let n = n_chars.div_ceil(CUE_MAX_CHARS);
    let mut out = Vec::with_capacity(n);
    let (mut prev, mut prev_byte) = (0, 0);
    for k in 1..n {
        let left = n - k; // 切點之後還要分出的段數
        // 字數 > 上限 × (n - 1) ≥ 上限 × left,減法不會是負的
        let lo = (prev + 1).max(n_chars - CUE_MAX_CHARS * left);
        let hi = (prev + CUE_MAX_CHARS).min(n_chars - left);
        let ideal = div_round_half_even(k * n_chars, n).max(lo).min(hi);
        let cut = (lo.max(ideal.saturating_sub(CUE_SNAP))..=hi.min(ideal + CUE_SNAP))
            .filter(|&c| CUE_BREAKS.contains(&chars[c - 1].1))
            .min_by_key(|&c| (c.abs_diff(ideal), Reverse(c)))
            .unwrap_or(ideal);
        // 切點之後至少還有 left 個字,cut 一定在字串內
        let cut_byte = chars[cut].0;
        out.push(&text[prev_byte..cut_byte]);
        (prev, prev_byte) = (cut, cut_byte);
    }
    out.push(&text[prev_byte..]);
    out
}
