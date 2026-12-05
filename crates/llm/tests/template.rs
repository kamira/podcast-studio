//! L2 替代:範本套用後的提示字串(CHG-20261202-01 T3 代決 9)。
//!
//! 預期字串(`tests/fixtures/template/*.txt`)不是由本 crate 產生:T3 施工者 2026-12-05 以兩個模型 GGUF 內嵌的
//! `tokenizer.chat_template` 全文,在 WSL Ubuntu 以 Python `jinja2` 3.1.6(`trim_blocks`、`lstrip_blocks`,與
//! Hugging Face `apply_chat_template` 相同)渲染,`strftime_now` 固定回 `05 Dec 2026`,渲染結果去掉開頭的 BOS
//! (與 llama.cpp `common_chat_templates_apply` 相同)後寫入。兩個模型 × system 有 / 無 × think 未指定 / 開 / 關
//! 共 12 個。
//!
//! - 不需要模型檔的比對在三平台執行。
//! - `#[ignore]` 的測試讀真實模型檔(只讀詞彙表),確認 GGUF 內嵌範本的 SHA-256 與 [`ChatTemplate::embedded_sha256`]
//!   相同——範本若改變,手寫重現就要重新覆核。只在 Windows 開發機以 `LLM_TEST_MODELS_DIR` 指定模型目錄執行。

use std::path::{Path, PathBuf};

use llm::catalog::{self, ChatTemplate};
use llm::chat::{self, Date, Think};

const SYSTEM: &str = "  你是節目主持人。\n";
const PROMPT: &str = "\n請寫一段開場白,介紹今天的主題。 ";
const TODAY: Date = Date {
    year: 2026,
    month: 12,
    day: 5,
};

fn fixture(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/template")
        .join(format!("{name}.txt"));
    // Windows 上 git 的 `core.autocrlf=true`(GitHub Actions windows 格預設)會把 fixture 換成 CRLF;
    // fixture 一律以 LF 產生,這裡只還原 fixture 端,渲染結果不正規化(手寫範本若產生 CRLF 仍會失敗)。
    std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("讀不到 {}:{e}", path.display()))
        .replace("\r\n", "\n")
}

fn check(template: ChatTemplate, tag: &str) {
    for (sys_tag, system) in [("system", SYSTEM), ("nosystem", "")] {
        for (think_tag, think) in [
            ("unset", Think::Unset),
            ("on", Think::On),
            ("off", Think::Off),
        ] {
            let name = format!("{tag}-{sys_tag}-{think_tag}");
            let got = chat::render(template, &chat::messages(PROMPT, system), think, TODAY);
            assert_eq!(got.text, fixture(&name), "{name}");
        }
    }
}

#[test]
fn qwen35_範本與_gguf_內嵌範本的渲染結果相同() {
    check(ChatTemplate::Qwen35, "qwen35");
}

#[test]
fn breeze2_範本與_gguf_內嵌範本的渲染結果相同() {
    check(ChatTemplate::Breeze2, "breeze2");
}

#[test]
fn qwen35_思考開啟時輸出前綴為開始標記() {
    let m = chat::messages("p", "");
    for think in [Think::Unset, Think::On] {
        let p = chat::render(ChatTemplate::Qwen35, &m, think, TODAY);
        assert_eq!(p.output_prefix, "<think>\n");
        assert!(!p.add_bos);
    }
    let p = chat::render(ChatTemplate::Qwen35, &m, Think::Off, TODAY);
    assert_eq!(p.output_prefix, "");
}

#[test]
fn breeze2_忽略思考開關並在開頭加_bos() {
    let m = chat::messages("p", "s");
    let unset = chat::render(ChatTemplate::Breeze2, &m, Think::Unset, TODAY);
    for think in [Think::On, Think::Off] {
        assert_eq!(chat::render(ChatTemplate::Breeze2, &m, think, TODAY), unset);
    }
    assert!(unset.add_bos);
    assert_eq!(unset.output_prefix, "");
}

#[test]
fn jinja_trim_只去除_ascii_空白() {
    // llama.cpp 的 Jinja `trim` 以 C isspace 逐位元組判斷:U+3000 不去除
    let m = chat::messages("\u{3000}題目\u{3000}", "");
    let p = chat::render(ChatTemplate::Qwen35, &m, Think::Off, TODAY);
    assert!(
        p.text
            .contains("<|im_start|>user\n\u{3000}題目\u{3000}<|im_end|>")
    );
}

#[test]
fn 日期換算與_strftime_格式() {
    assert_eq!(
        Date::from_days_since_epoch(0),
        Date {
            year: 1970,
            month: 1,
            day: 1
        }
    );
    // 2026-12-05 = 第 20792 天;2000-02-29 = 第 11016 天
    assert_eq!(Date::from_days_since_epoch(20_792), TODAY);
    assert_eq!(
        Date::from_days_since_epoch(11_016),
        Date {
            year: 2000,
            month: 2,
            day: 29
        }
    );
    assert_eq!(TODAY.strftime_d_b_y(), "05 Dec 2026");
}

/// 測試用的模型目錄(只限測試讀取 `LLM_TEST_MODELS_DIR`;產品程式不讀環境變數,代決 7)。
fn test_models_dir() -> PathBuf {
    PathBuf::from(
        std::env::var_os("LLM_TEST_MODELS_DIR").expect("請以 LLM_TEST_MODELS_DIR 指定模型目錄"),
    )
}

#[test]
#[ignore = "需要模型檔:Windows 開發機以 LLM_TEST_MODELS_DIR 指定模型目錄執行"]
fn gguf_內嵌範本的雜湊與手寫重現的依據相同() {
    let dir = test_models_dir();
    for e in catalog::CATALOG {
        let got = llm::engine::embedded_template_sha256(&dir.join(e.file_name))
            .unwrap_or_else(|err| panic!("{}:{err}", e.role));
        println!("{} 內嵌範本 SHA-256 {got}", e.role);
        assert_eq!(got, e.template.embedded_sha256(), "{}", e.role);
    }
}
