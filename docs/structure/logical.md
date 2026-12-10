# 邏輯結構

> 導入反推(2026-10-22,基準點 `7da165b6048897abb8acac4bba69db9677827471`)。來源等級:〔觀察〕/〔推論〕/〔未知〕,定義見 `docs/ai-guideline.md` 表頭。
> 本文件描述**現況**,不代表現況正確;已知缺陷見 Guideline §9(ADP-n)。
> 2026-10-26 依 CHG-20261022-01 結構文件更新:網頁改為 `studio_server.py`(FastAPI + 原生 JS 節點畫布),移除 Gradio 版與 CLI;架構圖與流程 A 改寫,新增檔案拖放流程與設定讀寫流程(以 T1~T13 合併後的 main 為準;端到端驗收結果以 `docs/acceptance/` 為準)。
> 2026-10-28 依 CHG-20261022-04 結構文件更新:新增「專案編輯器」節(首頁雙卡片、精靈、完整模式、編輯器元件、專案模組;流程 E 逐句合成含合成中途試聽、流程 F 改聲調、流程 G 匯出)與相依方向。
> 2026-10-26 依 CHG-20261026-01 結構文件更新:媒體層改經 `taiwan_ai.role_config()` 讀生圖設定(不再讀 `FLUX`),語音改讀聲線設定;耦合點補上 `roles.image`、`roles.voice` 的讀取端(以 T1~T5 合併後的 main 為準)。
> 2026-10-28 依 CHG-20261028-01 結構文件更新:CI/CD 流程的本機審議步驟補記 Codex 席讀取完整程式的方式。
> 2026-10-28 依 CHG-20261028-02 結構文件更新:本機審議改為「六席意見 → 統整席判定」;流程圖補統整席與 `scripts/review_decision.py`;`review` 檢查與 DIR-4 改依統整判定。
> 2026-10-30 依 CHG-20261030-02 結構文件更新:CI/CD 流程的本機審議步驟補記統整席可依 DIR-6 第 12 條在暫存目錄執行既有測試。
> 2026-10-30 依 CHG-20261022-02 結構文件更新(以整合分支 `chg/CHG-20261022-02-impl` 的 T1~T3 為準):新增 `mcp_registry` 元件(FR-22)、設定頁「MCP 註冊」子頁、流程 H「MCP 註冊 / 重新檢查」與相依方向 `studio_server` → `mcp_registry`。
> 2026-11-01 依 CHG-20261101-02 結構文件更新:本機審議 risk、consistency 席改由 Opus 子代理擔任(DIR-1 第 13 條);架構圖補 Opus 子代理節點與 `outputs/.tmp/local_review/opus/` 交接,Codex 節點改為 security / compliance 席;DIR-1 說明與「一個 PR 的流程」第 2 步補 Opus 席交接。
> 2026-11-01 依 CHG-20261101-02 修訂 1 結構文件更新:「一個 PR 的流程」第 2 步 Opus 席改為每份 prompt 上限 20000 字、超過時分組逐份交接。
> 2026-11-22 依 CHG-20261103-01 結構文件更新(T1):`project`、`settings` 新增相依 `value_checks`(共用 `is_int`);相依方向補記 `settings` → `safe_fs`;DIR-5 一次修正時,分層表 `settings.py` 依賴欄補 `safe_fs`、「單向、無循環」段改寫 `settings` 的相依說法,三處同步。
> 2026-11-23 依 CHG-20261123-01 結構文件更新(T3):開發流程節的架構圖加 `rust-platform`(三平台矩陣)、`rust`(彙總)與 ruleset 五項;checkout 說明改為四個治理相關 job 取 `pr/` 與 `trusted/`、`rust-platform` 只取 PR head;ruleset 列改五項;「CI 四項」改「CI 五項」並補 `rust` 說明。
> 2026-11-28 依 CHG-20261128-01 結構文件更新(T4):相依方向補 Rust `project` → `studio-core`、`safe-fs`(目前沒有產品呼叫端、Python 流程不變);新增「CHG-20261128-01:使用者 Mac 唯讀比對」節(只讀、只印數量)。
> 2026-11-28 依 CHG-20261128-01 結構文件更新(T6):Rust workspace 段補 `project` 的寫入 API(`project::write`)同樣沒有產品呼叫端、只在測試與比對單元的暫存目錄內寫入;新增「CHG-20261128-01:Rust 存檔流程」流程圖(與 Python `save` 逐步相同)。
> 2026-12-01 依 CHG-20261128-01 結構文件更新(DIR-5 一次修正):「使用者 Mac 唯讀比對」流程補專案 0 個或找不到 `projects/` 時結論不通過。
> 2026-12-05 依 CHG-20261202-01 結構文件更新(T3):相依方向補 Rust `llm` → `llama-cpp-2`、`project`(`sha256`、`pystr`);外部引擎列註明 Rust 應用程式的語言模型不需要 Ollama,Python 版與治理工具仍需要。
> 2026-12-05 依 CHG-20261202-01 結構文件更新(T4):相依方向補命令列驗收工具 `llm-check`(`crates/llm/src/bin/llm-check.rs`)→ `llm::cli` → `llm` 的清單、模型目錄與推理引擎,為 `llm` 目前唯一的呼叫端。
> 2026-12-06 依 CHG-20261206-01 結構文件更新(T2):外部引擎列補 Mac 安裝期以 Ollama 快取(只讀)為模型來源之一;相依方向補安裝腳本 `scripts/install_llm_check_mac.sh` → `llm-check`(`list`、`verify`)與 Ollama 快取。
> 2026-12-07 依 CHG-20261207-02 結構文件更新(T2):相依方向補 Rust `timeline` → `project`、`parity` → `timeline`(目前沒有產品呼叫端、Python 流程不變)。

## 分層 / 模組

