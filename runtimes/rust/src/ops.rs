// 📌 Python版（src/asl）をRustへ移植するためのコア演算
// 💡 生成コードはPythonの値・例外・演算の意味をこの基盤のヘルパー経由で再現する
// 💡 Go版 runtimes/go/pyrt.go・pyops.go・pygenrt.go・pyhelpers2.go の担当A範囲を移植
use crate::*;
use std::cell::{Cell, RefCell};
use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

// 📌 例外クラスの登録表（Go版 pyExcClasses 相当）
thread_local! {
    // 💡 例外クラス名からクラスへの対応表
    static PY_EXC_CLASSES: RefCell<HashMap<String, Rc<ClassData>, FastBuildHasher>> =
        RefCell::new(HashMap::default());
    // 💡 例外クラス一式の登録が済んだか（毎回の表確認を避ける）
    static PY_EXC_INIT: Cell<bool> = const { Cell::new(false) };
    // 💡 再帰の深さ（Pythonの再帰上限に寄せる）
    static PY_DEPTH: Cell<i64> = const { Cell::new(0) };
    // 💡 現在処理中の例外（bare raise用）
    static PY_CURRENT_EXC: RefCell<Vec<Value>> = const { RefCell::new(Vec::new()) };
}

// 💡 例外クラスを定義して登録する（Go版 pyDefineExc 相当）
pub fn py_define_exc(name: &str, base: &str) -> Rc<ClassData> {
    // 💡 先に個別定義された場合は一括登録をしない（従来の挙動）
    PY_EXC_INIT.with(|done| done.set(true));
    let bases = if base.is_empty() {
        Vec::new()
    } else {
        vec![py_exc_class(base)]
    };
    let class = Rc::new(ClassData {
        name: name.to_string(),
        bases,
        methods: RefCell::new(HashMap::new()),
        class_vars: Rc::new(RefCell::new(HashMap::new())),
        dataclass_fields: RefCell::new(Vec::new()),
        frozen: Cell::new(false),
        builtin: Some(name.to_string()),
    });
    PY_EXC_CLASSES.with(|table| {
        table.borrow_mut().insert(name.to_string(), class.clone());
    });
    class
}

// 💡 組み込み例外クラス一式を初回だけ登録する（Go版 init 相当）
fn py_init_exc_classes() {
    if PY_EXC_INIT.with(|done| done.get()) {
        return;
    }
    PY_EXC_INIT.with(|done| done.set(true));
    py_define_exc("BaseException", "");
    py_define_exc("Exception", "BaseException");
    py_define_exc("KeyboardInterrupt", "BaseException");
    py_define_exc("SystemExit", "BaseException");
    for name in [
        "ArithmeticError",
        "AssertionError",
        "AttributeError",
        "EOFError",
        "ImportError",
        "LookupError",
        "NameError",
        "NotImplementedError",
        "OSError",
        "RecursionError",
        "RuntimeError",
        "SyntaxError",
        "TypeError",
        "ValueError",
    ] {
        py_define_exc(name, "Exception");
    }
    py_define_exc("OverflowError", "ArithmeticError");
    py_define_exc("ZeroDivisionError", "ArithmeticError");
    py_define_exc("FloatingPointError", "ArithmeticError");
    py_define_exc("IndexError", "LookupError");
    py_define_exc("KeyError", "LookupError");
    py_define_exc("UnicodeError", "ValueError");
    py_define_exc("UnicodeDecodeError", "UnicodeError");
    py_define_exc("UnicodeEncodeError", "UnicodeError");
    for name in [
        "FileNotFoundError",
        "IsADirectoryError",
        "NotADirectoryError",
        "PermissionError",
        "FileExistsError",
        "BrokenPipeError",
        "ConnectionError",
        "TimeoutError",
    ] {
        py_define_exc(name, "OSError");
    }
    py_define_exc("ModuleNotFoundError", "ImportError");
    py_define_exc("StopIteration", "Exception");
    py_define_exc("GeneratorExit", "BaseException");
    // 💡 Go版は参照時に定義されるものもあるが、ここでは一括で用意する
    py_define_exc("UnboundLocalError", "NameError");
}

// 💡 登録済みの例外クラスを引く（未登録ならNone）
fn py_exc_class_opt(name: &str) -> Option<Rc<ClassData>> {
    py_init_exc_classes();
    PY_EXC_CLASSES.with(|table| table.borrow().get(name).cloned())
}

// 💡 例外クラスを取得する（未登録名はException派生として登録する）
pub fn py_exc_class(name: &str) -> Rc<ClassData> {
    if let Some(class) = py_exc_class_opt(name) {
        return class;
    }
    py_define_exc(name, "Exception")
}

// 💡 標準ライブラリ例外クラスの共有（except照合のため、Go版 pySharedExcClass 相当）
pub fn py_shared_exc_class(key: &str, name: &str, base: &str) -> Rc<ClassData> {
    if let Some(class) = py_exc_class_opt(key) {
        return class;
    }
    let class = Rc::new(ClassData {
        name: name.to_string(),
        bases: vec![py_exc_class(base)],
        methods: RefCell::new(HashMap::new()),
        class_vars: Rc::new(RefCell::new(HashMap::new())),
        dataclass_fields: RefCell::new(Vec::new()),
        frozen: Cell::new(false),
        builtin: Some(name.to_string()),
    });
    PY_EXC_CLASSES.with(|table| {
        table.borrow_mut().insert(key.to_string(), class.clone());
    });
    class
}

// 💡 例外インスタンスを作る（Go版 pyNewExc 相当）
pub fn py_new_exc(class: &Rc<ClassData>, args: &[Value]) -> Value {
    let mut fields = HashMap::new();
    fields.insert("args".to_string(), v_tuple(args.to_vec()));
    Value::Obj(Rc::new(RefCell::new(ObjData {
        class: class.clone(),
        fields,
    })))
}

// 💡 例外のメッセージを取り出す（Go版 pyExcMsg 相当）
pub fn py_exc_msg(v: &Value) -> String {
    let obj = match v {
        Value::Obj(obj) => obj.clone(),
        _ => return py_str(v),
    };
    let (str_field, args) = {
        let data = obj.borrow();
        (
            data.fields.get("__str__").cloned(),
            data.fields.get("args").cloned(),
        )
    };
    if let Some(Value::Str(s)) = str_field {
        return s.to_string();
    }
    match args {
        Some(Value::Tuple(items)) => {
            if items.is_empty() {
                String::new()
            } else if items.len() == 1 {
                py_str(&items[0])
            } else {
                py_repr(&Value::Tuple(items))
            }
        }
        _ => String::new(),
    }
}

// 💡 例外インスタンスかどうか（Go版 pyIsExc 相当）
pub fn py_is_exc(v: &Value) -> bool {
    let class = match v {
        Value::Obj(obj) => obj.borrow().class.clone(),
        _ => return false,
    };
    let mut current = class;
    loop {
        if current.name == "BaseException" {
            return true;
        }
        if current.bases.is_empty() {
            return false;
        }
        current = current.bases[0].clone();
    }
}

// 💡 クラスが基底クラスのサブクラスかどうか（Go版 pyClassIsSub 相当）
pub fn py_class_is_sub(class: &Rc<ClassData>, base: &Rc<ClassData>) -> bool {
    if Rc::ptr_eq(class, base) {
        return true;
    }
    class.bases.iter().any(|b| py_class_is_sub(b, base))
}

// 💡 現在処理中の例外を積む
pub fn py_current_exc_push(v: Value) {
    PY_CURRENT_EXC.with(|stack| stack.borrow_mut().push(v));
}

// 💡 現在処理中の例外を取り除く
pub fn py_current_exc_pop() -> Option<Value> {
    PY_CURRENT_EXC.with(|stack| stack.borrow_mut().pop())
}

// 💡 bare raise相当（Go版 pyReraise 相当）
pub fn py_reraise() -> ! {
    let current = PY_CURRENT_EXC.with(|stack| stack.borrow().last().cloned());
    match current {
        Some(v) => py_raise_value(v),
        None => py_raise("RuntimeError", "No active exception to reraise"),
    }
}

// 💡 raise文相当（Go版 pyRaise 相当、value.rsのpy_raise(name,msg)と区別する）
pub fn py_raise_obj(v: &Value) -> ! {
    match v {
        Value::Obj(_) => py_raise_value(v.clone()),
        Value::Class(class) => {
            let instance = py_construct(class, &[], &Vec::new());
            py_raise_value(instance)
        }
        Value::Type(name) => {
            if let Some(class) = py_exc_class_opt(name) {
                py_raise_value(py_new_exc(&class, &[]));
            }
            py_raise("TypeError", "exceptions must derive from BaseException")
        }
        _ => py_raise("TypeError", "exceptions must derive from BaseException"),
    }
}

// 💡 except節の照合（クラス・タプル、Go版 pyExcMatches 相当）
pub fn py_exc_matches(exc: &Value, types: &Value) -> bool {
    let class = match exc {
        Value::Obj(obj) => obj.borrow().class.clone(),
        _ => return false,
    };
    match types {
        Value::Class(base) => py_class_is_sub(&class, base),
        Value::Tuple(items) => items.iter().any(|e| py_exc_matches(exc, e)),
        Value::Type(name) => match py_exc_class_opt(name) {
            Some(base) => py_class_is_sub(&class, &base),
            None => false,
        },
        _ => false,
    }
}

// 📌 再帰の深さ
// 💡 関数へ入る（上限超過でRecursionError）
#[inline]
pub fn py_enter() {
    PY_DEPTH.with(|depth| {
        let next = depth.get() + 1;
        depth.set(next);
        if next > 1000 {
            depth.set(next - 1);
            py_raise("RecursionError", "maximum recursion depth exceeded");
        }
    });
}

// 💡 関数から出る
#[inline]
pub fn py_leave() {
    PY_DEPTH.with(|depth| depth.set(depth.get() - 1));
}

// 💡 直接returnでも再帰の深さを確実に戻すガード
pub struct PyDepthGuard;

impl PyDepthGuard {
    #[inline]
    pub fn enter() -> Self {
        py_enter();
        PyDepthGuard
    }
}

impl Drop for PyDepthGuard {
    #[inline]
    fn drop(&mut self) {
        py_leave();
    }
}

// 📌 数値変換
// 💡 int（bool含む）かどうか
#[inline]
pub fn py_is_int(v: &Value) -> bool {
    matches!(v, Value::Int(_) | Value::Bool(_))
}

// 💡 数値（int・float・bool）かどうか
#[inline]
pub fn py_is_number(v: &Value) -> bool {
    matches!(v, Value::Int(_) | Value::Float(_) | Value::Bool(_))
}

// 💡 boolはintのサブクラスとして数値化する
pub fn py_to_big(v: &Value) -> BigInt {
    match v {
        Value::Int(n) => (**n).clone(),
        Value::Bool(true) => BigInt::from_i64(1),
        Value::Bool(false) => BigInt::from_i64(0),
        _ => py_raise(
            "TypeError",
            &format!("expected int, got {}", py_type_name(v)),
        ),
    }
}

// 💡 floatへ変換する（大きすぎるintはOverflowError）
pub fn py_to_float(v: &Value) -> f64 {
    match v {
        Value::Float(f) => *f,
        Value::Bool(true) => 1.0,
        Value::Bool(false) => 0.0,
        Value::Int(n) => {
            let f = n.to_f64();
            if f.is_infinite() {
                py_raise("OverflowError", "int too large to convert to float");
            }
            f
        }
        Value::Decimal(d) => decimal_to_float(d),
        _ => py_raise(
            "TypeError",
            &format!("expected number, got {}", py_type_name(v)),
        ),
    }
}

// 💡 i64に収まるint（bool含む）ならその値（BigIntの複写なし）
#[inline]
pub fn py_int_i64(v: &Value) -> Option<i64> {
    match v {
        Value::Int(n) => n.to_i64(),
        Value::Bool(true) => Some(1),
        Value::Bool(false) => Some(0),
        _ => None,
    }
}

// 💡 i64へ変換する（範囲外はOverflowError）
pub fn py_to_int64(v: &Value) -> i64 {
    if let Some(n) = py_int_i64(v) {
        return n;
    }
    match py_to_big(v).to_i64() {
        Some(n) => n,
        None => py_raise("OverflowError", "Python int too large to convert to C long"),
    }
}

// 📌 真偽判定
#[inline]
pub fn py_truthy(v: &Value) -> bool {
    match v {
        Value::None => false,
        Value::Bool(b) => *b,
        Value::Int(n) => !n.is_zero(),
        Value::Float(f) => *f != 0.0,
        Value::Str(s) => !s.is_empty(),
        Value::Bytes(b) => !b.is_empty(),
        Value::ByteArray(b) => !b.borrow().is_empty(),
        Value::List(items) => !items.borrow().is_empty(),
        Value::Tuple(items) => !items.is_empty(),
        Value::Dict(d) => !d.borrow().keys.is_empty(),
        Value::Set(s) => !s.borrow().items.is_empty(),
        Value::NamedTuple(nt) => !nt.items.is_empty(),
        Value::TimeTuple(items) => !items.is_empty(),
        Value::Range(r) => {
            // 💡 長さをBigIntで作らず、端の比較だけで空か判定する
            if r.step.signum() > 0 {
                r.start.cmp_big(&r.stop) == Ordering::Less
            } else if r.step.signum() < 0 {
                r.start.cmp_big(&r.stop) == Ordering::Greater
            } else {
                !py_range_len(r).is_zero()
            }
        }
        Value::Decimal(d) => decimal_sign(d) != 0,
        Value::DictView(view) => !view.dict.borrow().keys.is_empty(),
        _ => true,
    }
}

// 📌 型名
pub fn py_type_name(v: &Value) -> String {
    match v {
        Value::None => "NoneType".to_string(),
        Value::Bool(_) => "bool".to_string(),
        Value::Int(_) => "int".to_string(),
        Value::Float(_) => "float".to_string(),
        Value::Str(_) => "str".to_string(),
        Value::Bytes(_) => "bytes".to_string(),
        Value::ByteArray(_) => "bytearray".to_string(),
        Value::List(_) => "list".to_string(),
        Value::Tuple(_) => "tuple".to_string(),
        Value::Dict(_) => "dict".to_string(),
        Value::Set(s) => {
            if s.borrow().frozen {
                "frozenset".to_string()
            } else {
                "set".to_string()
            }
        }
        Value::Range(_) => "range".to_string(),
        Value::Slice(_) => "slice".to_string(),
        Value::Obj(obj) => obj.borrow().class.name.clone(),
        Value::Class(_) | Value::Type(_) => "type".to_string(),
        Value::Func(_) => "function".to_string(),
        Value::Module(_) => "module".to_string(),
        Value::Path(_) => "PosixPath".to_string(),
        Value::DateTime(d) => {
            if datetime_is_date_only(d) {
                "date".to_string()
            } else if datetime_is_time_only(d) {
                "time".to_string()
            } else {
                "datetime".to_string()
            }
        }
        Value::Delta(_) => "timedelta".to_string(),
        Value::Decimal(_) => "Decimal".to_string(),
        Value::NamedTuple(nt) => nt.type_name.clone(),
        Value::Pattern(_) => "Pattern".to_string(),
        Value::Match(_) => "Match".to_string(),
        Value::File(_) => "TextIOWrapper".to_string(),
        Value::Super(_) => "super".to_string(),
        Value::Iter(_) => "iterator".to_string(),
        Value::DictView(view) => format!("dict_{}", view.kind),
        Value::HashObj(_) => "HASH".to_string(),
        Value::HmacObj(_) => "HMAC".to_string(),
        Value::CsvReader(_) => "reader".to_string(),
        Value::CsvWriter(_) => "writer".to_string(),
        Value::ArgParser(_) => "ArgumentParser".to_string(),
        Value::Namespace(_) => "Namespace".to_string(),
        Value::Stat(_) => "os.stat_result".to_string(),
        Value::TimeTuple(_) => "struct_time".to_string(),
        Value::LocalContext(_) => "Context".to_string(),
        Value::SeqMatcher(_) => "SequenceMatcher".to_string(),
        Value::Ellipsis => "ellipsis".to_string(),
        Value::NotImplemented => "NotImplementedType".to_string(),
        Value::Unbound | Value::NoDefault => "object".to_string(),
    }
}

// 📌 文字列化（str / repr）
// 💡 intの文字列化（4300桁制限付き）
pub fn py_int_to_str(n: &BigInt) -> String {
    let s = n.to_string();
    let digits = s.strip_prefix('-').unwrap_or(&s).len();
    if digits > 4300 {
        py_raise(
            "ValueError",
            "Exceeds the limit (4300 digits) for integer string conversion; \
             use sys.set_int_max_str_digits() to increase the limit",
        );
    }
    s
}

