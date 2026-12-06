# language: zh-TW
# CHG-20261206-01:Mac 安裝內建引擎命令列工具 llm-check(scripts/install_llm_check_mac.sh)。
# 每個場景上方的註解是對應的測試(tests/test_install_llm_check_mac.py 的 類別.方法)。
# L1(三平台)=StaticTest、ParseTest、PlatformTest;L2(只在 Apple Silicon Mac)=MacInstallTest。
功能: Mac 安裝內建引擎命令列工具 llm-check

  # MacInstallTest.test_乾淨安裝從Ollama快取clone並核對
  場景: 乾淨安裝時從 Ollama 快取放入模型並核對
    假設 Ollama 快取有兩個模型且 digest 與大小和清單相同
    而且 安裝目錄與包裝腳本都不存在
    當 執行安裝腳本
    那麼 安裝目錄有 llm-check 與兩個模型檔
    而且 模型檔與 Ollama 的 blob 內容相同但不是同一個檔案
    而且 Ollama 快取的檔案沒有任何改動
    而且 包裝腳本帶有標記且以 exec 呼叫安裝目錄的 llm-check
    而且 退出碼為 0

  # MacInstallTest.test_重跑冪等_模型略過_執行檔以新inode替換
  場景: 重跑安裝腳本是冪等的
    假設 已完成一次安裝
    當 再執行一次安裝腳本
    那麼 兩個模型檔都被略過且沒有被重新建立
    而且 退出碼為 0

  # MacInstallTest.test_Ollama快取與清單不符時不使用並印取得說明
  場景: Ollama 快取與清單不符時不使用並說明如何取得
    假設 Ollama 快取中「潤飾」模型層的 digest 與清單不同
    當 執行安裝腳本
    那麼 模型目錄沒有「潤飾」的模型檔
    而且 訊息列出檔名、位元組數、來源與應放的目錄
    而且 沒有任何下載
    而且 退出碼為 3

  # MacInstallTest.test_沒有Ollama快取時執行檔與包裝就位並印兩則取得說明
  場景: 沒有 Ollama 快取時只印說明
    假設 Ollama 模型目錄不存在
    當 執行安裝腳本
    那麼 執行檔與包裝腳本就位、兩個模型各印出取得說明
    而且 退出碼為 3

  # MacInstallTest.test_模型目錄已有大小不符的檔時不覆蓋也不刪除
  場景: 模型目錄已有大小不符的檔時不覆蓋也不刪除
    假設 模型目錄已有「寫稿」檔名但大小不同的檔
    當 執行安裝腳本
    那麼 該檔內容不變
    而且 退出碼為 3

  # MacInstallTest.test_包裝位置被使用者自己的檔占用時不覆蓋
  場景: 包裝腳本位置被使用者自己的檔占用時不覆蓋
    假設 ~/.local/bin/llm-check 是使用者自己的檔
    當 執行安裝腳本
    那麼 該檔內容不變,訊息指出可直接執行的實際路徑
    而且 退出碼為 3

  # PlatformTest.test_非AppleSilicon時exit_2且不建立檔案
  場景: 非 Apple Silicon macOS 時拒絕執行
    假設 系統不是 arm64 的 macOS
    當 執行安裝腳本
    那麼 訊息指出偵測到的系統與架構,沒有建立任何檔案
    而且 退出碼為 2

  # MacInstallTest.test_試跑只檢查不寫入
  場景: 試跑只檢查不寫入
    當 以 --dry-run 執行安裝腳本
    那麼 沒有建置、沒有建立任何目錄或檔案
    而且 報告每個模型會略過、clone 或需要自行取得

  # MacInstallTest.test_試跑沒有現成執行檔時只報告前置檢查
  場景: 試跑時沒有現成執行檔只報告前置檢查
    假設 沒有現成的 llm-check 執行檔可讀清單
    當 以 --dry-run 執行安裝腳本
    那麼 報告前置檢查結果與執行檔的安裝條件,並說明無法讀出模型清單
    而且 沒有建置、沒有建立任何目錄或檔案
    而且 退出碼為 0

  # MacInstallTest.test_執行檔沒有標記檔時不覆蓋、test_執行檔位置是目錄時不覆蓋、test_執行檔位置是符號連結時不覆蓋
  場景: 安裝目錄的 llm-check 不是本腳本先前放的一般檔時不覆蓋
    假設 安裝目錄的 llm-check 是目錄、符號連結,或安裝目錄沒有安裝標記檔
    當 執行安裝腳本
    那麼 該路徑的內容不變,訊息指出不覆蓋的原因
    而且 退出碼為 1

  # MacInstallTest.test_verify不符時指出檔名且不動該檔
  場景: verify 有不符時指出是哪個檔並請使用者移開
    假設 模型目錄中「寫稿」的模型檔大小相符但 SHA-256 與清單不同
    當 執行安裝腳本
    那麼 訊息指出該檔名、說明它仍可能被 generate 載入並請使用者移出模型目錄
    而且 該檔內容不變
    而且 退出碼為 3

  # 以下為 T2 補記新增的場景(施工者補,不刪減上列)

  # MacInstallTest.test_clone失敗時不做完整複製
  場景: APFS clone 失敗時不做完整複製
    假設 Ollama 快取相符但無法以 APFS clone 複製
    當 執行安裝腳本
    那麼 模型目錄沒有模型檔也沒有殘留的暫存檔
    而且 訊息說明 clone 失敗並列出取得方式
    而且 退出碼為 3

  # MacInstallTest.test_前置條件缺少時exit_1只印說明
  場景: 前置條件缺少時只印說明不代為安裝
    假設 缺少 cargo、rustup、釘版工具鏈、cmake 或 Xcode Command Line Tools 其中之一
    當 執行安裝腳本或以 --dry-run 執行
    那麼 訊息指出缺少的項目,沒有建立任何檔案
    而且 退出碼為 1

  # ParseTest.test_解析list清單行_真實清單格式、ParseTest.test_解析verify不符行取出檔名
  場景: 依 llm-check 的輸出格式讀出清單與不符的檔名
    假設 llm-check list 與 verify 的輸出和 crates/llm/tests/cli.rs 釘住的格式相同
    當 安裝腳本解析這些輸出(LC_ALL=C 與 LANG=zh_TW.UTF-8 各一次)
    那麼 兩種語系讀出的檔名、位元組數、SHA-256、來源、修訂版號與 Ollama 名稱相同
