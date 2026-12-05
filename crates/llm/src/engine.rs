//! 推理引擎(CHG-20261202-01 代決 5、9、10、14;`taiwan_ai.chat` / `unload_llms` 的 Rust 版)。
//!
//! - [`Engine`]:同時最多持有一個已載入模型;載入另一角色前先釋放前一個;[`Engine::unload`] 冪等、不丟錯;
//!   drop 時釋放全部(含 llama.cpp 後端)。不實作 Python 的「閒置 10 分鐘自動卸載」,由呼叫端在生圖前呼叫
//!   `unload()`(代決 10)。
//! - [`TextGenerator`]:推理的抽象。真實實作為 [`LlamaGenerator`](llama.cpp,行程內);單元測試用替身(代決 14 (a))。
//! - 逾時與取消:生成期間每個 token 呼叫一次檢查點,先看取消旗標、再看截止時間(注入的 [`Clock`]),
//!   逾時以「### 錯誤訊息清單」的訊息結束(對應 Python `chat()` 的 1800 秒逾時,代決 9)。
//! - 後處理:範本已開啟的思考段前綴([`crate::chat::Prompt::output_prefix`])補回後,以 [`crate::post::strip_think`]
//!   去除思考段與前後空白。
//!
//! 本模組不建立任何網路連線、不讀寫模型目錄以外的檔案。

use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use llama_cpp_2::context::params::LlamaContextParams;
use llama_cpp_2::llama_batch::LlamaBatch;
use llama_cpp_2::model::LlamaModel;
use llama_cpp_2::model::params::LlamaModelParams;
use llama_cpp_2::sampling::LlamaSampler;
use llama_cpp_2::{LlamaBackendDeviceType, list_llama_ggml_backend_devices};

use crate::Backend;
use crate::catalog::{CATALOG, ModelEntry};
use crate::chat::{self, Date, Think};
use crate::error::{Error, Result};
use crate::models_dir::ModelsDir;
use crate::post::strip_think;

/// Python `chat()` 的預設 `num_ctx`(`settings.py` 角色設定的預設值)。
pub const DEFAULT_N_CTX: u32 = 16_384;

/// Python `chat()` 的逾時秒數。
pub const DEFAULT_TIMEOUT: Duration = Duration::from_secs(1800);

/// 單調時鐘(測試可注入)。
pub trait Clock {
    /// 現在時刻。
    fn now(&self) -> Instant;
}

/// 系統單調時鐘。
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> Instant {
        Instant::now()
    }
}

/// 產生文字的選項。
#[derive(Debug, Clone)]
pub struct GenerateOptions {
    /// context 長度(token;預設 16384,對應角色設定 `num_ctx`)。
    pub n_ctx: u32,
    /// 逾時(預設 1800 秒)。
    pub timeout: Duration,
    /// 取消旗標:設為 `true` 後在下一個檢查點中止。
    pub cancel: Option<Arc<AtomicBool>>,
    /// 取樣種子;`None` 時每次不同。
    pub seed: Option<u32>,
    /// greedy 取樣(固定取機率最高的 token;測試以此取得可重現結果)。
    pub greedy: bool,
    /// 最多產生的 token 數;`None` 時產生到結束 token 或 context 用完(Python 版不限制)。
    pub max_tokens: Option<u32>,
}

impl Default for GenerateOptions {
    fn default() -> Self {
        Self {
            n_ctx: DEFAULT_N_CTX,
            timeout: DEFAULT_TIMEOUT,
            cancel: None,
            seed: None,
            greedy: false,
            max_tokens: None,
        }
    }
}

/// 推理的抽象(代決 14 (a))。
pub trait TextGenerator {
    /// 載入模型檔(`path` 已通過 [`ModelsDir::check`])。失敗時回 [`Error::Load`],且不留下已載入的模型。
    fn load(&mut self, entry: &'static ModelEntry, path: &Path) -> Result<()>;
    /// 釋放已載入的模型;沒有已載入的模型時什麼都不做。
    fn unload(&mut self);
    /// 以已載入的模型接續 `prompt` 產生文字,回傳模型輸出的原文(未經後處理)。每產生一個 token 呼叫一次
    /// `checkpoint`,它回錯誤時立即以該錯誤結束。
    fn generate(
        &mut self,
        prompt: &str,
        opts: &GenerateOptions,
        checkpoint: &mut dyn FnMut() -> Result<()>,
    ) -> Result<String>;
}

/// 推理引擎:同時最多一個已載入模型。
pub struct Engine<G: TextGenerator> {
    generator: G,
    dir: ModelsDir,
    catalog: &'static [ModelEntry],
    loaded: Option<&'static ModelEntry>,
    clock: Box<dyn Clock>,
}

impl<G: TextGenerator> Engine<G> {
    /// 以模型清單 [`CATALOG`] 建立引擎。
    pub fn new(generator: G, dir: ModelsDir) -> Self {
        Self::with_catalog(generator, dir, CATALOG)
    }

