// 📌 Pythonの文字列メソッドと書式化
use crate::*;

// 💡 引数の取り出し補助
pub fn py_method_arg_str(args: &[Value], i: usize, method: &str) -> String {
    if i >= args.len() {
        py_raise("TypeError", &format!("{}() missing argument", method));
    }
    match args[i].as_str() {
        Some(s) => s.to_string(),
        None => py_raise(
            "TypeError",
            &format!(
                "{}() argument must be str, not {}",
                method,
                py_type_name(&args[i])
            ),
        ),
    }
}

// 💡 int引数の取り出し補助
pub fn py_arg_int(args: &[Value], i: usize, method: &str) -> i64 {
    if i >= args.len() {
        py_raise("TypeError", &format!("{}() missing argument", method));
    }
    if !py_is_int(&args[i]) {
        py_raise(
            "TypeError",
            &format!(
                "{}() argument must be int, not {}",
                method,
                py_type_name(&args[i])
            ),
        );
    }
    py_to_int64(&args[i])
}

// 💡 省略可能なint引数の取り出し補助
pub fn py_opt_int(args: &[Value], i: usize, def: i64, method: &str) -> i64 {
    if i >= args.len() || args[i].is_none() {
        return def;
    }
    py_arg_int(args, i, method)
}

// 💡 文字列を文字の列にする
pub fn py_runes(s: &str) -> Vec<char> {
    s.chars().collect()
}

// 💡 部分文字列の開始・終了位置をPython流に丸める
pub fn py_adjust_indices(mut start: i64, mut end: i64, length: i64) -> (i64, i64) {
    if end > length {
        end = length;
    } else if end < 0 {
        end += length;
        if end < 0 {
            end = 0;
        }
    }
    if start < 0 {
        start += length;
        if start < 0 {
            start = 0;
        }
    }
    (start, end)
}

