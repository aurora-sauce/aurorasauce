// 📌 date / datetime / timedelta（Pythonのdatetime相当）
use crate::*;
use std::cmp::Ordering;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::{SystemTime, UNIX_EPOCH};

// 💡 日時は年月日時分秒マイクロ秒で保持する（tzなしが基本）
#[derive(Clone, Debug, PartialEq)]
pub struct DateTimeData {
    pub year: i64,
    pub month: i64,
    pub day: i64,
    pub hour: i64,
    pub minute: i64,
    pub second: i64,
    pub microsecond: i64,
    pub date_only: bool,
    pub time_only: bool,
    pub tz_offset_minutes: Option<i64>,
}
#[derive(Clone, Debug)]
pub struct DeltaData {
    pub micros: BigInt,
}
impl Default for DateTimeData {
    fn default() -> Self {
        DateTimeData {
            year: 1,
            month: 1,
            day: 1,
            hour: 0,
            minute: 0,
            second: 0,
            microsecond: 0,
            date_only: false,
            time_only: false,
            tz_offset_minutes: None,
        }
    }
}
pub fn datetime_value(d: DateTimeData) -> Value {
    Value::DateTime(Rc::new(d))
}
pub fn delta_value(micros: BigInt) -> Value {
    Value::Delta(Rc::new(DeltaData { micros }))
}

