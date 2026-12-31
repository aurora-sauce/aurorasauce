// 📌 Python組み込み関数・標準モジュール表（Go版pybuiltin.go/pystd.go/pyhelpers2.go相当）
// 💡 データ系モジュール（math/datetime/decimal/json/csv/toml/re/path/file/hash/
// 💡 encoding/unicode）の実体は担当Dのpy_register_*_module等へ委譲する
use crate::*;
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

// 📌 版数（importlib.metadata.versionが返す単体実行系の版）
pub const PY_VERSION: &str = "2.71.0";

// 💡 版数を返す
pub fn py_version() -> &'static str {
    PY_VERSION
}

// 📌 関数値の生成
// 💡 クロージャをValue::Funcへ包む（担当Dのモジュール登録でも使う）
pub fn v_func(name: &str, func: Rc<dyn Fn(&[Value], &Kwargs) -> Value>) -> Value {
    Value::Func(Rc::new(FuncData {
        name: intern_str(name),
        func,
    }))
}

// 📌 例外の生成・送出
// 💡 Pythonの例外はValueをpanic_anyで運ぶ（main側で捕捉する）
pub fn py_exc(name: &str, msg: &str) -> Value {
    py_new_exc(&py_exc_class(name), &[v_string(msg.to_string())])
}

// 💡 例外値をそのまま投げる
pub fn py_raise_value(value: Value) -> ! {
    std::panic::panic_any(value)
}

// 💡 名前とメッセージで例外を投げる
pub fn py_raise(name: &str, msg: &str) -> ! {
    py_raise_value(py_exc(name, msg))
}

// 💡 組み込み例外クラス名の一覧（ops側の登録表と対応）
pub fn py_exc_class_names() -> &'static [&'static str] {
    &[
        "BaseException",
        "Exception",
        "KeyboardInterrupt",
        "SystemExit",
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
        "OverflowError",
        "ZeroDivisionError",
        "FloatingPointError",
        "IndexError",
        "KeyError",
        "UnicodeError",
        "UnicodeDecodeError",
        "UnicodeEncodeError",
        "FileNotFoundError",
        "IsADirectoryError",
        "NotADirectoryError",
        "PermissionError",
        "FileExistsError",
        "BrokenPipeError",
        "ConnectionError",
        "TimeoutError",
        "ModuleNotFoundError",
        "StopIteration",
        "GeneratorExit",
        "UnboundLocalError",
    ]
}

// 💡 組み込み型オブジェクト（Go版pyTypeObj相当）
pub fn py_type_obj(name: &str) -> Value {
    Value::Type(intern_str(name))
}

// 💡 イテレータ値から次を取り出す（尽きたらNone）
#[inline]
pub fn py_iter_next(iter: &Value) -> Option<Value> {
    match iter {
        Value::Iter(cell) => {
            let mut func = cell.borrow_mut();
            func()
        }
        _ => {
            let iter = py_iterate(iter);
            py_iter_next(&iter)
        }
    }
}

// 💡 引数を1つ取り出す（不足はTypeError）
fn arg<'a>(args: &'a [Value], index: usize, func: &str) -> &'a Value {
    match args.get(index) {
        Some(v) => v,
        None => py_raise("TypeError", &format!("{}() missing argument", func)),
    }
}

// 💡 文字列引数を取り出す
fn arg_str(args: &[Value], index: usize, func: &str) -> String {
    match arg(args, index, func).as_str() {
        Some(s) => s.to_string(),
        None => py_raise(
            "TypeError",
            &format!(
                "{}() argument must be str, not {}",
                func,
                py_type_name(&args[index])
            ),
        ),
    }
}

// 💡 値が文字列なら取り出す
fn value_str(v: &Value, func: &str) -> String {
    match v.as_str() {
        Some(s) => s.to_string(),
        None => py_raise(
            "TypeError",
            &format!("{}() argument must be str, not {}", func, py_type_name(v)),
        ),
    }
}

// 📌 登録表（モジュール・組み込み・argv・標準入出力）
thread_local! {
    static PY_MODULES: RefCell<HashMap<String, Value, FastBuildHasher>> =
        RefCell::new(HashMap::default());
    static PY_BUILTINS: RefCell<HashMap<String, Value, FastBuildHasher>> =
        RefCell::new(HashMap::default());
    static PY_SYS_ARGV: RefCell<Vec<Value>> = RefCell::new(Vec::new());
    static PY_INIT_STATE: Cell<u8> = Cell::new(0); // 💡 0=未初期化 1=初期化中 2=完了
    // 💡 組み込み参照の直接写像キャッシュ（256件、キー内容照合つき）。
    // 💡 len()等は式の評価ごとに引かれる。登録し直しで世代を進める
    static PY_BUILTIN_CACHE: RefCell<BuiltinCache> = RefCell::new(BuiltinCache {
        generation: 0,
        entries: Box::new(std::array::from_fn(|_| None)),
    });
}

struct BuiltinCache {
    generation: u64,
    entries: Box<[Option<(Rc<str>, u64, Option<Value>)>; 256]>,
}

// 💡 初期化が済んでいなければ組み込み表とモジュール表を組み立てる
pub fn py_ensure_init() {
    let state = PY_INIT_STATE.with(|s| s.get());
    if state != 0 {
        return;
    }
    PY_INIT_STATE.with(|s| s.set(1));
    py_install_interrupt_handler();
    py_init_stdio();
    py_init_builtins_table();
    py_init_modules_table();
    PY_INIT_STATE.with(|s| s.set(2));
}