// 📌 文字列メソッド
pub fn py_str_method(s: &str, name: &str, args: &[Value], kwargs: &Kwargs) -> Option<Value> {
    let result: Value = match name {
        "upper" => v_string(py_str_upper(s)),
        "lower" => v_string(py_str_lower(s)),
        "casefold" => v_string(py_str_casefold(s)),
        "title" => v_string(py_str_title(s)),
        "capitalize" => {
            let runes = py_runes(s);
            if runes.is_empty() {
                v_string(s.to_string())
            } else {
                let rest: String = runes[1..].iter().collect();
                v_string(format!(
                    "{}{}",
                    py_char_title(runes[0]),
                    py_str_lower(&rest)
                ))
            }
        }
        "swapcase" => {
            let runes = py_runes(s);
            let mut out = String::new();
            for r in &runes {
                if py_is_lower_rune(*r) {
                    out.push_str(&py_char_upper(*r));
                } else if py_is_upper_rune(*r) {
                    out.push_str(&py_char_lower(*r));
                } else {
                    out.push(*r);
                }
            }
            v_string(out)
        }
        "strip" | "lstrip" | "rstrip" => {
            let chars: Option<String> = if !args.is_empty() && !args[0].is_none() {
                Some(py_method_arg_str(args, 0, name))
            } else {
                None
            };
            let trimmed = match (&chars, name) {
                (Some(cs), "strip") => s.trim_matches(|r| cs.contains(r)),
                (Some(cs), "lstrip") => s.trim_start_matches(|r| cs.contains(r)),
                (Some(cs), _) => s.trim_end_matches(|r| cs.contains(r)),
                (None, "strip") => s.trim_matches(py_is_space_rune),
                (None, "lstrip") => s.trim_start_matches(py_is_space_rune),
                (None, _) => s.trim_end_matches(py_is_space_rune),
            };
            v_str_slice(trimmed)
        }
        "split" | "rsplit" => {
            let mut maxsplit: i64 = -1;
            let mut sep: Option<String> = None;
            if !args.is_empty() && !args[0].is_none() {
                let v = py_method_arg_str(args, 0, name);
                if v.is_empty() {
                    py_raise("ValueError", "empty separator");
                }
                sep = Some(v);
            }
            if args.len() > 1 {
                maxsplit = py_arg_int(args, 1, name);
            }
            if let Some(v) = kw_get(kwargs, "maxsplit") {
                maxsplit = py_to_int64(v);
            }
            let parts = py_split_str(s, sep.as_deref(), maxsplit, name == "rsplit");
            py_str_list(parts)
        }
        "splitlines" => {
            let keep = !args.is_empty() && py_truthy(&args[0]);
            py_str_list(py_split_lines(s, keep))
        }
        "join" => {
            if args.is_empty() {
                py_raise("TypeError", "join() missing argument");
            }
            let items = py_iter_items(&args[0]);
            let mut parts: Vec<String> = Vec::with_capacity(items.len());
            for (i, e) in items.iter().enumerate() {
                match e.as_str() {
                    Some(t) => parts.push(t.to_string()),
                    None => py_raise(
                        "TypeError",
                        &format!(
                            "sequence item {}: expected str instance, {} found",
                            i,
                            py_type_name(e)
                        ),
                    ),
                }
            }
            v_string(parts.join(s))
        }
        "replace" => {
            let old = py_method_arg_str(args, 0, name);
            let new_str = py_method_arg_str(args, 1, name);
            let mut count: i64 = -1;
            if args.len() > 2 {
                count = py_arg_int(args, 2, name);
            }
            if old.is_empty() {
                // 💡 空文字列の置換は各文字の間へ挿入する
                let mut out = String::new();
                let mut done: i64 = 0;
                for r in s.chars() {
                    if count < 0 || done < count {
                        out.push_str(&new_str);
                        done += 1;
                    }
                    out.push(r);
                }
                if count < 0 || done < count {
                    out.push_str(&new_str);
                }
                v_string(out)
            } else if count < 0 {
                v_string(s.replace(&old, &new_str))
            } else {
                v_string(s.replacen(&old, &new_str, count as usize))
            }
        }
        "startswith" | "endswith" => {
            let prefix = name == "startswith";
            if args.len() == 1
                || (args.len() == 2 && args[1].is_none())
                || (args.len() >= 3 && args[1].is_none() && args[2].is_none())
            {
                return Some(v_bool(py_has_affix(s, &args[0], prefix)));
            }
            if s.is_ascii() {
                let len = s.len() as i64;
                let start = py_opt_int(args, 1, 0, name);
                let end = py_opt_int(args, 2, len, name);
                let (start, end) = py_adjust_indices(start, end, len);
                if start > end {
                    return Some(v_bool(py_has_affix("", &args[0], prefix)));
                }
                return Some(v_bool(py_has_affix(
                    &s[start as usize..end as usize],
                    &args[0],
                    prefix,
                )));
            }
            let runes = py_runes(s);
            let start = py_opt_int(args, 1, 0, name);
            let end = py_opt_int(args, 2, runes.len() as i64, name);
            let (start, end) = py_adjust_indices(start, end, runes.len() as i64);
            if start > end {
                // 💡 Pythonは空の範囲として扱い、空文字列だけ一致する
                v_bool(py_has_affix("", &args[0], prefix))
            } else {
                let sub: String = runes[start as usize..end as usize].iter().collect();
                v_bool(py_has_affix(&sub, &args[0], prefix))
            }
        }
        "find" | "rfind" | "index" | "rindex" | "count" => {
            let sub = py_method_arg_str(args, 0, name);
            let owned_hay: String;
            let (start, end, hay): (i64, i64, &str) = if args.len() == 1
                || (args.len() == 2 && args[1].is_none())
                || (args.len() >= 3 && args[1].is_none() && args[2].is_none())
            {
                (0, 0, s)
            } else if s.is_ascii() {
                let len = s.len() as i64;
                let st = py_opt_int(args, 1, 0, name);
                let en = py_opt_int(args, 2, len, name);
                let (st, en) = py_adjust_indices(st, en, len);
                if st <= en {
                    (st, en, &s[st as usize..en as usize])
                } else {
                    (st, en, "")
                }
            } else {
                let runes = py_runes(s);
                let st = py_opt_int(args, 1, 0, name);
                let en = py_opt_int(args, 2, runes.len() as i64, name);
                let (st, en) = py_adjust_indices(st, en, runes.len() as i64);
                owned_hay = if st <= en {
                    runes[st as usize..en as usize].iter().collect()
                } else {
                    String::new()
                };
                (st, en, owned_hay.as_str())
            };
            match name {
                "count" => {
                    if sub.is_empty() {
                        if start > end {
                            v_int(0)
                        } else {
                            let n = if hay.is_ascii() {
                                hay.len()
                            } else {
                                hay.chars().count()
                            };
                            v_int(n as i64 + 1)
                        }
                    } else {
                        v_int(hay.matches(&sub).count() as i64)
                    }
                }
                "find" | "index" => match hay.find(&sub) {
                    None => {
                        if name == "index" {
                            py_raise("ValueError", "substring not found");
                        }
                        v_int(-1)
                    }
                    Some(idx) => {
                        let off = if hay.is_ascii() {
                            idx
                        } else {
                            hay[..idx].chars().count()
                        };
                        v_int(start + off as i64)
                    }
                },
                _ => match hay.rfind(&sub) {
                    None => {
                        if name == "rindex" {
                            py_raise("ValueError", "substring not found");
                        }
                        v_int(-1)
                    }
                    Some(idx) => {
                        let off = if hay.is_ascii() {
                            idx
                        } else {
                            hay[..idx].chars().count()
                        };
                        v_int(start + off as i64)
                    }
                },
            }
        }
        "partition" | "rpartition" => {
            let sep = py_method_arg_str(args, 0, name);
            if sep.is_empty() {
                py_raise("ValueError", "empty separator");
            }
            let idx = if name == "partition" {
                s.find(&sep)
            } else {
                s.rfind(&sep)
            };
            match idx {
                None => {
                    if name == "partition" {
                        v_tuple(vec![v_string(s.to_string()), v_str(""), v_str("")])
                    } else {
                        v_tuple(vec![v_str(""), v_str(""), v_string(s.to_string())])
                    }
                }
                Some(idx) => v_tuple(vec![
                    v_string(s[..idx].to_string()),
                    v_string(sep.clone()),
                    v_string(s[idx + sep.len()..].to_string()),
                ]),
            }
        }
        "removeprefix" => {
            let p = py_method_arg_str(args, 0, name);
            v_str_slice(s.strip_prefix(&p).unwrap_or(s))
        }
        "removesuffix" => {
            let p = py_method_arg_str(args, 0, name);
            v_str_slice(s.strip_suffix(&p).unwrap_or(s))
        }
        "center" | "ljust" | "rjust" => {
            let width = py_arg_int(args, 0, name);
            let mut fill = " ".to_string();
            if args.len() > 1 {
                fill = py_method_arg_str(args, 1, name);
                if fill.chars().count() != 1 {
                    py_raise(
                        "TypeError",
                        "The fill character must be exactly one character long",
                    );
                }
            }
            let n = if s.is_ascii() {
                s.len() as i64
            } else {
                s.chars().count() as i64
            };
            if width <= n {
                v_string(s.to_string())
            } else {
                let pad = (width - n) as usize;
                match name {
                    "ljust" => v_string(format!("{}{}", s, fill.repeat(pad))),
                    "rjust" => v_string(format!("{}{}", fill.repeat(pad), s)),
                    _ => {
                        let left = pad / 2 + ((pad as i64 & width & 1) as usize);
                        v_string(format!(
                            "{}{}{}",
                            fill.repeat(left),
                            s,
                            fill.repeat(pad - left)
                        ))
                    }
                }
            }
        }
        "zfill" => {
            let width = py_arg_int(args, 0, name);
            let n = if s.is_ascii() {
                s.len() as i64
            } else {
                s.chars().count() as i64
            };
            if width <= n {
                v_string(s.to_string())
            } else if let Some(first @ ('+' | '-')) = s.chars().next() {
                v_string(format!(
                    "{}{}{}",
                    first,
                    "0".repeat((width - n) as usize),
                    &s[1..]
                ))
            } else {
                v_string(format!("{}{}", "0".repeat((width - n) as usize), s))
            }
        }
        "expandtabs" => {
            let mut tabsize: i64 = 8;
            if !args.is_empty() {
                tabsize = py_arg_int(args, 0, name);
            }
            let mut out = String::new();
            let mut col: i64 = 0;
            for r in s.chars() {
                match r {
                    '\t' => {
                        if tabsize > 0 {
                            let n = tabsize - col % tabsize;
                            out.push_str(&" ".repeat(n as usize));
                            col += n;
                        }
                    }
                    '\n' | '\r' => {
                        out.push(r);
                        col = 0;
                    }
                    _ => {
                        out.push(r);
                        col += 1;
                    }
                }
            }
            v_string(out)
        }
        "isalpha" | "isdigit" | "isdecimal" | "isnumeric" | "isalnum" | "isspace" | "islower"
        | "isupper" | "istitle" | "isidentifier" | "isprintable" | "isascii" => {
            v_bool(py_str_predicate(s, name))
        }
        "encode" => {
            let mut enc = "utf-8".to_string();
            if !args.is_empty() {
                enc = py_method_arg_str(args, 0, name);
            }
            let mut errors = "strict".to_string();
            if args.len() > 1 {
                errors = py_method_arg_str(args, 1, name);
            }
            v_bytes(py_encode_str(s, &enc, &errors))
        }
        "format" => v_string(py_str_format(s, args, kwargs)),
        "format_map" => {
            if args.is_empty() {
                py_raise("TypeError", "format_map() missing argument");
            }
            let d = match &args[0] {
                Value::Dict(d) => d.clone(),
                _ => py_raise("TypeError", "format_map() argument must be a dict"),
            };
            let mut kw: Kwargs = Vec::new();
            {
                let dd = d.borrow();
                for k in &dd.keys {
                    if let Some(ks) = k.as_str() {
                        if let Some(v) = dd.vals.get(&py_key_id(k)) {
                            kw.push((ks.to_string(), v.clone()));
                        }
                    }
                }
            }
            v_string(py_str_format(s, &[], &kw))
        }
        _ => return None,
    };
    Some(result)
}