    /// 以指定的清單建立引擎(測試用:真實清單的檔案約 5 GB)。
    pub fn with_catalog(generator: G, dir: ModelsDir, catalog: &'static [ModelEntry]) -> Self {
        Self {
            generator,
            dir,
            catalog,
            loaded: None,
            clock: Box::new(SystemClock),
        }
    }

    /// 換用指定的時鐘(測試用)。
    pub fn with_clock(mut self, clock: impl Clock + 'static) -> Self {
        self.clock = Box::new(clock);
        self
    }

    /// 目前已載入的角色。
    pub fn loaded_role(&self) -> Option<&'static str> {
        self.loaded.map(|e| e.role)
    }

    /// 推理實作(例:取得後端資訊)。
    pub fn generator(&self) -> &G {
        &self.generator
    }

    /// 模型目錄。
    pub fn models_dir(&self) -> &ModelsDir {
        &self.dir
    }

    /// 釋放已載入的模型(對應 Python `unload_llms()`);冪等、不丟錯。
    pub fn unload(&mut self) {
        self.generator.unload();
        self.loaded = None;
    }

    /// 以角色的模型產生文字(對應 Python `chat(role, prompt, system, think)`)。
    ///
    /// 角色不在清單時不載入也不釋放;要換角色時先釋放前一個模型,再檢查並載入新模型。
    pub fn generate(
        &mut self,
        role: &str,
        prompt: &str,
        system: &str,
        think: Think,
        opts: &GenerateOptions,
    ) -> Result<String> {
        let cancelled = || {
            opts.cancel
                .as_ref()
                .is_some_and(|flag| flag.load(Ordering::SeqCst))
        };
        if cancelled() {
            return Err(Error::Cancelled);
        }
        let entry = self
            .catalog
            .iter()
            .find(|e| e.role == role)
            .ok_or_else(|| Error::UnknownRole {
                role: role.to_string(),
            })?;
        if self.loaded.map(|e| e.role) != Some(entry.role) {
            self.unload();
            let path = self.dir.check(entry)?;
            self.generator.load(entry, &path)?;
            self.loaded = Some(entry);
        }
        let rendered = chat::render(
            entry.template,
            &chat::messages(prompt, system),
            think,
            Date::today_utc(),
        );
        let clock = &self.clock;
        let deadline = clock.now() + opts.timeout;
        let mut checkpoint = || {
            if cancelled() {
                return Err(Error::Cancelled);
            }
            if clock.now() >= deadline {
                return Err(Error::Timeout {
                    secs: opts.timeout.as_secs(),
                });
            }
            Ok(())
        };
        let raw = self
            .generator
            .generate(&rendered.text, opts, &mut checkpoint)?;
        Ok(strip_think(&format!("{}{raw}", rendered.output_prefix)))
    }
}

impl<G: TextGenerator> Drop for Engine<G> {
    fn drop(&mut self) {
        self.unload();
    }
}

/// 顯示卡加速無法使用時的提示(代決 5 的退回路徑;stderr 提示,不是錯誤)。
pub fn gpu_fallback_message(reason: &str) -> String {
    format!("無法使用顯示卡加速({reason}),改用 CPU 執行,速度會比較慢。")
}

/// 推理後端的狀態(診斷用)。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackendInfo {
    /// 使用中的後端名稱(例:`CUDA0 (NVIDIA GeForce RTX 3090)`、`CPU`)。
    pub backend: String,
    /// 已載入模型卸載到顯示卡的層數(含輸出層;CPU 為 0;沒有已載入的模型為 0)。
    pub gpu_layers: u32,
    /// 建置含顯示卡後端但無法使用時的提示([`gpu_fallback_message`])。
    pub fallback: Option<String>,
}

