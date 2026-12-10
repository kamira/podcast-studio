//! 更新時間的顯示格式(CHG-20261207-04 T4、代決 10):本地時間 `MM/DD HH:MM`,與網頁版 `fmtDate` 相同。

use std::time::SystemTime;

use jiff::Timestamp;
use jiff::tz::TimeZone;

/// 以這台電腦的時區顯示;找不到時區設定時為 UTC(`jiff` 的規則)。
pub fn local(time: SystemTime) -> Option<String> {
    in_zone(time, TimeZone::system())
}

/// 以指定的時區顯示。超出 `jiff` 能表示的範圍(西元前 9999 年到西元 9999 年)時沒有文字。
pub fn in_zone(time: SystemTime, zone: TimeZone) -> Option<String> {
    let time = Timestamp::try_from(time).ok()?.to_zoned_datetime(zone);
    Some(time.strftime("%m/%d %H:%M").to_string())
}