// 💡 startswith・endswithの接頭辞・接尾辞判定
pub fn py_has_affix(sub: &str, affix: &Value, prefix: bool) -> bool {
    match affix {
        Value::Str(_) => {
            let a = affix.as_str().unwrap_or("");
            if prefix {
                sub.starts_with(a)
            } else {
                sub.ends_with(a)
            }
        }
        Value::Tuple(items) => {
            for e in items.iter() {
                if py_has_affix(sub, e, prefix) {
                    return true;
                }
            }
            false
        }
        _ => py_raise(
            "TypeError",
            "startswith first arg must be str or a tuple of str",
        ),
    }
}

// 💡 文字列の列をリスト値にする
pub fn py_str_list(parts: Vec<String>) -> Value {
    v_list(parts.into_iter().map(v_string).collect())
}

// 💡 Pythonのsplit（区切りなしは空白列で分割し空要素を除く）
pub fn py_split_str(s: &str, sep: Option<&str>, maxsplit: i64, right: bool) -> Vec<String> {
    let sep = match sep {
        None => {
            // 💡 空白分割
            let runes = py_runes(s);
            if !right {
                let mut parts: Vec<String> = Vec::new();
                let mut i = 0usize;
                while i < runes.len() {
                    while i < runes.len() && py_is_space_rune(runes[i]) {
                        i += 1;
                    }
                    if i >= runes.len() {
                        break;
                    }
                    if maxsplit >= 0 && parts.len() as i64 == maxsplit {
                        parts.push(runes[i..].iter().collect());
                        return parts;
                    }
                    let mut j = i;
                    while j < runes.len() && !py_is_space_rune(runes[j]) {
                        j += 1;
                    }
                    parts.push(runes[i..j].iter().collect());
                    i = j;
                }
                return parts;
            }
            let mut parts: Vec<String> = Vec::new();
            let mut i = runes.len();
            while i > 0 {
                while i > 0 && py_is_space_rune(runes[i - 1]) {
                    i -= 1;
                }
                if i == 0 {
                    break;
                }
                if maxsplit >= 0 && parts.len() as i64 == maxsplit {
                    parts.insert(0, runes[..i].iter().collect());
                    return parts;
                }
                let mut j = i;
                while j > 0 && !py_is_space_rune(runes[j - 1]) {
                    j -= 1;
                }
                parts.insert(0, runes[j..i].iter().collect());
                i = j;
            }
            return parts;
        }
        Some(v) => v,
    };
    if maxsplit < 0 {
        return s.split(sep).map(|p| p.to_string()).collect();
    }
    if right {
        let parts: Vec<String> = s.split(sep).map(|p| p.to_string()).collect();
        if parts.len() as i64 <= maxsplit + 1 {
            return parts;
        }
        let cut = parts.len() - maxsplit as usize;
        let head = parts[..cut].join(sep);
        let mut out = vec![head];
        out.extend_from_slice(&parts[cut..]);
        return out;
    }
    s.splitn(maxsplit as usize + 1, sep)
        .map(|p| p.to_string())
        .collect()
}