pub fn py_is_leap(year: i64) -> bool {
    year % 4 == 0 && (year % 100 != 0 || year % 400 == 0)
}
pub fn py_days_in_month(year: i64, month: i64) -> i64 {
    match month {
        2 => {
            if py_is_leap(year) {
                29
            } else {
                28
            }
        }
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}
// 💡 西暦1年1月1日からの日数（0始まり、Howard Hinnantの算法）
pub fn py_days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let mut yy = y;
    if m <= 2 {
        yy -= 1;
    }
    let era = yy.div_euclid(400);
    let yoe = yy - era * 400;
    let mp = if m > 2 { m - 3 } else { m + 9 };
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468 + 719162
}
pub fn py_civil_from_days(z0: i64) -> (i64, i64, i64) {
    let z = z0 + 719468 - 719162;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let mut yy = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let dd = doy - (153 * mp + 2) / 5 + 1;
    let mm = if mp < 10 { mp + 3 } else { mp - 9 };
    if mm <= 2 {
        yy += 1;
    }
    (yy, mm, dd)
}
pub fn py_make_date(year: i64, month: i64, day: i64) -> DateTimeData {
    if !(1..=9999).contains(&year) {
        py_raise("ValueError", &format!("year {} is out of range", year));
    }
    if !(1..=12).contains(&month) {
        py_raise("ValueError", "month must be in 1..12");
    }
    if day < 1 || day > py_days_in_month(year, month) {
        py_raise("ValueError", "day is out of range for month");
    }
    DateTimeData {
        year,
        month,
        day,
        date_only: true,
        ..Default::default()
    }
}
pub fn py_make_datetime(
    year: i64,
    month: i64,
    day: i64,
    hour: i64,
    minute: i64,
    second: i64,
    micro: i64,
) -> DateTimeData {
    let mut d = py_make_date(year, month, day);
    if !(0..=23).contains(&hour) {
        py_raise("ValueError", "hour must be in 0..23");
    }
    if !(0..=59).contains(&minute) {
        py_raise("ValueError", "minute must be in 0..59");
    }
    if !(0..=59).contains(&second) {
        py_raise("ValueError", "second must be in 0..59");
    }
    if !(0..=999999).contains(&micro) {
        py_raise("ValueError", "microsecond must be in 0..999999");
    }
    d.date_only = false;
    d.hour = hour;
    d.minute = minute;
    d.second = second;
    d.microsecond = micro;
    d
}
pub fn py_make_time(hour: i64, minute: i64, second: i64, micro: i64) -> DateTimeData {
    if !(0..=23).contains(&hour) {
        py_raise("ValueError", "hour must be in 0..23");
    }
    if !(0..=59).contains(&minute) {
        py_raise("ValueError", "minute must be in 0..59");
    }
    if !(0..=59).contains(&second) {
        py_raise("ValueError", "second must be in 0..59");
    }
    if !(0..=999999).contains(&micro) {
        py_raise("ValueError", "microsecond must be in 0..999999");
    }
    DateTimeData {
        hour,
        minute,
        second,
        microsecond: micro,
        time_only: true,
        ..Default::default()
    }
}
pub fn datetime_ordinal(d: &DateTimeData) -> i64 {
    py_days_from_civil(d.year, d.month, d.day) + 1
}
pub fn datetime_weekday(d: &DateTimeData) -> i64 {
    // 💡 0001-01-01は月曜
    py_days_from_civil(d.year, d.month, d.day).rem_euclid(7)
}
pub fn datetime_total_micros(d: &DateTimeData) -> BigInt {
    let days = py_days_from_civil(d.year, d.month, d.day);
    let secs = days * 86400 + d.hour * 3600 + d.minute * 60 + d.second;
    BigInt::from_i64(secs)
        .mul(&BigInt::from_i64(1000000))
        .add(&BigInt::from_i64(d.microsecond))
}
pub fn py_datetime_from_micros(micros: &BigInt, date_only: bool) -> DateTimeData {
    let day_micros = BigInt::from_i64(86400 * 1000000);
    let (q, r) = micros.floor_divmod(&day_micros);
    let q = q
        .to_i64()
        .unwrap_or_else(|| py_raise("OverflowError", "date value out of range"));
    let (y, m, dd) = py_civil_from_days(q);
    if !(1..=9999).contains(&y) {
        py_raise("OverflowError", "date value out of range");
    }
    let rem = r.to_i64().unwrap_or(0);
    DateTimeData {
        year: y,
        month: m,
        day: dd,
        hour: rem / 3600000000,
        minute: (rem % 3600000000) / 60000000,
        second: (rem % 60000000) / 1000000,
        microsecond: rem % 1000000,
        date_only,
        time_only: false,
        tz_offset_minutes: None,
    }
}
fn tz_suffix(d: &DateTimeData) -> String {
    match d.tz_offset_minutes {
        None => String::new(),
        Some(off) => {
            let sign = if off < 0 { "-" } else { "+" };
            let a = off.abs();
            format!("{}{:02}:{:02}", sign, a / 60, a % 60)
        }
    }
}
pub fn datetime_to_string(d: &DateTimeData) -> String {
    if d.time_only {
        let mut s = format!("{:02}:{:02}:{:02}", d.hour, d.minute, d.second);
        if d.microsecond != 0 {
            s += &format!(".{:06}", d.microsecond);
        }
        return s + &tz_suffix(d);
    }
    let mut s = format!("{:04}-{:02}-{:02}", d.year, d.month, d.day);
    if d.date_only {
        return s;
    }
    s += &format!(" {:02}:{:02}:{:02}", d.hour, d.minute, d.second);
    if d.microsecond != 0 {
        s += &format!(".{:06}", d.microsecond);
    }
    s + &tz_suffix(d)
}
pub fn datetime_isoformat(d: &DateTimeData) -> String {
    if d.date_only || d.time_only {
        return datetime_to_string(d);
    }
    let mut s = format!(
        "{:04}-{:02}-{:02}T{:02}:{:02}:{:02}",
        d.year, d.month, d.day, d.hour, d.minute, d.second
    );
    if d.microsecond != 0 {
        s += &format!(".{:06}", d.microsecond);
    }
    s + &tz_suffix(d)
}
pub fn datetime_repr(d: &DateTimeData) -> String {
    if d.time_only {
        if d.microsecond != 0 {
            return format!(
                "datetime.time({}, {}, {}, {})",
                d.hour, d.minute, d.second, d.microsecond
            );
        }
        return format!("datetime.time({}, {}, {})", d.hour, d.minute, d.second);
    }
    if d.date_only {
        return format!("datetime.date({}, {}, {})", d.year, d.month, d.day);
    }
    if d.microsecond != 0 {
        return format!(
            "datetime.datetime({}, {}, {}, {}, {}, {}, {})",
            d.year, d.month, d.day, d.hour, d.minute, d.second, d.microsecond
        );
    }
    format!(
        "datetime.datetime({}, {}, {}, {}, {}, {})",
        d.year, d.month, d.day, d.hour, d.minute, d.second
    )
}
// 💡 timedeltaの比較（-1/0/1）
pub fn delta_cmp(a: &DeltaData, b: &DeltaData) -> i32 {
    match a.micros.cmp_big(&b.micros) {
        Ordering::Less => -1,
        Ordering::Equal => 0,
        Ordering::Greater => 1,
    }
}
// 💡 date/datetimeの比較（-1/0/1）
pub fn datetime_cmp(a: &DateTimeData, b: &DateTimeData) -> i32 {
    match datetime_compare(a, b) {
        Ordering::Less => -1,
        Ordering::Equal => 0,
        Ordering::Greater => 1,
    }
}
// 💡 date（日付のみ）かどうか
pub fn datetime_is_date_only(d: &DateTimeData) -> bool {
    d.date_only
}
// 💡 time（時刻のみ）かどうか
pub fn datetime_is_time_only(d: &DateTimeData) -> bool {
    d.time_only
}
// 💡 timedeltaのマイクロ秒文字列（ハッシュ・キー用）
pub fn delta_micros_string(d: &DeltaData) -> String {
    d.micros.to_string()
}
// 💡 符号反転したtimedelta値（単項マイナス用）
pub fn delta_negated(d: &DeltaData) -> Value {
    delta_value(d.micros.neg())
}
pub fn datetime_equal(a: &DateTimeData, b: &DateTimeData) -> bool {
    if a.date_only != b.date_only || a.time_only != b.time_only {
        return false;
    }
    if a.time_only {
        return (a.hour, a.minute, a.second, a.microsecond)
            == (b.hour, b.minute, b.second, b.microsecond)
            && a.tz_offset_minutes == b.tz_offset_minutes;
    }
    datetime_total_micros(a).cmp_big(&datetime_total_micros(b)) == Ordering::Equal
        && a.tz_offset_minutes == b.tz_offset_minutes
}
pub fn datetime_compare(a: &DateTimeData, b: &DateTimeData) -> Ordering {
    if a.time_only != b.time_only || (a.date_only != b.date_only && !a.time_only) {
        py_raise(
            "TypeError",
            "can't compare datetime.datetime to datetime.date",
        );
    }
    if a.time_only {
        return (a.hour, a.minute, a.second, a.microsecond).cmp(&(
            b.hour,
            b.minute,
            b.second,
            b.microsecond,
        ));
    }
    let mut x = datetime_total_micros(a);
    let mut y = datetime_total_micros(b);
    match (a.tz_offset_minutes, b.tz_offset_minutes) {
        (Some(oa), Some(ob)) => {
            x = x.sub(&BigInt::from_i64(oa * 60000000));
            y = y.sub(&BigInt::from_i64(ob * 60000000));
        }
        (None, None) => {}
        _ => py_raise(
            "TypeError",
            "can't compare offset-naive and offset-aware datetimes",
        ),
    }
    x.cmp_big(&y)
}
pub fn datetime_isocalendar(d: &DateTimeData) -> (i64, i64, i64) {
    let ordinal = py_days_from_civil(d.year, d.month, d.day);
    let weekday = datetime_weekday(d);
    let thursday = ordinal + (3 - weekday);
    let (iso_year, _, _) = py_civil_from_days(thursday);
    let jan1 = py_days_from_civil(iso_year, 1, 1);
    let jan1_weekday = jan1.rem_euclid(7);
    let first_thursday = jan1 + (3 - jan1_weekday).rem_euclid(7);
    let week = (thursday - first_thursday) / 7 + 1;
    (iso_year, week, weekday + 1)
}
pub fn py_date_from_iso_calendar(year: i64, week: i64, weekday: i64) -> DateTimeData {
    if !(1..=7).contains(&weekday) {
        py_raise("ValueError", "ISO weekday must be in 1..7");
    }
    let jan4 = py_days_from_civil(year, 1, 4);
    let week1_monday = jan4 - jan4.rem_euclid(7);
    let ordinal = week1_monday + (week - 1) * 7 + weekday - 1;
    let (y, m, dd) = py_civil_from_days(ordinal);
    let result = py_make_date(y, m, dd);
    let (iso_year, iso_week, _) = datetime_isocalendar(&result);
    if iso_year != year || iso_week != week {
        py_raise(
            "ValueError",
            &format!(
                "Invalid ISO calendar date: {}-W{:02}-{}",
                year, week, weekday
            ),
        );
    }
    result
}
pub const PY_WEEKDAY_NAMES: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];
pub const PY_MONTH_NAMES: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
pub fn datetime_strftime(d: &DateTimeData, format: &str) -> String {
    let chars: Vec<char> = format.chars().collect();
    let mut out = String::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] != '%' || i + 1 >= chars.len() {
            out.push(chars[i]);
            i += 1;
            continue;
        }
        i += 1;
        let mut pad: Option<char> = None;
        if matches!(chars[i], '-' | '_' | '0') {
            pad = Some(chars[i]);
            i += 1;
            if i >= chars.len() {
                out.push('%');
                break;
            }
        }
        let num = |v: i64, width: usize| -> String {
            if pad == Some('-') {
                return v.to_string();
            }
            let fill = if pad == Some('_') { ' ' } else { '0' };
            let s = v.to_string();
            if s.len() >= width {
                s
            } else {
                format!("{}{}", fill.to_string().repeat(width - s.len()), s)
            }
        };
        let weekday = datetime_weekday(d);
        let yday =
            py_days_from_civil(d.year, d.month, d.day) - py_days_from_civil(d.year, 1, 1) + 1;
        let (iso_year, iso_week, iso_weekday) = datetime_isocalendar(d);
        let hour12 = if d.hour % 12 == 0 { 12 } else { d.hour % 12 };
        match chars[i] {
            '%' => out.push('%'),
            'Y' => out.push_str(&num(d.year, 4)),
            'y' => out.push_str(&num(d.year % 100, 2)),
            'm' => out.push_str(&num(d.month, 2)),
            'd' => out.push_str(&num(d.day, 2)),
            'e' => out.push_str(&format!("{:2}", d.day)),
            'H' => out.push_str(&num(d.hour, 2)),
            'I' => out.push_str(&num(hour12, 2)),
            'M' => out.push_str(&num(d.minute, 2)),
            'S' => out.push_str(&num(d.second, 2)),
            'f' => out.push_str(&format!("{:06}", d.microsecond)),
            'p' => out.push_str(if d.hour < 12 { "AM" } else { "PM" }),
            'A' => out.push_str(PY_WEEKDAY_NAMES[weekday as usize]),
            'a' => out.push_str(&PY_WEEKDAY_NAMES[weekday as usize][..3]),
            'B' => out.push_str(PY_MONTH_NAMES[(d.month - 1) as usize]),
            'b' | 'h' => out.push_str(&PY_MONTH_NAMES[(d.month - 1) as usize][..3]),
            'j' => out.push_str(&num(yday, 3)),
            'U' => out.push_str(&num((yday + 6 - (weekday + 1) % 7) / 7, 2)),
            'W' => out.push_str(&num((yday + 6 - weekday) / 7, 2)),
            'V' => out.push_str(&num(iso_week, 2)),
            'G' => out.push_str(&num(iso_year, 4)),
            'g' => out.push_str(&num(iso_year % 100, 2)),
            'u' => out.push_str(&num(iso_weekday, 1)),
            'w' => out.push_str(&num((weekday + 1) % 7, 1)),
            'z' => {
                if let Some(off) = d.tz_offset_minutes {
                    let sign = if off < 0 { "-" } else { "+" };
                    out.push_str(&format!(
                        "{}{:02}{:02}",
                        sign,
                        off.abs() / 60,
                        off.abs() % 60
                    ));
                }
            }
            'Z' => {}
            'c' => out.push_str(&datetime_strftime(d, "%a %b %e %H:%M:%S %Y")),
            'x' => out.push_str(&datetime_strftime(d, "%m/%d/%y")),
            'X' => out.push_str(&datetime_strftime(d, "%H:%M:%S")),
            c => {
                out.push('%');
                out.push(c);
            }
        }
        i += 1;
    }
    out
}
// 💡 strptime（主要な指示子）
pub fn py_strptime(s: &str, format: &str) -> DateTimeData {
    let sc: Vec<char> = s.chars().collect();
    let fc: Vec<char> = format.chars().collect();
    let (mut si, mut fi) = (0usize, 0usize);
    let (mut year, mut month, mut day) = (1900i64, 1i64, 1i64);
    let (mut hour, mut minute, mut second, mut micro) = (0i64, 0i64, 0i64, 0i64);
    let mut pm: Option<bool> = None;
    let read_num = |sc: &[char], si: &mut usize, max: usize| -> i64 {
        let mut v = 0i64;
        let mut n = 0;
        while *si < sc.len() && sc[*si].is_ascii_digit() && n < max {
            v = v * 10 + (sc[*si] as i64 - '0' as i64);
            *si += 1;
            n += 1;
        }
        v
    };
    while fi < fc.len() {
        if fc[fi] == '%' && fi + 1 < fc.len() {
            fi += 1;
            match fc[fi] {
                'Y' => year = read_num(&sc, &mut si, 4),
                'y' => {
                    let v = read_num(&sc, &mut si, 2);
                    year = if v <= 68 { 2000 + v } else { 1900 + v };
                }
                'm' => month = read_num(&sc, &mut si, 2),
                'd' | 'e' => {
                    while si < sc.len() && sc[si] == ' ' {
                        si += 1;
                    }
                    day = read_num(&sc, &mut si, 2);
                }
                'H' => hour = read_num(&sc, &mut si, 2),
                'I' => hour = read_num(&sc, &mut si, 2) % 12,
                'M' => minute = read_num(&sc, &mut si, 2),
                'S' => second = read_num(&sc, &mut si, 2),
                'f' => {
                    let start = si;
                    let v = read_num(&sc, &mut si, 6);
                    micro = v * 10i64.pow((6 - (si - start)) as u32);
                }
                'j' => {
                    let yday = read_num(&sc, &mut si, 3);
                    let (y, m, d) = py_civil_from_days(py_days_from_civil(year, 1, 1) + yday - 1);
                    year = y;
                    month = m;
                    day = d;
                }
                'p' => {
                    let rest: String = sc[si..].iter().take(2).collect::<String>().to_uppercase();
                    pm = Some(rest == "PM");
                    si += 2;
                }
                'b' | 'h' | 'B' => {
                    let rest: String = sc[si..].iter().collect();
                    let mut found = false;
                    for (idx, name) in PY_MONTH_NAMES.iter().enumerate() {
                        if rest.to_lowercase().starts_with(&name.to_lowercase()) {
                            month = idx as i64 + 1;
                            si += name.len();
                            found = true;
                            break;
                        }
                        if rest.to_lowercase().starts_with(&name[..3].to_lowercase()) {
                            month = idx as i64 + 1;
                            si += 3;
                            found = true;
                            break;
                        }
                    }
                    if !found {
                        py_raise(
                            "ValueError",
                            &format!("time data '{}' does not match format '{}'", s, format),
                        );
                    }
                }
                'a' | 'A' => {
                    let rest: String = sc[si..].iter().collect();
                    for name in PY_WEEKDAY_NAMES {
                        if rest.to_lowercase().starts_with(&name.to_lowercase()) {
                            si += name.len();
                            break;
                        }
                        if rest.to_lowercase().starts_with(&name[..3].to_lowercase()) {
                            si += 3;
                            break;
                        }
                    }
                }
                'z' => {
                    // 💡 +HH:MM / +HHMM / Z
                    if si < sc.len() && (sc[si] == 'Z' || sc[si] == 'z') {
                        si += 1;
                    } else {
                        let sign = if si < sc.len() && sc[si] == '-' {
                            -1
                        } else {
                            1
                        };
                        si += 1;
                        let hh = read_num(&sc, &mut si, 2);
                        if si < sc.len() && sc[si] == ':' {
                            si += 1;
                        }
                        let mm = read_num(&sc, &mut si, 2);
                        let _ = sign * (hh * 60 + mm);
                    }
                }
                '%' if si < sc.len() && sc[si] == '%' => {
                    si += 1;
                }
                _ => {}
            }
            fi += 1;
        } else if fc[fi].is_whitespace() {
            while si < sc.len() && sc[si].is_whitespace() {
                si += 1;
            }
            fi += 1;
        } else {
            if si >= sc.len() || sc[si] != fc[fi] {
                py_raise(
                    "ValueError",
                    &format!("time data '{}' does not match format '{}'", s, format),
                );
            }
            si += 1;
            fi += 1;
        }
    }
    if pm == Some(true) && hour < 12 {
        hour += 12;
    }
    py_make_datetime(year, month, day, hour, minute, second, micro)
}
// 📌 timedelta
pub fn py_make_delta(days: i64, seconds: i64, micros: i64) -> DeltaData {
    DeltaData {
        micros: BigInt::from_i64((days * 86400 + seconds) * 1000000 + micros),
    }
}
pub fn delta_parts(d: &DeltaData) -> (i64, i64, i64) {
    let (q, r) = d.micros.floor_divmod(&BigInt::from_i64(86400 * 1000000));
    let rem = r.to_i64().unwrap_or(0);
    (q.to_i64().unwrap_or(0), rem / 1000000, rem % 1000000)
}
pub fn delta_to_string(d: &DeltaData) -> String {
    let (days, secs, micros) = delta_parts(d);
    let mut parts: Vec<String> = Vec::new();
    if days != 0 {
        parts.push(format!(
            "{} {}",
            days,
            if days == 1 || days == -1 {
                "day"
            } else {
                "days"
            }
        ));
    }
    let mut time_part = format!("{}:{:02}:{:02}", secs / 3600, (secs % 3600) / 60, secs % 60);
    if micros != 0 {
        time_part += &format!(".{:06}", micros);
    }
    parts.push(time_part);
    parts.join(", ")
}
pub fn delta_repr(d: &DeltaData) -> String {
    let (days, secs, micros) = delta_parts(d);
    format!(
        "datetime.timedelta(days={}, seconds={}, microseconds={})",
        days, secs, micros
    )
}
pub fn delta_total_seconds(d: &DeltaData) -> f64 {
    d.micros.to_f64() / 1000000.0
}
// 📌 特殊な二項演算（日時・期間・Decimal・Path）
pub fn py_special_bin_op(op: &str, a: &Value, b: &Value) -> Option<Value> {
    // 💡 Decimal
    let dec_of = |v: &Value| -> Option<DecimalData> {
        match v {
            Value::Decimal(d) => Some((**d).clone()),
            Value::Int(n) => Some(py_decimal_from_int(n)),
            Value::Bool(x) => Some(py_decimal_from_int(&BigInt::from_i64(if *x {
                1
            } else {
                0
            }))),
            _ => None,
        }
    };
    if matches!(a, Value::Decimal(_)) || matches!(b, Value::Decimal(_)) {
        if let (Some(da), Some(db)) = (dec_of(a), dec_of(b)) {
            return Some(decimal_value(match op {
                "+" => decimal_add(&da, &db),
                "-" => decimal_sub(&da, &db),
                "*" => decimal_mul(&da, &db),
                "/" => decimal_div(&da, &db),
                "//" => {
                    let q = decimal_div(&da, &db);
                    decimal_quantize(
                        &q,
                        &DecimalData {
                            coeff: BigInt::from_i64(1),
                            ..DecimalData::zero()
                        },
                        "ROUND_FLOOR",
                    )
                }
                "%" => {
                    let q = decimal_div(&da, &db);
                    let qi = decimal_quantize(
                        &q,
                        &DecimalData {
                            coeff: BigInt::from_i64(1),
                            ..DecimalData::zero()
                        },
                        "ROUND_FLOOR",
                    );
                    decimal_sub(&da, &decimal_mul(&qi, &db))
                }
                _ => return None,
            }));
        }
        return None;
    }
    match (a, b) {
        (Value::DateTime(dt), Value::Delta(delta)) => {
            let micros = match op {
                "+" => datetime_total_micros(dt).add(&delta.micros),
                "-" => datetime_total_micros(dt).sub(&delta.micros),
                _ => return None,
            };
            let mut out = py_datetime_from_micros(&micros, dt.date_only);
            out.tz_offset_minutes = dt.tz_offset_minutes;
            Some(datetime_value(out))
        }
        (Value::Delta(delta), Value::DateTime(dt)) if op == "+" => {
            let mut out = py_datetime_from_micros(
                &datetime_total_micros(dt).add(&delta.micros),
                dt.date_only,
            );
            out.tz_offset_minutes = dt.tz_offset_minutes;
            Some(datetime_value(out))
        }
        (Value::DateTime(x), Value::DateTime(y)) if op == "-" => {
            if x.date_only != y.date_only || x.time_only || y.time_only {
                py_raise(
                    "TypeError",
                    "unsupported operand type(s) for -: 'datetime.datetime' and 'datetime.date'",
                );
            }
            Some(delta_value(
                datetime_total_micros(x).sub(&datetime_total_micros(y)),
            ))
        }
        (Value::Delta(x), Value::Delta(y)) => Some(match op {
            "+" => delta_value(x.micros.add(&y.micros)),
            "-" => delta_value(x.micros.sub(&y.micros)),
            "/" => {
                if py_big_is_zero(&y.micros) {
                    py_raise("ZeroDivisionError", "division by zero");
                }
                Value::Float(x.micros.to_f64() / y.micros.to_f64())
            }
            "//" => {
                if py_big_is_zero(&y.micros) {
                    py_raise("ZeroDivisionError", "integer division or modulo by zero");
                }
                Value::Int(Rc::new(x.micros.floor_divmod(&y.micros).0))
            }
            "%" => {
                if py_big_is_zero(&y.micros) {
                    py_raise("ZeroDivisionError", "integer division or modulo by zero");
                }
                delta_value(x.micros.floor_divmod(&y.micros).1)
            }
            _ => return None,
        }),
        (Value::Delta(x), _) if op == "*" || op == "/" => {
            let f = py_to_float_value(b);
            if op == "/" && f == 0.0 {
                py_raise("ZeroDivisionError", "division by zero");
            }
            let v = if op == "*" {
                x.micros.to_f64() * f
            } else {
                x.micros.to_f64() / f
            };
            Some(delta_value(py_big_from_f64_trunc(v.round_ties_even())))
        }
        (_, Value::Delta(_)) if op == "*" => py_special_bin_op(op, b, a),
        (Value::Path(p), _) if op == "/" => {
            let other = match b {
                Value::Str(s) => s.to_string(),
                Value::Path(q) => q.to_string(),
                _ => return None,
            };
            Some(Value::Path(Rc::from(py_path_join_str(p, &other).as_str())))
        }
        _ => None,
    }
}
// 📌 現在時刻（ローカル時刻変換）
// 💡 Unixはlibcのlocaltime_r、WindowsはUCRTのlocaltime_sを使う。
// 💡 どちらもOSのタイムゾーン設定と環境変数TZ（POSIX形式。Windowsでは
// 💡 「JST-9」等）・夏時間を反映する。IANA名（Asia/Tokyo等）は
// 💡 どちらのCRTでも解釈できない点はPython版Windowsと同じ。
fn epoch_seconds() -> (i64, i64) {
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(d) => (d.as_secs() as i64, d.subsec_micros() as i64),
        Err(e) => {
            let d = e.duration();
            (
                -(d.as_secs() as i64) - 1,
                1_000_000 - d.subsec_micros() as i64,
            )
        }
    }
}

