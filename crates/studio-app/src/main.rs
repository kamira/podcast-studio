//! `podcast-studio` 執行檔的進入點。
#![forbid(unsafe_code)]

use std::process::ExitCode;

fn main() -> ExitCode {
    match studio_app::ui::run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("無法開啟視窗:{message}");
            ExitCode::FAILURE
        }
    }
}