// 💡 Pythonのsplitlines（多種の行境界）
pub fn py_split_lines(s: &str, keep: bool) -> Vec<String> {
    let runes = py_runes(s);
    let mut parts: Vec<String> = Vec::new();
    let mut start = 0usize;
    let mut i = 0usize;
    while i < runes.len() {
        let r = runes[i];
        if matches!(
            r,
            '\r' | '\n'
                | '\u{b}'
                | '\u{c}'
                | '\u{1c}'
                | '\u{1d}'
                | '\u{1e}'
                | '\u{85}'
                | '\u{2028}'
                | '\u{2029}'
        ) {
            let mut end = i + 1;
            if r == '\r' && end < runes.len() && runes[end] == '\n' {
                end += 1;
            }
            if keep {
                parts.push(runes[start..end].iter().collect());
            } else {
                parts.push(runes[start..i].iter().collect());
            }
            start = end;
            i = end;
            continue;
        }
        i += 1;
    }
    if start < runes.len() {
        parts.push(runes[start..].iter().collect());
    }
    parts
}

// 📌 書式化（format() / f-string / str.format の共通部）
// 💡 書式指定 [[fill]align][sign][#][0][width][grouping][.prec][type]
pub fn py_format_value(v: &Value, spec: &str) -> String {
    if spec.is_empty() {
        return py_str(v);
    }
    // 💡 日時・Decimalは専用処理
    if let Value::DateTime(d) = v {
        return datetime_strftime(d, spec);
    }
    if let Value::Decimal(d) = v {
        return decimal_format(d, spec);
    }
    let (fill, mut align, sign, alt, zero, width, grouping, prec, typ) = py_parse_format_spec(spec);
    if typ == "s" || typ.is_empty() {
        if v.as_str().is_some() || typ == "s" {
            let mut text = py_str(v);
            if prec >= 0 {
                let r = py_runes(&text);
                if (prec as usize) < r.len() {
                    text = r[..prec as usize].iter().collect();
                }
            }
            if align == 0 {
                align = b'<';
            }
            return py_pad(&text, width, fill, align, "");
        }
    }
    // 💡 数値書式
    if py_is_number(v) {
        return py_format_number(v, fill, align, sign, alt, zero, width, grouping, prec, &typ);
    }
    py_raise(
        "ValueError",
        &format!(
            "Unknown format code '{}' for object of type '{}'",
            typ,
            py_type_name(v)
        ),
    )
}

// 💡 書式指定の解析
pub fn py_parse_format_spec(spec: &str) -> (char, u8, u8, bool, bool, i64, u8, i64, String) {
    let runes = py_runes(spec);
    let mut i = 0usize;
    let mut fill = ' ';
    let mut align: u8 = 0;
    let mut sign: u8 = 0;
    let mut alt = false;
    let mut zero = false;
    let mut width: i64 = 0;
    let mut grouping: u8 = 0;
    let mut prec: i64 = -1;
    let mut typ = String::new();
    // 💡 [[fill]align]
    if runes.len() >= 2 && "<>^=".contains(runes[1]) {
        fill = runes[0];
        align = runes[1] as u8;
        i = 2;
    } else if !runes.is_empty() && "<>^=".contains(runes[0]) {
        align = runes[0] as u8;
        i = 1;
    }
    if i < runes.len() && "+- ".contains(runes[i]) {
        sign = runes[i] as u8;
        i += 1;
    }
    if i < runes.len() && runes[i] == '#' {
        alt = true;
        i += 1;
    }
    if i < runes.len() && runes[i] == '0' {
        zero = true;
        i += 1;
    }
    let start = i;
    while i < runes.len() && runes[i].is_ascii_digit() {
        i += 1;
    }
    if i > start {
        let w: String = runes[start..i].iter().collect();
        width = w.parse().unwrap_or(0);
    }
    if i < runes.len() && (runes[i] == ',' || runes[i] == '_') {
        grouping = runes[i] as u8;
        i += 1;
    }
    if i < runes.len() && runes[i] == '.' {
        i += 1;
        let start = i;
        while i < runes.len() && runes[i].is_ascii_digit() {
            i += 1;
        }
        if i == start {
            py_raise("ValueError", "Format specifier missing precision");
        }
        let p: String = runes[start..i].iter().collect();
        prec = p.parse().unwrap_or(0);
    }
    if i < runes.len() {
        typ = runes[i..].iter().collect();
        if typ.chars().count() != 1 {
            py_raise(
                "ValueError",
                &format!("Invalid format specifier '{}'", spec),
            );
        }
    }
    (fill, align, sign, alt, zero, width, grouping, prec, typ)
}

// 💡 幅に合わせて埋める
pub fn py_pad(text: &str, width: i64, fill: char, align: u8, sign_part: &str) -> String {
    let n = text.chars().count() as i64 + sign_part.chars().count() as i64;
    if width <= n {
        return format!("{}{}", sign_part, text);
    }
    let pad = (width - n) as usize;
    let fill_s = fill.to_string();
    match align {
        b'<' => format!("{}{}{}", sign_part, text, fill_s.repeat(pad)),
        b'^' => {
            let left = pad / 2;
            format!(
                "{}{}{}{}",
                fill_s.repeat(left),
                sign_part,
                text,
                fill_s.repeat(pad - left)
            )
        }
        b'=' => format!("{}{}{}", sign_part, fill_s.repeat(pad), text),
        // 💡 既定は右寄せ
        _ => format!("{}{}{}", fill_s.repeat(pad), sign_part, text),
    }
}