| 層/模組 | 職責 | 依賴 | 回應需求 | 等級 |
|---------|------|------|----------|------|
| 前端 `static/`(`index.html`、`app.js`、`style.css`、`vendor/drawflow.*`;專案編輯器的 `project.js`、`timeline.js`、`wizard.js`、`edit.js` 見「專案編輯器」節) | 首頁右上角 ⚙ 進入設定頁;設定頁子頁:模型、審議席位、語音預設(CHG-20261022-04 T8)、MCP 註冊(CHG-20261022-02 T3,`McpPanel`)、進階流程(節點畫布:拖出節點、連線型別檢查、執行 / 停止、SSE 狀態與預覽、文字輸出可編輯並釘住、檔案拖放、工作流程存檔 / 載入) | `studio_server` 的 HTTP API;Drawflow 0.0.60 | FR-16~23、31 | 〔觀察〕 |
| 入口層:網頁 `studio_server.py` | FastAPI,只綁 `127.0.0.1:7860`;Host / Origin / 權杖中介層;靜態檔、執行 API + SSE、上傳、檔案服務、工作流程存取、設定 API、MCP 註冊 API(`/api/mcp/*`,轉接 `mcp_registry`) | `executor`、`nodes`、`settings`、`mcp_registry`、`taiwan_ai`(`local_open`、`OLLAMA`、`MFLUX`、`BREEZY`)、fastapi、uvicorn | FR-16~23 | 〔觀察〕 |
| MCP 註冊 `mcp_registry.py` | local-models 在 Claude Code / Codex 的 user scope 註冊:查狀態(Claude 唯讀解析 `.claude.json` 頂層 `mcpServers["local-models"]`、Codex 執行 `codex mcp get --json`)、組指令(`plan`)、執行(`apply`,只經官方 CLI 的 `mcp add` / `mcp remove`)、重新檢查(`claude mcp get` 健康檢查);只操作名稱 `local-models`;回傳字串依「去除 env 值 → `scrub()` → 截斷 64 KB」處理;行程內非阻塞鎖(不進 `heavy_lock`) | 標準庫;外部 CLI `~/.local/bin/{claude,codex}`;不匯入其他專案模組 | FR-22 | 〔觀察〕CHG-20261022-02 T1 |
| 節點引擎 `executor.py` + `nodes.py` | `executor`:流程圖驗證(種類、型別、有環、必填、參數範圍、節點數)、拓撲排序、依序執行、pinned 跳過、上游失敗下游略過、可取消、重型節點包在 `heavy_lock()` 內;`nodes`:十種節點的埠、參數宣告與 `run()` | `heavy_lock`、`media`、`taiwan_ai` | FR-1~7(功能保留)、FR-16、17、20 | 〔觀察〕 |
| 入口層:MCP `local_models_mcp.py` | 把模型包成 6 個 stdio 工具;每次工具呼叫重讀設定;重型工具在跨行程 `heavy_lock()` 內執行並把 stdout 導向 stderr | `media`、`taiwan_ai`、`settings`、`heavy_lock`、mcp SDK、Ollama `/api/tags` `/api/ps` | FR-8~13、21 | 〔觀察〕 |
| 設定 `settings.py` | 模型角色與審議席位設定的唯一存取點:`load()` / `save()` / `validate()` / `load_meta()` / `voice_options()`;SQLite `config/studio.db`;一次性從 `config/models.json` 匯入 | sqlite3(標準函式庫)、`safe_fs`、`value_checks` | FR-21、23 | 〔觀察〕 |
| 鎖 `heavy_lock.py` | 跨行程排他鎖 `outputs/.heavy.lock`(`fcntl.flock(LOCK_EX)`),網頁與 MCP 共用 | `safe_fs` | NFR 重型工作互斥(ADP-2) | 〔觀察〕 |
| 安全路徑 `safe_fs.py` | 自受信根目錄以 `dir_fd` 逐層 `O_RDONLY \| O_NOFOLLOW \| O_DIRECTORY` 走到目標;開檔(`O_NOFOLLOW` + `fstat` 驗一般檔)、列舉(`os.scandir(fd)`)、排他建立、刪除與 fd 遞迴刪除樹(符號連結只刪連結本身)、rename / replace / link(皆相對 dir_fd)。專案資料、`outputs/`、`static/`、`workflows/`、`config/` 的讀寫刪搬一律經它,取代「先以路徑檢查、再以路徑操作」 | 標準庫 | 安全影響(security-boundary) | 〔觀察〕CHG-20261022-04 DIR-5 修正 4 |
| 媒體層 `media.py` | 生圖、16:9 裁切、疊標題、切句、SRT、ffmpeg 合成 | `taiwan_ai`(`OUT`、`reserve`、`unload_llms`、`MFLUX`、`role_config("image")`)、Pillow、imageio-ffmpeg | FR-4~6、10、12 | 〔觀察〕 |
| 模型層 `taiwan_ai.py` | `model(role)` / `role_config(role)`(每次經 `settings.load()`)、`chat()`、`unload_llms()`(卸載 `/api/ps` 列出的全部模型)、`speak()`(每次經 `role_config("voice")` 取聲線;子程序帶離線變數)、`to_tw()`、`local_open()`、`stamp()` / `reserve()` | Ollama HTTP、BreezyVoice 子程序、mflux 子程序、OpenCC、`settings` | FR-1~3、8、9、11 | 〔觀察〕 |
| 外部引擎 | Ollama(`localhost:11434`)、`mflux-generate`、`tools/BreezyVoice/.venv`、內附 ffmpeg | — | — | 〔觀察〕皆不在 repo 內。Ollama 只有 Python 網頁版、Python MCP 與治理工具(`scripts/local_review.py`)需要;Rust 應用程式的語言模型改由 `crates/llm` 在行程內以 llama.cpp 載入 `models/` 內的 GGUF,不需要 Ollama(CHG-20261202-01)。Mac 安裝期:`scripts/install_llm_check_mac.sh` 以 Ollama 快取(`~/.ollama/models` 的 `manifests/` 與 `blobs/`,只讀)為模型來源之一,以 APFS clone 放進安裝目錄的 `models/`;`llm-check` 執行期不需要 Ollama(CHG-20261206-01) |
| 建置 `setup_breezyvoice.sh` + `patches/` | 重建 BreezyVoice macOS 環境 | GitHub、uv | FR-15 | 〔觀察〕 |

〔觀察〕CLI(`taiwan_ai.main()` 與 `ask/code/image/auto`)與 `code` 角色已於 CHG-20261022-01 T2 移除;Gradio 版 `podcast_studio.py` 已於 T13 刪除。

## 架構圖

```mermaid
flowchart TD
  subgraph 瀏覽器["瀏覽器(127.0.0.1:7860)"]
    CANVAS["設定 › 進階流程:節點畫布<br/>static/app.js + vendor/drawflow"]
    DROP["檔案拖放<br/>HTML5 DnD"]
    SETTINGS["設定頁(首頁右上角 ⚙)<br/>角色模型 / 審議席位"]
  end
  subgraph 伺服器["studio_server.py(FastAPI)"]
    API["HTTP API<br/>Host / Origin / Token 檢查"]
    EXEC["executor.py<br/>型別檢查 · 拓撲排序 · 依序執行 · SSE"]
    NODES["nodes.py<br/>節點登錄表"]
    UP["上傳 / 檔案服務<br/>只限 outputs/"]
  end
  CFG[("config/studio.db(SQLite)<br/>settings.py 讀寫")]
  OLDCFG[/"config/models.json<br/>(只在資料庫不存在時匯入一次)"/]
  OLDCFG -. 一次性匯入 .-> CFG
  LOCK[["outputs/.heavy.lock<br/>跨行程檔案鎖"]]
  TAI["taiwan_ai.py<br/>共用函式庫;模型名稱讀設定"]
  MEDIA["media.py"]
  MCP["local_models_mcp.py<br/>每次呼叫重讀設定;用檔案鎖"]
  OLLAMA[("Ollama :11434")]
  ENG[["mflux / BreezyVoice / ffmpeg"]]
  WF[/"workflows/*.json"/]
  OUT[/"outputs/ + outputs/uploads/"/]

  CANVAS --> API
  DROP --> API
  SETTINGS --> API
  API --> EXEC --> NODES
  API --> UP --> OUT
  API --> CFG
  API --> WF
  NODES --> TAI
  NODES --> MEDIA
  MEDIA --> TAI
  TAI --> CFG
  MCP --> CFG
  MCP --> TAI
  MCP --> MEDIA
  EXEC --> LOCK
  MCP --> LOCK
  TAI --> OLLAMA
  TAI --> ENG
  MEDIA --> ENG
  MEDIA --> OUT
  TAI --> OUT
  SETUP["setup_breezyvoice.sh<br/>+ patches/breezyvoice-mac"] -. 建置期 .-> ENG
```

