//! `project.*` 的 Rust 比對單元(CHG-20261128-01 代決 10);Python 端對應單元在 `py/adapter.py`
//! (Python 端只在單元函式內延後 `import project`,Windows 上無法載入,三平台以預期結果表
//! `tests/data/project_expected.json` 斷言 Rust,見 `tests/project_parity.rs`)。
//!
//! 結果一律以 `ok` 回傳,錯誤訊息清單因此逐字比對(代決 9):接受時 `{"value", "repr"?}`——`repr` 為
//! `post_key` 用的緊湊、鍵排序寫法(Python `json.dumps(值, ensure_ascii=False, sort_keys=True)`),
//! 連 `-0.0` 與整數 / 浮點的寫法一起比對;拒絕時 `{"class", "errors"}`。輸入格式不符 → `error type`。
//!
//! | 單元 | 輸入 | 接受時的值 |
//! |------|------|------------|
//! | `project.constants` | 忽略 | 常數物件(集合為排序後字串、`Decimal` 為字串、`whitespace` 為 `str.isspace` 為真的全部碼位) |
//! | `project.normalize_speed` | `{"v", "where"?}`(未給 `where` 用「語速」) | `{"value": 浮點, "repr"}` |
//! | `project.normalize_pause` | `{"v", "where"?}`(未給 `where` 用「停頓」) | `{"value": 浮點, "repr"}` |
//! | `project.check_zhuyin` | 任意 JSON | `{"value": 字串}` |
//! | `project.check_pitch_points` | `{"points", "where"}` | `{"value": [[位置, 半音], …], "repr"}` |
//! | `project.py_json` | 任意 JSON 值 | `{"dump": _dump 字串, "sorted": 緊湊排序字串}` |
//! | `project.validate_text` | JSON 原文字串(以 UTF-8 編碼)、`{"hex": 位元組的十六進位}` 或 `{"parts": [片段…]}` | `{"dump": _dump(validate(…)) 字串或 {"parts"}}` |
//! | `project.split_segments` | `{"text": 字串或 {"parts"}, "forced"?: [整數…]}` | `{"value": [{"text", "break", "start", "end"}…]}` |
//! | `project.escape_text` | 字串 | `{"value": 字串}` |
//! | `project.tts_text` | `{"segment"}` | `{"value": 合成文字}` |
//! | `project.fused_out` | `{"segment"}` | `{"value": [索引…](遞增)}` |
//! | `project.model_units` | `{"segment"}` | `{"value": [索引…]}` |
//! | `project.shift_marks` | `{"segment", "old": 字串, "new": 字串}` | `{"value": {"fusions", "fusion_off", "cleared"}}` |
//! | `project.post_params` | `{"segment"}` | `{"value": 後製參數, "repr"}` |
//! | `project.post_key` | `{"segment"}` | `{"value": 64 碼後製鍵}` |
//! | `project.is_post_fresh` | `{"segment"}` | `{"value": 布林}` |
//! | `project.is_default_post` | `{"segment"}` | `{"value": 布林}` |
//! | `project.effective` | `{"segment", "defaults"?}` | `{"value": {"speed", "pause"}, "repr"}` |
//! | `project.load`、`project.load_version`、`project.list_history`、`project.list_projects`、`project.disk_usage` | `{"tree", "outside"?, "name"?, "vid"?}`(合成檔案樹,T4) | `{"result", "tree", "changed"}`(見「T4:讀取」) |
//! | `project.save_sequence` | `{"tree", "outside"?, "clock", "ops"}`(合成檔案樹、注入的時鐘與隨機碼、操作序列,T6) | `{"steps", "tree"}`(見「T6:寫入」) |
//! | `project.create` | `{"tree", "outside"?, "clock", "name", "script"?, "defaults"?}`(T6) | `{"result", "tree"}` |
//! | `project.trash`、`project.startup_cleanup`、`project.unlink_in`、`project.check_quota` | 合成檔案樹(`trash` 另有 `clock`、`name`、`confirm`;`startup_cleanup` 為 `now_us`;見「T7:回收與清理」) | `{"result", "tree"}`(`check_quota` 另有 `changed`) |
//!
//! 片段類單元(T3):兩邊都把 `segment` 放進 `{"schema_version": 2, "name": "p", "segments": [segment]}`(`effective` 另把
//! 給定的 `defaults` 放進去)以 `validate` 驗證——Python 呼叫端傳入的就是驗證後的片段;驗證失敗時回 `validate` 的
//! `{"class", "errors"}`,通過時對驗證後的片段呼叫函式(Rust `project::text` / `project::post`,Python 同名函式;
//! `effective` 為 `effective_speed` 與 `effective_pause`,Python 以 `Project.from_dict` 建立專案)。
//! `split_segments` 的 `forced` 只接受整數(不含布林、64 位元範圍內):Rust API 為 `&[i64]`,非整數由型別排除
//! (D-12 T3 補記),兩邊都回 `error type`。
//!
//! 片段類與文字類單元的精簡形式(T3 補記,同字元連續上限 64):輸入中的文字欄位——`split_segments` 的 `text`、
//! `escape_text` 的輸入本身、片段類的 `segment.text`、`shift_marks` 的 `old` / `new`——可為字串或 `{"parts": [片段…]}`
//! ([`text_value`],展開規則同 [`parts_text`];不合格為 `error type`,片段的 `text` 在驗證前展開);接受時的 `value` 內
//! 每個字串有同一字元連續 [`RUN_MIN`](65)個以上時改為 `{"parts": […]}`([`compact_strings`],以 [`compact_dump`]
//! 的規則逐一轉換,可逆且確定)。轉接器的 `_project_text_value`、`_project_compact_strings` 是同一規則。
//!
//! `project.validate_text`(T2):兩邊各自解析原文——Rust 以 [`project::validate::parse_project_json`]
//! (= Python `_read_project_file` 讀到位元組之後的部分:5 MB 上限、UTF-8、JSON、須為物件),Python 端把位元組寫進
//! 自己建立的暫存目錄後呼叫真的 `_read_project_file`——所以 JSON 層的差異也測得到;接著 `validate` 與 `_dump`。
//!
//! 精簡形式(DIR-6 第 1 輪 F-1):超長的重複內容不直接寫進 fixture 與預期結果表。輸入 `{"parts": [片段…]}` 的片段為
//! 字串或 `{"repeat": 非空字串, "count": 1~5242881}`,依序串接後以 UTF-8 編碼([`parts_text`]);接受時的 dump 有同一
//! 字元連續 65 個以上(T3 補記:原為 1000)時改回 `{"dump": {"parts": […]}}`([`compact_dump`],以 [`parts_text`] 展開即得原字串)。
//! 轉接器的 `_project_parts_text`、`_project_compact_dump` 是同一規則。
//!
//! `project.py_json` 的物件鍵:fixture 經 `serde_json` 解析後鍵已依碼位排序,送給 Python 的請求也是排序後的鍵,
//! 兩邊收到同一個鍵順序(依建構順序寫出由 `crates/project/tests/pyjson.rs` 的 `Entries` 與結構測試鎖住)。

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use project::model::Segment;
use project::pyjson::{self, Entries};
use project::{Error, Project, checks, constants, post, pystr, text, validate};
use serde_json::{Map, Value, json};

use crate::Outcome;
use crate::units::ERROR_TYPE;

pub(crate) fn type_error() -> Outcome {
    Outcome::Error {
        class: ERROR_TYPE.to_string(),
    }
}

pub(crate) fn error_result(e: &Error) -> Outcome {
    Outcome::Ok(json!({"class": e.class(), "errors": e.errors()}))
}

pub(crate) fn value_result(value: Value) -> Outcome {
    let repr = pyjson::dumps_sorted(&value);
    Outcome::Ok(json!({"value": value, "repr": repr}))
}

fn pairs_object<V: Clone + Into<Value>>(pairs: &[(&str, V)]) -> Value {
    Value::Object(
        pairs
            .iter()
            .map(|(k, v)| ((*k).to_string(), v.clone().into()))
            .collect::<Map<String, Value>>(),
    )
}

fn sorted_chars(s: &str) -> String {
    let mut chars: Vec<char> = s.chars().collect();
    chars.sort_unstable();
    chars.into_iter().collect()
}