// 💡 整数部への桁区切り
pub fn py_group_digits(int_part: &str, grouping: u8) -> String {
    if grouping == 0 {
        return int_part.to_string();
    }
    // 💡 指数表記・16進などは対象外として呼び出し側で分ける
    let mut n = int_part.len();
    if n <= 3 {
        return int_part.to_string();
    }
    let mut parts: Vec<String> = Vec::new();
    while n > 3 {
        parts.insert(0, int_part[n - 3..n].to_string());
        n -= 3;
    }
    parts.insert(0, int_part[..n].to_string());
    parts.join(&(grouping as char).to_string())
}

// 💡 数値書式の本体
#[allow(clippy::too_many_arguments)]
pub fn py_format_number(
    v: &Value,
    mut fill: char,
    mut align: u8,
    sign: u8,
    alt: bool,
    zero: bool,
    width: i64,
    grouping: u8,
    prec: i64,
    typ_in: &str,
) -> String {
    let is_float_val = matches!(v, Value::Float(_));
    let mut typ = typ_in.to_string();
    if typ.is_empty() {
        if is_float_val {
            typ = "g".to_string();
            if prec < 0 {
                // 💡 既定のfloat書式はrepr相当（ただし指数は2桁）
                let f = match v {
                    Value::Float(f) => *f,
                    _ => 0.0,
                };
                let mut text = py_float_repr(f);
                let mut sign_part = String::new();
                if let Some(rest) = text.strip_prefix('-') {
                    sign_part = "-".to_string();
                    text = rest.to_string();
                } else if sign == b'+' {
                    sign_part = "+".to_string();
                } else if sign == b' ' {
                    sign_part = " ".to_string();
                }
                if grouping != 0 {
                    text = py_group_float_text(&text, grouping);
                }
                if zero && align == 0 {
                    align = b'=';
                    fill = '0';
                }
                if align == 0 {
                    align = b'>';
                }
                return py_pad(&text, width, fill, align, &sign_part);
            }
        } else {
            typ = "d".to_string();
        }
    }
    let mut neg: bool;
    let mut body: String;
    let mut prefix = String::new();
    match typ.as_str() {
        "d" | "b" | "o" | "x" | "X" | "c" => {
            if is_float_val {
                py_raise(
                    "ValueError",
                    &format!("Unknown format code '{}' for object of type 'float'", typ),
                );
            }
            let n = py_to_big(v);
            if typ == "c" {
                if n.sign < 0 || n.cmp_big(&BigInt::from_i64(0x110000)) != std::cmp::Ordering::Less
                {
                    py_raise("OverflowError", "%c arg not in range(0x110000)");
                }
                // 💡 サロゲートはGo版と同じく置換文字になる
                let c = char::from_u32(n.to_i64().unwrap_or(0) as u32).unwrap_or('\u{fffd}');
                body = c.to_string();
                if align == 0 {
                    align = b'>';
                }
                return py_pad(&body, width, fill, align, "");
            }
            neg = n.sign < 0;
            let mag = n.abs();
            let base: u32 = match typ.as_str() {
                "d" => 10,
                "b" => 2,
                "o" => 8,
                _ => 16,
            };
            body = mag.to_string_radix(base);
            if typ == "X" {
                body = body.to_uppercase();
            }
            if prec >= 0 {
                py_raise(
                    "ValueError",
                    "Precision not allowed in integer format specifier",
                );
            }
            if alt {
                prefix = match typ.as_str() {
                    "b" => "0b".to_string(),
                    "o" => "0o".to_string(),
                    "x" => "0x".to_string(),
                    "X" => "0X".to_string(),
                    _ => String::new(),
                };
            }
            if grouping != 0 && typ == "d" {
                body = py_group_digits(&body, grouping);
            } else if grouping == b'_' && typ != "d" {
                body = py_group_base(&body, b'_');
            }
        }
        "e" | "E" | "f" | "F" | "g" | "G" | "%" => {
            let f = py_to_float(v);
            neg = (f.is_sign_negative() && f != 0.0) || f < 0.0;
            if f.is_nan() {
                body = "nan".to_string();
                neg = false;
            } else if f.is_infinite() {
                body = "inf".to_string();
            } else {
                let mut p = prec;
                match typ.as_str() {
                    "e" | "E" => {
                        if p < 0 {
                            p = 6;
                        }
                        body = py_format_exp(f.abs(), p, typ == "E");
                    }
                    "f" | "F" => {
                        if p < 0 {
                            p = 6;
                        }
                        body = py_format_fixed(f.abs(), p);
                    }
                    "%" => {
                        if p < 0 {
                            p = 6;
                        }
                        body = format!("{}%", py_format_fixed(f.abs() * 100.0, p));
                    }
                    _ => {
                        if p < 0 {
                            p = 6;
                        }
                        if p == 0 {
                            p = 1;
                        }
                        body = py_format_general(f.abs(), p, alt, typ == "G");
                    }
                }
                if grouping != 0 {
                    body = py_group_float_text(&body, grouping);
                }
            }
            if typ == "E" || typ == "F" || typ == "G" {
                body = body.to_uppercase();
            }
        }
        _ => {
            py_raise(
                "ValueError",
                &format!(
                    "Unknown format code '{}' for object of type '{}'",
                    typ,
                    py_type_name(v)
                ),
            );
        }
    }
    let mut sign_part = String::new();
    if neg {
        sign_part.push('-');
    } else if sign == b'+' {
        sign_part.push('+');
    } else if sign == b' ' {
        sign_part.push(' ');
    }
    sign_part.push_str(&prefix);
    if zero && align == 0 {
        align = b'=';
        fill = '0';
    }
    if align == 0 {
        align = b'>';
    }
    py_pad(&body, width, fill, align, &sign_part)
}

