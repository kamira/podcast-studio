//! 畫面與終端機的全部文字(CHG-20261207-04 T3)。其他模組不寫中文字串,由 `tests/text_source.rs` 檢查。
//!
//! 標「沿用」者與網頁版 `static/` 逐字相同(標點也是),其餘是本筆新增;要增改先回寫 CHG「## 畫面草稿」。
//! 每個字元都要有隨附字型的字形。圖示(✦、▤、⚙)與字型沒有的「▸」由 [`crate::ui`] 自己畫,不寫在這裡。

// 首頁與各頁共用(沿用 `static/index.html`)
pub const APP_TITLE: &str = "Podcast 工作室";
pub const WIZARD: &str = "精靈";
pub const FULL: &str = "完整模式";
pub const SETTINGS: &str = "設定";
pub const DISCLAIMER: &str = "免責說明與授權";
pub const BACK: &str = "← 首頁";
pub const BACK_HOME: &str = "回到首頁";
pub const RECENT: &str = "最近的專案:";
/// 網頁版是「▸ 以完整模式開啟」;「▸」自己畫。
pub const OPEN_FULL: &str = "以完整模式開啟";

// 完整模式:專案清單與唯讀檢視(沿用 `static/index.html`、`static/project.js`,另標者為新)
pub const SELECT_PROJECT: &str = "選擇專案";
pub const LIST_FAILED: &str = "無法取得專案清單:";
/// 「無法開啟專案「<名稱>」:<錯誤>」的前後兩段。
pub const OPEN_FAILED: [&str; 2] = ["無法開啟專案「", "」:"];
/// 新;網頁版是「還沒有專案,請在上方建立」,這裡不能建立。
pub const NO_PROJECTS: &str = "還沒有專案,請先用網頁版建立。";
/// 新。
pub const READ_ONLY: &str = "這個版本只能查看專案,不能修改。";
pub const PROJECT: &str = "專案:";
pub const SCRIPT: &str = "文稿";

// 佔位頁(新)
pub const WIZARD_PENDING: &str = "精靈還沒有移到這個版本,請先用網頁版。";
pub const SETTINGS_PENDING: &str = "設定還沒有移到這個版本,請先用網頁版。";

// 免責說明與授權(沿用 `static/index.html`)
pub const AI_TITLE: &str = "AI 生成內容聲明";
pub const AI_BODY: &str = "文稿、語音、封面由 AI 模型產生,可能有錯誤、偏誤或不當內容。發布前請自行檢查內容是否正確,並確認沒有侵害他人權利。";
pub const SPEAKER_TITLE: &str = "聲線";
pub const SPEAKER_BODY: &str =
    "以他人聲音作為聲線樣本前,須取得聲音所有人同意;請勿用合成語音冒充他人。";
pub const LICENSE_TITLE: &str = "模型與元件授權";
pub const LICENSE_HINT: &str =
    "授權欄只列出來源檔中載明的內容;找不到來源時標示「未知」,使用前請自行向原作者確認。";
pub const LICENSE_HEAD: [&str; 4] = ["元件", "用途", "授權", "來源"];

/// 網頁版授權表的各列(沿用),沒有 Drawflow:新視窗沒有用到。
pub const LICENSES_FROM_WEB: [[&str; 4]; 9] = [
    [
        "BreezyVoice 程式碼",
        "語音合成",
        "Apache License 2.0",
        "tools/BreezyVoice/LICENSE",
    ],
    [
        "MediaTek-Research/BreezyVoice-300M",
        "語音合成模型",
        "apache-2.0",
        "Hugging Face 快取中的模型卡 README.md(license 欄)",
    ],
    [
        "G2PW 注音模型(tools/BreezyVoice/G2PWModel)",
        "注音標註",
        "未知",
        "未知(目錄內沒有授權檔)",
    ],
    [
        "bert-base-chinese",
        "注音標註的分詞器",
        "未知",
        "未知(快取中沒有模型卡)",
    ],
    [
        "mflux-community/flux-1-schnell-mflux-q4(FLUX.1-schnell)",
        "生圖",
        "未知",
        "未知(快取中沒有模型卡)",
    ],
    [
        "Qwen3.5-9B-Uncensored-HauhauCS-Aggressive",
        "推理、寫稿",
        "未知",
        "未知(Ollama 模型資料與 GGUF 中繼資料沒有授權欄)",
    ],
    [
        "Qwen3.8-27B-Uncensored-HauhauCS-Aggressive",
        "重型推理",
        "未知",
        "未知(Ollama 模型資料沒有授權欄)",
    ],
    [
        "Llama-Breeze2-8B-Instruct-text-only",
        "台灣用語潤飾",
        "未知",
        "未知(Ollama 模型資料與 GGUF 中繼資料沒有授權欄)",
    ],
    [
        "FFmpeg(imageio-ffmpeg 隨附)",
        "影音轉檔與匯出",
        "未知",
        "未知(repo 內沒有授權檔)",
    ],
];

/// 新視窗用到的元件(新)。版本與 `Cargo.lock` 相同;授權照套件的 `Cargo.toml` 與隨附的授權檔。
pub const LICENSES_OF_APP: [[&str; 4]; 3] = [
    [
        "egui、eframe",
        "視窗與畫面",
        "MIT OR Apache-2.0",
        "egui 0.38.0、eframe 0.38.0 套件的 Cargo.toml(license 欄)",
    ],
    [
        "jiff",
        "本地時間",
        "Unlicense OR MIT",
        "jiff 1.1.0 套件的 Cargo.toml(license 欄)",
    ],
    [
        "Noto Sans TC",
        "畫面字型",
        "SIL Open Font License 1.1",
        "crates/studio-app/assets/fonts/LICENSE",
    ],
];

// 時間軸(沿用 `static/index.html`、`static/project.js`、`static/timeline.js`)
pub const TIMELINE: &str = "時間軸";
pub const ZOOM_OUT: &str = "－";
pub const ZOOM: &str = "縮放";
pub const ZOOM_IN: &str = "＋";
pub const LANE_CUES: &str = "字幕";
pub const LANE_VOICE: &str = "語音";
pub const LANE_IMAGES: &str = "畫面";
pub const ASSET_REMOVED: &str = "(素材已移除)";
/// 接在「#n」後面。
pub const NOT_SYNTHESIZED: &str = " 未合成";
pub const NO_SEGMENTS: &str = "還沒有句子";
pub const NO_IMAGES: &str = "還沒有圖片";

// 終端機(新)
pub const WINDOW_FAILED: &str = "無法開啟視窗:";
pub const UNKNOWN_ARGUMENT: &str = "不認得的參數:";
pub const ROOT_NEEDS_VALUE: &str = "--root 後面要接一個目錄";
pub const ROOT_ONLY_ONCE: &str = "--root 只能寫一次";
pub const USAGE: &str = "用法:podcast-studio [--root <目錄>]";