/// `project.constants`:忽略輸入,回 `project.py` 的常數(與轉接器的 `project_constants` 同一組鍵)。
pub fn project_constants(_input: &Value) -> Outcome {
    use constants as c;
    let asset_exts: Map<String, Value> = c::ASSET_EXTS
        .iter()
        .map(|(k, exts)| ((*k).to_string(), json!(exts)))
        .collect();
    let whitespace: Vec<u32> = (0..=0x10FFFFu32)
        .filter_map(char::from_u32)
        .filter(|&ch| pystr::py_isspace(ch))
        .map(u32::from)
        .collect();
    let hanzi: Vec<Value> = c::HANZI_RANGES
        .iter()
        .map(|&(lo, hi)| json!([lo, hi]))
        .collect();
    let entries: Vec<(&str, Value)> = vec![
        ("schema_version", json!(c::SCHEMA_VERSION)),
        ("old_schema_versions", json!(c::OLD_SCHEMA_VERSIONS)),
        ("projects_name", json!(c::PROJECTS_NAME)),
        ("trash_name", json!(c::TRASH_NAME)),
        ("project_file", json!(c::PROJECT_FILE)),
        ("lock_file", json!(c::LOCK_FILE)),
        ("history_keep", json!(c::HISTORY_KEEP)),
        ("trash_days", json!(c::TRASH_DAYS)),
        (
            "speed",
            json!([c::SPEED_MIN_TEXT, c::SPEED_MAX_TEXT, c::SPEED_STEP_TEXT]),
        ),
        (
            "pause",
            json!([c::PAUSE_MIN_TEXT, c::PAUSE_MAX_TEXT, c::PAUSE_STEP_TEXT]),
        ),
        (
            "semi",
            json!([c::SEMI_MIN_TEXT, c::SEMI_MAX_TEXT, c::SEMI_STEP_TEXT]),
        ),
        ("pos_step", json!(c::POS_STEP_TEXT)),
        ("defaults", json!(pairs_object(&c::DEFAULTS))),
        ("defaults_dump", json!(pyjson::dump(&Entries(&c::DEFAULTS)))),
        ("break_pause", json!(pairs_object(&c::BREAK_PAUSE))),
        ("breaks", json!(c::BREAKS)),
        ("max_script", json!(c::MAX_SCRIPT)),
        ("max_segment_text", json!(c::MAX_SEGMENT_TEXT)),
        ("max_segments", json!(c::MAX_SEGMENTS)),
        ("max_project_bytes", json!(c::MAX_PROJECT_BYTES)),
        ("max_assets", json!(c::MAX_ASSETS)),
        ("max_asset_bytes", json!(c::MAX_ASSET_BYTES)),
        ("max_audio_seconds", json!(c::MAX_AUDIO_SECONDS)),
        ("max_label", json!(c::MAX_LABEL)),
        ("zhuyin_max", json!(c::ZHUYIN_MAX)),
        (
            "prosody_defaults",
            json!(pairs_object(&c::PROSODY_DEFAULTS)),
        ),
        (
            "prosody_defaults_dump",
            json!(pyjson::dump(&Entries(&c::PROSODY_DEFAULTS))),
        ),
        (
            "pitch_points",
            json!([c::PITCH_POINTS_MIN, c::PITCH_POINTS_MAX]),
        ),
        ("inner_points_max", json!(c::INNER_POINTS_MAX)),
        ("inner_semi_limit", json!(c::INNER_SEMI_LIMIT)),
        ("max_word_clarity", json!(c::MAX_WORD_CLARITY)),
        ("max_fusions", json!(c::MAX_FUSIONS)),
        ("fusion", json!([c::FUSION_MIN, c::FUSION_MAX])),
        ("max_fusion_off", json!(c::MAX_FUSION_OFF)),
        ("fusion_display_max", json!(c::FUSION_DISPLAY_MAX)),
        ("fusion_sources", json!(c::FUSION_SOURCES)),
        ("post_version", json!(c::POST_VERSION)),
        ("post_algo", json!(pairs_object(&c::POST_ALGO))),
        ("trim_params", json!(pairs_object(&c::TRIM_PARAMS))),
        (
            "trim_params_dump",
            json!(pyjson::dump(&Entries(&c::TRIM_PARAMS))),
        ),
        ("asset_exts", json!(asset_exts)),
        ("zhuyin_chars", json!(sorted_chars(c::ZHUYIN_CHARS))),
        ("sentence_enders", json!(sorted_chars(c::SENTENCE_ENDERS))),
        ("closers", json!(sorted_chars(c::CLOSERS))),
        ("newlines", json!(sorted_chars(c::NEWLINES))),
        ("hanzi_ranges", json!(hanzi)),
        ("name_hint", json!(c::NAME_HINT)),
        ("link_tries", json!(c::LINK_TRIES)),
        ("top_keys", json!(c::TOP_KEYS)),
        ("segment_keys_v1", json!(c::SEGMENT_KEYS_V1)),
        ("segment_keys", json!(c::SEGMENT_KEYS)),
        ("post_keys", json!(c::POST_KEYS)),
        ("post_optional", json!(c::POST_OPTIONAL)),
        ("image_keys", json!(c::IMAGE_KEYS)),
        ("asset_keys", json!(c::ASSET_KEYS)),
        ("whitespace", json!(whitespace)),
    ];
    Outcome::Ok(Value::Object(
        entries
            .into_iter()
            .map(|(k, v)| (k.to_string(), v))
            .collect(),
    ))
}

/// `{"v": 任意 JSON, "where"?: 字串}`;格式不符回 `None`(→ `error type`)。
fn number_input<'a>(input: &'a Value, default: &'a str) -> Option<(&'a Value, &'a str)> {
    let obj = input.as_object()?;
    let v = obj.get("v")?;
    let label = match obj.get("where") {
        None | Some(Value::Null) => default,
        Some(Value::String(s)) => s.as_str(),
        Some(_) => return None,
    };
    Some((v, label))
}

fn normalize(input: &Value, default: &str, f: fn(&Value, &str) -> project::Result<f64>) -> Outcome {
    let Some((v, label)) = number_input(input, default) else {
        return type_error();
    };
    match f(v, label) {
        Ok(x) => value_result(json!(x)),
        Err(e) => error_result(&e),
    }
}

/// `project.normalize_speed`。
pub fn project_normalize_speed(input: &Value) -> Outcome {
    normalize(input, "語速", checks::normalize_speed)
}

/// `project.normalize_pause`。
pub fn project_normalize_pause(input: &Value) -> Outcome {
    normalize(input, "停頓", checks::normalize_pause)
}

/// `project.check_zhuyin`。
pub fn project_check_zhuyin(input: &Value) -> Outcome {
    match checks::check_zhuyin(input) {
        Ok(z) => Outcome::Ok(json!({"value": z})),
        Err(e) => error_result(&e),
    }
}

/// `project.check_pitch_points`。
pub fn project_check_pitch_points(input: &Value) -> Outcome {
    let Some(obj) = input.as_object() else {
        return type_error();
    };
    let (Some(points), Some(Value::String(label))) = (obj.get("points"), obj.get("where")) else {
        return type_error();
    };
    match checks::check_pitch_points(points, label) {
        Ok(out) => value_result(json!(out)),
        Err(e) => error_result(&e),
    }
}

/// `project.py_json`。
pub fn project_py_json(input: &Value) -> Outcome {
    Outcome::Ok(json!({"dump": pyjson::dump(input), "sorted": pyjson::dumps_sorted(input)}))
}

/// `{"repeat", "count"}` 的 `count` 上限(5 MB + 1)。
pub const REPEAT_MAX: u64 = 5_242_881;
/// 結果中同一字元連續達此長度才改用 `parts`(T3 補記:原為 1000;fixture 與預期結果表的同字元連續上限為 64)。
pub const RUN_MIN: usize = 65;

/// `{"parts": [片段…]}` 的片段陣列展開成字串;空陣列、未知鍵、布林、0、超過上限等回 `None`(→ `error type`)。
pub fn parts_text(parts: &Value) -> Option<String> {
    let list = parts.as_array().filter(|l| !l.is_empty())?;
    let mut out = String::new();
    for part in list {
        match part {
            Value::String(s) => out.push_str(s),
            Value::Object(obj) if obj.len() == 2 => {
                let rep = obj.get("repeat")?.as_str().filter(|r| !r.is_empty())?;
                let count = obj.get("count")?;
                let n = count
                    .as_u64()
                    .filter(|n| count.is_u64() && (1..=REPEAT_MAX).contains(n))?;
                out.push_str(&rep.repeat(usize::try_from(n).ok()?));
            }
            _ => return None,
        }
    }
    Some(out)
}

/// 接受時的 dump:沒有同一字元連續 [`RUN_MIN`] 個以上時為字串;否則為 `{"parts": […]}`——每一段最長的同字元連續
/// (≥ [`RUN_MIN`])寫成 `{"repeat": 字元, "count": 長度}`,其餘相鄰字元合併為字串段。[`parts_text`] 展開即得原字串。
pub fn compact_dump(text: &str) -> Value {
    let chars: Vec<char> = text.chars().collect();
    let mut parts: Vec<Value> = Vec::new();
    let mut buf = String::new();
    let mut i = 0;
    while i < chars.len() {
        let mut j = i;
        while j < chars.len() && chars[j] == chars[i] {
            j += 1;
        }
        if j - i >= RUN_MIN {
            if !buf.is_empty() {
                parts.push(Value::String(std::mem::take(&mut buf)));
            }
            parts.push(json!({"repeat": chars[i].to_string(), "count": j - i}));
        } else {
            buf.extend(&chars[i..j]);
        }
        i = j;
    }
    if !parts.iter().any(Value::is_object) {
        return Value::String(text.to_string());
    }
    if !buf.is_empty() {
        parts.push(Value::String(buf));
    }
    json!({ "parts": parts })
}

/// `project.validate_text` 的輸入位元組;格式不符回 `None`(→ `error type`)。
fn text_bytes(input: &Value) -> Option<Vec<u8>> {
    match input {
        Value::String(s) => Some(s.as_bytes().to_vec()),
        Value::Object(obj) if obj.len() == 1 && obj.contains_key("parts") => {
            parts_text(&obj["parts"]).map(String::into_bytes)
        }
        Value::Object(obj) if obj.len() == 1 => {
            let hex = obj.get("hex")?.as_str()?;
            // 只收成對的十六進位數字(擋 `u8::from_str_radix` 會接受的前置 `+`;與轉接器同規則)
            if hex.len() % 2 != 0 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
                return None;
            }
            (0..hex.len())
                .step_by(2)
                .map(|i| u8::from_str_radix(&hex[i..i + 2], 16).ok())
                .collect()
        }
        _ => None,
    }
}

/// `project.validate_text`。
pub fn project_validate_text(input: &Value) -> Outcome {
    let Some(raw) = text_bytes(input) else {
        return type_error();
    };
    match validate::parse_project_json(&raw).and_then(|data| validate::dump_validated(&data)) {
        Ok(bytes) => match String::from_utf8(bytes) {
            Ok(dump) => Outcome::Ok(json!({ "dump": compact_dump(&dump) })),
            Err(_) => type_error(),
        },
        Err(e) => error_result(&e),
    }
}

