// 📌 JSON / CSV / TOML / html / urllib.parse
use crate::*;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

// 📌 JSON読み取り
pub struct JsonParser<'a> {
    chars: Vec<char>,
    pos: usize,
    text: &'a str,
}
// 💡 json.JSONDecodeError（ValueError派生）の共有クラス
// 💡 登録側と送出側で同じクラスを使い、except json.JSONDecodeErrorで捕捉できるようにする
pub fn py_json_decode_error_class() -> Rc<ClassData> {
    let class = py_shared_exc_class("json.JSONDecodeError", "JSONDecodeError", "ValueError");
    let has_init = class.methods.borrow().contains_key("__init__");
    if !has_init {
        // 💡 JSONDecodeError(msg, doc, pos)で直接作った場合も属性を付ける
        class.methods.borrow_mut().insert(
            "__init__".to_string(),
            py_method("instance", |obj, args, kw| {
                let names = ["msg", "doc", "pos"];
                let mut values: Vec<Value> = Vec::new();
                let mut missing: Vec<&str> = Vec::new();
                for (i, name) in names.iter().enumerate() {
                    match args.get(i).or_else(|| kw_get(kw, name)) {
                        Some(v) => values.push(v.clone()),
                        None => missing.push(name),
                    }
                }
                if !missing.is_empty() {
                    let listed: Vec<String> = missing.iter().map(|n| format!("'{}'", n)).collect();
                    py_raise(
                        "TypeError",
                        &format!(
                            "JSONDecodeError.__init__() missing {} required positional argument{}: {}",
                            missing.len(),
                            if missing.len() == 1 { "" } else { "s" },
                            listed.join(" and ")
                        ),
                    );
                }
                py_json_error_init(
                    &obj,
                    &py_arg_str(&values[0]),
                    &py_arg_str(&values[1]),
                    py_to_i64_value(&values[2]),
                );
                Value::None
            }),
        );
    }
    class
}
// 💡 JSONDecodeErrorのmsg/doc/pos/lineno/colnoとargsをPython版互換に付ける
pub fn py_json_error_init(obj: &Value, msg: &str, doc: &str, pos: i64) {
    // 💡 lineno/colnoはPython版と同じくdoc[:pos]から数える（posは文字位置）
    let chars: Vec<char> = doc.chars().collect();
    let end = if pos < 0 {
        (chars.len() as i64 + pos).max(0) as usize
    } else {
        (pos as usize).min(chars.len())
    };
    let lineno = chars[..end].iter().filter(|c| **c == '\n').count() as i64 + 1;
    let last_newline = chars[..end]
        .iter()
        .rposition(|c| *c == '\n')
        .map(|i| i as i64)
        .unwrap_or(-1);
    let colno = pos - last_newline;
    let text = format!("{}: line {} column {} (char {})", msg, lineno, colno, pos);
    if let Value::Obj(data) = obj {
        let mut data = data.borrow_mut();
        data.fields.insert("msg".to_string(), v_str_owned(msg));
        data.fields.insert("doc".to_string(), v_str_owned(doc));
        data.fields.insert("pos".to_string(), v_int(pos));
        data.fields.insert("lineno".to_string(), v_int(lineno));
        data.fields.insert("colno".to_string(), v_int(colno));
        data.fields
            .insert("args".to_string(), v_tuple(vec![v_string(text)]));
    }
}
pub fn py_json_error(msg: &str, text: &str, pos: usize) -> ! {
    let value = py_new_exc(&py_json_decode_error_class(), &[]);
    py_json_error_init(&value, msg, text, pos as i64);
    py_raise_value(value)
}
impl<'a> JsonParser<'a> {
    fn skip_ws(&mut self) {
        while self.pos < self.chars.len()
            && matches!(self.chars[self.pos], ' ' | '\t' | '\n' | '\r')
        {
            self.pos += 1;
        }
    }
    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied()
    }
    fn parse_value(&mut self) -> Value {
        self.skip_ws();
        match self.peek() {
            Some('{') => self.parse_object(),
            Some('[') => self.parse_array(),
            Some('"') => v_str_owned(&self.parse_string()),
            Some('t') => {
                self.expect("true");
                Value::Bool(true)
            }
            Some('f') => {
                self.expect("false");
                Value::Bool(false)
            }
            Some('n') => {
                self.expect("null");
                Value::None
            }
            Some('N') => {
                self.expect("NaN");
                Value::Float(f64::NAN)
            }
            Some('I') => {
                self.expect("Infinity");
                Value::Float(f64::INFINITY)
            }
            Some('-') if self.chars.get(self.pos + 1) == Some(&'I') => {
                self.expect("-Infinity");
                Value::Float(f64::NEG_INFINITY)
            }
            Some(c) if c == '-' || c.is_ascii_digit() => self.parse_number(),
            _ => py_json_error("Expecting value", self.text, self.pos),
        }
    }
    fn expect(&mut self, word: &str) {
        // 💡 Python版はキーワードの開始位置でExpecting valueになる
        let start = self.pos;
        for c in word.chars() {
            if self.peek() != Some(c) {
                py_json_error("Expecting value", self.text, start);
            }
            self.pos += 1;
        }
    }
    fn parse_object(&mut self) -> Value {
        self.pos += 1;
        let dict = v_dict();
        self.skip_ws();
        if self.peek() == Some('}') {
            self.pos += 1;
            return dict;
        }
        loop {
            self.skip_ws();
            if self.peek() != Some('"') {
                py_json_error(
                    "Expecting property name enclosed in double quotes",
                    self.text,
                    self.pos,
                );
            }
            let key = self.parse_string();
            self.skip_ws();
            if self.peek() != Some(':') {
                py_json_error("Expecting ':' delimiter", self.text, self.pos);
            }
            self.pos += 1;
            let value = self.parse_value();
            py_dict_set(&dict, &v_str_owned(&key), &value);
            self.skip_ws();
            match self.peek() {
                Some(',') => {
                    self.pos += 1;
                }
                Some('}') => {
                    self.pos += 1;
                    return dict;
                }
                _ => py_json_error("Expecting ',' delimiter", self.text, self.pos),
            }
        }
    }
    fn parse_array(&mut self) -> Value {
        self.pos += 1;
        let mut items = Vec::new();
        self.skip_ws();
        if self.peek() == Some(']') {
            self.pos += 1;
            return v_list(items);
        }
        loop {
            items.push(self.parse_value());
            self.skip_ws();
            match self.peek() {
                Some(',') => {
                    self.pos += 1;
                }
                Some(']') => {
                    self.pos += 1;
                    return v_list(items);
                }
                _ => py_json_error("Expecting ',' delimiter", self.text, self.pos),
            }
        }
    }
    fn parse_string(&mut self) -> String {
        // 💡 開始の引用符（未終端のときPython版はこの位置を指す）
        let start = self.pos;
        self.pos += 1;
        let mut out = String::new();
        loop {
            match self.peek() {
                None => py_json_error("Unterminated string starting at", self.text, start),
                Some('"') => {
                    self.pos += 1;
                    return out;
                }
                Some('\\') => {
                    // 💡 Python版は不正エスケープでバックスラッシュの位置を指す
                    let escape_pos = self.pos;
                    self.pos += 1;
                    match self.peek() {
                        Some('"') => out.push('"'),
                        Some('\\') => out.push('\\'),
                        Some('/') => out.push('/'),
                        Some('b') => out.push('\u{0008}'),
                        Some('f') => out.push('\u{000c}'),
                        Some('n') => out.push('\n'),
                        Some('r') => out.push('\r'),
                        Some('t') => out.push('\t'),
                        Some('u') => {
                            // 💡 Python版は不正な\uXXXXでuの位置を指す
                            self.pos += 1;
                            let hi = self.parse_hex4(escape_pos + 1);
                            if (0xD800..0xDC00).contains(&hi)
                                && self.peek() == Some('\\')
                                && self.chars.get(self.pos + 1) == Some(&'u')
                            {
                                let lo_pos = self.pos + 1;
                                self.pos += 2;
                                let lo = self.parse_hex4(lo_pos);
                                let cp = 0x10000 + ((hi - 0xD800) << 10) + (lo - 0xDC00);
                                out.push(char::from_u32(cp).unwrap_or('\u{FFFD}'));
                                continue;
                            }
                            out.push(char::from_u32(hi).unwrap_or('\u{FFFD}'));
                            continue;
                        }
                        _ => py_json_error("Invalid \\escape", self.text, escape_pos),
                    }
                    self.pos += 1;
                }
                Some(c) => {
                    if (c as u32) < 0x20 {
                        py_json_error("Invalid control character at", self.text, self.pos);
                    }
                    out.push(c);
                    self.pos += 1;
                }
            }
        }
    }
    fn parse_hex4(&mut self, error_pos: usize) -> u32 {
        let mut v = 0u32;
        for _ in 0..4 {
            match self.peek().and_then(|c| c.to_digit(16)) {
                Some(d) => {
                    v = v * 16 + d;
                    self.pos += 1;
                }
                None => py_json_error("Invalid \\uXXXX escape", self.text, error_pos),
            }
        }
        v
    }
    fn parse_number(&mut self) -> Value {
        let start = self.pos;
        if self.peek() == Some('-') {
            self.pos += 1;
        }
        while self.peek().map(|c| c.is_ascii_digit()).unwrap_or(false) {
            self.pos += 1;
        }
        let mut is_float = false;
        if self.peek() == Some('.') {
            is_float = true;
            self.pos += 1;
            while self.peek().map(|c| c.is_ascii_digit()).unwrap_or(false) {
                self.pos += 1;
            }
        }
        if matches!(self.peek(), Some('e') | Some('E')) {
            is_float = true;
            self.pos += 1;
            if matches!(self.peek(), Some('+') | Some('-')) {
                self.pos += 1;
            }
            while self.peek().map(|c| c.is_ascii_digit()).unwrap_or(false) {
                self.pos += 1;
            }
        }
        let text: String = self.chars[start..self.pos].iter().collect();
        if text.is_empty() || text == "-" {
            py_json_error("Expecting value", self.text, start);
        }
        if is_float {
            Value::Float(text.parse().unwrap_or(0.0))
        } else {
            Value::Int(Rc::new(py_big_from_decimal_str(&text)))
        }
    }
}
pub fn py_json_loads(text: &str) -> Value {
    let mut parser = JsonParser {
        chars: text.chars().collect(),
        pos: 0,
        text,
    };
    let value = parser.parse_value();
    parser.skip_ws();
    if parser.pos < parser.chars.len() {
        py_json_error("Extra data", text, parser.pos);
    }
    value
}
// 📌 JSON書き出し
pub fn py_json_string(s: &str, ensure_ascii: bool) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{0008}' => out.push_str("\\b"),
            '\u{000c}' => out.push_str("\\f"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c if ensure_ascii && (c as u32) > 0x7e => {
                let cp = c as u32;
                if cp > 0xffff {
                    let v = cp - 0x10000;
                    out.push_str(&format!(
                        "\\u{:04x}\\u{:04x}",
                        0xD800 + (v >> 10),
                        0xDC00 + (v & 0x3ff)
                    ));
                } else {
                    out.push_str(&format!("\\u{:04x}", cp));
                }
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}
fn py_json_key(k: &Value) -> String {
    match k {
        Value::Str(s) => s.to_string(),
        Value::Bool(b) => {
            if *b {
                "true".into()
            } else {
                "false".into()
            }
        }
        Value::None => "null".into(),
        Value::Int(n) => n.to_string(),
        Value::Float(f) => py_float_repr(*f),
        _ => py_raise(
            "TypeError",
            &format!(
                "keys must be str, int, float, bool or None, not {}",
                py_type_name(k)
            ),
        ),
    }
}
pub fn py_json_dumps(
    v: &Value,
    ensure_ascii: bool,
    indent: Option<&Value>,
    sort_keys: bool,
    separators: Option<(String, String)>,
) -> String {
    let indent_str: Option<String> = match indent {
        None => None,
        Some(Value::None) => None,
        Some(Value::Int(n)) => Some(" ".repeat(n.to_i64().unwrap_or(0).max(0) as usize)),
        Some(Value::Str(s)) => Some(s.to_string()),
        Some(_) => py_raise("TypeError", "indent must be int or str"),
    };
    let (item_sep, key_sep) = match separators {
        Some((a, b)) => (a, b),
        None => {
            if indent_str.is_some() {
                (",".to_string(), ": ".to_string())
            } else {
                (", ".to_string(), ": ".to_string())
            }
        }
    };
    let mut out = String::new();
    py_json_write(
        &mut out,
        v,
        ensure_ascii,
        indent_str.as_deref(),
        sort_keys,
        &item_sep,
        &key_sep,
        0,
    );
    out
}
#[allow(clippy::too_many_arguments)]
fn py_json_write(
    out: &mut String,
    v: &Value,
    ensure_ascii: bool,
    indent: Option<&str>,
    sort_keys: bool,
    item_sep: &str,
    key_sep: &str,
    level: usize,
) {
    match v {
        Value::None => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Int(n) => out.push_str(&n.to_string()),
        Value::Float(f) => {
            if f.is_nan() {
                out.push_str("NaN");
            } else if f.is_infinite() {
                out.push_str(if *f > 0.0 { "Infinity" } else { "-Infinity" });
            } else {
                out.push_str(&py_float_repr(*f));
            }
        }
        Value::Str(s) => out.push_str(&py_json_string(s, ensure_ascii)),
        Value::List(_) | Value::Tuple(_) | Value::Set(_) => {
            let items = py_iter_items(v);
            py_json_write_list(
                out,
                &items,
                ensure_ascii,
                indent,
                sort_keys,
                item_sep,
                key_sep,
                level,
            );
        }
        Value::Dict(_) => {
            let mut keys = py_iter_items(v);
            if sort_keys {
                keys.sort_by_key(py_json_key);
            }
            if keys.is_empty() {
                out.push_str("{}");
                return;
            }
            out.push('{');
            for (i, k) in keys.iter().enumerate() {
                if i > 0 {
                    out.push_str(item_sep);
                }
                if let Some(ind) = indent {
                    out.push('\n');
                    out.push_str(&ind.repeat(level + 1));
                }
                out.push_str(&py_json_string(&py_json_key(k), ensure_ascii));
                out.push_str(key_sep);
                let value = py_subscript(v, k);
                py_json_write(
                    out,
                    &value,
                    ensure_ascii,
                    indent,
                    sort_keys,
                    item_sep,
                    key_sep,
                    level + 1,
                );
            }
            if let Some(ind) = indent {
                out.push('\n');
                out.push_str(&ind.repeat(level));
            }
            out.push('}');
        }
        Value::Decimal(d) => out.push_str(&decimal_to_string(d)),
        Value::Path(p) => out.push_str(&py_json_string(p, ensure_ascii)),
        _ => py_raise(
            "TypeError",
            &format!(
                "Object of type {} is not JSON serializable",
                py_type_name(v)
            ),
        ),
    }
}
#[allow(clippy::too_many_arguments)]
fn py_json_write_list(
    out: &mut String,
    items: &[Value],
    ensure_ascii: bool,
    indent: Option<&str>,
    sort_keys: bool,
    item_sep: &str,
    key_sep: &str,
    level: usize,
) {
    if items.is_empty() {
        out.push_str("[]");
        return;
    }
    out.push('[');
    for (i, item) in items.iter().enumerate() {
        if i > 0 {
            out.push_str(item_sep);
        }
        if let Some(ind) = indent {
            out.push('\n');
            out.push_str(&ind.repeat(level + 1));
        }
        py_json_write(
            out,
            item,
            ensure_ascii,
            indent,
            sort_keys,
            item_sep,
            key_sep,
            level + 1,
        );
    }
    if let Some(ind) = indent {
        out.push('\n');
        out.push_str(&ind.repeat(level));
    }
    out.push(']');
}
// 📌 CSV
#[derive(Debug)]
pub struct CsvReaderData {
    pub text: String,
    pub pos: usize,
    pub delimiter: char,
    pub quotechar: char,
    pub line_num: i64,
    pub fieldnames: Option<Vec<String>>,
}
pub struct CsvWriterData {
    pub file: Value,
    pub delimiter: String,
    pub lineterminator: String,
    pub quoting: i64,
    pub quotechar: String,
    pub fieldnames: Option<Vec<String>>,
}
pub fn py_csv_error(msg: &str) -> ! {
    py_raise("ValueError", msg)
}
pub fn csv_read_row(r: &mut CsvReaderData) -> Option<Vec<String>> {
    let chars: Vec<char> = r.text.chars().collect();
    if r.pos >= chars.len() {
        return None;
    }
    let mut row: Vec<String> = Vec::new();
    let mut field = String::new();
    let mut in_quotes = false;
    let mut field_started = false;
    while r.pos < chars.len() {
        let c = chars[r.pos];
        if in_quotes {
            if c == r.quotechar {
                if chars.get(r.pos + 1) == Some(&r.quotechar) {
                    field.push(r.quotechar);
                    r.pos += 2;
                } else {
                    in_quotes = false;
                    r.pos += 1;
                }
            } else {
                if c == '\n' {
                    r.line_num += 1;
                }
                field.push(c);
                r.pos += 1;
            }
            continue;
        }
        match c {
            c if c == r.quotechar && field.is_empty() && !field_started => {
                in_quotes = true;
                field_started = true;
                r.pos += 1;
            }
            c if c == r.delimiter => {
                row.push(std::mem::take(&mut field));
                field_started = false;
                r.pos += 1;
            }
            '\r' => {
                r.pos += 1;
                if chars.get(r.pos) == Some(&'\n') {
                    r.pos += 1;
                }
                r.line_num += 1;
                row.push(field);
                return Some(row);
            }
            '\n' => {
                r.pos += 1;
                r.line_num += 1;
                row.push(field);
                return Some(row);
            }
            c => {
                field.push(c);
                field_started = true;
                r.pos += 1;
            }
        }
    }
    if in_quotes {
        py_csv_error("unexpected end of data");
    }
    row.push(field);
    r.line_num += 1;
    Some(row)
}
// 💡 csv.readerの次行をValueで返す（尽きたらNone）
pub fn csv_reader_next_row(r: &Rc<RefCell<CsvReaderData>>) -> Option<Value> {
    let mut reader = r.borrow_mut();
    let row = csv_read_row(&mut reader)?;
    if let Some(names) = reader.fieldnames.clone() {
        let dict = v_dict();
        for (i, name) in names.iter().enumerate() {
            let value = row.get(i).map(|s| v_str_owned(s)).unwrap_or(Value::None);
            py_dict_set(&dict, &v_str_owned(name), &value);
        }
        Some(dict)
    } else {
        Some(v_list(row.iter().map(|s| v_str_owned(s)).collect()))
    }
}
pub fn csv_reader_attr(r: &Rc<RefCell<CsvReaderData>>, name: &str) -> Option<Value> {
    let r2 = r.clone();
    Some(match name {
        "line_num" => v_int(r.borrow().line_num),
        "fieldnames" => match &r.borrow().fieldnames {
            None => Value::None,
            Some(names) => v_list(names.iter().map(|n| v_str_owned(n)).collect()),
        },
        "__iter__" => v_func(
            "__iter__",
            Rc::new(move |_a: &[Value], _k: &Kwargs| Value::CsvReader(r2.clone())),
        ),
        "__next__" => v_func(
            "__next__",
            Rc::new(move |_a: &[Value], _k: &Kwargs| {
                let mut reader = r2.borrow_mut();
                match csv_read_row(&mut reader) {
                    Some(row) => {
                        if let Some(names) = reader.fieldnames.clone() {
                            let dict = v_dict();
                            for (i, name) in names.iter().enumerate() {
                                let value =
                                    row.get(i).map(|s| v_str_owned(s)).unwrap_or(Value::None);
                                py_dict_set(&dict, &v_str_owned(name), &value);
                            }
                            dict
                        } else {
                            v_list(row.iter().map(|s| v_str_owned(s)).collect())
                        }
                    }
                    None => py_raise("StopIteration", ""),
                }
            }),
        ),
        _ => return None,
    })
}
fn csv_format_row(w: &CsvWriterData, row: &Value) -> String {
    let fields: Vec<String> = if let Some(names) = &w.fieldnames {
        names
            .iter()
            .map(|name| {
                let value = py_subscript(row, &v_str_owned(name));
                if value.is_none() {
                    String::new()
                } else {
                    py_str(&value)
                }
            })
            .collect()
    } else {
        py_iter_items(row)
            .iter()
            .map(|e| {
                if e.is_none() {
                    String::new()
                } else {
                    py_str(e)
                }
            })
            .collect()
    };
    let formatted: Vec<String> = fields
        .iter()
        .map(|s| {
            let need_quote = w.quoting == 1
                || s.contains(&w.delimiter)
                || s.contains(&w.quotechar)
                || s.contains('\r')
                || s.contains('\n');
            if w.quoting == 3 || !need_quote {
                s.clone()
            } else {
                format!(
                    "{}{}{}",
                    w.quotechar,
                    s.replace(&w.quotechar, &format!("{}{}", w.quotechar, w.quotechar)),
                    w.quotechar
                )
            }
        })
        .collect();
    format!("{}{}", formatted.join(&w.delimiter), w.lineterminator)
}
pub fn csv_writer_attr(w: &Rc<RefCell<CsvWriterData>>, name: &str) -> Option<Value> {
    let w2 = w.clone();
    Some(match name {
        "writerow" => v_func(
            "writerow",
            Rc::new(move |args: &[Value], _k: &Kwargs| {
                let (text, file) = {
                    let writer = w2.borrow();
                    (csv_format_row(&writer, &args[0]), writer.file.clone())
                };
                let count = text.chars().count();
                let write = py_attr(&file, "write");
                py_call(&write, &[v_str_owned(&text)], &Vec::new());
                v_int(count as i64)
            }),
        ),
        "writerows" => v_func(
            "writerows",
            Rc::new(move |args: &[Value], _k: &Kwargs| {
                for row in py_iter_items(&args[0]) {
                    let (text, file) = {
                        let writer = w2.borrow();
                        (csv_format_row(&writer, &row), writer.file.clone())
                    };
                    let write = py_attr(&file, "write");
                    py_call(&write, &[v_str_owned(&text)], &Vec::new());
                }
                Value::None
            }),
        ),
        "writeheader" => v_func(
            "writeheader",
            Rc::new(move |_a: &[Value], _k: &Kwargs| {
                let (text, file) = {
                    let writer = w2.borrow();
                    let names = writer.fieldnames.clone().unwrap_or_default();
                    let row = v_list(names.iter().map(|n| v_str_owned(n)).collect());
                    // 💡 ヘッダはfieldnamesなしで整形する
                    let plain = CsvWriterData {
                        file: writer.file.clone(),
                        delimiter: writer.delimiter.clone(),
                        lineterminator: writer.lineterminator.clone(),
                        quoting: writer.quoting,
                        quotechar: writer.quotechar.clone(),
                        fieldnames: None,
                    };
                    (csv_format_row(&plain, &row), writer.file.clone())
                };
                let write = py_attr(&file, "write");
                py_call(&write, &[v_str_owned(&text)], &Vec::new());
                Value::None
            }),
        ),
        _ => return None,
    })
}
// 📌 TOML（tomllib相当の必要範囲）
pub fn py_toml_error(msg: &str) -> ! {
    py_raise("ValueError", msg)
}
pub fn py_toml_loads(text: &str) -> Value {
    let root = v_dict();
    let mut current_path: Vec<String> = Vec::new();
    let lines: Vec<&str> = text.lines().collect();
    let mut i = 0;
    while i < lines.len() {
        let line = py_toml_strip_comment(lines[i]).trim().to_string();
        i += 1;
        if line.is_empty() {
            continue;
        }
        if line.starts_with("[[") && line.ends_with("]]") {
            current_path = py_toml_key_path(&line[2..line.len() - 2]);
            py_toml_array_table(&root, &current_path);
            continue;
        }
        if line.starts_with('[') && line.ends_with(']') {
            current_path = py_toml_key_path(&line[1..line.len() - 1]);
            py_toml_table(&root, &current_path);
            continue;
        }
        // 💡 key = value（複数行の配列・文字列に対応）
        let mut stmt = line.clone();
        while !py_toml_value_complete(&stmt) && i < lines.len() {
            stmt.push('\n');
            stmt.push_str(lines[i]);
            i += 1;
        }
        let eq = py_toml_find_equals(&stmt)
            .unwrap_or_else(|| py_toml_error(&format!("Invalid statement: {}", stmt)));
        let key_path = py_toml_key_path(stmt[..eq].trim());
        let value = py_toml_parse_value(stmt[eq + 1..].trim());
        let table = py_toml_table(&root, &current_path);
        py_toml_set(&table, &key_path, value);
    }
    root
}
fn py_toml_get_or_create_table(parent: &Value, key: &str) -> Value {
    let existing = py_dict_get(parent, &v_str_owned(key));
    match existing {
        Some(Value::Dict(_)) => existing.unwrap(),
        Some(Value::List(items)) => {
            // 💡 配列テーブルの最後の要素
            let items = items.borrow();
            items.last().cloned().unwrap_or_else(v_dict)
        }
        _ => {
            let table = v_dict();
            py_dict_set(parent, &v_str_owned(key), &table.clone());
            table
        }
    }
}
pub fn py_toml_table(root: &Value, path: &[String]) -> Value {
    let mut cur = root.clone();
    for key in path {
        cur = py_toml_get_or_create_table(&cur, key);
    }
    cur
}
pub fn py_toml_array_table(root: &Value, path: &[String]) -> Value {
    if path.is_empty() {
        return root.clone();
    }
    let parent = py_toml_table(root, &path[..path.len() - 1]);
    let key = &path[path.len() - 1];
    let table = v_dict();
    match py_dict_get(&parent, &v_str_owned(key)) {
        Some(Value::List(items)) => {
            items.borrow_mut().push(table.clone());
        }
        _ => {
            py_dict_set(&parent, &v_str_owned(key), &v_list(vec![table.clone()]));
        }
    }
    table
}
fn py_toml_set(table: &Value, key_path: &[String], value: Value) {
    if key_path.len() == 1 {
        py_dict_set(table, &v_str_owned(&key_path[0]), &value);
        return;
    }
    let sub = py_toml_table(table, &key_path[..key_path.len() - 1]);
    py_dict_set(&sub, &v_str_owned(&key_path[key_path.len() - 1]), &value);
}
pub fn py_toml_key_path(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut in_str: Option<char> = None;
    for c in s.trim().chars() {
        match in_str {
            Some(q) => {
                if c == q {
                    in_str = None;
                } else {
                    cur.push(c);
                }
            }
            None => match c {
                '"' | '\'' => in_str = Some(c),
                '.' => {
                    out.push(cur.trim().to_string());
                    cur = String::new();
                }
                c => cur.push(c),
            },
        }
    }
    out.push(cur.trim().to_string());
    out.into_iter().filter(|k| !k.is_empty()).collect()
}
pub fn py_toml_find_equals(line: &str) -> Option<usize> {
    let mut in_str: Option<char> = None;
    let mut prev = '\0';
    for (i, c) in line.char_indices() {
        match in_str {
            Some(q) => {
                if c == q && prev != '\\' {
                    in_str = None;
                }
            }
            None => match c {
                '"' | '\'' => in_str = Some(c),
                '=' => return Some(i),
                _ => {}
            },
        }
        prev = c;
    }
    None
}
pub fn py_toml_value_complete(s: &str) -> bool {
    // 💡 括弧と三重引用符のバランス
    if s.matches("\"\"\"").count() % 2 == 1 {
        return false;
    }
    if s.matches("'''").count() % 2 == 1 {
        return false;
    }
    let mut depth = 0i64;
    let mut in_str: Option<char> = None;
    let mut prev = '\0';
    for c in s.chars() {
        match in_str {
            Some(q) => {
                if c == q && prev != '\\' {
                    in_str = None;
                }
            }
            None => match c {
                '"' | '\'' => in_str = Some(c),
                '[' | '{' => depth += 1,
                ']' | '}' => depth -= 1,
                _ => {}
            },
        }
        prev = c;
    }
    depth <= 0 && in_str.is_none()
}
pub fn py_toml_strip_comment(s: &str) -> String {
    let mut in_str: Option<char> = None;
    let mut prev = '\0';
    for (i, c) in s.char_indices() {
        match in_str {
            Some(q) => {
                if c == q && prev != '\\' {
                    in_str = None;
                }
            }
            None => match c {
                '"' | '\'' => in_str = Some(c),
                '#' => return s[..i].to_string(),
                _ => {}
            },
        }
        prev = c;
    }
    s.to_string()
}
pub fn py_toml_split_top(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut depth = 0i64;
    let mut in_str: Option<char> = None;
    let mut prev = '\0';
    for c in s.chars() {
        match in_str {
            Some(q) => {
                cur.push(c);
                if c == q && prev != '\\' {
                    in_str = None;
                }
            }
            None => match c {
                '"' | '\'' => {
                    in_str = Some(c);
                    cur.push(c);
                }
                '[' | '{' => {
                    depth += 1;
                    cur.push(c);
                }
                ']' | '}' => {
                    depth -= 1;
                    cur.push(c);
                }
                ',' if depth == 0 => {
                    out.push(cur.trim().to_string());
                    cur = String::new();
                }
                c => cur.push(c),
            },
        }
        prev = c;
    }
    if !cur.trim().is_empty() {
        out.push(cur.trim().to_string());
    }
    out
}
pub fn py_toml_unescape(s: &str) -> String {
    let mut out = String::new();
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '\\' && i + 1 < chars.len() {
            i += 1;
            match chars[i] {
                'n' => out.push('\n'),
                't' => out.push('\t'),
                'r' => out.push('\r'),
                '"' => out.push('"'),
                '\\' => out.push('\\'),
                'b' => out.push('\u{0008}'),
                'f' => out.push('\u{000c}'),
                'e' => out.push('\u{001b}'),
                'u' => {
                    let hex: String = chars[i + 1..(i + 5).min(chars.len())].iter().collect();
                    if let Some(c) = u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32) {
                        out.push(c);
                    }
                    i += 4;
                }
                'U' => {
                    let hex: String = chars[i + 1..(i + 9).min(chars.len())].iter().collect();
                    if let Some(c) = u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32) {
                        out.push(c);
                    }
                    i += 8;
                }
                '\n' => {
                    // 💡 行継続: 次の非空白まで飛ばす
                    while i + 1 < chars.len() && chars[i + 1].is_whitespace() {
                        i += 1;
                    }
                }
                c => {
                    out.push('\\');
                    out.push(c);
                }
            }
            i += 1;
        } else {
            out.push(chars[i]);
            i += 1;
        }
    }
    out
}
pub fn py_toml_parse_value(s: &str) -> Value {
    let s = s.trim();
    if let Some(rest) = s.strip_prefix("\"\"\"") {
        let body = rest.strip_suffix("\"\"\"").unwrap_or(rest);
        let body = body.strip_prefix('\n').unwrap_or(body);
        return v_str_owned(&py_toml_unescape(body));
    }
    if let Some(rest) = s.strip_prefix("'''") {
        let body = rest.strip_suffix("'''").unwrap_or(rest);
        let body = body.strip_prefix('\n').unwrap_or(body);
        return v_str_owned(body);
    }
    if s.starts_with('"') && s.ends_with('"') && s.len() >= 2 {
        return v_str_owned(&py_toml_unescape(&s[1..s.len() - 1]));
    }
    if s.starts_with('\'') && s.ends_with('\'') && s.len() >= 2 {
        return v_str_owned(&s[1..s.len() - 1]);
    }
    if s == "true" {
        return Value::Bool(true);
    }
    if s == "false" {
        return Value::Bool(false);
    }
    if s.starts_with('[') && s.ends_with(']') {
        let inner = s[1..s.len() - 1].trim();
        if inner.is_empty() {
            return v_list(vec![]);
        }
        let items = py_toml_split_top(inner)
            .iter()
            .filter(|p| !p.is_empty())
            .map(|p| py_toml_parse_value(&py_toml_strip_comment(p)))
            .collect();
        return v_list(items);
    }
    if s.starts_with('{') && s.ends_with('}') {
        let inner = s[1..s.len() - 1].trim();
        let table = v_dict();
        if !inner.is_empty() {
            for part in py_toml_split_top(inner) {
                if let Some(eq) = py_toml_find_equals(&part) {
                    let key_path = py_toml_key_path(part[..eq].trim());
                    let value = py_toml_parse_value(part[eq + 1..].trim());
                    py_toml_set(&table, &key_path, value);
                }
            }
        }
        return table;
    }
    // 💡 日時
    if let Some(dt) = py_toml_parse_datetime(s) {
        return datetime_value(dt);
    }
    let cleaned = s.replace('_', "");
    // 💡 整数（16/8/2進含む）
    let (sign, body) = if let Some(b) = cleaned.strip_prefix('-') {
        (-1i64, b)
    } else if let Some(b) = cleaned.strip_prefix('+') {
        (1, b)
    } else {
        (1, cleaned.as_str())
    };
    for (prefix, radix) in [("0x", 16), ("0o", 8), ("0b", 2)] {
        if let Some(digits) = body.strip_prefix(prefix) {
            let mut result = BigInt::from_i64(0);
            for c in digits.chars() {
                let d = c
                    .to_digit(radix)
                    .unwrap_or_else(|| py_toml_error(&format!("Invalid number: {}", s)));
                result = result
                    .mul(&BigInt::from_i64(radix as i64))
                    .add(&BigInt::from_i64(d as i64));
            }
            if sign < 0 {
                result = py_big_neg(&result);
            }
            return Value::Int(Rc::new(result));
        }
    }
    if body.chars().all(|c| c.is_ascii_digit()) && !body.is_empty() {
        let mut result = py_big_from_decimal_str(body);
        if sign < 0 {
            result = py_big_neg(&result);
        }
        return Value::Int(Rc::new(result));
    }
    // 💡 浮動小数点
    match cleaned.as_str() {
        "inf" | "+inf" => return Value::Float(f64::INFINITY),
        "-inf" => return Value::Float(f64::NEG_INFINITY),
        "nan" | "+nan" | "-nan" => return Value::Float(f64::NAN),
        _ => {}
    }
    if let Ok(f) = cleaned.parse::<f64>() {
        return Value::Float(f);
    }
    py_toml_error(&format!("Invalid value: {}", s))
}
pub fn py_toml_parse_datetime(s: &str) -> Option<DateTimeData> {
    // 💡 YYYY-MM-DD[ T]HH:MM:SS[.frac][Z|±HH:MM] / YYYY-MM-DD / HH:MM:SS
    let is_date = s.len() >= 10
        && s.as_bytes()[4] == b'-'
        && s.as_bytes()[7] == b'-'
        && s[..4].chars().all(|c| c.is_ascii_digit());
    let is_time = s.len() >= 5
        && s.as_bytes().get(2) == Some(&b':')
        && s[..2].chars().all(|c| c.is_ascii_digit());
    if is_date || is_time {
        return py_parse_iso_datetime(&s.replace(' ', "T"));
    }
    None
}
// 📌 html
pub fn py_html_escape(s: &str, quote: bool) -> String {
    let mut out = s
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    if quote {
        out = out.replace('"', "&quot;").replace('\'', "&#x27;");
    }
    out
}
pub fn py_html_unescape(s: &str) -> String {
    const ENTITIES: &[(&str, &str)] = &[
        ("amp", "&"),
        ("lt", "<"),
        ("gt", ">"),
        ("quot", "\""),
        ("apos", "'"),
        ("nbsp", "\u{00a0}"),
        ("copy", "©"),
        ("reg", "®"),
        ("trade", "™"),
        ("hellip", "…"),
        ("mdash", "—"),
        ("ndash", "–"),
        ("laquo", "«"),
        ("raquo", "»"),
        ("times", "×"),
        ("divide", "÷"),
        ("plusmn", "±"),
        ("deg", "°"),
        ("micro", "µ"),
        ("para", "¶"),
        ("middot", "·"),
        ("bull", "•"),
        ("euro", "€"),
        ("pound", "£"),
        ("yen", "¥"),
        ("cent", "¢"),
        ("sect", "§"),
        ("uml", "¨"),
        ("ordf", "ª"),
        ("ordm", "º"),
        ("iexcl", "¡"),
        ("iquest", "¿"),
        ("szlig", "ß"),
        ("agrave", "à"),
        ("aacute", "á"),
        ("eacute", "é"),
        ("egrave", "è"),
        ("ccedil", "ç"),
        ("ntilde", "ñ"),
        ("ouml", "ö"),
        ("uuml", "ü"),
        ("auml", "ä"),
        ("aring", "å"),
        ("oslash", "ø"),
        ("ae", "æ"),
        ("oe", "œ"),
        ("alpha", "α"),
        ("beta", "β"),
        ("gamma", "γ"),
        ("pi", "π"),
        ("omega", "ω"),
        ("infin", "∞"),
        ("ne", "≠"),
        ("le", "≤"),
        ("ge", "≥"),
        ("larr", "←"),
        ("rarr", "→"),
        ("uarr", "↑"),
        ("darr", "↓"),
        ("harr", "↔"),
        ("spades", "♠"),
        ("clubs", "♣"),
        ("hearts", "♥"),
        ("diams", "♦"),
    ];
    let mut out = String::new();
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i] == '&' {
            if let Some(end) = chars[i..].iter().position(|&c| c == ';') {
                if end > 1 && end < 12 {
                    let name: String = chars[i + 1..i + end].iter().collect();
                    if let Some(num) = name.strip_prefix('#') {
                        let cp = if let Some(hex) = num.strip_prefix(['x', 'X']) {
                            u32::from_str_radix(hex, 16).ok()
                        } else {
                            num.parse::<u32>().ok()
                        };
                        if let Some(c) = cp.and_then(char::from_u32) {
                            out.push(c);
                            i += end + 1;
                            continue;
                        }
                    }
                    if let Some((_, replacement)) = ENTITIES.iter().find(|(n, _)| *n == name) {
                        out.push_str(replacement);
                        i += end + 1;
                        continue;
                    }
                }
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}
// 📌 urllib.parse
pub fn py_url_quote(s: &str, safe: &str, plus: bool) -> String {
    let mut out = String::new();
    for &b in s.as_bytes() {
        let c = b as char;
        if c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '-' | '~') || safe.contains(c) {
            out.push(c);
        } else if plus && c == ' ' {
            out.push('+');
        } else {
            out.push_str(&format!("%{:02X}", b));
        }
    }
    out
}
pub fn py_url_unquote(s: &str, plus: bool) -> String {
    let bytes = s.as_bytes();
    let mut out: Vec<u8> = Vec::new();
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'%' if i + 2 < bytes.len() => {
                let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("");
                match u8::from_str_radix(hex, 16) {
                    Ok(b) => {
                        out.push(b);
                        i += 3;
                    }
                    Err(_) => {
                        out.push(bytes[i]);
                        i += 1;
                    }
                }
            }
            b'+' if plus => {
                out.push(b' ');
                i += 1;
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).to_string()
}
// 📌 モジュール登録
pub fn py_register_json_module(attrs: &mut HashMap<String, Value>) {
    attrs.insert(
        "JSONDecodeError".into(),
        Value::Class(py_json_decode_error_class()),
    );
    attrs.insert(
        "loads".into(),
        v_func(
            "loads",
            Rc::new(|args: &[Value], _kw: &Kwargs| match &args[0] {
                Value::Str(s) => py_json_loads(s),
                Value::Bytes(b) => py_json_loads(&py_decode_bytes(b, "utf-8", "strict")),
                Value::ByteArray(b) => {
                    py_json_loads(&py_decode_bytes(&b.borrow(), "utf-8", "strict"))
                }
                _ => py_raise(
                    "TypeError",
                    "the JSON object must be str, bytes or bytearray",
                ),
            }),
        ),
    );
    attrs.insert(
        "dumps".into(),
        v_func(
            "dumps",
            Rc::new(|args: &[Value], kw: &Kwargs| {
                let ensure_ascii = kw_get(kw, "ensure_ascii").map(py_truthy).unwrap_or(true);
                let indent = kw_get(kw, "indent").cloned();
                let sort_keys = kw_get(kw, "sort_keys").map(py_truthy).unwrap_or(false);
                let separators = kw_get(kw, "separators").filter(|v| !v.is_none()).map(|v| {
                    let items = py_iter_items(v);
                    (py_arg_str(&items[0]), py_arg_str(&items[1]))
                });
                v_str_owned(&py_json_dumps(
                    &args[0],
                    ensure_ascii,
                    indent.as_ref(),
                    sort_keys,
                    separators,
                ))
            }),
        ),
    );
    attrs.insert(
        "load".into(),
        v_func(
            "load",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                let read = py_attr(&args[0], "read");
                let text = py_call(&read, &[], &Vec::new());
                py_json_loads(&py_str(&text))
            }),
        ),
    );
    attrs.insert(
        "dump".into(),
        v_func(
            "dump",
            Rc::new(|args: &[Value], kw: &Kwargs| {
                let ensure_ascii = kw_get(kw, "ensure_ascii").map(py_truthy).unwrap_or(true);
                let indent = kw_get(kw, "indent").cloned();
                let sort_keys = kw_get(kw, "sort_keys").map(py_truthy).unwrap_or(false);
                let text = py_json_dumps(&args[0], ensure_ascii, indent.as_ref(), sort_keys, None);
                let write = py_attr(&args[1], "write");
                py_call(&write, &[v_str_owned(&text)], &Vec::new());
                Value::None
            }),
        ),
    );
}
pub fn py_register_csv_module(attrs: &mut HashMap<String, Value>) {
    attrs.insert("Error".into(), Value::Class(py_exc_class("Exception")));
    attrs.insert("QUOTE_MINIMAL".into(), v_int(0));
    attrs.insert("QUOTE_ALL".into(), v_int(1));
    attrs.insert("QUOTE_NONNUMERIC".into(), v_int(2));
    attrs.insert("QUOTE_NONE".into(), v_int(3));
    attrs.insert(
        "reader".into(),
        v_func(
            "reader",
            Rc::new(|args: &[Value], kw: &Kwargs| {
                let delimiter = kw_get(kw, "delimiter")
                    .map(|v| py_arg_str(v).chars().next().unwrap_or(','))
                    .unwrap_or(',');
                let quotechar = kw_get(kw, "quotechar")
                    .map(|v| py_arg_str(v).chars().next().unwrap_or('"'))
                    .unwrap_or('"');
                let text = match &args[0] {
                    Value::File(f) => file_read_text(&mut f.borrow_mut(), -1),
                    v => py_iter_items(v)
                        .iter()
                        .map(py_str)
                        .collect::<Vec<_>>()
                        .join(""),
                };
                Value::CsvReader(Rc::new(RefCell::new(CsvReaderData {
                    text,
                    pos: 0,
                    delimiter,
                    quotechar,
                    line_num: 0,
                    fieldnames: None,
                })))
            }),
        ),
    );
    attrs.insert(
        "DictReader".into(),
        v_func(
            "DictReader",
            Rc::new(|args: &[Value], kw: &Kwargs| {
                let delimiter = kw_get(kw, "delimiter")
                    .map(|v| py_arg_str(v).chars().next().unwrap_or(','))
                    .unwrap_or(',');
                let text = match &args[0] {
                    Value::File(f) => file_read_text(&mut f.borrow_mut(), -1),
                    v => py_iter_items(v)
                        .iter()
                        .map(py_str)
                        .collect::<Vec<_>>()
                        .join(""),
                };
                let mut reader = CsvReaderData {
                    text,
                    pos: 0,
                    delimiter,
                    quotechar: '"',
                    line_num: 0,
                    fieldnames: None,
                };
                let fieldnames = kw_get(kw, "fieldnames")
                    .filter(|v| !v.is_none())
                    .map(|v| py_iter_items(v).iter().map(py_str).collect::<Vec<_>>())
                    .or_else(|| csv_read_row(&mut reader));
                reader.fieldnames = fieldnames;
                Value::CsvReader(Rc::new(RefCell::new(reader)))
            }),
        ),
    );
    let make_writer = |args: &[Value], kw: &Kwargs, dict: bool| -> Value {
        let fieldnames = if dict {
            kw_get(kw, "fieldnames")
                .filter(|v| !v.is_none())
                .map(|v| py_iter_items(v).iter().map(py_str).collect::<Vec<_>>())
                .or_else(|| {
                    args.get(1)
                        .map(|v| py_iter_items(v).iter().map(py_str).collect())
                })
        } else {
            None
        };
        Value::CsvWriter(Rc::new(RefCell::new(CsvWriterData {
            file: args[0].clone(),
            delimiter: kw_get(kw, "delimiter")
                .map(py_arg_str)
                .unwrap_or_else(|| ",".into()),
            lineterminator: kw_get(kw, "lineterminator")
                .map(py_arg_str)
                .unwrap_or_else(|| "\r\n".into()),
            quoting: kw_get(kw, "quoting").map(py_to_i64_value).unwrap_or(0),
            quotechar: kw_get(kw, "quotechar")
                .map(py_arg_str)
                .unwrap_or_else(|| "\"".into()),
            fieldnames,
        })))
    };
    attrs.insert(
        "writer".into(),
        v_func(
            "writer",
            Rc::new(move |args: &[Value], kw: &Kwargs| make_writer(args, kw, false)),
        ),
    );
    let make_dict_writer = make_writer;
    attrs.insert(
        "DictWriter".into(),
        v_func(
            "DictWriter",
            Rc::new(move |args: &[Value], kw: &Kwargs| make_dict_writer(args, kw, true)),
        ),
    );
}
pub fn py_register_toml_module(attrs: &mut HashMap<String, Value>) {
    attrs.insert(
        "TOMLDecodeError".into(),
        Value::Class(py_exc_class("ValueError")),
    );
    attrs.insert(
        "loads".into(),
        v_func(
            "loads",
            Rc::new(|args: &[Value], _kw: &Kwargs| py_toml_loads(&py_arg_str(&args[0]))),
        ),
    );
    attrs.insert(
        "load".into(),
        v_func(
            "load",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                let read = py_attr(&args[0], "read");
                let data = py_call(&read, &[], &Vec::new());
                py_toml_loads(&py_decode_bytes(&py_arg_bytes(&data), "utf-8", "strict"))
            }),
        ),
    );
}
pub fn py_register_html_module(attrs: &mut HashMap<String, Value>) {
    attrs.insert(
        "escape".into(),
        v_func(
            "escape",
            Rc::new(|args: &[Value], kw: &Kwargs| {
                let quote = kw_get(kw, "quote")
                    .map(py_truthy)
                    .or_else(|| args.get(1).map(py_truthy))
                    .unwrap_or(true);
                v_str_owned(&py_html_escape(&py_arg_str(&args[0]), quote))
            }),
        ),
    );
    attrs.insert(
        "unescape".into(),
        v_func(
            "unescape",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                v_str_owned(&py_html_unescape(&py_arg_str(&args[0])))
            }),
        ),
    );
}
pub fn py_register_urllib_parse_module(attrs: &mut HashMap<String, Value>) {
    attrs.insert(
        "quote".into(),
        v_func(
            "quote",
            Rc::new(|args: &[Value], kw: &Kwargs| {
                let safe = kw_get(kw, "safe")
                    .map(py_arg_str)
                    .or_else(|| args.get(1).map(py_arg_str))
                    .unwrap_or_else(|| "/".into());
                v_str_owned(&py_url_quote(&py_arg_str(&args[0]), &safe, false))
            }),
        ),
    );
    attrs.insert(
        "quote_plus".into(),
        v_func(
            "quote_plus",
            Rc::new(|args: &[Value], kw: &Kwargs| {
                let safe = kw_get(kw, "safe")
                    .map(py_arg_str)
                    .or_else(|| args.get(1).map(py_arg_str))
                    .unwrap_or_default();
                v_str_owned(&py_url_quote(&py_arg_str(&args[0]), &safe, true))
            }),
        ),
    );
    attrs.insert(
        "unquote".into(),
        v_func(
            "unquote",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                v_str_owned(&py_url_unquote(&py_arg_str(&args[0]), false))
            }),
        ),
    );
    attrs.insert(
        "unquote_plus".into(),
        v_func(
            "unquote_plus",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                v_str_owned(&py_url_unquote(&py_arg_str(&args[0]), true))
            }),
        ),
    );
    attrs.insert(
        "urlencode".into(),
        v_func(
            "urlencode",
            Rc::new(|args: &[Value], kw: &Kwargs| {
                let doseq = kw_get(kw, "doseq").map(py_truthy).unwrap_or(false);
                let pairs: Vec<(String, Value)> = match &args[0] {
                    Value::Dict(_) => py_iter_items(&args[0])
                        .iter()
                        .map(|k| (py_str(k), py_subscript(&args[0], k)))
                        .collect(),
                    v => py_iter_items(v)
                        .iter()
                        .map(|pair| {
                            let items = py_iter_items(pair);
                            (py_str(&items[0]), items[1].clone())
                        })
                        .collect(),
                };
                let mut parts: Vec<String> = Vec::new();
                for (k, v) in pairs {
                    if doseq && matches!(v, Value::List(_) | Value::Tuple(_)) {
                        for item in py_iter_items(&v) {
                            parts.push(format!(
                                "{}={}",
                                py_url_quote(&k, "", true),
                                py_url_quote(&py_str(&item), "", true)
                            ));
                        }
                    } else {
                        parts.push(format!(
                            "{}={}",
                            py_url_quote(&k, "", true),
                            py_url_quote(&py_str(&v), "", true)
                        ));
                    }
                }
                v_str_owned(&parts.join("&"))
            }),
        ),
    );
    attrs.insert(
        "parse_qs".into(),
        v_func(
            "parse_qs",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                let dict = v_dict();
                for pair in py_arg_str(&args[0]).split('&') {
                    if pair.is_empty() {
                        continue;
                    }
                    let (k, v) = match pair.split_once('=') {
                        Some((k, v)) => (py_url_unquote(k, true), py_url_unquote(v, true)),
                        None => (py_url_unquote(pair, true), String::new()),
                    };
                    match py_dict_get(&dict, &v_str_owned(&k)) {
                        Some(Value::List(items)) => items.borrow_mut().push(v_str_owned(&v)),
                        _ => py_dict_set(&dict, &v_str_owned(&k), &v_list(vec![v_str_owned(&v)])),
                    }
                }
                dict
            }),
        ),
    );
    attrs.insert(
        "parse_qsl".into(),
        v_func(
            "parse_qsl",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                let mut out = Vec::new();
                for pair in py_arg_str(&args[0]).split('&') {
                    if pair.is_empty() {
                        continue;
                    }
                    let (k, v) = match pair.split_once('=') {
                        Some((k, v)) => (py_url_unquote(k, true), py_url_unquote(v, true)),
                        None => (py_url_unquote(pair, true), String::new()),
                    };
                    out.push(v_tuple(vec![v_str_owned(&k), v_str_owned(&v)]));
                }
                v_list(out)
            }),
        ),
    );
    attrs.insert(
        "urlparse".into(),
        v_func(
            "urlparse",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                let url = py_arg_str(&args[0]);
                let (scheme, rest) = match url.split_once("://") {
                    Some((s, r)) => (s.to_string(), r.to_string()),
                    None => (String::new(), url.clone()),
                };
                let (rest, fragment) = match rest.split_once('#') {
                    Some((r, f)) => (r.to_string(), f.to_string()),
                    None => (rest, String::new()),
                };
                let (rest, query) = match rest.split_once('?') {
                    Some((r, q)) => (r.to_string(), q.to_string()),
                    None => (rest, String::new()),
                };
                let (netloc, path) = if scheme.is_empty() {
                    (String::new(), rest)
                } else {
                    match rest.find('/') {
                        Some(idx) => (rest[..idx].to_string(), rest[idx..].to_string()),
                        None => (rest, String::new()),
                    }
                };
                v_tuple(vec![
                    v_str_owned(&scheme),
                    v_str_owned(&netloc),
                    v_str_owned(&path),
                    v_str(""),
                    v_str_owned(&query),
                    v_str_owned(&fragment),
                ])
            }),
        ),
    );
    attrs.insert(
        "urljoin".into(),
        v_func(
            "urljoin",
            Rc::new(|args: &[Value], _kw: &Kwargs| {
                let base = py_arg_str(&args[0]);
                let url = py_arg_str(&args[1]);
                if url.contains("://") {
                    return v_str_owned(&url);
                }
                if url.starts_with("//") {
                    let scheme = base.split("://").next().unwrap_or("");
                    return v_str_owned(&format!("{}:{}", scheme, url));
                }
                if url.starts_with('/') {
                    if let Some(idx) = base.find("://") {
                        let rest = &base[idx + 3..];
                        let host = rest.split('/').next().unwrap_or("");
                        return v_str_owned(&format!("{}://{}{}", &base[..idx], host, url));
                    }
                    return v_str_owned(&url);
                }
                let dir = match base.rfind('/') {
                    Some(idx) => &base[..idx + 1],
                    None => "",
                };
                v_str_owned(&format!("{}{}", dir, url))
            }),
        ),
    );
}
pub fn py_register_urllib_module(attrs: &mut HashMap<String, Value>) {
    let mut parse_attrs: HashMap<String, Value> = HashMap::new();
    py_register_urllib_parse_module(&mut parse_attrs);
    attrs.insert(
        "parse".into(),
        Value::Module(Rc::new(RefCell::new(ModuleData {
            name: "urllib.parse".to_string(),
            attrs: parse_attrs,
        }))),
    );
}