// 💡 モジュール値を引く（無ければ空のモジュールを作る。Go版pyModuleOf相当）
pub fn py_module_of(name: &str) -> Value {
    py_ensure_init();
    PY_MODULES.with(|modules| {
        let mut modules = modules.borrow_mut();
        if let Some(m) = modules.get(name) {
            return m.clone();
        }
        let module = Value::Module(Rc::new(RefCell::new(ModuleData {
            name: name.to_string(),
            attrs: HashMap::new(),
        })));
        modules.insert(name.to_string(), module.clone());
        module
    })
}

// 💡 登録済みモジュールだけを引く（無ければNone。初期化は走らせる）
pub fn py_module_lookup(name: &str) -> Option<Value> {
    py_ensure_init();
    PY_MODULES.with(|modules| modules.borrow().get(name).cloned())
}

// 💡 モジュールへ関数を登録する（Go版pyModFunc相当）
pub fn py_mod_func(
    attrs: &mut HashMap<String, Value>,
    name: &str,
    func: Rc<dyn Fn(&[Value], &Kwargs) -> Value>,
) {
    attrs.insert(name.to_string(), v_func(name, func));
}

// 💡 組み込み値を引く
pub fn py_builtin_lookup(name: &str) -> Option<Value> {
    let h = fast_hash_str(name);
    let index = (h ^ (h >> 16)) & 255;
    // 💡 キャッシュにある時点で初期化は済んでいる
    let cached = PY_BUILTIN_CACHE.with(|cache| {
        let cache = cache.borrow();
        match &cache.entries[index] {
            Some((held, generation, value))
                if *generation == cache.generation && &**held == name =>
            {
                Some(value.clone())
            }
            _ => None,
        }
    });
    if let Some(value) = cached {
        return value;
    }
    py_ensure_init();
    let value = PY_BUILTINS.with(|builtins| builtins.borrow().get(name).cloned());
    // 💡 初期化の途中（表が未完成）ではキャッシュへ入れない
    if PY_INIT_STATE.with(|state| state.get()) != 2 {
        return value;
    }
    PY_BUILTIN_CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        let generation = cache.generation;
        cache.entries[index] = Some((intern_str(name), generation, value.clone()));
    });
    value
}

// 💡 組み込み表の書き換えでキャッシュを無効化する
fn py_builtin_cache_invalidate() {
    PY_BUILTIN_CACHE.with(|cache| cache.borrow_mut().generation += 1);
}

// 💡 組み込み関数を登録する（初期化後に上書きもできる）
pub fn py_register_builtin(name: &str, func: Rc<dyn Fn(&[Value], &Kwargs) -> Value>) {
    py_ensure_init();
    PY_BUILTINS.with(|builtins| {
        builtins
            .borrow_mut()
            .insert(name.to_string(), v_func(name, func));
    });
    py_builtin_cache_invalidate();
}

// 💡 組み込み値を直接登録する
pub fn py_register_builtin_value(name: &str, value: Value) {
    py_ensure_init();
    PY_BUILTINS.with(|builtins| {
        builtins.borrow_mut().insert(name.to_string(), value);
    });
    py_builtin_cache_invalidate();
}

// 📌 sys.argv
// 💡 argvを設定し、sysモジュールのargvリストへも反映する
pub fn py_set_sys_argv(argv: Vec<String>) {
    let values: Vec<Value> = argv.into_iter().map(v_string).collect();
    PY_SYS_ARGV.with(|stored| *stored.borrow_mut() = values.clone());
    // 💡 sysモジュールが既にあれば同じリストの中身を差し替える
    let sys_module = PY_MODULES.with(|modules| modules.borrow().get("sys").cloned());
    if let Some(Value::Module(module)) = sys_module {
        let argv_value = module.borrow().attrs.get("argv").cloned();
        if let Some(Value::List(items)) = argv_value {
            *items.borrow_mut() = values;
        }
    }
}

// 💡 argvを取り出す
pub fn py_sys_argv() -> Vec<Value> {
    PY_SYS_ARGV.with(|stored| stored.borrow().clone())
}

// 📌 標準入出力
// 💡 実体は担当D（pathfile）のstdio値。ここでは初期化と取得を束ねる
pub fn py_init_stdio() {
    let _ = py_stdin_value();
    let _ = py_stdout_value();
    let _ = py_stderr_value();
}

// 💡 標準入力
pub fn py_stdin() -> Value {
    py_stdin_value()
}

// 💡 標準出力
pub fn py_stdout() -> Value {
    py_stdout_value()
}

// 💡 標準エラー出力
pub fn py_stderr() -> Value {
    py_stderr_value()
}

// 💡 標準出力を捕捉する（テスト用。以前のstdout値を返す）
pub fn py_capture_stdout() -> Value {
    let previous = py_stdout_value();
    py_set_stdio_for_test(None, Some(py_string_io("")), None);
    previous
}

// 💡 捕捉を終えて捕捉した文字列を返す
pub fn py_release_stdout(previous: Value) -> String {
    let current = py_stdout_value();
    let text = match &current {
        Value::File(file) => String::from_utf8_lossy(&file.borrow().mem_data).into_owned(),
        _ => String::new(),
    };
    py_set_stdio_for_test(None, Some(previous), None);
    text
}

// 💡 ファイル値へテキストを書く
pub fn py_file_write_text(file: &Value, text: &str) {
    match file {
        Value::File(data) => {
            file_write_text(&mut data.borrow_mut(), text);
        }
        _ => {
            py_call(
                &py_attr(file, "write"),
                &[v_string(text.to_string())],
                &Vec::new(),
            );
        }
    }
}