- 〔觀察〕`API --> CFG` 一律經 `settings.py`(`studio_server.py` 不含 `sqlite3` 或 `models.json` 字樣,`tests/test_server_config.py` 檢查);`API --> OLLAMA` 只有設定 API 查 `/api/tags`(經 `taiwan_ai.local_open()`,圖中省略)。
- 〔觀察〕`TAI --> ENG` 的 BreezyVoice 子程序環境一律帶 `HF_HUB_OFFLINE=1`、`TRANSFORMERS_OFFLINE=1`(ADP-12,CHG-20261022-01 T4)。
- 〔觀察〕mflux 指令只剩 `media.generate_image()` 一份(CLI 的 `taiwan_ai.image()` 已移除);mflux 子程序環境為目前環境加 `HF_HUB_OFFLINE=1`(CHG-20261026-01 T2)。
- 〔觀察〕ffmpeg 合成:音檔為 WAV 時加 `-t <wav_seconds() 秒數>`、影格率 `-r 10`,影片在聲音結束時截止(CHG-20261026-01 T5);非 WAV 只靠 `-shortest`(ADP-7)。

## 主要流程

### 流程 A:網頁按下「執行」(FR-1~7、16)

```mermaid
sequenceDiagram
  actor U as 使用者
  participant B as 瀏覽器
  participant S as studio_server
  participant E as executor
  participant L as .heavy.lock
  participant N as 節點(taiwan_ai / media)

  U->>B: 按「執行」
  B->>S: POST /api/run {graph}(X-Studio-Token)
  S->>S: 檢查 Host/Origin/Token
  S->>E: 驗證:節點種類存在、埠型別相符、無環、必填輸入已接、參數範圍
  alt 驗證失敗
    E-->>B: 400 + 哪個節點哪個埠
  else 通過
    S-->>B: {run_id}
    B->>S: GET /api/run/{id}/events(SSE)
    loop 依拓撲順序
      alt 節點 pinned
        E-->>B: skipped(用編輯值)
      else 重型節點(LLM/生圖/語音/影片)
        E->>L: flock(必要時等待,推送 waiting)
        E->>N: run(inputs, params)
        N-->>E: 輸出(文字或 outputs/ 檔案路徑)
        E->>L: 釋放
        E-->>B: done + 預覽 URL
      end
    end
    alt 某節點失敗
      E-->>B: error(訊息),下游節點標「略過:上游失敗」
    end
    E-->>B: finished
  end
```

- 〔觀察〕預設範本 `workflows/default.json` 重現舊版四步流程:主題 → 寫文案 → 台灣用語 → 語音;標題 → 封面 prompt → 生圖 → 疊標題;封面 + 語音 + 文案 → 影片。前端進入「設定 › 進階流程」時以 `GET /api/workflows/default` 載入。
- 〔觀察〕語音與封面兩支沒有相依(FR-7);執行器在單一背景執行緒依拓撲順序逐一執行,重型節點彼此不重疊。
- 〔觀察〕同時只允許一個執行中的 run(第二個回 409);停止 = 設定取消旗標,進行中的節點跑完、不再啟動新節點。
- 〔觀察〕事件裡的字串經 `scrub()`:repo 根目錄換成 `<repo>`、家目錄換成 `~`;檔案輸出改送 repo 相對路徑,由 `/files/*` 下載。

### 流程 B:MCP 工具呼叫(FR-8~13)

```mermaid
flowchart LR
  C["MCP client<br/>Claude Code / Codex"] -- stdio JSON-RPC --> S["local_models_mcp"]
  S --> L{"busy():重讀設定 → heavy_lock()<br/>stdout → stderr"}
  L --> R["reason / taiwanize → chat()"]
  L --> G["generate_image → unload_llms() → mflux"]
  L --> SP["speak → BreezyVoice(離線變數)"]
  L --> V["make_video → ffmpeg(+ SRT)"]
  S -- 不經鎖 --> LM["list_models → /api/tags, /api/ps + 設定"]
  R & G & SP & V --> RET["回傳文字或 outputs/ 絕對路徑"]
```

- 〔觀察〕`list_models` 不取鎖(唯讀 HTTP),同一次呼叫內只讀一次設定。
- 〔觀察〕`make_video` 在取鎖前檢查兩個路徑存在;`generate_image` 在取鎖前檢查 16 倍數。
- 〔觀察〕`reason(heavy=true)` 改以 `reason_heavy` 角色呼叫 `chat()`,不再改寫模組全域變數;`unload_llms()` 卸載 `/api/ps` 列出的全部模型(ADP-1 的處理,結案以 ACC 為準)。
- 〔觀察〕MCP 工具名稱、參數、回傳格式與 CHG-20261022-01 之前相同。

### 流程 C:檔案拖放(FR-19)

```mermaid
flowchart LR
  D["拖檔到畫布"] --> T{"副檔名白名單?"}
  T -- 否 --> R["提示不支援,不上傳"]
  T -- 是 --> P["POST /api/upload"]
  P --> V{"伺服器:大小 ≤ 200 MB<br/>副檔名 + 內容嗅探相符"}
  V -- 否 --> R2["400 / 413"]
  V -- 是 --> W["存 outputs/uploads/<uuid>.<ext>"]
  W --> K{"落點"}
  K -- 空白處 --> NEW["新建 file-input 節點(型別依檔案)"]
  K -- 節點輸入口 --> REP{"型別相符?"}
  REP -- 是 --> SET["該輸入改用此檔"]
  REP -- 否 --> R3["提示型別不符"]
```

- 〔觀察〕白名單 `.txt .md .png .jpg .jpeg .webp .wav .mp3 .m4a`,前端 `app.js` 與伺服器(`nodes.FILE_KINDS`)一致,由 `tests/test_static.py` 檢查。

### 流程 D:設定讀寫與一次性匯入(FR-21、23)

