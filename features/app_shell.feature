# language: zh-TW
# CHG-20261207-04 · FR-31、FR-34 · 對應測試:crates/studio-app/tests/shell.rs(T3)
#   「首頁」→ home_has_two_cards_the_settings_icon_and_the_disclaimer_link
#   「還沒移過來的功能」→ unfinished_pages_say_so_and_lead_back_home
#   「免責說明與授權」→ disclaimer_shows_three_sections_and_the_license_table
#   「只用鍵盤操作首頁」→ keyboard_reaches_every_entry
#   「啟動參數寫錯」→ the_program_rejects_wrong_arguments_before_opening_a_window
# crates/studio-app/tests/readonly.rs(T4)
#   「查看專案」→ a_project_shows_its_script_and_three_lanes
#   「專案打不開」→ a_broken_project_stays_on_the_list_with_the_reason
#   「不動使用者檔案」→ opening_every_project_leaves_the_data_untouched
#   「還沒有專案」→ a_missing_projects_directory_is_an_empty_list_and_is_not_created
#   「從首頁直接開啟最近的專案」→ the_home_page_opens_the_recent_project_directly
#   「換開另一個專案」→ another_project_starts_from_the_beginning
#   「視窗太矮」→ a_short_window_scrolls_the_page_even_over_the_timeline
#   「隨附字型沒有的字」→ characters_without_a_glyph_are_drawn_as_boxes
# crates/studio-app/tests/track.rs(T4)
#   「分辨自錄與未合成的句子」→ voice_colours_match_the_web_version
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

  場景: 查看專案
    假設 資料目錄有一個合成專案
    當 按「完整模式」並選擇該專案
    那麼 看到文稿與字幕、語音、畫面三條軌
    而且 看到「這個版本只能查看專案,不能修改。」

  場景: 專案打不開
    假設 資料目錄有一個內容損壞的專案
    當 選擇該專案
    那麼 留在專案清單並看到「無法開啟專案」與原因

  場景: 不動使用者檔案
    假設 記下資料目錄的檔案與目錄清單,以及每個檔案的雜湊與修改時間
    當 依序開啟每個專案後關閉程式
    那麼 資料目錄與開啟前完全相同

  場景: 還沒有專案
    假設 資料目錄沒有 projects 目錄
    當 按「完整模式」
    那麼 看到「還沒有專案,請先用網頁版建立。」
    而且 沒有建立 projects 目錄

  場景: 從首頁直接開啟最近的專案
    假設 資料目錄有兩個合成專案
    當 按首頁的「以完整模式開啟」
    那麼 直接看到更新時間最新的那個專案的內容

  場景: 換開另一個專案
    假設 已經開啟一個專案,並捲動文稿與時間軸
    當 回到首頁,再開啟另一個專案
    那麼 文稿與時間軸都從頭顯示

  場景: 視窗太矮
    假設 視窗放不下文稿與時間軸
    當 滑鼠停在時間軸上並上下轉滾輪
    那麼 頁面上下捲動

  場景: 隨附字型沒有的字
    假設 專案的文稿有表情符號
    當 開啟該專案
    那麼 那個字顯示成方框,其他文字照常顯示

  場景: 分辨自錄與未合成的句子
    假設 專案有合成、自錄與還沒有合成的句子
    當 開啟該專案
    那麼 語音軌以三種不同的顏色顯示