// 💡 ファイル値へバイト列を書く
pub fn py_file_write_bytes(file: &Value, data: &[u8]) {
    match file {
        Value::File(file_data) => {
            file_write_bytes(&mut file_data.borrow_mut(), data);
        }
        _ => {
            py_call(
                &py_attr(file, "write"),
                &[v_bytes(data.to_vec())],
                &Vec::new(),
            );
        }
    }
}

// 💡 ファイル値を流し切る
pub fn py_file_flush(file: &Value) {
    match file {
        Value::File(data) => file_flush(&mut data.borrow_mut()),
        _ => {
            py_call(&py_attr(file, "flush"), &[], &Vec::new());
        }
    }
}

// 💡 ファイル値から1行読む（EOFはNone）
pub fn py_file_read_line(file: &Value) -> Option<Value> {
    match file {
        Value::File(data) => file_read_line(&mut data.borrow_mut()),
        _ => {
            let line = py_call(&py_attr(file, "readline"), &[], &Vec::new());
            if py_truthy(&line) {
                Some(line)
            } else {
                None
            }
        }
    }
}

// 💡 ファイル値がバイナリモードか
pub fn py_file_is_binary(file: &Value) -> bool {
    match file {
        Value::File(data) => data.borrow().binary,
        _ => false,
    }
}

// 📌 Ctrl-Cの監視（PythonのKeyboardInterrupt相当）
// 💡 シグナルハンドラはフラグを立てるだけにし、確認はpy_interruptedで行う
static PY_INTERRUPT_FLAG: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

// 💡 Ctrl-Cが押されていたらtrueを返し、フラグを下ろす
pub fn py_interrupted() -> bool {
    PY_INTERRUPT_FLAG.swap(false, std::sync::atomic::Ordering::SeqCst)
}

// 💡 シグナルハンドラを仕掛ける（標準ライブラリのみのためOSのAPIを直接呼ぶ）
pub fn py_install_interrupt_handler() {
    #[cfg(unix)]
    {
        extern "C" fn on_sigint(_signum: i32) {
            PY_INTERRUPT_FLAG.store(true, std::sync::atomic::Ordering::SeqCst);
        }
        extern "C" {
            fn signal(signum: i32, handler: extern "C" fn(i32)) -> usize;
        }
        // 💡 SIGINT=2（POSIX共通）
        unsafe {
            signal(2, on_sigint);
        }
    }
    #[cfg(windows)]
    {
        extern "system" fn on_ctrl(_event: u32) -> i32 {
            PY_INTERRUPT_FLAG.store(true, std::sync::atomic::Ordering::SeqCst);
            1
        }
        extern "system" {
            fn SetConsoleCtrlHandler(handler: extern "system" fn(u32) -> i32, add: i32) -> i32;
        }
        unsafe {
            SetConsoleCtrlHandler(on_ctrl, 1);
        }
    }
}

// 📌 辞書・集合への挿入
// 💡 キー識別子はops側のpy_key_idを使う（Go版pyDictSet相当）
pub fn py_dict_insert(dict: &Value, key: &Value, value: Value) {
    if let Value::Dict(data) = dict {
        let mut data = data.borrow_mut();
        let done = with_key_id(key, |id| match data.vals.get_mut(id) {
            Some(slot) => {
                *slot = value.clone();
                true
            }
            None => false,
        });
        if !done {
            data.keys.push(key.clone());
            data.version += 1;
            data.vals.insert(py_key_id(key), value);
        }
    }
}

// 💡 集合へ要素を入れる（重複は無視）
pub fn py_set_insert(set: &Value, item: &Value) {
    if let Value::Set(data) = set {
        let mut data = data.borrow_mut();
        if !with_key_id(item, |id| data.set.contains(id)) {
            data.set.insert(py_key_id(item));
            data.items.push(item.clone());
        }
    }
}

// 📌 min / max
// 💡 Go版pyMinMax相当
pub fn py_min_max(args: &[Value], kwargs: &Kwargs, is_min: bool) -> Value {
    let items: Vec<Value> = if args.len() == 1 {
        py_iter_items(&args[0])
    } else {
        args.to_vec()
    };
    let key_fn = kw_get(kwargs, "key").cloned();
    if items.is_empty() {
        if let Some(default) = kw_get(kwargs, "default") {
            return default.clone();
        }
        let name = if is_min { "min" } else { "max" };
        py_raise(
            "ValueError",
            &format!("{}() arg is an empty sequence", name),
        );
    }
    let key_of = |item: &Value| -> Value {
        match &key_fn {
            Some(f) if !f.is_none() => py_call(f, std::slice::from_ref(item), &Vec::new()),
            _ => item.clone(),
        }
    };
    let mut best = items[0].clone();
    let mut best_key = key_of(&best);
    for item in &items[1..] {
        let key = key_of(item);
        let cmp = py_compare(&key, &best_key);
        if (is_min && cmp < 0) || (!is_min && cmp > 0) {
            best = item.clone();
            best_key = key;
        }
    }
    best
}

