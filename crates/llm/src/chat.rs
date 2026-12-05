//! 訊息組成與對話範本(CHG-20261202-01 代決 9;`taiwan_ai.py` `chat()`,事實 B)。
//!
//! - 訊息組成與 Python 相同:`system` 為空字串時不送,否則「一則 system + 一則 user」([`messages`])。
//! - `think` 三種值([`Think`]):未指定(Python `None`,不表達思考開關)、開、關。
//! - 範本([`render`]):`llama-cpp-2` 0.1.161 的安全 API 只有 llama.cpp 舊式範本(以字串比對認出內建樣式、不執行
//!   Jinja、不接受 `enable_thinking`),所以本模組以手寫重現兩個模型 GGUF 內嵌 Jinja 範本(`tokenizer.chat_template`)
//!   在「system + user + 產生提示」子集下的輸出,逐字對齊 llama.cpp `common/jinja` 的執行結果(T3 補記)。
//!   Jinja 的 `trim` 在 llama.cpp 以 C `isspace` 逐位元組判斷,只去除 ASCII 空白(`" \t\n\v\f\r"`)。
//!   開頭的 BOS 不放進字串:llama.cpp 套用範本後會去掉開頭的 BOS,改由分詞時依模型設定加入([`Prompt::add_bos`])。

use crate::catalog::ChatTemplate;

/// 思考開關(Python `chat()` 的 `think`:`None` / `True` / `False`)。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Think {
    /// 未指定(Python `None`):不帶思考開關,依範本預設。
    #[default]
    Unset,
    /// 開啟(Python `True`)。
    On,
    /// 關閉(Python `False`)。
    Off,
}

impl From<Option<bool>> for Think {
    fn from(v: Option<bool>) -> Self {
        match v {
            None => Self::Unset,
            Some(true) => Self::On,
            Some(false) => Self::Off,
        }
    }
}

impl From<Think> for Option<bool> {
    fn from(v: Think) -> Self {
        match v {
            Think::Unset => None,
            Think::On => Some(true),
            Think::Off => Some(false),
        }
    }
}

/// 訊息角色。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// 系統提示。
    System,
    /// 使用者。
    User,
}

impl Role {
    /// 範本用的角色名稱。
    pub fn as_str(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::User => "user",
        }
    }
}

/// 一則訊息。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Message {
    /// 角色。
    pub role: Role,
    /// 內容(原樣保留,空白由範本處理)。
    pub content: String,
}

/// 與 Python `chat()` 相同的訊息組成:`system` 為空字串時不送。
pub fn messages(prompt: &str, system: &str) -> Vec<Message> {
    let mut out = Vec::with_capacity(2);
    if !system.is_empty() {
        out.push(Message {
            role: Role::System,
            content: system.to_string(),
        });
    }
    out.push(Message {
        role: Role::User,
        content: prompt.to_string(),
    });
    out
}

/// 日期(公曆),供 Llama 3.1 型範本的 `Today Date` 行使用。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Date {
    /// 年。
    pub year: i32,
    /// 月(1~12)。
    pub month: u8,
    /// 日(1~31)。
    pub day: u8,
}

impl Date {
    /// 由 1970-01-01 起的天數換算(Howard Hinnant 的 civil_from_days)。
    pub fn from_days_since_epoch(days: i64) -> Self {
        let z = days + 719_468;
        let era = z.div_euclid(146_097);
        let doe = z.rem_euclid(146_097);
        let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let day = (doy - (153 * mp + 2) / 5 + 1) as u8;
        let month = if mp < 10 { mp + 3 } else { mp - 9 } as u8;
        let year = (yoe + era * 400 + i64::from(month <= 2)) as i32;
        Self { year, month, day }
    }

    /// 今天(UTC)。標準函式庫取不到本機時區,所以以 UTC 計(T3 補記:與 llama.cpp `strftime_now` 的本機日期
    /// 在 UTC 與本機日期不同的時段相差一天)。
    pub fn today_utc() -> Self {
        let secs = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        Self::from_days_since_epoch((secs / 86_400) as i64)
    }

    /// `strftime("%d %b %Y")`(C 語系):例 `05 Dec 2026`。
    pub fn strftime_d_b_y(self) -> String {
        const MONTHS: [&str; 12] = [
            "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
        ];
        let m = MONTHS[usize::from(self.month.clamp(1, 12)) - 1];
        format!("{:02} {m} {}", self.day, self.year)
    }
}

/// 套用範本後的提示。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Prompt {
    /// 提示字串(不含 BOS)。
    pub text: String,
    /// 分詞時是否在開頭加 BOS。
    pub add_bos: bool,
    /// 範本在產生提示後已開啟、模型輸出不會重複的前綴(Qwen3.5 思考開啟時為 `<think>\n`);後處理前要補回,
    /// 思考段才能成對去除。
    pub output_prefix: &'static str,
}

/// Jinja `trim`(llama.cpp:C `isspace`,只去除 ASCII 空白)。
fn jinja_trim(s: &str) -> &str {
    s.trim_matches(|c: char| matches!(c, ' ' | '\t' | '\n' | '\x0b' | '\x0c' | '\r'))
}

/// 以 `template` 套用 `msgs`,並加上產生提示(`add_generation_prompt = true`)。
///
/// `msgs` 須為 [`messages`] 的輸出(可有一則開頭的 system,其後一則 user)。
pub fn render(template: ChatTemplate, msgs: &[Message], think: Think, today: Date) -> Prompt {
    let (system, rest) = match msgs.split_first() {
        Some((first, rest)) if first.role == Role::System => (Some(first.content.as_str()), rest),
        _ => (None, msgs),
    };
    let mut text = String::new();
    match template {
        ChatTemplate::Qwen35 => {
            if let Some(s) = system {
                text.push_str("<|im_start|>system\n");
                text.push_str(jinja_trim(s));
                text.push_str("<|im_end|>\n");
            }
            for m in rest {
                text.push_str("<|im_start|>");
                text.push_str(m.role.as_str());
                text.push('\n');
                text.push_str(jinja_trim(&m.content));
                text.push_str("<|im_end|>\n");
            }
            text.push_str("<|im_start|>assistant\n");
            let output_prefix = if think == Think::Off {
                text.push_str("<think>\n\n</think>\n\n");
                ""
            } else {
                text.push_str("<think>\n");
                "<think>\n"
            };
            Prompt {
                text,
                add_bos: false,
                output_prefix,
            }
        }
        ChatTemplate::Breeze2 => {
            // 沒有 system 時也一定輸出 system 段(範本的 system_message 為空字串);think 不適用、忽略
            text.push_str("<|start_header_id|>system<|end_header_id|>\n\n");
            text.push_str("Cutting Knowledge Date: December 2023\n");
            text.push_str("Today Date: ");
            text.push_str(&today.strftime_d_b_y());
            text.push_str("\n\n");
            text.push_str(system.map(jinja_trim).unwrap_or(""));
            text.push_str("<|eot_id|>");
            for m in rest {
                text.push_str("<|start_header_id|>");
                text.push_str(m.role.as_str());
                text.push_str("<|end_header_id|>\n\n");
                text.push_str(jinja_trim(&m.content));
                text.push_str("<|eot_id|>");
            }
            text.push_str("<|start_header_id|>assistant<|end_header_id|>\n\n");
            Prompt {
                text,
                add_bos: true,
                output_prefix: "",
            }
        }
    }
}
