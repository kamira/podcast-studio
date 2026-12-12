//! 隨附字型(代決 5):畫面文字只用 Noto Sans TC Regular,不用系統字型與 `egui` 內附字型。
//!
//! 來源、授權與雜湊見 `assets/fonts/SOURCE.md`;字型檔編進執行檔,執行時不讀檔、不下載。

use std::sync::Arc;

use eframe::egui::{Context, FontData, FontDefinitions, FontFamily};

const NAME: &str = "Noto Sans TC";
const NOTO_SANS_TC: &[u8] = include_bytes!("../../assets/fonts/NotoSansTC-Regular.otf");

/// 字型設定:一般與等寬兩種字族都用隨附字型。
pub fn definitions() -> FontDefinitions {
    let mut fonts = FontDefinitions::empty();
    fonts.font_data.insert(
        NAME.to_owned(),
        Arc::new(FontData::from_static(NOTO_SANS_TC)),
    );
    for family in [FontFamily::Proportional, FontFamily::Monospace] {
        fonts.families.insert(family, vec![NAME.to_owned()]);
    }
    fonts
}

/// 把隨附字型裝進 `ctx`,下一輪繪製起生效。
pub fn install(ctx: &Context) {
    ctx.set_fonts(definitions());
}