// 💡 id()用の識別子（参照型はアドレス、値型は内容由来）
pub fn py_identity_id(v: &Value) -> i64 {
    macro_rules! ptr_id {
        ($rc:expr) => {
            Rc::as_ptr($rc) as *const () as usize as i64
        };
    }
    match v {
        Value::None => 0,
        Value::Int(n) => ptr_id!(n),
        Value::Str(s) => Rc::as_ptr(s) as *const u8 as usize as i64,
        Value::Bytes(data) => Rc::as_ptr(data) as *const u8 as usize as i64,
        Value::ByteArray(data) => ptr_id!(data),
        Value::List(data) => ptr_id!(data),
        Value::Tuple(data) => ptr_id!(data),
        Value::Dict(data) => ptr_id!(data),
        Value::Set(data) => ptr_id!(data),
        Value::Range(data) => ptr_id!(data),
        Value::Slice(data) => ptr_id!(data),
        Value::Func(data) => ptr_id!(data),
        Value::Class(data) => ptr_id!(data),
        Value::Obj(data) => ptr_id!(data),
        Value::Type(name) => Rc::as_ptr(name) as *const u8 as usize as i64,
        Value::Module(data) => ptr_id!(data),
        Value::Super(data) => ptr_id!(data),
        Value::Iter(data) => Rc::as_ptr(data) as *const () as usize as i64,
        Value::Decimal(data) => ptr_id!(data),
        Value::DateTime(data) => ptr_id!(data),
        Value::Delta(data) => ptr_id!(data),
        Value::Path(s) => Rc::as_ptr(s) as *const u8 as usize as i64,
        Value::File(data) => ptr_id!(data),
        Value::Pattern(data) => ptr_id!(data),
        Value::Match(data) => ptr_id!(data),
        Value::NamedTuple(data) => ptr_id!(data),
        Value::DictView(data) => ptr_id!(data),
        Value::HashObj(data) => ptr_id!(data),
        Value::HmacObj(data) => ptr_id!(data),
        Value::CsvReader(data) => ptr_id!(data),
        Value::CsvWriter(data) => ptr_id!(data),
        Value::ArgParser(data) => ptr_id!(data),
        Value::Namespace(data) => ptr_id!(data),
        Value::Stat(data) => ptr_id!(data),
        Value::TimeTuple(data) => ptr_id!(data),
        Value::LocalContext(data) => ptr_id!(data),
        Value::SeqMatcher(data) => ptr_id!(data),
        // 💡 値型は内容から安定した識別子を作る
        _ => {
            let mut h: i64 = 1469598103934665603u64 as i64;
            for c in py_repr(v).chars() {
                h = (h ^ c as i64).wrapping_mul(1099511628211);
            }
            h
        }
    }
}

// 📌 組み込み表の組み立て
// 💡 Go版pybuiltin.goのinit相当。登録用ヘルパーは表へ直接入れる
fn builtin_insert(name: &str, value: Value) {
    PY_BUILTINS.with(|builtins| {
        builtins.borrow_mut().insert(name.to_string(), value);
    });
}

fn builtin_func<F>(name: &str, func: F)
where
    F: Fn(&[Value], &Kwargs) -> Value + 'static,
{
    builtin_insert(name, v_func(name, Rc::new(func)));
}