// 💡 Pythonのfloat repr（最短往復・指数表記の閾値も合わせる）
pub fn py_float_repr(f: f64) -> String {
    if f.is_nan() {
        return "nan".to_string();
    }
    if f == f64::INFINITY {
        return "inf".to_string();
    }
    if f == f64::NEG_INFINITY {
        return "-inf".to_string();
    }
    if f == 0.0 {
        if f.is_sign_negative() {
            return "-0.0".to_string();
        }
        return "0.0".to_string();
    }
    // 💡 RustのLowerExpは最短往復の桁数になるが、末尾の数字が
    // Python repr（最短の中で真値に最も近いもの）とずれることが
    // ある（例: 771558860699787.3 と .2）。同じ桁数で正しく
    // 丸めた表記が往復するならそちらを使い、しない場合だけ
    // Rustの表記へ戻す。
    let neg = f < 0.0;
    let a = f.abs();
    let s = format!("{:e}", a);
    let (mant, exp_str) = s.split_once('e').unwrap_or((&s, "0"));
    let mut exp: i32 = exp_str.parse().unwrap_or(0);
    let mut digits: String = mant.chars().filter(|c| *c != '.').collect();
    let rounded = format!("{:.*e}", digits.len() - 1, a);
    if rounded.parse::<f64>() == Ok(a) {
        if let Some((rmant, rexp)) = rounded.split_once('e') {
            digits = rmant.chars().filter(|c| *c != '.').collect();
            exp = rexp.parse().unwrap_or(exp);
        }
    }
    while digits.len() > 1 && digits.ends_with('0') {
        digits.pop();
    }
    let out = if exp < -4 || exp >= 16 {
        // 💡 指数表記（仮数は1桁.残り、指数は符号＋2桁以上）
        let mut m = digits[..1].to_string();
        if digits.len() > 1 {
            m.push('.');
            m.push_str(&digits[1..]);
        }
        let sign = if exp < 0 { "-" } else { "+" };
        format!("{}e{}{:02}", m, sign, exp.abs())
    } else if exp >= 0 {
        let e = exp as usize;
        if digits.len() > e + 1 {
            format!("{}.{}", &digits[..e + 1], &digits[e + 1..])
        } else {
            format!("{}{}.0", digits, "0".repeat(e + 1 - digits.len()))
        }
    } else {
        format!("0.{}{}", "0".repeat((-exp - 1) as usize), digits)
    };
    if neg {
        format!("-{}", out)
    } else {
        out
    }
}

// 💡 Pythonの文字列repr（引用符の選択・エスケープ）
pub fn py_str_repr(s: &str) -> String {
    let quote = if s.contains('\'') && !s.contains('"') {
        '"'
    } else {
        '\''
    };
    let mut out = String::new();
    out.push(quote);
    for r in s.chars() {
        match r {
            c if c == quote => {
                out.push('\\');
                out.push(c);
            }
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 || c as u32 == 0x7f => {
                out.push_str(&format!("\\x{:02x}", c as u32));
            }
            c => {
                if py_is_printable(c) {
                    out.push(c);
                } else if (c as u32) <= 0xffff {
                    out.push_str(&format!("\\u{:04x}", c as u32));
                } else {
                    out.push_str(&format!("\\U{:08x}", c as u32));
                }
            }
        }
    }
    out.push(quote);
    out
}

// 💡 Pythonのbytes repr
pub fn py_bytes_repr(data: &[u8]) -> String {
    let mut out = String::from("b'");
    for &c in data {
        match c {
            b'\'' => out.push_str("\\'"),
            b'\\' => out.push_str("\\\\"),
            b'\n' => out.push_str("\\n"),
            b'\r' => out.push_str("\\r"),
            b'\t' => out.push_str("\\t"),
            0x20..=0x7e => out.push(c as char),
            _ => out.push_str(&format!("\\x{:02x}", c)),
        }
    }
    out.push('\'');
    out
}

// 💡 列のrepr補助
fn py_repr_seq(items: &[Value], open: &str, close: &str) -> String {
    let parts: Vec<String> = items.iter().map(py_repr).collect();
    format!("{}{}{}", open, parts.join(", "), close)
}

// 💡 Pythonのrepr
pub fn py_repr(v: &Value) -> String {
    match v {
        Value::None => "None".to_string(),
        Value::Bool(true) => "True".to_string(),
        Value::Bool(false) => "False".to_string(),
        Value::Int(n) => py_int_to_str(n),
        Value::Float(f) => py_float_repr(*f),
        Value::Str(s) => py_str_repr(s),
        Value::Bytes(b) => py_bytes_repr(b),
        Value::ByteArray(b) => format!("bytearray({})", py_bytes_repr(&b.borrow())),
        Value::List(items) => {
            let items = items.borrow().clone();
            py_repr_seq(&items, "[", "]")
        }
        Value::Tuple(items) => {
            if items.len() == 1 {
                format!("({},)", py_repr(&items[0]))
            } else {
                py_repr_seq(items, "(", ")")
            }
        }
        Value::Dict(d) => {
            let keys = d.borrow().keys.clone();
            let parts: Vec<String> = keys
                .iter()
                .map(|k| {
                    let val = with_key_id(k, |id| d.borrow().vals.get(id).cloned())
                        .unwrap_or(Value::None);
                    format!("{}: {}", py_repr(k), py_repr(&val))
                })
                .collect();
            format!("{{{}}}", parts.join(", "))
        }
        Value::Set(s) => {
            let (items, frozen) = {
                let data = s.borrow();
                (data.items.clone(), data.frozen)
            };
            if items.is_empty() {
                if frozen {
                    "frozenset()".to_string()
                } else {
                    "set()".to_string()
                }
            } else {
                let body = py_repr_seq(&items, "{", "}");
                if frozen {
                    format!("frozenset({})", body)
                } else {
                    body
                }
            }
        }
        Value::NamedTuple(nt) => {
            let parts: Vec<String> = nt
                .items
                .iter()
                .enumerate()
                .map(|(i, e)| format!("{}={}", nt.names[i], py_repr(e)))
                .collect();
            format!("{}({})", nt.type_name, parts.join(", "))
        }
        Value::Range(r) => {
            if r.step.cmp_big(&BigInt::from_i64(1)) == Ordering::Equal {
                format!("range({}, {})", r.start.to_string(), r.stop.to_string())
            } else {
                format!(
                    "range({}, {}, {})",
                    r.start.to_string(),
                    r.stop.to_string(),
                    r.step.to_string()
                )
            }
        }
        Value::Obj(obj) => {
            let (class, fields) = {
                let data = obj.borrow();
                (data.class.clone(), data.fields.clone())
            };
            if py_is_exc(v) {
                if let Some(Value::Tuple(items)) = fields.get("args") {
                    let parts: Vec<String> = items.iter().map(py_repr).collect();
                    return format!("{}({})", class.name, parts.join(", "));
                }
            }
            if let Some(m) = py_find_method(&class, "__repr__") {
                return py_str(&(m.func)(v.clone(), &[], &Vec::new()));
            }
            // 💡 dataclassは Class(field=value, ...) 形式
            let dataclass_fields = class.dataclass_fields.borrow().clone();
            if !dataclass_fields.is_empty() {
                let parts: Vec<String> = dataclass_fields
                    .iter()
                    .map(|f| {
                        let val = fields.get(f).cloned().unwrap_or(Value::None);
                        format!("{}={}", f, py_repr(&val))
                    })
                    .collect();
                return format!("{}({})", class.name, parts.join(", "));
            }
            if let Some(Value::Str(name)) = fields.get("__enum_name__") {
                let val = fields.get("value").cloned().unwrap_or(Value::None);
                return format!("<{}.{}: {}>", class.name, name, py_repr(&val));
            }
            format!("<{} object>", class.name)
        }
        Value::Class(c) => format!("<class '{}'>", c.name),
        Value::Type(name) => format!("<class '{}'>", name),
        Value::Path(p) => format!("PosixPath({})", py_str_repr(p)),
        Value::DateTime(d) => datetime_repr(d),
        Value::Delta(d) => delta_repr(d),
        Value::Decimal(d) => format!("Decimal('{}')", decimal_to_string(d)),
        Value::Pattern(p) => format!("re.compile({})", py_str_repr(&pattern_source(p))),
        Value::Func(f) => format!("<function {}>", f.name),
        Value::Module(m) => format!("<module '{}'>", m.borrow().name),
        Value::Slice(s) => format!(
            "slice({}, {}, {})",
            py_repr(&s.start),
            py_repr(&s.stop),
            py_repr(&s.step)
        ),
        Value::Ellipsis => "Ellipsis".to_string(),
        Value::NotImplemented => "NotImplemented".to_string(),
        Value::DictView(view) => {
            let items = py_dict_view_items(view);
            format!("dict_{}({})", view.kind, py_repr_seq(&items, "[", "]"))
        }
        Value::TimeTuple(items) => py_repr_seq(items, "(", ")"),
        Value::Namespace(ns) => namespace_repr(ns),
        Value::Stat(st) => stat_repr(st),
        _ => format!("<{} object>", py_type_name(v)),
    }
}

// 💡 Pythonのstr
pub fn py_str(v: &Value) -> String {
    match v {
        Value::Str(s) => s.to_string(),
        Value::Obj(obj) => {
            let (class, fields) = {
                let data = obj.borrow();
                (data.class.clone(), data.fields.clone())
            };
            if py_is_exc(v) {
                // 💡 OSError系は strerror 形式を持つ場合がある
                if let Some(Value::Str(s)) = fields.get("__str__") {
                    return s.to_string();
                }
                return py_exc_msg(v);
            }
            if let Some(m) = py_find_method(&class, "__str__") {
                return py_str(&(m.func)(v.clone(), &[], &Vec::new()));
            }
            if let Some(Value::Str(name)) = fields.get("__enum_name__") {
                return format!("{}.{}", class.name, name);
            }
            py_repr(v)
        }
        Value::Path(p) => p.to_string(),
        Value::DateTime(d) => datetime_to_string(d),
        Value::Delta(d) => delta_to_string(d),
        Value::Decimal(d) => decimal_to_string(d),
        Value::Bytes(b) => py_bytes_repr(b),
        _ => py_repr(v),
    }
}

// 📌 ハッシュ可能なキーの識別子
pub fn py_key_id(v: &Value) -> String {
    match v {
        Value::None => "none:".to_string(),
        Value::Bool(true) => "num:1".to_string(),
        Value::Bool(false) => "num:0".to_string(),
        Value::Int(n) => format!("num:{}", n.to_string()),
        Value::Float(f) => {
            if *f == f.trunc() && f.is_finite() {
                if let Some(n) = float_to_big_exact(*f) {
                    return format!("num:{}", n.to_string());
                }
            }
            format!("float:{:x}", f.to_bits())
        }
        Value::Str(s) => format!("str:{}", s),
        Value::Bytes(b) => {
            // 💡 バイト列はLatin-1相当でそのまま埋め込む（Go版 string(x) 相当）
            let body: String = b.iter().map(|c| *c as char).collect();
            format!("bytes:{}", body)
        }
        Value::Tuple(items) => {
            let parts: Vec<String> = items.iter().map(py_key_id).collect();
            format!("tuple:({})", parts.join(","))
        }
        Value::NamedTuple(nt) => {
            let parts: Vec<String> = nt.items.iter().map(py_key_id).collect();
            format!("tuple:({})", parts.join(","))
        }
        Value::Set(s) => {
            let (items, frozen) = {
                let data = s.borrow();
                (data.items.clone(), data.frozen)
            };
            if frozen {
                let mut ids: Vec<String> = items.iter().map(py_key_id).collect();
                ids.sort();
                return format!("frozenset:{{{}}}", ids.join(","));
            }
            py_raise(
                "TypeError",
                &format!("unhashable type: '{}'", py_type_name(v)),
            )
        }
        Value::Obj(obj) => format!("obj:{:p}", Rc::as_ptr(obj)),
        Value::Class(c) => format!("class:{:p}", Rc::as_ptr(c)),
        Value::Type(name) => format!("type:{}", name),
        Value::DateTime(d) => format!("dt:{}", datetime_repr(d)),
        Value::Delta(d) => format!("delta:{}", delta_micros_string(d)),
        Value::Decimal(d) => format!("dec:{}", decimal_normalized_key(d)),
        Value::Path(p) => format!("path:{}", p),
        Value::Range(r) => format!(
            "range:{},{},{}",
            r.start.to_string(),
            r.stop.to_string(),
            r.step.to_string()
        ),
        Value::Func(f) => format!("func:{:p}", Rc::as_ptr(f)),
        Value::Module(m) => format!("module:{:p}", Rc::as_ptr(m)),
        Value::Ellipsis => "ellipsis:".to_string(),
        Value::NotImplemented => "notimplemented:".to_string(),
        _ => py_raise(
            "TypeError",
            &format!("unhashable type: '{}'", py_type_name(v)),
        ),
    }
}

// 📌 キー識別子の割当てなし参照
// 💡 辞書・集合の参照はキー識別子（"str:..."等）の文字列を毎回
// 💡 format!で割り当てていた。短いキーはスタック上のバッファへ
// 💡 組み立ててそのまま表を引く。組み立てられない型・長いキーは
// 💡 従来どおりpy_key_idの割当てへ落とす（識別子の内容は同一）

// 💡 バッファへ書く（収まらなければNone）
fn key_id_write(buf: &mut [u8], pos: &mut usize, bytes: &[u8]) -> Option<()> {
    if *pos + bytes.len() > buf.len() {
        return None;
    }
    buf[*pos..*pos + bytes.len()].copy_from_slice(bytes);
    *pos += bytes.len();
    Some(())
}

// 💡 i64を10進で書く
fn key_id_write_i64(buf: &mut [u8], pos: &mut usize, n: i64) -> Option<()> {
    let mut digits = [0u8; 20];
    let mut len = 0usize;
    let mut x = n.unsigned_abs();
    loop {
        digits[len] = b'0' + (x % 10) as u8;
        len += 1;
        x /= 10;
        if x == 0 {
            break;
        }
    }
    if n < 0 {
        key_id_write(buf, pos, b"-")?;
    }
    for i in (0..len).rev() {
        key_id_write(buf, pos, &digits[i..i + 1])?;
    }
    Some(())
}

// 💡 ポインタを{:p}形式（0x＋16進小文字）で書く
fn key_id_write_ptr(buf: &mut [u8], pos: &mut usize, ptr: usize) -> Option<()> {
    key_id_write(buf, pos, b"0x")?;
    let mut digits = [0u8; 16];
    let mut len = 0usize;
    let mut x = ptr;
    loop {
        let d = (x & 0xf) as u8;
        digits[len] = if d < 10 { b'0' + d } else { b'a' + d - 10 };
        len += 1;
        x >>= 4;
        if x == 0 {
            break;
        }
    }
    for i in (0..len).rev() {
        key_id_write(buf, pos, &digits[i..i + 1])?;
    }
    Some(())
}

// 💡 キー識別子をバッファへ組み立てる（対応外はNone）
fn py_key_id_into<'a>(v: &Value, buf: &'a mut [u8; 80]) -> Option<&'a str> {
    let mut pos = 0usize;
    match v {
        Value::None => key_id_write(buf, &mut pos, b"none:")?,
        Value::Bool(true) => key_id_write(buf, &mut pos, b"num:1")?,
        Value::Bool(false) => key_id_write(buf, &mut pos, b"num:0")?,
        Value::Int(n) => {
            let value = n.to_i64()?;
            key_id_write(buf, &mut pos, b"num:")?;
            key_id_write_i64(buf, &mut pos, value)?;
        }
        Value::Str(s) => {
            key_id_write(buf, &mut pos, b"str:")?;
            key_id_write(buf, &mut pos, s.as_bytes())?;
        }
        Value::Type(name) => {
            key_id_write(buf, &mut pos, b"type:")?;
            key_id_write(buf, &mut pos, name.as_bytes())?;
        }
        Value::Path(path) => {
            key_id_write(buf, &mut pos, b"path:")?;
            key_id_write(buf, &mut pos, path.as_bytes())?;
        }
        Value::Obj(obj) => {
            key_id_write(buf, &mut pos, b"obj:")?;
            key_id_write_ptr(buf, &mut pos, Rc::as_ptr(obj) as usize)?;
        }
        Value::Class(c) => {
            key_id_write(buf, &mut pos, b"class:")?;
            key_id_write_ptr(buf, &mut pos, Rc::as_ptr(c) as usize)?;
        }
        Value::Func(f) => {
            key_id_write(buf, &mut pos, b"func:")?;
            key_id_write_ptr(buf, &mut pos, Rc::as_ptr(f) as usize)?;
        }
        Value::Module(m) => {
            key_id_write(buf, &mut pos, b"module:")?;
            key_id_write_ptr(buf, &mut pos, Rc::as_ptr(m) as usize)?;
        }
        Value::Ellipsis => key_id_write(buf, &mut pos, b"ellipsis:")?,
        Value::NotImplemented => key_id_write(buf, &mut pos, b"notimplemented:")?,
        _ => return None,
    }
    std::str::from_utf8(&buf[..pos]).ok()
}

