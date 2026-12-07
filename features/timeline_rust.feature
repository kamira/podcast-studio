# language: zh-TW
# CHG-20261207-02 · 對應測試(T1):crates/timeline/tests/cues.rs
#   「長句切成多段字幕」→ long_text_without_punctuation_is_split_evenly
#   「切點靠向標點」→ cut_snaps_to_nearby_punctuation
#   「切點剛好在一半時取偶數」→ cut_at_exact_half_rounds_to_even
# 與 Python 的逐案比對:crates/parity/tests/timeline_parity.rs(fixture crates/parity/fixtures/timeline/split_cue_text.json)
# T1 新增前三個場景;T2 補其餘場景(CHG-20261207-02「### Behaviour spec」)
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