#[cfg(not(windows))]
mod local_time {
    use super::*;

    #[repr(C)]
    struct CTm {
        tm_sec: i32,
        tm_min: i32,
        tm_hour: i32,
        tm_mday: i32,
        tm_mon: i32,
        tm_year: i32,
        tm_wday: i32,
        tm_yday: i32,
        tm_isdst: i32,
        tm_gmtoff: i64,
        tm_zone: *const u8,
    }
    extern "C" {
        fn localtime_r(timep: *const i64, result: *mut CTm) -> *mut CTm;
        fn gmtime_r(timep: *const i64, result: *mut CTm) -> *mut CTm;
        fn mktime(tm: *mut CTm) -> i64;
        fn timegm(tm: *mut CTm) -> i64;
    }

    pub fn offset_minutes(epoch: i64) -> i64 {
        unsafe {
            let mut tm: CTm = std::mem::zeroed();
            if localtime_r(&epoch, &mut tm).is_null() {
                return 0;
            }
            tm.tm_gmtoff / 60
        }
    }
    pub fn from_epoch(epoch: i64, micro: i64, utc: bool, tz: Option<i64>) -> DateTimeData {
        unsafe {
            let mut tm: CTm = std::mem::zeroed();
            let shifted = epoch + tz.unwrap_or(0) * 60;
            let r = if utc || tz.is_some() {
                gmtime_r(&shifted, &mut tm)
            } else {
                localtime_r(&epoch, &mut tm)
            };
            if r.is_null() {
                py_raise("OverflowError", "timestamp out of range");
            }
            DateTimeData {
                year: tm.tm_year as i64 + 1900,
                month: tm.tm_mon as i64 + 1,
                day: tm.tm_mday as i64,
                hour: tm.tm_hour as i64,
                minute: tm.tm_min as i64,
                second: tm.tm_sec as i64,
                microsecond: micro,
                date_only: false,
                time_only: false,
                tz_offset_minutes: tz,
            }
        }
    }
    pub fn timestamp(d: &DateTimeData) -> f64 {
        unsafe {
            let mut tm: CTm = std::mem::zeroed();
            tm.tm_year = (d.year - 1900) as i32;
            tm.tm_mon = (d.month - 1) as i32;
            tm.tm_mday = d.day as i32;
            tm.tm_hour = d.hour as i32;
            tm.tm_min = d.minute as i32;
            tm.tm_sec = d.second as i32;
            tm.tm_isdst = -1;
            let epoch = match d.tz_offset_minutes {
                Some(off) => timegm(&mut tm) - off * 60,
                None => mktime(&mut tm),
            };
            epoch as f64 + d.microsecond as f64 / 1000000.0
        }
    }
}