// ---------- T3:純函式 ----------

/// 文字欄位:字串或 `{"parts": [片段…]}`(恰此一鍵,[`parts_text`] 展開);其他回 `None`(→ `error type`)。
pub fn text_value(v: &Value) -> Option<String> {
    match v {
        Value::String(s) => Some(s.clone()),
        Value::Object(o) if o.len() == 1 && o.contains_key("parts") => parts_text(&o["parts"]),
        _ => None,
    }
}

/// 接受時的值:每個字串依 [`compact_dump`] 的規則轉換(同字元連續 ≥ [`RUN_MIN`] 改為 `{"parts"}`),陣列與物件遞迴處理。
pub fn compact_strings(v: Value) -> Value {
    match v {
        Value::String(s) => compact_dump(&s),
        Value::Array(list) => Value::Array(list.into_iter().map(compact_strings).collect()),
        Value::Object(obj) => Value::Object(
            obj.into_iter()
                .map(|(k, x)| (k, compact_strings(x)))
                .collect(),
        ),
        other => other,
    }
}

/// `{"value": 精簡後的值}`。
fn text_ok(v: Value) -> Outcome {
    Outcome::Ok(json!({ "value": compact_strings(v) }))
}

/// 片段類單元的輸入:`{"segment", "defaults"?}` → 交給 `validate` 的專案;缺 `segment` 回 `None`(→ `error type`)。
fn segment_project(input: &Value, with_defaults: bool) -> Option<Value> {
    let obj = input.as_object()?;
    let mut segment = obj.get("segment")?.clone();
    if let Some(t) = segment.get_mut("text")
        && t.is_object()
    {
        *t = Value::String(text_value(t)?);
    }
    let mut data = json!({"schema_version": 2, "name": "p", "segments": [segment]});
    if with_defaults && let Some(d) = obj.get("defaults") {
        data["defaults"] = d.clone();
    }
    Some(data)
}

/// 驗證後的專案(片段在 `segments[0]`);輸入格式不符回 `Err(type_error)`、驗證失敗回 `Err(錯誤結果)`。
fn validated(input: &Value, with_defaults: bool) -> Result<Project, Outcome> {
    let data = segment_project(input, with_defaults).ok_or_else(type_error)?;
    validate::validate(&data).map_err(|e| error_result(&e))
}

fn on_segment(input: &Value, f: impl FnOnce(&Segment) -> Outcome) -> Outcome {
    match validated(input, false) {
        Ok(p) => p.segments.first().map_or_else(type_error, f),
        Err(o) => o,
    }
}

/// `project.split_segments`:`{"text": 字串或 {"parts"}, "forced"?: [整數…]}`。
pub fn project_split_segments(input: &Value) -> Outcome {
    let Some(obj) = input.as_object() else {
        return type_error();
    };
    let Some(text) = obj.get("text").and_then(text_value) else {
        return type_error();
    };
    let forced: Vec<i64> = match obj.get("forced") {
        None => Vec::new(),
        Some(Value::Array(list)) => match list.iter().map(Value::as_i64).collect() {
            Some(v) => v,
            None => return type_error(),
        },
        Some(_) => return type_error(),
    };
    match text::split_segments(&text, &forced) {
        Ok(pieces) => text_ok(json!(pieces)),
        Err(e) => error_result(&e),
    }
}

/// `project.escape_text`:輸入為字串或 `{"parts"}`。
pub fn project_escape_text(input: &Value) -> Outcome {
    match text_value(input) {
        Some(s) => text_ok(json!(text::escape_text(&s))),
        None => type_error(),
    }
}

/// `project.tts_text`。
pub fn project_tts_text(input: &Value) -> Outcome {
    on_segment(input, |s| match text::tts_text(s) {
        Ok(t) => text_ok(json!(t)),
        Err(e) => error_result(&e),
    })
}

/// `project.fused_out`(遞增排序的索引)。
pub fn project_fused_out(input: &Value) -> Outcome {
    on_segment(input, |s| text_ok(json!(text::fused_out(s))))
}

/// `project.model_units`。
pub fn project_model_units(input: &Value) -> Outcome {
    on_segment(input, |s| text_ok(json!(text::model_units(s))))
}

/// `project.shift_marks`:另需 `old`、`new`(字串或 `{"parts"}`)。
pub fn project_shift_marks(input: &Value) -> Outcome {
    let (Some(old), Some(new)) = (
        input.get("old").and_then(text_value),
        input.get("new").and_then(text_value),
    ) else {
        return type_error();
    };
    on_segment(input, |s| text_ok(json!(text::shift_marks(s, &old, &new))))
}

/// `project.post_params`。
pub fn project_post_params(input: &Value) -> Outcome {
    on_segment(input, |s| value_result(post::post_params(s).to_value()))
}

/// `project.post_key`。
pub fn project_post_key(input: &Value) -> Outcome {
    on_segment(input, |s| match post::post_key(s) {
        Ok(k) => text_ok(json!(k)),
        Err(e) => error_result(&e),
    })
}

/// `project.is_post_fresh`。
pub fn project_is_post_fresh(input: &Value) -> Outcome {
    on_segment(input, |s| text_ok(json!(post::is_post_fresh(s))))
}

/// `project.is_default_post`。
pub fn project_is_default_post(input: &Value) -> Outcome {
    on_segment(input, |s| text_ok(json!(post::is_default_post(s))))
}

/// `project.effective`:`effective_speed` 與 `effective_pause`(專案的 `defaults` 可由輸入給定)。
pub fn project_effective(input: &Value) -> Outcome {
    match validated(input, true) {
        Ok(p) => p.segments.first().map_or_else(type_error, |s| {
            value_result(json!({
                "speed": post::effective_speed(&p, s),
                "pause": post::effective_pause(&p, s),
            }))
        }),
        Err(o) => o,
    }
}

// ---------- T4:讀取(合成檔案樹) ----------
//
// 輸入 `{"tree": [項目…], "outside"?: [項目…], "name"?, "vid"?}`:單元在系統暫存目錄**排他建立唯一名稱的工作目錄**
// (前綴 [`FS_WORK_PREFIX`];Python 端 `parity-project-fs-py-`),其下放 `root/`(資料根目錄,= Python `project.ROOT`,
// 依 `tree` 建立)與 `outside/`(依 `outside` 建立);先 `canonicalize`(Windows 為 `\\?\` 形式,才建得出
// `CON` 等保留裝置名的目錄)。**案例結束即刪除**(`Drop` 守衛)。項目:
// `{"path", "type": "dir"}`、`{"path", "type": "file", "content"?: 字串 | {"parts"} | {"hex"}, "mtime"?: 毫秒}`
// (未給 `mtime` 為 [`DEFAULT_MTIME_MS`])、`{"path", "type": "symlink", "target": "@root/…" | "@outside/…" | "@missing",
// "kind": "dir" | "file"}`。輸出 `{"result": 結果, "tree": [[相對路徑, 型別, 連結記號或 null]…], "changed": [相對路徑…]}`:
// `tree` 為呼叫後的快照(工作目錄下、依相對路徑排序),`changed` 為呼叫前後型別、修改時間、內容或連結目標有任何不同的
// 路徑(含新增與消失;讀取 API 不得改動任何東西,預期為空)。結果:接受時 `{"dump"}` 或 `{"value"}`,拒絕時
// `{"class", "errors"}`(檔案系統錯誤只有 `{"class": "os_error"}`)。`name`、`vid` 須為字串,否則 `error type`
// (Rust API 收 `&str`,D-12)。Windows 無法建立符號連結時回 `error symlink_privilege`(只會出現在 Windows,
// `tests/project_parity.rs` 依此略過並先 `assert!(!in_ci())`)。
//
// | 單元 | 欄位 | 接受時的結果 |
// |------|------|--------------|
// | `project.load` | `name` | `{"dump": Project::dump_bytes 的字串或 {"parts"}}` |
// | `project.load_version` | `name`、`vid` | 同上 |
// | `project.list_history` | `name` | `{"value": [版本 id…]}` |
// | `project.list_projects` | — | `{"value": [{"name", "updated": 修改時間(秒,浮點)}…]}` |
// | `project.disk_usage` | `name` | `{"value": 位元組數}` |

/// 讀取類單元的工作目錄名稱前綴(Python 端為 `parity-project-fs-py-`)。
pub const FS_WORK_PREFIX: &str = "parity-project-fs-rs-";

/// 合成檔案樹中未指定 `mtime` 的檔案的修改時間(2026-01-01T00:00:00Z,毫秒)。
pub const DEFAULT_MTIME_MS: i64 = 1_767_225_600_000;

/// Windows 無法建立符號連結時的錯誤類別(與 `safe_fs.*` 相同)。
pub const FS_SYMLINK_PRIVILEGE: &str = "symlink_privilege";

static FS_COUNTER: AtomicU32 = AtomicU32::new(0);

fn fs_error(class: &str) -> Outcome {
    Outcome::Error {
        class: class.to_string(),
    }
}

fn fs_setup_error(e: &std::io::Error) -> Outcome {
    if safe_fs::support::is_symlink_privilege_error(e) {
        fs_error(FS_SYMLINK_PRIVILEGE)
    } else {
        fs_error("setup")
    }
}

