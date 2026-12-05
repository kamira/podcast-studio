//! 模型清單(CHG-20261202-01 代決 7;事實 C、F)。
//!
//! 常數表,不讀外部設定檔。每列 = 角色鍵、角色顯示名、Ollama 名稱(`settings.py` `DEFAULTS["roles"]` 的原字串,
//! 供之後把設定資料庫的角色設定對應到檔案)、檔名、位元組數、SHA-256、來源 repo 與修訂版號、授權識別。
//! `reason_heavy`(27B)不列入(代決 7、確認閘 Q7)。

use crate::error::{Error, Result};

/// 清單中的一個模型。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ModelEntry {
    /// 角色鍵(`reason` / `taiwan`)。
    pub role: &'static str,
    /// 角色顯示名(訊息用)。
    pub display_name: &'static str,
    /// Ollama 名稱(`settings.py` 的預設值原字串)。
    pub ollama_name: &'static str,
    /// 模型目錄內的檔名。
    pub file_name: &'static str,
    /// 位元組數。
    pub size: u64,
    /// SHA-256(小寫十六進位)。
    pub sha256: &'static str,
    /// 來源(Hugging Face repo)。
    pub source_repo: &'static str,
    /// 來源 repo 的修訂版號(使用者 2026-12-05 下載時的 Hugging Face commit;T2 test (5),T3 填入)。
    pub revision: Option<&'static str>,
    /// 授權識別(Hugging Face 模型卡的 license 欄或上游授權)。
    pub license: &'static str,
    /// 對話範本([`crate::chat::render`];對齊該 GGUF 內嵌的 `tokenizer.chat_template`)。
    pub template: ChatTemplate,
}

/// 對話範本種類(T3 補記:`llama-cpp-2` 0.1.161 不提供 Jinja 範本,改以手寫重現,見 [`crate::chat`])。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChatTemplate {
    /// Qwen3.5(ChatML 型,含 `enable_thinking` 思考開關)。
    Qwen35,
    /// Llama-Breeze2(Llama 3.1 型,system 段含 `Cutting Knowledge Date` 與 `Today Date` 兩行)。
    Breeze2,
}

impl ChatTemplate {
    /// 手寫重現所依據的 GGUF 內嵌範本(`tokenizer.chat_template` 全文)的 SHA-256;載入時比對,不同就拒絕載入。
    pub fn embedded_sha256(self) -> &'static str {
        match self {
            Self::Qwen35 => "a4aee8afcf2e0711942cf848899be66016f8d14a889ff9ede07bca099c28f715",
            Self::Breeze2 => "5816fce10444e03c2e9ee1ef8a4a1ea61ae7e69e438613f3b17b69d0426223a4",
        }
    }
}

/// 模型清單(角色順序固定:寫稿、潤飾)。
pub const CATALOG: &[ModelEntry] = &[
    ModelEntry {
        role: "reason",
        display_name: "寫稿",
        ollama_name: "hf.co/HauhauCS/Qwen3.5-9B-Uncensored-HauhauCS-Aggressive:Q4_K_M",
        file_name: "Qwen3.5-9B-Uncensored-HauhauCS-Aggressive-Q4_K_M.gguf",
        size: 5_627_044_224,
        sha256: "2ca636d9e81d3d23ca9b60c234fe185d30ec082eeba69ce770fdb0c76559a4f5",
        source_repo: "HauhauCS/Qwen3.5-9B-Uncensored-HauhauCS-Aggressive",
        revision: Some("0a41c68809d375475f954be12ba7c40efa56c2a9"),
        license: "apache-2.0",
        template: ChatTemplate::Qwen35,
    },
    ModelEntry {
        role: "taiwan",
        display_name: "潤飾",
        ollama_name: "hf.co/mradermacher/Llama-Breeze2-8B-Instruct-text-only-GGUF:Q4_K_M",
        file_name: "Llama-Breeze2-8B-Instruct-text-only.Q4_K_M.gguf",
        size: 4_920_738_272,
        sha256: "1f6da401299ed64396795ebd5e3514875fa8020ce9251a61ad37c02d15ecf237",
        source_repo: "mradermacher/Llama-Breeze2-8B-Instruct-text-only-GGUF",
        revision: Some("8938b48a0b7a442c4843275ccfc79212d20d0e79"),
        // 量化 repo 與其 base model 未填授權;上游 MediaTek-Research/Llama-Breeze2-8B-Instruct 為 llama3.2(事實 F)
        license: "llama3.2",
        template: ChatTemplate::Breeze2,
    },
];

/// 以角色鍵取清單條目;不在清單中回 [`Error::UnknownRole`]。
pub fn entry(role: &str) -> Result<&'static ModelEntry> {
    CATALOG
        .iter()
        .find(|e| e.role == role)
        .ok_or_else(|| Error::UnknownRole {
            role: role.to_string(),
        })
}