fn py_init_builtins_table() {
    // 💡 型
    for name in [
        "int",
        "float",
        "str",
        "bool",
        "list",
        "tuple",
        "dict",
        "set",
        "frozenset",
        "bytes",
        "bytearray",
        "range",
        "slice",
        "object",
        "type",
        "enumerate",
        "zip",
        "reversed",
    ] {
        builtin_insert(name, py_type_obj(name));
    }
    // 💡 例外クラス
    for name in py_exc_class_names() {
        builtin_insert(name, Value::Class(py_exc_class(name)));
    }
    builtin_insert("NotImplemented", Value::NotImplemented);
    builtin_insert("Ellipsis", Value::Ellipsis);
    builtin_insert("True", v_bool(true));
    builtin_insert("False", v_bool(false));
    builtin_insert("None", Value::None);

    builtin_func("len", |args, _kwargs| {
        v_int(py_len(arg(args, 0, "len")) as i64)
    });
    builtin_func("print", |args, kwargs| {
        let mut sep = " ".to_string();
        let mut end = "\n".to_string();
        let mut file: Option<Value> = None;
        let mut flush = false;
        if let Some(v) = kw_get(kwargs, "sep") {
            if !v.is_none() {
                sep = value_str(v, "print");
            }
        }
        if let Some(v) = kw_get(kwargs, "end") {
            if !v.is_none() {
                end = value_str(v, "print");
            }
        }
        if let Some(v) = kw_get(kwargs, "file") {
            if !v.is_none() {
                file = Some(v.clone());
            }
        }
        if let Some(v) = kw_get(kwargs, "flush") {
            flush = py_truthy(v);
        }
        let parts: Vec<String> = args.iter().map(py_str).collect();
        let text = parts.join(&sep) + &end;
        match &file {
            None => {
                let stdout = py_stdout();
                py_file_write_text(&stdout, &text);
                if flush {
                    py_file_flush(&stdout);
                }
            }
            Some(file) => {
                if py_file_is_binary(file) {
                    py_file_write_bytes(file, text.as_bytes());
                } else {
                    py_file_write_text(file, &text);
                }
                if flush {
                    py_file_flush(file);
                }
            }
        }
        Value::None
    });
    builtin_func("input", |args, _kwargs| {
        if !args.is_empty() {
            let stdout = py_stdout();
            py_file_write_text(&stdout, &py_str(&args[0]));
            py_file_flush(&stdout);
        }
        match py_file_read_line(&py_stdin()) {
            None => py_raise("EOFError", "EOF when reading a line"),
            Some(line) => {
                let text = py_str(&line);
                let text = text.strip_suffix('\n').unwrap_or(&text);
                let text = text.strip_suffix('\r').unwrap_or(text);
                v_string(text.to_string())
            }
        }
    });
    builtin_func("open", |args, kwargs| {
        let path = py_to_path_str(arg(args, 0, "open"));
        let mut mode = "r".to_string();
        let mut encoding = String::new();
        let mut errors = String::new();
        let mut newline: Option<Option<String>> = None;
        if args.len() > 1 {
            mode = value_str(&args[1], "open");
        }
        if let Some(v) = kw_get(kwargs, "mode") {
            mode = value_str(v, "open");
        }
        if let Some(v) = kw_get(kwargs, "encoding") {
            if !v.is_none() {
                encoding = value_str(v, "open");
            }
        }
        if let Some(v) = kw_get(kwargs, "errors") {
            if !v.is_none() {
                errors = value_str(v, "open");
            }
        }
        if let Some(v) = kw_get(kwargs, "newline") {
            newline = Some(if v.is_none() {
                None
            } else {
                Some(value_str(v, "open"))
            });
        }
        py_open_file(
            &path,
            &mode,
            &encoding,
            &errors,
            newline.map(|n| n.unwrap_or_default()),
        )
    });
    builtin_func("isinstance", |args, _kwargs| {
        v_bool(py_is_instance(
            arg(args, 0, "isinstance"),
            arg(args, 1, "isinstance"),
        ))
    });
    builtin_func("issubclass", |args, _kwargs| {
        // 💡 Go版はクラス同士だけを判定し、それ以外はFalse
        match (arg(args, 0, "issubclass"), arg(args, 1, "issubclass")) {
            (Value::Class(c), Value::Class(base)) => v_bool(py_class_is_sub(c, base)),
            _ => v_bool(false),
        }
    });
    builtin_func("repr", |args, _kwargs| {
        v_string(py_repr(arg(args, 0, "repr")))
    });
    builtin_func("ascii", |args, _kwargs| {
        v_string(py_ascii_repr(arg(args, 0, "ascii")))
    });
    builtin_func("format", |args, _kwargs| {
        let spec = if args.len() > 1 {
            value_str(&args[1], "format")
        } else {
            String::new()
        };
        v_string(py_format_value(arg(args, 0, "format"), &spec))
    });
    builtin_func("abs", |args, _kwargs| {
        let value = arg(args, 0, "abs");
        match value {
            Value::Int(n) => v_int_big(n.abs()),
            Value::Float(f) => v_float(f.abs()),
            Value::Bool(b) => v_int(if *b { 1 } else { 0 }),
            Value::Decimal(d) => {
                let mut copy = (**d).clone();
                copy.neg = false;
                decimal_value(copy)
            }
            Value::Delta(d) => delta_value(d.micros.abs()),
            _ => py_raise(
                "TypeError",
                &format!("bad operand type for abs(): '{}'", py_type_name(value)),
            ),
        }
    });
    builtin_func("round", |args, _kwargs| {
        // 💡 Pythonのroundは最近接偶数丸め
        let value = arg(args, 0, "round");
        if args.len() == 1 || args[1].is_none() {
            return match value {
                Value::Int(n) => v_int_big((**n).clone()),
                Value::Float(f) => v_int(f.round_ties_even() as i64),
                Value::Decimal(d) => {
                    let target = DecimalData {
                        exp: 0,
                        ..DecimalData::zero()
                    };
                    let quantized = decimal_quantize(d, &target, "ROUND_HALF_EVEN");
                    v_int_big(py_decimal_to_int(&quantized))
                }
                _ => py_raise(
                    "TypeError",
                    &format!(
                        "type {} doesn't define __round__ method",
                        py_type_name(value)
                    ),
                ),
            };
        }
        let digits = py_to_int64(&args[1]) as i32;
        match value {
            Value::Int(n) => {
                if digits >= 0 {
                    return v_int_big((**n).clone());
                }
                let decimal = py_decimal_from_int(n);
                let target = DecimalData {
                    coeff: BigInt::from_i64(1),
                    exp: -(digits as i64),
                    ..DecimalData::zero()
                };
                let quantized = decimal_quantize(&decimal, &target, "ROUND_HALF_EVEN");
                v_int_big(py_decimal_to_int(&quantized))
            }
            Value::Float(f) => {
                // 💡 floatの正確な値から十進丸めする
                let decimal = py_decimal_from_float(*f);
                let target = DecimalData {
                    coeff: BigInt::from_i64(1),
                    exp: -(digits as i64),
                    ..DecimalData::zero()
                };
                let quantized = decimal_quantize(&decimal, &target, "ROUND_HALF_EVEN");
                v_float(decimal_to_f64(&quantized))
            }
            Value::Decimal(d) => {
                let target = DecimalData {
                    coeff: BigInt::from_i64(1),
                    exp: -(digits as i64),
                    ..DecimalData::zero()
                };
                decimal_value(decimal_quantize(d, &target, "ROUND_HALF_EVEN"))
            }
            _ => py_raise(
                "TypeError",
                &format!(
                    "type {} doesn't define __round__ method",
                    py_type_name(value)
                ),
            ),
        }
    });
    builtin_func("divmod", |args, _kwargs| {
        let (a, b) = (arg(args, 0, "divmod"), arg(args, 1, "divmod"));
        if py_is_int(a) && py_is_int(b) {
            let (x, y) = (py_to_big(a), py_to_big(b));
            if y.is_zero() {
                py_raise("ZeroDivisionError", "integer division or modulo by zero");
            }
            let (q, r) = x.floor_divmod(&y);
            return v_tuple(vec![v_int_big(q), v_int_big(r)]);
        }
        let (x, y) = (py_to_float(a), py_to_float(b));
        if y == 0.0 {
            py_raise("ZeroDivisionError", "float divmod()");
        }
        let q = (x / y).floor();
        let mut r = x % y;
        if r != 0.0 && (r < 0.0) != (y < 0.0) {
            r += y;
        }
        v_tuple(vec![v_float(q), v_float(r)])
    });
    builtin_func("pow", |args, _kwargs| {
        if args.len() == 3 {
            // 💡 剰余付き累乗
            let base = py_to_big(&args[0]);
            let exp = py_to_big(&args[1]);
            let modulus = py_to_big(&args[2]);
            if modulus.is_zero() {
                py_raise("ValueError", "pow() 3rd argument cannot be 0");
            }
            return v_int_big(py_pow_mod(&base, &exp, &modulus));
        }
        py_bin_op("**", arg(args, 0, "pow"), arg(args, 1, "pow"))
    });
    builtin_func("min", |args, kwargs| py_min_max(args, kwargs, true));
    builtin_func("max", |args, kwargs| py_min_max(args, kwargs, false));
    builtin_func("sum", |args, _kwargs| {
        let mut result = if args.len() > 1 {
            args[1].clone()
        } else {
            v_int(0)
        };
        for item in py_iter_items(arg(args, 0, "sum")) {
            if matches!(item, Value::Str(_)) {
                py_raise(
                    "TypeError",
                    "sum() can't sum strings [use ''.join(seq) instead]",
                );
            }
            result = py_bin_op("+", &result, &item);
        }
        result
    });
    builtin_func("sorted", |args, kwargs| {
        let mut items = py_iter_items(arg(args, 0, "sorted"));
        py_sort_items(&mut items, kwargs);
        v_list(items)
    });
    builtin_func("any", |args, _kwargs| {
        let iter = py_iterate(arg(args, 0, "any"));
        while let Some(item) = py_iter_next(&iter) {
            if py_truthy(&item) {
                return v_bool(true);
            }
        }
        v_bool(false)
    });
    builtin_func("all", |args, _kwargs| {
        let iter = py_iterate(arg(args, 0, "all"));
        while let Some(item) = py_iter_next(&iter) {
            if !py_truthy(&item) {
                return v_bool(false);
            }
        }
        v_bool(true)
    });
    builtin_func("ord", |args, _kwargs| match arg(args, 0, "ord") {
        Value::Str(s) => {
            let runes: Vec<char> = s.chars().collect();
            if runes.len() != 1 {
                py_raise(
                    "TypeError",
                    &format!(
                        "ord() expected a character, but string of length {} found",
                        runes.len()
                    ),
                );
            }
            v_int(runes[0] as i64)
        }
        Value::Bytes(data) => {
            if data.len() != 1 {
                py_raise("TypeError", "ord() expected a character");
            }
            v_int(data[0] as i64)
        }
        _ => py_raise("TypeError", "ord() expected string of length 1"),
    });
    builtin_func("chr", |args, _kwargs| {
        let n = py_to_int64(arg(args, 0, "chr"));
        if !(0..=0x10FFFF).contains(&n) {
            py_raise("ValueError", "chr() arg not in range(0x110000)");
        }
        match char::from_u32(n as u32) {
            Some(c) => v_string(c.to_string()),
            // 💡 サロゲートはPythonでは許されるがRustのcharでは表せない
            None => v_string("\u{fffd}".to_string()),
        }
    });
    builtin_func("id", |args, _kwargs| {
        v_int(py_identity_id(arg(args, 0, "id")))
    });
    builtin_func("hash", |args, _kwargs| {
        v_int(py_hash_value(arg(args, 0, "hash")))
    });
    builtin_func("getattr", |args, _kwargs| {
        let name = arg_str(args, 1, "getattr");
        if args.len() > 2 && !py_has_attr(&args[0], &name) {
            return args[2].clone();
        }
        py_attr(&args[0], &name)
    });
    builtin_func("setattr", |args, _kwargs| {
        let name = arg_str(args, 1, "setattr");
        py_set_attr(&args[0], &name, arg(args, 2, "setattr").clone());
        Value::None
    });
    builtin_func("hasattr", |args, _kwargs| {
        let name = arg_str(args, 1, "hasattr");
        v_bool(py_has_attr(arg(args, 0, "hasattr"), &name))
    });
    builtin_func("delattr", |args, _kwargs| {
        let name = arg_str(args, 1, "delattr");
        py_del_attr(&args[0], &name);
        Value::None
    });
    builtin_func("callable", |args, _kwargs| match arg(args, 0, "callable") {
        Value::Func(_) | Value::Class(_) | Value::Type(_) => v_bool(true),
        Value::Obj(_) => v_bool(py_has_attr(&args[0], "__call__")),
        _ => v_bool(false),
    });
    builtin_func("iter", |args, _kwargs| {
        if args.len() == 2 {
            // 💡 番兵付きiter
            let func = args[0].clone();
            let sentinel = args[1].clone();
            return Value::Iter(Rc::new(RefCell::new(move || {
                let value = py_call(&func, &[], &Vec::new());
                if py_eq(&value, &sentinel) {
                    None
                } else {
                    Some(value)
                }
            })));
        }
        py_iterate(arg(args, 0, "iter"))
    });
    builtin_func("next", |args, _kwargs| {
        let iter = py_iterate(arg(args, 0, "next"));
        match py_iter_next(&iter) {
            Some(value) => value,
            None => {
                if args.len() > 1 {
                    args[1].clone()
                } else {
                    py_raise("StopIteration", "")
                }
            }
        }
    });
    builtin_func("vars", |args, _kwargs| match arg(args, 0, "vars") {
        Value::Obj(obj) => {
            let dict = v_dict();
            let fields: Vec<(String, Value)> = obj
                .borrow()
                .fields
                .iter()
                .map(|(k, v)| (k.clone(), v.clone()))
                .collect();
            for (k, v) in fields {
                py_dict_insert(&dict, &v_string(k), v);
            }
            dict
        }
        _ => py_raise("TypeError", "vars() argument must have __dict__"),
    });
    builtin_func("dir", |_args, _kwargs| v_list(Vec::new()));
    builtin_func("globals", |_args, _kwargs| v_dict());
    builtin_func("locals", |_args, _kwargs| v_dict());
}