```mermaid
flowchart TD
  L["settings.load()(網頁或 MCP 行程)"] --> PS{"config/、studio.db、-wal、-shm<br/>都不是符號連結且在 repo 內?"}
  PS -- 否 --> FB1["DEFAULTS + _warnings(路徑不安全)<br/>不開資料庫"]
  PS -- 是 --> EX{"studio.db 存在?"}
  EX -- 是 --> RO["以唯讀 URI 開啟(file:…?mode=ro)<br/>只讀 meta.schema_version,不下任何 PRAGMA"]
  RO -- 非 SQLite / 損壞 --> FB4["DEFAULTS + _warnings<br/>檔案位元組不變,不產生 -wal / -shm"]
  RO -- 版本不明 --> FB3
  RO -- 版本已知 --> WAL["重新以讀寫模式開啟<br/>PRAGMA journal_mode=WAL、busy_timeout=5000"]
  WAL --> RD["查詢 meta / roles / review_seats<br/>(參數化查詢;WAL 讀不擋寫)"]
  EX -- 否 --> J{"config/models.json 存在<br/>且路徑安全、內容通過 validate(cfg, None)?"}
  J -- 否,檔案不存在 --> DF["回 DEFAULTS(不建立資料庫)"]
  J -- 否,壞掉或不合法 --> FB2["DEFAULTS + _warnings<br/>不建立資料庫,原檔不動"]
  J -- 是 --> IM["新建資料庫(0600):WAL、busy_timeout<br/>→ BEGIN IMMEDIATE:建表 → 寫入 → meta.schema_version=1、imported_from<br/>(另一行程已匯入則略過)→ COMMIT"]
  IM --> RD
  RD --> V{"validate(cfg, None) 無錯?"}
  V -- 否 --> FB3["DEFAULTS + _warnings<br/>資料庫不動"]
  V -- 是 --> OK["回傳設定 dict"]
  S["settings.save(cfg)"] --> SV{"validate(cfg, None)<br/>+ 路徑安全?"}
  SV -- 否 --> ER["ValueError(錯誤清單),不寫入"]
  SV -- 是 --> SK{"資料庫不存在(新建),<br/>或以唯讀 URI 讀到已知 schema_version?"}
  SK -- 否,版本不明或非 SQLite / 損壞 --> ER2["ValueError,不寫入、不覆寫、不重建"]
  SK -- 是 --> TX["BEGIN IMMEDIATE:DELETE + INSERT 整批 → COMMIT<br/>(任何例外 → ROLLBACK)"]
```

- 〔觀察〕網頁 `PUT /api/config` 先 `validate(cfg, None)`,再向 Ollama `/api/tags` 取已下載清單做第二次 `validate`(連不上回 503,不儲存),合格才 `save()`。MCP 每次工具呼叫經 `taiwan_ai.model()` / `settings.load()` 重讀,改設定後下一次呼叫生效。
- 〔觀察〕資料庫不存在或還沒有任何表時,建立、匯入、第一次存入在 `config/.studio.db.lock`(`flock`)內進行。

## 專案編輯器(CHG-20261022-04)

> 2026-10-28 依 CHG-20261022-04 結構文件更新(DIR-5 修正輪,以整合分支 T1~T9 與修正為準)。端到端驗收結果以 `docs/acceptance/` 為準。

### 分層 / 模組

| 層/模組 | 職責 | 依賴 | 回應需求 | 等級 |
|---------|------|------|----------|------|
| 前端首頁 `wizard.js` | 首頁「精靈」「完整模式」兩張卡片、右上角 ⚙、底部「免責說明與授權」連結(無分頁列);步驟精靈(步驟取自 `GET /api/workflows/default` 的 `steps`,只有上一步 / 下一步);完整模式(文稿、語音、封面、素材庫、預覽、屬性、時間軸同一畫面) | `app.js` 路由、`project.js` 面板 | FR-31、32、34、35 | 〔觀察〕 |
| 前端專案 `project.js` | `Store`(專案檢視、`reload()` 只採用最後一次回應)、文稿 / 封面 / ② 語音 / ⑤ 匯出面板、逐句合成(每句完成即重新讀取專案檢視) | `/api/projects/*` | FR-25、30、33、35 | 〔觀察〕 |
| 前端時間軸 `timeline.js` | 三軌(字幕、語音、畫面)、預覽(依 layout 排程播放片段並切換圖片與字幕)、屬性面板(文字只顯示,DIR-5 修正 M-8)、素材庫 | `project.js` 的 `Store` | FR-24、28、29 | 〔觀察〕 |
| 前端編輯 `edit.js` | 拖空隙改停頓(點擊範圍以交界為中心至少 12px)、屬性面板停頓 / 語速、注音彈出框、畫面軌拖邊緣(設定「語音預設」子頁在 `app.js`) | `Studio.hook` 鉤子、`/api/annotate` | FR-26、27、29、33 | 〔觀察〕 |
| 專案 API(`studio_server.py`) | `/api/projects/*`、`/api/annotate`;synth / render 以背景執行緒 + SSE;合成中途在記憶體疊上已完成的句子 | `project`、`timeline`、`tts_service`、`media` | FR-24~35 | 〔觀察〕 |
| 專案模組 `project.py` | 資料模型、分句、停頓、標註、history、`.trash/`、專案鎖 | `names`、`breezy_worker`(注音格式) | FR-25~27、30 | 〔觀察〕 |
| 時間軸 `timeline.py` | `layout()` 純函式 | `project` | FR-26、28、29 | 〔觀察〕 |
| 合成服務 `tts_service.py` | 髒片段、快取、逐句 emit、`apply_speed` | `heavy_lock`、`project`、`media`、`taiwan_ai` | FR-25、27、33 | 〔觀察〕 |
| worker `breezy_worker.py` | BreezyVoice venv 子程序:`synth`、`annotate` | BreezyVoice(`single_inference`、`CustomCosyVoice`、`G2PWConverter`) | FR-25、27 | 〔觀察〕 |

### 架構圖

```mermaid
flowchart TD
  subgraph 瀏覽器
    HOME["首頁:精靈 · 完整模式 兩張卡片<br/>右上角 ⚙ · 底部免責連結"]
    WIZ["精靈(上一步 / 下一步)<br/>① 文稿 ② 語音 ③ 封面 ④ 剪輯 ⑤ 匯出"]
    FULL["完整模式(單一畫面)"]
    ED["編輯器元件:素材庫 · 預覽 · 屬性 · 時間軸三軌<br/>timeline.js + edit.js"]
  end
  HOME --> WIZ --> ED
  HOME --> FULL --> ED
  subgraph 伺服器["studio_server.py"]
    PAPI["/api/projects/* · /api/annotate<br/>同一個安全中介層"]
    LIVE["合成中途記憶體疊加<br/>(不存檔)"]
  end
  ED --> PAPI
  PAPI --> PROJ["project.py"] --> PJ[("projects/<名稱>/")]
  PAPI --> TL["timeline.py"]
  PAPI --> TTS["tts_service.py"] --> LOCK[["heavy_lock"]]
  TTS --> WORKER["breezy_worker.py<br/>(BreezyVoice venv,env = BREEZY_ENV)"]
  PAPI --> LIVE
  PAPI --> REND["media.render_timeline"] --> FF[["ffmpeg"]]
  NODES["nodes.py 送到素材庫"] --> PROJ
```

### 流程 E:逐句合成(含合成中途試聽,FR-25、使用者故事 13)