#[cfg(windows)]
mod local_time {
    use super::*;

    // 💡 Windows CRTのstruct tm（tm_gmtoff / tm_zoneはない）
    // 💡 time_tは対象（x86_64-pc-windows-msvc）では64ビット
    #[repr(C)]
    #[derive(Default)]
    struct CTm {
        tm_sec: i32,
        tm_min: i32,
        tm_hour: i32,
        tm_mday: i32,
        tm_mon: i32,
        tm_year: i32,
        tm_wday: i32,
        tm_yday: i32,
        tm_isdst: i32,
    }
    // 💡 localtime_s / gmtime_s はUCRT側にあるため明示的にリンクする
    //    （既定のmsvcrtだけでは未解決シンボルになる）
    #[link(name = "ucrt")]
    extern "C" {
        // 💡 環境変数TZとレジストリのタイムゾーン設定を読み直す
        fn _tzset();
        // 💡 C側ではマクロで64ビット版へ読み替えられるため実シンボル名を使う
        #[link_name = "_localtime64_s"]
        fn localtime_s(tm: *mut CTm, timep: *const i64) -> i32;
        #[link_name = "_gmtime64_s"]
        fn gmtime_s(tm: *mut CTm, timep: *const i64) -> i32;
        fn mktime(tm: *mut CTm) -> i64;
        fn _mkgmtime(tm: *mut CTm) -> i64;
    }