// 💡 キー識別子を借りて処理する（割当ては必要な場合だけ）
pub fn with_key_id<R>(v: &Value, f: impl FnOnce(&str) -> R) -> R {
    let mut buf = [0u8; 80];
    match py_key_id_into(v, &mut buf) {
        Some(id) => f(id),
        None => f(&py_key_id(v)),
    }
}

// 💡 値のキー識別子が与えた文字列と一致するか
pub fn py_key_id_eq(v: &Value, id: &str) -> bool {
    with_key_id(v, |own| own == id)
}

// 💡 ハッシュ可能かどうか（py_key_idが通るかで判定）
pub fn py_hashable(v: &Value) -> bool {
    match v {
        Value::List(_) | Value::Dict(_) | Value::ByteArray(_) | Value::DictView(_) => false,
        Value::Set(s) => s.borrow().frozen,
        Value::Tuple(items) => items.iter().all(py_hashable),
        Value::NamedTuple(nt) => nt.items.iter().all(py_hashable),
        Value::Slice(_) | Value::Iter(_) | Value::Super(_) => false,
        _ => true,
    }
}

// 💡 floatの正確な整数値（整数でなければNone）
fn float_to_big_exact(f: f64) -> Option<BigInt> {
    if !f.is_finite() || f != f.trunc() {
        return None;
    }
    if f == 0.0 {
        return Some(BigInt::from_i64(0));
    }
    // 💡 f = mantissa * 2^shift へ分解する
    let bits = f.to_bits();
    let sign = if bits >> 63 == 1 { -1i64 } else { 1i64 };
    let exp = ((bits >> 52) & 0x7ff) as i64;
    let frac = bits & ((1u64 << 52) - 1);
    let (mantissa, shift) = if exp == 0 {
        (frac as i64, -1074i64)
    } else {
        ((frac | (1u64 << 52)) as i64, exp - 1075)
    };
    let base = BigInt::from_i64(sign * mantissa);
    if shift >= 0 {
        Some(base.shl(shift as usize))
    } else {
        // 💡 整数である以上、右シフトで割り切れる
        Some(base.shr((-shift) as usize))
    }
}

// 📌 等しさ・順序
pub fn py_eq(a: &Value, b: &Value) -> bool {
    if a.is_none() || b.is_none() {
        return a.is_none() && b.is_none();
    }
    if py_is_number(a) && py_is_number(b) {
        return py_num_cmp(a, b) == 0;
    }
    match (a, b) {
        // 💡 インターン済み文字列は同一Rcなら内容比較を省ける
        (Value::Str(x), Value::Str(y)) => Rc::ptr_eq(x, y) || x == y,
        (Value::Bytes(x), Value::Bytes(y)) => Rc::ptr_eq(x, y) || x == y,
        (Value::Bytes(x), Value::ByteArray(y)) => **x == *y.borrow(),
        (Value::ByteArray(x), Value::Bytes(y)) => *x.borrow() == **y,
        (Value::ByteArray(x), Value::ByteArray(y)) => *x.borrow() == *y.borrow(),
        (Value::List(x), Value::List(y)) => {
            // 💡 全要素を複写せず、添字ごとに借りて比べる
            // 💡 （比較中の書き換えでも借用を跨がない）
            let len = x.borrow().len();
            if len != y.borrow().len() {
                return false;
            }
            for i in 0..len {
                let (xe, ye) = {
                    let (xb, yb) = (x.borrow(), y.borrow());
                    match (xb.get(i), yb.get(i)) {
                        (Some(xe), Some(ye)) => (xe.clone(), ye.clone()),
                        _ => return false,
                    }
                };
                if !py_eq(&xe, &ye) {
                    return false;
                }
            }
            true
        }
        (Value::Tuple(x), Value::Tuple(y)) => py_seq_eq(x, y),
        (Value::Tuple(x), Value::NamedTuple(y)) => py_seq_eq(x, &y.items),
        (Value::NamedTuple(x), Value::NamedTuple(y)) => py_seq_eq(&x.items, &y.items),
        (Value::NamedTuple(x), Value::Tuple(y)) => py_seq_eq(&x.items, y),
        (Value::Dict(x), Value::Dict(y)) => {
            // 💡 表全体を複写せず、キー列だけ借りて値同士を比べる
            let x_keys = x.borrow().keys.clone();
            if x_keys.len() != y.borrow().keys.len() {
                return false;
            }
            x_keys.iter().all(|k| {
                let pair = with_key_id(k, |id| {
                    match (x.borrow().vals.get(id), y.borrow().vals.get(id)) {
                        (Some(xv), Some(yv)) => Some((xv.clone(), yv.clone())),
                        _ => None,
                    }
                });
                match pair {
                    Some((xv, yv)) => py_eq(&xv, &yv),
                    None => false,
                }
            })
        }
        (Value::Set(_), Value::DictView(y)) if y.kind != "values" => {
            let set = py_to_set(&py_dict_view_items(y));
            py_eq(a, &set)
        }
        (Value::Set(x), Value::Set(y)) => {
            let x_items = x.borrow().items.clone();
            if x_items.len() != y.borrow().items.len() {
                return false;
            }
            x_items
                .iter()
                .all(|e| with_key_id(e, |id| y.borrow().set.contains(id)))
        }
        (Value::DictView(x), _) => {
            if x.kind == "values" {
                return py_is(a, b);
            }
            let set = py_to_set(&py_dict_view_items(x));
            py_eq(&set, b)
        }
        (Value::Range(x), Value::Range(y)) => {
            // 💡 rangeの等しさは生成する列で決まる
            let (la, lb) = (py_range_len(x), py_range_len(y));
            if la.cmp_big(&lb) != Ordering::Equal {
                return false;
            }
            if la.is_zero() {
                return true;
            }
            if x.start.cmp_big(&y.start) != Ordering::Equal {
                return false;
            }
            if la.cmp_big(&BigInt::from_i64(1)) == Ordering::Equal {
                return true;
            }
            x.step.cmp_big(&y.step) == Ordering::Equal
        }
        (Value::Obj(x), Value::Obj(y)) => {
            if Rc::ptr_eq(x, y) {
                return true;
            }
            let class = x.borrow().class.clone();
            if let Some(m) = py_find_method(&class, "__eq__") {
                let r = (m.func)(a.clone(), std::slice::from_ref(b), &Vec::new());
                if matches!(r, Value::NotImplemented) {
                    return false;
                }
                return py_truthy(&r);
            }
            // 💡 dataclassはフィールドの組で比べる（表全体は複写しない）
            let field_count = class.dataclass_fields.borrow().len();
            if field_count > 0 && Rc::ptr_eq(&class, &y.borrow().class) {
                for i in 0..field_count {
                    let f = class.dataclass_fields.borrow()[i].clone();
                    let xv = x.borrow().fields.get(&f).cloned().unwrap_or(Value::None);
                    let yv = y.borrow().fields.get(&f).cloned().unwrap_or(Value::None);
                    if !py_eq(&xv, &yv) {
                        return false;
                    }
                }
                return true;
            }
            false
        }
        (Value::Path(x), Value::Path(y)) => x == y,
        (Value::DateTime(x), Value::DateTime(y)) => datetime_equal(x, y),
        (Value::Delta(x), Value::Delta(y)) => delta_cmp(x, y) == 0,
        (Value::Decimal(x), _) if py_is_number(b) => decimal_cmp_number(x, b) == 0,
        (Value::Decimal(x), Value::Decimal(y)) => decimal_cmp(x, y) == 0,
        (_, Value::Decimal(y)) if py_is_number(a) => decimal_cmp_number(y, a) == 0,
        (Value::Class(x), Value::Class(y)) => Rc::ptr_eq(x, y),
        (Value::Type(x), Value::Type(y)) => x == y,
        (Value::Ellipsis, Value::Ellipsis) => true,
        (Value::NotImplemented, Value::NotImplemented) => true,
        _ => py_is(a, b),
    }
}

// 💡 列の等しさ
fn py_seq_eq(a: &[Value], b: &[Value]) -> bool {
    a.len() == b.len() && a.iter().zip(b.iter()).all(|(x, y)| py_eq(x, y))
}

// 💡 数値比較（int/float/bool/Decimalを正確に比べる、NaNは2）
pub fn py_num_cmp(a: &Value, b: &Value) -> i32 {
    if let Value::Decimal(d) = a {
        return decimal_cmp_number(d, b);
    }
    if let Value::Decimal(d) = b {
        return -decimal_cmp_number(d, a);
    }
    let a_float = matches!(a, Value::Float(_));
    let b_float = matches!(b, Value::Float(_));
    if !a_float && !b_float {
        // 💡 i64に収まる同士はBigIntを複写せず比べる
        if let (Some(x), Some(y)) = (py_int_i64(a), py_int_i64(b)) {
            return match x.cmp(&y) {
                Ordering::Less => -1,
                Ordering::Equal => 0,
                Ordering::Greater => 1,
            };
        }
        return match py_to_big(a).cmp_big(&py_to_big(b)) {
            Ordering::Less => -1,
            Ordering::Equal => 0,
            Ordering::Greater => 1,
        };
    }
    if let Value::Float(f) = a {
        if f.is_nan() {
            return 2;
        }
    }
    if let Value::Float(f) = b {
        if f.is_nan() {
            return 2;
        }
    }
    // 💡 intとfloatは正確に比べる（floatを有理数として分解）
    let cmp = match (a, b) {
        (Value::Float(x), Value::Float(y)) => x.partial_cmp(y).unwrap_or(Ordering::Equal),
        (Value::Float(x), _) => cmp_float_big(*x, &py_to_big(b)),
        (_, Value::Float(y)) => cmp_float_big(*y, &py_to_big(a)).reverse(),
        _ => Ordering::Equal,
    };
    match cmp {
        Ordering::Less => -1,
        Ordering::Equal => 0,
        Ordering::Greater => 1,
    }
}

// 💡 floatとBigIntの正確な比較
fn cmp_float_big(f: f64, n: &BigInt) -> Ordering {
    if f == f64::INFINITY {
        return Ordering::Greater;
    }
    if f == f64::NEG_INFINITY {
        return Ordering::Less;
    }
    if f == f.trunc() {
        if let Some(big) = float_to_big_exact(f) {
            return big.cmp_big(n);
        }
    }
    // 💡 非整数floatは床との比較で決まる
    let floor_big = float_to_big_exact(f.floor()).unwrap_or_else(|| BigInt::from_i64(0));
    match floor_big.cmp_big(n) {
        Ordering::Less => Ordering::Less,
        // 💡 floor == n なら f > n、floor > n なら f > n
        _ => Ordering::Greater,
    }
}

// 💡 順序比較（比べられない型はTypeError、NaNは2）
pub fn py_compare(a: &Value, b: &Value) -> i32 {
    let a_num = py_is_number(a) || matches!(a, Value::Decimal(_));
    let b_num = py_is_number(b) || matches!(b, Value::Decimal(_));
    if a_num && b_num {
        return py_num_cmp(a, b);
    }
    let cmp = match (a, b) {
        (Value::Str(x), Value::Str(y)) => {
            if Rc::ptr_eq(x, y) {
                Some(Ordering::Equal)
            } else {
                Some(x.cmp(y))
            }
        }
        (Value::Bytes(x), Value::Bytes(y)) => Some(x.cmp(y)),
        (Value::Bytes(x), Value::ByteArray(y)) => Some((**x).cmp(&y.borrow())),
        (Value::ByteArray(x), Value::Bytes(y)) => Some(x.borrow().as_slice().cmp(y)),
        (Value::List(x), Value::List(y)) => {
            // 💡 全要素を複写せず、添字ごとに借りて比べる
            let mut i = 0usize;
            loop {
                let pair = {
                    let (xb, yb) = (x.borrow(), y.borrow());
                    match (xb.get(i), yb.get(i)) {
                        (Some(xe), Some(ye)) => Some((xe.clone(), ye.clone())),
                        _ => None,
                    }
                };
                match pair {
                    Some((xe, ye)) => {
                        if !py_eq(&xe, &ye) {
                            return py_compare(&xe, &ye);
                        }
                        i += 1;
                    }
                    None => {
                        return match x.borrow().len().cmp(&y.borrow().len()) {
                            Ordering::Less => -1,
                            Ordering::Equal => 0,
                            Ordering::Greater => 1,
                        };
                    }
                }
            }
        }
        (Value::Tuple(x), Value::Tuple(y)) => return py_seq_cmp(x, y),
        (Value::Tuple(x), Value::NamedTuple(y)) => return py_seq_cmp(x, &y.items),
        (Value::NamedTuple(x), Value::Tuple(y)) => return py_seq_cmp(&x.items, y),
        (Value::DateTime(x), Value::DateTime(y)) => {
            return datetime_cmp(x, y);
        }
        (Value::Delta(x), Value::Delta(y)) => {
            return delta_cmp(x, y);
        }
        (Value::Path(x), Value::Path(y)) => Some(x.cmp(y)),
        _ => None,
    };
    match cmp {
        Some(Ordering::Less) => -1,
        Some(Ordering::Equal) => 0,
        Some(Ordering::Greater) => 1,
        None => py_raise(
            "TypeError",
            &format!(
                "'<' not supported between instances of '{}' and '{}'",
                py_type_name(a),
                py_type_name(b)
            ),
        ),
    }
}

// 💡 列の辞書式比較
fn py_seq_cmp(a: &[Value], b: &[Value]) -> i32 {
    for i in 0..a.len().min(b.len()) {
        if !py_eq(&a[i], &b[i]) {
            return py_compare(&a[i], &b[i]);
        }
    }
    match a.len().cmp(&b.len()) {
        Ordering::Less => -1,
        Ordering::Equal => 0,
        Ordering::Greater => 1,
    }
}

// 💡 is演算子（Go版 pyIs 相当）
pub fn py_is(a: &Value, b: &Value) -> bool {
    if a.is_none() || b.is_none() {
        return a.is_none() && b.is_none();
    }
    // 💡 小さい整数・boolは同一視される（CPythonのキャッシュ相当）
    if py_is_int(a) && py_is_int(b) {
        let a_bool = matches!(a, Value::Bool(_));
        let b_bool = matches!(b, Value::Bool(_));
        if a_bool == b_bool {
            if let (Some(x), Some(y)) = (py_int_i64(a), py_int_i64(b)) {
                return x == y;
            }
            return py_to_big(a).cmp_big(&py_to_big(b)) == Ordering::Equal;
        }
        return false;
    }
    match (a, b) {
        (Value::Str(x), Value::Str(y)) => x == y,
        (Value::Float(x), Value::Float(y)) => x.to_bits() == y.to_bits(),
        (Value::Bool(x), Value::Bool(y)) => x == y,
        (Value::Ellipsis, Value::Ellipsis) => true,
        (Value::NotImplemented, Value::NotImplemented) => true,
        (Value::List(x), Value::List(y)) => Rc::ptr_eq(x, y),
        (Value::Dict(x), Value::Dict(y)) => Rc::ptr_eq(x, y),
        (Value::Set(x), Value::Set(y)) => Rc::ptr_eq(x, y),
        (Value::ByteArray(x), Value::ByteArray(y)) => Rc::ptr_eq(x, y),
        (Value::Obj(x), Value::Obj(y)) => Rc::ptr_eq(x, y),
        (Value::Class(x), Value::Class(y)) => Rc::ptr_eq(x, y),
        (Value::Func(x), Value::Func(y)) => Rc::ptr_eq(x, y),
        (Value::Module(x), Value::Module(y)) => Rc::ptr_eq(x, y),
        (Value::Tuple(x), Value::Tuple(y)) => Rc::ptr_eq(x, y),
        (Value::Bytes(x), Value::Bytes(y)) => Rc::ptr_eq(x, y),
        (Value::Type(x), Value::Type(y)) => x == y,
        _ => false,
    }
}