```mermaid
sequenceDiagram
  participant B as 瀏覽器
  participant S as studio_server
  participant T as tts_service
  participant W as breezy_worker
  B->>S: POST /api/projects/{p}/synth
  S-->>B: {run_id};B 開 SSE
  S->>T: synth(snapshot, emit)
  T->>T: 髒片段 → 快取命中的直接 emit
  T->>W: argv list + jobs.json(heavy_lock 內;env = BREEZY_ENV)
  loop 每一句
    W-->>T: stdout {id, seconds}(<id>.wav 已寫完)
    T->>T: 移入 audio/,更新 snapshot 片段
    T-->>S: emit segment {id, seconds, cached, audio}
    S->>S: 記入記憶體(片段 id → 合成文字, audio)
    S-->>B: SSE segment
    B->>S: GET /api/projects/{p}(疊上已完成的句子)
    S-->>B: View:該句有音檔,語音軌出現、試聽可按、media 端點可取
  end
  S->>S: merge_audio:只寫回同 id、合成文字未變、不是自錄音檔的片段(一次存檔)
  S->>S: 清除記憶體記錄
  S-->>B: SSE finished;B 再讀一次 View
```

- 〔觀察〕逾時:第一個進度行另給 180 秒模型載入額度,之後每句 120 秒(CHG 修訂 4);逾時終止 worker,已完成的句子仍寫回(快取保留,重跑會命中)。
- 〔觀察〕合成期間改了某句文字:該句合成當時的文字與目前文字不同,不疊加、不寫回。

### 流程 F:改一個字的聲調(FR-27)

```mermaid
sequenceDiagram
  actor U as 使用者
  participant B as 編輯器
  participant S as studio_server
  participant W as breezy_worker
  U->>B: 屬性面板點字「好」
  B->>S: POST /api/annotate {text: 該句}
  S->>W: annotate(heavy_lock 內,逾時 60 秒)
  W-->>B: 逐字注音
  U->>B: 在彈出框選四聲並套用
  B->>S: PATCH /segments/{id} {annotations}
  S-->>B: View(該句快取鍵改變,變髒)
  B->>S: POST /synth(流程 E,只合成這一句)
```

### 流程 G:匯出(FR-30)

```mermaid
flowchart LR
  A["POST /api/projects/{p}/render"] --> V{"所有片段有音檔且快取鍵未過期?"}
  V -- 否 --> E["400:segments 列出片段"]
  V -- 是 --> L["timeline.layout()"]
  L --> M["media.render_timeline:<br/>片段經 apply_speed、ffmpeg 解碼(-t 截在片段長度)、依起點補靜音<br/>圖片 concat(0.1 秒格,後開始者優先、空檔黑畫面)<br/>-r 10、-vf fps=10、-t 總長、mov_text"]
  M --> O["outputs/podcast-<stamp>.mp4 + .srt(reserve 佔位)"]
```

## 相依方向

〔觀察〕單向、無循環:入口(`studio_server` / `local_models_mcp`)→ `executor` → `nodes` → `media` → `taiwan_ai` → `settings`;`executor` 與 `local_models_mcp` 另依賴 `heavy_lock`;`studio_server` 也直接用 `settings`、`taiwan_ai`。`media` 依賴 `taiwan_ai`,`taiwan_ai` 不依賴 `media`;`settings` 只依賴 `safe_fs`、`value_checks`(兩者都不 import repo 內其他模組,不形成循環;見下段)。

〔觀察〕CHG-20261022-04 新增的相依:`studio_server` → `project`、`timeline`、`tts_service`、`names`、`media`;`tts_service` → `project`、`media`、`heavy_lock`、`taiwan_ai`、`breezy_worker`(只取常數,worker 本身以子程序執行);`timeline` → `project`;`project` → `names`、`breezy_worker`(注音格式)、`value_checks`(`is_int`,CHG-20261103-01 T1);`settings` → `safe_fs`、`value_checks`(`is_int`,CHG-20261103-01 T1);`nodes` → `project`、`names`(送到素材庫)、`media`(`sniff_binary`)。`media.render_timeline` 在函式內延後匯入 `project` 與 `tts_service`(`tts_service` 在模組層匯入 `media`),避免循環匯入。`breezy_worker.py` 不匯入 repo 內任何模組。

〔觀察〕CHG-20261022-02 新增的相依:`studio_server` → `mcp_registry`(單向);`mcp_registry` 不匯入 repo 內任何模組(自有 `scrub()`,規則同 `studio_server.scrub()`,避免循環匯入),只以子程序呼叫外部 CLI `~/.local/bin/claude`、`~/.local/bin/codex`。

〔觀察〕Rust workspace(CHG-20261128-01 T4):`project`(`crates/project`,`project.py` 的 Rust 版)→ `studio-core`(`names`、`value_checks`)、`safe-fs`;`parity` → `project`。Rust `project` 的產品呼叫端目前只有 `studio-app`(CHG-20261207-04 T4 起,只呼叫讀取 API `project::read`,見下方 `studio-app` 段)——網頁、MCP 伺服器與上列 Python 流程都不變,仍只經 `project.py` 存取 `projects/`;唯一的執行檔 `project-readonly-dump` 只供下節的唯讀比對使用。T6 起 `project` 也有寫入 API(`project::write`:`save`、`update`、`restore`、`create`),同樣沒有產品呼叫端(`studio-app` 只在測試工具 `examples/make_demo.rs` 與測試使用),目前只在測試、比對單元與 `make_demo` 自己建立的新目錄內寫入;流程見「CHG-20261128-01:Rust 存檔流程」。

〔觀察〕Rust workspace(CHG-20261202-01 T3):`llm`(`crates/llm`,`taiwan_ai.chat` / `unload_llms` 的 Rust 版)→ `llama-cpp-2`(第三方,內含 llama.cpp C/C++ 原始碼,行程內執行)、`project`(只用 `sha256` 與 `pystr`:模型檔與內嵌範本的 SHA-256、Python `str.strip()` 的空白字元集)。`llm` **目前沒有產品呼叫端**,唯一的呼叫端是同 crate 的命令列驗收工具 `llm-check`(T4:`src/bin/llm-check.rs` → `llm::cli::run` → `catalog`、`models_dir`、`engine::Engine` / `LlamaGenerator`;子命令 `list`、`verify`、`generate`,只讀 `--models-dir`(未指定時程式旁的 `models/`)、`--prompt-file`、`--system-file`,不讀寫 `projects/`、`config/`、`outputs/`,不取重型工作鎖,代決 11、15),不建立任何網路連線、不讀寫模型目錄以外的檔案;Python `taiwan_ai.chat()` 照舊經 Ollama。

〔觀察〕Rust workspace(CHG-20261207-02):`timeline`(`crates/timeline`,`timeline.py` 的 Rust 版)→ `project`(`Project` 型別、`post` 的語速 / 停頓 / 後製是否有效、`pystr`),與 Python `timeline` → `project` 的方向相同,沒有第三方相依;`parity` → `timeline`(比對單元 `timeline.*`)。`timeline` 的產品呼叫端目前只有 `studio-app` 的唯讀檢視(CHG-20261207-04 T4 起,`src/track.rs` 呼叫 `layout`)——網頁版的預覽與匯出仍呼叫 `timeline.py` 的 `layout()`;只計算記憶體中的資料,不讀寫檔案、不連網。

