//! L1:思考段去除與 Python `chat()` 後處理等義(CHG-20261202-01 T3;三平台執行)。
//!
//! 契約:`re.sub(r"<think>.*?</think>", "", text, flags=re.S).strip()`(`taiwan_ai.py` `chat()`,事實 B)——
//! 最短匹配、跨行、多段、未閉合不去除、大小寫有別,前後空白以 Python `str.strip()` 的字元集去除。
//! 每個預期值都先以 CPython 3.11 實跑上列運算式取得(2026-12-05,T3 施工者)。

use llm::post::strip_think;

fn check(input: &str, expected: &str) {
    assert_eq!(strip_think(input), expected, "輸入:{input:?}");
}

#[test]
fn 多段思考段以最短匹配各自去除() {
    check("a<think>x</think>b<think>y</think>c", "abc");
}

#[test]
fn 跨行思考段與前後空白一併去除() {
    check("<think>\nfoo\nbar\n</think>\n\n答案\n", "答案");
    check("\r\n<think>a\r\nb</think>\r\n回答\r\n", "回答");
}

#[test]
fn 未閉合的思考段不去除() {
    check("<think>abc", "<think>abc");
    check("答<think>x", "答<think>x");
}

#[test]
fn 結束標記在開始標記之前時只去除成對的部分() {
    check("x</think>y<think>z</think>w", "x</think>yw");
}

#[test]
fn 巢狀時從第一個開始標記到第一個結束標記() {
    check("<think>a<think>b</think>c</think>d", "c</think>d");
}

#[test]
fn 空的思考段去除後為空字串() {
    check("<think></think>", "");
    check("", "");
}

#[test]
fn 標記大小寫有別() {
    check("<THINK>x</THINK>y", "<THINK>x</THINK>y");
}

#[test]
fn 前後空白依_python_strip_字元集() {
    // U+3000、U+001C、U+0085、U+00A0、U+001F 都是 Python 的空白(Rust char::is_whitespace 不含 U+001C~U+001F)
    check("\u{3000}\u{1c} 答 \u{85}\u{a0}\u{1f}", "答");
    // U+200B 不是 Python 的空白,保留
    check("\u{200b}答\u{200b}", "\u{200b}答\u{200b}");
}