// 📌 文字列の文字境界キャッシュ
// 💡 lexer等が同じ大きな文字列へ1文字ずつ添字アクセスすると、
// 毎回のchars().collect()/count()で二乗時間になる。Rc<str>の
// ポインタをキーに文字境界表（各文字の開始バイト位置＋末尾）を
// 保持し、長さ・添字・スライスを定数時間（スライスは結果分）に
// する。エントリがRc<str>自体を保持するためアドレス再利用による
// 誤ヒットは起きず、件数が増えたら丸ごと捨てる。NoneはASCII
// （文字数＝バイト数、添字＝バイト位置）の印。
thread_local! {
    // 💡 直接写像16件（ポインタで引き、Rc同一性で照合する）
    static PY_STR_CHAR_CACHE: RefCell<
        Box<[Option<(Rc<str>, Option<Rc<Vec<usize>>>)>; 16]>,
    > = RefCell::new(Box::new(std::array::from_fn(|_| None)));
}

// 💡 大きな文字列の文字境界表（小さい文字列はNoneで従来経路）
fn py_str_char_cache(s: &Rc<str>) -> Option<Option<Rc<Vec<usize>>>> {
    if s.len() < 64 {
        return None;
    }
    let index = (Rc::as_ptr(s) as *const u8 as usize >> 4) & 15;
    PY_STR_CHAR_CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        if let Some((held, bounds)) = &cache[index] {
            if Rc::ptr_eq(held, s) {
                return Some(bounds.clone());
            }
        }
        let bounds = if s.is_ascii() {
            None
        } else {
            let mut bounds: Vec<usize> = s.char_indices().map(|(i, _)| i).collect();
            bounds.push(s.len());
            Some(Rc::new(bounds))
        };
        cache[index] = Some((s.clone(), bounds.clone()));
        Some(bounds)
    })
}

// 💡 文字列の文字数（大きな文字列はキャッシュ経由）
fn py_str_char_len(s: &Rc<str>) -> usize {
    match py_str_char_cache(s) {
        Some(None) => s.len(),
        Some(Some(bounds)) => bounds.len() - 1,
        None => s.chars().count(),
    }
}

// 📌 長さ
pub fn py_len(v: &Value) -> usize {
    match v {
        Value::Str(s) => py_str_char_len(s),
        Value::Bytes(b) => b.len(),
        Value::ByteArray(b) => b.borrow().len(),
        Value::List(items) => items.borrow().len(),
        Value::Tuple(items) => items.len(),
        Value::Dict(d) => d.borrow().keys.len(),
        Value::Set(s) => s.borrow().items.len(),
        Value::NamedTuple(nt) => nt.items.len(),
        Value::TimeTuple(items) => items.len(),
        Value::Range(r) => {
            let n = py_range_len(r);
            match n.to_i64() {
                Some(n) if n >= 0 => n as usize,
                _ => py_raise("OverflowError", "range length too large"),
            }
        }
        Value::DictView(view) => view.dict.borrow().keys.len(),
        Value::Obj(obj) => {
            let class = obj.borrow().class.clone();
            if let Some(m) = py_find_method(&class, "__len__") {
                let r = (m.func)(v.clone(), &[], &Vec::new());
                return py_to_int64(&r).max(0) as usize;
            }
            py_raise(
                "TypeError",
                &format!("object of type '{}' has no len()", py_type_name(v)),
            )
        }
        _ => py_raise(
            "TypeError",
            &format!("object of type '{}' has no len()", py_type_name(v)),
        ),
    }
}

// 💡 rangeの長さ（Go版 pyRangeLen 相当）
pub fn py_range_len(r: &RangeData) -> BigInt {
    let diff = r.stop.sub(&r.start);
    let one = BigInt::from_i64(1);
    if r.step.signum() > 0 {
        if diff.signum() <= 0 {
            return BigInt::from_i64(0);
        }
        // 💡 ceil(diff/step)
        let n = diff.add(&r.step.sub(&one));
        return n.divmod_trunc(&r.step).0;
    }
    if diff.signum() >= 0 {
        return BigInt::from_i64(0);
    }
    let neg_step = r.step.neg();
    let neg_diff = diff.neg();
    let n = neg_diff.add(&neg_step.sub(&one));
    n.divmod_trunc(&neg_step).0
}

// 📌 反復
// 💡 イテレータ値を作る補助
fn make_iter<F>(f: F) -> Value
where
    F: FnMut() -> Option<Value> + 'static,
{
    Value::Iter(Rc::new(RefCell::new(f)))
}

// 💡 反復可能な値からイテレータを作る（Go版 pyIterate 相当）
pub fn py_iterate(v: &Value) -> Value {
    match v {
        Value::List(items) => {
            let items = items.clone();
            let mut i = 0usize;
            make_iter(move || {
                let borrowed = items.borrow();
                if i >= borrowed.len() {
                    return None;
                }
                let e = borrowed[i].clone();
                i += 1;
                Some(e)
            })
        }
        Value::Tuple(items) => {
            let items = items.clone();
            let mut i = 0usize;
            make_iter(move || {
                if i >= items.len() {
                    return None;
                }
                let e = items[i].clone();
                i += 1;
                Some(e)
            })
        }
        Value::Dict(d) => {
            let d = d.clone();
            let version = d.borrow().version;
            let mut i = 0usize;
            make_iter(move || {
                let borrowed = d.borrow();
                if borrowed.version != version {
                    py_raise("RuntimeError", "dictionary changed size during iteration");
                }
                if i >= borrowed.keys.len() {
                    return None;
                }
                let k = borrowed.keys[i].clone();
                i += 1;
                Some(k)
            })
        }
        Value::Set(s) => {
            let items = s.borrow().items.clone();
            let mut iter = items.into_iter();
            make_iter(move || iter.next())
        }
        Value::Str(s) => {
            // 💡 全文をVec化せず、バイト位置を進めて1文字ずつ返す
            let s = s.clone();
            let mut pos = 0usize;
            make_iter(move || {
                let c = s[pos..].chars().next()?;
                pos += c.len_utf8();
                Some(v_string(c.to_string()))
            })
        }
        Value::Bytes(b) => {
            let data: Vec<u8> = b.to_vec();
            let mut iter = data.into_iter();
            make_iter(move || iter.next().map(|c| v_int(c as i64)))
        }
        Value::ByteArray(b) => {
            let b = b.clone();
            let mut i = 0usize;
            make_iter(move || {
                let borrowed = b.borrow();
                if i >= borrowed.len() {
                    return None;
                }
                let e = borrowed[i];
                i += 1;
                Some(v_int(e as i64))
            })
        }
        Value::Range(r) => {
            let (stop, step) = (r.stop.clone(), r.step.clone());
            let mut cur = r.start.clone();
            make_iter(move || {
                let done = if step.signum() > 0 {
                    cur.cmp_big(&stop) != Ordering::Less
                } else {
                    cur.cmp_big(&stop) != Ordering::Greater
                };
                if done {
                    return None;
                }
                let e = cur.clone();
                cur = cur.add(&step);
                Some(v_int_big(e))
            })
        }
        Value::DictView(view) => py_iterate(&v_list(py_dict_view_items(view))),
        Value::Iter(_) => v.clone(),
        Value::File(f) => {
            let f = f.clone();
            make_iter(move || file_read_line(&mut f.borrow_mut()))
        }
        Value::CsvReader(r) => {
            let r = r.clone();
            make_iter(move || csv_reader_next_row(&r))
        }
        Value::TimeTuple(items) => py_iterate(&Value::Tuple(items.clone())),
        Value::NamedTuple(nt) => py_iterate(&v_tuple(nt.items.clone())),
        Value::Obj(obj) => {
            let class = obj.borrow().class.clone();
            if let Some(m) = py_find_method(&class, "__iter__") {
                let result = (m.func)(v.clone(), &[], &Vec::new());
                return py_iterate(&result);
            }
            py_raise(
                "TypeError",
                &format!("'{}' object is not iterable", py_type_name(v)),
            )
        }
        _ => py_raise(
            "TypeError",
            &format!("'{}' object is not iterable", py_type_name(v)),
        ),
    }
}

// 💡 反復して全要素を集める（Go版 pyIterItems 相当）
pub fn py_iter_items(v: &Value) -> Vec<Value> {
    let iter = py_iterate(v);
    // 💡 長さが分かる型は容量を先に確保して再割当てを避ける
    let capacity = match v {
        Value::List(items) => items.borrow().len(),
        Value::Tuple(items) => items.len(),
        Value::Dict(d) => d.borrow().keys.len(),
        Value::Set(s) => s.borrow().items.len(),
        Value::NamedTuple(nt) => nt.items.len(),
        Value::TimeTuple(items) => items.len(),
        Value::Bytes(b) => b.len(),
        Value::ByteArray(b) => b.borrow().len(),
        _ => 0,
    };
    let mut out = Vec::with_capacity(capacity);
    if let Value::Iter(cell) = &iter {
        loop {
            let next = cell.borrow_mut()();
            match next {
                Some(e) => out.push(e),
                None => return out,
            }
        }
    }
    out
}

// 💡 next()相当（尽きたらStopIteration、Go版 pyNext 相当）
pub fn py_next_value(v: &Value) -> Value {
    let iter = py_iterate(v);
    if let Value::Iter(cell) = &iter {
        if let Some(e) = cell.borrow_mut()() {
            return e;
        }
    }
    py_raise("StopIteration", "")
}

// 📌 添字・スライス
// 💡 添字を正規化する（Go版 pyIndexInt 相当）
pub fn py_index_int(v: &Value, length: usize, type_name: &str) -> usize {
    if !py_is_int(v) {
        py_raise(
            "TypeError",
            &format!(
                "{} indices must be integers or slices, not {}",
                type_name,
                py_type_name(v)
            ),
        );
    }
    let len = length as i64;
    let mut i: i64 = match py_int_i64(v) {
        Some(i) => i,
        None => {
            let n = py_to_big(v);
            if n.signum() > 0 {
                len + 1
            } else {
                -len - 1
            }
        }
    };
    if i < 0 {
        i += len;
    }
    if i < 0 || i >= len {
        py_raise("IndexError", &format!("{} index out of range", type_name));
    }
    i as usize
}

// 💡 slice.indices 相当（Go版 pySliceIndices 相当）
pub fn py_slice_indices(s: &SliceData, length: usize) -> (i64, i64, i64) {
    let len = length as i64;
    let mut step: i64 = 1;
    if !s.step.is_none() {
        if !py_is_int(&s.step) {
            py_raise("TypeError", "slice indices must be integers or None");
        }
        step = py_to_int64(&s.step);
        if step == 0 {
            py_raise("ValueError", "slice step cannot be zero");
        }
    }
    let clamp = |v: &Value, default: i64| -> i64 {
        if v.is_none() {
            return default;
        }
        if !py_is_int(v) {
            py_raise("TypeError", "slice indices must be integers or None");
        }
        let n = py_to_big(v);
        let i: i64 = match n.to_i64() {
            Some(i) => i,
            None => {
                if n.signum() > 0 {
                    len + 1
                } else {
                    -len - 1
                }
            }
        };
        if i < 0 {
            let i = i + len;
            if i < 0 {
                if step < 0 {
                    return -1;
                }
                return 0;
            }
            return i;
        }
        if i > len {
            if step < 0 {
                return len - 1;
            }
            return len;
        }
        i
    };
    if step > 0 {
        (clamp(&s.start, 0), clamp(&s.stop, len), step)
    } else {
        (clamp(&s.start, len - 1), clamp(&s.stop, -1), step)
    }
}

// 💡 スライスで選ばれる添字一覧（Go版 pySliceIndexes 相当）
pub fn py_slice_indexes(s: &SliceData, length: usize) -> Vec<usize> {
    let (start, stop, step) = py_slice_indices(s, length);
    let mut out = Vec::new();
    let mut i = start;
    if step > 0 {
        while i < stop {
            out.push(i as usize);
            i += step;
        }
    } else {
        while i > stop {
            out.push(i as usize);
            i += step;
        }
    }
    out
}

// 💡 KeyErrorを作って送出する補助
fn raise_key_error(key: &Value) -> ! {
    let e = py_new_exc(&py_exc_class("KeyError"), std::slice::from_ref(key));
    if let Value::Obj(obj) = &e {
        obj.borrow_mut()
            .fields
            .insert("__str__".to_string(), v_string(py_repr(key)));
    }
    py_raise_value(e)
}

// 💡 添字参照（Go版 pySubscript 相当）
pub fn py_subscript(obj: &Value, idx: &Value) -> Value {
    match obj {
        Value::List(items) => {
            // 💡 全要素を複写せず、必要な要素だけ複写する
            // 💡 （トークン列への添字が二乗時間になっていた）
            let borrowed = items.borrow();
            if let Value::Slice(s) = idx {
                let out: Vec<Value> = py_slice_indexes(s, borrowed.len())
                    .into_iter()
                    .map(|i| borrowed[i].clone())
                    .collect();
                return v_list(out);
            }
            borrowed[py_index_int(idx, borrowed.len(), "list")].clone()
        }
        Value::Tuple(items) => {
            if let Value::Slice(s) = idx {
                let out: Vec<Value> = py_slice_indexes(s, items.len())
                    .into_iter()
                    .map(|i| items[i].clone())
                    .collect();
                return v_tuple(out);
            }
            items[py_index_int(idx, items.len(), "tuple")].clone()
        }
        Value::Str(s) => {
            // 💡 大きな文字列は文字境界キャッシュで全文走査を避ける
            if let Some(bounds) = py_str_char_cache(s) {
                let char_len = match &bounds {
                    None => s.len(),
                    Some(bounds) => bounds.len() - 1,
                };
                // 💡 文字位置→バイト範囲（ASCIIはそのまま）
                let byte_range = |i: usize| -> (usize, usize) {
                    match &bounds {
                        None => (i, i + 1),
                        Some(bounds) => (bounds[i], bounds[i + 1]),
                    }
                };
                if let Value::Slice(slice) = idx {
                    let (start, stop, step) = py_slice_indices(slice, char_len);
                    if step == 1 {
                        // 💡 連続スライスはバイト範囲をそのまま複写する
                        if start >= stop {
                            return v_str("");
                        }
                        let byte_start = byte_range(start as usize).0;
                        let byte_end = byte_range(stop as usize - 1).1;
                        return v_str_slice(&s[byte_start..byte_end]);
                    }
                    let mut out = String::new();
                    for i in py_slice_indexes(slice, char_len) {
                        let (start, end) = byte_range(i);
                        out.push_str(&s[start..end]);
                    }
                    return v_string(out);
                }
                let (start, end) = byte_range(py_index_int(idx, char_len, "string"));
                return v_str_slice(&s[start..end]);
            }
            // 💡 小さいASCII文字列はバイト添字で直接取る
            if s.is_ascii() {
                let len = s.len();
                if let Value::Slice(slice) = idx {
                    let (start, stop, step) = py_slice_indices(slice, len);
                    if step == 1 {
                        if start >= stop {
                            return v_str("");
                        }
                        return v_str_slice(&s[start as usize..stop as usize]);
                    }
                    let bytes = s.as_bytes();
                    let out: String = py_slice_indexes(slice, len)
                        .into_iter()
                        .map(|i| bytes[i] as char)
                        .collect();
                    return v_string(out);
                }
                let i = py_index_int(idx, len, "string");
                return v_str_slice(&s[i..i + 1]);
            }
            // 💡 小さい文字列もVec<char>を作らず走査で取る
            let char_len = s.chars().count();
            if let Value::Slice(slice) = idx {
                let indexes = py_slice_indexes(slice, char_len);
                let runes: Vec<char> = s.chars().collect();
                let out: String = indexes.into_iter().map(|i| runes[i]).collect();
                return v_string(out);
            }
            let i = py_index_int(idx, char_len, "string");
            v_string(s.chars().nth(i).unwrap().to_string())
        }
        Value::Bytes(b) => {
            if let Value::Slice(s) = idx {
                let out: Vec<u8> = py_slice_indexes(s, b.len())
                    .into_iter()
                    .map(|i| b[i])
                    .collect();
                return v_bytes(out);
            }
            v_int(b[py_index_int(idx, b.len(), "bytes")] as i64)
        }
        Value::ByteArray(b) => {
            let data = b.borrow();
            if let Value::Slice(s) = idx {
                let out: Vec<u8> = py_slice_indexes(s, data.len())
                    .into_iter()
                    .map(|i| data[i])
                    .collect();
                return Value::ByteArray(Rc::new(RefCell::new(out)));
            }
            v_int(data[py_index_int(idx, data.len(), "bytearray")] as i64)
        }
        Value::Dict(d) => {
            let found = with_key_id(idx, |id| d.borrow().vals.get(id).cloned());
            match found {
                Some(v) => v,
                None => raise_key_error(idx),
            }
        }
        Value::NamedTuple(nt) => {
            if let Value::Slice(s) = idx {
                let out: Vec<Value> = py_slice_indexes(s, nt.items.len())
                    .into_iter()
                    .map(|i| nt.items[i].clone())
                    .collect();
                return v_tuple(out);
            }
            nt.items[py_index_int(idx, nt.items.len(), "tuple")].clone()
        }
        Value::TimeTuple(items) => {
            if let Value::Slice(s) = idx {
                let out: Vec<Value> = py_slice_indexes(s, items.len())
                    .into_iter()
                    .map(|i| items[i].clone())
                    .collect();
                return v_tuple(out);
            }
            items[py_index_int(idx, items.len(), "tuple")].clone()
        }
        Value::Range(r) => {
            let len = py_range_len(r).to_i64().unwrap_or(0).max(0) as usize;
            if let Value::Slice(s) = idx {
                let (start, stop, step) = py_slice_indices(s, len);
                let new_start = r.start.add(&BigInt::from_i64(start).mul(&r.step));
                let new_stop = r.start.add(&BigInt::from_i64(stop).mul(&r.step));
                let new_step = r.step.mul(&BigInt::from_i64(step));
                return Value::Range(Rc::new(RangeData {
                    start: new_start,
                    stop: new_stop,
                    step: new_step,
                }));
            }
            let i = py_index_int(idx, len, "range");
            v_int_big(r.start.add(&BigInt::from_i64(i as i64).mul(&r.step)))
        }
        Value::Obj(o) => {
            let class = o.borrow().class.clone();
            if let Some(m) = py_find_method(&class, "__getitem__") {
                return (m.func)(obj.clone(), std::slice::from_ref(idx), &Vec::new());
            }
            py_raise(
                "TypeError",
                &format!("'{}' object is not subscriptable", py_type_name(obj)),
            )
        }
        Value::Module(m) => {
            // 💡 os.environ[...] など
            if m.borrow().name == "environ" {
                if let Value::Str(s) = idx {
                    if let Some(v) = py_environ_get(s) {
                        return v_string(v);
                    }
                    raise_key_error(idx);
                }
            }
            py_raise(
                "TypeError",
                &format!("'{}' object is not subscriptable", py_type_name(obj)),
            )
        }
        _ => py_raise(
            "TypeError",
            &format!("'{}' object is not subscriptable", py_type_name(obj)),
        ),
    }
}