〔觀察〕Rust workspace(CHG-20261207-04 T1~T4):`studio-app`(`crates/studio-app`,桌面視窗程式,執行檔 `podcast-studio`)→ `project`、`timeline`(產品程式只有 `src/view.rs` 讀專案,呼叫 `project::read::list_projects` 與 `load`;`src/track.rs` 以 `Project` 與 `timeline::layout` 算出時間軸方塊;`project` 的寫入 API 只有測試工具 `examples/make_demo.rs` 與測試使用)、`eframe`(第三方,視窗與畫面,只在 `src/ui/` 引用)、`jiff`(第三方,本地時間,只在 `src/timefmt.rs` 呼叫)。`podcast-studio` 有首頁、精靈與設定的佔位頁、免責說明與授權,以及完整模式的專案清單與唯讀檢視(字型編進執行檔);從 `--root` 的 `projects/` 讀專案檔,不讀音檔與圖片,不寫檔、不連網;網頁、MCP 伺服器與 Python 流程不變。

〔觀察〕Mac 安裝(CHG-20261206-01 T2):`scripts/install_llm_check_mac.sh` → cargo(離線建置 `llm-check`)、剛安裝的 `llm-check`(讀 `list` 的「清單:」行與 `verify` 的退出碼、「不符:」行,成為這兩個輸出格式的讀取方)、Ollama 快取(只讀 manifest 與 blob)。安裝後的呼叫路徑為 `~/.local/bin/llm-check`(sh 包裝)→ `exec` → `~/.local/share/podcast-studio/llm/llm-check`,`current_exe` 為實際路徑,模型目錄為同目錄的 `models/`。

〔觀察〕耦合點:`media.py` 直接讀 `taiwan_ai` 的模組層常數(`OUT`、`MFLUX`)與函式(`role_config`、`reserve`、`unload_llms`);`roles.image` 的讀取端是 `media.generate_image()`、`roles.voice` 的讀取端是 `taiwan_ai.speak()`,兩者每次呼叫經 `taiwan_ai.role_config()` → `settings.load()` 讀一次,網頁與 MCP 兩個行程都經這兩個函式(CHG-20261026-01 T1、T2);設定資料(`config/studio.db`)是網頁與 MCP 兩個行程共享的**資料契約**,只經 `settings.py` 存取(CHG-20261022-01 Global Constraints)。

## CHG-20261128-01:使用者 Mac 唯讀比對

〔觀察〕退出條件 (2)(代決 19、20;合併 PR 合入 main 後、驗收時由使用者在自己的 Mac 執行)。前置:確認備份可用(無法確認就停下、不執行),比對期間關閉 Python 網頁與 MCP 伺服器(確認閘 Q3)。只讀、只印數量,不送出本機,agent 不經手資料。

```mermaid
flowchart LR
  U["使用者:python3 -I -B -X utf8 crates/project/py/readonly_check.py --repo . --rust target/release/project-readonly-dump"] --> M1["比對前:走訪 projects/(不跟隨連結)<br/>清單、大小、修改時間、SHA-256(只在記憶體)"]
  M1 --> R["project-readonly-dump --root repo<br/>只呼叫讀取 API,JSON 行寫到 stdout"]
  R --> P["project.py 的 list_projects / load / list_history / load_version<br/>(攔下寫入的替身;不取鎖、不建立任何東西)"]
  P --> C["逐筆比對兩邊的 _dump(validate(...)) 或錯誤類別與訊息"]
  C --> M2["比對後再走訪一次,與比對前逐項比較"]
  M2 --> O["只印六行:專案數、版本數、一致 / 不一致筆數、序號、檔案清單與雜湊是否一致、結論<br/>(專案 0 個或找不到 projects/ 時結論不通過)"]
```

任何不一致或「一致:否」時停下,不重跑、不自行還原,交使用者決定;專案 0 個或找不到 `projects/`(第一行為「唯讀比對:找不到 projects/」)時結論同樣為「不通過」,多半是在錯的目錄執行,停下確認位置後再跑(DIR-5 一次修正);`crates/project/tests/readonly_tool.rs`(Unix)以合成 repo 驗證六行與前後雜湊清單。

## 開發流程(CI/CD)

> 2026-10-23 依 CHG-20261022-03 新增。本節描述開發流程(repo 的檢查與部署),不是產品執行期的模組;產品「不送資料出本機」的要求不因本節改變,開發期送往 Codex 的審議資料屬 DIR-1 第 9 條的使用者明示例外,送往 Opus 子代理(雲端 Claude)的審議資料屬 DIR-1 第 13 條的使用者明示例外。
> 2026-12-07 依 CHG-20261207-04 結構文件更新(T1):相依方向補 Rust `studio-app` → `project`、`timeline`(產品程式還沒有呼叫)。
> 2026-12-08 依 CHG-20261207-04 結構文件更新(T2):`studio-app` 的 `src/track.rs` 開始呼叫 `timeline::layout`(正式視窗還沒有用到)。
> 2026-12-08 依 CHG-20261207-04 結構文件更新(T3):`podcast-studio` 由空白視窗改為首頁、佔位頁與免責頁;相依方向不變,仍不讀專案。
> 2026-12-08 依 CHG-20261207-04 結構文件更新(T4):`studio-app` 開始讀專案(`src/view.rs` → `project::read`)並顯示時間軸;相依方向核對相符,沒有新增。
> 2026-12-10 依 CHG-20261207-04 結構文件更新(T6):Rust workspace 段的 `project`、`timeline` 改寫為產品呼叫端目前只有 `studio-app`(只讀;`project` 的寫入 API 仍沒有產品呼叫端);相依方向沒有改變。

### 架構圖

```mermaid
flowchart LR
  subgraph Mac["這台 Mac(本機)"]
    DISP["主 agent(派發)"]
    LR["scripts/local_review.py<br/>DIR-1 六席意見 · Ollama / Codex / Opus 子代理<br/>(27B 暫停)"]
    OTMP["outputs/.tmp/local_review/opus/<br/>請求檔 / 答案檔"]
    SUB["統整席<br/>Claude subagent(Opus medium)<br/>只讀意見、CHG、完整程式"]
    RD["scripts/review_decision.py<br/>驗證判定 JSON 後貼出"]
    DEP["scripts/deploy_local.sh"]
    APP["網頁伺服器 :7860<br/>(只綁 127.0.0.1)"]
  end
  CODEX[["Codex(雲端,read-only)<br/>security / compliance 席"]]
  OPUS[["Opus 子代理 review-seat-opus<br/>(雲端 Claude,effort medium,只有 Write)<br/>risk / consistency 席"]]
  subgraph GH["GitHub kamira/podcast-studio(public)"]
    PR["Pull Request"]
    CMT["PR 留言<br/>local-review 意見 / review-decision 判定 / infra-approved"]
    subgraph CI[".github/workflows/ci.yml(代管 ubuntu;rust-platform 另用 macos、windows)"]
      J1["document<br/>doc_integrity_check · secret_scan"]
      J2["chg<br/>commit 引用 + plan-check"]
      J3["program<br/>py_compile · ruff E9,F · unittest"]
      J4["review<br/>驗意見留言 + 統整判定"]
      J5["rust-platform 矩陣<br/>ubuntu / macos / windows<br/>fmt · clippy · test · release build · parity 示範<br/>ubuntu 另跑 cargo-deny"]
      J6["rust(彙總)<br/>任一格非 success 即失敗"]
    end
    MAIN["main(ruleset:五項 check 必過<br/>document · chg · program · review · rust<br/>只經 PR、只允許 squash)"]
  end
  VEN[".ai-sdlc/(vendored v1.66.0)"]
  DISP -- push 分支 --> PR
  DISP --> LR -- gh pr comment --> CMT
  LR -. 送審資料 .-> CODEX
  LR -- 寫請求檔 / 輪詢答案檔 --> OTMP
  DISP -- 讀 prompt --> OTMP
  DISP -. prompt 原樣交付 .-> OPUS
  OPUS -- 只寫答案檔 --> OTMP
  CMT --> SUB --> RD -- gh pr comment --> CMT
  PR --> J1 & J2 & J3 & J4 & J5
  J5 --> J6
  J1 & J2 --> VEN
  J4 --> CMT
  J1 & J2 & J3 & J4 & J6 -- 全綠 + 使用者核准 --> MAIN
  MAIN -- merge 後 --> DEP --> APP
```