// 💡 2進・8進・16進の4桁区切り
pub fn py_group_base(body: &str, sep: u8) -> String {
    let mut n = body.len();
    if n <= 4 {
        return body.to_string();
    }
    let mut parts: Vec<String> = Vec::new();
    while n > 4 {
        parts.insert(0, body[n - 4..n].to_string());
        n -= 4;
    }
    parts.insert(0, body[..n].to_string());
    parts.join(&(sep as char).to_string())
}

// 💡 float表記の整数部だけに桁区切りを入れる
pub fn py_group_float_text(text_in: &str, grouping: u8) -> String {
    let mut text = text_in.to_string();
    let mut suffix = String::new();
    if let Some(rest) = text.strip_suffix('%') {
        suffix = "%".to_string();
        text = rest.to_string();
    }
    let mut exp_part = String::new();
    if let Some(idx) = text.find(['e', 'E']) {
        exp_part = text[idx..].to_string();
        text = text[..idx].to_string();
    }
    match text.split_once('.') {
        Some((int_part, frac_part)) => {
            format!(
                "{}.{}{}{}",
                py_group_digits(int_part, grouping),
                frac_part,
                exp_part,
                suffix
            )
        }
        None => {
            format!("{}{}{}", py_group_digits(&text, grouping), exp_part, suffix)
        }
    }
}

// 💡 指数表記（Pythonは指数を符号＋2桁以上で書く）
pub fn py_format_exp(f: f64, prec: i64, upper: bool) -> String {
    let s = format!("{:.*e}", prec as usize, f);
    let (mant, exp_str) = s.split_once('e').unwrap_or((&s, "0"));
    let exp: i64 = exp_str.parse().unwrap_or(0);
    let e = if upper { "E" } else { "e" };
    let sign = if exp < 0 { "-" } else { "+" };
    format!("{}{}{}{:02}", mant, e, sign, exp.abs())
}

// 💡 固定小数点表記（最近接偶数丸め）
pub fn py_format_fixed(f: f64, prec: i64) -> String {
    format!("{:.*}", prec as usize, f)
}

// 💡 g書式（有効桁数・末尾ゼロ除去・指数閾値）
pub fn py_format_general(f: f64, prec: i64, alt: bool, upper: bool) -> String {
    if f == 0.0 {
        if alt {
            return format!("0.{}", "0".repeat((prec - 1).max(0) as usize));
        }
        return "0".to_string();
    }
    // 💡 丸めで桁が繰り上がる場合に備え指数表記から求め直す
    let s = format!("{:.*e}", (prec - 1) as usize, f);
    let exp: i64 = s
        .split_once('e')
        .and_then(|(_, e)| e.parse().ok())
        .unwrap_or(0);
    if exp < -4 || exp >= prec {
        let mut body = py_format_exp(f, prec - 1, upper);
        if !alt {
            let e_char = if upper { 'E' } else { 'e' };
            if let Some((mant, rest)) = body.split_once(e_char) {
                let mant = mant.trim_end_matches('0').trim_end_matches('.');
                body = format!("{}{}{}", mant, e_char, rest);
            }
        }
        return body;
    }
    let decimals = prec - 1 - exp;
    let mut body = py_format_fixed(f, decimals);
    if !alt {
        body = body.trim_end_matches('0').trim_end_matches('.').to_string();
    }
    body
}

// 📌 str.format（{} {0} {name} {0.attr} {0[key]} !r !s !a 変換）
pub fn py_str_format(format: &str, args: &[Value], kwargs: &Kwargs) -> String {
    let mut out = String::new();
    let runes = py_runes(format);
    let mut auto_index: usize = 0;
    let mut manual = false;
    let mut auto = false;
    let mut i = 0usize;
    while i < runes.len() {
        let c = runes[i];
        if c == '{' {
            if i + 1 < runes.len() && runes[i + 1] == '{' {
                out.push('{');
                i += 2;
                continue;
            }
            // 💡 対応する } を探す（書式指定内の入れ子 {} に対応）
            let mut depth = 1i64;
            let mut j = i + 1;
            while j < runes.len() && depth > 0 {
                if runes[j] == '{' {
                    depth += 1;
                } else if runes[j] == '}' {
                    depth -= 1;
                }
                j += 1;
            }
            if depth != 0 {
                py_raise("ValueError", "Single '{' encountered in format string");
            }
            let field: String = runes[i + 1..j - 1].iter().collect();
            out.push_str(&py_format_field(
                &field,
                args,
                kwargs,
                &mut auto_index,
                &mut manual,
                &mut auto,
            ));
            i = j;
            continue;
        }
        if c == '}' {
            if i + 1 < runes.len() && runes[i + 1] == '}' {
                out.push('}');
                i += 2;
                continue;
            }
            py_raise("ValueError", "Single '}' encountered in format string");
        }
        out.push(c);
        i += 1;
    }
    out
}

