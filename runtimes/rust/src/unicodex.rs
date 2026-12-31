// 📌 Unicode判定・正規化・大小変換・符号化
// 💡 表はunicode_data.rs（Pythonのunicodedata 15.0.0から生成）を使う
use crate::unicode_data::*;
use crate::*;
use std::rc::Rc;

// 💡 動的文字列からstr値を作る（v_strは静的文字列専用のため）
pub fn v_str_owned(s: &str) -> Value {
    v_string(s.to_string())
}
use std::collections::HashMap;

// 💡 範囲表への二分探索
pub fn py_in_ranges(rs: &[(u32, u32)], r: char) -> bool {
    let cp = r as u32;
    let i = rs.partition_point(|&(_, hi)| hi < cp);
    i < rs.len() && rs[i].0 <= cp
}
pub fn py_category(r: char) -> &'static str {
    let cp = r as u32;
    let i = PY_CATEGORY_RANGES.partition_point(|&(_, hi, _)| hi < cp);
    if i < PY_CATEGORY_RANGES.len() && PY_CATEGORY_RANGES[i].0 <= cp {
        return PY_CATEGORY_RANGES[i].2;
    }
    "Cn"
}
pub fn py_is_printable(r: char) -> bool {
    py_in_ranges(PY_PRINTABLE_RANGES, r)
}
pub fn py_is_space_rune(r: char) -> bool {
    py_in_ranges(PY_SPACE_RANGES, r)
}
pub fn py_is_lower_rune(r: char) -> bool {
    py_in_ranges(PY_LOWER_RANGES, r)
}
pub fn py_is_upper_rune(r: char) -> bool {
    py_in_ranges(PY_UPPER_RANGES, r)
}
pub fn py_is_alpha_rune(r: char) -> bool {
    py_in_ranges(PY_ALPHA_RANGES, r)
}
pub fn py_is_digit_rune(r: char) -> bool {
    py_in_ranges(PY_DIGIT_RANGES, r)
}
pub fn py_is_decimal_rune(r: char) -> bool {
    py_in_ranges(PY_DECIMAL_RANGES, r)
}
pub fn py_is_alnum_rune(r: char) -> bool {
    py_in_ranges(PY_ALNUM_RANGES, r)
}
pub fn py_is_cased_rune(r: char) -> bool {
    py_is_lower_rune(r) || py_is_upper_rune(r) || py_in_ranges(PY_TITLE_RANGES, r)
}
fn lookup_str(map: &'static [(u32, &'static str)], r: char) -> Option<&'static str> {
    map.binary_search_by_key(&(r as u32), |e| e.0)
        .ok()
        .map(|i| map[i].1)
}
pub fn py_char_upper(r: char) -> String {
    lookup_str(PY_UPPER_MAP, r)
        .map(|s| s.to_string())
        .unwrap_or_else(|| r.to_string())
}
pub fn py_char_lower(r: char) -> String {
    lookup_str(PY_LOWER_MAP, r)
        .map(|s| s.to_string())
        .unwrap_or_else(|| r.to_string())
}
pub fn py_char_title(r: char) -> String {
    lookup_str(PY_TITLE_MAP, r)
        .map(|s| s.to_string())
        .unwrap_or_else(|| py_char_upper(r))
}
pub fn py_str_upper(s: &str) -> String {
    s.chars().map(py_char_upper).collect()
}
pub fn py_str_casefold(s: &str) -> String {
    s.chars()
        .map(|r| {
            lookup_str(PY_CASEFOLD_MAP, r)
                .map(|x| x.to_string())
                .unwrap_or_else(|| r.to_string())
        })
        .collect()
}
pub fn py_is_case_ignorable(r: char) -> bool {
    matches!(py_category(r), "Mn" | "Me" | "Cf" | "Lm" | "Sk") || r == '\'' || r == '\u{2019}'
}
// 💡 lowerは語末のΣ（シグマ）だけ文脈依存
pub fn py_str_lower(s: &str) -> String {
    let runes: Vec<char> = s.chars().collect();
    let mut out = String::new();
    for (i, &r) in runes.iter().enumerate() {
        if r == 'Σ' {
            let before = runes[..i]
                .iter()
                .rev()
                .find(|&&c| !py_is_case_ignorable(c))
                .map(|&c| py_is_cased_rune(c))
                .unwrap_or(false);
            let after = runes[i + 1..]
                .iter()
                .find(|&&c| !py_is_case_ignorable(c))
                .map(|&c| py_is_cased_rune(c))
                .unwrap_or(false);
            out.push(if before && !after { 'ς' } else { 'σ' });
        } else {
            out.push_str(&py_char_lower(r));
        }
    }
    out
}
// 💡 title: casedでない文字の直後のcased文字をtitle化し、他はlower
pub fn py_str_title(s: &str) -> String {
    let runes: Vec<char> = s.chars().collect();
    let mut out = String::new();
    let mut prev_cased = false;
    for (i, &r) in runes.iter().enumerate() {
        if py_is_cased_rune(r) {
            if prev_cased {
                if r == 'Σ' {
                    let next_cased = runes
                        .get(i + 1)
                        .map(|&c| py_is_cased_rune(c))
                        .unwrap_or(false);
                    out.push(if next_cased { 'σ' } else { 'ς' });
                } else {
                    out.push_str(&py_char_lower(r));
                }
            } else {
                out.push_str(&py_char_title(r));
            }
            prev_cased = true;
        } else {
            out.push(r);
            prev_cased = false;
        }
    }
    out
}
pub fn py_has_cased(s: &str) -> bool {
    s.chars().any(py_is_cased_rune)
}
// 📌 文字列述語（is*）
pub fn py_str_predicate(s: &str, name: &str) -> bool {
    let runes: Vec<char> = s.chars().collect();
    match name {
        "isascii" => return runes.iter().all(|&r| (r as u32) <= 127),
        "isidentifier" => {
            return !runes.is_empty()
                && py_in_ranges(PY_IDENTIFIER_START_RANGES, runes[0])
                && runes[1..]
                    .iter()
                    .all(|&r| py_in_ranges(PY_IDENTIFIER_CONTINUE_RANGES, r));
        }
        "isprintable" => return runes.iter().all(|&r| py_is_printable(r)),
        _ => {}
    }
    if runes.is_empty() {
        return false;
    }
    let all_in = |rs: &[(u32, u32)]| runes.iter().all(|&r| py_in_ranges(rs, r));
    match name {
        "isalpha" => all_in(PY_ALPHA_RANGES),
        "isdigit" => all_in(PY_DIGIT_RANGES),
        "isdecimal" => all_in(PY_DECIMAL_RANGES),
        "isnumeric" => all_in(PY_NUMERIC_RANGES),
        "isalnum" => all_in(PY_ALNUM_RANGES),
        "isspace" => runes.iter().all(|&r| py_is_space_rune(r)),
        "islower" => {
            py_has_cased(s)
                && runes
                    .iter()
                    .filter(|&&r| py_is_cased_rune(r))
                    .all(|&r| py_is_lower_rune(r))
        }
        "isupper" => {
            py_has_cased(s)
                && runes
                    .iter()
                    .filter(|&&r| py_is_cased_rune(r))
                    .all(|&r| py_is_upper_rune(r))
        }
        "istitle" => py_has_cased(s) && py_str_title(s) == s,
        _ => false,
    }
}
// 📌 Unicode正規化（UAX #15）
const HANGUL_S_BASE: u32 = 0xAC00;
const HANGUL_L_BASE: u32 = 0x1100;
const HANGUL_V_BASE: u32 = 0x1161;
const HANGUL_T_BASE: u32 = 0x11A7;
const HANGUL_L_COUNT: u32 = 19;
const HANGUL_V_COUNT: u32 = 21;
const HANGUL_T_COUNT: u32 = 28;
const HANGUL_N_COUNT: u32 = HANGUL_V_COUNT * HANGUL_T_COUNT;
const HANGUL_S_COUNT: u32 = HANGUL_L_COUNT * HANGUL_N_COUNT;
pub fn py_combining_class(r: char) -> u8 {
    PY_COMBINING_CLASS
        .binary_search_by_key(&(r as u32), |e| e.0)
        .map(|i| PY_COMBINING_CLASS[i].1)
        .unwrap_or(0)
}
fn lookup_decomp(map: &'static [(u32, &'static [u32])], cp: u32) -> Option<&'static [u32]> {
    map.binary_search_by_key(&cp, |e| e.0)
        .ok()
        .map(|i| map[i].1)
}
pub fn py_decompose_rune(r: char, compat: bool, out: &mut Vec<char>) {
    let cp = r as u32;
    if (HANGUL_S_BASE..HANGUL_S_BASE + HANGUL_S_COUNT).contains(&cp) {
        let idx = cp - HANGUL_S_BASE;
        out.push(char::from_u32(HANGUL_L_BASE + idx / HANGUL_N_COUNT).unwrap());
        out.push(char::from_u32(HANGUL_V_BASE + (idx % HANGUL_N_COUNT) / HANGUL_T_COUNT).unwrap());
        let t = HANGUL_T_BASE + idx % HANGUL_T_COUNT;
        if t != HANGUL_T_BASE {
            out.push(char::from_u32(t).unwrap());
        }
        return;
    }
    if compat {
        if let Some(d) = lookup_decomp(PY_DECOMP_COMPAT, cp) {
            for &e in d {
                if let Some(c) = char::from_u32(e) {
                    py_decompose_rune(c, compat, out);
                }
            }
            return;
        }
    }
    if let Some(d) = lookup_decomp(PY_DECOMP_CANONICAL, cp) {
        for &e in d {
            if let Some(c) = char::from_u32(e) {
                py_decompose_rune(c, compat, out);
            }
        }
        return;
    }
    out.push(r);
}
pub fn py_normalize(form: &str, s: &str) -> String {
    if !matches!(form, "NFC" | "NFD" | "NFKC" | "NFKD") {
        py_raise("ValueError", "invalid normalization form");
    }
    let compat = form == "NFKC" || form == "NFKD";
    let compose = form == "NFC" || form == "NFKC";
    let mut runes: Vec<char> = Vec::new();
    for r in s.chars() {
        py_decompose_rune(r, compat, &mut runes);
    }
    // 💡 結合クラス順に安定ソート（開始文字の直後ごとに）
    for i in 1..runes.len() {
        let cc = py_combining_class(runes[i]);
        if cc == 0 {
            continue;
        }
        let mut j = i;
        while j > 0 {
            let prev = py_combining_class(runes[j - 1]);
            if prev == 0 || prev <= cc {
                break;
            }
            runes.swap(j, j - 1);
            j -= 1;
        }
    }
    if !compose {
        return runes.into_iter().collect();
    }
    let mut out: Vec<char> = Vec::new();
    let mut starter_idx: Option<usize> = None;
    let mut last_cc: u8 = 0;
    for r in runes {
        let cc = py_combining_class(r);
        if let Some(si) = starter_idx {
            if last_cc < cc || last_cc == 0 {
                let starter = out[si] as u32;
                let cp = r as u32;
                // 💡 ハングル合成
                if (HANGUL_L_BASE..HANGUL_L_BASE + HANGUL_L_COUNT).contains(&starter)
                    && (HANGUL_V_BASE..HANGUL_V_BASE + HANGUL_V_COUNT).contains(&cp)
                {
                    out[si] = char::from_u32(
                        HANGUL_S_BASE
                            + ((starter - HANGUL_L_BASE) * HANGUL_V_COUNT + (cp - HANGUL_V_BASE))
                                * HANGUL_T_COUNT,
                    )
                    .unwrap();
                    continue;
                }
                if (HANGUL_S_BASE..HANGUL_S_BASE + HANGUL_S_COUNT).contains(&starter)
                    && (starter - HANGUL_S_BASE).is_multiple_of(HANGUL_T_COUNT)
                    && cp > HANGUL_T_BASE
                    && cp < HANGUL_T_BASE + HANGUL_T_COUNT
                {
                    out[si] = char::from_u32(starter + (cp - HANGUL_T_BASE)).unwrap();
                    continue;
                }
                if let Ok(i) = PY_COMPOSITION.binary_search_by_key(&(starter, cp), |e| e.0) {
                    out[si] = char::from_u32(PY_COMPOSITION[i].1).unwrap();
                    continue;
                }
            }
        }
        if cc == 0 {
            starter_idx = Some(out.len());
        }
        last_cc = cc;
        out.push(r);
    }
    out.into_iter().collect()
}
// 📌 符号化・復号
pub fn py_normalize_encoding(enc: &str) -> String {
    let e = enc.to_lowercase().replace('_', "-");
    match e.as_str() {
        "utf8" => "utf-8".to_string(),
        "us-ascii" => "ascii".to_string(),
        "latin1" | "iso-8859-1" | "iso8859-1" => "latin-1".to_string(),
        _ => e,
    }
}
pub fn py_backslash_escape(r: char) -> String {
    let cp = r as u32;
    if cp <= 0xff {
        format!("\\x{:02x}", cp)
    } else if cp <= 0xffff {
        format!("\\u{:04x}", cp)
    } else {
        format!("\\U{:08x}", cp)
    }
}
fn encode_error(enc: &str, r: char, pos: usize, reason: &str) -> ! {
    py_raise(
        "UnicodeEncodeError",
        &format!(
            "'{}' codec can't encode character '{}' in position {}: {}",
            enc,
            py_backslash_escape(r),
            pos,
            reason
        ),
    )
}
pub fn py_encode_str(s: &str, enc: &str, errors: &str) -> Vec<u8> {
    match py_normalize_encoding(enc).as_str() {
        "utf-8" => s.as_bytes().to_vec(),
        "utf-8-sig" => {
            let mut v = vec![0xEF, 0xBB, 0xBF];
            v.extend_from_slice(s.as_bytes());
            v
        }
        "ascii" | "latin-1" => {
            let limit = if py_normalize_encoding(enc) == "ascii" {
                128
            } else {
                256
            };
            let mut out = Vec::new();
            for (i, r) in s.chars().enumerate() {
                if (r as u32) < limit {
                    out.push(r as u8);
                    continue;
                }
                match errors {
                    "ignore" => {}
                    "replace" => out.push(b'?'),
                    "backslashreplace" => out.extend_from_slice(py_backslash_escape(r).as_bytes()),
                    "xmlcharrefreplace" => {
                        out.extend_from_slice(format!("&#{};", r as u32).as_bytes())
                    }
                    "namereplace" => {
                        out.extend_from_slice(format!("\\N{{U+{:04X}}}", r as u32).as_bytes())
                    }
                    _ => encode_error(enc, r, i, &format!("ordinal not in range({})", limit)),
                }
            }
            out
        }
        "utf-7" => py_encode_utf7(s),
        "punycode" => py_punycode_encode(s).into_bytes(),
        "utf-16" | "utf-16-le" | "utf-16-be" => {
            let be = py_normalize_encoding(enc) == "utf-16-be";
            let mut out = Vec::new();
            if py_normalize_encoding(enc) == "utf-16" {
                out.extend_from_slice(&[0xFF, 0xFE]);
            }
            for u in s.encode_utf16() {
                if be {
                    out.extend_from_slice(&u.to_be_bytes());
                } else {
                    out.extend_from_slice(&u.to_le_bytes());
                }
            }
            out
        }
        "utf-32" | "utf-32-le" | "utf-32-be" => {
            let be = py_normalize_encoding(enc) == "utf-32-be";
            let mut out = Vec::new();
            if py_normalize_encoding(enc) == "utf-32" {
                out.extend_from_slice(&[0xFF, 0xFE, 0, 0]);
            }
            for r in s.chars() {
                if be {
                    out.extend_from_slice(&(r as u32).to_be_bytes());
                } else {
                    out.extend_from_slice(&(r as u32).to_le_bytes());
                }
            }
            out
        }
        _ => py_raise("LookupError", &format!("unknown encoding: {}", enc)),
    }
}
fn decode_error(enc: &str, pos: usize, reason: &str) -> ! {
    py_raise(
        "UnicodeDecodeError",
        &format!(
            "'{}' codec can't decode byte in position {}: {}",
            enc, pos, reason
        ),
    )
}
pub fn py_decode_bytes(data: &[u8], enc: &str, errors: &str) -> String {
    match py_normalize_encoding(enc).as_str() {
        "utf-8" => py_decode_utf8(data, errors),
        "utf-8-sig" => {
            let d = if data.starts_with(&[0xEF, 0xBB, 0xBF]) {
                &data[3..]
            } else {
                data
            };
            py_decode_utf8(d, errors)
        }
        "ascii" => {
            let mut out = String::new();
            for (i, &b) in data.iter().enumerate() {
                if b < 128 {
                    out.push(b as char);
                    continue;
                }
                match errors {
                    "ignore" => {}
                    "replace" => out.push('\u{FFFD}'),
                    "backslashreplace" => out.push_str(&format!("\\x{:02x}", b)),
                    _ => decode_error("ascii", i, "ordinal not in range(128)"),
                }
            }
            out
        }
        "latin-1" => data.iter().map(|&b| b as char).collect(),
        "utf-7" => py_decode_utf7(data, errors),
        "punycode" => py_punycode_decode(&String::from_utf8_lossy(data)),
        "utf-16" | "utf-16-le" | "utf-16-be" => {
            let mut be = py_normalize_encoding(enc) == "utf-16-be";
            let mut d = data;
            if py_normalize_encoding(enc) == "utf-16" {
                if d.starts_with(&[0xFF, 0xFE]) {
                    d = &d[2..];
                } else if d.starts_with(&[0xFE, 0xFF]) {
                    be = true;
                    d = &d[2..];
                }
            }
            if !d.len().is_multiple_of(2) && errors == "strict" {
                decode_error(enc, d.len() - 1, "truncated data");
            }
            let units: Vec<u16> = d
                .chunks_exact(2)
                .map(|c| {
                    if be {
                        u16::from_be_bytes([c[0], c[1]])
                    } else {
                        u16::from_le_bytes([c[0], c[1]])
                    }
                })
                .collect();
            match String::from_utf16(&units) {
                Ok(s) => s,
                Err(_) => {
                    if errors == "replace" {
                        String::from_utf16_lossy(&units)
                    } else if errors == "ignore" {
                        char::decode_utf16(units).filter_map(|r| r.ok()).collect()
                    } else {
                        decode_error(enc, 0, "illegal UTF-16 surrogate")
                    }
                }
            }
        }
        "utf-32" | "utf-32-le" | "utf-32-be" => {
            let mut be = py_normalize_encoding(enc) == "utf-32-be";
            let mut d = data;
            if py_normalize_encoding(enc) == "utf-32" {
                if d.starts_with(&[0xFF, 0xFE, 0, 0]) {
                    d = &d[4..];
                } else if d.starts_with(&[0, 0, 0xFE, 0xFF]) {
                    be = true;
                    d = &d[4..];
                }
            }
            let mut out = String::new();
            for (i, c) in d.chunks_exact(4).enumerate() {
                let cp = if be {
                    u32::from_be_bytes([c[0], c[1], c[2], c[3]])
                } else {
                    u32::from_le_bytes([c[0], c[1], c[2], c[3]])
                };
                match char::from_u32(cp) {
                    Some(ch) => out.push(ch),
                    None => match errors {
                        "ignore" => {}
                        "replace" => out.push('\u{FFFD}'),
                        _ => decode_error(enc, i * 4, "illegal Unicode character"),
                    },
                }
            }
            out
        }
        _ => py_raise("LookupError", &format!("unknown encoding: {}", enc)),
    }
}
pub fn py_decode_utf8(data: &[u8], errors: &str) -> String {
    let mut out = String::new();
    let mut i = 0usize;
    while i < data.len() {
        match std::str::from_utf8(&data[i..]) {
            Ok(s) => {
                out.push_str(s);
                break;
            }
            Err(e) => {
                let valid = e.valid_up_to();
                out.push_str(unsafe { std::str::from_utf8_unchecked(&data[i..i + valid]) });
                let pos = i + valid;
                let bad_len = e.error_len().unwrap_or(data.len() - pos).max(1);
                match errors {
                    "ignore" => {}
                    "replace" => out.push('\u{FFFD}'),
                    "backslashreplace" => {
                        for &b in &data[pos..(pos + bad_len).min(data.len())] {
                            out.push_str(&format!("\\x{:02x}", b));
                        }
                    }
                    // 💡 surrogateescapeはRust文字列で表せないため私用領域へ逃がす
                    "surrogateescape" => {
                        for &b in &data[pos..(pos + bad_len).min(data.len())] {
                            out.push(char::from_u32(0xDC00 + b as u32).unwrap_or('\u{FFFD}'));
                        }
                    }
                    _ => decode_error("utf-8", pos, "invalid start byte"),
                }
                i = pos + bad_len;
            }
        }
    }
    out
}
// 📌 UTF-7
pub fn py_utf7_direct(r: char) -> bool {
    matches!(r, 'A'..='Z' | 'a'..='z' | '0'..='9' | '\'' | '(' | ')' | ',' | '-' | '.' | '/' | ':' | '?' | ' ' | '\t' | '\r' | '\n')
}
const B64: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
pub fn py_encode_utf7(s: &str) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    let mut buf: Vec<char> = Vec::new();
    let flush = |buf: &mut Vec<char>, out: &mut Vec<u8>| {
        if buf.is_empty() {
            return;
        }
        let mut bytes: Vec<u8> = Vec::new();
        for &r in buf.iter() {
            for u in r.encode_utf16(&mut [0u16; 2]) {
                bytes.extend_from_slice(&u.to_be_bytes());
            }
        }
        out.push(b'+');
        // 💡 base64（パディングなし）
        let mut acc: u32 = 0;
        let mut nbits = 0;
        for &b in &bytes {
            acc = (acc << 8) | b as u32;
            nbits += 8;
            while nbits >= 6 {
                nbits -= 6;
                out.push(B64[((acc >> nbits) & 63) as usize]);
            }
        }
        if nbits > 0 {
            out.push(B64[((acc << (6 - nbits)) & 63) as usize]);
        }
        out.push(b'-');
        buf.clear();
    };
    for r in s.chars() {
        if r == '+' {
            flush(&mut buf, &mut out);
            out.extend_from_slice(b"+-");
        } else if py_utf7_direct(r) {
            flush(&mut buf, &mut out);
            out.push(r as u8);
        } else {
            buf.push(r);
        }
    }
    flush(&mut buf, &mut out);
    out
}
pub fn py_decode_utf7(data: &[u8], errors: &str) -> String {
    let mut out = String::new();
    let mut i = 0usize;
    while i < data.len() {
        if data[i] == b'+' {
            if i + 1 < data.len() && data[i + 1] == b'-' {
                out.push('+');
                i += 2;
                continue;
            }
            let start = i + 1;
            let mut j = start;
            while j < data.len()
                && (data[j].is_ascii_alphanumeric() || data[j] == b'+' || data[j] == b'/')
            {
                j += 1;
            }
            let mut bytes: Vec<u8> = Vec::new();
            let mut acc: u32 = 0;
            let mut nbits = 0;
            for &c in &data[start..j] {
                let v = B64.iter().position(|&x| x == c).unwrap_or(0) as u32;
                acc = (acc << 6) | v;
                nbits += 6;
                if nbits >= 8 {
                    nbits -= 8;
                    bytes.push((acc >> nbits) as u8);
                }
            }
            let units: Vec<u16> = bytes
                .chunks_exact(2)
                .map(|c| u16::from_be_bytes([c[0], c[1]]))
                .collect();
            match String::from_utf16(&units) {
                Ok(s) => out.push_str(&s),
                Err(_) => {
                    if errors == "replace" {
                        out.push('\u{FFFD}');
                    } else if errors != "ignore" {
                        decode_error("utf-7", i, "illegal UTF-16 surrogate");
                    }
                }
            }
            i = if j < data.len() && data[j] == b'-' {
                j + 1
            } else {
                j
            };
        } else {
            out.push(data[i] as char);
            i += 1;
        }
    }
    out
}
// 📌 Punycode（RFC 3492）
pub fn py_puny_adapt(mut delta: i64, num_points: i64, first: bool) -> i64 {
    delta = if first { delta / 700 } else { delta / 2 };
    delta += delta / num_points;
    let mut k = 0;
    while delta > (36 - 1) * 26 / 2 {
        delta /= 36 - 1;
        k += 36;
    }
    k + (36 - 1 + 1) * delta / (delta + 38)
}
pub fn py_puny_digit(d: i64) -> u8 {
    if d < 26 {
        b'a' + d as u8
    } else {
        b'0' + (d - 26) as u8
    }
}
pub fn py_puny_value(c: u8) -> i64 {
    match c {
        b'a'..=b'z' => (c - b'a') as i64,
        b'A'..=b'Z' => (c - b'A') as i64,
        b'0'..=b'9' => (c - b'0') as i64 + 26,
        _ => -1,
    }
}
pub fn py_punycode_encode(s: &str) -> String {
    let input: Vec<char> = s.chars().collect();
    let mut out: String = input.iter().filter(|&&r| (r as u32) < 128).collect();
    let basic = out.chars().count() as i64;
    if basic > 0 && (basic as usize) < input.len() {
        out.push('-');
    }
    let mut n: i64 = 128;
    let mut delta: i64 = 0;
    let mut bias: i64 = 72;
    let mut handled = basic;
    while (handled as usize) < input.len() {
        let m = input
            .iter()
            .map(|&r| r as i64)
            .filter(|&cp| cp >= n)
            .min()
            .unwrap();
        delta += (m - n) * (handled + 1);
        n = m;
        for &r in &input {
            let cp = r as i64;
            if cp < n {
                delta += 1;
            }
            if cp == n {
                let mut q = delta;
                let mut k = 36;
                loop {
                    let t = if k <= bias {
                        1
                    } else if k >= bias + 26 {
                        26
                    } else {
                        k - bias
                    };
                    if q < t {
                        break;
                    }
                    out.push(py_puny_digit(t + (q - t) % (36 - t)) as char);
                    q = (q - t) / (36 - t);
                    k += 36;
                }
                out.push(py_puny_digit(q) as char);
                bias = py_puny_adapt(delta, handled + 1, handled == basic);
                delta = 0;
                handled += 1;
            }
        }
        delta += 1;
        n += 1;
    }
    out
}
pub fn py_punycode_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out: Vec<char> = Vec::new();
    let mut idx = 0usize;
    if let Some(pos) = s.rfind('-') {
        out = s[..pos].chars().collect();
        idx = pos + 1;
    }
    let mut n: i64 = 128;
    let mut i: i64 = 0;
    let mut bias: i64 = 72;
    while idx < bytes.len() {
        let oldi = i;
        let mut w: i64 = 1;
        let mut k = 36;
        loop {
            if idx >= bytes.len() {
                py_raise("UnicodeDecodeError", "punycode: truncated input");
            }
            let digit = py_puny_value(bytes[idx]);
            idx += 1;
            if digit < 0 {
                py_raise("UnicodeDecodeError", "punycode: invalid digit");
            }
            i += digit * w;
            let t = if k <= bias {
                1
            } else if k >= bias + 26 {
                26
            } else {
                k - bias
            };
            if digit < t {
                break;
            }
            w *= 36 - t;
            k += 36;
        }
        let out_len = out.len() as i64 + 1;
        bias = py_puny_adapt(i - oldi, out_len, oldi == 0);
        n += i / out_len;
        i %= out_len;
        let ch = char::from_u32(n as u32)
            .unwrap_or_else(|| py_raise("UnicodeDecodeError", "punycode: invalid code point"));
        out.insert(i as usize, ch);
        i += 1;
    }
    out.into_iter().collect()
}
// 📌 unicodedataモジュール登録
fn arg_str(v: &Value) -> String {
    match v.as_str() {
        Some(s) => s.to_string(),
        None => py_raise("TypeError", "expected str"),
    }
}
pub fn py_register_unicodedata_module(attrs: &mut HashMap<String, Value>) {
    attrs.insert("unidata_version".to_string(), v_str("15.0.0"));
    attrs.insert(
        "category".to_string(),
        v_func(
            "category",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                let s = arg_str(&args[0]);
                let mut it = s.chars();
                let c = it.next().unwrap_or_else(|| {
                    py_raise(
                        "TypeError",
                        "category() argument must be a unicode character",
                    )
                });
                if it.next().is_some() {
                    py_raise(
                        "TypeError",
                        "category() argument must be a unicode character",
                    );
                }
                v_str_owned(py_category(c))
            }),
        ),
    );
    attrs.insert(
        "normalize".to_string(),
        v_func(
            "normalize",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                v_str_owned(&py_normalize(&arg_str(&args[0]), &arg_str(&args[1])))
            }),
        ),
    );
    attrs.insert(
        "combining".to_string(),
        v_func(
            "combining",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                let s = arg_str(&args[0]);
                v_int(
                    s.chars()
                        .next()
                        .map(|c| py_combining_class(c) as i64)
                        .unwrap_or(0),
                )
            }),
        ),
    );
    attrs.insert(
        "is_normalized".to_string(),
        v_func(
            "is_normalized",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                let form = arg_str(&args[0]);
                let s = arg_str(&args[1]);
                Value::Bool(py_normalize(&form, &s) == s)
            }),
        ),
    );
    attrs.insert(
        "decomposition".to_string(),
        v_func(
            "decomposition",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                let s = arg_str(&args[0]);
                let cp = s.chars().next().map(|c| c as u32).unwrap_or(0);
                if let Some(d) = lookup_decomp(PY_DECOMP_CANONICAL, cp) {
                    return v_str_owned(
                        &d.iter()
                            .map(|x| format!("{:04X}", x))
                            .collect::<Vec<_>>()
                            .join(" "),
                    );
                }
                if let Some(d) = lookup_decomp(PY_DECOMP_COMPAT, cp) {
                    return v_str_owned(&format!(
                        "<compat> {}",
                        d.iter()
                            .map(|x| format!("{:04X}", x))
                            .collect::<Vec<_>>()
                            .join(" ")
                    ));
                }
                v_str("")
            }),
        ),
    );
}