- 〔觀察〕`document`、`chg`、`program`、`review` 四個治理相關 job 都先把 PR head 取到 `pr/`、base 取到 `trusted/`,治理檢查一律執行 `trusted/` 的腳本,PR 內容只當資料讀取;`rust-platform` 只取 PR head 到 `pr/`、不取 `trusted/`(本質是建置並執行 PR 的 Rust 程式,與 `program` 同屬已接受的殘留風險),`rust` 不取任何程式碼(`.github/workflows/ci.yml` 檔頭註解;CHG-20261123-01)。
- 〔觀察〕main 的 ruleset 要求 `document`、`chg`、`program`、`review`、`rust` 五項通過,禁止直接 push 與 force push,合併只允許 squash(CHG-20261022-03 派發記錄 T7;現為四項,`rust` 於 CHG-20261123-01 合併 PR 合入 main 後由使用者加入 ruleset,執行計畫第 8 步;ACC observe (4) 以唯讀讀取 ruleset 確認)。
- 〔觀察〕DIR-1 第 9 條:security、compliance 席由 Codex 擔任;第 13 條:risk、consistency 席不分風險分級常設由 Opus 子代理(`.claude/agents/review-seat-opus.md`,Opus、effort medium,只有 Write 工具)擔任;第 10 條暫停 27B。執行方式為預設參數 `python3 scripts/local_review.py --pr <N>`(risk、consistency 由 Opus,security、compliance 由 Codex,impact、drift 由本機 Ollama,不會選到 27B);`--opus-seats` 覆寫 Opus 席,與 `--codex-seats` 重疊時 exit 2(照舊帶 `--codex-seats risk,security,compliance` 也會 exit 2,CHG-20261101-02 代決 12)。
- 〔觀察〕`program` job 在 `scripts/check.sh` 不存在時跳過該步;該檔已由 CHG-20261022-01 T1 建立,現在每個 PR 都會執行產品 pytest。

### 一個 PR 的流程

1. **開 PR**:每個步驟開自己的分支(`chg/<CHG 編號>-<task>` 或 `docs/<主題>`),commit message 帶 CHG 編號(只改 `docs/knowledge/` 者除外),push 後開 PR(DIR-2 第 1 條)。
2. **本機審議(意見 → 統整席判定)**:CHG 風險為中 / 高,或 PR 改到程式路徑時,主 agent 從 main 的工作副本執行 `scripts/local_review.py`,六席各自獨立作答一次(不互讀,CHG-20261028-02 DIR-5 修正)後以 `gh pr comment` 貼出各席意見(建議等級不具否決效力),留言帶 `<!-- local-review CHG-… sha=<head sha> -->` 標記。只處理本 repo 分支且作者為擁有者的 PR。Codex 席不套 Ollama 的 `num_ctx` 截短:diff 經過濾後 ≤ 30000 字時完整內嵌,超過時以 head sha 在 `.review/` 建 PR head 的 `--no-checkout` detached worktree(不寫出追蹤檔),Codex 以 `-C` 指向它,以 `git show`、`git diff --no-textconv --no-ext-diff` 自行讀完整 diff 與檔案,審完移除(CHG-20261028-01)。Opus 席(CHG-20261101-02):主 agent 以背景方式執行腳本,腳本跑到 Opus 席時在 `outputs/.tmp/local_review/opus/` 寫出請求檔並在 stderr 提示;主 agent 讀出 `<stem>.prompt.md` 原樣交給以 subagent_type `review-seat-opus` 派出的全新子代理(送審資料全部內嵌,每份 prompt 上限 20000 字,超過時 CHG 依章節、diff 依函式關聯分組(每席各至多 2 組),每組一份請求檔、逐份交接,答案檔路徑只在最末段),子代理只寫 `<stem>.answer.json`;腳本輪詢答案檔、以本機嚴格 schema 檢查,15 分鐘沒有合格答案就換新 stem 重派一次,每次嘗試結束刪除請求檔與答案檔;不建唯讀檢視、不 fetch。非 think 的 Ollama 席在 diff 截到 0 仍放不進 `num_ctx` 時截短 CHG 並記注意行。意見留言貼出後,主 agent 派一個獨立 Claude subagent(預設 Opus、effort medium,非該 PR 施工者)擔任統整席,讀意見、CHG 全文與完整程式(可依 DIR-6 第 12 條在 repo 外的暫存目錄匯出 head 副本,離線執行 repo 內既有測試),寫判定 JSON(`merge` / `fix`,含逐席意見、未回答席位、修法、需使用者決定事項);主 agent 以 `scripts/review_decision.py` 驗證後貼出帶 `<!-- review-decision CHG-… sha=<head sha> decision=… model=… effort=… -->` 標記的判定留言(DIR-6,CHG-20261028-02)。
3. **CI 五項**:`document`(doc_integrity_check、全 repo 與 commit 範圍秘密掃描、vendored 完整性)、`chg`(commit 引用 CHG 編號、PR 改到的 CHG 做 plan-check)、`program`(`py_compile`、`ruff check --select E9,F`、`python3 -m unittest discover -s tests/ci`)、`review`(只採信擁有者留言;標記 sha 須為目前 head;意見標記須含六席,`fail`、`no-answer` 不單獨擋下;其後須有同 CHG 的統整判定且為 `merge`;改到治理基礎設施路徑另需 `<!-- infra-approved sha=<head> -->`)、`rust`(`rust-platform` 矩陣在 ubuntu、macos、windows 各跑 `cargo fmt --all --check`、`cargo clippy --workspace --all-targets --locked -- -D warnings`、`cargo test --workspace --locked`、`cargo build --workspace --release --locked` 與比對工具兩個示範,ubuntu 一格另跑 `cargo deny --locked check`;彙總 job `rust` 在任一格不是 success 時失敗;CHG-20261123-01)。
4. **使用者核准**:CI 全綠後,只改 `docs/`、`features/` 的 PR 可自動 merge;改到任何程式路徑的 PR 不論分級,一律停下等使用者核准(DIR-2 第 3 條);已過確認閘的 CHG 依 DIR-4 預授權,以統整席判定 `merge` 且 CI 全綠為條件由派發者 merge。審議留言只是完整性檢查,授權只有使用者核准(CHG-20261022-03 安全影響 (n))。
5. **squash merge**:main 只接受 squash merge,標題帶 CHG 編號。
6. **本機部署**:有程式變更時,在乾淨的 main 上執行 `scripts/deploy_local.sh`:`git pull --ff-only` → 跑 `scripts/check.sh`(存在時)→ 重啟 7860 網頁伺服器 → 驗證本專案行程的全部 LISTEN socket 只綁 `127.0.0.1` / `[::1]`,否則停止伺服器並 exit 1。MCP 伺服器由 client 啟動,腳本只印出重新啟動提醒。

