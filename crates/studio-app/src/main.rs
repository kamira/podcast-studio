//! `podcast-studio` 執行檔的進入點。
#![forbid(unsafe_code)]

use std::env;
use std::process::ExitCode;

use studio_app::{state, text, ui};

fn main() -> ExitCode {
    let root = match state::root_from_args(env::args_os().skip(1)) {
        Ok(root) => root,
        Err(message) => {
            eprintln!("{message}\n{}", text::USAGE);
            return ExitCode::from(2);
        }
    };
    match ui::run(root) {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("{}{message}", text::WINDOW_FAILED);
            ExitCode::FAILURE
        }
    }
}
