//! L4:真實模型推理(CHG-20261202-01 T3 代決 14 (d);全部 `#[ignore]`)。
//!
//! 只在 Windows 開發機執行(CI 沒有 GPU、不下載模型):
//! `cargo test -p llm --release --locked --offline --features cuda -- --ignored --nocapture --test-threads=1`,
//! 以 `LLM_TEST_MODELS_DIR` 指定模型目錄(只限測試讀取;產品程式不讀環境變數,代決 7)。
//! 只用固定測試提示;輸出字數、是否含思考段、後端、GPU 卸載層數、載入秒數、token 數與每秒 token 印到 stdout,
//! 由施工者記入派發記錄。顯示記憶體在 `unload` 前後的讀數只記錄、不作斷言門檻。

use std::path::PathBuf;

use llm::chat::Think;
use llm::engine::{Engine, GenerateOptions, LlamaGenerator};
use llm::models_dir::ModelsDir;

const PROMPT: &str = "請用繁體中文寫兩句話,介紹台灣的夜市。";
const SYSTEM: &str = "你是一位用繁體中文回答的助理。";
const SEED: u32 = 42;

fn models_dir() -> ModelsDir {
    let dir = PathBuf::from(
        std::env::var_os("LLM_TEST_MODELS_DIR").expect("請以 LLM_TEST_MODELS_DIR 指定模型目錄"),
    );
    ModelsDir::open(&dir).expect("模型目錄")
}

fn cjk_count(s: &str) -> usize {
    s.chars()
        .filter(|c| matches!(u32::from(*c), 0x4E00..=0x9FFF | 0x3400..=0x4DBF))
        .count()
}

/// 第一張顯示卡的可用顯示記憶體(MiB);沒有顯示卡為 `None`。
fn gpu_free_mib() -> Option<usize> {
    llama_cpp_2::list_llama_ggml_backend_devices()
        .into_iter()
        .find(|d| matches!(d.device_type, llama_cpp_2::LlamaBackendDeviceType::Gpu))
        .map(|d| d.memory_free / (1 << 20))
}

fn opts(max_tokens: u32) -> GenerateOptions {
    GenerateOptions {
        seed: Some(SEED),
        greedy: true,
        max_tokens: Some(max_tokens),
        ..GenerateOptions::default()
    }
}

/// 以 greedy 產生兩次,檢查非空、含至少 10 個 CJK 字元、不含思考段、兩次相同;印出量測。
fn run(role: &str, think: Think, max_tokens: u32) {
    let generator = LlamaGenerator::new(false).expect("初始化推理引擎");
    let mut engine = Engine::new(generator, models_dir());
    let free_before = gpu_free_mib();
    let first = engine
        .generate(role, PROMPT, SYSTEM, think, &opts(max_tokens))
        .unwrap_or_else(|e| panic!("{role}:{e}"));
    let info = engine.generator().info();
    let stats = engine.generator().stats();
    let free_loaded = gpu_free_mib();
    let second = engine
        .generate(role, PROMPT, SYSTEM, think, &opts(max_tokens))
        .unwrap_or_else(|e| panic!("{role}:{e}"));
    engine.unload();
    let free_after = gpu_free_mib();

    println!(
        "[{role} think={think:?}] 後端={} GPU 卸載層數={} 退回提示={:?}",
        info.backend, info.gpu_layers, info.fallback
    );
    println!(
        "[{role} think={think:?}] 載入 {:.2} 秒;提示 {} token;產生 {} token / {:.2} 秒 = {:.1} token/秒",
        stats.load_secs,
        stats.prompt_tokens,
        stats.generated_tokens,
        stats.generate_secs,
        f64::from(stats.generated_tokens) / stats.generate_secs.max(1e-9)
    );
    println!(
        "[{role} think={think:?}] 輸出 {} 字(CJK {} 字);含 <think>:{};含 </think>:{}",
        first.chars().count(),
        cjk_count(&first),
        first.contains("<think>"),
        first.contains("</think>")
    );
    println!(
        "[{role} think={think:?}] 顯示記憶體可用 MiB:載入前 {free_before:?} / 已載入 {free_loaded:?} / unload 後 {free_after:?}"
    );
    println!("[{role} think={think:?}] 輸出全文:{first}");

    assert!(!first.is_empty(), "輸出為空");
    assert!(cjk_count(&first) >= 10, "CJK 字元少於 10:{first}");
    assert!(!first.contains("<think>"), "含思考段:{first}");
    assert!(!first.contains("</think>"), "含思考段結束標記:{first}");
    assert_eq!(first, second, "同一種子與 greedy 兩次結果不同");
    assert_eq!(engine.loaded_role(), None);
}

#[test]
#[ignore = "需要模型檔與 Windows 開發機"]
fn 寫稿_思考關閉() {
    run("reason", Think::Off, 256);
}

#[test]
#[ignore = "需要模型檔與 Windows 開發機"]
fn 寫稿_思考開啟時去除思考段() {
    run("reason", Think::On, 4096);
}

#[test]
#[ignore = "需要模型檔與 Windows 開發機"]
fn 潤飾_短提示() {
    run("taiwan", Think::Unset, 256);
}

#[test]
#[ignore = "需要模型檔與 Windows 開發機"]
fn 切換角色時先釋放前一個模型_真實模型() {
    let generator = LlamaGenerator::new(false).expect("初始化推理引擎");
    let mut engine = Engine::new(generator, models_dir());
    engine
        .generate("reason", PROMPT, "", Think::Off, &opts(32))
        .expect("寫稿");
    let free_reason = gpu_free_mib();
    engine
        .generate("taiwan", PROMPT, "", Think::Unset, &opts(32))
        .expect("潤飾");
    let free_taiwan = gpu_free_mib();
    assert_eq!(engine.loaded_role(), Some("taiwan"));
    drop(engine);
    let free_dropped = gpu_free_mib();
    println!(
        "[切換] 顯示記憶體可用 MiB:寫稿已載入 {free_reason:?} / 換潤飾後 {free_taiwan:?} / drop 後 {free_dropped:?}"
    );
}