/// fixture 內的相對路徑(以 `/` 分隔);不合法(非字串、空段、`.`、`..`、反斜線、冒號)→ `error type`。
/// 冒號:Windows 上 `C:` 這類段會讓 `join` 換根(DIR-5 一次修正,M-5 第 3 點)。
fn fs_rel(v: Option<&Value>) -> Result<Vec<String>, Outcome> {
    let Some(Value::String(s)) = v else {
        return Err(type_error());
    };
    let parts: Vec<String> = s.split('/').map(str::to_string).collect();
    if parts
        .iter()
        .any(|p| p.is_empty() || p == "." || p == ".." || p.contains('\\') || p.contains(':'))
    {
        return Err(type_error());
    }
    Ok(parts)
}

fn fs_join(base: &Path, parts: &[String]) -> PathBuf {
    parts.iter().fold(base.to_path_buf(), |p, s| p.join(s))
}

/// 快照中一個項目的狀態(型別、修改時間、內容或連結目標)。
type FsState = (String, i128, Option<Vec<u8>>);

/// 讀取類單元的暫存工作目錄;`Drop` 時刪除(`remove_dir_all` 不跟隨連結)。
/// 去掉 Windows verbatim 前綴(`\\?\`、`\??\`;`UNC` 形式不動),只供連結記號比對用。
fn strip_verbatim(p: &Path) -> PathBuf {
    if let Some(s) = p.to_str() {
        for pre in [r"\\?\", r"\??\"] {
            if let Some(rest) = s.strip_prefix(pre)
                && !rest.starts_with(r"UNC\")
            {
                return PathBuf::from(rest);
            }
        }
    }
    p.to_path_buf()
}

struct FsWork {
    base: PathBuf,
    root: PathBuf,
    outside: PathBuf,
    missing: PathBuf,
}

impl Drop for FsWork {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.base);
    }
}

impl FsWork {
    fn new() -> Result<FsWork, Outcome> {
        let tmp = std::env::temp_dir();
        loop {
            let nanos = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.subsec_nanos())
                .unwrap_or(0);
            let made = tmp.join(format!(
                "{FS_WORK_PREFIX}{}-{}-{nanos}",
                std::process::id(),
                FS_COUNTER.fetch_add(1, Ordering::Relaxed)
            ));
            match std::fs::create_dir(&made) {
                Ok(()) => {
                    // 先建立守衛(以建立時的路徑),之後的任何失敗都會刪除工作目錄
                    let mut w = FsWork {
                        root: made.join("root"),
                        outside: made.join("outside"),
                        missing: made.join("missing"),
                        base: made,
                    };
                    let base = std::fs::canonicalize(&w.base).map_err(|e| fs_setup_error(&e))?;
                    w.root = base.join("root");
                    w.outside = base.join("outside");
                    w.missing = base.join("missing");
                    w.base = base;
                    std::fs::create_dir(&w.root).map_err(|e| fs_setup_error(&e))?;
                    std::fs::create_dir(&w.outside).map_err(|e| fs_setup_error(&e))?;
                    return Ok(w);
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(fs_setup_error(&e)),
            }
        }
    }

    fn target(&self, token: Option<&Value>) -> Result<PathBuf, Outcome> {
        let Some(Value::String(t)) = token else {
            return Err(type_error());
        };
        if t == "@missing" {
            return Ok(self.missing.clone());
        }
        for (prefix, base) in [("@root", &self.root), ("@outside", &self.outside)] {
            if t == prefix {
                return Ok(base.clone());
            }
            if let Some(rest) = t.strip_prefix(prefix).and_then(|r| r.strip_prefix('/')) {
                let rest = Value::String(rest.to_string());
                return Ok(fs_join(base, &fs_rel(Some(&rest))?));
            }
        }
        Err(type_error())
    }

    /// 本機路徑 → 連結記號(快照用)。工作目錄 `canonicalize` 後在 Windows 為 `\\?\` 形式,但 `read_link`
    /// 讀回的連結目標可能不帶該前綴(CI windows 格實測:38 個含連結案例全部記成 `@other`),兩邊先去掉
    /// verbatim 前綴再比對;Unix 路徑不會有此前綴,不受影響。
    fn token(&self, target: &Path) -> String {
        let target = strip_verbatim(target);
        if target == strip_verbatim(&self.missing) {
            return "@missing".to_string();
        }
        for (prefix, base) in [("@root", &self.root), ("@outside", &self.outside)] {
            let base = strip_verbatim(base);
            if target == base {
                return prefix.to_string();
            }
            if let Ok(rest) = target.strip_prefix(&base) {
                let rel: Vec<String> = rest
                    .components()
                    .map(|c| c.as_os_str().to_string_lossy().to_string())
                    .collect();
                return format!("{prefix}/{}", rel.join("/"));
            }
        }
        "@other".to_string()
    }

    fn build(&self, base: &Path, items: Option<&Value>) -> Result<(), Outcome> {
        let items = match items {
            None => return Ok(()),
            Some(Value::Array(items)) => items,
            Some(_) => return Err(type_error()),
        };
        let io = |r: std::io::Result<()>| r.map_err(|e| fs_setup_error(&e));
        for item in items {
            let Value::Object(item) = item else {
                return Err(type_error());
            };
            let path = fs_join(base, &fs_rel(item.get("path"))?);
            let parent = path.parent().map(Path::to_path_buf);
            match item.get("type").and_then(Value::as_str) {
                Some("dir") => io(std::fs::create_dir_all(&path))?,
                Some("file") => {
                    let content = match item.get("content") {
                        None => Vec::new(),
                        Some(v) => text_bytes(v).ok_or_else(type_error)?,
                    };
                    let mtime = match item.get("mtime") {
                        None => DEFAULT_MTIME_MS,
                        Some(v) => v.as_i64().filter(|_| v.is_i64()).ok_or_else(type_error)?,
                    };
                    let when = if mtime >= 0 {
                        UNIX_EPOCH + std::time::Duration::from_millis(mtime.unsigned_abs())
                    } else {
                        UNIX_EPOCH - std::time::Duration::from_millis(mtime.unsigned_abs())
                    };
                    if let Some(p) = &parent {
                        io(std::fs::create_dir_all(p))?;
                    }
                    io(std::fs::write(&path, &content))?;
                    io(std::fs::OpenOptions::new()
                        .write(true)
                        .open(&path)
                        .and_then(|f| f.set_modified(when)))?;
                }
                Some("symlink") => {
                    let dir = match item.get("kind").and_then(Value::as_str) {
                        Some("dir") => true,
                        Some("file") => false,
                        _ => return Err(type_error()),
                    };
                    let target = self.target(item.get("target"))?;
                    if let Some(p) = &parent {
                        io(std::fs::create_dir_all(p))?;
                    }
                    io(safe_fs::support::symlink(&target, &path, dir))?;
                }
                _ => return Err(type_error()),
            }
        }
        Ok(())
    }

    /// 工作目錄下的快照(不跟隨連結):相對路徑 → 狀態;另回傳輸出用的列。
    fn snapshot(&self) -> std::io::Result<Vec<(String, Value, FsState)>> {
        let mut out = Vec::new();
        let mut stack = vec![(self.base.clone(), String::new())];
        while let Some((dir, rel)) = stack.pop() {
            for entry in std::fs::read_dir(&dir)? {
                let entry = entry?;
                let name = entry.file_name().to_string_lossy().to_string();
                let r = if rel.is_empty() {
                    name
                } else {
                    format!("{rel}/{name}")
                };
                let path = entry.path();
                let meta = std::fs::symlink_metadata(&path)?;
                let mtime = meta
                    .modified()
                    .map(project::read::mtime_ns)
                    .unwrap_or_default();
                let (row, state) = if meta.file_type().is_symlink() {
                    let target = std::fs::read_link(&path)?;
                    let token = self.token(&target);
                    (
                        json!([r, "symlink", token]),
                        ("symlink".to_string(), mtime, Some(token.into_bytes())),
                    )
                } else if meta.is_dir() {
                    stack.push((path, r.clone()));
                    (json!([r, "dir", null]), ("dir".to_string(), mtime, None))
                } else if meta.is_file() {
                    let bytes = std::fs::read(&path)?;
                    (
                        json!([r, "file", null]),
                        ("file".to_string(), mtime, Some(bytes)),
                    )
                } else {
                    (
                        json!([r, "other", null]),
                        ("other".to_string(), mtime, None),
                    )
                };
                out.push((r, row, state));
            }
        }
        out.sort_by(|a, b| a.0.cmp(&b.0));
        Ok(out)
    }
}

/// 讀取 API 的錯誤 → 結果(`os_error` 只有類別)。
fn read_error(e: &Error) -> Value {
    if e.class() == "os_error" {
        json!({"class": "os_error"})
    } else {
        json!({"class": e.class(), "errors": e.errors()})
    }
}

fn loaded(r: project::Result<Project>) -> Value {
    match r.and_then(|p| p.dump_bytes()) {
        Ok(bytes) => match String::from_utf8(bytes) {
            Ok(dump) => json!({ "dump": compact_dump(&dump) }),
            Err(_) => json!({"class": "os_error"}),
        },
        Err(e) => read_error(&e),
    }
}

fn str_arg<'a>(input: &'a Map<String, Value>, key: &str) -> Result<&'a str, Outcome> {
    input
        .get(key)
        .and_then(Value::as_str)
        .ok_or_else(type_error)
}