// 💡 剰余付き累乗（負の指数は逆元を使う。Go版powの3引数相当）
pub fn py_pow_mod(base: &BigInt, exp: &BigInt, modulus: &BigInt) -> BigInt {
    let floor_mod = |x: &BigInt| -> BigInt {
        let (_, rem) = x.floor_divmod(modulus);
        rem
    };
    let (base, exp) = if exp.signum() < 0 {
        match py_mod_inverse(&floor_mod(base), modulus) {
            Some(inverse) => (inverse, exp.neg()),
            None => py_raise("ValueError", "base is not invertible for the given modulus"),
        }
    } else {
        (floor_mod(base), exp.clone())
    };
    let mut result = floor_mod(&BigInt::from_i64(1));
    let mut base = base;
    let mut exp = exp;
    while exp.signum() > 0 {
        if exp.mag.first().map(|d| d & 1).unwrap_or(0) == 1 {
            result = floor_mod(&result.mul(&base));
        }
        exp = exp.shr_bits(1);
        if exp.signum() > 0 {
            base = floor_mod(&base.mul(&base));
        }
    }
    result
}

// 💡 法に対する逆元（拡張ユークリッド法。無ければNone）
pub fn py_mod_inverse(a: &BigInt, modulus: &BigInt) -> Option<BigInt> {
    let (mut old_r, mut r) = (a.clone(), modulus.abs());
    let (mut old_s, mut s) = (BigInt::from_i64(1), BigInt::zero());
    while !r.is_zero() {
        let (q, rem) = old_r.divmod_trunc(&r);
        let next_s = old_s.sub(&q.mul(&s));
        old_r = r;
        r = rem;
        old_s = s;
        s = next_s;
    }
    if old_r != BigInt::from_i64(1) {
        return None;
    }
    let (_, rem) = old_s.floor_divmod(modulus);
    Some(rem)
}