/// 最近一次載入與產生的量測(診斷與驗收證據用)。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Stats {
    /// 最近一次載入模型的秒數。
    pub load_secs: f64,
    /// 最近一次產生的提示 token 數。
    pub prompt_tokens: usize,
    /// 最近一次產生的輸出 token 數(不含結束 token)。
    pub generated_tokens: u32,
    /// 最近一次產生的秒數(含提示處理)。
    pub generate_secs: f64,
}

/// llama.cpp 行程內推理(代決 2、4)。欄位順序保證 drop 時先釋放模型再釋放後端。
pub struct LlamaGenerator {
    model: Option<LlamaModel>,
    backend: Backend,
    use_gpu: bool,
    fallback: Option<String>,
    stats: Stats,
}

impl LlamaGenerator {
    /// 初始化 llama.cpp 後端。`force_cpu` 為 `true` 時不使用顯示卡(`llm-check --cpu`)。
    ///
    /// 建置含 `cuda` / `metal` 但找不到可用的顯示卡時退回 CPU,並在 [`BackendInfo::fallback`] 留下提示。
    pub fn new(force_cpu: bool) -> Result<Self> {
        let backend = Backend::init()?;
        let gpu_built = cfg!(any(feature = "cuda", feature = "metal"));
        let has_gpu = gpu_device().is_some();
        let use_gpu = !force_cpu && gpu_built && has_gpu && backend.supports_gpu_offload();
        let fallback = (gpu_built && !force_cpu && !use_gpu)
            .then(|| gpu_fallback_message("找不到可用的顯示卡"));
        Ok(Self {
            model: None,
            backend,
            use_gpu,
            fallback,
            stats: Stats::default(),
        })
    }

    /// 最近一次載入與產生的量測。
    pub fn stats(&self) -> Stats {
        self.stats
    }

    /// 後端狀態。
    pub fn info(&self) -> BackendInfo {
        let device = if self.use_gpu { gpu_device() } else { None };
        let backend = match &device {
            Some((name, desc)) => format!("{name} ({desc})"),
            None => "CPU".to_string(),
        };
        let gpu_layers = match (&self.model, device.is_some()) {
            // n_gpu_layers 預設 -1(全部),含輸出層
            (Some(model), true) => model.n_layer() + 1,
            _ => 0,
        };
        BackendInfo {
            backend,
            gpu_layers,
            fallback: self.fallback.clone(),
        }
    }
}

/// 第一個可用的顯示卡(名稱、說明)。
fn gpu_device() -> Option<(String, String)> {
    list_llama_ggml_backend_devices()
        .into_iter()
        .find(|d| {
            matches!(
                d.device_type,
                LlamaBackendDeviceType::Gpu | LlamaBackendDeviceType::IntegratedGpu
            )
        })
        .map(|d| (d.name, d.description))
}

/// 模型中繼資料 `tokenizer.chat_template` 的 SHA-256(小寫十六進位)。
fn template_sha256(model: &LlamaModel) -> std::result::Result<String, String> {
    let tmpl = model
        .meta_val_str("tokenizer.chat_template")
        .map_err(|e| e.to_string())?;
    Ok(project::sha256::hex_digest(tmpl.as_bytes()))
}

/// 讀取模型檔內嵌對話範本的 SHA-256(只讀詞彙表與中繼資料,不載入權重)。會初始化推理後端,行程內已有後端時回
/// [`Error::BackendInit`]。
pub fn embedded_template_sha256(path: &Path) -> Result<String> {
    let backend = Backend::init()?;
    let file_name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let params = LlamaModelParams::default().with_vocab_only(true);
    let model = LlamaModel::load_from_file(backend.inner(), path, &params)
        .map_err(|e| gen_err(format!("{file_name}:{e}")))?;
    template_sha256(&model).map_err(|e| gen_err(format!("{file_name}:{e}")))
}

fn gen_err(reason: impl std::fmt::Display) -> Error {
    Error::Generate {
        reason: reason.to_string(),
    }
}