/// 建樹 → 快照 → 呼叫 → 快照;案例結束一律刪除工作目錄。
fn run_fs_case(
    input: &Value,
    action: impl FnOnce(&Path, &Map<String, Value>) -> Result<Value, Outcome>,
) -> Outcome {
    let Some(obj) = input.as_object() else {
        return type_error();
    };
    if !matches!(obj.get("tree"), Some(Value::Array(_))) {
        return type_error();
    }
    let work = match FsWork::new() {
        Ok(w) => w,
        Err(o) => return o,
    };
    if let Err(o) = work
        .build(&work.root, obj.get("tree"))
        .and_then(|()| work.build(&work.outside, obj.get("outside")))
    {
        return o;
    }
    let Ok(before) = work.snapshot() else {
        return fs_error("setup");
    };
    let result = match action(&work.root, obj) {
        Ok(v) => v,
        Err(o) => return o,
    };
    let Ok(after) = work.snapshot() else {
        return fs_error("setup");
    };
    let map = |s: &[(String, Value, FsState)]| -> std::collections::BTreeMap<String, FsState> {
        s.iter().map(|(r, _, st)| (r.clone(), st.clone())).collect()
    };
    let (b, a) = (map(&before), map(&after));
    let keys: std::collections::BTreeSet<&String> = b.keys().chain(a.keys()).collect();
    let changed: Vec<&String> = keys
        .into_iter()
        .filter(|k| b.get(*k) != a.get(*k))
        .collect();
    let tree: Vec<Value> = after.into_iter().map(|(_, row, _)| row).collect();
    Outcome::Ok(json!({"result": result, "tree": tree, "changed": changed}))
}

/// `project.load`。
pub fn project_load(input: &Value) -> Outcome {
    run_fs_case(input, |root, obj| {
        Ok(loaded(project::read::load(root, str_arg(obj, "name")?)))
    })
}

/// `project.load_version`。
pub fn project_load_version(input: &Value) -> Outcome {
    run_fs_case(input, |root, obj| {
        let (name, vid) = (str_arg(obj, "name")?, str_arg(obj, "vid")?);
        Ok(loaded(project::read::load_version(root, name, vid)))
    })
}

/// `project.list_history`。
pub fn project_list_history(input: &Value) -> Outcome {
    run_fs_case(input, |root, obj| {
        Ok(
            match project::read::list_history(root, str_arg(obj, "name")?) {
                Ok(v) => json!({ "value": v }),
                Err(e) => read_error(&e),
            },
        )
    })
}

/// `project.list_projects`(`updated` 為 Python `st_mtime` 同一算式的秒數)。
pub fn project_list_projects(input: &Value) -> Outcome {
    run_fs_case(input, |root, _| {
        Ok(match project::read::list_projects(root) {
            Ok(list) => {
                let v: Vec<Value> = list
                    .iter()
                    .map(|p| {
                        json!({"name": p.name, "updated": project::read::mtime_seconds(p.updated)})
                    })
                    .collect();
                json!({ "value": v })
            }
            Err(e) => read_error(&e),
        })
    })
}

/// `project.disk_usage`。
pub fn project_disk_usage(input: &Value) -> Outcome {
    run_fs_case(input, |root, obj| {
        Ok(
            match project::read::disk_usage(root, str_arg(obj, "name")?) {
                Ok(n) => json!({ "value": n }),
                Err(e) => read_error(&e),
            },
        )
    })
}

// ---------- T6:寫入(合成檔案樹 + 注入的時鐘與隨機碼) ----------
//
// `project.save_sequence` 輸入 `{"tree", "outside"?, "clock", "ops": [操作…]}`;工作目錄同 T4(建立、`canonicalize`、
// 案例結束即刪除)。`clock` 為 `{"now": [毫秒…], "rand4": [4 碼…], "hex8": [16 碼…]}`(三者皆為非空陣列;`now` 為
// 0~[`NOW_MAX_MS`] 的整數、`rand4` / `hex8` 為小寫十六進位),寫入 API 依呼叫順序逐一取用,**用完後一直重複最後一個**
// (撞名重試用盡的案例因此可決定)——Rust 以 [`SeqClock`] 注入 [`project::ids::Clock`],Python 端暫時把 `project.time`
// 換成 `time()` 回 `毫秒 / 1000` 的替身、`project.secrets` 換成 `token_hex(2)` / `token_hex(8)` 取用 `rand4` / `hex8` 的
// 替身(案例結束還原)。操作:
//
// | `op` | 欄位 | 呼叫 | 接受時的結果 |
// |------|------|------|--------------|
// | `save` | `project`(物件)、`script`?(文字) | `Project.from_dict(project)`(失敗即為結果),有 `script` 時改寫文稿後 `save` | `{"value": 版本 id 或 null, "warnings"}` |
// | `update` | `name`、`change`:`{"script"?, "name"?, "speed"?, "fail"?, "return"?}` | `update(name, change)`;change 依序改寫文稿、名稱、`defaults.speed`,`fail` 為真時回 `ProjectError("修改中途失敗")`,否則回 `return`(未給為 null) | `{"value": {"version", "extra", "dump"}, "warnings"}` |
// | `restore` | `name`、`vid` | `restore` | 同 `save` |
// | `create` | `name`、`script`?(文字)、`defaults`?(`speed` 等四鍵的子集,值為數字) | `create` | `{"value": {"dump"}}` |
// | `load` / `load_version` / `list_history` | 同 T4 | 讀取 API | 同 T4 |
// | `fs` | `add`?(項目,同 `tree`)、`remove`?(相對 `root/` 的路徑;不跟隨連結刪除) | 在兩次操作之間改動檔案樹 | `{"value": null}` |
//
// 拒絕時為 `{"class", "errors"}`(`os_error` 只有類別;失敗時 Python 另記的警告不比對,行為差異 D-10 T6 補記)。
// 輸出 `{"steps": [每步結果…], "tree": [[相對路徑, 型別, 內容]…]}`:`tree` 為最後的快照,一般檔的內容為字串
// (UTF-8;同字元連續 ≥ 65 改為 `{"parts"}`)或 `{"hex"}`,連結為連結記號,目錄與其他為 null(修改時間不比對——
// 寫入的檔案的修改時間是執行當下的時間)。`project.create` 為只有一個 `create` 操作的簡寫:輸入 `{"tree", "outside"?,
// "clock", "name", "script"?, "defaults"?}`,輸出 `{"result", "tree"}`。

/// 注入時鐘的 `now` 上限(2099-12-31T23:59:59.999Z):Python 端以 `毫秒 / 1000` 的浮點秒數注入 `time.time()`,
/// 此範圍內 `datetime.fromtimestamp` 取回的毫秒與整數相同(施工時以 CPython 3.11 抽樣 20 萬筆確認)。
pub const NOW_MAX_MS: i64 = 4_102_444_799_999;

/// `update` 的 `change.fail` 為真時 change 回傳的錯誤(Python 端丟出同訊息的 `ProjectError`)。
pub const CHANGE_FAILED: &str = "修改中途失敗";

/// 依序取用固定序列的 [`project::ids::Clock`](用完後重複最後一個)。
struct SeqClock {
    now: Vec<i64>,
    rand4: Vec<String>,
    hex8: Vec<String>,
    pos: std::cell::Cell<[usize; 3]>,
}

impl SeqClock {
    fn take<T: Clone>(&self, items: &[T], slot: usize) -> T {
        let mut pos = self.pos.get();
        let k = pos[slot].min(items.len() - 1);
        pos[slot] = pos[slot].saturating_add(1);
        self.pos.set(pos);
        items[k].clone()
    }
}

impl project::ids::Clock for SeqClock {
    fn now_ms(&self) -> i64 {
        self.take(&self.now, 0)
    }
    fn rand4(&self) -> String {
        self.take(&self.rand4, 1)
    }
    fn token_hex8(&self) -> String {
        self.take(&self.hex8, 2)
    }
}