// 📌 モジュール表の組み立て
// 💡 Go版pystd.goのinit相当。データ系は担当Dの登録ヘルパーへ委譲する
fn init_module(name: &str, register: fn(&mut HashMap<String, Value>)) {
    let module = py_module_of(name);
    if let Value::Module(data) = module {
        let mut data = data.borrow_mut();
        register(&mut data.attrs);
    }
}

fn py_init_modules_table() {
    init_module("math", py_register_math_module);
    init_module("datetime", py_register_datetime_module);
    init_module("os", py_register_os_module);
    // 💡 os.pathはosモジュールのpath属性と同一のモジュールにする
    let os_path = match py_module_of("os") {
        Value::Module(data) => data.borrow().attrs.get("path").cloned(),
        _ => None,
    };
    match os_path {
        Some(module) => {
            PY_MODULES.with(|modules| {
                modules.borrow_mut().insert("os.path".to_string(), module);
            });
        }
        None => init_module("os.path", py_register_os_path_module),
    }
    py_init_sys_module();
    init_module("re", py_register_re_module);
    init_module("json", py_register_json_module);
    init_module("csv", py_register_csv_module);
    init_module("tomllib", py_register_toml_module);
    init_module("base64", py_register_base64_module);
    init_module("binascii", py_register_binascii_module);
    init_module("hashlib", py_register_hashlib_module);
    init_module("hmac", py_register_hmac_module);
    init_module("zlib", py_register_zlib_module);
    py_init_misc_modules();
    init_module("argparse", crate::argparse::py_register_argparse_module);
}

// 💡 モジュール属性へ関数を入れる短縮形
fn mod_func<F>(attrs: &mut HashMap<String, Value>, name: &str, func: F)
where
    F: Fn(&[Value], &Kwargs) -> Value + 'static,
{
    attrs.insert(name.to_string(), v_func(name, Rc::new(func)));
}

// 📌 sysモジュール
fn py_init_sys_module() {
    py_init_stdio();
    let module = py_module_of("sys");
    let Value::Module(data) = module else { return };
    let mut attrs = data.borrow_mut().attrs.clone();
    attrs.insert("stdin".to_string(), py_stdin());
    attrs.insert("stdout".to_string(), py_stdout());
    attrs.insert("stderr".to_string(), py_stderr());
    attrs.insert("argv".to_string(), v_list(py_sys_argv()));
    // 💡 版数はPython 3.12.0相当の固定値（asl自身の版数は
    // 💡 importlib.metadata.version側で、そちらは変えない）
    // 💡 Python版のversionはビルド日時・コンパイラ付きのため
    // 💡 先頭の版数部分のみ合わせる
    attrs.insert("version".to_string(), v_str("3.12.0"));
    attrs.insert(
        "version_info".to_string(),
        Value::NamedTuple(Rc::new(NamedTupleData {
            type_name: "sys.version_info".to_string(),
            names: ["major", "minor", "micro", "releaselevel", "serial"]
                .iter()
                .map(|name| name.to_string())
                .collect(),
            items: vec![
                v_int(3),
                v_int(12),
                v_int(0),
                v_str("final"),
                v_int(0),
            ],
        })),
    );
    attrs.insert("hexversion".to_string(), v_int(0x030c_00f0));
    attrs.insert("api_version".to_string(), v_int(1013));
    // 💡 Python版sys.platformの表記へ寄せる
    // 💡 （Windowsはwin32、macOSはdarwin。配布対象はこの3種とlinux）
    let platform = match std::env::consts::OS {
        "windows" => "win32",
        "macos" | "ios" => "darwin",
        "android" => "linux",
        "solaris" | "illumos" => "sunos5",
        other => other,
    };
    attrs.insert("platform".to_string(), v_string(platform.to_string()));
    attrs.insert(
        "byteorder".to_string(),
        v_str(if cfg!(target_endian = "little") {
            "little"
        } else {
            "big"
        }),
    );
    attrs.insert("maxsize".to_string(), v_int(isize::MAX as i64));
    // 💡 実行ファイル自身のパス（Python版のインタプリタパス相当）
    let executable = std::env::current_exe()
        .map(|path| path.to_string_lossy().into_owned())
        .unwrap_or_default();
    attrs.insert("executable".to_string(), v_string(executable));
    mod_func(&mut attrs, "exit", |args, _kwargs| {
        let code = if args.is_empty() {
            Value::None
        } else {
            args[0].clone()
        };
        py_raise_system_exit(code)
    });
    mod_func(&mut attrs, "getrecursionlimit", |_args, _kwargs| {
        v_int(1000)
    });
    mod_func(&mut attrs, "getdefaultencoding", |_args, _kwargs| {
        v_str("utf-8")
    });
    mod_func(&mut attrs, "getfilesystemencoding", |_args, _kwargs| {
        v_str("utf-8")
    });
    data.borrow_mut().attrs = attrs;
}

