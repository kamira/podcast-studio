//! L1:模型清單(CHG-20261202-01 T2;三平台執行)。
//!
//! 契約:兩個角色的檔名、位元組數、SHA-256 與 CHG 事實 F 相同;Ollama 名稱與 repo 根目錄 `settings.py`
//! `DEFAULTS["roles"]` 的原字串相同(以文字讀取 `settings.py`,不 import Python);`reason_heavy` 不在清單(代決 7、
//! 確認閘 Q7);未知角色的訊息與 Python `_role()` 的 `KeyError` 相同。

use std::path::Path;

use llm::catalog::{self, CATALOG, ChatTemplate, ModelEntry};
use llm::error::Error;

/// 自 `settings.py` 原文取出 `DEFAULTS["roles"][role]["model"]` 的字串(該角色區塊內第一個 `"model": "…"`)。
fn settings_model_name(role: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../settings.py");
    let text = std::fs::read_to_string(&path).expect("讀不到 repo 根目錄的 settings.py");
    let roles_at = text
        .find("\"roles\": {")
        .expect("settings.py 沒有 \"roles\"");
    let key = format!("\"{role}\": {{");
    let role_at = roles_at + text[roles_at..].find(&key).expect("settings.py 沒有該角色");
    let marker = "\"model\": \"";
    let model_at =
        role_at + text[role_at..].find(marker).expect("角色區塊沒有 model") + marker.len();
    let end = model_at + text[model_at..].find('"').expect("model 字串未結束");
    text[model_at..end].to_string()
}

fn entry(role: &str) -> &'static ModelEntry {
    catalog::entry(role).unwrap_or_else(|e| panic!("{role}:{e}"))
}

#[test]
fn 清單只有寫稿與潤飾兩個角色() {
    let roles: Vec<&str> = CATALOG.iter().map(|e| e.role).collect();
    assert_eq!(roles, ["reason", "taiwan"]);
}

#[test]
fn 寫稿模型與事實f相同() {
    let e = entry("reason");
    assert_eq!(e.display_name, "寫稿");
    assert_eq!(
        e.file_name,
        "Qwen3.5-9B-Uncensored-HauhauCS-Aggressive-Q4_K_M.gguf"
    );
    assert_eq!(e.size, 5_627_044_224);
    assert_eq!(
        e.sha256,
        "2ca636d9e81d3d23ca9b60c234fe185d30ec082eeba69ce770fdb0c76559a4f5"
    );
    assert_eq!(
        e.source_repo,
        "HauhauCS/Qwen3.5-9B-Uncensored-HauhauCS-Aggressive"
    );
    assert_eq!(e.license, "apache-2.0");
    // T2 test (5):使用者 2026-12-05 下載後由主 session 查證的 repo 修訂版號
    assert_eq!(
        e.revision,
        Some("0a41c68809d375475f954be12ba7c40efa56c2a9")
    );
    assert_eq!(e.template, ChatTemplate::Qwen35);
}

#[test]
fn 潤飾模型與事實f相同() {
    let e = entry("taiwan");
    assert_eq!(e.display_name, "潤飾");
    assert_eq!(
        e.file_name,
        "Llama-Breeze2-8B-Instruct-text-only.Q4_K_M.gguf"
    );
    assert_eq!(e.size, 4_920_738_272);
    assert_eq!(
        e.sha256,
        "1f6da401299ed64396795ebd5e3514875fa8020ce9251a61ad37c02d15ecf237"
    );
    assert_eq!(
        e.source_repo,
        "mradermacher/Llama-Breeze2-8B-Instruct-text-only-GGUF"
    );
    assert_eq!(e.license, "llama3.2");
    assert_eq!(
        e.revision,
        Some("8938b48a0b7a442c4843275ccfc79212d20d0e79")
    );
    assert_eq!(e.template, ChatTemplate::Breeze2);
}

#[test]
fn 兩檔合計位元組數與事實f相同() {
    let total: u64 = CATALOG.iter().map(|e| e.size).sum();
    assert_eq!(total, 10_547_782_496);
}

#[test]
fn ollama名稱與settings_py的預設值相同() {
    for e in CATALOG {
        assert_eq!(
            e.ollama_name,
            settings_model_name(e.role),
            "角色 {}",
            e.role
        );
    }
}

#[test]
fn 雜湊為64個小寫十六進位字元() {
    for e in CATALOG {
        assert_eq!(e.sha256.len(), 64, "{}", e.role);
        assert!(
            e.sha256
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)),
            "{}",
            e.role
        );
    }
}

#[test]
fn reason_heavy不在清單() {
    assert!(CATALOG.iter().all(|e| e.role != "reason_heavy"));
    let err = catalog::entry("reason_heavy").unwrap_err();
    assert_eq!(err.to_string(), "未知的模型角色:reason_heavy");
}

#[test]
fn 未知角色的訊息與python相同() {
    let err = catalog::entry("code").unwrap_err();
    assert!(matches!(err, Error::UnknownRole { .. }));
    assert_eq!(err.to_string(), "未知的模型角色:code");
}