fn lower_hex_len(v: &Value, n: usize) -> Option<String> {
    let s = v.as_str()?;
    (s.len() == n && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f')))
        .then(|| s.to_string())
}

/// `clock` 欄位;格式不符回 `None`(→ `error type`)。
fn seq_clock(v: Option<&Value>) -> Option<SeqClock> {
    let obj = v?.as_object()?;
    if obj.len() != 3 {
        return None;
    }
    let list = |k: &str| obj.get(k)?.as_array().filter(|a| !a.is_empty());
    let now = list("now")?
        .iter()
        .map(|x| {
            x.as_i64()
                .filter(|n| x.is_i64() && (0..=NOW_MAX_MS).contains(n))
        })
        .collect::<Option<Vec<i64>>>()?;
    let rand4 = list("rand4")?
        .iter()
        .map(|x| lower_hex_len(x, 4))
        .collect::<Option<Vec<String>>>()?;
    let hex8 = list("hex8")?
        .iter()
        .map(|x| lower_hex_len(x, 16))
        .collect::<Option<Vec<String>>>()?;
    Some(SeqClock {
        now,
        rand4,
        hex8,
        pos: std::cell::Cell::new([0; 3]),
    })
}

/// 物件 `v` 的鍵都在 `allowed` 內。
fn keys_within(v: &Map<String, Value>, allowed: &[&str]) -> bool {
    v.keys().all(|k| allowed.contains(&k.as_str()))
}

/// JSON 數字(不含布林)→ `f64`(Python 端接受 `int` 與 `float`)。
fn number(v: &Value) -> Option<f64> {
    match v {
        Value::Number(n) => n.as_f64(),
        _ => None,
    }
}

/// `create` 的 `defaults`:`speed`、`pause_comma`、`pause_sentence`、`pause_paragraph` 的子集,值為數字;
/// 未給的鍵用 `DEFAULTS`(與 Python `validate` 補預設的結果相同)。格式不符回 `None`。
fn create_defaults(v: Option<&Value>) -> Option<Option<project::model::Defaults>> {
    let Some(v) = v else {
        return Some(None);
    };
    let obj = v.as_object()?;
    let mut d = project::model::Defaults::default();
    for (k, x) in obj {
        let x = number(x)?;
        match k.as_str() {
            "speed" => d.speed = x,
            "pause_comma" => d.pause_comma = x,
            "pause_sentence" => d.pause_sentence = x,
            "pause_paragraph" => d.pause_paragraph = x,
            _ => return None,
        }
    }
    Some(if obj.is_empty() { None } else { Some(d) })
}

/// 寫入 API 的錯誤 → 結果(同讀取類)。
fn write_error(e: &Error) -> Value {
    read_error(e)
}

fn dump_value(p: &Project) -> Value {
    match p.dump_bytes() {
        Ok(bytes) => match String::from_utf8(bytes) {
            Ok(dump) => compact_dump(&dump),
            Err(_) => Value::Null,
        },
        Err(e) => write_error(&e),
    }
}

fn saved_result(r: project::Result<project::write::Saved>) -> Value {
    match r {
        Ok(s) => json!({"value": s.version, "warnings": s.warnings}),
        Err(e) => write_error(&e),
    }
}

impl FsWork {
    /// `fs` 操作的 `remove`:相對 `root/` 的路徑,不跟隨連結刪除(目錄連同內容)。
    fn remove(&self, items: Option<&Value>) -> Result<(), Outcome> {
        let items = match items {
            None => return Ok(()),
            Some(Value::Array(items)) => items,
            Some(_) => return Err(type_error()),
        };
        for item in items {
            let path = fs_join(&self.root, &fs_rel(Some(item))?);
            let meta = std::fs::symlink_metadata(&path).map_err(|e| fs_setup_error(&e))?;
            let r = if meta.is_dir() && !meta.file_type().is_symlink() {
                std::fs::remove_dir_all(&path)
            } else {
                // Windows 上指向目錄的連結要以 remove_dir 刪除連結本身
                std::fs::remove_file(&path).or_else(|_| std::fs::remove_dir(&path))
            };
            r.map_err(|e| fs_setup_error(&e))?;
        }
        Ok(())
    }

    /// 帶內容的快照(`save_sequence` 的輸出):一般檔為字串(同字元連續 ≥ 65 改為 `{"parts"}`)或 `{"hex"}`。
    fn content_tree(&self) -> Result<Vec<Value>, Outcome> {
        let rows = self.snapshot().map_err(|e| fs_setup_error(&e))?;
        Ok(rows
            .into_iter()
            .map(|(rel, row, (kind, _, data))| match (kind.as_str(), data) {
                ("file", Some(bytes)) => {
                    let content = match String::from_utf8(bytes) {
                        Ok(s) => compact_dump(&s),
                        Err(e) => {
                            let hex: String =
                                e.as_bytes().iter().map(|b| format!("{b:02x}")).collect();
                            json!({ "hex": hex })
                        }
                    };
                    json!([rel, "file", content])
                }
                _ => row,
            })
            .collect())
    }
}

/// `update` 的 `change`;格式不符回 `None`。
struct Change {
    script: Option<String>,
    name: Option<String>,
    speed: Option<f64>,
    fail: bool,
    ret: Value,
}

fn parse_change(v: Option<&Value>) -> Option<Change> {
    let obj = v?.as_object()?;
    if !keys_within(obj, &["script", "name", "speed", "fail", "return"]) {
        return None;
    }
    Some(Change {
        script: match obj.get("script") {
            None => None,
            Some(t) => Some(text_value(t)?),
        },
        name: match obj.get("name") {
            None => None,
            Some(n) => Some(n.as_str()?.to_string()),
        },
        speed: match obj.get("speed") {
            None => None,
            Some(x) => Some(number(x)?),
        },
        fail: match obj.get("fail") {
            None => false,
            Some(b) => b.as_bool()?,
        },
        ret: obj.get("return").cloned().unwrap_or(Value::Null),
    })
}

/// 執行一個操作,回傳該步的結果;操作格式不符回 `Err(error type)`。
fn run_op(work: &FsWork, clock: &SeqClock, op: &Value) -> Result<Value, Outcome> {
    use project::write;
    let Some(op) = op.as_object() else {
        return Err(type_error());
    };
    let root = work.root.as_path();
    let kind = op
        .get("op")
        .and_then(Value::as_str)
        .ok_or_else(type_error)?;
    let only = |allowed: &[&str]| {
        if keys_within(op, allowed) {
            Ok(())
        } else {
            Err(type_error())
        }
    };
    Ok(match kind {
        "save" => {
            only(&["op", "project", "script"])?;
            let data = op
                .get("project")
                .filter(|v| v.is_object())
                .ok_or_else(type_error)?;
            let script = match op.get("script") {
                None => None,
                Some(t) => Some(text_value(t).ok_or_else(type_error)?),
            };
            match Project::from_dict(data) {
                Ok(mut p) => {
                    if let Some(s) = script {
                        p.script = s;
                    }
                    saved_result(write::save(root, &p, clock))
                }
                Err(e) => write_error(&e),
            }
        }
        "update" => {
            only(&["op", "name", "change"])?;
            let name = str_arg(op, "name")?;
            let change = parse_change(op.get("change")).ok_or_else(type_error)?;
            let r = write::update(root, name, clock, move |p| {
                if let Some(s) = change.script {
                    p.script = s;
                }
                if let Some(n) = change.name {
                    p.name = n;
                }
                if let Some(x) = change.speed {
                    p.defaults.speed = x;
                }
                if change.fail {
                    return Err(Error::invalid(CHANGE_FAILED));
                }
                Ok(change.ret)
            });
            match r {
                Ok(u) => json!({
                    "value": {"version": u.version, "extra": u.extra, "dump": dump_value(&u.project)},
                    "warnings": u.warnings,
                }),
                Err(e) => write_error(&e),
            }
        }
        "restore" => {
            only(&["op", "name", "vid"])?;
            let (name, vid) = (str_arg(op, "name")?, str_arg(op, "vid")?);
            saved_result(write::restore(root, name, vid, clock))
        }
        "create" => {
            only(&["op", "name", "script", "defaults"])?;
            create_step(root, op, clock)?
        }
        "load" => {
            only(&["op", "name"])?;
            loaded(project::read::load(root, str_arg(op, "name")?))
        }
        "load_version" => {
            only(&["op", "name", "vid"])?;
            let (name, vid) = (str_arg(op, "name")?, str_arg(op, "vid")?);
            loaded(project::read::load_version(root, name, vid))
        }
        "list_history" => {
            only(&["op", "name"])?;
            match project::read::list_history(root, str_arg(op, "name")?) {
                Ok(v) => json!({ "value": v }),
                Err(e) => read_error(&e),
            }
        }
        "fs" => {
            only(&["op", "add", "remove"])?;
            work.build(&work.root, op.get("add"))?;
            work.remove(op.get("remove"))?;
            json!({ "value": null })
        }
        _ => return Err(type_error()),
    })
}

/// `create` 操作(`save_sequence` 與 `project.create` 共用)。
fn create_step(root: &Path, op: &Map<String, Value>, clock: &SeqClock) -> Result<Value, Outcome> {
    let name = str_arg(op, "name")?;
    let script = match op.get("script") {
        None => String::new(),
        Some(t) => text_value(t).ok_or_else(type_error)?,
    };
    let defaults = create_defaults(op.get("defaults")).ok_or_else(type_error)?;
    Ok(
        match project::write::create(root, name, &script, defaults, clock) {
            Ok(p) => json!({"value": {"dump": dump_value(&p)}}),
            Err(e) => write_error(&e),
        },
    )
}

/// 建樹 → 依序執行 → 帶內容的快照;案例結束一律刪除工作目錄。
fn run_write_case(
    input: &Value,
    action: impl FnOnce(&FsWork, &SeqClock, &Map<String, Value>) -> Result<Value, Outcome>,
) -> Outcome {
    let Some(obj) = input.as_object() else {
        return type_error();
    };
    if !matches!(obj.get("tree"), Some(Value::Array(_))) {
        return type_error();
    }
    let Some(clock) = seq_clock(obj.get("clock")) else {
        return type_error();
    };
    let work = match FsWork::new() {
        Ok(w) => w,
        Err(o) => return o,
    };
    if let Err(o) = work
        .build(&work.root, obj.get("tree"))
        .and_then(|()| work.build(&work.outside, obj.get("outside")))
    {
        return o;
    }
    let result = match action(&work, &clock, obj) {
        Ok(v) => v,
        Err(o) => return o,
    };
    match work.content_tree() {
        Ok(tree) => {
            let mut out = result;
            if let Value::Object(m) = &mut out {
                m.insert("tree".to_string(), Value::Array(tree));
            }
            Outcome::Ok(out)
        }
        Err(o) => o,
    }
}

/// `project.save_sequence`。
pub fn project_save_sequence(input: &Value) -> Outcome {
    if let Some(obj) = input.as_object()
        && !keys_within(obj, &["tree", "outside", "clock", "ops"])
    {
        return type_error();
    }
    run_write_case(input, |work, clock, obj| {
        let ops = obj
            .get("ops")
            .and_then(Value::as_array)
            .filter(|a| !a.is_empty())
            .ok_or_else(type_error)?;
        let mut steps = Vec::with_capacity(ops.len());
        for op in ops {
            steps.push(run_op(work, clock, op)?);
        }
        Ok(json!({ "steps": steps }))
    })
}

/// `project.create`。
pub fn project_create(input: &Value) -> Outcome {
    if let Some(obj) = input.as_object()
        && !keys_within(
            obj,
            &["tree", "outside", "clock", "name", "script", "defaults"],
        )
    {
        return type_error();
    }
    run_write_case(input, |work, clock, obj| {
        Ok(json!({ "result": create_step(&work.root, obj, clock)? }))
    })
}

// ---------- T7:回收與清理(合成檔案樹) ----------
//
// | 單元 | 輸入 | 呼叫 | 輸出 |
// |------|------|------|------|
// | `project.trash` | `{"tree", "outside"?, "clock", "name", "confirm"}`(`clock` 同 T6) | `cleanup::trash(root, name, confirm == true, clock)`(`confirm` 只有 JSON `true` 為真,與 Python `confirm is not True` 相同) | `{"result": {"value": 回收名稱} 或拒絕, "tree": 帶內容的樹}` |
// | `project.startup_cleanup` | `{"tree", "outside"?, "now_us"}`(UNIX 紀元起微秒,0~[`NOW_MAX_US`] 的整數) | `cleanup::startup_cleanup(root, UNIX_EPOCH + now_us 微秒)` | `{"result": {"value": {"trash_removed", "tmp_cleared", "warnings"}} 或拒絕, "tree"}` |
// | `project.unlink_in` | `{"tree", "outside"?, "name", "sub": "audio" / "assets" / "tmp", "filename"}` | `cleanup::unlink_in` | `{"result": {"value": null} 或拒絕, "tree"}` |
// | `project.check_quota` | `{"tree", "outside"?, "name", "incoming": 0~2^64-1 的整數}` | `cleanup::check_quota` | `{"result", "tree", "changed"}`(同 T4 讀取類) |
//
// 工作目錄同 T4(`canonicalize`、案例結束即刪除);拒絕時 `{"class", "errors"}`(`os_error` 只有類別)。格式不符一律
// `error type`(轉接器同一規則)。

/// `now_us` 的上限(2099-12-31T23:59:59.999999Z)。
pub const NOW_MAX_US: u64 = 4_102_444_799_999_999;

fn null_result(r: project::Result<()>) -> Value {
    match r {
        Ok(()) => json!({ "value": null }),
        Err(e) => write_error(&e),
    }
}

/// 建樹 → 呼叫 → 帶內容的快照(`{"result", "tree"}`);案例結束一律刪除工作目錄。
fn run_tree_case(
    input: &Value,
    allowed: &[&str],
    action: impl FnOnce(&Path, &Map<String, Value>) -> Result<Value, Outcome>,
) -> Outcome {
    let Some(obj) = input.as_object() else {
        return type_error();
    };
    if !keys_within(obj, allowed) || !matches!(obj.get("tree"), Some(Value::Array(_))) {
        return type_error();
    }
    let work = match FsWork::new() {
        Ok(w) => w,
        Err(o) => return o,
    };
    if let Err(o) = work
        .build(&work.root, obj.get("tree"))
        .and_then(|()| work.build(&work.outside, obj.get("outside")))
    {
        return o;
    }
    let result = match action(&work.root, obj) {
        Ok(v) => v,
        Err(o) => return o,
    };
    match work.content_tree() {
        Ok(tree) => Outcome::Ok(json!({"result": result, "tree": tree})),
        Err(o) => o,
    }
}

/// `project.trash`。
pub fn project_trash(input: &Value) -> Outcome {
    if let Some(obj) = input.as_object()
        && !keys_within(obj, &["tree", "outside", "clock", "name", "confirm"])
    {
        return type_error();
    }
    run_write_case(input, |work, clock, obj| {
        let name = str_arg(obj, "name")?;
        let confirm = obj.get("confirm").ok_or_else(type_error)?;
        let r = project::cleanup::trash(&work.root, name, *confirm == Value::Bool(true), clock);
        Ok(json!({"result": match r {
            Ok(dest) => json!({ "value": dest }),
            Err(e) => write_error(&e),
        }}))
    })
}

/// `project.startup_cleanup`。
pub fn project_startup_cleanup(input: &Value) -> Outcome {
    run_tree_case(input, &["tree", "outside", "now_us"], |root, obj| {
        let us = obj
            .get("now_us")
            .and_then(Value::as_u64)
            .filter(|n| *n <= NOW_MAX_US)
            .ok_or_else(type_error)?;
        let now = UNIX_EPOCH + std::time::Duration::from_micros(us);
        Ok(match project::cleanup::startup_cleanup(root, now) {
            Ok(c) => json!({"value": {
                "trash_removed": c.trash_removed,
                "tmp_cleared": c.tmp_cleared,
                "warnings": c.warnings,
            }}),
            Err(e) => write_error(&e),
        })
    })
}

/// `project.unlink_in`。
pub fn project_unlink_in(input: &Value) -> Outcome {
    use project::read::Subdir;
    run_tree_case(
        input,
        &["tree", "outside", "name", "sub", "filename"],
        |root, obj| {
            let (name, filename) = (str_arg(obj, "name")?, str_arg(obj, "filename")?);
            let sub = match obj.get("sub").and_then(Value::as_str) {
                Some("audio") => Subdir::Audio,
                Some("assets") => Subdir::Assets,
                Some("tmp") => Subdir::Tmp,
                _ => return Err(type_error()),
            };
            Ok(null_result(project::cleanup::unlink_in(
                root, name, sub, filename,
            )))
        },
    )
}

/// `project.check_quota`。
pub fn project_check_quota(input: &Value) -> Outcome {
    if let Some(obj) = input.as_object()
        && !keys_within(obj, &["tree", "outside", "name", "incoming"])
    {
        return type_error();
    }
    run_fs_case(input, |root, obj| {
        let name = str_arg(obj, "name")?;
        let incoming = obj
            .get("incoming")
            .and_then(Value::as_u64)
            .ok_or_else(type_error)?;
        Ok(null_result(project::cleanup::check_quota(
            root, name, incoming,
        )))
    })
}

#[cfg(test)]
mod tests {
    //! L1:輸入格式與結果轉換。
    use super::*;

    #[test]
    fn strip_verbatim_removes_only_local_verbatim_prefixes() {
        for (input, want) in [
            (r"\\?\C:\w\root\a", r"C:\w\root\a"),
            (r"\??\C:\w\root\a", r"C:\w\root\a"),
            (r"C:\w\root\a", r"C:\w\root\a"),
            (r"\\?\UNC\srv\share\a", r"\\?\UNC\srv\share\a"),
            ("/tmp/w/root/a", "/tmp/w/root/a"),
        ] {
            assert_eq!(
                strip_verbatim(Path::new(input)),
                PathBuf::from(want),
                "{input}"
            );
        }
    }

    #[test]
    fn number_units_reject_malformed_input_as_type_error() {
        for input in [
            json!(1),
            json!({}),
            json!({"where": "x"}),
            json!({"v": 1, "where": 5}),
        ] {
            assert_eq!(project_normalize_speed(&input), type_error(), "{input}");
            assert_eq!(project_normalize_pause(&input), type_error(), "{input}");
        }
    }

    #[test]
    fn pitch_unit_requires_points_and_string_where() {
        for input in [
            json!(null),
            json!({"points": []}),
            json!({"points": [], "where": 1}),
            json!({"where": "w"}),
        ] {
            assert_eq!(project_check_pitch_points(&input), type_error(), "{input}");
        }
    }

    /// DIR-5 一次修正(M-5 第 3 點):fixture 的相對路徑不得含冒號(Windows 上 `C:` 會讓 `join` 換根)。
    #[test]
    fn fs_rel_rejects_colon_segments() {
        for bad in ["a/C:", "C:", "C:/a", "a:b", "a/b:c/d", ":"] {
            assert_eq!(fs_rel(Some(&json!(bad))), Err(type_error()), "{bad}");
        }
        assert_eq!(
            fs_rel(Some(&json!("projects/a b/project.json"))),
            Ok(vec![
                "projects".to_string(),
                "a b".to_string(),
                "project.json".to_string()
            ])
        );
    }

    #[test]
    fn validate_text_input_forms() {
        for input in [
            json!(1),
            json!(null),
            json!({"hex": "0"}),
            json!({"hex": "zz"}),
            json!({"hex": "00", "x": 1}),
            json!({"text": "{}"}),
            // DIR-5 一次修正(M-5 第 1 點):`{"hex"}` 只收成對的十六進位數字,與轉接器同規則
            json!({"hex": "+a"}),
            json!({"hex": "0 a"}),
            json!({"hex": "0g"}),
            json!({"hex": "0a 0b"}),
            json!({"hex": " 0a0b "}),
            json!({"hex": "-1"}),
        ] {
            assert_eq!(project_validate_text(&input), type_error(), "{input}");
        }
        assert_eq!(
            project_validate_text(&json!("[]")),
            Outcome::Ok(json!({"class": "project_error", "errors": ["專案檔必須是 JSON 物件"]}))
        );
        assert_eq!(
            project_validate_text(&json!({"hex": "ff"})),
            Outcome::Ok(json!({"class": "project_error", "errors": ["專案檔內容損壞,無法讀取"]}))
        );
    }

    #[test]
    fn parts_input_valid_and_invalid() {
        assert_eq!(
            parts_text(&json!(["ab", {"repeat": "字x", "count": 2}, ""])),
            Some("ab字x字x".to_string())
        );
        assert_eq!(
            parts_text(&json!([{"repeat": "a", "count": REPEAT_MAX}])).map(|s| s.len()),
            Some(5_242_881)
        );
        for bad in [
            json!([]),
            json!("x"),
            json!([1]),
            json!([null]),
            json!([{"repeat": "a"}]),
            json!([{"repeat": "a", "count": 1, "x": 1}]),
            json!([{"repeat": "", "count": 1}]),
            json!([{"repeat": 1, "count": 1}]),
            json!([{"repeat": "a", "count": 0}]),
            json!([{"repeat": "a", "count": -1}]),
            json!([{"repeat": "a", "count": 1.0}]),
            json!([{"repeat": "a", "count": true}]),
            json!([{"repeat": "a", "count": REPEAT_MAX + 1}]),
        ] {
            assert_eq!(parts_text(&bad), None, "{bad}");
            assert_eq!(project_validate_text(&json!({"parts": bad})), type_error());
        }
        assert_eq!(
            project_validate_text(&json!({"parts": [], "hex": ""})),
            type_error()
        );
        // parts 與等價的字串輸入結果相同
        let text = format!(
            r#"{{"schema_version": 1, "name": "v1", "script": "{}"}}"#,
            "b".repeat(20)
        );
        assert_eq!(
            project_validate_text(
                &json!({"parts": [r#"{"schema_version": 1, "name": "v1", "script": ""#, {"repeat": "b", "count": 20}, r#""}"#]})
            ),
            project_validate_text(&json!(text))
        );
    }

    #[test]
    fn compact_dump_threshold_and_reversibility() {
        let under = format!("x{}y", "a".repeat(RUN_MIN - 1));
        assert_eq!(compact_dump(&under), json!(under));
        let at = format!("x{}y\n", "a".repeat(RUN_MIN));
        let c = compact_dump(&at);
        assert_eq!(
            c,
            json!({"parts": ["x", {"repeat": "a", "count": RUN_MIN}, "y\n"]})
        );
        assert_eq!(parts_text(&c["parts"]), Some(at));
        // 多段、非 ASCII、開頭與結尾就是連續段
        let multi = format!(
            "{}中{}{}",
            "字".repeat(1500),
            " ".repeat(RUN_MIN - 1),
            "z".repeat(RUN_MIN + 7)
        );
        let c = compact_dump(&multi);
        assert_eq!(c["parts"].as_array().map(Vec::len), Some(3));
        assert_eq!(parts_text(&c["parts"]), Some(multi.clone()));
        assert_eq!(compact_dump(&multi), c, "確定性");
        assert_eq!(compact_dump(""), json!(""));
        // 實際的 validate_text:script 64 個字元照舊為字串、65 個改為 parts
        for (n, compact) in [(RUN_MIN - 1, false), (RUN_MIN, true)] {
            let input = json!({"parts": [r#"{"schema_version": 2, "name": "x", "script": ""#, {"repeat": "a", "count": n}, r#""}"#]});
            let Outcome::Ok(v) = project_validate_text(&input) else {
                panic!("預期 ok");
            };
            assert_eq!(v["dump"].is_object(), compact, "{n}");
            let full = match &v["dump"] {
                Value::String(s) => s.clone(),
                other => parts_text(&other["parts"]).expect("可展開"),
            };
            assert!(full.contains(&format!("\"script\": \"{}\",", "a".repeat(n))));
        }
    }

    #[test]
    fn text_units_accept_parts_and_compact_long_runs() {
        // 門檻 64 / 65:64 個連續照舊為字串、65 個改為 parts,展開即得原字串
        let s64 = "字".repeat(RUN_MIN - 1);
        let s65 = "字".repeat(RUN_MIN);
        assert_eq!(compact_strings(json!([s64.clone()])), json!([s64]));
        let c = compact_strings(json!({"a": [s65.clone()], "n": 1, "b": true}));
        assert_eq!(
            c,
            json!({"a": [{"parts": [{"repeat": "字", "count": 65}]}], "n": 1, "b": true})
        );
        assert_eq!(parts_text(&c["a"][0]["parts"]), Some(s65.clone()));
        // 文字欄位:字串或 {"parts"};其他(含多餘的鍵、不合格的片段)為 None
        assert_eq!(text_value(&json!("x")), Some("x".to_string()));
        assert_eq!(
            text_value(&json!({"parts": ["a", {"repeat": "b", "count": 2}]})),
            Some("abb".to_string())
        );
        for bad in [
            json!(1),
            json!(null),
            json!({"parts": []}),
            json!({"parts": [{"repeat": "", "count": 1}]}),
            json!({"parts": ["a"], "x": 1}),
            json!({"text": "a"}),
        ] {
            assert_eq!(text_value(&bad), None, "{bad}");
        }
        let parts = json!({"parts": [{"repeat": "[", "count": 70}]});
        assert_eq!(
            project_escape_text(&parts),
            Outcome::Ok(json!({"value": {"parts": [{"repeat": "［", "count": 70}]}}))
        );
        assert_eq!(project_escape_text(&json!({"parts": []})), type_error());
        // 片段類:segment.text 可為 parts(驗證前展開);不合格為 error type
        let seg = |text: Value| json!({"segment": {"id": "0123456789abcdef", "text": text}});
        let long = json!({"parts": [{"repeat": "字", "count": 499}, "。"]});
        let Outcome::Ok(v) = project_tts_text(&seg(long)) else {
            panic!("預期 ok");
        };
        assert_eq!(
            v,
            json!({"value": {"parts": [{"repeat": "字", "count": 499}, "。"]}})
        );
        assert_eq!(project_tts_text(&seg(json!({"parts": [1]}))), type_error());
        assert_eq!(project_tts_text(&seg(json!({"x": "a"}))), type_error());
        assert_eq!(
            project_tts_text(&seg(json!({"parts": ["好"]}))),
            project_tts_text(&seg(json!("好")))
        );
        // shift_marks 的 old / new 與 split_segments 的 text 同樣可為 parts
        let shift = json!({"segment": {"id": "0123456789abcdef", "text": "好"},
                           "old": {"parts": [{"repeat": "a", "count": 3}]}, "new": "aaab"});
        assert_eq!(
            project_shift_marks(&shift),
            Outcome::Ok(json!({"value": {"fusions": [], "fusion_off": [], "cleared": 0}}))
        );
        let shift_bad = json!({"segment": {"id": "0123456789abcdef", "text": "好"}, "old": {"parts": []}, "new": ""});
        assert_eq!(project_shift_marks(&shift_bad), type_error());
        let Outcome::Ok(v) =
            project_split_segments(&json!({"text": {"parts": [{"repeat": "字", "count": 500}]}}))
        else {
            panic!("預期 ok");
        };
        assert_eq!(
            v["value"][0]["text"],
            json!({"parts": [{"repeat": "字", "count": 500}]})
        );
        assert_eq!(v["value"][0]["end"], json!(500));
    }

    #[test]
    fn write_units_reject_malformed_input_as_type_error() {
        let clock =
            json!({"now": [1_793_102_400_000i64], "rand4": ["abcd"], "hex8": ["0000000000000001"]});
        let ok_ops = json!([{"op": "list_history", "name": "p"}]);
        let with = |k: &str, v: Value| {
            let mut c = clock.clone();
            c[k] = v;
            json!({"tree": [], "clock": c, "ops": ok_ops})
        };
        for input in [
            json!({"tree": [], "ops": ok_ops}),
            with("now", json!([])),
            with("now", json!([NOW_MAX_MS + 1])),
            with("now", json!([-1])),
            with("now", json!([true])),
            with("now", json!([1.5])),
            with("rand4", json!(["ABCD"])),
            with("rand4", json!(["abc"])),
            with("hex8", json!(["0"])),
            with("x", json!(1)),
            json!({"tree": [], "clock": clock, "ops": []}),
            json!({"tree": [], "clock": clock, "ops": [{"op": "nope"}]}),
            json!({"tree": [], "clock": clock, "ops": [{"op": "save", "project": [1]}]}),
            json!({"tree": [], "clock": clock, "ops": [{"op": "save", "project": {}, "x": 1}]}),
            json!({"tree": [], "clock": clock, "ops": [{"op": "update", "name": "p", "change": {"x": 1}}]}),
            json!({"tree": [], "clock": clock, "ops": [{"op": "update", "name": "p", "change": {"speed": true}}]}),
            json!({"tree": [], "clock": clock, "ops": ok_ops, "extra": 1}),
        ] {
            assert_eq!(project_save_sequence(&input), type_error(), "{input}");
        }
        for input in [
            json!({"tree": [], "clock": clock, "name": "p", "defaults": {"x": 1}}),
            json!({"tree": [], "clock": clock, "name": 1}),
            json!({"tree": [], "clock": clock, "name": "p", "defaults": {"speed": "1"}}),
        ] {
            assert_eq!(project_create(&input), type_error(), "{input}");
        }
        assert_eq!(
            project_save_sequence(&json!({"tree": [], "clock": clock, "ops": ok_ops})),
            Outcome::Ok(
                json!({"steps": [{"value": []}], "tree": [["outside", "dir", null], ["root", "dir", null]]})
            )
        );
    }

    #[test]
    fn seq_clock_repeats_the_last_item() {
        use project::ids::Clock;
        let c = seq_clock(Some(&json!({"now": [1, 2], "rand4": ["aaaa"], "hex8": ["0000000000000001", "0000000000000002"]})))
            .expect("合格");
        assert_eq!([c.now_ms(), c.now_ms(), c.now_ms()], [1, 2, 2]);
        assert_eq!([c.rand4(), c.rand4()], ["aaaa", "aaaa"]);
        assert_eq!(c.token_hex8(), "0000000000000001");
        assert_eq!(c.token_hex8(), "0000000000000002");
        assert_eq!(c.token_hex8(), "0000000000000002");
    }

    #[test]
    fn errors_are_reported_inside_ok() {
        assert_eq!(
            project_normalize_speed(&json!({"v": "x"})),
            Outcome::Ok(json!({"class": "project_error", "errors": ["語速必須是數字"]}))
        );
        assert_eq!(
            project_normalize_pause(&json!({"v": -0.01})),
            Outcome::Ok(json!({"value": -0.0, "repr": "-0.0"}))
        );
    }
}