// 💡 SystemExit例外を投げる（codeフィールド付き）
pub fn py_raise_system_exit(code: Value) -> ! {
    let exc = py_new_exc(&py_exc_class("SystemExit"), std::slice::from_ref(&code));
    if let Value::Obj(obj) = &exc {
        obj.borrow_mut().fields.insert("code".to_string(), code);
    }
    py_raise_value(exc)
}

// 📌 その他のモジュール（html/io/secrets/time/urllib.parse/difflib等）
// 💡 unicodedata/decimal/pathlibは担当Dへ委譲する
fn py_init_misc_modules() {
    // 💡 html（担当D）
    init_module("html", py_register_html_module);

    // 💡 io（担当D）
    init_module("io", py_register_io_module);

    // 💡 secrets（担当D）
    init_module("secrets", py_register_secrets_module);

    // 💡 time（担当D）
    init_module("time", py_register_time_module);

    // 💡 unicodedata（担当D）
    init_module("unicodedata", py_register_unicodedata_module);

    // 💡 urllib.parse（担当D）
    init_module("urllib.parse", py_register_urllib_parse_module);

    // 💡 decimal / pathlib（担当D）
    init_module("decimal", py_register_decimal_module);
    init_module("pathlib", py_register_pathlib_module);

    // 💡 difflib（担当D）
    init_module("difflib", py_register_difflib_module);
    init_module("random", py_register_random_module);

    // 💡 型注釈用モジュール（実体は使われない）
    for name in ["collections.abc", "typing", "dataclasses", "enum"] {
        py_module_of(name);
    }

    // 💡 importlib.metadata（版数は単体実行系の版を返す）
    let module = py_module_of("importlib.metadata");
    if let Value::Module(data) = module {
        let mut attrs = data.borrow_mut().attrs.clone();
        let error_class = match py_builtin_lookup("PackageNotFoundError") {
            Some(class) => class,
            None => Value::Class(py_define_exc("PackageNotFoundError", "ModuleNotFoundError")),
        };
        attrs.insert("PackageNotFoundError".to_string(), error_class);
        mod_func(&mut attrs, "version", |_args, _kwargs| v_str(PY_VERSION));
        data.borrow_mut().attrs = attrs;
    }
}

// 💡 現在時刻（Unix秒）
pub fn py_unix_time() -> f64 {
    match std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
        Ok(duration) => duration.as_secs_f64(),
        Err(e) => -e.duration().as_secs_f64(),
    }
}

// 📌 補助関数（Go版pyhelpers2.go相当）
// 💡 Decimalを切り捨てて整数にする
pub fn py_decimal_to_int(d: &crate::decimal::DecimalData) -> BigInt {
    if d.inf || d.nan {
        py_raise("OverflowError", "cannot convert Infinity to integer");
    }
    let mut n = d.coeff.clone();
    if d.exp >= 0 {
        n = n.mul(&py_pow10(d.exp as i32));
    } else {
        let (q, _) = n.divmod_trunc(&py_pow10((-d.exp) as i32));
        n = q;
    }
    if d.neg {
        n = n.neg();
    }
    n
}

// 💡 文字列の前方一致位置（findの補助。文字単位、無ければ-1）
pub fn py_str_index(s: &str, sub: &str, start: usize) -> i64 {
    let runes: Vec<char> = s.chars().collect();
    let sub_runes: Vec<char> = sub.chars().collect();
    if sub_runes.is_empty() {
        return start.min(runes.len()) as i64;
    }
    let mut i = start;
    while i + sub_runes.len() <= runes.len() {
        if runes[i..i + sub_runes.len()] == sub_runes[..] {
            return i as i64;
        }
        i += 1;
    }
    -1
}

// 💡 10の累乗
pub fn py_pow10(n: i32) -> BigInt {
    if n <= 0 {
        return BigInt::from_i64(1);
    }
    BigInt::from_i64(10).pow_big(&BigInt::from_i64(n as i64))
}

// 💡 next()相当（イテレータ値から次を取り出す）
pub fn py_next(iter: &Value) -> Value {
    match py_iter_next(iter) {
        Some(value) => value,
        None => py_raise("StopIteration", ""),
    }
}

// 💡 csv.readerの次行（行の読み取りは担当Dのcsv_read_rowへ委譲）
pub fn py_csv_next(reader: &Value) -> Value {
    let row = match reader {
        Value::CsvReader(data) => csv_read_row(&mut data.borrow_mut()),
        _ => None,
    };
    match row {
        Some(row) => v_list(row.into_iter().map(v_string).collect()),
        None => py_raise("StopIteration", ""),
    }
}