    // 💡 tmの年月日時分秒をUTCとして読んだepoch秒（オフセット算出用）
    fn tm_as_utc_epoch(tm: &CTm) -> i64 {
        let days = py_days_from_civil(
            tm.tm_year as i64 + 1900,
            tm.tm_mon as i64 + 1,
            tm.tm_mday as i64,
        ) - py_days_from_civil(1970, 1, 1);
        days * 86400 + tm.tm_hour as i64 * 3600 + tm.tm_min as i64 * 60 + tm.tm_sec as i64
    }

    pub fn offset_minutes(epoch: i64) -> i64 {
        unsafe {
            _tzset();
            let mut tm = CTm::default();
            if localtime_s(&mut tm, &epoch) != 0 {
                return 0;
            }
            (tm_as_utc_epoch(&tm) - epoch) / 60
        }
    }
    pub fn from_epoch(epoch: i64, micro: i64, utc: bool, tz: Option<i64>) -> DateTimeData {
        unsafe {
            let mut tm = CTm::default();
            let shifted = epoch + tz.unwrap_or(0) * 60;
            let rc = if utc || tz.is_some() {
                gmtime_s(&mut tm, &shifted)
            } else {
                _tzset();
                localtime_s(&mut tm, &epoch)
            };
            if rc != 0 {
                py_raise("OverflowError", "timestamp out of range");
            }
            DateTimeData {
                year: tm.tm_year as i64 + 1900,
                month: tm.tm_mon as i64 + 1,
                day: tm.tm_mday as i64,
                hour: tm.tm_hour as i64,
                minute: tm.tm_min as i64,
                second: tm.tm_sec as i64,
                microsecond: micro,
                date_only: false,
                time_only: false,
                tz_offset_minutes: tz,
            }
        }
    }
    pub fn timestamp(d: &DateTimeData) -> f64 {
        unsafe {
            let mut tm = CTm::default();
            tm.tm_year = (d.year - 1900) as i32;
            tm.tm_mon = (d.month - 1) as i32;
            tm.tm_mday = d.day as i32;
            tm.tm_hour = d.hour as i32;
            tm.tm_min = d.minute as i32;
            tm.tm_sec = d.second as i32;
            tm.tm_isdst = -1;
            let epoch = match d.tz_offset_minutes {
                Some(off) => _mkgmtime(&mut tm) - off * 60,
                None => {
                    _tzset();
                    mktime(&mut tm)
                }
            };
            epoch as f64 + d.microsecond as f64 / 1000000.0
        }
    }
}