// 💡 str.formatのフィールド1件を解決する
pub fn py_format_field(
    field: &str,
    args: &[Value],
    kwargs: &Kwargs,
    auto_index: &mut usize,
    manual: &mut bool,
    auto: &mut bool,
) -> String {
    // 💡 変換 !r と書式指定 :... を分ける
    let mut name_part = field.to_string();
    let mut conv: u8 = 0;
    let mut spec = String::new();
    // 💡 最初の ! または : の位置（[] の中は除く）
    let mut depth = 0i64;
    'scan: for (idx, r) in field.char_indices() {
        match r {
            '[' => depth += 1,
            ']' => depth -= 1,
            '!' => {
                if depth == 0 && conv == 0 && spec.is_empty() {
                    name_part = field[..idx].to_string();
                    let mut rest = &field[idx + 1..];
                    if !rest.is_empty() {
                        conv = rest.as_bytes()[0];
                        rest = &rest[1..];
                    }
                    if let Some(s) = rest.strip_prefix(':') {
                        spec = s.to_string();
                    } else if !rest.is_empty() {
                        py_raise("ValueError", "expected ':' after conversion type");
                    }
                    break 'scan;
                }
            }
            ':' => {
                if depth == 0 {
                    name_part = field[..idx].to_string();
                    spec = field[idx + 1..].to_string();
                    break 'scan;
                }
            }
            _ => {}
        }
    }
    // 💡 書式指定内の入れ子フィールドを先に解決する
    if spec.contains('{') {
        spec = py_str_format(&spec, args, kwargs);
    }
    // 💡 名前部: 空 / 数値 / キーワード ＋ .attr / [key] の連鎖
    let rest = name_part.clone();
    // 💡 最初の . または [ までが先頭
    let mut head = rest.clone();
    let mut tail = String::new();
    for (idx, r) in rest.char_indices() {
        if r == '.' || r == '[' {
            head = rest[..idx].to_string();
            tail = rest[idx..].to_string();
            break;
        }
    }
    let mut value: Value;
    if head.is_empty() {
        if *manual {
            py_raise(
                "ValueError",
                "cannot switch from manual field specification to automatic field numbering",
            );
        }
        *auto = true;
        let idx = *auto_index;
        *auto_index += 1;
        if idx >= args.len() {
            py_raise(
                "IndexError",
                &format!(
                    "Replacement index {} out of range for positional args tuple",
                    idx
                ),
            );
        }
        value = args[idx].clone();
    } else if is_all_digits(&head) {
        if *auto {
            py_raise(
                "ValueError",
                "cannot switch from automatic field numbering to manual field specification",
            );
        }
        *manual = true;
        let idx: usize = head.parse().unwrap_or(usize::MAX);
        if idx >= args.len() {
            py_raise(
                "IndexError",
                &format!(
                    "Replacement index {} out of range for positional args tuple",
                    head
                ),
            );
        }
        value = args[idx].clone();
    } else {
        match kw_get(kwargs, &head) {
            Some(v) => value = v.clone(),
            None => {
                let e = py_exc("KeyError", "");
                if let Value::Obj(o) = &e {
                    let mut oo = o.borrow_mut();
                    oo.fields
                        .insert("args".to_string(), v_tuple(vec![v_string(head.clone())]));
                    oo.fields.insert(
                        "__str__".to_string(),
                        v_string(py_repr(&v_string(head.clone()))),
                    );
                }
                py_raise_value(e);
            }
        }
    }
    while !tail.is_empty() {
        if tail.starts_with('.') {
            let bytes = tail.as_bytes();
            let mut end = 1usize;
            while end < tail.len() && bytes[end] != b'.' && bytes[end] != b'[' {
                end += 1;
            }
            value = py_attr(&value, &tail[1..end]);
            tail = tail[end..].to_string();
        } else {
            let end = match tail.find(']') {
                Some(e) => e,
                None => py_raise("ValueError", "expected ']' before end of string"),
            };
            let key = tail[1..end].to_string();
            if is_all_digits(&key) {
                let n: i64 = key.parse().unwrap_or(0);
                value = py_subscript(&value, &v_int(n));
            } else {
                value = py_subscript(&value, &v_string(key.clone()));
            }
            tail = tail[end + 1..].to_string();
        }
    }
    match conv {
        b'r' => value = v_string(py_repr(&value)),
        b's' => value = v_string(py_str(&value)),
        b'a' => value = v_string(py_ascii_repr(&value)),
        0 => {}
        _ => {
            py_raise(
                "ValueError",
                &format!("Unknown conversion specifier {}", conv as char),
            );
        }
    }
    py_format_value(&value, &spec)
}

// 💡 全てASCII数字かどうか
pub fn is_all_digits(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit())
}

// 💡 ascii()相当のrepr
pub fn py_ascii_repr(v: &Value) -> String {
    let r = py_repr(v);
    let mut out = String::new();
    for c in r.chars() {
        let code = c as u32;
        if code < 128 {
            out.push(c);
        } else if code <= 0xffff {
            out.push_str(&format!("\\u{:04x}", code));
        } else {
            out.push_str(&format!("\\U{:08x}", code));
        }
    }
    out
}

