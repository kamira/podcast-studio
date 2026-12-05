//! 內建語言模型引擎(CHG-20261202-01;`taiwan_ai.chat` / `unload_llms` 的 Rust 版)。
//!
//! 語言模型推理引擎 llama.cpp 以 `llama-cpp-2` 在行程內載入,模型檔(GGUF)放在安裝目錄 `models/`,
//! 執行期不建立任何網路連線、不開監聽埠(代決 2)。Python 網頁版、MCP 與治理工具過渡期照舊用 Ollama。
//!
//! 模組:
//! - [`catalog`]:模型清單(角色 ↔ Ollama 名稱 ↔ 檔名 / 大小 / SHA-256 / 來源 / 授權 / 對話範本,代決 7)。
//! - [`models_dir`]:模型目錄決定順序、載入前檢查與完整 SHA-256 核對(代決 7、8)。
//! - [`chat`]:與 Python `chat()` 相同的訊息組成、`think` 開關與兩個模型的對話範本(代決 9,T3)。
//! - [`post`]:思考段去除與 Python `str.strip()`(代決 9,T3)。
//! - [`engine`]:推理引擎 [`engine::Engine`](最多一個已載入模型、`unload`、逾時與取消)、推理抽象
//!   [`engine::TextGenerator`] 與 llama.cpp 實作 [`engine::LlamaGenerator`](代決 5、9、10、14,T3)。
//! - [`cli`]:命令列驗收工具 `llm-check`(`list`、`verify`、`generate`)的參數解析與輸出(代決 11,T4)。
//! - [`error`]:[`Error`] 與逐字的繁體中文錯誤訊息清單。
//! - [`Backend`]:llama.cpp 推理後端(行程全域,同時只能有一個),由 [`engine::LlamaGenerator`] 持有。
//!
//! 本 crate 不使用 `unsafe`(只用 `llama-cpp-2` 的安全 API)。
#![forbid(unsafe_code)]

pub mod catalog;
pub mod chat;
pub mod cli;
pub mod engine;
pub mod error;
pub mod models_dir;
pub mod post;

pub use error::{Error, Result};

use llama_cpp_2::llama_backend::LlamaBackend;

/// llama.cpp 推理後端。行程內同時只能有一個;drop 時釋放(含 llama.cpp 後端)。
#[derive(Debug)]
pub struct Backend {
    inner: LlamaBackend,
}

impl Backend {
    /// 初始化推理後端;已有一個存在時回 [`Error::BackendInit`],不 panic。
    pub fn init() -> Result<Self> {
        LlamaBackend::init()
            .map(|inner| Self { inner })
            .map_err(|e| Error::BackendInit {
                reason: e.to_string(),
            })
    }

    pub(crate) fn inner(&self) -> &LlamaBackend {
        &self.inner
    }

    /// 此建置是否支援把模型層卸載到顯示卡(CPU 版為 `false`)。
    pub fn supports_gpu_offload(&self) -> bool {
        self.inner.supports_gpu_offload()
    }
}
