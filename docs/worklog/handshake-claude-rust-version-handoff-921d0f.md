# 進場握手 — claude-rust-version-handoff-921d0f(2026-12-06,Mac)

```
[handshake] branch: close/CHG-20261202-01(追蹤 origin,最新分支 4b7e3ba) | role: 主 agent / 派發者(RW: docs/ 帳本;程式依 DIR-3 派發)
toolchain: NOT_RUN — toolchain_probe 找不到 requirements-dev.txt / pyproject.toml(本 repo 以 uv 內嵌相依);另查:本機無 cargo / rustup(BLOCKED 於 Rust 工作)、系統 python3 3.9.6,uv 已有 3.11.17
worktree: clean(本檔為唯一新增);commits since b635374: 全部引用 CHG
baseline: up to date(超前 0、落後 0);doc-integrity 通過
current Guideline: v1.21;unclosed: CHG-20261128-01(待使用者 Mac 唯讀比對,ACC-20261201-01 observe (6))、CHG-20261202-01(已合入 main 9f12bb8,待獨立驗收;收尾帳本分支未開 PR)
must follow (knowledge): DIR-2/4/5/8(合入核准、永遠停點)、DIR-3(主 agent 只派發)、KN-1/KN-2(CHG 觸發字、已收尾)、KN-3(路徑寫 ~)
next I will: 等使用者決定 Mac 上是否安裝 Rust 工具鏈(新增下載,DIR-8 第 5 條永遠停點);halt: 是
```

## 對帳發現

1. 本機(Mac)沒有 Rust 工具鏈:`cargo`、`rustup` 皆不存在。CHG-20261128-01 Mac 唯讀比對前置 3 不成立 → 停下,由使用者決定是否下載(新增下載)。
2. 系統 `python3` 為 3.9.6,前置 2(3.11 以上)不成立;uv 已安裝 CPython 3.11.17,可否以其代替須使用者決定(ACC 寫「沒有就停下,不安裝」;不需新安裝)。
3. 放真實專案的主工作副本 `~/Documents/github/podcast-studio` 在 `main`,落後 origin/main 30 筆(停在 `8ac06a3`),有未追蹤 `.DS_Store`、`docs/code-struct/`;前置 1 要先 `git pull`。
4. CHG-20261202-01 的獨立驗收 operate (2) 需要 Windows 與 WSL 乾淨副本,(4)(5) 需要使用者在 Windows 開發機以 CUDA 執行;Mac 只能做 operate (1)(3)。
5. 收尾帳本分支 `close/CHG-20261202-01`(派發記錄補三列)尚未開 PR。

## 續作點

- 2026-12-06:使用者本人 `brew install rustup`(1.29.3,keg-only,PATH 寫入 `~/.zshrc`)、`rustup show` 依 `rust-toolchain.toml` 安裝 1.100.0;`cargo 1.100.0 (3acc79c0c 2026-11-05)`。前置 3 成立。
- 前置 1:主工作副本落後 origin/main 30 筆;未追蹤 `.DS_Store`、`docs/code-struct/` 與上游不重疊,fast-forward 不衝突。
- 前置 4:`tmutil latestbackup` 回報「Failed to mount destination」——Time Machine 目的地未掛載,agent 無法確認備份,待使用者確認。
- 前置 2:使用者 2026-12-06 選「用 uv 的 3.11.17 (Recommended)」。
- 前置 4:使用者 2026-12-06 選「有其他可用備份」。
- crate 快取:使用者 2026-12-06 原話「同意下載」;agent 於 worktree 執行 `cargo fetch --locked` exit 0(`Cargo.lock` 與 origin/main 相同),快取 92 個 crate。
- 前置 5:`local_models_mcp.py` 行程仍在執行(本工作階段的 local-models 連接器),待使用者比對前關閉。
- 待使用者執行:主工作副本 `git pull --ff-only` → 建置 `project-readonly-dump` → 以 3.11.17 執行 `readonly_check.py`,貼回六行。
- 2026-12-06:使用者 Mac 唯讀比對六行皆符合(專案 1、版本檔 0、493 檔 46 目錄前後一致);獨立驗收子代理追加 ACC-20261201-01 判定 observe (6)、pass、退出條件 (2) 成立。CHG-20261128-01 狀態改「已收尾」並補派發記錄;收尾帳本 PR #208(分支 `close/CHG-20261128-01`)。
- 2026-12-06:PR #208 統整判定 merge、CI 全綠,依 DIR-4 預授權合入 main `09d7700`。
- 2026-12-06:PR #209(派發記錄補 PR #208 審議/合入兩列;統整 F-1 修正合入依據措辭)合入 main `8e3431c`。
- 2026-12-06:PR #210(派發記錄補 PR #209 審議/合入兩列)由子工作階段自行開立並審議,統整判定 merge、8 項 CI 全過,合入 main `87e0316`。PR #210 本身的審議/合入列刻意不補,留待下一筆動到該帳本的 CHG。
- CHG-20261128-01:已收尾,無待辦。
- 使用者 2026-12-06 指示:後續要開新工作階段時,不自行開;回報 root session 並把提示詞交給使用者。

## 續作點(交給下一棒)

- CHG-20261202-01 獨立驗收:operate (1)(3) 可在任一環境做(查 CI、確認變更範圍);(2)(4)(5) 需 Windows 開發機(WSL 乾淨副本、CUDA)。驗收由獨立驗收者寫 ACC。
- 收尾帳本分支 `origin/close/CHG-20261202-01`(4b7e3ba,派發記錄補三列)尚未開 PR,依 DIR-8 第 5 條處理;審議須在主工作副本執行 `scripts/local_review.py --pr N`。
- 新增下載、裝模型、網路呼叫一律先取得使用者同意。
