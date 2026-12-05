//! 模型輸出的後處理(CHG-20261202-01 代決 9;`taiwan_ai.py` `chat()` 回傳前的一行,事實 B)。
//!
//! 與 `re.sub(r"<think>.*?</think>", "", text, flags=re.S).strip()` 等義,以手寫比對重現、不引入 regex crate
//! (沿用 CHG-20261128-01 代決 8 的做法):
//! - 由左到右找 `<think>`,再找它之後第一個 `</think>`(最短匹配、`re.S` 下 `.` 也比對換行),整段去除後從
//!   `</think>` 之後繼續找;找不到結束標記時該處(含)以後全部保留(未閉合不去除)。標記大小寫有別。
//! - 前後空白以 Python `str.strip()` 的字元集去除([`project::pystr::py_strip`];含 U+001C~U+001F、U+0085、
//!   U+00A0、U+3000,與 Rust `char::is_whitespace` 不同)。

const OPEN: &str = "<think>";
const CLOSE: &str = "</think>";

/// 去除思考段並以 Python `str.strip()` 去除前後空白。
pub fn strip_think(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find(OPEN) {
        let after_open = &rest[open + OPEN.len()..];
        let Some(close) = after_open.find(CLOSE) else {
            break;
        };
        out.push_str(&rest[..open]);
        rest = &after_open[close + CLOSE.len()..];
    }
    out.push_str(rest);
    project::pystr::py_strip(&out).to_string()
}