// 💡 添字代入（Go版 pySetItem 相当）
pub fn py_set_item(obj: &Value, idx: &Value, val: &Value) {
    match obj {
        Value::List(items) => {
            if let Value::Slice(s) = idx {
                let new_items = py_iter_items(val);
                let len = items.borrow().len();
                let (start, mut stop, step) = py_slice_indices(s, len);
                if step == 1 {
                    if stop < start {
                        stop = start;
                    }
                    let mut borrowed = items.borrow_mut();
                    let tail: Vec<Value> = borrowed[stop as usize..].to_vec();
                    borrowed.truncate(start as usize);
                    borrowed.extend(new_items);
                    borrowed.extend(tail);
                    return;
                }
                let idxs = py_slice_indexes(s, len);
                if idxs.len() != new_items.len() {
                    py_raise(
                        "ValueError",
                        &format!(
                            "attempt to assign sequence of size {} to extended slice of size {}",
                            new_items.len(),
                            idxs.len()
                        ),
                    );
                }
                let mut borrowed = items.borrow_mut();
                for (j, i) in idxs.into_iter().enumerate() {
                    borrowed[i] = new_items[j].clone();
                }
                return;
            }
            let i = py_index_int(idx, items.borrow().len(), "list");
            items.borrow_mut()[i] = val.clone();
        }
        Value::Dict(_) => py_dict_set(obj, idx, val),
        Value::ByteArray(b) => {
            if let Value::Slice(s) = idx {
                let data = py_to_bytes(val);
                let len = b.borrow().len();
                let (start, mut stop, step) = py_slice_indices(s, len);
                if step == 1 {
                    if stop < start {
                        stop = start;
                    }
                    let mut borrowed = b.borrow_mut();
                    let tail: Vec<u8> = borrowed[stop as usize..].to_vec();
                    borrowed.truncate(start as usize);
                    borrowed.extend(data);
                    borrowed.extend(tail);
                    return;
                }
                let idxs = py_slice_indexes(s, len);
                if idxs.len() != data.len() {
                    py_raise(
                        "ValueError",
                        "attempt to assign sequence of wrong size to extended slice",
                    );
                }
                let mut borrowed = b.borrow_mut();
                for (j, i) in idxs.into_iter().enumerate() {
                    borrowed[i] = data[j];
                }
                return;
            }
            let n = py_to_int64(val);
            if !(0..=255).contains(&n) {
                py_raise("ValueError", "byte must be in range(0, 256)");
            }
            let i = py_index_int(idx, b.borrow().len(), "bytearray");
            b.borrow_mut()[i] = n as u8;
        }
        Value::Obj(o) => {
            let class = o.borrow().class.clone();
            if let Some(m) = py_find_method(&class, "__setitem__") {
                (m.func)(obj.clone(), &[idx.clone(), val.clone()], &Vec::new());
                return;
            }
            py_raise(
                "TypeError",
                &format!(
                    "'{}' object does not support item assignment",
                    py_type_name(obj)
                ),
            );
        }
        _ => py_raise(
            "TypeError",
            &format!(
                "'{}' object does not support item assignment",
                py_type_name(obj)
            ),
        ),
    }
}

// 💡 添字削除（Go版 pyDelItem 相当）
pub fn py_del_item(obj: &Value, idx: &Value) {
    match obj {
        Value::List(items) => {
            if let Value::Slice(s) = idx {
                let remove: HashSet<usize> = py_slice_indexes(s, items.borrow().len())
                    .into_iter()
                    .collect();
                let mut borrowed = items.borrow_mut();
                let mut i = 0usize;
                borrowed.retain(|_| {
                    let keep = !remove.contains(&i);
                    i += 1;
                    keep
                });
                return;
            }
            let i = py_index_int(idx, items.borrow().len(), "list");
            items.borrow_mut().remove(i);
        }
        Value::Dict(d) => {
            let removed = with_key_id(idx, |id| {
                let mut borrowed = d.borrow_mut();
                if borrowed.vals.remove(id).is_none() {
                    return false;
                }
                if let Some(pos) = borrowed.keys.iter().position(|k| py_key_id_eq(k, id)) {
                    borrowed.keys.remove(pos);
                }
                borrowed.version += 1;
                true
            });
            if !removed {
                raise_key_error(idx);
            }
        }
        Value::Obj(o) => {
            let class = o.borrow().class.clone();
            if let Some(m) = py_find_method(&class, "__delitem__") {
                (m.func)(obj.clone(), std::slice::from_ref(idx), &Vec::new());
                return;
            }
            py_raise(
                "TypeError",
                &format!(
                    "'{}' object does not support item deletion",
                    py_type_name(obj)
                ),
            );
        }
        _ => py_raise(
            "TypeError",
            &format!(
                "'{}' object does not support item deletion",
                py_type_name(obj)
            ),
        ),
    }
}

// 💡 辞書への代入（Go版 pyDictSet 相当、辞書値を受け取る）
pub fn py_dict_set(dict: &Value, key: &Value, val: &Value) {
    match dict {
        Value::Dict(d) => {
            // 💡 既存キーへの代入は識別子を割り当てず上書きする
            let done = with_key_id(key, |id| {
                let mut borrowed = d.borrow_mut();
                match borrowed.vals.get_mut(id) {
                    Some(slot) => {
                        *slot = val.clone();
                        true
                    }
                    None => false,
                }
            });
            if !done {
                let mut borrowed = d.borrow_mut();
                borrowed.keys.push(key.clone());
                borrowed.version += 1;
                borrowed.vals.insert(py_key_id(key), val.clone());
            }
        }
        _ => py_raise(
            "TypeError",
            &format!("'{}' object is not a dict", py_type_name(dict)),
        ),
    }
}

// 💡 辞書からの取得（無ければNone）
pub fn py_dict_get(dict: &Value, key: &Value) -> Option<Value> {
    match dict {
        Value::Dict(d) => with_key_id(key, |id| d.borrow().vals.get(id).cloned()),
        _ => None,
    }
}

// 📌 包含判定（Go版 pyContains 相当）
pub fn py_contains(container: &Value, item: &Value) -> bool {
    match container {
        Value::Str(s) => match item {
            Value::Str(sub) => s.contains(&**sub),
            _ => py_raise(
                "TypeError",
                &format!(
                    "'in <string>' requires string as left operand, not {}",
                    py_type_name(item)
                ),
            ),
        },
        Value::Bytes(b) => match item {
            Value::Bytes(sub) => {
                !sub.is_empty() && b.windows(sub.len()).any(|w| w == &**sub) || sub.is_empty()
            }
            Value::Int(_) => {
                let n = py_to_int64(item);
                b.iter().any(|c| *c as i64 == n)
            }
            _ => py_raise(
                "TypeError",
                &format!(
                    "argument of type '{}' is not iterable",
                    py_type_name(container)
                ),
            ),
        },
        Value::List(items) => items.borrow().iter().any(|e| py_eq(e, item)),
        Value::Tuple(items) => items.iter().any(|e| py_eq(e, item)),
        Value::Dict(d) => with_key_id(item, |id| d.borrow().vals.contains_key(id)),
        Value::Set(s) => with_key_id(item, |id| s.borrow().set.contains(id)),
        Value::NamedTuple(nt) => nt.items.iter().any(|e| py_eq(e, item)),
        Value::Range(r) => {
            if !py_is_int(item) {
                return false;
            }
            let n = py_to_big(item);
            if r.step.signum() > 0 {
                if n.cmp_big(&r.start) == Ordering::Less || n.cmp_big(&r.stop) != Ordering::Less {
                    return false;
                }
            } else if n.cmp_big(&r.start) == Ordering::Greater
                || n.cmp_big(&r.stop) != Ordering::Greater
            {
                return false;
            }
            let rem = n.sub(&r.start).floor_divmod(&r.step).1;
            rem.is_zero()
        }
        Value::DictView(view) => py_dict_view_items(view).iter().any(|e| py_eq(e, item)),
        Value::Module(m) => {
            if m.borrow().name == "environ" {
                if let Value::Str(s) = item {
                    return py_environ_get(s).is_some();
                }
            }
            py_raise(
                "TypeError",
                &format!(
                    "argument of type '{}' is not iterable",
                    py_type_name(container)
                ),
            )
        }
        Value::Obj(o) => {
            let class = o.borrow().class.clone();
            if let Some(m) = py_find_method(&class, "__contains__") {
                let r = (m.func)(container.clone(), std::slice::from_ref(item), &Vec::new());
                return py_truthy(&r);
            }
            // 💡 反復で探す
            py_iter_items(container).iter().any(|e| py_eq(e, item))
        }
        _ => py_raise(
            "TypeError",
            &format!(
                "argument of type '{}' is not iterable",
                py_type_name(container)
            ),
        ),
    }
}

// 📌 二項演算（Go版 pyBinOp 相当）
pub fn py_bin_op(op: &str, a: &Value, b: &Value) -> Value {
    // 💡 日時・期間・Decimal・Pathの演算を先に振り分ける
    if let Some(r) = py_special_bin_op(op, a, b) {
        return r;
    }
    match op {
        "+" => {
            if let Value::Str(x) = a {
                if let Value::Str(y) = b {
                    return v_string(format!("{}{}", x, y));
                }
                py_raise(
                    "TypeError",
                    &format!(
                        "can only concatenate str (not \"{}\") to str",
                        py_type_name(b)
                    ),
                );
            }
            if let Value::List(x) = a {
                if let Value::List(y) = b {
                    let mut out = x.borrow().clone();
                    out.extend(y.borrow().iter().cloned());
                    return v_list(out);
                }
                py_raise(
                    "TypeError",
                    &format!(
                        "can only concatenate list (not \"{}\") to list",
                        py_type_name(b)
                    ),
                );
            }
            if let Value::Tuple(x) = a {
                let y_items: Option<Vec<Value>> = match b {
                    Value::Tuple(y) => Some(y.to_vec()),
                    Value::NamedTuple(y) => Some(y.items.clone()),
                    _ => None,
                };
                if let Some(y) = y_items {
                    let mut out = x.to_vec();
                    out.extend(y);
                    return v_tuple(out);
                }
                py_raise(
                    "TypeError",
                    &format!(
                        "can only concatenate tuple (not \"{}\") to tuple",
                        py_type_name(b)
                    ),
                );
            }
            if let Value::Bytes(x) = a {
                match b {
                    Value::Bytes(y) => {
                        let mut out = x.to_vec();
                        out.extend(y.iter());
                        return v_bytes(out);
                    }
                    Value::ByteArray(y) => {
                        let mut out = x.to_vec();
                        out.extend(y.borrow().iter());
                        return v_bytes(out);
                    }
                    _ => {}
                }
            }
            if let Value::ByteArray(x) = a {
                match b {
                    Value::Bytes(y) => {
                        let mut out = x.borrow().clone();
                        out.extend(y.iter());
                        return Value::ByteArray(Rc::new(RefCell::new(out)));
                    }
                    Value::ByteArray(y) => {
                        let mut out = x.borrow().clone();
                        out.extend(y.borrow().iter());
                        return Value::ByteArray(Rc::new(RefCell::new(out)));
                    }
                    _ => {}
                }
            }
        }
        "-" => {
            if let (Value::Set(x), Value::Set(y)) = (a, b) {
                let (x_items, x_frozen) = {
                    let xd = x.borrow();
                    (xd.items.clone(), xd.frozen)
                };
                let y = y.clone();
                let out: Vec<Value> = x_items
                    .into_iter()
                    .filter(|e| !with_key_id(e, |id| y.borrow().set.contains(id)))
                    .collect();
                return make_set(out, x_frozen);
            }
        }
        "*" => {
            if let Value::Str(x) = a {
                if py_is_int(b) {
                    return v_string(py_repeat_str(x, &py_to_big(b)));
                }
            }
            if let Value::Str(y) = b {
                if py_is_int(a) {
                    return v_string(py_repeat_str(y, &py_to_big(a)));
                }
            }
            if let Value::List(x) = a {
                if py_is_int(b) {
                    let items = x.borrow().clone();
                    return v_list(py_repeat_items(&items, &py_to_big(b)));
                }
            }
            if let Value::List(y) = b {
                if py_is_int(a) {
                    let items = y.borrow().clone();
                    return v_list(py_repeat_items(&items, &py_to_big(a)));
                }
            }
            if let Value::Tuple(x) = a {
                if py_is_int(b) {
                    return v_tuple(py_repeat_items(x, &py_to_big(b)));
                }
            }
            if let Value::Tuple(y) = b {
                if py_is_int(a) {
                    return v_tuple(py_repeat_items(y, &py_to_big(a)));
                }
            }
            if let Value::Bytes(x) = a {
                if py_is_int(b) {
                    return v_bytes(py_repeat_bytes(x, &py_to_big(b)));
                }
            }
            if let Value::Bytes(y) = b {
                if py_is_int(a) {
                    return v_bytes(py_repeat_bytes(y, &py_to_big(a)));
                }
            }
            if let Value::ByteArray(x) = a {
                if py_is_int(b) {
                    let data = x.borrow().clone();
                    return Value::ByteArray(Rc::new(RefCell::new(py_repeat_bytes(
                        &data,
                        &py_to_big(b),
                    ))));
                }
            }
            if let Value::ByteArray(y) = b {
                if py_is_int(a) {
                    let data = y.borrow().clone();
                    return Value::ByteArray(Rc::new(RefCell::new(py_repeat_bytes(
                        &data,
                        &py_to_big(a),
                    ))));
                }
            }
        }
        "|" => {
            if let (Value::Dict(x), Value::Dict(y)) = (a, b) {
                let out = v_dict();
                for k in x.borrow().keys.clone() {
                    let val = py_dict_get(a, &k).unwrap_or(Value::None);
                    py_dict_set(&out, &k, &val);
                }
                for k in y.borrow().keys.clone() {
                    let val = py_dict_get(b, &k).unwrap_or(Value::None);
                    py_dict_set(&out, &k, &val);
                }
                return out;
            }
            if let (Value::Set(x), Value::Set(y)) = (a, b) {
                let (mut out, frozen) = {
                    let xd = x.borrow();
                    (xd.items.clone(), xd.frozen)
                };
                out.extend(y.borrow().items.iter().cloned());
                return make_set(out, frozen);
            }
        }
        "&" => {
            if let (Value::Set(x), Value::Set(y)) = (a, b) {
                let (x_items, frozen) = {
                    let xd = x.borrow();
                    (xd.items.clone(), xd.frozen)
                };
                let y = y.clone();
                let out: Vec<Value> = x_items
                    .into_iter()
                    .filter(|e| with_key_id(e, |id| y.borrow().set.contains(id)))
                    .collect();
                return make_set(out, frozen);
            }
        }
        "^" => {
            if let (Value::Set(x), Value::Set(y)) = (a, b) {
                let (x_items, frozen, y_items) = {
                    let xd = x.borrow();
                    let yd = y.borrow();
                    (xd.items.clone(), xd.frozen, yd.items.clone())
                };
                let (x, y) = (x.clone(), y.clone());
                let mut out: Vec<Value> = x_items
                    .into_iter()
                    .filter(|e| !with_key_id(e, |id| y.borrow().set.contains(id)))
                    .collect();
                out.extend(
                    y_items
                        .into_iter()
                        .filter(|e| !with_key_id(e, |id| x.borrow().set.contains(id))),
                );
                return make_set(out, frozen);
            }
        }
        "%" => {
            if let Value::Str(x) = a {
                return v_string(py_percent_format(x, b));
            }
        }
        _ => {}
    }
    if py_is_number(a) && py_is_number(b) {
        return py_num_bin_op(op, a, b);
    }
    // 💡 クラスの演算子メソッド
    if let Value::Obj(o) = a {
        let name = match op {
            "+" => "__add__",
            "-" => "__sub__",
            "*" => "__mul__",
            "/" => "__truediv__",
            "//" => "__floordiv__",
            "%" => "__mod__",
            "**" => "__pow__",
            "|" => "__or__",
            "&" => "__and__",
            "^" => "__xor__",
            "<<" => "__lshift__",
            ">>" => "__rshift__",
            _ => "",
        };
        if !name.is_empty() {
            let class = o.borrow().class.clone();
            if let Some(m) = py_find_method(&class, name) {
                let r = (m.func)(a.clone(), std::slice::from_ref(b), &Vec::new());
                if !matches!(r, Value::NotImplemented) {
                    return r;
                }
            }
        }
    }
    py_raise(
        "TypeError",
        &format!(
            "unsupported operand type(s) for {}: '{}' and '{}'",
            op,
            py_type_name(a),
            py_type_name(b)
        ),
    )
}

