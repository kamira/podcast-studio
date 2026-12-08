# language: zh-TW
# CHG-20261207-04 · FR-31、FR-34 · 對應測試(T3):crates/studio-app/tests/shell.rs
#   「首頁」→ home_has_two_cards_the_settings_icon_and_the_disclaimer_link
#   「還沒移過來的功能」→ unfinished_pages_say_so_and_lead_back_home
#   「免責說明與授權」→ disclaimer_shows_three_sections_and_the_license_table
#   「只用鍵盤操作首頁」→ keyboard_reaches_every_entry
#   「啟動參數寫錯」→ the_program_rejects_wrong_arguments_before_opening_a_window
# 「查看專案」「專案打不開」「不動使用者檔案」由 T4 補上
功能: 新視窗的首頁與唯讀專案檢視

  場景: 首頁
    當 啟動程式
    那麼 看到「精靈」與「完整模式」兩張卡片
    而且 右上角有名稱為「設定」的圖示
    而且 底部有「免責說明與授權」

  場景: 還沒移過來的功能
    當 按「精靈」
    那麼 看到「精靈還沒有移到這個版本,請先用網頁版。」
    而且 可以回到首頁

  場景: 免責說明與授權
    當 按「免責說明與授權」
    那麼 看到 AI 生成內容聲明、聲線與授權表
    而且 授權表列出隨附字型

  場景: 只用鍵盤操作首頁
    當 以 Tab 走到任一張卡片、設定圖示或「免責說明與授權」並按 Enter
    那麼 進入對應的頁面
    而且 在「← 首頁」按 Enter 回到首頁

  場景: 啟動參數寫錯
    當 以不認得的參數啟動程式
    那麼 不開視窗,終端機印出原因與用法
