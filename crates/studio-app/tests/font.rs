//! 隨附字型(CHG-20261207-04 T1 L1):檔案內容與來源說明相符、需要的字元都有字形、畫面可以用它排版。

use std::cell::Cell;

use eframe::egui::{Context, FontFamily, FontId};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use project::sha256::hex_digest;
use studio_app::ui::fonts;

const FONT_SHA256: &str = "5bab0cb3c1cf89dde07c4a95a4054b195afbcfe784d69d75c340780712237537";
const LICENSE_SHA256: &str = "6a73f9541c2de74158c0e7cf6b0a58ef774f5a780bf191f2d7ec9cc53efe2bf2";
const FONT_FILE: &[u8] = include_bytes!("../assets/fonts/NotoSansTC-Regular.otf");
const LICENSE_FILE: &str = include_str!("../assets/fonts/LICENSE");
const SOURCE_FILE: &str = include_str!("../assets/fonts/SOURCE.md");

/// 37 個注音符號(ㄅ~ㄩ)
const BOPOMOFO: &str = "ㄅㄆㄇㄈㄉㄊㄋㄌㄍㄎㄏㄐㄑㄒㄓㄔㄕㄖㄗㄘㄙㄚㄛㄜㄝㄞㄟㄠㄡㄢㄣㄤㄥㄦㄧㄨㄩ";
/// 二、三、四聲與輕聲
const TONES: &str = "ˊˇˋ˙";
const KANA: &str = "あいうえおかがきぎくぐけげこごさしすせそたちっつてとなにぬねのはばぱひふへほまみむめもゃやゅゆょよらりるれろわをん\
    アイウエオカガキギクグケゲコゴサシスセソタチッツテトナニヌネノハバパヒフヘホマミムメモャヤュユョヨラリルレロワヲンー";
const PUNCTUATION: &str = "，。、；：？！「」『』（）《》〈〉【】…—～·％－＋";
/// 常用字與畫面文字的樣本
const HAN: &str = "的一是不了在人有我他這個們中來上大為和國地到以說時要就出會可也你對生能而子那得於著下自之年過發後作裡\
    今天氣真很好家歡迎收聽節目繁體字台灣工作室精靈完整模式最近專案開啟免責說明與授權設定首頁選擇還沒有移版本請先用網查看修改\
    文稿時間軸縮放幕語音畫面未合成句圖片無法取得清單建立聲線內容錯誤偏模型元件途來源知回到";

fn missing(ctx: &Context, family: &FontFamily, text: &str) -> Vec<char> {
    let id = FontId::new(14.0, family.clone());
    ctx.fonts_mut(|f| text.chars().filter(|c| !f.has_glyph(&id, *c)).collect())
}

#[test]
fn font_and_license_files_match_the_recorded_hashes() {
    assert_eq!(hex_digest(FONT_FILE), FONT_SHA256);
    // Windows 上 git 的 `core.autocrlf=true`(GitHub Actions windows 格預設)會把文字檔換成 CRLF;字型是二進位檔,不受影響
    let license = LICENSE_FILE.replace("\r\n", "\n");
    assert_eq!(hex_digest(license.as_bytes()), LICENSE_SHA256);
    for hash in [FONT_SHA256, LICENSE_SHA256] {
        assert!(SOURCE_FILE.contains(hash), "SOURCE.md 沒有 {hash}");
    }
}

#[test]
fn definitions_contain_only_the_bundled_font() {
    let definitions = fonts::definitions();
    assert_eq!(definitions.font_data.len(), 1, "只能有隨附字型");
    let data = definitions.font_data.values().next().expect("隨附字型");
    assert_eq!(hex_digest((*data.font).as_ref()), FONT_SHA256);
}

#[test]
fn bundled_font_has_every_sample_glyph() {
    let ascii: String = (' '..='~').collect();
    // Harness 建立時先跑一輪,字型設定已生效
    let harness = Harness::builder()
        .with_context_setup(fonts::install)
        .build_ui(|_ui| {});
    let ctx = &harness.ctx;
    for family in [FontFamily::Proportional, FontFamily::Monospace] {
        for (name, text) in [
            ("ASCII", ascii.as_str()),
            ("注音", BOPOMOFO),
            ("聲調", TONES),
            ("假名", KANA),
            ("全形標點", PUNCTUATION),
            ("常用字", HAN),
        ] {
            let lacking = missing(ctx, &family, text);
            assert!(lacking.is_empty(), "{family:?} 的{name}缺字形:{lacking:?}");
        }
        // 對照:私用區沒有字形,證明上面的檢查抓得到缺字
        assert_eq!(missing(ctx, &family, "\u{E000}"), ['\u{E000}']);
    }
}

/// 無螢幕測試用隨附字型排版,並以無障礙樹找到按鈕(代決 11;`eframe` 沒有開 `accesskit`)。
/// `Harness` 遇到沒有字形的字元會 panic。
#[test]
fn headless_ui_renders_chinese_and_finds_a_button() {
    let clicks = Cell::new(0);
    let mut harness = Harness::builder()
        .with_context_setup(fonts::install)
        .build_ui(|ui| {
            ui.label("ㄅㄆㄇㄈ ˊˇˋ˙ 繁體中文 ，。「」 かな");
            if ui.button("完整模式").clicked() {
                clicks.set(clicks.get() + 1);
            }
        });
    harness.get_by_label("完整模式").click();
    harness.run();
    assert_eq!(clicks.get(), 1);
}