// 💡 集合値を作る補助（重複を取り除く）
fn make_set(items: Vec<Value>, frozen: bool) -> Value {
    let mut seen: HashSet<String> = HashSet::new();
    let mut out: Vec<Value> = Vec::new();
    for e in items {
        if !with_key_id(&e, |id| seen.contains(id)) {
            seen.insert(py_key_id(&e));
            out.push(e);
        }
    }
    Value::Set(Rc::new(RefCell::new(SetData {
        items: out,
        set: seen,
        frozen,
    })))
}

// 💡 文字列の繰り返し（Go版 pyRepeatStr 相当）
fn py_repeat_str(s: &str, n: &BigInt) -> String {
    if n.signum() <= 0 {
        return String::new();
    }
    match n.to_i64() {
        Some(n) if n <= 100_000_000 => s.repeat(n as usize),
        _ => py_raise("OverflowError", "repeated string is too long"),
    }
}

// 💡 バイト列の繰り返し
fn py_repeat_bytes(data: &[u8], n: &BigInt) -> Vec<u8> {
    if n.signum() <= 0 {
        return Vec::new();
    }
    match n.to_i64() {
        Some(n) if n <= 100_000_000 => data.repeat(n as usize),
        _ => py_raise("OverflowError", "repeated string is too long"),
    }
}

// 💡 列の繰り返し（Go版 pyRepeatItems 相当）
fn py_repeat_items(items: &[Value], n: &BigInt) -> Vec<Value> {
    if n.signum() <= 0 {
        return Vec::new();
    }
    match n.to_i64() {
        Some(n) if n <= 10_000_000 => {
            let mut out = Vec::new();
            for _ in 0..n {
                out.extend(items.iter().cloned());
            }
            out
        }
        _ => py_raise("OverflowError", "repeated sequence is too long"),
    }
}

// 💡 i128の結果を値にする（小さい整数はキャッシュ共有）
fn v_int_i128(v: i128) -> Value {
    match i64::try_from(v) {
        Ok(n) => v_int(n),
        Err(_) => v_int_big(BigInt::from_i128(v)),
    }
}

// 💡 数値同士の演算（int任意精度・float混在、Go版 pyNumBinOp 相当）
fn py_num_bin_op(op: &str, a: &Value, b: &Value) -> Value {
    let a_float = matches!(a, Value::Float(_));
    let b_float = matches!(b, Value::Float(_));
    if !a_float && !b_float {
        // 💡 i64に収まる同士はi128で計算し、BigIntの複写・割当てを避ける
        // 💡 （結果の意味は任意精度演算と同一。収まらない演算は下へ落とす）
        if let (Some(x), Some(y)) = (py_int_i64(a), py_int_i64(b)) {
            let (x, y) = (x as i128, y as i128);
            match op {
                "+" => return v_int_i128(x + y),
                "-" => return v_int_i128(x - y),
                "*" => return v_int_i128(x * y),
                "/" => {
                    if y == 0 {
                        py_raise("ZeroDivisionError", "division by zero");
                    }
                    // 💡 2^53以下はfloatへ正確に変換できるため商も正確
                    if x.abs() <= (1i128 << 53) && y.abs() <= (1i128 << 53) {
                        return v_float(x as f64 / y as f64);
                    }
                }
                "//" => {
                    if y == 0 {
                        py_raise("ZeroDivisionError", "integer division or modulo by zero");
                    }
                    let mut q = x / y;
                    if x % y != 0 && ((x < 0) != (y < 0)) {
                        q -= 1;
                    }
                    return v_int_i128(q);
                }
                "%" => {
                    if y == 0 {
                        py_raise("ZeroDivisionError", "integer division or modulo by zero");
                    }
                    let mut r = x % y;
                    if r != 0 && ((r < 0) != (y < 0)) {
                        r += y;
                    }
                    return v_int_i128(r);
                }
                "**" => {
                    if (0..=30).contains(&y) {
                        if let Some(v) = x.checked_pow(y as u32) {
                            return v_int_i128(v);
                        }
                    }
                }
                "<<" => {
                    if (0..=62).contains(&y) {
                        return v_int_i128(x << y);
                    }
                    if y < 0 {
                        py_raise("ValueError", "negative shift count");
                    }
                }
                ">>" => {
                    if y < 0 {
                        py_raise("ValueError", "negative shift count");
                    }
                    if y >= 64 {
                        return v_int(if x < 0 { -1 } else { 0 });
                    }
                    return v_int_i128(x >> y);
                }
                "&" => return v_int_i128(x & y),
                "|" => return v_int_i128(x | y),
                "^" => return v_int_i128(x ^ y),
                _ => {}
            }
        }
        let x = py_to_big(a);
        let y = py_to_big(b);
        match op {
            "+" => return v_int_big(x.add(&y)),
            "-" => return v_int_big(x.sub(&y)),
            "*" => return v_int_big(x.mul(&y)),
            "/" => {
                if y.is_zero() {
                    py_raise("ZeroDivisionError", "division by zero");
                }
                // 💡 正確な商をfloatへ（Go版 big.Rat 経由と同等）
                let f = big_ratio_to_f64(&x, &y);
                if f.is_infinite() {
                    py_raise(
                        "OverflowError",
                        "integer division result too large for a float",
                    );
                }
                return v_float(f);
            }
            "//" => {
                if y.is_zero() {
                    py_raise("ZeroDivisionError", "integer division or modulo by zero");
                }
                return v_int_big(x.floor_divmod(&y).0);
            }
            "%" => {
                if y.is_zero() {
                    py_raise("ZeroDivisionError", "integer division or modulo by zero");
                }
                return v_int_big(x.floor_divmod(&y).1);
            }
            "**" => {
                if y.signum() < 0 {
                    // 💡 負の指数はfloatになる
                    return v_float(py_pow_float(py_to_float(a), py_to_float(b)));
                }
                if y.bit_length() > 24 {
                    py_raise("OverflowError", "exponent too large");
                }
                return v_int_big(x.pow_big(&y));
            }
            "<<" => {
                if y.signum() < 0 {
                    py_raise("ValueError", "negative shift count");
                }
                match y.to_i64() {
                    Some(n) if n <= 10_000_000 => return v_int_big(x.shl(n as usize)),
                    _ => py_raise("OverflowError", "shift count too large"),
                }
            }
            ">>" => {
                if y.signum() < 0 {
                    py_raise("ValueError", "negative shift count");
                }
                match y.to_i64() {
                    Some(n) => return v_int_big(x.shr(n as usize)),
                    None => {
                        if x.signum() < 0 {
                            return v_int(-1);
                        }
                        return v_int(0);
                    }
                }
            }
            "&" => return v_int_big(x.bit_and(&y)),
            "|" => return v_int_big(x.bit_or(&y)),
            "^" => return v_int_big(x.bit_xor(&y)),
            _ => {}
        }
    }
    // 💡 float混在（ビット演算は不可）
    if matches!(op, "&" | "|" | "^" | "<<" | ">>") {
        py_raise(
            "TypeError",
            &format!(
                "unsupported operand type(s) for {}: '{}' and '{}'",
                op,
                py_type_name(a),
                py_type_name(b)
            ),
        );
    }
    let x = py_to_float(a);
    let y = py_to_float(b);
    match op {
        "+" => v_float(x + y),
        "-" => v_float(x - y),
        "*" => v_float(x * y),
        "/" => {
            if y == 0.0 {
                py_raise("ZeroDivisionError", "float division by zero");
            }
            v_float(x / y)
        }
        "//" => {
            if y == 0.0 {
                py_raise("ZeroDivisionError", "float floor division by zero");
            }
            v_float(py_float_floor_div(x, y))
        }
        "%" => {
            if y == 0.0 {
                py_raise("ZeroDivisionError", "float modulo");
            }
            v_float(py_float_mod(x, y))
        }
        "**" => {
            if x == 0.0 && y < 0.0 {
                py_raise(
                    "ZeroDivisionError",
                    "0.0 cannot be raised to a negative power",
                );
            }
            if x < 0.0 && y != y.trunc() && !y.is_nan() {
                // 💡 Pythonは複素数を返すが本言語では使わないためエラーにする
                py_raise(
                    "ValueError",
                    "negative number cannot be raised to a fractional power",
                );
            }
            let r = py_pow_float(x, y);
            if r.is_nan() && !x.is_nan() && !y.is_nan() {
                py_raise(
                    "ValueError",
                    "negative number cannot be raised to a fractional power",
                );
            }
            if r.is_infinite() && x.is_finite() && y.is_finite() {
                py_raise("OverflowError", "(34, 'Numerical result out of range')");
            }
            v_float(r)
        }
        _ => py_raise(
            "TypeError",
            &format!("unsupported operand type(s) for {}", op),
        ),
    }
}

// 💡 BigInt同士の商をfloatへ（桁あふれ時はinf）
fn big_ratio_to_f64(x: &BigInt, y: &BigInt) -> f64 {
    let xf = x.to_f64();
    let yf = y.to_f64();
    if xf.is_finite() && yf.is_finite() && yf != 0.0 {
        // 💡 大きな値同士でも比が収まる場合に備え、桁数をそろえる
        let shift = x.bit_length() as i64 - y.bit_length() as i64;
        if shift.abs() > 1000 {
            // 💡 比自体がfloat範囲を大きく外れる
            let sign = (x.signum() * y.signum()) as f64;
            if shift > 0 {
                return sign * f64::INFINITY;
            }
            return sign * 0.0;
        }
    }
    // 💡 指数部を調整してから割る
    let shift = x.bit_length() as i64 - y.bit_length() as i64;
    if shift > 60 {
        let scaled = x.shr((shift - 60) as usize);
        let f = scaled.to_f64() / y.to_f64();
        return f * 2f64.powi((shift - 60) as i32);
    }
    if shift < -60 {
        let scaled = y.shr((-shift - 60) as usize);
        let f = x.to_f64() / scaled.to_f64();
        return f * 2f64.powi((shift + 60) as i32);
    }
    xf / yf
}

// 💡 単項演算（Go版 pyUnary 相当）
pub fn py_unary(op: &str, a: &Value) -> Value {
    match op {
        "not" => return v_bool(!py_truthy(a)),
        "-" => match a {
            Value::Int(n) => {
                if let Some(v) = n.to_i64() {
                    if v != i64::MIN {
                        return v_int(-v);
                    }
                }
                return v_int_big(n.neg());
            }
            Value::Float(f) => return v_float(-f),
            Value::Bool(true) => return v_int(-1),
            Value::Bool(false) => return v_int(0),
            Value::Decimal(d) => return decimal_negated(d),
            Value::Delta(d) => return delta_negated(d),
            _ => {}
        },
        "+" => match a {
            Value::Int(_) => return a.clone(),
            Value::Float(f) => return v_float(*f),
            Value::Bool(true) => return v_int(1),
            Value::Bool(false) => return v_int(0),
            Value::Decimal(_) | Value::Delta(_) => return a.clone(),
            _ => {}
        },
        "~" => {
            if py_is_int(a) {
                return v_int_big(py_to_big(a).bit_not());
            }
        }
        _ => {}
    }
    py_raise(
        "TypeError",
        &format!("bad operand type for unary {}: '{}'", op, py_type_name(a)),
    )
}

// 💡 比較演算（NaNはすべてFalse、Go版 pyCompareOp 相当）
pub fn py_compare_op(op: &str, a: &Value, b: &Value) -> bool {
    // 💡 集合の包含比較
    if let (Value::Set(x), Value::Set(y)) = (a, b) {
        match op {
            "<=" => {
                let x_items = x.borrow().items.clone();
                return x_items
                    .iter()
                    .all(|e| with_key_id(e, |id| y.borrow().set.contains(id)));
            }
            "<" => {
                return x.borrow().items.len() < y.borrow().items.len()
                    && py_compare_op("<=", a, b);
            }
            ">=" => return py_compare_op("<=", b, a),
            ">" => return py_compare_op("<", b, a),
            _ => {}
        }
    }
    // 💡 辞書ビューの集合比較
    let a_owned;
    let b_owned;
    let a_ref = if let Value::DictView(view) = a {
        a_owned = py_to_set(&py_dict_view_items(view));
        &a_owned
    } else {
        a
    };
    let b_ref = if let Value::DictView(view) = b {
        b_owned = py_to_set(&py_dict_view_items(view));
        &b_owned
    } else {
        b
    };
    if matches!(a_ref, Value::Set(_)) && matches!(b_ref, Value::Set(_)) {
        return py_compare_op(op, a_ref, b_ref);
    }
    let c = py_compare(a_ref, b_ref);
    if c == 2 {
        return false;
    }
    match op {
        "<" => c < 0,
        "<=" => c <= 0,
        ">" => c > 0,
        ">=" => c >= 0,
        _ => false,
    }
}

// 💡 要素列から集合を作る（Go版 pyToSet 相当）
pub fn py_to_set(items: &[Value]) -> Value {
    make_set(items.to_vec(), false)
}