// 💡 %書式（printf形式）
pub fn py_percent_format(format: &str, arg: &Value) -> String {
    let args: Vec<Value>;
    let mut mapping: Option<Vec<(String, Value)>> = None;
    match arg {
        Value::Dict(d) => {
            let mut m: Vec<(String, Value)> = Vec::new();
            {
                let dd = d.borrow();
                for k in &dd.keys {
                    if let Some(ks) = k.as_str() {
                        if let Some(v) = dd.vals.get(&py_key_id(k)) {
                            m.push((ks.to_string(), v.clone()));
                        }
                    }
                }
            }
            mapping = Some(m);
            args = vec![arg.clone()];
        }
        Value::Tuple(items) => {
            args = items.as_ref().clone();
        }
        _ => {
            args = vec![arg.clone()];
        }
    }
    let mut out = String::new();
    let runes = py_runes(format);
    let mut arg_index = 0usize;
    let mut i = 0usize;
    while i < runes.len() {
        if runes[i] != '%' {
            out.push(runes[i]);
            i += 1;
            continue;
        }
        i += 1;
        if i < runes.len() && runes[i] == '%' {
            out.push('%');
            i += 1;
            continue;
        }
        // 💡 %(name)s 形式
        let mut value: Option<Value> = None;
        if i < runes.len() && runes[i] == '(' {
            let mut end = i + 1;
            while end < runes.len() && runes[end] != ')' {
                end += 1;
            }
            if end >= runes.len() {
                py_raise("ValueError", "incomplete format key");
            }
            let key: String = runes[i + 1..end].iter().collect();
            let m = match &mapping {
                Some(m) => m,
                None => py_raise("TypeError", "format requires a mapping"),
            };
            match m.iter().find(|(k, _)| *k == key) {
                Some((_, v)) => value = Some(v.clone()),
                None => {
                    let e = py_exc("KeyError", "");
                    if let Value::Obj(o) = &e {
                        let mut oo = o.borrow_mut();
                        oo.fields
                            .insert("args".to_string(), v_tuple(vec![v_string(key.clone())]));
                        oo.fields.insert(
                            "__str__".to_string(),
                            v_string(py_repr(&v_string(key.clone()))),
                        );
                    }
                    py_raise_value(e);
                }
            }
            i = end + 1;
        }
        // 💡 フラグ・幅・精度
        let mut flags = String::new();
        while i < runes.len() && "#0- +".contains(runes[i]) {
            flags.push(runes[i]);
            i += 1;
        }
        let mut width: i64 = -1;
        if i < runes.len() && runes[i] == '*' {
            i += 1;
            if arg_index >= args.len() {
                py_raise("TypeError", "not enough arguments for format string");
            }
            width = py_to_int64(&args[arg_index]);
            arg_index += 1;
        } else {
            let start = i;
            while i < runes.len() && runes[i].is_ascii_digit() {
                i += 1;
            }
            if i > start {
                let w: String = runes[start..i].iter().collect();
                width = w.parse().unwrap_or(0);
            }
        }
        let mut prec: i64 = -1;
        if i < runes.len() && runes[i] == '.' {
            i += 1;
            if i < runes.len() && runes[i] == '*' {
                i += 1;
                prec = py_to_int64(&args[arg_index]);
                arg_index += 1;
            } else {
                let start = i;
                while i < runes.len() && runes[i].is_ascii_digit() {
                    i += 1;
                }
                if i > start {
                    let p: String = runes[start..i].iter().collect();
                    prec = p.parse().unwrap_or(0);
                } else {
                    prec = 0;
                }
            }
        }
        // 💡 長さ修飾子は読み飛ばす
        while i < runes.len() && "hlL".contains(runes[i]) {
            i += 1;
        }
        if i >= runes.len() {
            py_raise("ValueError", "incomplete format");
        }
        let conv = runes[i];
        i += 1;
        let value = match value {
            Some(v) => v,
            None => {
                if arg_index >= args.len() {
                    py_raise("TypeError", "not enough arguments for format string");
                }
                let v = args[arg_index].clone();
                arg_index += 1;
                v
            }
        };
        out.push_str(&py_percent_convert(conv, &value, &flags, width, prec));
    }
    if mapping.is_none() && arg_index < args.len() {
        py_raise(
            "TypeError",
            "not all arguments converted during string formatting",
        );
    }
    out
}

// 💡 %書式の変換1件（format()の書式指定へ変換して共通処理を使う）
pub fn py_percent_convert(
    conv: char,
    value_in: &Value,
    flags: &str,
    width: i64,
    prec: i64,
) -> String {
    let align = if flags.contains('-') { "<" } else { "" };
    let sign = if flags.contains('+') {
        "+"
    } else if flags.contains(' ') {
        " "
    } else {
        ""
    };
    let alt = if flags.contains('#') { "#" } else { "" };
    let zero = if flags.contains('0') && align.is_empty() {
        "0"
    } else {
        ""
    };
    let width_str = if width > 0 {
        width.to_string()
    } else {
        String::new()
    };
    let prec_str = if prec >= 0 {
        format!(".{}", prec)
    } else {
        String::new()
    };
    match conv {
        's' => {
            let spec = format!("{}{}{}s", align, width_str, prec_str);
            py_format_value(&v_string(py_str(value_in)), &spec)
        }
        'r' => {
            let spec = format!("{}{}{}s", align, width_str, prec_str);
            py_format_value(&v_string(py_repr(value_in)), &spec)
        }
        'a' => {
            let spec = format!("{}{}{}s", align, width_str, prec_str);
            py_format_value(&v_string(py_ascii_repr(value_in)), &spec)
        }
        'd' | 'i' | 'u' => {
            let value = match value_in {
                Value::Float(f) => v_int(*f as i64),
                _ => value_in.clone(),
            };
            let spec = format!("{}{}{}{}d", align, sign, zero, width_str);
            py_format_value(&value, &spec)
        }
        'x' | 'X' | 'o' => {
            let spec = format!("{}{}{}{}{}{}", align, sign, alt, zero, width_str, conv);
            py_format_value(value_in, &spec)
        }
        'e' | 'E' | 'f' | 'F' | 'g' | 'G' => {
            let spec = format!(
                "{}{}{}{}{}{}{}",
                align, sign, alt, zero, width_str, prec_str, conv
            );
            py_format_value(value_in, &spec)
        }
        'c' => {
            let spec = format!("{}{}c", align, width_str);
            if let Some(s) = value_in.as_str() {
                let cs: Vec<char> = s.chars().collect();
                if cs.len() != 1 {
                    py_raise("TypeError", "%c requires int or char");
                }
                return py_format_value(&v_int(cs[0] as i64), &spec);
            }
            py_format_value(value_in, &spec)
        }
        _ => py_raise(
            "ValueError",
            &format!("unsupported format character '{}'", conv),
        ),
    }
}