pub fn py_local_offset_minutes(epoch: i64) -> i64 {
    local_time::offset_minutes(epoch)
}
fn from_epoch(epoch: i64, micro: i64, utc: bool, tz: Option<i64>) -> DateTimeData {
    local_time::from_epoch(epoch, micro, utc, tz)
}
pub fn py_now_datetime() -> DateTimeData {
    let (epoch, micro) = epoch_seconds();
    from_epoch(epoch, micro, false, None)
}
pub fn py_utcnow_datetime() -> DateTimeData {
    let (epoch, micro) = epoch_seconds();
    from_epoch(epoch, micro, true, None)
}
pub fn py_datetime_from_timestamp(ts: f64) -> DateTimeData {
    let sec = ts.floor() as i64;
    let micro = ((ts - sec as f64) * 1000000.0).round() as i64;
    from_epoch(sec, micro.min(999999), false, None)
}
pub fn datetime_timestamp(d: &DateTimeData) -> f64 {
    local_time::timestamp(d)
}
// 📌 datetime属性
pub fn datetime_attr(d: &Rc<DateTimeData>, name: &str) -> Option<Value> {
    let d2 = d.clone();
    type DateTimeMethod = Box<dyn Fn(&DateTimeData, &[Value], &Kwargs) -> Value>;
    let method = |n: &'static str, f: DateTimeMethod| -> Value {
        let dd = d2.clone();
        v_func(
            n,
            Rc::new(move |args: &[Value], kw: &Kwargs| f(&dd, args, kw)),
        )
    };
    Some(match name {
        "year" => v_int(d.year),
        "month" => v_int(d.month),
        "day" => v_int(d.day),
        "hour" => v_int(d.hour),
        "minute" => v_int(d.minute),
        "second" => v_int(d.second),
        "microsecond" => v_int(d.microsecond),
        "tzinfo" => match d.tz_offset_minutes {
            None => Value::None,
            Some(off) => delta_value(BigInt::from_i64(off * 60000000)),
        },
        "weekday" => method("weekday", Box::new(|d, _a, _k| v_int(datetime_weekday(d)))),
        "isoweekday" => method(
            "isoweekday",
            Box::new(|d, _a, _k| v_int(datetime_weekday(d) + 1)),
        ),
        "isocalendar" => method(
            "isocalendar",
            Box::new(|d, _a, _k| {
                let (y, w, wd) = datetime_isocalendar(d);
                v_tuple(vec![v_int(y), v_int(w), v_int(wd)])
            }),
        ),
        "isoformat" => method(
            "isoformat",
            Box::new(|d, args, kw| {
                let sep = kw_get(kw, "sep")
                    .map(py_arg_str)
                    .or_else(|| args.first().map(py_arg_str));
                let mut s = datetime_isoformat(d);
                if let Some(sep) = sep {
                    if !d.date_only && !d.time_only {
                        s = s.replacen('T', &sep, 1);
                    }
                }
                v_str_owned(&s)
            }),
        ),
        "strftime" => method(
            "strftime",
            Box::new(|d, args, _k| v_str_owned(&datetime_strftime(d, &py_arg_str(&args[0])))),
        ),
        "date" => method(
            "date",
            Box::new(|d, _a, _k| {
                datetime_value(DateTimeData {
                    year: d.year,
                    month: d.month,
                    day: d.day,
                    date_only: true,
                    ..Default::default()
                })
            }),
        ),
        "time" => method(
            "time",
            Box::new(|d, _a, _k| {
                datetime_value(DateTimeData {
                    hour: d.hour,
                    minute: d.minute,
                    second: d.second,
                    microsecond: d.microsecond,
                    time_only: true,
                    tz_offset_minutes: d.tz_offset_minutes,
                    ..Default::default()
                })
            }),
        ),
        "replace" => method(
            "replace",
            Box::new(|d, _args, kw| {
                let mut out = d.clone();
                for (k, v) in kw {
                    match k.as_str() {
                        "year" => out.year = py_to_i64_value(v),
                        "month" => out.month = py_to_i64_value(v),
                        "day" => out.day = py_to_i64_value(v),
                        "hour" => out.hour = py_to_i64_value(v),
                        "minute" => out.minute = py_to_i64_value(v),
                        "second" => out.second = py_to_i64_value(v),
                        "microsecond" => out.microsecond = py_to_i64_value(v),
                        "tzinfo" => out.tz_offset_minutes = tz_offset_of(v),
                        _ => py_raise(
                            "TypeError",
                            &format!("replace() got an unexpected keyword argument '{}'", k),
                        ),
                    }
                }
                if !out.time_only {
                    py_make_date(out.year, out.month, out.day);
                }
                if !out.date_only {
                    py_make_time(out.hour, out.minute, out.second, out.microsecond);
                }
                datetime_value(out)
            }),
        ),
        "timetuple" => method(
            "timetuple",
            Box::new(|d, _a, _k| {
                let yday = py_days_from_civil(d.year, d.month, d.day)
                    - py_days_from_civil(d.year, 1, 1)
                    + 1;
                Value::TimeTuple(Rc::new(vec![
                    v_int(d.year),
                    v_int(d.month),
                    v_int(d.day),
                    v_int(d.hour),
                    v_int(d.minute),
                    v_int(d.second),
                    v_int(datetime_weekday(d)),
                    v_int(yday),
                    v_int(-1),
                ]))
            }),
        ),
        "timestamp" => method(
            "timestamp",
            Box::new(|d, _a, _k| Value::Float(datetime_timestamp(d))),
        ),
        "astimezone" => method(
            "astimezone",
            Box::new(|d, args, _k| {
                let target = args.first().and_then(tz_offset_of);
                let epoch = datetime_timestamp(d);
                let sec = epoch.floor() as i64;
                let micro = d.microsecond;
                match target {
                    Some(off) => datetime_value(from_epoch(sec, micro, false, Some(off))),
                    None => {
                        let off = py_local_offset_minutes(sec);
                        let mut out = from_epoch(sec, micro, false, None);
                        out.tz_offset_minutes = Some(off);
                        datetime_value(out)
                    }
                }
            }),
        ),
        "utcoffset" => method(
            "utcoffset",
            Box::new(|d, _a, _k| match d.tz_offset_minutes {
                None => Value::None,
                Some(off) => delta_value(BigInt::from_i64(off * 60000000)),
            }),
        ),
        "tzname" => method(
            "tzname",
            Box::new(|d, _a, _k| match d.tz_offset_minutes {
                None => Value::None,
                Some(off) => v_str_owned(&format!(
                    "UTC{}{:02}:{:02}",
                    if off < 0 { "-" } else { "+" },
                    off.abs() / 60,
                    off.abs() % 60
                )),
            }),
        ),
        "dst" => method(
            "dst",
            Box::new(|d, _a, _k| {
                if d.tz_offset_minutes.is_none() {
                    Value::None
                } else {
                    delta_value(BigInt::from_i64(0))
                }
            }),
        ),
        "toordinal" => method(
            "toordinal",
            Box::new(|d, _a, _k| v_int(datetime_ordinal(d))),
        ),
        "ctime" => method(
            "ctime",
            Box::new(|d, _a, _k| v_str_owned(&datetime_strftime(d, "%a %b %e %H:%M:%S %Y"))),
        ),
        _ => return None,
    })
}
pub fn delta_attr(d: &Rc<DeltaData>, name: &str) -> Option<Value> {
    let (days, secs, micros) = delta_parts(d);
    let d2 = d.clone();
    Some(match name {
        "days" => v_int(days),
        "seconds" => v_int(secs),
        "microseconds" => v_int(micros),
        "total_seconds" => v_func(
            "total_seconds",
            Rc::new(move |_a: &[Value], _k: &Kwargs| Value::Float(delta_total_seconds(&d2))),
        ),
        _ => return None,
    })
}
// 💡 tzinfo値（Deltaで表す）からオフセット分を取り出す
pub fn tz_offset_of(v: &Value) -> Option<i64> {
    match v {
        Value::None => None,
        Value::Delta(d) => d.micros.to_i64().map(|m| m / 60000000),
        Value::DateTime(d) => d.tz_offset_minutes,
        _ => None,
    }
}
// 📌 datetimeクラス属性（now/today等、builtin担当が関数属性として使う）
pub fn py_datetime_class_attr(name: &str) -> Option<Value> {
    Some(match name {
        "now" => v_func(
            "now",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                if let Some(tz) = args.first() {
                    if let Some(off) = tz_offset_of(tz) {
                        let (epoch, micro) = epoch_seconds();
                        return datetime_value(from_epoch(epoch, micro, false, Some(off)));
                    }
                }
                datetime_value(py_now_datetime())
            }),
        ),
        "today" => v_func(
            "today",
            Rc::new(|_a: &[Value], _k: &Kwargs| {
                let dt = py_now_datetime();
                datetime_value(DateTimeData {
                    year: dt.year,
                    month: dt.month,
                    day: dt.day,
                    date_only: true,
                    ..Default::default()
                })
            }),
        ),
        "utcnow" => v_func(
            "utcnow",
            Rc::new(|_a: &[Value], _k: &Kwargs| datetime_value(py_utcnow_datetime())),
        ),
        "fromtimestamp" => v_func(
            "fromtimestamp",
            Rc::new(|args: &[Value], kw: &Kwargs| {
                let ts = py_to_float_value(&args[0]);
                let tz = kw_get(kw, "tz")
                    .and_then(tz_offset_of)
                    .or_else(|| args.get(1).and_then(tz_offset_of));
                match tz {
                    Some(off) => {
                        let sec = ts.floor() as i64;
                        let micro = ((ts - sec as f64) * 1000000.0).round() as i64;
                        datetime_value(from_epoch(sec, micro.min(999999), false, Some(off)))
                    }
                    None => datetime_value(py_datetime_from_timestamp(ts)),
                }
            }),
        ),
        "utcfromtimestamp" => v_func(
            "utcfromtimestamp",
            Rc::new(|args: &[Value], _k: &Kwargs| {
                let ts = py_to_float_value(&args[0]);
                let sec = ts.floor() as i64;
                let micro = ((ts - sec as f64) * 1000000.0).round() as i64;
                datetime_value(from_epoch(sec, micro.min(999999), true, None))
            }),
        ),
        "fromisocalendar" => v_func(
            "fromisocalendar",
            Rc::new(|args: &[Value], _k: &Kwargs| {
                datetime_value(py_date_from_iso_calendar(
                    py_to_i64_value(&args[0]),
                    py_to_i64_value(&args[1]),
                    py_to_i64_value(&args[2]),
                ))
            }),
        ),
        "fromordinal" => v_func(
            "fromordinal",
            Rc::new(|args: &[Value], _k: &Kwargs| {
                let ordinal = py_to_i64_value(&args[0]);
                let (y, m, d) = py_civil_from_days(ordinal - 1);
                datetime_value(py_make_date(y, m, d))
            }),
        ),
        "fromisoformat" => v_func(
            "fromisoformat",
            Rc::new(|args: &[Value], _k: &Kwargs| {
                let s = py_arg_str(&args[0]);
                match py_parse_iso_datetime(&s) {
                    Some(dt) => datetime_value(dt),
                    None => py_raise(
                        "ValueError",
                        &format!("Invalid isoformat string: {}", py_str_repr(&s)),
                    ),
                }
            }),
        ),
        "strptime" => v_func(
            "strptime",
            Rc::new(|args: &[Value], _k: &Kwargs| {
                datetime_value(py_strptime(&py_arg_str(&args[0]), &py_arg_str(&args[1])))
            }),
        ),
        "combine" => v_func(
            "combine",
            Rc::new(|args: &[Value], _k: &Kwargs| match (&args[0], &args[1]) {
                (Value::DateTime(date), Value::DateTime(time)) => datetime_value(DateTimeData {
                    year: date.year,
                    month: date.month,
                    day: date.day,
                    hour: time.hour,
                    minute: time.minute,
                    second: time.second,
                    microsecond: time.microsecond,
                    tz_offset_minutes: time.tz_offset_minutes,
                    ..Default::default()
                }),
                _ => py_raise("TypeError", "combine() arguments must be date and time"),
            }),
        ),
        "min" => datetime_value(py_make_datetime(1, 1, 1, 0, 0, 0, 0)),
        "max" => datetime_value(py_make_datetime(9999, 12, 31, 23, 59, 59, 999999)),
        "resolution" => delta_value(BigInt::from_i64(1)),
        _ => return None,
    })
}
// 💡 ISO形式の解析（fromisoformat / TOML共用）
pub fn py_parse_iso_datetime(s: &str) -> Option<DateTimeData> {
    let s = s.trim();
    // 💡 時刻のみ
    if !s.contains('-') || (s.len() >= 3 && s.as_bytes()[2] == b':') {
        return py_parse_iso_time(s);
    }
    let (date_part, rest) = match s.find(['T', ' ']) {
        Some(idx) => (&s[..idx], Some(&s[idx + 1..])),
        None => (s, None),
    };
    let mut it = date_part.split('-');
    let year: i64 = it.next()?.parse().ok()?;
    let month: i64 = it.next()?.parse().ok()?;
    let day: i64 = it.next()?.parse().ok()?;
    if it.next().is_some() {
        return None;
    }
    match rest {
        None => Some(py_make_date(year, month, day)),
        Some(t) => {
            let time = py_parse_iso_time(t)?;
            let mut dt = py_make_datetime(
                year,
                month,
                day,
                time.hour,
                time.minute,
                time.second,
                time.microsecond,
            );
            dt.tz_offset_minutes = time.tz_offset_minutes;
            Some(dt)
        }
    }
}
pub fn py_parse_iso_time(s: &str) -> Option<DateTimeData> {
    let s = s.trim();
    let (main, tz) = if let Some(stripped) = s.strip_suffix(['Z', 'z']) {
        (stripped, Some(0))
    } else if let Some(idx) = s.rfind(['+', '-']) {
        if idx > 0 {
            let tz_part = &s[idx..];
            let sign = if tz_part.starts_with('-') { -1 } else { 1 };
            let body = tz_part[1..].replace(':', "");
            if body.len() >= 4 && body.chars().all(|c| c.is_ascii_digit()) {
                let hh: i64 = body[..2].parse().ok()?;
                let mm: i64 = body[2..4].parse().ok()?;
                (&s[..idx], Some(sign * (hh * 60 + mm)))
            } else {
                (s, None)
            }
        } else {
            (s, None)
        }
    } else {
        (s, None)
    };
    let mut it = main.split(':');
    let hour: i64 = it.next()?.parse().ok()?;
    let minute: i64 = it.next().unwrap_or("0").parse().ok()?;
    let sec_part = it.next().unwrap_or("0");
    let (second, micro) = match sec_part.split_once('.') {
        Some((sec, frac)) => {
            let mut f = frac.to_string();
            while f.len() < 6 {
                f.push('0');
            }
            (sec.parse().ok()?, f[..6].parse().ok()?)
        }
        None => (sec_part.parse().ok()?, 0),
    };
    let mut t = py_make_time(hour, minute, second, micro);
    t.tz_offset_minutes = tz;
    Some(t)
}
// 📌 datetime / time モジュール登録
pub fn py_register_datetime_module(attrs: &mut HashMap<String, Value>) {
    attrs.insert(
        "datetime".into(),
        v_func(
            "datetime",
            Rc::new(|args: &[Value], kw: &Kwargs| {
                let names = [
                    "year",
                    "month",
                    "day",
                    "hour",
                    "minute",
                    "second",
                    "microsecond",
                ];
                let mut parts = [0i64; 7];
                for (i, a) in args.iter().enumerate().take(7) {
                    parts[i] = py_to_i64_value(a);
                }
                for (i, name) in names.iter().enumerate() {
                    if let Some(v) = kw_get(kw, name) {
                        parts[i] = py_to_i64_value(v);
                    }
                }
                let mut dt = py_make_datetime(
                    parts[0], parts[1], parts[2], parts[3], parts[4], parts[5], parts[6],
                );
                if let Some(v) = kw_get(kw, "tzinfo") {
                    dt.tz_offset_minutes = tz_offset_of(v);
                }
                if let Some(v) = args.get(7) {
                    dt.tz_offset_minutes = tz_offset_of(v);
                }
                datetime_value(dt)
            }),
        ),
    );
    attrs.insert(
        "date".into(),
        v_func(
            "date",
            Rc::new(|args: &[Value], kw: &Kwargs| {
                let get = |i: usize, name: &str| {
                    kw_get(kw, name)
                        .map(py_to_i64_value)
                        .unwrap_or_else(|| py_to_i64_value(&args[i]))
                };
                datetime_value(py_make_date(get(0, "year"), get(1, "month"), get(2, "day")))
            }),
        ),
    );
    attrs.insert(
        "time".into(),
        v_func(
            "time",
            Rc::new(|args: &[Value], kw: &Kwargs| {
                let names = ["hour", "minute", "second", "microsecond"];
                let mut parts = [0i64; 4];
                for (i, a) in args.iter().enumerate().take(4) {
                    parts[i] = py_to_i64_value(a);
                }
                for (i, name) in names.iter().enumerate() {
                    if let Some(v) = kw_get(kw, name) {
                        parts[i] = py_to_i64_value(v);
                    }
                }
                let mut t = py_make_time(parts[0], parts[1], parts[2], parts[3]);
                if let Some(v) = kw_get(kw, "tzinfo") {
                    t.tz_offset_minutes = tz_offset_of(v);
                }
                datetime_value(t)
            }),
        ),
    );
    attrs.insert(
        "timedelta".into(),
        v_func(
            "timedelta",
            Rc::new(|args: &[Value], kw: &Kwargs| {
                let names = [
                    "days",
                    "seconds",
                    "microseconds",
                    "milliseconds",
                    "minutes",
                    "hours",
                    "weeks",
                ];
                let mut values: HashMap<&str, f64> = HashMap::new();
                for (i, a) in args.iter().enumerate().take(3) {
                    values.insert(names[i], py_to_float_value(a));
                }
                for (k, v) in kw {
                    if let Some(name) = names.iter().find(|n| **n == k.as_str()) {
                        values.insert(name, py_to_float_value(v));
                    }
                }
                let get = |n: &str| values.get(n).copied().unwrap_or(0.0);
                let days = get("days") + get("weeks") * 7.0;
                let seconds = get("seconds") + get("minutes") * 60.0 + get("hours") * 3600.0;
                let micros = get("microseconds") + get("milliseconds") * 1000.0;
                let total = (days * 86400.0 + seconds) * 1000000.0 + micros;
                delta_value(py_big_from_f64_trunc(total.round_ties_even()))
            }),
        ),
    );
    attrs.insert(
        "timezone".into(),
        v_func(
            "timezone",
            Rc::new(|args: &[Value], _kw: &Kwargs| match args.first() {
                Some(Value::Delta(d)) => delta_value(d.micros.clone()),
                _ => delta_value(BigInt::from_i64(0)),
            }),
        ),
    );
    attrs.insert("UTC".into(), delta_value(BigInt::from_i64(0)));
    attrs.insert("timezone.utc".into(), delta_value(BigInt::from_i64(0)));
}
pub fn py_register_time_module(attrs: &mut HashMap<String, Value>) {
    attrs.insert(
        "sleep".into(),
        v_func(
            "sleep",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                let secs = py_to_float_value(&args[0]);
                if secs < 0.0 {
                    py_raise("ValueError", "sleep length must be non-negative");
                }
                std::thread::sleep(std::time::Duration::from_secs_f64(secs));
                Value::None
            }),
        ),
    );
    attrs.insert(
        "time".into(),
        v_func(
            "time",
            Rc::new(|_a: &[Value], _k: &Kwargs| {
                let (epoch, micro) = epoch_seconds();
                Value::Float(epoch as f64 + micro as f64 / 1000000.0)
            }),
        ),
    );
    attrs.insert(
        "monotonic".into(),
        v_func(
            "monotonic",
            Rc::new(|_a: &[Value], _k: &Kwargs| {
                // 💡 起動からの経過（プロセス開始を基準に近似）
                use std::sync::OnceLock;
                static START: OnceLock<std::time::Instant> = OnceLock::new();
                Value::Float(
                    START
                        .get_or_init(std::time::Instant::now)
                        .elapsed()
                        .as_secs_f64(),
                )
            }),
        ),
    );
    attrs.insert("perf_counter".into(), attrs["monotonic"].clone());
    attrs.insert(
        "time_ns".into(),
        v_func(
            "time_ns",
            Rc::new(|_a: &[Value], _k: &Kwargs| {
                let (epoch, micro) = epoch_seconds();
                Value::Int(Rc::new(
                    BigInt::from_i64(epoch)
                        .mul(&BigInt::from_i64(1000000000))
                        .add(&BigInt::from_i64(micro * 1000)),
                ))
            }),
        ),
    );
    attrs.insert(
        "localtime".into(),
        v_func(
            "localtime",
            Rc::new(|args: &[Value], _k: &Kwargs| {
                let dt = match args.first() {
                    Some(v) => py_datetime_from_timestamp(py_to_float_value(v)),
                    None => py_now_datetime(),
                };
                let yday = py_days_from_civil(dt.year, dt.month, dt.day)
                    - py_days_from_civil(dt.year, 1, 1)
                    + 1;
                Value::TimeTuple(Rc::new(vec![
                    v_int(dt.year),
                    v_int(dt.month),
                    v_int(dt.day),
                    v_int(dt.hour),
                    v_int(dt.minute),
                    v_int(dt.second),
                    v_int(datetime_weekday(&dt)),
                    v_int(yday),
                    v_int(-1),
                ]))
            }),
        ),
    );
    attrs.insert(
        "gmtime".into(),
        v_func(
            "gmtime",
            Rc::new(|args: &[Value], _k: &Kwargs| {
                let (epoch, micro) = match args.first() {
                    Some(v) => {
                        let ts = py_to_float_value(v);
                        (ts.floor() as i64, 0)
                    }
                    None => epoch_seconds(),
                };
                let dt = from_epoch(epoch, micro, true, None);
                let yday = py_days_from_civil(dt.year, dt.month, dt.day)
                    - py_days_from_civil(dt.year, 1, 1)
                    + 1;
                Value::TimeTuple(Rc::new(vec![
                    v_int(dt.year),
                    v_int(dt.month),
                    v_int(dt.day),
                    v_int(dt.hour),
                    v_int(dt.minute),
                    v_int(dt.second),
                    v_int(datetime_weekday(&dt)),
                    v_int(yday),
                    v_int(0),
                ]))
            }),
        ),
    );
    attrs.insert(
        "strftime".into(),
        v_func(
            "strftime",
            Rc::new(|args: &[Value], _k: &Kwargs| {
                let format = py_arg_str(&args[0]);
                let dt = match args.get(1) {
                    Some(Value::TimeTuple(items)) => py_make_datetime(
                        py_to_i64_value(&items[0]),
                        py_to_i64_value(&items[1]),
                        py_to_i64_value(&items[2]),
                        py_to_i64_value(&items[3]),
                        py_to_i64_value(&items[4]),
                        py_to_i64_value(&items[5]),
                        0,
                    ),
                    _ => py_now_datetime(),
                };
                v_str_owned(&datetime_strftime(&dt, &format))
            }),
        ),
    );
    attrs.insert(
        "strptime".into(),
        v_func(
            "strptime",
            Rc::new(|args: &[Value], _k: &Kwargs| {
                let dt = py_strptime(&py_arg_str(&args[0]), &py_arg_str(&args[1]));
                let yday = py_days_from_civil(dt.year, dt.month, dt.day)
                    - py_days_from_civil(dt.year, 1, 1)
                    + 1;
                Value::TimeTuple(Rc::new(vec![
                    v_int(dt.year),
                    v_int(dt.month),
                    v_int(dt.day),
                    v_int(dt.hour),
                    v_int(dt.minute),
                    v_int(dt.second),
                    v_int(datetime_weekday(&dt)),
                    v_int(yday),
                    v_int(-1),
                ]))
            }),
        ),
    );
    attrs.insert(
        "mktime".into(),
        v_func(
            "mktime",
            Rc::new(|args: &[Value], _k: &Kwargs| match &args[0] {
                Value::TimeTuple(items) => {
                    let dt = py_make_datetime(
                        py_to_i64_value(&items[0]),
                        py_to_i64_value(&items[1]),
                        py_to_i64_value(&items[2]),
                        py_to_i64_value(&items[3]),
                        py_to_i64_value(&items[4]),
                        py_to_i64_value(&items[5]),
                        0,
                    );
                    Value::Float(datetime_timestamp(&dt))
                }
                _ => py_raise("TypeError", "mktime() argument must be a time tuple"),
            }),
        ),
    );
}