// 💡 複合代入（リスト・集合・辞書はその場で書き換える、Go版 pyAugAssign 相当）
pub fn py_aug_assign(op: &str, a: &Value, b: &Value) -> Value {
    match op {
        "+" => {
            if let Value::List(x) = a {
                let items = py_iter_items(b);
                x.borrow_mut().extend(items);
                return a.clone();
            }
            if let Value::ByteArray(x) = a {
                let data = py_to_bytes(b);
                x.borrow_mut().extend(data);
                return a.clone();
            }
        }
        "-" => {
            if let (Value::Set(x), Value::Set(y)) = (a, b) {
                let y = y.clone();
                let mut borrowed = x.borrow_mut();
                let old_items = std::mem::take(&mut borrowed.items);
                let mut out = Vec::new();
                for e in old_items {
                    let in_y = with_key_id(&e, |id| y.borrow().set.contains(id));
                    if !in_y {
                        out.push(e);
                    } else {
                        with_key_id(&e, |id| {
                            borrowed.set.remove(id);
                        });
                    }
                }
                borrowed.items = out;
                return a.clone();
            }
        }
        "*" => {
            if let Value::List(x) = a {
                if py_is_int(b) {
                    let items = x.borrow().clone();
                    *x.borrow_mut() = py_repeat_items(&items, &py_to_big(b));
                    return a.clone();
                }
            }
        }
        "|" => {
            if let (Value::Dict(_), Value::Dict(y)) = (a, b) {
                for k in y.borrow().keys.clone() {
                    let val = py_dict_get(b, &k).unwrap_or(Value::None);
                    py_dict_set(a, &k, &val);
                }
                return a.clone();
            }
            if let Value::Set(x) = a {
                let items = py_iter_items(b);
                let mut borrowed = x.borrow_mut();
                for e in items {
                    if !with_key_id(&e, |id| borrowed.set.contains(id)) {
                        borrowed.set.insert(py_key_id(&e));
                        borrowed.items.push(e);
                    }
                }
                return a.clone();
            }
        }
        "&" => {
            if let Value::Set(x) = a {
                let y = py_to_set(&py_iter_items(b));
                let mut borrowed = x.borrow_mut();
                let old_items = std::mem::take(&mut borrowed.items);
                let mut out = Vec::new();
                for e in old_items {
                    let in_y = match &y {
                        Value::Set(s) => with_key_id(&e, |id| s.borrow().set.contains(id)),
                        _ => false,
                    };
                    if in_y {
                        out.push(e);
                    } else {
                        with_key_id(&e, |id| {
                            borrowed.set.remove(id);
                        });
                    }
                }
                borrowed.items = out;
                return a.clone();
            }
        }
        "^" => {
            if let Value::Set(x) = a {
                let y = py_to_set(&py_iter_items(b));
                let y_items = match &y {
                    Value::Set(s) => s.borrow().items.clone(),
                    _ => Vec::new(),
                };
                let mut borrowed = x.borrow_mut();
                for e in y_items {
                    let present = with_key_id(&e, |id| borrowed.set.contains(id));
                    if present {
                        with_key_id(&e, |id| {
                            borrowed.set.remove(id);
                            if let Some(pos) =
                                borrowed.items.iter().position(|old| py_key_id_eq(old, id))
                            {
                                borrowed.items.remove(pos);
                            }
                        });
                    } else {
                        borrowed.set.insert(py_key_id(&e));
                        borrowed.items.push(e);
                    }
                }
                return a.clone();
            }
        }
        _ => {}
    }
    py_bin_op(op, a, b)
}

// 📌 呼び出し（Go版 pyCall 相当）
// 💡 誤差なし変換（和）: s = a + b、err = 正確な残り
fn py_two_sum(a: f64, b: f64) -> (f64, f64) {
    let s = a + b;
    let bb = s - a;
    let err = (a - (s - bb)) + (b - bb);
    (s, err)
}

// 💡 Python math.hypot互換（正しく丸めたノルム）
// mathx.rsのpy_hypotは拡大縮小＋通常の二乗和のため、CPython
// （正しく丸める）より1ulpずれることが多い。2の冪で拡大縮小し、
// 二乗和を倍精度（hi+lo、積の誤差はFMAで正確に取る）で持ち、
// 平方根の残差補正まで行うことで最近接へ丸める。
fn py_hypot_exact(coords: &[f64]) -> f64 {
    if coords.iter().any(|c| c.is_infinite()) {
        return f64::INFINITY;
    }
    if coords.iter().any(|c| c.is_nan()) {
        return f64::NAN;
    }
    let m = coords.iter().fold(0.0f64, |acc, c| acc.max(c.abs()));
    if m == 0.0 {
        return 0.0;
    }
    // 💡 最大値が[1, 2)へ入る2の冪で割る（非正規化数でも可）
    let exp = ((m.to_bits() >> 52) & 0x7ff) as i32 - 1023;
    let scale = 2f64.powi(-exp);
    let mut hi = 0.0f64;
    let mut lo = 0.0f64;
    for &c in coords {
        let a = c * scale;
        let p = a * a;
        let perr = a.mul_add(a, -p);
        let (next_hi, err) = py_two_sum(hi, p);
        hi = next_hi;
        lo += err + perr;
        let (next_hi, next_lo) = py_two_sum(hi, lo);
        hi = next_hi;
        lo = next_lo;
    }
    let mut r = hi.sqrt();
    let rp = r * r;
    let rerr = r.mul_add(r, -rp);
    let resid = (hi - rp) + (lo - rerr);
    r += resid / (2.0 * r);
    r * 2f64.powi(exp)
}

pub fn py_call(fn_value: &Value, args: &[Value], kwargs: &Kwargs) -> Value {
    match fn_value {
        Value::Func(f) => {
            // 💡 math.fsum / math.hypotの符号・丸め補正
            // fsumはmathx.rs側がIterator::sum（-0.0始まり）で
            // 閉じるため零和が-0.0になるが、Pythonのfsumは
            // 常に+0.0を返す。hypotは上の正確版へ差し替える。
            // どちらもこの名前のFuncはmath moduleのものだけ。
            match &*f.name {
                "fsum" => match (f.func)(args, kwargs) {
                    Value::Float(x) if x == 0.0 => v_float(0.0),
                    other => other,
                },
                "hypot" => {
                    let coords: Vec<f64> = args.iter().map(py_to_float).collect();
                    v_float(py_hypot_exact(&coords))
                }
                _ => (f.func)(args, kwargs),
            }
        }
        Value::Class(c) => py_construct(c, args, kwargs),
        Value::Type(name) => py_construct_builtin_type(name, args, kwargs),
        Value::Obj(o) => {
            let class = o.borrow().class.clone();
            if let Some(m) = py_find_method(&class, "__call__") {
                return (m.func)(fn_value.clone(), args, kwargs);
            }
            py_raise(
                "TypeError",
                &format!("'{}' object is not callable", py_type_name(fn_value)),
            )
        }
        _ => py_raise(
        "TypeError",
        &format!("'{}' object is not callable", py_type_name(fn_value)),
    ),
}
}

#[inline]
pub fn py_call_no_kw(fn_value: &Value, args: &[Value]) -> Value {
    with_empty_kw(|kwargs| py_call(fn_value, args, kwargs))
}

// 💡 引数リスト構築（*展開を含む、Go版 pyArgPart 相当）
pub enum ArgPart {
    // 💡 通常の引数
    Arg(Value),
    // 💡 *展開する引数
    Star(Value),
}

// 💡 通常の引数部品
pub fn py_arg(v: Value) -> ArgPart {
    ArgPart::Arg(v)
}

// 💡 *展開の引数部品
pub fn py_star_arg(v: Value) -> ArgPart {
    ArgPart::Star(v)
}

// 💡 引数リストを組み立てる
pub fn py_arg_list(parts: Vec<ArgPart>) -> Vec<Value> {
    let mut out = Vec::new();
    for part in parts {
        match part {
            ArgPart::Arg(v) => out.push(v),
            ArgPart::Star(v) => out.extend(py_iter_items(&v)),
        }
    }
    out
}

// 💡 キーワード引数を組み立てる（Noneキーは**展開、Go版 pyKwargs 相当）
pub fn py_kwargs(pairs: Vec<(Option<&str>, Value)>) -> Kwargs {
    let mut out: Kwargs = Vec::new();
    for (key, val) in pairs {
        match key {
            None => {
                // 💡 **展開
                match &val {
                    Value::Dict(d) => {
                        let keys = d.borrow().keys.clone();
                        for k in keys {
                            match &k {
                                Value::Str(ks) => {
                                    let v = with_key_id(&k, |id| {
                                        d.borrow().vals.get(id).cloned()
                                    })
                                    .unwrap_or(Value::None);
                                    out.push((ks.to_string(), v));
                                }
                                _ => py_raise("TypeError", "keywords must be strings"),
                            }
                        }
                    }
                    _ => py_raise(
                        "TypeError",
                        &format!("argument of type '{}' is not a mapping", py_type_name(&val)),
                    ),
                }
            }
            Some(k) => out.push((k.to_string(), val)),
        }
    }
    out
}

// 💡 関数引数の束縛（既定値・キーワード専用を含む、Go版 pyBind 相当）
pub fn py_bind(
    name: &str,
    params: &[&str],
    defaults: Vec<Value>,
    kwonly: &[&str],
    kw_defaults: Vec<Value>,
    args: &[Value],
    kwargs: &Kwargs,
) -> Vec<Value> {
    // 💡 位置引数だけで埋まる通常経路は複写1回で済ませる
    if kwargs.is_empty() && kwonly.is_empty() && args.len() == params.len() {
        return args.to_vec();
    }
    if kwargs.is_empty()
        && kwonly.is_empty()
        && args.len() < params.len()
        && args.len() + defaults.len() >= params.len()
    {
        let mut out: Vec<Value> = Vec::with_capacity(params.len());
        out.extend(args.iter().cloned());
        let skip = params.len() - args.len();
        out.extend(defaults[defaults.len() - skip..].iter().cloned());
        return out;
    }
    let total = params.len() + kwonly.len();
    let mut out: Vec<Value> = vec![Value::None; total];
    // 💡 埋まった位置はビットマスクで持つ（Vec<bool>の割当て回避）
    let mut filled_mask: u64 = 0;
    let mut filled_extra: Vec<bool> = if total > 64 {
        vec![false; total - 64]
    } else {
        Vec::new()
    };
    let is_filled = |filled_mask: u64, filled_extra: &[bool], i: usize| -> bool {
        if i < 64 {
            filled_mask & (1u64 << i) != 0
        } else {
            filled_extra[i - 64]
        }
    };
    if args.len() > params.len() {
        py_raise(
            "TypeError",
            &format!(
                "{}() takes {} positional arguments but {} were given",
                name,
                params.len(),
                args.len()
            ),
        );
    }
    for (i, a) in args.iter().enumerate() {
        out[i] = a.clone();
        if i < 64 {
            filled_mask |= 1u64 << i;
        } else {
            filled_extra[i - 64] = true;
        }
    }
    // 💡 既定値（paramsの末尾に対応）
    for (i, d) in defaults.iter().enumerate() {
        let idx = params.len() - defaults.len() + i;
        if !is_filled(filled_mask, &filled_extra, idx) {
            out[idx] = d.clone();
            if idx < 64 {
                filled_mask |= 1u64 << idx;
            } else {
                filled_extra[idx - 64] = true;
            }
        }
    }
    for (i, d) in kw_defaults.iter().enumerate() {
        if !matches!(d, Value::NoDefault) {
            out[params.len() + i] = d.clone();
            if params.len() + i < 64 {
                filled_mask |= 1u64 << (params.len() + i);
            } else {
                filled_extra[params.len() + i - 64] = true;
            }
        }
    }
    for (k, v) in kwargs {
        let mut found: Option<usize> = None;
        for (i, p) in params.iter().enumerate() {
            if p == k {
                found = Some(i);
            }
        }
        for (i, p) in kwonly.iter().enumerate() {
            if p == k {
                found = Some(params.len() + i);
            }
        }
        let found = match found {
            Some(i) => i,
            None => py_raise(
                "TypeError",
                &format!("{}() got an unexpected keyword argument '{}'", name, k),
            ),
        };
        // 💡 位置引数で埋まっている場合は重複（既定値で埋めた分は上書き可）
        if found < args.len() {
            py_raise(
                "TypeError",
                &format!("{}() got multiple values for argument '{}'", name, k),
            );
        }
        out[found] = v.clone();
        if found < 64 {
            filled_mask |= 1u64 << found;
        } else {
            filled_extra[found - 64] = true;
        }
    }
    for i in 0..total {
        if !is_filled(filled_mask, &filled_extra, i) {
            let pname = if i < params.len() {
                params[i]
            } else {
                kwonly[i - params.len()]
            };
            py_raise(
                "TypeError",
                &format!(
                    "{}() missing 1 required positional argument: '{}'",
                    name, pname
                ),
            );
        }
    }
    out
}

// 💡 タプル展開代入（Go版 pyUnpack 相当）
pub fn py_unpack(v: &Value, count: usize) -> Vec<Value> {
    let items = py_iter_items(v);
    if items.len() > count {
        py_raise(
            "ValueError",
            &format!("too many values to unpack (expected {})", count),
        );
    }
    if items.len() < count {
        py_raise(
            "ValueError",
            &format!(
                "not enough values to unpack (expected {}, got {})",
                count,
                items.len()
            ),
        );
    }
    items
}

// 💡 星付き展開代入（Go版 pyUnpackStar 相当）
pub fn py_unpack_star(v: &Value, before: usize, after: usize) -> Vec<Value> {
    let items = py_iter_items(v);
    if items.len() < before + after {
        py_raise("ValueError", "not enough values to unpack");
    }
    let mut out: Vec<Value> = Vec::with_capacity(before + 1 + after);
    out.extend(items[..before].iter().cloned());
    let middle = items[before..items.len() - after].to_vec();
    out.push(v_list(middle));
    out.extend(items[items.len() - after..].iter().cloned());
    out
}

// 📌 isinstance / type
// 💡 値の型オブジェクト（Go版 pyTypeOf 相当）
pub fn py_type_of(v: &Value) -> Value {
    match v {
        Value::Obj(obj) => Value::Class(obj.borrow().class.clone()),
        Value::Class(_) | Value::Type(_) => Value::Type(intern_str("type")),
        _ => Value::Type(intern_str(&py_type_name(v))),
    }
}

// 💡 isinstance判定（Go版 pyIsInstance 相当）
pub fn py_is_instance(v: &Value, cls: &Value) -> bool {
    match cls {
        Value::Tuple(items) => items.iter().any(|e| py_is_instance(v, e)),
        Value::Class(c) => match v {
            Value::Obj(obj) => py_class_is_sub(&obj.borrow().class, c),
            _ => false,
        },
        Value::Type(name) => py_is_builtin_type(v, name),
        Value::Func(f) => {
            // 💡 datetime / Decimal / Path等のクラス相当
            match &*f.name {
                "datetime" => match v {
                    Value::DateTime(d) => !datetime_is_date_only(d) && !datetime_is_time_only(d),
                    _ => false,
                },
                "date" => matches!(v, Value::DateTime(_)),
                "time" => match v {
                    Value::DateTime(d) => datetime_is_time_only(d),
                    _ => false,
                },
                "timedelta" => matches!(v, Value::Delta(_)),
                "Decimal" => matches!(v, Value::Decimal(_)),
                "Path" | "PosixPath" | "PurePath" | "PurePosixPath" => {
                    matches!(v, Value::Path(_))
                }
                _ => false,
            }
        }
        _ => py_raise(
            "TypeError",
            "isinstance() arg 2 must be a type, a tuple of types, or a union",
        ),
    }
}

// 💡 組み込み型名でのisinstance判定（Go版 pyIsBuiltinType 相当）
pub fn py_is_builtin_type(v: &Value, name: &str) -> bool {
    match name {
        "object" => true,
        "bool" => matches!(v, Value::Bool(_)),
        "int" => py_is_int(v),
        "float" => matches!(v, Value::Float(_)),
        "str" => matches!(v, Value::Str(_)),
        "bytes" => matches!(v, Value::Bytes(_)),
        "bytearray" => matches!(v, Value::ByteArray(_)),
        "list" => matches!(v, Value::List(_)),
        "tuple" => matches!(v, Value::Tuple(_) | Value::NamedTuple(_)),
        "dict" => matches!(v, Value::Dict(_)),
        "set" => match v {
            Value::Set(s) => !s.borrow().frozen,
            _ => false,
        },
        "frozenset" => match v {
            Value::Set(s) => s.borrow().frozen,
            _ => false,
        },
        "range" => matches!(v, Value::Range(_)),
        "slice" => matches!(v, Value::Slice(_)),
        "type" => matches!(v, Value::Class(_) | Value::Type(_)),
        "NoneType" => v.is_none(),
        "Path" | "PosixPath" | "PurePath" | "PurePosixPath" => {
            matches!(v, Value::Path(_))
        }
        "datetime" => match v {
            Value::DateTime(d) => !datetime_is_date_only(d),
            _ => false,
        },
        "date" => matches!(v, Value::DateTime(_)),
        "timedelta" => matches!(v, Value::Delta(_)),
        "Decimal" => matches!(v, Value::Decimal(_)),
        "Pattern" => matches!(v, Value::Pattern(_)),
        "Match" => matches!(v, Value::Match(_)),
        _ => {
            if let Some(c) = py_exc_class_opt(name) {
                return match v {
                    Value::Obj(obj) => py_class_is_sub(&obj.borrow().class, &c),
                    _ => false,
                };
            }
            py_type_name(v) == name
        }
    }
}

