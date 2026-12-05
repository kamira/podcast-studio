//! 命令列驗收工具 `llm-check`(CHG-20261202-01 代決 11):`list`、`verify`、`generate`。
//!
//! 邏輯在 [`llm::cli`];本檔只把行程參數、真實模型清單、程式旁的 `models/` 與 llama.cpp 推理交給它。
//! 用法見 `llm-check help`。不建立任何網路連線、不開監聽埠。
#![forbid(unsafe_code)]

use std::io::Write;

use llm::catalog::CATALOG;
use llm::engine::LlamaGenerator;

fn main() {
    let args: Vec<std::ffi::OsString> = std::env::args_os().skip(1).collect();
    let stdout = std::io::stdout();
    let stderr = std::io::stderr();
    let mut out = stdout.lock();
    let mut err = stderr.lock();
    let code = llm::cli::run(
        &args,
        CATALOG,
        llm::models_dir::default_dir(),
        LlamaGenerator::new,
        &mut out,
        &mut err,
    );
    let _ = out.flush();
    let _ = err.flush();
    std::process::exit(code);
}