impl TextGenerator for LlamaGenerator {
    fn load(&mut self, entry: &'static ModelEntry, path: &Path) -> Result<()> {
        self.model = None;
        let params = if self.use_gpu {
            LlamaModelParams::default()
        } else {
            LlamaModelParams::default().with_n_gpu_layers(0)
        };
        let started = Instant::now();
        let load_err = |reason: String| Error::Load {
            file_name: entry.file_name,
            reason,
        };
        let model = LlamaModel::load_from_file(self.backend.inner(), path, &params)
            .map_err(|e| load_err(e.to_string()))?;
        // 手寫範本(chat::render)以模型內嵌範本為依據:範本不同就拒絕載入,避免提示格式默默走樣(T3 補記)
        let got = template_sha256(&model).map_err(load_err)?;
        if got != entry.template.embedded_sha256() {
            return Err(load_err(format!("內嵌對話範本與預期不同(SHA-256 {got})")));
        }
        self.stats.load_secs = started.elapsed().as_secs_f64();
        self.model = Some(model);
        Ok(())
    }

    fn unload(&mut self) {
        self.model = None;
    }

    fn generate(
        &mut self,
        prompt: &str,
        opts: &GenerateOptions,
        checkpoint: &mut dyn FnMut() -> Result<()>,
    ) -> Result<String> {
        let model = self
            .model
            .as_ref()
            .ok_or_else(|| gen_err("沒有已載入的模型"))?;
        let started = Instant::now();
        let vocab = model.vocab();
        // 分詞時解析特殊 token(範本標記);BOS 依模型設定加入(Breeze2 加、Qwen3.5 不加)
        let tokens = vocab.tokenize(prompt.as_bytes(), true, true);
        let n_ctx = opts.n_ctx.max(1);
        if tokens.len() >= n_ctx as usize {
            return Err(gen_err(format!(
                "提示有 {} 個 token,超過 context 長度 {n_ctx}",
                tokens.len()
            )));
        }
        const N_BATCH: u32 = 2048;
        let ctx_params = LlamaContextParams::default()
            .with_n_ctx(std::num::NonZeroU32::new(n_ctx))
            .with_n_batch(N_BATCH);
        let mut ctx = model
            .new_context(self.backend.inner(), ctx_params)
            .map_err(gen_err)?;

        // 提示分段送入(每段最多 N_BATCH 個 token),只對最後一個 token 要 logits
        let mut batch = LlamaBatch::new(N_BATCH as usize, 1);
        let last = tokens.len() - 1;
        for (chunk_no, chunk) in tokens.chunks(N_BATCH as usize).enumerate() {
            batch.clear();
            for (i, &tok) in chunk.iter().enumerate() {
                let pos = chunk_no * N_BATCH as usize + i;
                batch
                    .add(tok, pos as i32, &[0], pos == last)
                    .map_err(gen_err)?;
            }
            ctx.decode(&mut batch).map_err(gen_err)?;
            checkpoint()?;
        }

        let mut sampler = if opts.greedy {
            LlamaSampler::greedy()
        } else {
            // Ollama 預設取樣參數(代決 9〔推論〕):repeat_last_n 64、repeat_penalty 1.1、top_k 40、top_p 0.9、
            // temperature 0.8
            LlamaSampler::chain_simple([
                LlamaSampler::penalties(model.n_vocab(), 64, 1.1, 0.0, 0.0),
                LlamaSampler::top_k(40),
                LlamaSampler::top_p(0.9, 1),
                LlamaSampler::temp(0.8),
                LlamaSampler::dist(opts.seed.unwrap_or(u32::MAX)),
            ])
        };

        let mut out: Vec<u8> = Vec::new();
        let mut pos = tokens.len();
        let mut produced: u32 = 0;
        let mut logits_at = batch.n_tokens() - 1;
        loop {
            if opts.max_tokens.is_some_and(|m| produced >= m) || pos >= n_ctx as usize {
                break;
            }
            let tok = sampler.sample(&ctx, logits_at);
            sampler.accept(tok);
            if vocab.is_eog(tok) {
                break;
            }
            out.extend_from_slice(&vocab.token_to_piece(tok, false, None));
            produced += 1;
            checkpoint()?;
            batch.clear();
            batch.add(tok, pos as i32, &[0], true).map_err(gen_err)?;
            ctx.decode(&mut batch).map_err(gen_err)?;
            pos += 1;
            logits_at = 0;
        }
        self.stats.prompt_tokens = tokens.len();
        self.stats.generated_tokens = produced;
        self.stats.generate_secs = started.elapsed().as_secs_f64();
        Ok(String::from_utf8_lossy(&out).into_owned())
    }
}