// 💡 クラス生成（dataclass・例外・通常クラス、Go版 pyConstruct 相当）
pub fn py_construct(c: &Rc<ClassData>, args: &[Value], kwargs: &Kwargs) -> Value {
    let dataclass_field_count = c.dataclass_fields.borrow().len();
    if dataclass_field_count > 0 {
        let dataclass_fields = &c.dataclass_fields;
        if args.len() > dataclass_field_count {
            py_raise(
                "TypeError",
                &format!(
                    "{}.__init__() takes {} positional arguments but {} were given",
                    c.name,
                    dataclass_field_count + 1,
                    args.len() + 1
                ),
            );
        }
        let mut fields = HashMap::with_capacity(dataclass_field_count);
        for i in 0..dataclass_field_count {
            let f = dataclass_fields.borrow()[i].clone();
            if i < args.len() {
                fields.insert(f.clone(), args[i].clone());
            } else if let Some(v) = kw_get(kwargs, &f) {
                fields.insert(f.clone(), v.clone());
            } else if let Some(dv) = py_find_class_var(c, &format!("__default_{}", f)) {
                fields.insert(f.clone(), dv);
            } else {
                py_raise(
                    "TypeError",
                    &format!(
                        "{}.__init__() missing 1 required positional argument: '{}'",
                        c.name, f
                    ),
                );
            }
        }
        return Value::Obj(Rc::new(RefCell::new(ObjData {
            class: c.clone(),
            fields,
        })));
    }
    let obj = Value::Obj(Rc::new(RefCell::new(ObjData {
        class: c.clone(),
        fields: HashMap::new(),
    })));
    // 💡 基底も組み込み種別も無いクラスは例外ではあり得ない
    if (!c.bases.is_empty() || c.builtin.is_some())
        && py_class_is_sub(c, &py_exc_class("BaseException"))
    {
        if let Value::Obj(o) = &obj {
            o.borrow_mut()
                .fields
                .insert("args".to_string(), v_tuple(args.to_vec()));
        }
        if c.name == "OSError" || py_class_is_sub(c, &py_exc_class("OSError")) {
            py_init_os_error(&obj, args, kwargs);
        }
        if c.name == "UnicodeDecodeError" || c.name == "UnicodeEncodeError" {
            py_init_unicode_error(&obj, args);
        }
        // 💡 自前の__init__があれば呼ぶ（_ServeSignal等）
        let own_init = c.methods.borrow().get("__init__").cloned();
        if let Some(m) = own_init {
            (m.func)(obj.clone(), args, kwargs);
        }
        return obj;
    }
    if let Some(m) = py_find_method(c, "__init__") {
        (m.func)(obj.clone(), args, kwargs);
    } else if !args.is_empty() {
        py_raise("TypeError", &format!("{}() takes no arguments", c.name));
    }
    obj
}

// 💡 メソッド探索（基底クラスを辿る、Go版 pyFindMethod 相当）
pub fn py_find_method(c: &Rc<ClassData>, name: &str) -> Option<MethodData> {
    if let Some(m) = c.methods.borrow().get(name) {
        return Some(m.clone());
    }
    for base in &c.bases {
        if let Some(m) = py_find_method(base, name) {
            return Some(m);
        }
    }
    None
}

// 💡 クラス変数探索（基底クラスを辿る、Go版 pyFindClassVar 相当）
pub fn py_find_class_var(c: &Rc<ClassData>, name: &str) -> Option<Value> {
    if let Some(v) = c.class_vars.borrow().get(name) {
        return Some(v.clone());
    }
    for base in &c.bases {
        if let Some(v) = py_find_class_var(base, name) {
            return Some(v);
        }
    }
    None
}

// 📌 生成コード用の補助（Go版 pygenrt.go 相当）
// 💡 未束縛ローカルの参照（Go版 pyLoadLocal 相当）
#[inline]
pub fn py_load_local(v: &Value, name: &str) -> Value {
    if matches!(v, Value::Unbound) {
        py_raise(
            "UnboundLocalError",
            &format!(
                "cannot access local variable '{}' where it is not associated with a value",
                name
            ),
        );
    }
    v.clone()
}

// 💡 未定義グローバルの参照（Go版 pyLoadGlobal 相当）
#[inline]
pub fn py_load_global(v: &Value, name: &str) -> Value {
    if matches!(v, Value::Unbound) {
        py_raise("NameError", &format!("name '{}' is not defined", name));
    }
    v.clone()
}

// 💡 関数本体の実行（return信号を受け止め、再帰深さも内部で処理する）
pub fn py_run_func<F>(body: F) -> Value
where
    F: FnOnce(),
{
    py_enter();
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(body));
    py_leave();
    match result {
        Ok(()) => Value::None,
        Err(payload) => match payload.downcast::<Signal>() {
            Ok(signal) => match *signal {
                Signal::Return(value) => value,
                other => std::panic::panic_any(other),
            },
            Err(payload) => std::panic::resume_unwind(payload),
        },
    }
}

// 💡 ループ本体の実行（break / continue信号を受け止める）
// 💡 戻り値: 0=通常 1=break 2=continue
pub fn py_run_loop_body<F>(body: F) -> i32
where
    F: FnOnce(),
{
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(body));
    match result {
        Ok(()) => 0,
        Err(payload) => match payload.downcast::<Signal>() {
            Ok(signal) => match *signal {
                Signal::Break => 1,
                Signal::Continue => 2,
                other => std::panic::panic_any(other),
            },
            Err(payload) => std::panic::resume_unwind(payload),
        },
    }
}

// 📌 with文
// 💡 __enter__を呼ぶ（Go版 pyWithEnter 相当）
pub fn py_with_enter(v: &Value) -> Value {
    py_call(&py_attr(v, "__enter__"), &[], &Vec::new())
}

// 💡 __exit__を呼ぶ（Go版 pyWithExit 相当）
pub fn py_with_exit(v: &Value, exc: Option<&Value>) -> bool {
    let args: Vec<Value> = match exc {
        None => vec![Value::None, Value::None, Value::None],
        Some(e) => {
            let class = match e {
                Value::Obj(obj) => Value::Class(obj.borrow().class.clone()),
                _ => Value::None,
            };
            vec![class, e.clone(), Value::None]
        }
    };
    let result = py_call(&py_attr(v, "__exit__"), &args, &Vec::new());
    py_truthy(&result)
}

// 📌 クラス・関数・メソッド生成
// 💡 関数値を作る
pub fn py_func<F>(name: &str, closure: F) -> Value
where
    F: Fn(&[Value], &Kwargs) -> Value + 'static,
{
    Value::Func(Rc::new(FuncData {
        name: intern_str(name),
        func: Rc::new(closure),
    }))
}

// 💡 メソッド定義を作る（kindは instance / static / class）
pub fn py_method<F>(kind: &'static str, closure: F) -> MethodData
where
    F: Fn(Value, &[Value], &Kwargs) -> Value + 'static,
{
    MethodData {
        kind,
        func: Rc::new(closure),
    }
}

// 💡 クラスを作る（Go版 pyMakeClass 相当）
pub fn py_make_class(
    name: &str,
    bases: Vec<Value>,
    methods: Vec<(&str, MethodData)>,
    class_vars: Rc<RefCell<HashMap<String, Value>>>,
) -> Value {
    let mut base_classes: Vec<Rc<ClassData>> = Vec::new();
    for base in &bases {
        match base {
            Value::Class(c) => base_classes.push(c.clone()),
            Value::Type(type_name) => {
                if let Some(exc) = py_exc_class_opt(type_name) {
                    base_classes.push(exc);
                }
            }
            _ => {}
        }
    }
    let mut method_map: HashMap<String, MethodData> =
        HashMap::with_capacity(methods.len());
    for (method_name, method) in methods {
        method_map.insert(method_name.to_string(), method);
    }
    Value::Class(Rc::new(ClassData {
        name: name.to_string(),
        bases: base_classes,
        methods: RefCell::new(method_map),
        // 💡 class_varsはクラス本体と共有する
        class_vars,
        dataclass_fields: RefCell::new(Vec::new()),
        frozen: Cell::new(false),
        builtin: None,
    }))
}

// 💡 dataclass化（フィールド・既定値・frozen、Go版 pyMakeDataclass 相当）
pub fn py_make_dataclass(
    class: &Value,
    fields: &[&str],
    defaults: Vec<(&str, Value)>,
    frozen: bool,
) -> Value {
    if let Value::Class(c) = class {
        *c.dataclass_fields.borrow_mut() = fields.iter().map(|f| f.to_string()).collect();
        c.frozen.set(frozen);
        let mut vars = c.class_vars.borrow_mut();
        for (key, val) in defaults {
            vars.insert(format!("__default_{}", key), val);
        }
    }
    class.clone()
}

// 💡 Enum化（メンバーをクラス変数へ、Go版 pyMakeEnum 相当）
pub fn py_make_enum(class: &Value, members: &[&str]) -> Value {
    if let Value::Class(c) = class {
        let mut member_dict = v_dict();
        for (i, name) in members.iter().enumerate() {
            let mut fields = HashMap::new();
            fields.insert("__enum_name__".to_string(), v_str_static(name));
            fields.insert("name".to_string(), v_str_static(name));
            fields.insert("value".to_string(), v_int((i + 1) as i64));
            let member = Value::Obj(Rc::new(RefCell::new(ObjData {
                class: c.clone(),
                fields,
            })));
            c.class_vars
                .borrow_mut()
                .insert(name.to_string(), member.clone());
            py_dict_set(&member_dict, &v_str_static(name), &member);
        }
        // 💡 member_dictはこの後書き換えない
        let members_value = std::mem::replace(&mut member_dict, Value::None);
        c.class_vars
            .borrow_mut()
            .insert("__members__".to_string(), members_value);
    }
    class.clone()
}

// 💡 静的文字列でない名前用の文字列値補助
fn v_str_static(s: &str) -> Value {
    v_string(s.to_string())
}

// 💡 super()相当（Go版 pySuperOf 相当）
pub fn py_super_of(class: &Value, self_value: &Value) -> Value {
    match class {
        Value::Class(c) => Value::Super(Rc::new(SuperData {
            class: c.clone(),
            self_value: self_value.clone(),
        })),
        _ => py_raise("TypeError", "super() argument 1 must be a type"),
    }
}

// 💡 書式付き文字列の部品（f-string、Go版 pyFStr 相当）
pub fn py_fstr(parts: &[&str]) -> String {
    parts.concat()
}

// 💡 f-stringの値変換（conversionは 0 / b'r' / b's' / b'a'、Go版 pyFStrValue 相当）
pub fn py_fstr_value(v: &Value, conversion: u8, spec: &str) -> String {
    let converted;
    let target = match conversion {
        b'r' => {
            converted = v_string(py_repr(v));
            &converted
        }
        b's' => {
            converted = v_string(py_str(v));
            &converted
        }
        b'a' => {
            converted = v_string(py_ascii_repr(v));
            &converted
        }
        _ => v,
    };
    if spec.is_empty() && conversion == 0 {
        return py_str(target);
    }
    py_format_value(target, spec)
}

// 💡 辞書リテラル（Noneキーは**展開、Go版 pyDictLiteral 相当）
pub fn py_dict_literal(pairs: Vec<(Option<Value>, Value)>) -> Value {
    let out = v_dict();
    for (key, val) in pairs {
        match key {
            None => {
                if let Value::Dict(other) = &val {
                    let keys = other.borrow().keys.clone();
                    for k in keys {
                        let v = with_key_id(&k, |id| other.borrow().vals.get(id).cloned())
                            .unwrap_or(Value::None);
                        py_dict_set(&out, &k, &v);
                    }
                }
            }
            Some(k) => py_dict_set(&out, &k, &val),
        }
    }
    out
}

// 💡 集合リテラル（Go版 pySetLiteral 相当）
pub fn py_set_literal(items: Vec<Value>) -> Value {
    make_set(items, false)
}

// 💡 assert文（Go版 pyAssert 相当、msgがNoneならメッセージなし）
pub fn py_assert(cond: bool, msg: &Value) {
    if !cond {
        if msg.is_none() {
            py_raise("AssertionError", "");
        }
        let e = py_new_exc(&py_exc_class("AssertionError"), std::slice::from_ref(msg));
        py_raise_value(e);
    }
}

// 💡 組み込み名の解決（モジュール名・例外・型・関数、Go版 pyBuiltin 相当）
pub fn py_builtin(name: &str) -> Value {
    if let Some(v) = py_builtin_lookup(name) {
        return v;
    }
    if let Some(c) = py_exc_class_opt(name) {
        return Value::Class(c);
    }
    py_raise("NameError", &format!("name '{}' is not defined", name))
}

// 💡 条件式（三項演算子、Go版 pyCond 相当）
#[inline]
pub fn py_cond<T, E>(cond: bool, then_fn: T, else_fn: E) -> Value
where
    T: FnOnce() -> Value,
    E: FnOnce() -> Value,
{
    if cond {
        then_fn()
    } else {
        else_fn()
    }
}

// 💡 and の短絡評価（Go版 pyAnd 相当）
#[inline]
pub fn py_and<F>(a: &Value, b_fn: F) -> Value
where
    F: FnOnce() -> Value,
{
    if !py_truthy(a) {
        return a.clone();
    }
    b_fn()
}

// 💡 or の短絡評価（Go版 pyOr 相当）
#[inline]
pub fn py_or<F>(a: &Value, b_fn: F) -> Value
where
    F: FnOnce() -> Value,
{
    if py_truthy(a) {
        return a.clone();
    }
    b_fn()
}

// 📌 hash()相当（Go版 pyHashValue 相当）
pub fn py_hash_value(v: &Value) -> i64 {
    match v {
        Value::None => 0,
        Value::Bool(true) => 1,
        Value::Bool(false) => 0,
        Value::Int(n) => {
            let modulus = BigInt::from_i64(2305843009213693951);
            let r = n.floor_divmod(&modulus).1;
            r.to_i64().unwrap_or(0)
        }
        Value::Float(f) => {
            if *f == f.trunc() && f.is_finite() {
                if let Some(n) = float_to_big_exact(*f) {
                    return py_hash_value(&v_int_big(n));
                }
            }
            let bits = f.to_bits();
            (bits ^ (bits >> 32)) as i64
        }
        Value::Str(s) => {
            // 💡 Pythonのhashは実行ごとに変わる（文字列）ため近似でよい
            let mut h: i64 = 1469598103934665603;
            for c in s.chars() {
                h = (h ^ c as i64).wrapping_mul(1099511628211);
            }
            h
        }
        Value::Tuple(items) => {
            let mut h: i64 = 3430008;
            for e in items.iter() {
                h = h.wrapping_mul(1000003) ^ py_hash_value(e);
            }
            h
        }
        Value::NamedTuple(nt) => {
            let mut h: i64 = 3430008;
            for e in &nt.items {
                h = h.wrapping_mul(1000003) ^ py_hash_value(e);
            }
            h
        }
        Value::Obj(obj) => (Rc::as_ptr(obj) as usize >> 4) as i64,
        Value::Class(c) => (Rc::as_ptr(c) as usize >> 4) as i64,
        Value::Func(f) => (Rc::as_ptr(f) as usize >> 4) as i64,
        _ => {
            if py_hashable(v) {
                // 💡 その他のハッシュ可能値はキー識別子から近似する
                let id = py_key_id(v);
                let mut h: i64 = 1469598103934665603;
                for c in id.chars() {
                    h = (h ^ c as i64).wrapping_mul(1099511628211);
                }
                return h;
            }
            py_raise(
                "TypeError",
                &format!("unhashable type: '{}'", py_type_name(v)),
            )
        }
    }
}

// 💡 OSError(errno, strerror[, filename])形式の初期化（Go版pyInitOSError相当）
pub fn py_init_os_error(obj: &Value, args: &[Value], _kwargs: &Kwargs) {
    if args.len() < 2 {
        return;
    }
    if let Value::Obj(o) = obj {
        let mut data = o.borrow_mut();
        data.fields.insert("errno".to_string(), args[0].clone());
        data.fields.insert("strerror".to_string(), args[1].clone());
        if args.len() >= 3 && !matches!(args[2], Value::None) {
            data.fields.insert("filename".to_string(), args[2].clone());
            data.fields.insert(
                "__str__".to_string(),
                v_string(format!(
                    "[Errno {}] {}: {}",
                    py_str(&args[0]),
                    py_str(&args[1]),
                    py_repr(&args[2])
                )),
            );
        } else {
            data.fields.insert(
                "__str__".to_string(),
                v_string(format!("[Errno {}] {}", py_str(&args[0]), py_str(&args[1]))),
            );
        }
    }
}

// 💡 UnicodeDecodeError等の初期化（Go版pyInitUnicodeError相当）
pub fn py_init_unicode_error(obj: &Value, args: &[Value]) {
    if args.len() < 5 {
        return;
    }
    if let Value::Obj(o) = obj {
        let mut data = o.borrow_mut();
        for (name, value) in [
            ("encoding", &args[0]),
            ("object", &args[1]),
            ("start", &args[2]),
            ("end", &args[3]),
            ("reason", &args[4]),
        ] {
            data.fields.insert(name.to_string(), value.clone());
        }
    }
}
