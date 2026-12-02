//! L1:以 CPU 後端編譯並連結 llama.cpp 的冒煙測試(CHG-20261202-01 T2 代決 14 (c);三平台執行)。
//!
//! 只初始化與釋放推理後端,不載入任何模型、不讀寫檔案、不連網。llama.cpp 的後端是行程全域狀態,
//! 所以全部步驟放在同一個測試函式內依序執行(避免並行測試互相干擾)。

use llm::Backend;

#[test]
fn cpu後端初始化與釋放() {
    let backend = Backend::init().expect("推理後端初始化失敗");
    // 同時只能有一個後端:已初始化時再初始化要回錯誤,不得 panic
    let again = Backend::init();
    assert!(again.is_err(), "後端已初始化時應回錯誤");
    let msg = again.err().unwrap().to_string();
    assert!(msg.starts_with("無法初始化推理引擎:"), "{msg}");
    drop(backend);
    // 釋放後可以重新初始化
    let backend = Backend::init().expect("釋放後重新初始化失敗");
    drop(backend);
}