## CHG-20261029-01:後製管線與語調關鍵點流程

〔觀察〕合成片段的後製:合成檔(內容定址,不改寫)→ ① 裁切(ffmpeg)→ 參數皆為預設時即為後製檔;否則 ② 連音 → ③ 清晰度(整句再疊字詞)→ ④ 語調(`breezy_worker shape`,BreezyVoice venv)→ 後製檔 `audio/<後製鍵前 32 碼>.wav` → ⑤ 語速 `atempo`(既有)→ 匯出;預覽播放後製檔並以 `playbackRate` 變速。改連音、清晰度、字詞清晰度、語調、語速一律不呼叫 synth。

拖曳語調關鍵點:使用者在時間軸選取的片段上點兩下新增 / 拖曳 / Delete 刪除 → `PATCH segments/{id} {pitch}`(`project.validate` 驗證並存檔)→ 前端 `POST /post {segments: [id]}` → 伺服器取執行中旗標(忙碌 409,前端每秒重試)→ `tts_service.post_process` → 後製鍵未命中時啟動 shape worker → 寫回 `segment.post` → 時間軸依新長度重排、預覽改播新後製檔。

合音:文稿框標示(未決定 / 啟用 / 停用)→ 啟用寫入片段 `fusions`(文稿未存檔先存檔分句)→ 該句 `tts_text` 改變、變髒 → 既有 synth(heavy_lock)重新合成該句;字幕、時間軸顯示原文。

## CHG-20261022-02:MCP 註冊管理

〔觀察〕以整合分支 T1~T3 的程式為準(`mcp_registry.py`、`studio_server.py` 的 `/api/mcp/*`、`static/app.js` 的 `McpPanel`)。介面與端點契約見 `design.md`「CHG-20261022-02」節,讀寫的 repo 外檔案見 `data.md`「repo 外讀寫的檔案」。

### 流程 H:MCP 註冊 / 重新檢查(FR-22)

```mermaid
sequenceDiagram
  actor U as 使用者
  participant B as 瀏覽器(McpPanel)
  participant S as studio_server
  participant M as mcp_registry
  participant C as claude / codex CLI
  participant L as local_models_mcp.py

  U->>B: 進入 設定 › MCP 註冊(#/settings/mcp)
  B->>S: POST /api/mcp/status {check:false}(Origin + Token)
  S->>M: status(False)(取行程內鎖,忙碌 409)
  M->>M: Claude:唯讀解析 .claude.json 頂層 mcpServers.local-models;<br/>只判斷 projects[<repo>] 與 <repo>/.mcp.json 有無同名項(遮蔽)
  M->>C: codex mcp get local-models --json(不啟動 MCP 伺服器)
  M-->>B: 兩邊狀態(去除 env 值 → scrub → 截斷)
  U->>B: 按「註冊」或「移除」
  B->>S: POST /api/mcp/plan {client, action}
  S->>M: plan():狀態不允許時 ValueError → 422
  M-->>B: argv(逐元素)、會修改的檔案、目前註冊內容、警告
  B->>U: 確認框 #mcp-dialog
  U->>B: 確認執行
  B->>S: POST /api/mcp/apply {client, action, confirm:true}
  S->>M: apply()
  M->>C: mcp add / mcp remove(argv list、不經 shell、逾時 30 秒、cwd = repo)
  C-->>M: 結束碼 + 輸出
  M->>M: 重新查狀態(同 check=False);結束碼 0 且狀態符合預期才 ok
  M-->>B: ok、exit_code、CLI 輸出、新狀態
  U->>B: 按「重新檢查」
  B->>S: POST /api/mcp/status {check:true}
  S->>M: status(True)
  alt Claude 為 registered 且未被遮蔽
    M->>C: claude mcp get local-models
    C->>L: 啟動並做健康檢查
    C-->>M: Status 行 → health ok / failed / unknown
  else other / absent / unknown / 被遮蔽 / 無法判斷遮蔽 / 未安裝
    M->>M: 不呼叫 CLI,detail「不做健康檢查:…」
  end
  M-->>B: 兩邊狀態 + Claude 連線結果
```

- 〔觀察〕開頁(`check:false`)不呼叫 `claude mcp get` / `list`,不會啟動 MCP 伺服器;只有「重新檢查」在上圖條件成立時呼叫一次(D8 (b)、D17 (a))。
- 〔觀察〕所有 CLI 子程序環境沿用伺服器行程(含 `CLAUDE_CONFIG_DIR`、`CODEX_HOME`),另一律帶 `UV_OFFLINE=1`、`CLAUDE_CODE_DISABLE_NONESSENTIAL_TRAFFIC=1`、`DISABLE_TELEMETRY=1`(只加在子程序,不寫入註冊內容)。
- 〔觀察〕`status` / `plan` / `apply` 共用 `mcp_registry` 的行程內非阻塞鎖,任一執行中時其他呼叫回 409;不進 `heavy_lock`,不受合成或匯出影響。
- 〔觀察〕Claude 的 `MCP_TOOL_TIMEOUT`、Codex 的 `tool_timeout_sec` 只讀取並提醒,不寫入;Codex 註冊後沒有 `tool_timeout_sec` 時畫面給手動補的 TOML 片段。

## CHG-20261128-01:Rust 存檔流程

〔觀察〕`project::write::save`(T6)與 Python `save` 逐步相同;時間與隨機碼取自注入的 `Clock`。目前沒有產品呼叫端。

```mermaid
flowchart TD
  S["save(root, project, clock)"] --> V["validate(to_dict) → 寫出位元組(5 MB 上限)"]
  V --> O["open_project_create:不存在時 normalize_new_name 後建立(保留名稱拒絕、不建立任何目錄)"]
  O --> L["ProjectLock(阻塞,與 Python 互斥)"]
  L --> A["history/:鎖內讀最新時間戳 → 嚴格遞增 → hard_link 封存舊 project.json(撞名換 rand4)"]
  A --> W["create_excl .project-<token_hex8>.tmp → 寫入 → sync_all → 關閉 → replace(失敗時刪暫存檔)"]
  W --> R["rotate:只刪符合 HISTORY_RE 的一般檔中最舊、超出 10 個者;連結、目錄、名稱不符不動"]
  R --> U["Drop:unlock → 關閉"]
```
