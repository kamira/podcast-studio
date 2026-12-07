# language: zh-TW
# CHG-20261207-02 · 對應測試(T1):crates/timeline/tests/cues.rs
#   「長句切成多段字幕」→ long_text_without_punctuation_is_split_evenly
#   「切點靠向標點」→ cut_snaps_to_nearby_punctuation
#   「切點剛好在一半時取偶數」→ cut_at_exact_half_rounds_to_even
# 對應測試(T2):
#   「整個專案的排程與 Python 相同」→ crates/parity/tests/timeline_parity.rs 的 rust_matches_expected_on_this_platform、
#     python_matches_expected_on_macos_and_linux、parity_run_timeline_fixtures_exit_0(fixture layout.json 的 full_project 等案例)
#   「沒有音檔的片段不佔時間」→ crates/timeline/tests/layout.rs 的 segment_without_audio_takes_no_time
#   「圖片截到總長」→ crates/timeline/tests/layout.rs 的 images_are_clipped_to_the_duration
#   「極大長度不中止程式」→ crates/timeline/tests/layout.rs 的 huge_length_does_not_panic
# 與 Python 的逐案比對:crates/parity/tests/timeline_parity.rs(fixture crates/parity/fixtures/timeline/split_cue_text.json、layout.json)
功能: Rust 的時間軸排程與 Python 版逐欄相同

  場景: 長句切成多段字幕
    假設 一個片段有 50 個字且沒有標點
    當 以 Rust 切成字幕
    那麼 得到 17、16、17 字三段
    而且 三段串接後等於原文

  場景: 切點靠向標點
    假設 理想切點前後各 2 個字的位置都有逗號
    當 以 Rust 切成字幕
    那麼 切在較後面的逗號之後

  場景: 切點剛好在一半時取偶數
    假設 一個片段有 25 個字且沒有標點
    當 以 Rust 切成字幕
    那麼 得到 12 字與 13 字兩段

  場景: 整個專案的排程與 Python 相同
    假設 一份含多個片段、後製、停頓與圖片的合成專案
    當 分別以 Python 與 Rust 計算排程
    那麼 片段、字幕、圖片的數量、順序與每個欄位逐字相同
    而且 總長逐字相同

  場景: 沒有音檔的片段不佔時間
    假設 三個片段中第二個沒有音檔
    當 以 Rust 計算排程
    那麼 第二個片段的起訖相同且沒有字幕
    而且 第三個片段的起點等於第一個片段的終點加上它的停頓

  場景: 圖片截到總長
    假設 一張圖片的結束時間超過總長,另一張的開始時間等於總長
    當 以 Rust 計算排程
    那麼 第一張的結束時間等於總長
    而且 第二張不在結果中

  場景: 極大長度不中止程式
    假設 一個片段的後製長度是 1e306 秒
    當 以 Rust 計算排程
    那麼 函式正常返回
