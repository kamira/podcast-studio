# AI Guideline — podcast-studio

- 專案:podcast-studio(本機 AI 模型串接:Podcast 工作室網頁 + local-models MCP 伺服器)
- 分支(Branch):main
- 版本:v1.23(變更歷程見 §11)
- 日期:2026-10-22
- 狀態:草稿(v1.0 為導入反推;v1.1 新增 FR-16~23、v1.2 新增 FR-24~30、v1.3 新增 FR-31~34 並修改 FR-16/24;v1.5 修改 FR-21、FR-25、FR-31、FR-34 並新增 ADP-12,待 CHG-20261022-01/04 修訂 2 確認閘;v1.18 架構調整——跨平台、Rust 原生 GUI 應用程式、逐步替換——CHG-20261122-02 確認閘 2026-11-23 由使用者覆核(含修改),草案 PR #152 於 2026-11-23 合入 main(`2f7ce02`),v1.18 新增與改寫的條文自此生效;條文經 ACC-20261123-02 使用者確認)
- 帳本落點:`docs/`(宣告,非推論。導入時 `docs/` 不存在,無 site generator / 生成產物佔用)
- 導入方式:adopt(存量導入,程式已存在、從未治理)
- Governance-baseline: 7da165b6048897abb8acac4bba69db9677827471
- Adopt-commit: e7b1d0cc03ee52e6208d0617717659cf579bcf94

> **來源等級標記**(本文件與 `docs/structure/*.md` 通用):
> - **〔觀察〕** 程式裡直接讀得到
> - **〔推論〕** 由證據推得的意圖(證據註明出處,如 `PODCAST_STUDIO.md §8`)
> - **〔未知〕** 判斷不了,需要人回答
>
> 未標等級的敘述不得視為規範。**被寫進本文件不代表該行為正確**——見 §9「導入盤點:具名待補項」。

## 1. 背景與目標

〔推論,來源:`PODCAST_STUDIO.md §1`〕在本機(Apple M5 Pro / 24 GB 統一記憶體)完成一集 podcast 影片,全程離線,不送資料到雲端服務:

1. 依需求產生口播文案
2. 使用者可直接編輯文案,或下指令請 AI 修改
3. 依最終文案產生台灣口音語音
4. 產生 podcast 靜態封面(含中文標題)
5. 封面 + 語音合成 MP4 影片(含字幕)

〔推論,來源:`PODCAST_STUDIO.md §10`〕另把同一組本機模型包成 MCP 伺服器(`local-models`),讓 Claude Code / Codex 等 agent 直接呼叫。

成功定義:〔未知〕使用者尚未給出可量測的成功標準(見 §6 待確認 Q3)。

〔使用者決定,2026-11-22,CHG-20261122-02〕**架構調整(v1.18)**:產品改為**跨平台(macOS、Windows、Linux)、高效率**的 **Rust 原生 GUI 桌面應用程式**,前後端分離不是硬性規定。以**逐步替換**遷移:先建 Rust 核心,**一個 Python 模組一筆 CHG**(使用者 2026-11-23 確認閘原話「按照1模組1CHG」),每筆把一個模組(或一個不可再拆的功能單元)的功能移到 Rust 並以並行比對證明等價;過渡期 Python 網頁版照常運作、與 Rust 應用程式並存,Python 檔案到最後的退役 CHG 才一起刪除;每一步可獨立驗收、可回滾。上述 1~5 步的功能目標與「全程離線」不變。決策與遷移路線圖見 CHG-20261122-02。

## 2. 範圍

### 納入
- 〔觀察〕Gradio 網頁 `podcast_studio.py`(四分頁:文案 / 語音 / 封面 / 影片),監聽 `127.0.0.1:7860`
- 〔觀察〕MCP 伺服器 `local_models_mcp.py`(stdio,6 個工具:`reason`、`taiwanize`、`generate_image`、`speak`、`make_video`、`list_models`)
- 〔觀察〕共用模組 `taiwan_ai.py`(模型設定、`chat()`、`speak()`、`unload_llms()`、`to_tw()`)與 `media.py`(封面、字幕、影片)
- 〔觀察〕`taiwan_ai.py` 本身也是 CLI(`ask` / `code` / `image` / `speak` / `auto`)——**已棄用**(Q2),程式待 CHG 移除
- 〔觀察〕BreezyVoice macOS 重建:`setup_breezyvoice.sh` + `patches/breezyvoice-mac/`
- 〔使用者決定,2026-12-06,CHG-20261206-01〕Mac 安裝腳本 `scripts/install_llm_check_mac.sh`(v1.22,CHG-20261206-01 代決 9,確認閘 2026-12-06 使用者確認;只限 Apple Silicon macOS):建置 Metal 版 `llm-check`,安裝到 `~/.local/share/podcast-studio/llm/`(實際執行檔 `llm-check` 與模型目錄 `models/`),`~/.local/bin/llm-check` 為以 `exec` 轉交實際執行檔的包裝檔;模型只從 Ollama 快取以 APFS clone 放入,不下載

### 不納入(明確排除)
- 〔推論,來源:`PODCAST_STUDIO.md §1`〕任何雲端 API / 對外網路服務
- 〔推論,來源:`PODCAST_STUDIO.md §8 #1`〕多人對談(目前只支援單人主持)
- 〔推論,來源:`PODCAST_STUDIO.md §10.5 #7`〕MCP `write_code` 工具(已移除,由 `reason` 兼任)
- 〔推論,來源:`PODCAST_STUDIO.md §10.5 #6`〕Claude 桌面 app 聊天的 MCP 註冊
- 〔觀察〕`tools/BreezyVoice/`(第三方 repo,不納入 git,由腳本重建)、`outputs/`(產出物)

### 遷移範圍(v1.18,CHG-20261122-02;確認閘 2026-11-23 已由使用者逐條覆核)

> 上列「納入」是現況盤點(其中 Gradio `podcast_studio.py` 一行自 v1.6 起已不符現況,網頁實為 `studio_server.py` + `static/`;本筆不改該行,只記錄)。本節定義 Rust 遷移的範圍。

| 對象 | 是否遷移到 Rust | 理由 | 等級 |
|------|----------------|------|------|
| 網頁 `studio_server.py` + 前端 `static/`(約 7.6k 行) | **是**,改寫為 Rust 原生 GUI;不移植前端程式碼 | 使用者選「純 Rust 原生 GUI」(捨棄現有前端) | 使用者決定 |
| 產品核心模組(`project`、`settings`、`names`、`value_checks`、`safe_fs`、`heavy_lock`、`timeline`、`media`、`tts_service`、`executor`、`nodes`、`fusion`、`taiwan_ai`、`mcp_registry`) | **是**,依路線圖**一個模組一筆 CHG**;Python 檔案到退役 CHG 才一起刪 | 平台綁定(`fcntl`、`pwd`、`dir_fd`/`O_NOFOLLOW`)集中在這些模組;Windows 原生無法 import | 使用者決定(範圍;粒度為確認閘 2026-11-23「按照1模組1CHG」,並選「照常並存,最後一起刪」) |
| `breezy_worker.py`(在 BreezyVoice venv 內執行,含後製 `shape`) | **否**,維持 Python,作為外部程序;介面(JSON 協定)不變 | BreezyVoice 是 PyTorch Python,只能當外部程序呼叫;後製依賴 venv 內 numpy / scipy / librosa | 代決,確認閘 2026-11-23 使用者確認 |
| MCP 伺服器 `local_models_mcp.py`(FR-8~13) | **是**(路線圖後段的 `local_models_mcp`、`mcp_registry` 各一筆 CHG,Rust stdio 伺服器,工具契約不變);遷移前 Python 版照常提供 | 與應用程式共用設定資料庫、重型工作鎖與核心;Python 版經 `heavy_lock`(`fcntl`)與 `settings`(`fcntl`)在 Windows 無法執行 | 使用者決定(確認閘 2026-11-23「MCP改為Rust」) |
| 治理 CI 與審議工具(`scripts/ci/`、`scripts/local_review.py`、`scripts/review_decision.py`、`scripts/check.sh`、`scripts/deploy_local.sh`)與 vendored `.ai-sdlc/` | **否**,本路線圖不遷移,維持 Python / bash;治理工具的調整待 Rust 版本完成、實際跑過、審查沒問題並合進 main 之後,再另開 CHG 進行 | 不是產品;只在 GitHub Actions 的 ubuntu 與使用者本機 macOS 執行;vendored 腳本不得改(CHG-20261022-03 全域約束);遷移不帶來使用者面效益 | 使用者決定(確認閘 2026-11-23「治理工具不遷移」「治理工具的調整待Rust版本完成並跑過後審查沒問題合到main branch再進行調整」) |
| `setup_breezyvoice.sh` 與 `patches/breezyvoice-mac/` | **否**(不改寫成 Rust);另需三平台的重建方式(FR-15 修改,見 §4.7) | 建置期工具,不是執行期 | 代決,確認閘 2026-11-23 使用者確認 |

> v1.21(CHG-20261202-01;確認閘 2026-12-02 使用者答覆「全部照推薦」):Rust 應用程式的**語言模型推理引擎改為內建**——llama.cpp 以函式庫(`llama-cpp-2`)連進 Rust 應用程式、在行程內載入 GGUF 模型,寫稿(`reason`)與潤飾(`taiwan`)兩個模型隨安裝包附帶於安裝目錄 `models/`,Rust 應用程式不依賴 Ollama 服務。第一步為新 crate `crates/llm` 與命令列驗收工具,列於 CHG-20261122-02 路線圖第 10、11 列之間的「第 11 筆之前置」。上表各列的遷移與否不變;Python 網頁版、Python MCP 與治理工具(`scripts/local_review.py` 的 Ollama 席)過渡期照舊使用 Ollama。生圖、語音、封面字型、ffmpeg 是否內建或隨附,各自另開 CHG。

## 3. 利害關係人

| 角色 | 關注點 |
|------|--------|
| 使用者(專案擁有者,單人) | 本機產出 podcast 影片、文案可控、台灣用語正確、離線 |
| MCP client(Claude Code / Codex) | 工具契約穩定、長時間工具不逾時、stdout 不被汙染 |

〔推論〕單人專案,沒有其他決策者。

## 4. 功能需求

| 編號 | 需求 | 優先級 | 來源等級 / 備註 |
|------|------|--------|------|
| FR-1 | 依主題、風格(5 種)、長度(0.5–10 分鐘)、補充要求產生單人口播稿;推理模型寫初稿 → Breeze2 潤飾 → OpenCC `s2twp` | P0 | 〔觀察〕`podcast_studio.py:22-33` |
| FR-2 | 文案可手動編輯,或依自然語言指示由推理模型改寫全文 | P0 | 〔觀察〕`podcast_studio.py:36-41,80-83` |
| FR-3 | 依文案合成台灣華語語音(BreezyVoice),輸出 `outputs/speech-*.wav`;合成前清除 Markdown 符號 | P0 | 〔觀察〕`taiwan_ai.py:128-142` |
| FR-4 | 產生 16:9 封面:推理模型寫英文 prompt → 卸載 LLM → FLUX 1360×768 → 縮放裁切 1920×1080 → 底部疊中文標題 | P0 | 〔觀察〕`podcast_studio.py:52-59`、`media.py:17-71` |
| FR-5 | 封面 + 音訊合成 1920×1080 H.264/AAC MP4 | P0 | 〔觀察〕`media.py:111-124` |
| FR-6 | 字幕:依標點切句(單句上限 24 字,再以逗號切)、依字數比例分配時間;MP4 內嵌軟字幕(mov_text)並另存 `.srt` | P1 | 〔觀察〕`media.py:79-108`;〔推論〕決策來源 `PODCAST_STUDIO.md §8 #3` |
| FR-7 | 語音與封面兩步互不依賴,可任意順序 | P1 | 〔推論〕`PODCAST_STUDIO.md §2`;〔觀察〕兩個按鈕無相依 |
| FR-8 | MCP 工具 `reason(prompt, think=true, heavy=false)` 回傳台灣正體文字 | P0 | 〔觀察〕`local_models_mcp.py:32-48` |
| FR-9 | MCP 工具 `taiwanize(text)` | P1 | 〔觀察〕`local_models_mcp.py:51-57` |
| FR-10 | MCP 工具 `generate_image(prompt, width=1024, height=1024)`,寬高須為 16 倍數 | P0 | 〔觀察〕`local_models_mcp.py:60-69` |
| FR-11 | MCP 工具 `speak(text)` 回傳 WAV 絕對路徑 | P0 | 〔觀察〕`local_models_mcp.py:72-79` |
| FR-12 | MCP 工具 `make_video(image_path, audio_path, script="")`,有 script 時附字幕 | P1 | 〔觀察〕`local_models_mcp.py:82-92` |
| FR-13 | MCP 工具 `list_models()` 回報各角色模型、是否已下載、目前載入記憶體的模型 | P2 | 〔觀察〕`local_models_mcp.py:95-107` |
| FR-14 | `taiwan_ai.py` CLI:`ask`(可 `--speak`/`--heavy`/`--no-think`)、`code`、`image`、`speak`、`auto` | — | 〔觀察〕程式仍存在 `taiwan_ai.py:89-171`。**棄用**(2026-10-22,使用者決定「不需要 CLI,只要網頁」;見 Q2)。程式移除須另開 CHG,導入不動程式 |
| FR-15 | 在 macOS ARM 重建 BreezyVoice(移除 CUDA/Linux 套件,以簡易數字正規化取代 WeTextProcessing) | P1 | 〔觀察〕`setup_breezyvoice.sh` |

優先級為〔推論〕:依 `PODCAST_STUDIO.md §1` 的五步流程定 P0,其餘依附屬程度定。待使用者確認。

### 4.1 v1.1 新增需求(2026-10-22,使用者提出;未實作)

> 來源:使用者指示「不需要 CLI 只要網頁」「網頁能配置模型 MCP 並且可以 drag and drop」「兩者都要可支援」(檔案拖放 + 節點拖拉編排),並選定:網頁架構 = FastAPI + 原生 JS;模型設定範圍 = 角色模型(與 MCP 共用)+ MCP 註冊管理。
> FR-1~7 的**功能**保留,**實作**由 Gradio 四分頁改為節點畫布(CHG-20261022-01)。

| 編號 | 需求 | 優先級 | 對應 CHG |
|------|------|--------|----------|
| FR-16 | 網頁以**節點畫布**編排流程:從節點清單拖出節點、拖線連接輸出→輸入;連線依型別(text / image / audio / video)檢查,型別不符不准連;按「執行」依拓撲順序**逐一**執行,每個節點顯示狀態(待執行/執行中/完成/失敗)與輸出預覽 | P0 | CHG-20261022-01 |
| FR-17 | 開啟網頁即載入**預設範本**,等同原四步流程(主題 → 文案 → 台灣用語 → 語音;標題 → 封面;封面 + 語音 + 文案 → 影片) | P0 | CHG-20261022-01 |
| FR-18 | 流程可存檔 / 載入(JSON,存 `workflows/`) | P1 | CHG-20261022-01 |
| FR-19 | **檔案拖放**:把 `.txt/.md`、`.png/.jpg/.webp`、`.wav/.mp3/.m4a` 拖到畫布空白處 → 建立對應型別的「檔案輸入」節點;拖到既有節點的輸入口 → 以該檔取代此輸入。上傳檔存 `outputs/uploads/` | P0 | CHG-20261022-01 |
| FR-20 | 文字節點的輸出可在節點上直接編輯,下游節點使用編輯後的文字(取代 FR-2 的文字框);「AI 修改」是一種節點 | P0 | CHG-20261022-01 |
| FR-21 | **模型設定頁**:每個角色(推理、重型推理、台灣用語、生圖、語音聲線)從 Ollama 已下載模型 / 已安裝工具中選擇,並設定參數(think、num_ctx、steps);存 `config/models.json`;網頁與 local-models MCP **共用同一份**,MCP 每次工具呼叫重讀 | P0 | CHG-20261022-01 |
| FR-22 | **MCP 註冊管理**:設定頁顯示 local-models 在 Claude Code / Codex 的註冊狀態,可註冊或移除;一律透過官方 CLI(`claude mcp …`、`codex mcp …`),不直接編輯 `~/.claude.json`、`~/.codex/config.toml` | P1 | CHG-20261022-02 |
| FR-23 | 設定頁可調整**審議席位模型**(DIR-1 的席位分配表),存在同一份 `config/models.json` | P2 | CHG-20261022-01 |
| FR-14 | (重申)CLI 棄用:移除 `taiwan_ai.py` 的 CLI 與 `code` 角色 | — | CHG-20261022-01 |

### 4.2 v1.2 新增需求(2026-10-22,使用者提出;未實作)

> 來源:使用者指示「畫面編輯採取影片編輯畫面」「可以設定說話語音中斷時間長度(增加停頓感)以及設定特定字詞或句的語調」,並選定:時間軸為主畫面、節點畫布改為「生成流程」分頁;語調 = 注音聲調標註(BreezyVoice 原生支援)。

| 編號 | 需求 | 優先級 | 對應 CHG |
|------|------|--------|----------|
| FR-24 | 主畫面為**影片編輯器**:素材庫(拖入檔案 + 生成流程產出)、預覽視窗(瀏覽器內即時播放畫面 + 語音 + 字幕,不必先渲染)、屬性面板、時間軸(畫面軌、語音軌、字幕軌)。節點畫布(FR-16)移到「生成流程」分頁 | P0 | CHG-20261022-04 |
| FR-25 | 語音**逐句分段合成**:文稿依句尾標點切成語音片段;改一句只重新合成該句 | P0 | CHG-20261022-04 |
| FR-26 | **停頓長度**:全域預設(逗號、句號、段落各一個秒數)+ 每個句間個別覆寫;可在時間軸上拖拉片段間空隙調整;範圍 0–5 秒,精度 0.1 秒 | P0 | CHG-20261022-04 |
| FR-27 | **聲調標註**:在文稿或字幕軌選取字詞,顯示自動注音,可改注音與聲調(一~四聲、輕聲);存為 BreezyVoice 的 `字[:注音]` 標記;只重新合成受影響的句 | P0 | CHG-20261022-04 |
| FR-28 | 字幕時間依**實際片段長度**計算(取代依字數比例估算);長句在片段內再切成 ≤ 24 字的字幕 | P1 | CHG-20261022-04 |
| FR-29 | 畫面軌可放多張圖,拖拉調整起訖;預設一張封面撐滿全長 | P1 | CHG-20261022-04 |
| FR-30 | 依時間軸**匯出** MP4(1920×1080)+ SRT;專案可存檔 / 載入,存檔保留最近 10 個版本 | P0 | CHG-20261022-04 |

### 4.3 v1.3 新增與修改(2026-10-23,使用者提出;未實作)

> 來源:使用者指示(2026-10-23):「語音部分語速太慢 要能設定某段的語速倍率」「不要用 tab 也不要在上面說明順序與本機說明」「每個步驟都是下一步」「需要 TAB 的只有建立 podcast、設定與免責說明授權」;並選定:節點畫布放進「設定」當進階、語速 = 全域預設 + 每句覆寫。

| 編號 | 需求 | 優先級 | 對應 CHG |
|------|------|--------|----------|
| FR-31 | 網頁**只有三個分頁**:建立 Podcast、設定、免責說明與授權;頁首與各頁**不放**步驟順序說明或「本機執行」之類的說明文字 | P0 | CHG-20261022-04 |
| FR-32 | 「建立 Podcast」為**步驟精靈**:每次只顯示一個步驟,只有「上一步 / 下一步」;步驟由「設定 › 進階流程」目前選用的流程決定,預設 ① 文稿 ② 語音 ③ 封面 ④ 剪輯(時間軸)⑤ 匯出;每一步都可拖入自己的檔案取代該步的 AI 產出。註(v1.8,CHG-20261022-04 修訂 3 R3-1):「目前選用的流程」即預設範本 `workflows/default.json`,精靈讀 `GET /api/workflows/default` 的頂層 `steps`,不另設選用流程的設定鍵 | P0 | CHG-20261022-04 |
| FR-33 | **語速倍率**:設定中有全域預設(預設 1.15×);語音步驟與剪輯步驟中每一句可個別覆寫,範圍 0.5–2.0×、精度 0.05;以 ffmpeg `atempo` 變速並保留音高;**只改語速不重新合成** | P0 | CHG-20261022-04 |
| FR-34 | 「免責說明與授權」分頁:AI 生成內容聲明、各模型與元件的授權(逐項列出,來源取自各模型卡 / LICENSE,取不到標「未知」)、聲線複製須取得聲音所有人同意的提醒 | P1 | CHG-20261022-04 |
| FR-16(修改) | 節點畫布由主畫面改放「設定 › 進階流程」,用來調整精靈的步驟與模型;一般使用不需要看到它 | P1 | CHG-20261022-01 |
| FR-24(修改) | 時間軸編輯器不再是主畫面,改為精靈的「④ 剪輯」步驟;素材庫、預覽、屬性、三軌時間軸的內容不變 | P0 | CHG-20261022-04 |

### 4.4 v1.5 修改(2026-10-26,使用者提出;未實作)

> 來源:使用者指示(2026-10-25/26):「可透過使用sqlite管理模型配置並且能在local網站中設定」「進入後首先會是兩個card 分別是精靈和完整模式 然後右上角有icon能進行設定」「如果模型的語音輸出整段會花比較時間 可以評估改採分批每句輸出來改善 實際上已測試後得到的結論為主 這樣在調整間隔也比較有彈性」;並選定:完整模式 = 單頁完整編輯器(文稿、語音、封面、時間軸同一畫面,無步驟);免責說明與授權 = 首頁底部連結(設定頁也可進入)。

| 編號 | 需求 | 優先級 | 對應 CHG |
|------|------|--------|----------|
| FR-21(修改) | 模型設定改存 SQLite(`config/studio.db`,不入 git),在網頁設定頁管理;網頁與 local-models MCP 仍共用同一份,MCP 每次工具呼叫重讀;既有 `config/models.json` 只在資料庫不存在時匯入一次 | P0 | CHG-20261022-01 修訂 2 |
| FR-25(修改) | 逐句合成定案為「逐句輸出、模型載入一次、G2PW `num_workers = 0`」,每句完成即可播放(依 2026-10-26 實測,見 CHG-20261022-04 修訂 2) | P0 | CHG-20261022-04 修訂 2 |
| FR-31(修改) | 取代「只有三個分頁」:首頁只有「精靈」「完整模式」兩張卡片(卡片只顯示圖示與名稱,不放說明文字;CHG-20261030-01),右上角設定圖示開啟設定頁,底部有「免責說明與授權」連結;網頁不使用分頁列;頁首與各頁**不放**步驟順序說明或「本機執行」之類的說明文字 | P0 | CHG-20261022-04 修訂 2、CHG-20261022-01 修訂 2 |
| FR-35 | 「完整模式」:單一畫面的完整編輯器,文稿、語音、封面、素材庫、預覽、屬性、時間軸同時可見,沒有上一步 / 下一步;與精靈共用同一份專案資料 | P0 | CHG-20261022-04 修訂 2 |
| FR-34(修改) | 「免責說明與授權」由分頁改為首頁底部與設定頁底部的連結開啟;內容不變 | P1 | CHG-20261022-04 修訂 2 |

### 4.5 v1.9 新增與修改(2026-10-29,使用者提出;CHG-20261029-01)

> 來源:使用者指示(2026-10-27~29,原話見 CHG-20261029-01「## 動機」):連音只限定字與字、清晰度為「咬字含糊程度」、語調折線(使用者可設定圓弧程度)、拉桿以百分比顯示;ACC-20261028-01 P2 句間停頓比設定長「併入下筆 CHG」;合音(2~4 字)、合音詞庫可匯入匯出、匯入上限由後台設定。

| 編號 | 需求 | 優先級 | 對應 CHG |
|------|------|--------|----------|
| FR-26(修改) | 停頓以**語音邊界**計:合成片段一律裁掉前後低於 -40 dBFS 的段落(各留 30 ms、10 ms 淡入淡出),設定的停頓即實際聽到的停頓(±0.1 秒) | P0 | CHG-20261029-01 |
| FR-36 | **連音**:每句百分比拉桿(0–100%),只縮短句內字與字之間 30–120 ms 的空隙與估計字界交叉淡化,句與句之間仍由停頓決定;不重新合成 | P1 | CHG-20261029-01 |
| FR-37 | **清晰度**(咬字含糊程度):每句與每個字詞的百分比拉桿,100% 為字正腔圓,越低越含糊(子音弱化、轉接抹平為主);不只是低通或音量;不重新合成 | P1 | CHG-20261029-01 |
| FR-38 | **語調折線**:時間軸語音片段上的菱形關鍵點(新增 / 拖曳 / 刪除),−6~+6 半音,以「圓弧」百分比設定轉角圓滑程度;不重新合成 | P1 | CHG-20261029-01 |
| FR-39 | **合音**:相鄰 2~4 個漢字合成較少音節(規則 + 詞庫;詞庫有顯示字時以顯示字送模型、不加注音,否則以注音標註送模型;字幕顯示原文);文稿編輯時以三色波浪底線標示可合音處(未決定 / 啟用 / 停用),啟用後以浮層顯示合音詞;需重新合成該句 | P1 | CHG-20261029-01 |
| FR-40 | **合音詞庫**:設定頁可新增、編輯、停用、刪除 / 還原、匯出 JSON / CSV、匯入(差異預覽 + 逐項保留);匯入大小與筆數上限由設定頁調整 | P1 | CHG-20261029-01 |
| FR-21(註) | 設定資料庫 schema 3:新增 `fusion_words`、`fusion_settings` 兩表(v2 自動升級,不改既有三表) | P0 | CHG-20261029-01 |

### 4.6 可選功能(optional;只有使用者提到才處理,不屬待辦)

> 本節收錄使用者提過、但明確歸為可選的功能:不給 FR 編號、不列優先級、不列入 §7 驗收條件與 §9 待補項,也不列入任何 CHG 的 Tasks 或「## 後續改善」;只有使用者再次提起時才處理。

- **AI 寫稿可用對話方式調整草稿內容**。使用者原話(2026-10-29):
  - 「目前的全部功能完成後 再考慮增進AI寫稿的機制 像是可用對話的方式調整草稿內容…」
  - 「寫進文檔但歸類於需求但不屬於待辦 以讓AI記憶常駐而不作為真的待辦」
  - 「正式歸類於optional 可選功能 只有使用者提到才處理」
  - 補記(2026-11-01):讓語音聽起來更自然、不換模型就能著手的三個方向。以下三點由派發者 2026-11-01 回答使用者提問時對照 BreezyVoice 提出,使用者同意納入本條;依本節節頭歸為可選功能,不屬待辦、不列優先級:
    1. 把腳本改寫成口語(短句、去書面語,數字與縮寫轉成念法)。
    2. 拉長合成的切段單位,或在段與段之間保留上下文,避免逐句合成使語調每句歸零、句與句接不起來。(與 FR-25 逐句分段合成相關;日後要做需另開 CHG 一併處理 FR-25)
    3. 換一個更像在聊天的 zero-shot 參考音檔(參考音檔的說話風格會直接影響語調)。
  - 使用者原話(2026-11-01):
    - 「可以納入低優先度待處理事項」
    - 「可以放在之前提到的對話機制調整文案上」
    - 「開 CHG 寫進 §4.6」

### 4.7 v1.18 架構調整對既有需求的影響(2026-11-22,CHG-20261122-02;代決,確認閘 2026-11-23 使用者確認)

> 原則:**需求語意保留、操作方式改寫,不刪需求**。下表只列描述中綁定「網頁 / HTTP / macOS」的 FR;未列者(FR-2、3、5~9、11~13、18、20、23、25~30、33、36~40)語意與平台無關,不改。改寫只約束 Rust 應用程式;過渡期 Python 網頁版仍依原文。各條的 Rust 版驗收條件由路線圖對應模組的 CHG 寫入 §7,不在本筆定案。

| FR | 原描述中綁定之處 | 影響 | 處置(Rust 應用程式適用) |
|----|------------------|------|---------------------------|
| FR-1 | 「推理模型寫初稿 → Breeze2 潤飾 → OpenCC `s2twp`」 | OpenCC 在 Rust 需另找實作 | 語意不變;簡轉繁仍以 OpenCC `s2twp` 規則為準(Rust 綁定或外部程序由 `taiwan_ai` 模組 CHG 決定),輸出須與 Python 版逐字一致 |
| FR-4、FR-10 | 「FLUX 1360×768」(`mflux`,只在 Apple Silicon) | Windows / Linux 沒有 MLX | 語意不變;macOS 續用 mflux,Windows / Linux 改用跨平台本機生圖後端(CHG-20261122-02 代決推薦 stable-diffusion.cpp,同為 FLUX.1-schnell 模型);兩後端畫面不要求逐像素相同,只要求尺寸與流程相同 |
| FR-4 | 底部疊中文標題(STHeiti 字型路徑寫死) | Windows / Linux 沒有 STHeiti | 語意不變;字型改為隨附開源繁中字型或使用者選擇(代決,見 §6 Q11) |
| FR-15 | 「在 macOS ARM 重建 BreezyVoice」 | Windows / Linux 需各自重建 | 修改為「在三平台各自重建 BreezyVoice」;可行性〔未知〕,由 `tts_service` 模組 CHG 實測(§6 Q10) |
| FR-16、FR-17 | 「網頁以節點畫布編排」「開啟網頁即載入預設範本」 | 沒有網頁 | 「網頁」改為「應用程式」;節點拖拉、型別檢查、拓撲逐一執行、狀態與預覽、預設範本不變 |
| FR-19 | 檔案拖到畫布;「上傳檔存 `outputs/uploads/`」;超過 200 MB 回 413 | 沒有 HTTP 上傳 | 由作業系統檔案管理員拖進視窗;白名單、200 MB 上限、檔名由程式重新產生、只寫 `outputs/uploads/` 不變;HTTP 狀態碼改為等義的錯誤訊息 |
| FR-21 | 「在網頁設定頁管理」 | 沒有網頁 | 改為「在應用程式設定頁管理」;`config/studio.db`(schema 3)仍是唯一來源,與 MCP 共用,MCP 每次呼叫重讀 |
| FR-22 | 經 `~/.local/bin/claude`、`~/.local/bin/codex` 官方 CLI | 三平台 CLI 安裝位置不同 | 語意不變(只透過官方 CLI、不直接改設定檔、逐次確認);CLI 位置改為依平台尋找,由 `mcp_registry` 模組 CHG 決定 |
| FR-24 | 「預覽視窗(瀏覽器內即時播放…)」 | 沒有瀏覽器 | 改為「應用程式內即時播放畫面 + 語音 + 字幕,不必先渲染」;其餘不變 |
| FR-31、FR-34、FR-35 | 「網頁不使用分頁列」、首頁卡片、右上角設定圖示、底部連結 | 沒有網頁 | 「網頁」改為「應用程式視窗」;卡片只有圖示與名稱、無分頁列、不放步驟說明或「本機執行」字樣等規則不變 |
| FR-32 | 「精靈讀 `GET /api/workflows/default` 的頂層 `steps`」 | 沒有 HTTP API | 改為「精靈讀 `workflows/default.json` 的頂層 `steps`」;語意不變 |
| FR-14 | (已棄用) | — | 不移植 |

## 5. 非功能需求

| 類別 | 要求 | 來源等級 |
|------|------|----------|
| 隱私 / 離線 | 推理、生圖、語音、影片全部在本機執行;不呼叫雲端 API | 〔觀察〕程式中對外連線只有 `localhost:11434`(Ollama);〔例外,觀察〕`setup_breezyvoice.sh` 會 `git clone` GitHub 與下載套件(建置期,非執行期) |
| 安全 | 網頁只監聽 `127.0.0.1`;MCP 只走 stdio,不開網路埠;Gradio `allowed_paths` 只開 `outputs/` | 〔觀察〕`podcast_studio.py:114`、`local_models_mcp.py:112` |
| 記憶體 | 24 GB 統一記憶體同時只跑一個重型工作;生圖前卸載 LLM(FLUX 峰值約 14–16 GB) | 〔觀察〕MCP 有全域鎖 `local_models_mcp.py:22`;〔觀察〕網頁沒有對應的鎖,見 ADP-2;〔觀察〕heavy 模型不在卸載清單,見 ADP-1 |
| 效能 | 語音 CPU 約 9 分鐘 / 每分鐘音檔;生圖約 20 秒;`reason(heavy, think)` 可能 >10 分鐘 | 〔推論〕數字來自 `PODCAST_STUDIO.md §6, §11` 與程式註解,**未在導入時量測** |
| 逾時 | LLM 請求 1800 秒;MCP client 端需設 `MCP_TOOL_TIMEOUT=1800000`(Claude Code)/ `tool_timeout_sec=1800`(Codex) | 〔觀察〕`taiwan_ai.py:68`;〔推論〕client 端設定見 `PODCAST_STUDIO.md §10.3`(在 repo 外,無法驗證) |
| MCP 協定 | 工具執行期間 stdout 必須導向 stderr | 〔觀察〕`local_models_mcp.py:25-29` |
| 可維護性 | 單檔 PEP 723 `uv run --script`,依賴宣告在檔頭 | 〔觀察〕 |
| 相容性 | macOS(STHeiti 字型路徑、`~/.local/bin/mflux-generate`、`.claude/launch.json` 寫死的家目錄下 `~/.local/bin/uv` 絕對路徑;帳本一律以 `~` 表示家目錄,見 KN-3) | 〔觀察〕`media.py:12`、`taiwan_ai.py:48`、`.claude/launch.json` |
| 離線前端(v1.1) | 前端免建置(本機沒有 node/npm);第三方 JS/CSS 一律存進 repo(`static/vendor/`),執行期不從 CDN 載入 | 使用者決定(2026-10-22) |
| 上傳(v1.1) | 只收白名單副檔名;單檔上限 200 MB;檔名由伺服器重新產生(不信任使用者檔名);只能讀寫 `outputs/` 之下,拒絕路徑穿越 | 新需求 FR-19 的安全要求 |
| 重型工作互斥(v1.1) | 網頁與 MCP **跨行程**共用一把檔案鎖,同時只跑一個重型工作(解 ADP-2) | 新需求 |
| 全域設定(v1.1) | 寫 repo 外設定(MCP 註冊)必須使用者在網頁上逐次按下確認,且只透過官方 CLI | 新需求 FR-22 |
| 開發流程(v1.4;v1.19 改五項) | merge 前 CI 全綠:`document`、`chg`、`program`、`review`、`rust` 五項 check 全部通過才能 merge 進 main;由 main ruleset 強制 | CHG-20261022-03 / DIR-2;CHG-20261123-01 |

> v1.18 架構調整新增與改寫的非功能需求見 §6.1(草案 PR 合入 main 後生效)。

## 6. 限制與假設

- 限制:
  - 〔觀察〕只能在 macOS 執行(硬寫字型路徑與工具路徑)
  - 〔觀察〕依賴本機 Ollama、`mflux-generate`、`tools/BreezyVoice/.venv`;三者都不在 repo 內
  - 〔推論,來源 `PODCAST_STUDIO.md §6`〕BreezyVoice 只有官方範例女聲;FLUX 畫不出中文字
- 假設:
  - 〔推論〕使用者是唯一操作者,網頁與 MCP 不會被多人同時使用
  - 〔推論〕每分鐘 250 字是台灣華語播報語速(`podcast_studio.py:25` 註解)
- 待確認(決策,需使用者回答;逐題處理):
  - **Q1** `podcast_studio.py` / `media.py` 目前標示「暫停、未端到端測試」(`PODCAST_STUDIO.md §11`)——仍在範圍內、要恢復嗎?建議:保留在範圍,以 ADP-6 的端到端驗收作為恢復的第一筆變更。
  - ~~**Q2** `taiwan_ai.py` 的 CLI 仍要維護嗎?~~ **已決定(2026-10-22,使用者)**:不需要 CLI,只要網頁。FR-14 棄用;`taiwan_ai.py` 保留為共用函式庫;CLI 程式(`ask`/`code`/`image`/`auto`/`main`)與 `code` 角色的移除走導入後的 CHG。
  - **導入期間使用者提出的新需求**(不屬於現況盤點,**不在導入 commit 內實作或定案**,導入後以 CHG 進 requirement-analysis):網頁能配置模型(與 MCP 共用)、網頁支援 drag and drop。
  - **Q3** 驗收標準的量化門檻(例:2 分鐘稿端到端幾分鐘內產出、字幕時間誤差上限)。建議:先以「端到端跑完且產出可播放 MP4 + SRT」為門檻,效能數字等量測後再訂。
  - **Q4** `PODCAST_STUDIO.md` 與本帳本的關係:保留為人寫的設計文件(本帳本引用它),或日後併入 `docs/structure/`?建議:保留不動,本帳本只引用。
- 限制與假設(v1.18,CHG-20261122-02):
  - 〔觀察〕現行 Python 版無法在 Windows 原生執行:`heavy_lock`、`project`、`settings` 直接 import `fcntl`,`mcp_registry` 直接 import `pwd`,`studio_server`、`taiwan_ai`、`media`、`local_models_mcp` 經由它們間接失敗;`safe_fs` 依賴 `dir_fd`、`O_NOFOLLOW`、`O_DIRECTORY`(Windows 沒有)。2026-11-22 Windows 上 `scripts/check.sh` 收集階段 22 個錯誤(派發者回報;起草者未重跑)
  - 〔觀察〕mflux 依賴 Apple MLX,只在 Apple Silicon 執行;BreezyVoice 是 PyTorch Python(`tools/BreezyVoice/.venv`),只能以外部程序呼叫;Ollama 跨平台;ffmpeg 目前取自 Python 套件 `imageio_ffmpeg` 附帶的執行檔(`media.py`、`tts_service.py`),不是系統 ffmpeg
  - 〔推論〕GitHub-hosted runner 沒有 GPU、Ollama 與模型檔,CI 只能以替身測試外部引擎;真實引擎的三平台驗證只能在使用者實機上做
  - 〔使用者決定,v1.21,CHG-20261202-01〕Rust 應用程式不需要 Ollama(語言模型推理引擎內建、模型隨安裝包附帶於 `models/`);Python 網頁版、Python MCP 與治理工具(`scripts/local_review.py` 的 impact、drift 席)仍需要本機 Ollama
- 限制與假設(v1.23,CHG-20261207-04;§8「技術約束」第一點與語言模型一點的依據與細節):
  - 〔使用者決定〕GUI 框架定案為 egui / eframe:
    - 定案依據:使用者本人在 Mac(MacBook Pro、Apple M5 Pro、macOS 26.5.1)以注音測試視窗實測七步(組字、候選字選取、游標位置、選字後文字正確等),2026-12-08 答「全部正常」;T4 改到時間軸後 2026-12-10 重測,答「都正常」。依該 CHG 確認閘 Q4 (甲),Mac 合格即採用。
    - 〔Windows 保留〕〔Linux 保留〕兩平台的實機注音與畫面確認保留到使用者決定交接時;屆時不合格就停下重評(依 CHG-20261122-02 代決 3 的順序評 iced、Slint;改用備案須使用者同意並以 CHG 修訂處理)。三平台 CI 仍須能建置並通過無螢幕測試。
    - 引入的 crate(新 crate `crates/studio-app`,執行檔 `podcast-studio`):`eframe`(含 `egui`)0.38.0,MIT OR Apache-2.0,視窗、輸入與繪圖,只開 `glow`、`wayland`、`x11`;`egui_kittest` 0.38.0,MIT OR Apache-2.0,只用於無螢幕畫面測試;`jiff` 1.1.0,Unlicense OR MIT,專案清單的本地時間。連帶相依 259 個第三方 package,授權與來源都在 `deny.toml` 的白名單內(未放寬);清單見該 CHG「#### T1 查證結果」。隨附字型 Noto Sans TC Regular 2.004(SIL OFL 1.1,附授權全文、來源與 SHA-256)是資料檔,不經 `deny.toml`。
    - **暫時限制:新視窗暫不支援螢幕報讀軟體**(例:Mac 的 VoiceOver;三個平台都是)。原因:`eframe` 的 `accesskit` 在 Linux 帶入三個已公告停止維護的套件(RUSTSEC-2026-0370、0371、0372),使用者 2026-12-08 選擇先關掉,不放寬 `deny.toml`;網頁版不受影響。加回條件:上游發佈的版本不再帶入這三個套件,而且不必放寬 `deny.toml`;屆時另開 CHG,新增下載先取得使用者同意。原因與加回條件詳見 CHG-20261207-04「#### 停點 A 紀錄(2026-12-08)」;使用者 2026-12-08 答「要，寫進去」。
  - 〔使用者決定〕語言模型一律走內建引擎:使用者 2026-12-09 原話「無論哪種情況都要走內建引擎」,派發者的理解(Rust 應用程式的語言模型無論哪種情況都在行程內以 llama.cpp 執行,v1.21 的內建引擎 `crates/llm`;模型載入失敗時顯示錯誤,不退回 Ollama,也不提供切換引擎的選項)已向使用者說明、使用者沒有更正(CHG-20261207-04「## 派發記錄」的「使用者指示」列)。只涵蓋 Rust 應用程式的語言模型;Python 網頁版、Python MCP 與治理工具過渡期照舊使用 Ollama
- 待確認(v1.18,需使用者回答;不阻擋確認閘,但對應的路線圖 CHG 開工前要有答案):
  - **Q5** 「高效率」指的是哪些面向,§6.1 效能(待量化)五項指標的目標數字各是多少?(建議:先由路線圖「GUI 框架定案與應用程式殼」那筆 CHG 量出 Python 版基準值,再訂目標)
  - **Q6** 三平台操作驗收用的實機:Windows、Linux 各有哪台機器(CPU、GPU 廠牌與記憶體)?沒有實機的平台是否接受只有 CI 證據?
    - 〔v1.23 註,CHG-20261207-04〕Mac 部分:使用者在自己的 MacBook Pro(Apple M5 Pro、24 GB、macOS 26.5.1)實測新視窗的注音輸入,2026-12-08 合格(答「全部正常」),T4 改到時間軸後 2026-12-10 重測合格(答「都正常」);依該 CHG 確認閘 Q4 (甲),Windows、Linux 實機保留,由使用者決定交接時點。本題的 Windows、Linux 機器與「沒有實機的平台是否接受只有 CI 證據」仍待回答
  - **Q7** 支援範圍:macOS 是否含 Intel;Windows 版本;Linux 發行版與視窗系統(X11 / Wayland);是否支援 ARM 版 Windows / Linux
  - **Q8** 發佈方式:只需要從原始碼 `cargo build`,或需要安裝檔(dmg / msi / AppImage 等)與程式碼簽章?
  - **Q9** 資料位置:沿用 repo 目錄下的 `projects/`、`config/`、`outputs/`、`workflows/`,或改到各平台的使用者資料目錄(改的話以複製方式移轉、不搬移原檔)?
  - **Q10** Windows / Linux 上的 BreezyVoice:接受只用 CPU(預期很慢)嗎?若重建不可行,這兩個平台的語音功能如何處置?
  - **Q11** 封面標題字型:三平台統一隨附開源繁中字型(macOS 封面外觀會與現在不同),或各平台用系統字型、macOS 續用 STHeiti?
  - **Q12** Python 網頁版的退役時點:Rust 應用程式功能涵蓋完畢後刪除,或長期保留為備援?

### 6.1 非功能需求:v1.18 新增與改寫(CHG-20261122-02;草案 PR 合入 main 後生效)

> 本節屬於 §5 非功能需求,放在 §6 之下是因為審議工具(`scripts/local_review.py`)送給意見席的 §5 參考資料上限 3000 字,§5 本體須維持在上限內。

> 上表的「安全」「可維護性」「相容性」「離線前端」四列描述現況與過渡期 Python 網頁版,繼續適用於尚未遷移的部分;Rust 應用程式改依下表。

| 類別 | 要求 | 來源等級 |
|------|------|----------|
| 跨平台 | 支援 **macOS、Windows、Linux** 三平台;三平台都列為支援平台,並在 CI 矩陣測試(GitHub-hosted `macos-latest`、`windows-latest`、`ubuntu-latest`)。各平台的最低版本、CPU 架構(macOS Intel、Windows / Linux ARM 是否支援)與 Linux 發行版 / 視窗系統〔未知〕(§6 Q7) | 使用者決定(2026-11-22,選「macOS + Windows + Linux (Recommended)」) |
| 應用程式形態 | Rust **原生 GUI 桌面應用程式**(不用 WebView、不開本機網頁伺服器);前後端分離不是硬性規定,可為單一應用程式 | 使用者決定(2026-11-22,選「純 Rust 原生 GUI」;原話「不必把前後端分離為硬性規定,可為應用程式」) |
| 效能(待量化) | 「高效率」以下列指標量測,**目標數字〔未知〕待使用者給定**(§6 Q5),在數字給定前只量測、不判通過與否:(1) 冷啟動到首頁可操作的時間;(2) 閒置常駐記憶體(不含 Ollama、BreezyVoice、生圖等外部引擎;v1.23 定義:停在首頁、沒有載入語言模型、閒置 60 秒的程式記憶體,載入語言模型後的用量另列);(3) 時間軸拖拉片段或關鍵點時,輸入到畫面更新的延遲與幀率(以 2000 片段專案量測);(4) 開啟專案(2000 片段、含波形)到可編輯的時間;(5) 匯出時除 ffmpeg 編碼以外的額外耗時。基準值由路線圖「GUI 框架定案與應用程式殼」那筆 CHG 以現行 Python 網頁版在同一台機器量測(v1.23:已量 Python 版五項與 Rust 版 (1)(2),只量測、不判定,數字見 CHG-20261207-04「### 效能基準紀錄」,2026-12-10 使用者 Mac) | 使用者原話「架構調整為跨平台 高效率」;指標為代決;(2) 的定義為 CHG-20261207-04 確認閘 Q5 (甲)(使用者 2026-12-08 答「可以，全照推薦」) |
| 效能(界線) | 推理、語音合成、生圖的耗時由推理與生成引擎(內建語言模型引擎 llama.cpp、BreezyVoice、mflux / 生圖後端)決定,改寫 Rust **不承諾**縮短 | 〔推論〕這些引擎不在改寫範圍;語言模型引擎改為行程內內建(v1.21,CHG-20261202-01)後仍是第三方 llama.cpp,推理速度不因改寫而改變 |
| 安全(應用程式) | Rust 應用程式**不開任何監聽埠**(取代「網頁只監聽 `127.0.0.1`」)、**不建立任何網路連線**(含 loopback;語言模型由內建引擎在行程內執行,v1.21);MCP 只走 stdio;路徑防護維持「自受信根目錄逐層開啟、不跟隨符號連結、最後一層須為一般檔」的語意,Windows 以對應機制實現(另含 Windows 保留名稱與 `\`、`:` 的名稱檢查) | 代決(CHG-20261122-02 安全影響);網路連線一句 v1.21 依 CHG-20261202-01 代決 2 改寫(確認閘 2026-12-02 使用者確認) |
| 離線(建置期) | Rust 相依套件於建置期下載(`Cargo.lock` 入 git、版本釘死),執行期不下載任何東西;字型等資源隨程式附帶;語言模型檔隨安裝包附帶或於安裝期取得,以清單釘定的 SHA-256 核對,執行期不下載(v1.21) | 比照 `setup_breezyvoice.sh` 的建置期例外;代決;模型檔一句依 CHG-20261202-01 代決 8、12 |
| 資料相容 | 既有 `projects/`(專案檔 schema 2 與 `history/`)、`config/studio.db`(schema 3)、`workflows/` 必須可由 Rust 應用程式直接讀寫,**不得要求使用者重建或手動轉換資料**;過渡期 Python 版與 Rust 版讀寫同一份資料時,彼此的檔案鎖互相排斥 | 代決 |
| 重型工作互斥(v1.18) | v1.1 的跨行程重型工作鎖擴及 Rust 應用程式:Python 網頁版、Python MCP、Rust 應用程式、Rust MCP 共用同一把鎖(`outputs/.heavy.lock`) | 代決 |

## 7. 驗收條件

> 導入**不是**驗收(治理基準點第 6 條)。以下條件**全部未驗證**,狀態以 `docs/acceptance/` 的 ACC 為準。
> v1.18(2026-11-22,CHG-20261122-02):本節既有條件描述的是 Python 網頁版(`uv run --script studio_server.py`、HTTP 狀態碼、`Host` / `Origin` / `X-Studio-Token`),過渡期繼續適用於 Python 版,本筆不改。Rust 應用程式的對應條件依 §4.7 的「保留語意、改寫操作方式」,由路線圖各模組 CHG 逐條寫入本節(例:HTTP 403 / 413 改為「應用程式沒有監聽埠」與等義的拒絕訊息;`uv run --script studio_server.py` 改為 Rust 應用程式的啟動方式),並在三平台各驗一次;未寫入前不得以 Python 版的驗收結果代表 Rust 版。
> v1.6(2026-10-26,CHG-20261022-01 結構文件更新):網頁由 Gradio 四分頁改為 `studio_server.py`(首頁右上角 ⚙ → 設定 › 進階流程的節點畫布),驗收條件改寫為新介面;FR-1~7 的功能要求不變。

- [ ] FR-1/2/17/20:`uv run --script studio_server.py` 後從首頁 ⚙ 進入「設定 › 進階流程」,載入預設範本,填主題與標題按「執行」;2 分鐘稿字數落在 500 ± 20%,全文無簡體字(OpenCC 反向檢查);在文字節點上編輯輸出後該節點標為釘住,重跑時不重新產生、下游使用編輯值
- [ ] FR-3/11:合成語音產出可播放 WAV,長度 > 0;語音合成期間 BreezyVoice 子程序對外連線數為 0(ADP-12)
- [ ] FR-4/10:封面為 1920×1080 PNG,標題完整落在底部帶狀區(含長標題,見 ADP-3)
- [ ] FR-5/6/12:MP4 為 1920×1080 H.264/AAC,含一條 mov_text 字幕軌,另存 `.srt` 且最後一段結束時間 = 音檔長度(±0.5 秒);影片軌與音軌長度差 ≤ 0.1 秒(以 `ffmpeg -i <mp4> -map 0:v|0:a -f null -` 量測;BreezyVoice 的 float WAV 帶字幕可合成)
- [ ] FR-16:從節點清單拖出節點並連線;型別不符的連線被移除並提示;不合法的流程圖送出執行時回 400 並指出節點與埠;每個節點顯示狀態與預覽,失敗節點的下游標「略過:上游失敗」
- [ ] FR-18:流程可存檔 / 載入;同名存檔須確認才覆寫
- [ ] FR-19:把 `.txt` 文稿拖到畫布空白處建立檔案輸入節點、拖到節點輸入口取代該輸入;白名單外的副檔名被拒;超過 200 MB 回 413
- [ ] FR-3/4/10/11/21:設定頁改生圖步數與聲線並儲存後,網頁節點與 MCP `generate_image`、`speak` 的子程序指令列皆反映新值;還原預設後與 CHG-20261026-01 之前相同(CHG-20261026-01)
- [ ] FR-18:畫布另存工作流程(非 `default`)後,`git status --porcelain --untracked-files=all` 無輸出(CHG-20261026-01)
- [ ] FR-21/23:設定頁改推理模型並儲存後,MCP `list_models` 反映新值;`config/studio.db` 存在且 `git status --porcelain` 無輸出;否決席不能存成 `glm4:*`
- [ ] FR-8~13:MCP stdio client 列出 6 個工具,逐一呼叫成功,stdout 只有 JSON-RPC
- [ ] NFR 記憶體與互斥:網頁重型節點執行期間呼叫 MCP `generate_image` 會等待,兩個重型工作的執行區間不重疊;`reason(heavy=true)` 之後立即 `generate_image` 不 OOM(見 ADP-1、ADP-2)
- [ ] NFR 安全:錯誤 `Host` 的請求(含 GET)、缺 `X-Studio-Token` 或錯誤 `Origin` 的改變狀態請求一律 403;`/files/` 取不到 `outputs/` 以外的檔案
- [ ] FR-15:乾淨環境執行 `setup_breezyvoice.sh` 成功,正規化測試輸出含「兩千零二十六年」

> v1.8(2026-10-28,CHG-20261022-04 結構文件更新):加入 FR-24~35。條件取自 CHG-20261022-04 的 Acceptance operation / observe / pass,狀態仍以 ACC 為準。

- [ ] FR-31/34/35:首頁只有「精靈」「完整模式」兩張卡片(只有圖示與名稱,沒有說明文字)、右上角一個 ⚙(`aria-label="設定"`)、底部一個「免責說明與授權」連結,任何頁面沒有分頁列(`role="tab"`)、沒有「本機」字樣或以「→」串起的步驟說明;免責頁逐項列出模型與元件授權(取不到標「未知」)與聲線同意提醒
- [ ] FR-32:精靈一次只顯示一步、只有上一步 / 下一步;步驟取自 `workflows/default.json` 的 `steps`;在「設定 › 進階流程」刪除封面步驟節點並覆寫 `default` 後,精靈步驟不含「封面」且仍含「剪輯」
- [ ] FR-35/24:完整模式在同一畫面顯示文稿、語音、封面、素材庫、預覽、屬性、時間軸三軌,沒有上一步 / 下一步;精靈與完整模式顯示同一份專案內容
- [ ] FR-25:逐句合成,第一句在整批合成結束前就出現在語音軌並可播放;改一句只重新合成該句(伺服器 log 的合成次數);合成期間 worker 對外連線數為 0(ADP-12)
- [ ] FR-26:停頓可在設定(逗號、句號、段落預設)、屬性面板與時間軸拖拉空隙設定,範圍 0–5 秒、精度 0.1 秒;停頓 0 秒的空隙仍可拖拉;匯出的 MP4 第 2、3 句之間以 `silencedetect`(-40 dB)測得 1.5 ± 0.1 秒靜音
- [ ] FR-27:改一個字的聲調(例「好」改四聲)只重新合成該句,試聽確認念法
- [ ] FR-28:SRT 每個 cue 起點與對應片段起點差 ≤ 0.05 秒;超過 24 字的片段切成多個 cue
- [ ] FR-29:畫面軌可放多張圖並拖邊緣調整起訖;預覽中字幕、語音、畫面同步
- [ ] FR-30:匯出 1920×1080 H.264 + AAC + mov_text 與 SRT;專案存檔保留最近 10 版,可還原
- [ ] FR-33:每句語速 0.5–2.0×、精度 0.05,改語速只重做變速、不重新合成;全域預設 1.15×
- [ ] FR-26(v1.9):每個合成片段的後製檔開頭與結尾低於 -40 dBFS 的長度 ≤ 0.05 秒;第 2、3 句之間設 1.5 秒時 `silencedetect`(-40 dB)量得 1.5 ± 0.1 秒
- [ ] FR-36~38:連音 100% 的句子變短 ≥ 5%、句內長於 0.12 秒的低音量段不變;清晰度 0% 時子音能量低 ≥ 18 dB、包絡離散度低 ≥ 25%、RMS 差 ≤ 1 dB;語調 5 點時 pyin 誤差中位 ≤ 1.0 半音;改上述參數 synth 次數 0、shape worker 連線數 0
- [ ] FR-39/40:合音句送模型的文字不含被合併的原字——詞庫有顯示字時為顯示字(例「是醬啊，我也不造。」、不含 `[:`),否則含注音標註;字幕為原文;詞庫匯出 → 匯入往返一致時零寫入;超過上限的檔案回 413 且提示「超過允許大小上限(<N> KB)」「超過筆數上限(<N> 筆)」;`config/studio.db` 升為 schema 3 後既有三表逐列不變

> v1.14(2026-10-30,CHG-20261022-02 結構文件更新):加入 FR-22 驗收條件。條件取自 CHG-20261022-02 的 Acceptance operation / observe / pass,狀態仍以 ACC 為準;FR-22 本文不改。

- [ ] FR-22:進入「設定 › MCP 註冊」(`#/settings/mcp`,`check:false`)時不啟動 MCP 伺服器——`claude mcp get` / `list` 執行 0 次、`local_models_mcp.py` 行程數 0,按「重新檢查」才啟動一次並結束;註冊 / 移除只經官方 CLI(`claude mcp add/remove -s user`、`codex mcp add/remove`),不直接寫 `.claude.json`、`config.toml`、`~/.claude/settings.json`;操作前後真實設定只有 `local-models` 段落變化(Codex 移除再註冊後的差異只有 `tool_timeout_sec` 一行),其他 MCP 伺服器與 `~/.claude/settings.json` 不變;`MCP_TOOL_TIMEOUT` 與 `tool_timeout_sec` 只提醒(Codex 附手動補的 TOML 片段)、不寫入;缺 Token、缺 `confirm`、列舉外的 `client` 分別回 403 / 400 / 422,且設定檔不變

## 8. AI 開發約定

- **進場**:每個 session 先讀 `AGENTS.md` → 本文件 → `docs/structure/*.md` → `docs/knowledge/INDEX.md`。
- **任何修改先走 modification-guide**,在 `docs/changes/` 開 `CHG-YYYYMMDD-NN.md`;第一筆受治理變更必須在 Adopt-commit 之後。
- **禁止替基準點以前補造 CHG**:基準點前沒有治理,這件事本身就是記錄。
- **§9 待補項不得被「順手」修掉**:要修就開 CHG,並在 CHG 引用 ADP 編號。
- **語言**:使用者面文字、程式註解、文件用繁體中文與台灣用語(沿用 `taiwan_ai.TW`)。
- **技術約束(v1.18,CHG-20261122-02;草案 PR 合入 main 後生效)**:
  - **新程式以 Rust 撰寫**;介面為 Rust 原生 GUI 桌面應用程式,**框架定案為 egui / eframe**(v1.23,CHG-20261207-04;Mac 實測合格,Windows、Linux 實機保留;依據與引入的 crate 見 §6);前後端分離不是硬性規定。
    - **暫時限制**:新視窗暫不支援螢幕報讀軟體(v1.23;原因與加回條件見 §6)。
  - **輔助腳本例外(v1.22,CHG-20261206-01)**:建置期或安裝期的輔助腳本可比照 `setup_breezyvoice.sh` 以 shell 撰寫(例如 `scripts/install_llm_check_mac.sh`),不屬「新程式以 Rust 撰寫」的範圍;此例外也涵蓋安裝腳本產生、只以 `exec` 把參數原樣轉交實際執行檔的包裝檔(例如 `~/.local/bin/llm-check`),以及安裝腳本的 Python 測試(例如 `tests/test_install_llm_check_mac.py`)。執行期產品程式仍以 Rust 撰寫。本例外隨 CHG-20261206-01 合併 PR 合入 main 後生效;施工期依該 CHG 確認閘代決施工。
  - 三平台(macOS、Windows、Linux)都要能建置與執行;平台差異集中在少數模組,以條件編譯或抽象層處理,不在業務邏輯中散布平台判斷。
  - Rust 工具鏈以 `rust-toolchain.toml` 釘版本,`Cargo.lock` 入 git;新增 crate 須在引入它的那筆 CHG 列出用途與授權。
  - 外部引擎(Ollama、BreezyVoice、mflux、跨平台生圖後端、ffmpeg)一律以**外部程序或 loopback HTTP(只限 Ollama)**呼叫,不以 FFI 嵌入;BreezyVoice 永遠是外部程序。**例外(v1.21,CHG-20261202-01)**:語言模型推理引擎(llama.cpp,經 `llama-cpp-2`)以 FFI 在 Rust 應用程式行程內嵌入,模型檔隨安裝包附帶於 `models/`;Rust 應用程式不連 Ollama(含 loopback),本條「loopback HTTP(只限 Ollama)」只剩 Python 網頁版、Python MCP 與治理工具過渡期使用。
  - **語言模型一律走內建引擎(v1.23)**:Rust 應用程式的語言模型(寫稿、潤飾)一律在行程內以 llama.cpp 執行,載入失敗就顯示錯誤,不退回 Ollama、不提供切換;Python 網頁版、Python MCP 與治理工具不變(出處見 §6)。
  - **不得要求使用者重建資料**:Rust 版讀寫既有專案檔、設定資料庫與工作流程 JSON 的格式與 schema 版本,不另立新格式;schema 升級沿用「舊版自動升級、未知版本拒絕」規則,並由引入升級的那筆 CHG 定案。
  - **遷移粒度**:一個 Python 模組(或一個不可再拆的功能單元)一筆 CHG;每筆以並行比對證明 Rust 與 Python 行為等價,Python 網頁版照常運作,Python 產品程式到退役 CHG 才一起刪除(`breezy_worker.py` 不移植)。
  - **治理工具**:治理 CI 與審議工具、vendored `.ai-sdlc/` 不在遷移範圍;治理工具的調整待 Rust 版本完成、實際跑過、審查沒問題並合進 main 之後,再另開 CHG 進行。
  - **過渡期**:尚未遷移的 Python 模組維持原規則(下一條 PEP 723、`busy()` 等);Python 版的缺陷修正與小改仍可照常開 CHG,但不再為 Python 網頁版新增功能,除非使用者明示。
- **依賴(Python,過渡期)**:尚未遷移的 Python 模組維持 PEP 723 單檔 script 形式(`uv run --script`),新依賴寫進檔頭 `dependencies`;本條只適用於尚未遷移的模組、`breezy_worker.py` 與治理 CI 腳本(v1.18 起;v1.17 原文:「維持 PEP 723 單檔 script 形式(`uv run --script`),新依賴寫進檔頭 `dependencies`。」)。
- **MCP 工具**:工具內一律用 `busy()`(鎖 + stdout 導向 stderr);新增重型工具必須進同一把鎖。
- **不送資料出本機**:新增任何網路呼叫屬於高風險變更(違反 §5 隱私)。
- **產出物**寫到 `outputs/`,回傳絕對路徑;`outputs/` 不入 git。
- **`tools/BreezyVoice/` 的修改**一律落在 `patches/breezyvoice-mac/` 並由 `setup_breezyvoice.sh` 套用,不直接改 `tools/`。
- **結構設計圖**:預設畫給使用者看並等確認(使用者未表示要跳過)。
- **CI/CD(v1.4,CHG-20261022-03 / DIR-2)**:
  - 每個步驟一個 PR:開自己的分支(`chg/<CHG 編號>-<task>` 或 `docs/<主題>`),commit message 帶 CHG 編號(只改 `docs/knowledge/` 者除外),不直接 push main。
  - merge 前 `document`、`chg`、`program`、`review`、`rust` 五項 check 必須全部通過。`rust` 為三平台(ubuntu、macos、windows)Rust 格式、lint、測試、release 建置、比對工具示範與 cargo-deny 稽核(矩陣 job `rust-platform` 的彙總,任一平台未成功即失敗;CHG-20261123-01)。`review` 檢查看擁有者對目前 head 的六席意見留言,以及排在其後、CHG 相同的統整判定留言(`review-decision` 標記)為 `merge`(DIR-6,CHG-20261028-02);各席判決為意見,不具否決效力。
  - 改到任何程式路徑的 PR,不論風險分級,merge 前一律等使用者核准;只改 `docs/`、`features/` 的 PR 可在 CI 綠後自動 merge。DIR-5 整合分支的 task PR 同樣適用:合入前先在 CHG「## 派發記錄」寫入使用者核准原話並 commit,再合入(DIR-5 第 8 條,CHG-20261030-02)。
  - 改到治理基礎設施路徑(`.github/`、`scripts/ci/`、`tests/ci/`、`.ai-sdlc/`、`scripts/local_review.py`、`scripts/review_decision.py`、`scripts/deploy_local.sh`)的 PR,另需擁有者留言 `<!-- infra-approved sha=<head> -->`。
  - main 只允許 squash merge,squash 標題帶 CHG 編號。
  - 本機審議以 `scripts/local_review.py --pr <編號>` 執行(六席意見;預設 risk、consistency 由 Opus 子代理、security、compliance 由 Codex、impact、drift 由本機 Ollama 擔任,不會選到 27B;DIR-1 第 10 條暫停 27B 期間不得讓 risk 或 security 改回 Ollama 審高風險 CHG)。Opus 席(DIR-1 第 13 條)由派發者以背景方式執行腳本,依 stderr 提示逐份讀出 `outputs/.tmp/local_review/opus/` 下請求檔(每份 prompt 上限 20000 字,超過時分組、每席 CHG 與 diff 各至多 2 組、每組一份;超出的部分不送審)的 prompt 原樣交給以 `.claude/agents/review-seat-opus.md`(Opus、effort medium,工具只有 Write)派出的全新子代理;送審資料全部內嵌在 prompt,子代理不讀檔,唯一寫出物是答案檔;其待審資料交給雲端 Claude 屬使用者明示的資料外送例外,範圍比照 DIR-6 第 10 條。意見留言貼出後,派發者派一個獨立 Claude subagent(預設 Opus、effort medium,非該 PR 施工者)擔任統整席,寫判定 JSON 至 `outputs/.tmp/review_decision/pr-<編號>-<sha12>.json`,再以 `python3 scripts/review_decision.py --pr <編號> --decision-file <JSON> --model <實際模型> --effort <等級>` 貼出判定;派發者不得修改 JSON 內容(DIR-6)。統整席是雲端 Claude,讀取待審資料屬 DIR-6 第 10 條的使用者明示資料外送例外,範圍只限本 repo(已公開)PR 的意見留言、CHG 全文、diff 與 head 檔案內容(含派發者複製進 `docs/changes/screens/<CHG-ID>/` 的畫面截圖,DIR-6 第 11 條),不含 `config/studio.db`、`outputs/`(統整席 prompt 不得指定 `outputs/` 下任何路徑供統整席讀取,DIR-6 第 3 條判定 JSON 的寫出路徑除外)、聲線檔等 repo 外資料;統整席可在暫存目錄以 `git archive` 匯出 head 副本,離線執行 repo 內既有測試,不改 repo、不連網,唯一寫出物仍是判定 JSON(DIR-6 第 12 條);DIR-1 第 9 條(Codex 席)的例外不因此擴大。依 DIR-1 第 12 條,Codex 因用量額度用盡而無法作答時,Codex 擔任的席位(security、compliance)由派發者每席各派一個全新、互不相通的 Opus(effort medium)子代理代答,留言模型標記註明代答(以 `--codex-seats none --opus-seats risk,consistency,security,compliance` 執行);其待審資料交給雲端 Claude 屬資料外送例外,範圍同 DIR-6 第 10 條;Codex 恢復作答後回到 Codex 擔任。

## 9. 導入盤點:具名待補項

> 反推過程中發現的缺陷、空洞與債。**導入不修、也不追認**:每一項要修都要開 CHG 並引用編號;要結案要有 ACC。
> 來源等級:〔觀察〕= 程式路徑讀得到;影響若未重現則標〔推論〕。

| 編號 | 項目 | 證據 | 等級 | 影響 |
|------|------|------|------|------|
| ADP-1 | **由 CHG-20261022-01 處理**(T2:`unload_llms()` 改卸載 `/api/ps` 列出的全部模型;結案以 ACC 為準)。`unload_llms()` 只卸載 `MODELS.values()`;MCP `reason(heavy=true)` 在 `finally` 把 `MODELS["reason"]` 還原,於是 27B 模型(約 13 GB,`keep_alive` 10 分鐘)不在卸載清單 | `taiwan_ai.py:73-81`、`local_models_mcp.py:40-45`、`taiwan_ai.py:60` | 〔觀察〕路徑;〔推論〕OOM 未重現 | heavy 推理後 10 分鐘內呼叫 `generate_image`,27B + FLUX 14–16 GB 可能超過 24 GB |
| ADP-2 | **由 CHG-20261022-01 處理**(T4:跨行程 `heavy_lock()`,網頁與 MCP 共用 `outputs/.heavy.lock`;結案以 ACC 為準)。網頁沒有跨事件的鎖:文案(LLM)、語音(BreezyVoice)、封面(FLUX)三個事件各自排隊,可能同時執行;網頁與 MCP 兩個行程之間也沒有共用鎖 | `podcast_studio.py:104-110,114`(`queue()` 無全域 concurrency 設定);MCP 的鎖只在自己行程內 `local_models_mcp.py:22` | 〔觀察〕無鎖;〔推論〕Gradio 預設每個事件 concurrency 1、不同事件可並行 | 封面與文案同時跑時 LLM 未卸載 → 記憶體超量 |
| ADP-3 | `add_title()` 字級降到 48 仍超過 2 行時,迴圈結束但沿用 >2 行排版 | `media.py:42-52` | 〔觀察〕 | 長標題超出底部帶狀區或畫面 |
| ADP-4 | `speak()` 清 Markdown 的 regex 也刪掉 `-`、`_`、`|`(換成空白) | `taiwan_ai.py:130` | 〔觀察〕轉換;〔推論〕念法改變未重現 | 「2026-10-22」「COVID-19」被拆開,數字正規化結果改變 |
| ADP-5 | `setup_breezyvoice.sh` 以 `--depth 1` clone 上游 HEAD,未釘 commit | `setup_breezyvoice.sh:11` | 〔觀察〕 | 上游改版後 patches 可能失效,重建不可重現 |
| ADP-6 | **沒有任何自動化測試**;`PODCAST_STUDIO.md §11` 自述:網頁與 `media.py` 從未執行,MCP 的 `generate_image` / `speak` / `make_video` 未經 MCP 實測 | repo 內無 test 檔;`PODCAST_STUDIO.md §11` | 〔觀察〕 | §7 驗收條件全部無證據 |
| ADP-7 | MCP `make_video` 接受任意 `audio_path`,但帶 `script` 時以 `wave` 模組讀長度 | `media.py:74-76,116`、`local_models_mcp.py:83` | 〔觀察〕 | 傳入 MP3 / M4A 並附 script → `wave.Error`,工具失敗 |
| ADP-8 | **由 CHG-20261022-01 處理**(T2:`stamp()` 加毫秒與隨機碼,輸出檔以 `reserve()` 排他建立;結案以 ACC 為準)。輸出檔名以秒為單位的時間戳;同一秒內同前綴的兩次呼叫會覆寫 | `taiwan_ai.py:84-86` | 〔觀察〕;〔推論〕單人使用機率低 | 網頁與 MCP 同時 `speak` 時可能互蓋 |
| ADP-9 | `speak()` 子程序環境只給 `PYTHONUTF8`、`PATH`,沒有 `HOME` | `taiwan_ai.py:139` | 〔觀察〕;〔未知〕是否影響(文件稱 CLI 曾成功) | 依賴 `HOME` 的快取路徑(HF / matplotlib)可能寫到非預期位置或失敗 |
| ADP-10 | **已失效**:`podcast_studio.py` 已隨 CHG-20261022-01 T13 刪除,新版 `make-video` 節點的參數名為 `subtitles`。原內容:網頁勾選框變數名 `burn_subs`(燒錄),實作是軟字幕 mov_text;行為與 `PODCAST_STUDIO.md §8 #3` 一致,只是命名誤導 | `podcast_studio.py:62,99` | 〔觀察〕 | 後續修改者可能誤以為是硬字幕 |
| ADP-11 | `PODCAST_STUDIO.md` 標示「MCP 伺服器已實作並測試」等狀態——是**自述**,導入時未重驗 | `PODCAST_STUDIO.md` 開頭與 §11 | 〔觀察〕 | 不得當作驗收證據;已盤點 ≠ 已驗收 |
| ADP-12 | **由 CHG-20261022-01 處理**(T4:`taiwan_ai.speak()` 子程序環境加入 `HF_HUB_OFFLINE=1`、`TRANSFORMERS_OFFLINE=1`;CHG-20261022-04 的 `breezy_worker` 另行處理——v1.8 註:由 CHG-20261022-04 T3 處理,`tts_service` 以 `env=taiwan_ai.BREEZY_ENV` 啟動 worker(修訂 3 R3-3),離線變數只有一個來源;結案以 ACC 為準)。BreezyVoice 每次載入模型都呼叫 `snapshot_download`(預設 `--model_path` 是 Hugging Face repo id `MediaTek-Research/BreezyVoice-300M`,不是本機路徑);G2PW 以 `BertTokenizer.from_pretrained('bert-base-chinese')` 載入分詞器;`speak()` 的子程序環境沒有 `HF_HUB_OFFLINE` / `TRANSFORMERS_OFFLINE` | `tools/BreezyVoice/single_inference.py:207`(呼叫)、`:400`(預設值);`tools/BreezyVoice/cosyvoice/cli/cosyvoice.py:27`;`tools/BreezyVoice/.venv/lib/python3.10/site-packages/g2pw/api.py:84`;`taiwan_ai.py:194`(env 只有 `PYTHONUTF8`、`PATH`) | 〔觀察〕路徑;〔推論〕執行期實際連線未以封包觀察重現(2026-10-26 新增,非導入時盤點) | 每次語音合成都可能連線 Hugging Face 查詢模型版本,與 §5「不送資料出本機」衝突;修正規劃:CHG-20261022-01 T4(`speak()`)、CHG-20261022-04 T1(`breezy_worker`)設定兩個離線變數 |

## 10. 導入記錄(治理基準點)

- 基準點:`7da165b6048897abb8acac4bba69db9677827471`(導入當下所見的完整 SHA;為取得錨點,本 session 於 2026-10-22 先 `git init` 並把既有檔案原樣提交成此 commit,**內容未做任何修改**)
- 導入 commit:`e7b1d0cc03ee52e6208d0617717659cf579bcf94`(parent = 基準點;只含治理檔)。SHA 於下一筆 commit 補入表頭——導入 commit 不能包含自己的 SHA。`AGENTS.md` 與 `docs/acceptance/` 不在導入 commit 白名單內,也在下一筆加入
- 工作樹狀態(導入當下,基準 commit 之後):
  - 未提交變更:無
  - 未追蹤檔:無(`git status --porcelain` 只列出 ignored)
  - Ignored:`outputs/`(約 2.6 MB:`test_tts.wav`、`anime_pinup.png`、`test_flux.png`)、`tools/`(約 1.9 GB:`tools/BreezyVoice/`,含 `.venv` 1.2 GB、`G2PWModel` 606 MB;**沒有 `.git`**,無法得知對應的上游 commit,見 ADP-5)
  - Submodule:無
  - Git LFS:無
- 導入前的歷史:無(repo 在導入時才 `git init`)。導入前沒有治理,不補造 CHG。

## 11. 變更歷程

| 版本 | 日期 | 內容 | 依據 |
|------|------|------|------|
| v1.0 | 2026-10-22 | 導入反推(現況盤點) | Adopt-commit `e7b1d0cc03ee52e6208d0617717659cf579bcf94` |
| v1.1 | 2026-10-22 | FR-14 棄用(CLI);新增 FR-16~23(節點畫布、檔案拖放、模型設定、MCP 註冊管理、審議席位設定);新增 v1.1 非功能需求 | 使用者指示;CHG-20261022-01、CHG-20261022-02 |
| v1.3 | 2026-10-23 | 新增 FR-31~34(三分頁、步驟精靈、語速倍率、免責說明與授權);修改 FR-16(節點畫布移入設定)、FR-24(時間軸改為精靈步驟) | 使用者指示;CHG-20261022-01、CHG-20261022-04 修訂 1 |
| v1.2 | 2026-10-22 | 新增 FR-24~30(影片編輯器時間軸、逐句合成、停頓長度、聲調標註、實際長度字幕、多圖畫面軌、匯出與專案存檔);FR-16 節點畫布改為「生成流程」分頁 | 使用者指示;CHG-20261022-04 |
| v1.5 | 2026-10-26 | 修改 FR-21(設定改存 SQLite)、FR-25(逐句合成定案 B2)、FR-31(首頁雙卡片 + 設定圖示,取代三分頁)、FR-34(免責說明改為連結);新增 FR-35(完整模式);§9 新增 ADP-12(BreezyVoice 可能連線 Hugging Face) | 使用者指示;2026-10-26 實測與查證;CHG-20261022-01、CHG-20261022-04 修訂 2 |
| v1.4 | 2026-10-23 | §5 新增「merge 前 CI 全綠」;§8 新增 CI/CD 約定(每步驟 PR、四項檢查、程式變更使用者核准、infra-approved、只允許 squash、暫停 27B 期間的 `--codex-seats`) | CHG-20261022-03 結構文件更新;DIR-1、DIR-2 |
| v1.6 | 2026-10-26 | §7 驗收條件改寫為新介面(`studio_server.py`、設定 › 進階流程、檔案拖放、設定資料庫);§9 ADP-1、ADP-2、ADP-8、ADP-12 標「由 CHG-20261022-01 處理」(結案以 ACC 為準),ADP-10 隨 Gradio 版刪除失效 | CHG-20261022-01 結構文件更新 |
| v1.8 | 2026-10-28 | §7 加入 FR-24~35 驗收條件;FR-32 註明「目前選用的流程」即 `workflows/default.json`;§9 ADP-12 註明 worker 部分由 CHG-20261022-04 T3 以 `taiwan_ai.BREEZY_ENV` 處理 | CHG-20261022-04 結構文件更新(DIR-5 修正輪) |
| v1.7 | 2026-10-26 | §7 新增「設定頁改生圖步數與聲線後網頁與 MCP 皆生效」「存工作流程後工作樹乾淨」兩項;FR-5/6/12 條件補「影片軌與音軌長度差 ≤ 0.1 秒」 | CHG-20261026-01 結構文件更新 |
| v1.9 | 2026-10-29 | 新增 FR-36~40(連音、清晰度、語調折線、合音、合音詞庫);修改 FR-26(停頓以語音邊界計);FR-21 註記設定資料庫 schema 3;§7 加入對應驗收條件 | CHG-20261029-01 結構文件更新 |
| v1.8 | 2026-10-28 | §8 CI/CD 約定:`review` 檢查改看統整席判定(各席為意見,不具否決效力);治理基礎設施清單加 `scripts/review_decision.py`;本機審議步驟補統整席與 `review_decision.py`,並註明統整席(雲端 Claude)讀取待審資料屬 DIR-6 第 10 條的資料外送例外 | CHG-20261028-02;DIR-6 |
| v1.10 | 2026-10-29 | §4 新增 4.6「可選功能(optional;只有使用者提到才處理,不屬待辦)」,收「AI 寫稿可用對話方式調整草稿內容」一條並照錄使用者原話;不給 FR 編號、不列優先級、不列入 §7 與 §9 | 使用者 2026-10-29 指示;CHG-20261029-01 DIR-5 修正 M-6 |
| v1.11 | 2026-10-30 | FR-39 與 §7 FR-39/40 驗收條件改為「詞庫有顯示字時以顯示字送模型、不加注音,否則以注音標註」(對齊 CHG-20261029-01 修訂 1 R1-4);不新增 ADP 項 | 使用者 2026-10-30 以選項選「一起改」;CHG-20261029-01 修訂 1 結構文件更新 |
| v1.12 | 2026-10-30 | FR-31 補充「兩張卡片只顯示圖示與名稱,不放說明文字」,§7 FR-31/34/35 驗收條件同步 | 使用者 2026-10-29 原話「另外card不需要description」;CHG-20261030-01 T1 |
| v1.13 | 2026-10-30 | §8 CI/CD 約定:程式 PR 核准一項補 DIR-5 整合分支 task PR 合入前先記錄核准原話;本機審議一項補統整席讀 repo 內截圖(`docs/changes/screens/`)與暫存副本離線執行既有測試 | 使用者 2026-10-30 對 CHG-20261029-01 修訂 1 統整報告 U-2~U-4 的決定;CHG-20261030-02;DIR-5、DIR-6 |
| v1.14 | 2026-10-30 | §7 新增 FR-22 驗收條件(開頁不啟動 MCP 伺服器、註冊 / 移除只經官方 CLI、真實設定只有 local-models 段落變化、逾時設定只提醒、跨站與缺確認拒絕);FR-22 本文不改 | CHG-20261022-02 結構文件更新(T4) |
| v1.15 | 2026-11-01 | §4.6「AI 寫稿可用對話方式調整草稿內容」條目底下補記語音自然度三個方向(口語化腳本、拉長切段或保留上下文、換聊天風格參考音檔)並照錄使用者原話;歸為可選功能,不給 FR 編號、不列優先級、不列入 §7 與 §9 | 使用者 2026-11-01 指示;CHG-20261101-01 T1 |
| v1.16 | 2026-11-01 | §8 CI/CD 約定:本機審議一項改為 risk、consistency 常設由 Opus 子代理擔任(請求檔 / 答案檔交接、資料外送例外比照 DIR-6 第 10 條),子代理以 `.claude/agents/review-seat-opus.md` 派出(只有 Write 工具、資料全部內嵌);預設參數不再需要 `--codex-seats risk,security,compliance`;Codex 額度用盡代答範圍縮為 security、compliance,末句「至使用者明示恢復 Codex 為止」校正為「Codex 恢復作答後回到 Codex 擔任」(對齊第 12 條條件式) | 使用者 2026-11-01 指示;CHG-20261101-02;DIR-1 第 13 條 |
| v1.17 | 2026-11-01 | §8 本機審議一項:Opus 席每份請求 prompt 上限 20000 字,超過時分組(CHG 依章節、diff 依直系呼叫 / 引用參數 / 共用參數的函式;每席 CHG、diff 各至多 2 組,超出不送審)逐份交接 | 使用者 2026-11-01 指示;CHG-20261101-02 修訂 1;DIR-1 第 13 條 |
| v1.18 | 2026-11-22 | 架構調整(草案 PR 合入 main 後生效):§1 新增架構調整目標;§2 新增「遷移範圍」(MCP 伺服器遷移到 Rust、治理 CI 腳本不遷移,均經確認閘使用者決定);§4 新增 4.7「v1.18 架構調整對既有需求的影響」(FR-1、4、10、15、16、17、19、21、22、24、31、32、34、35 保留語意、改寫操作方式,不刪需求);§5 加一行指向 §6.1;§6 新增 6.1「非功能需求:v1.18 新增與改寫」(跨平台三平台、原生 GUI 應用程式、效能指標待量化、應用程式不開監聽埠、建置期離線例外、資料相容、重型工作鎖擴及 Rust);§6 新增 v1.18 限制與待確認 Q5~Q12;§7 註明既有條件適用 Python 版、Rust 版條件由各模組 CHG 寫入;§8「依賴」改為只適用尚未遷移的 Python 模組,新增「技術約束」(新程式以 Rust 撰寫、原生 GUI、前後端分離非硬性規定、一個模組一筆 CHG、治理工具調整待 Rust 版合入 main 後另開 CHG);§9 不改。2026-11-23 確認閘修改:遷移粒度改為一個 Python 模組一筆 CHG、MCP 改為 Rust、治理工具不遷移 | 使用者 2026-11-22 指示與選項(原話見 CHG-20261122-02「## 動機」);CHG-20261122-02 |
| v1.19 | 2026-11-23 | CI 新增 Rust 三平台檢查:§5「開發流程」列改為五項 check(加 `rust`),來源欄加 CHG-20261123-01;§8 CI/CD 第二點改為五項 check,並補 `rust` 的內容(三平台 Rust 格式、lint、測試、release 建置、比對工具示範與 cargo-deny 稽核,矩陣 job `rust-platform` 的彙總);其餘各節不改(§6.1「跨平台」已寫 CI 矩陣三平台)。v1.18 原文——§5 列:「\| 開發流程(v1.4) \| merge 前 CI 全綠:`document`、`chg`、`program`、`review` 四項 check 全部通過才能 merge 進 main;由 main ruleset 強制 \| CHG-20261022-03 / DIR-2 \|」;§8 第二點:「merge 前 `document`、`chg`、`program`、`review` 四項 check 必須全部通過。`review` 檢查看擁有者對目前 head 的六席意見留言,以及排在其後、CHG 相同的統整判定留言(`review-decision` 標記)為 `merge`(DIR-6,CHG-20261028-02);各席判決為意見,不具否決效力。」 | CHG-20261123-01 代決 14 |
| v1.20 | 2026-11-24 | §5「相容性」列的 uv 路徑改以 `~` 表示家目錄(原文寫的是含作業系統帳號名稱的絕對路徑),並註明帳本路徑寫法見 KN-3;需求內容不變 | 使用者 2026-11-24 指示「改成~」;CHG-20261124-02 |
| v1.21 | 2026-12-03 | Rust 應用程式的語言模型推理引擎改為行程內內建、模型隨安裝包附帶(Rust 應用程式不依賴 Ollama):§2「遷移範圍」表後加註;§6「限制與假設(v1.18)」補一點(Rust 應用程式不需要 Ollama,Python 網頁版、MCP 與治理工具仍需要);§6.1「效能(界線)」引擎改列「內建語言模型引擎 llama.cpp、BreezyVoice、mflux / 生圖後端」、「安全(應用程式)」對外連線改為不建立任何網路連線、「離線(建置期)」補模型檔取得與 SHA-256 核對;§8「技術約束」第 4 點加語言模型推理引擎 FFI 內嵌的例外;其餘各節不改。v1.20 原文——§6.1「效能(界線)」列:「\| 效能(界線) \| 推理、語音合成、生圖的耗時由外部引擎(Ollama、BreezyVoice、mflux / 生圖後端)決定,改寫 Rust **不承諾**縮短 \| 〔推論〕外部引擎不在改寫範圍 \|」;§6.1「安全(應用程式)」列要求欄前段:「Rust 應用程式**不開任何監聽埠**(取代「網頁只監聽 `127.0.0.1`」);對外連線只允許 Ollama 的 loopback 位址(預設 `127.0.0.1:11434`);MCP 只走 stdio;」,來源等級欄:「代決(CHG-20261122-02 安全影響)」;§6.1「離線(建置期)」列:「\| 離線(建置期) \| Rust 相依套件於建置期下載(`Cargo.lock` 入 git、版本釘死),執行期不下載任何東西;字型等資源隨程式附帶 \| 比照 `setup_breezyvoice.sh` 的建置期例外;代決 \|」;§8「技術約束」第 4 點:「外部引擎(Ollama、BreezyVoice、mflux、跨平台生圖後端、ffmpeg)一律以**外部程序或 loopback HTTP(只限 Ollama)**呼叫,不以 FFI 嵌入;BreezyVoice 永遠是外部程序。」 | 使用者 2026-12-02 原話「能不能採取不要ollama 直接將相關模型鑲嵌進去?」;確認閘 2026-12-02 原話「全部照推薦」;CHG-20261202-01 代決 2、3、8、12 |
| v1.22 | 2026-12-06 | Mac 可安裝 `llm-check`:§2「納入」新增一行(Mac 安裝腳本 `scripts/install_llm_check_mac.sh`、安裝位置 `~/.local/share/podcast-studio/llm/`、`~/.local/bin/llm-check` 包裝檔、模型自 Ollama 快取 APFS clone);§8「技術約束」第一點後新增「輔助腳本例外」(建置期或安裝期的輔助腳本可比照 `setup_breezyvoice.sh` 以 shell 撰寫,涵蓋安裝腳本產生、只以 `exec` 轉交的包裝檔與安裝腳本的 Python 測試;執行期產品程式仍以 Rust 撰寫);其餘各節不改(§6.1「離線(建置期)」已涵蓋安裝期取得模型檔,§6 Q7、Q8 不因本筆而有答案)。兩處皆為新增,未改寫任何既有段落,故無 v1.21 原文需附 | 使用者 2026-12-06 確認閘原話「全部照推薦」(Q7 (甲)、Q2 (甲)(包裝檔)、Q8 (甲)(安裝腳本的 Python 測試));CHG-20261206-01 代決 9(含 T1 補記) |
| v1.23 | 2026-12-10 | GUI 框架定案與應用程式殼(隨 CHG-20261207-04 合併 PR 合入 main 後生效):§6.1「效能(待量化)」列——(2) 閒置常駐記憶體補定義(停在首頁、沒有載入語言模型、閒置 60 秒的程式記憶體,載入語言模型後的用量另列),基準值一句補「已量、見 CHG-20261207-04「### 效能基準紀錄」」,來源等級欄補 (2) 的定義出處;§6 Q6 底下加註 Mac 部分的結果(注音實測合格,Windows、Linux 實機保留),本題其餘部分仍待回答;§8「技術約束」第一點改為框架定案 egui / eframe(附「見 §6」),其下新增子點「暫時限制:新視窗暫不支援螢幕報讀軟體」;§8「技術約束」在外部引擎一點之後新增「語言模型一律走內建引擎」(只涵蓋 Rust 應用程式的語言模型,Python 網頁版、Python MCP 與治理工具不變);§6 在 v1.18 限制與假設之後新增「限制與假設(v1.23)」,放 §8 這兩處的依據與細節(定案依據、Windows 與 Linux 保留與重評、引入的 crate 用途與授權、報讀限制的原因與加回條件、語言模型一點的使用者原話);細節不放 §8 是因為 §8 連同 directive 全文是 compliance 席的參考資料,上限 24000 字;其餘各節不改(§6 Q5 的目標數字仍待回答)。v1.22 原文——§6.1「效能(待量化)」列要求欄中的「(2) 閒置常駐記憶體(不含 Ollama、BreezyVoice、生圖等外部引擎);」與末句「基準值由路線圖「GUI 框架定案與應用程式殼」那筆 CHG 以現行 Python 網頁版在同一台機器量測」,來源等級欄:「使用者原話「架構調整為跨平台 高效率」;指標為代決」;§8「技術約束」第一點:「**新程式以 Rust 撰寫**;介面為 Rust 原生 GUI 桌面應用程式(框架依 CHG-20261122-02 代決,以路線圖「GUI 框架定案與應用程式殼」CHG 的原型實測定案);前後端分離不是硬性規定。」。Q6 的註、§8 新增的子點與一點、§6 新增的一組都是新增,沒有原文 | 使用者在 CHG-20261207-04 確認閘答「可以，全照推薦」(Q4 (甲)、Q5 (甲),同意寫入 Guideline);停點 B 使用者答「全部正常」(2026-12-08)、T4 後重測答「都正常」(2026-12-10);停點 A 後使用者答「要，寫進去」(2026-12-08,報讀限制);使用者 2026-12-09 原話「無論哪種情況都要走內建引擎」;CHG-20261207-04 T6 |
