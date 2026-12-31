// 📌 属性アクセスと各型のメソッド
use crate::*;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

// 📌 組み込み型のメソッド一覧（hasattr・getattrの正確さのため）
pub const PY_STR_METHODS: &[&str] = &[
    "capitalize",
    "casefold",
    "center",
    "count",
    "encode",
    "endswith",
    "expandtabs",
    "find",
    "format",
    "format_map",
    "index",
    "join",
    "ljust",
    "lower",
    "lstrip",
    "partition",
    "removeprefix",
    "removesuffix",
    "replace",
    "rfind",
    "rindex",
    "rjust",
    "rpartition",
    "rsplit",
    "rstrip",
    "split",
    "splitlines",
    "startswith",
    "strip",
    "swapcase",
    "title",
    "upper",
    "zfill",
    "isalnum",
    "isalpha",
    "isascii",
    "isdecimal",
    "isdigit",
    "isidentifier",
    "islower",
    "isnumeric",
    "isprintable",
    "isspace",
    "istitle",
    "isupper",
];
pub const PY_LIST_METHODS: &[&str] = &[
    "append", "clear", "copy", "count", "extend", "index", "insert", "pop", "remove", "reverse",
    "sort",
];
pub const PY_TUPLE_METHODS: &[&str] = &["count", "index"];
pub const PY_DICT_METHODS: &[&str] = &[
    "clear",
    "copy",
    "fromkeys",
    "get",
    "items",
    "keys",
    "pop",
    "popitem",
    "setdefault",
    "update",
    "values",
];
pub const PY_SET_METHODS: &[&str] = &[
    "add",
    "clear",
    "copy",
    "difference",
    "difference_update",
    "discard",
    "intersection",
    "intersection_update",
    "isdisjoint",
    "issubset",
    "issuperset",
    "pop",
    "remove",
    "symmetric_difference",
    "symmetric_difference_update",
    "union",
    "update",
];
pub const PY_BYTES_METHODS: &[&str] = &[
    "capitalize",
    "center",
    "count",
    "decode",
    "endswith",
    "find",
    "fromhex",
    "hex",
    "index",
    "join",
    "ljust",
    "lower",
    "lstrip",
    "partition",
    "removeprefix",
    "removesuffix",
    "replace",
    "rfind",
    "rindex",
    "rjust",
    "rpartition",
    "rsplit",
    "rstrip",
    "split",
    "splitlines",
    "startswith",
    "strip",
    "title",
    "upper",
    "zfill",
    "isalnum",
    "isalpha",
    "isascii",
    "isdigit",
    "islower",
    "isspace",
    "istitle",
    "isupper",
];
pub const PY_BYTE_ARRAY_METHODS: &[&str] = &[
    "append", "clear", "copy", "extend", "insert", "pop", "remove", "reverse",
];

// 💡 PY_STR_METHODSの所属判定（線形探索ではなくmatchで引く）
#[inline]
fn is_str_method(name: &str) -> bool {
    matches!(
        name,
        "capitalize"
            | "casefold"
            | "center"
            | "count"
            | "encode"
            | "endswith"
            | "expandtabs"
            | "find"
            | "format"
            | "format_map"
            | "index"
            | "join"
            | "ljust"
            | "lower"
            | "lstrip"
            | "partition"
            | "removeprefix"
            | "removesuffix"
            | "replace"
            | "rfind"
            | "rindex"
            | "rjust"
            | "rpartition"
            | "rsplit"
            | "rstrip"
            | "split"
            | "splitlines"
            | "startswith"
            | "strip"
            | "swapcase"
            | "title"
            | "upper"
            | "zfill"
            | "isalnum"
            | "isalpha"
            | "isascii"
            | "isdecimal"
            | "isdigit"
            | "isidentifier"
            | "islower"
            | "isnumeric"
            | "isprintable"
            | "isspace"
            | "istitle"
            | "isupper"
    )
}

// 💡 PY_LIST_METHODSの所属判定（線形探索ではなくmatchで引く）
#[inline]
fn is_list_method(name: &str) -> bool {
    matches!(
        name,
        "append"
            | "clear"
            | "copy"
            | "count"
            | "extend"
            | "index"
            | "insert"
            | "pop"
            | "remove"
            | "reverse"
            | "sort"
    )
}

// 💡 PY_TUPLE_METHODSの所属判定（線形探索ではなくmatchで引く）
#[inline]
fn is_tuple_method(name: &str) -> bool {
    matches!(name, "count" | "index")
}

// 💡 PY_DICT_METHODSの所属判定（線形探索ではなくmatchで引く）
#[inline]
fn is_dict_method(name: &str) -> bool {
    matches!(
        name,
        "clear"
            | "copy"
            | "fromkeys"
            | "get"
            | "items"
            | "keys"
            | "pop"
            | "popitem"
            | "setdefault"
            | "update"
            | "values"
    )
}

// 💡 PY_SET_METHODSの所属判定（線形探索ではなくmatchで引く）
#[inline]
fn is_set_method(name: &str) -> bool {
    matches!(
        name,
        "add"
            | "clear"
            | "copy"
            | "difference"
            | "difference_update"
            | "discard"
            | "intersection"
            | "intersection_update"
            | "isdisjoint"
            | "issubset"
            | "issuperset"
            | "pop"
            | "remove"
            | "symmetric_difference"
            | "symmetric_difference_update"
            | "union"
            | "update"
    )
}

// 💡 PY_BYTES_METHODSの所属判定（線形探索ではなくmatchで引く）
#[inline]
fn is_bytes_method(name: &str) -> bool {
    matches!(
        name,
        "capitalize"
            | "center"
            | "count"
            | "decode"
            | "endswith"
            | "find"
            | "fromhex"
            | "hex"
            | "index"
            | "join"
            | "ljust"
            | "lower"
            | "lstrip"
            | "partition"
            | "removeprefix"
            | "removesuffix"
            | "replace"
            | "rfind"
            | "rindex"
            | "rjust"
            | "rpartition"
            | "rsplit"
            | "rstrip"
            | "split"
            | "splitlines"
            | "startswith"
            | "strip"
            | "title"
            | "upper"
            | "zfill"
            | "isalnum"
            | "isalpha"
            | "isascii"
            | "isdigit"
            | "islower"
            | "isspace"
            | "istitle"
            | "isupper"
    )
}

// 💡 PY_BYTE_ARRAY_METHODSの所属判定（線形探索ではなくmatchで引く）
#[inline]
fn is_byte_array_method(name: &str) -> bool {
    matches!(
        name,
        "append" | "clear" | "copy" | "extend" | "insert" | "pop" | "remove" | "reverse"
    )
}

// 💡 文字列述語メソッドかどうか
#[inline]
fn is_str_predicate(name: &str) -> bool {
    matches!(
        name,
        "isalpha"
            | "isdigit"
            | "isdecimal"
            | "isnumeric"
            | "isalnum"
            | "isspace"
            | "islower"
            | "isupper"
            | "istitle"
            | "isidentifier"
            | "isprintable"
            | "isascii"
    )
}

// 💡 文字列述語（1文字は範囲表を直接引き、それ以外は従来経路）
fn py_str_predicate_fast(s: &str, name: &str) -> bool {
    let mut chars = s.chars();
    if let (Some(c), None) = (chars.next(), chars.next()) {
        return match name {
            "isalpha" => py_is_alpha_rune(c),
            "isdigit" => py_is_digit_rune(c),
            "isdecimal" => py_is_decimal_rune(c),
            "isalnum" => py_is_alnum_rune(c),
            "isspace" => py_is_space_rune(c),
            "islower" => py_is_cased_rune(c) && py_is_lower_rune(c),
            "isupper" => py_is_cased_rune(c) && py_is_upper_rune(c),
            "isascii" => (c as u32) <= 127,
            _ => py_str_predicate(s, name),
        };
    }
    py_str_predicate(s, name)
}

// 💡 辞書ビューの要素列
pub fn py_dict_view_items(v: &DictViewData) -> Vec<Value> {
    let mut out: Vec<Value> = Vec::new();
    let d = v.dict.borrow();
    for k in &d.keys {
        match v.kind {
            "keys" => out.push(k.clone()),
            "values" => {
                if let Some(val) = with_key_id(k, |id| d.vals.get(id).cloned()) {
                    out.push(val);
                }
            }
            "items" => {
                if let Some(val) = with_key_id(k, |id| d.vals.get(id).cloned()) {
                    out.push(v_tuple(vec![k.clone(), val]));
                }
            }
            _ => {}
        }
    }
    out
}

// 💡 束縛済みメソッドを関数値にする
pub fn py_bound_method<F>(name: &str, f: F) -> Value
where
    F: Fn(&[Value], &Kwargs) -> Value + 'static,
{
    Value::Func(Rc::new(FuncData {
        name: intern_str(name),
        func: Rc::new(f),
    }))
}

// 💡 属性が無いときの例外
pub fn py_attr_error(obj: &Value, name: &str) -> ! {
    py_raise(
        "AttributeError",
        &format!("'{}' object has no attribute '{}'", py_type_name(obj), name),
    )
}

// 💡 KeyErrorをキー付きで投げる
pub fn py_raise_key_error(key: &Value) -> ! {
    let e = py_exc("KeyError", "");
    if let Value::Obj(o) = &e {
        let mut oo = o.borrow_mut();
        oo.fields
            .insert("args".to_string(), v_tuple(vec![key.clone()]));
        oo.fields
            .insert("__str__".to_string(), v_string(py_repr(key)));
    }
    py_raise_value(e)
}

// 📌 属性取得
pub fn py_attr(obj: &Value, name: &str) -> Value {
    match obj {
        Value::Obj(x) => {
            let class = {
                let xx = x.borrow();
                if let Some(v) = xx.fields.get(name) {
                    return v.clone();
                }
                xx.class.clone()
            };
            if let Some(m) = py_find_method(&class, name) {
                return match m.kind {
                    "static" => {
                        py_bound_method(name, move |args, kwargs| (m.func)(v_none(), args, kwargs))
                    }
                    "class" => {
                        let cls = class.clone();
                        py_bound_method(name, move |args, kwargs| {
                            (m.func)(Value::Class(cls.clone()), args, kwargs)
                        })
                    }
                    _ => {
                        let self_value = obj.clone();
                        py_bound_method(name, move |args, kwargs| {
                            (m.func)(self_value.clone(), args, kwargs)
                        })
                    }
                };
            }
            if let Some(v) = py_find_class_var(&class, name) {
                return v;
            }
            if let Some(v) = subparsers_attr(x, name) {
                return v;
            }
            if let Some(v) = mutex_group_attr(x, name) {
                return v;
            }
            // 💡 例外の属性
            if py_is_exc(obj) {
                match name {
                    "args" => return v_tuple(vec![]),
                    "errno" | "strerror" | "filename" | "filename2" => return v_none(),
                    _ => {}
                }
            }
            if name == "__class__" {
                return Value::Class(class);
            }
            if name == "__dict__" {
                let d = Value::Dict(Rc::new(RefCell::new(DictData {
                    keys: Vec::new(),
                    vals: HashMap::new(),
                    version: 0,
                })));
                if let Value::Dict(dd) = &d {
                    let fields: Vec<(String, Value)> = x
                        .borrow()
                        .fields
                        .iter()
                        .map(|(k, v)| (k.clone(), v.clone()))
                        .collect();
                    let mut ddb = dd.borrow_mut();
                    for (k, v) in fields {
                        py_dict_set_data(&mut ddb, v_string(k), v);
                    }
                }
                return d;
            }
            py_attr_error(obj, name)
        }
        Value::Class(x) => {
            if let Some(m) = py_find_method(x, name) {
                let name_owned = intern_str(name);
                return match m.kind {
                    "static" => {
                        py_bound_method(name, move |args, kwargs| (m.func)(v_none(), args, kwargs))
                    }
                    "class" => {
                        let cls = x.clone();
                        py_bound_method(name, move |args, kwargs| {
                            (m.func)(Value::Class(cls.clone()), args, kwargs)
                        })
                    }
                    _ => {
                        // 💡 クラス経由の通常メソッドは関数として返す
                        py_bound_method(name, move |args, kwargs| {
                            if args.is_empty() {
                                py_raise(
                                    "TypeError",
                                    &format!("{}() missing self argument", name_owned),
                                );
                            }
                            (m.func)(args[0].clone(), &args[1..], kwargs)
                        })
                    }
                };
            }
            if let Some(v) = py_find_class_var(x, name) {
                return v;
            }
            if name == "__name__" {
                return Value::Str(intern_str(&x.name));
            }
            py_attr_error(obj, name)
        }
        Value::Super(x) => {
            // 💡 親クラスから探す
            for base in &x.class.bases {
                if let Some(m) = py_find_method(base, name) {
                    let self_value = x.self_value.clone();
                    return py_bound_method(name, move |args, kwargs| {
                        (m.func)(self_value.clone(), args, kwargs)
                    });
                }
                if let Some(v) = py_find_class_var(base, name) {
                    return v;
                }
            }
            // 💡 Exception.__init__等は基底の組み込みとして扱う
            if name == "__init__" {
                let self_value = x.self_value.clone();
                return py_bound_method(name, move |args, _kwargs| {
                    if let Value::Obj(o) = &self_value {
                        o.borrow_mut()
                            .fields
                            .insert("args".to_string(), v_tuple(args.to_vec()));
                    }
                    v_none()
                });
            }
            py_attr_error(obj, name)
        }
        Value::Module(x) => {
            {
                let xx = x.borrow();
                if let Some(v) = xx.attrs.get(name) {
                    return v.clone();
                }
                if xx.name == "environ" {
                    return py_environ_method(name);
                }
            }
            py_attr_error(obj, name)
        }
        Value::Str(x) => {
            if name == "__class__" {
                return Value::Type(intern_str("str"));
            }
            if !is_str_method(name) {
                py_attr_error(obj, name);
            }
            // 💡 文字列全体を複写せずRcを共有する
            let s = x.clone();
            let obj_owned = obj.clone();
            let name_owned = intern_str(name);
            py_bound_method(name, move |args, kwargs| {
                // 💡 述語（is*）はpy_str_methodの全文字Vec化を避ける
                // 💡 （lexerが1文字ごとにisspace/isalpha/isalnumを呼ぶ）
                if is_str_predicate(&name_owned) {
                    return v_bool(py_str_predicate_fast(&s, &name_owned));
                }
                match py_str_method(&s, &name_owned, args, kwargs) {
                    Some(r) => r,
                    None => py_attr_error(&obj_owned, &name_owned),
                }
            })
        }
        Value::List(x) => {
            if !is_list_method(name) {
                py_attr_error(obj, name);
            }
            let list = x.clone();
            let obj_owned = obj.clone();
            let name_owned = intern_str(name);
            py_bound_method(name, move |args, kwargs| {
                match py_list_method(&list, &name_owned, args, kwargs) {
                    Some(r) => r,
                    None => py_attr_error(&obj_owned, &name_owned),
                }
            })
        }
        Value::Tuple(x) => {
            if !is_tuple_method(name) {
                py_attr_error(obj, name);
            }
            let items = x.clone();
            let obj_owned = obj.clone();
            let name_owned = intern_str(name);
            py_bound_method(name, move |args, _kwargs| {
                py_tuple_method(&items, &name_owned, args)
                    .unwrap_or_else(|| py_attr_error(&obj_owned, &name_owned))
            })
        }
        Value::Dict(x) => {
            if !is_dict_method(name) {
                py_attr_error(obj, name);
            }
            let dict = x.clone();
            let obj_owned = obj.clone();
            let name_owned = intern_str(name);
            py_bound_method(name, move |args, kwargs| {
                match py_dict_method(&dict, &name_owned, args, kwargs) {
                    Some(r) => r,
                    None => py_attr_error(&obj_owned, &name_owned),
                }
            })
        }
        Value::Set(x) => {
            if !is_set_method(name) {
                py_attr_error(obj, name);
            }
            let set = x.clone();
            let obj_owned = obj.clone();
            let name_owned = intern_str(name);
            py_bound_method(name, move |args, kwargs| {
                match py_set_method(&set, &name_owned, args, kwargs) {
                    Some(r) => r,
                    None => py_attr_error(&obj_owned, &name_owned),
                }
            })
        }
        Value::Bytes(x) => {
            if !is_bytes_method(name) {
                py_attr_error(obj, name);
            }
            let data = x.clone();
            let obj_owned = obj.clone();
            let name_owned = intern_str(name);
            py_bound_method(name, move |args, kwargs| {
                match py_bytes_method(&data, &name_owned, args, kwargs) {
                    Some(r) => r,
                    None => py_attr_error(&obj_owned, &name_owned),
                }
            })
        }
        Value::ByteArray(x) => {
            if !is_bytes_method(name) && !is_byte_array_method(name) {
                py_attr_error(obj, name);
            }
            let ba = x.clone();
            let obj_owned = obj.clone();
            let name_owned = intern_str(name);
            py_bound_method(name, move |args, kwargs| {
                match py_byte_array_method(&ba, &name_owned, args, kwargs) {
                    Some(r) => r,
                    None => py_attr_error(&obj_owned, &name_owned),
                }
            })
        }
        Value::Int(x) => py_int_attr(x, name),
        Value::Bool(x) => py_int_attr(&BigInt::from_i64(if *x { 1 } else { 0 }), name),
        Value::Float(x) => py_float_attr(*x, name),
        Value::Decimal(x) => match decimal_attr(x, name) {
            Some(v) => v,
            None => py_attr_error(obj, name),
        },
        Value::DateTime(x) => match datetime_attr(x, name) {
            Some(v) => v,
            None => py_attr_error(obj, name),
        },
        Value::Delta(x) => match delta_attr(x, name) {
            Some(v) => v,
            None => py_attr_error(obj, name),
        },
        Value::Path(x) => match path_attr(x, name) {
            Some(v) => v,
            None => py_attr_error(obj, name),
        },
        Value::File(x) => match file_attr(x, name) {
            Some(v) => v,
            None => py_attr_error(obj, name),
        },
        Value::Stat(x) => match stat_attr(x, name) {
            Some(v) => v,
            None => py_attr_error(obj, name),
        },
        Value::Pattern(x) => match pattern_attr(x, name) {
            Some(v) => v,
            None => py_attr_error(obj, name),
        },
        Value::Match(x) => match match_attr(x, name) {
            Some(v) => v,
            None => py_attr_error(obj, name),
        },
        Value::DictView(x) => {
            // 💡 Go版は名前によらず束縛し、呼び出し時に判定する
            let view = x.clone();
            let obj_owned = obj.clone();
            let name_owned = intern_str(name);
            py_bound_method(name, move |args, _kwargs| {
                let items = py_dict_view_items(&view);
                match &*name_owned {
                    "isdisjoint" => {
                        let other = make_set_data(py_iter_items(&args[0]), false);
                        for e in &items {
                            if with_key_id(e, |id| other.set.contains(id)) {
                                return v_bool(false);
                            }
                        }
                        v_bool(true)
                    }
                    _ => py_attr_error(&obj_owned, &name_owned),
                }
            })
        }
        Value::Range(x) => match name {
            "start" => v_int_big(x.start.clone()),
            "stop" => v_int_big(x.stop.clone()),
            "step" => v_int_big(x.step.clone()),
            "count" => {
                let obj_owned = obj.clone();
                py_bound_method(name, move |args, _kwargs| {
                    if py_contains(&obj_owned, &args[0]) {
                        v_int(1)
                    } else {
                        v_int(0)
                    }
                })
            }
            "index" => {
                let obj_owned = obj.clone();
                let range = x.clone();
                py_bound_method(name, move |args, _kwargs| {
                    if !py_contains(&obj_owned, &args[0]) {
                        py_raise(
                            "ValueError",
                            &format!("{} is not in range", py_repr(&args[0])),
                        );
                    }
                    let n = py_to_big(&args[0]);
                    v_int_big(n.sub(&range.start).divmod_trunc(&range.step).0)
                })
            }
            _ => py_attr_error(obj, name),
        },
        Value::Slice(x) => match name {
            "start" => x.start.clone(),
            "stop" => x.stop.clone(),
            "step" => x.step.clone(),
            "indices" => {
                let slice = x.clone();
                py_bound_method(name, move |args, _kwargs| {
                    let length = py_to_int64(&args[0]);
                    let (start, stop, step) = py_slice_indices(&slice, length.max(0) as usize);
                    v_tuple(vec![v_int(start), v_int(stop), v_int(step)])
                })
            }
            _ => py_attr_error(obj, name),
        },
        Value::Type(x) => {
            if name == "__name__" {
                return Value::Str(x.clone());
            }
            // 💡 int.from_bytes等のクラスメソッド
            match py_type_attr(x, name) {
                Some(r) => r,
                None => py_attr_error(obj, name),
            }
        }
        Value::Func(_) => match py_attr_extra(obj, name) {
            Some(v) => v,
            None => py_attr_error(obj, name),
        },
        Value::None => py_attr_error(obj, name),
        _ => match py_attr_extra(obj, name) {
            Some(v) => v,
            None => py_attr_error(obj, name),
        },
    }
}

// 📌 メソッド呼び出し（bound methodのRc/クロージャ割当てを避ける）
pub fn py_call_method(obj: &Value, name: &str, args: &[Value], kwargs: &Kwargs) -> Value {
    match obj {
        Value::Obj(x) => {
            let (field, class) = {
                let xx = x.borrow();
                if let Some(v) = xx.fields.get(name) {
                    (Some(v.clone()), None)
                } else {
                    (None, Some(xx.class.clone()))
                }
            };
            if let Some(v) = field {
                return py_call(&v, args, kwargs);
            }
            let class = class.unwrap();
            if let Some(m) = py_find_method(&class, name) {
                return match m.kind {
                    "static" => (m.func)(v_none(), args, kwargs),
                    "class" => (m.func)(Value::Class(class), args, kwargs),
                    _ => (m.func)(obj.clone(), args, kwargs),
                };
            }
            py_call(&py_attr(obj, name), args, kwargs)
        }
        Value::Class(x) => {
            if let Some(m) = py_find_method(x, name) {
                return match m.kind {
                    "static" => (m.func)(v_none(), args, kwargs),
                    "class" => (m.func)(obj.clone(), args, kwargs),
                    _ => {
                        if args.is_empty() {
                            py_raise("TypeError", &format!("{}() missing self argument", name));
                        }
                        (m.func)(args[0].clone(), &args[1..], kwargs)
                    }
                };
            }
            py_call(&py_attr(obj, name), args, kwargs)
        }
        Value::Super(x) => {
            for base in &x.class.bases {
                if let Some(m) = py_find_method(base, name) {
                    return (m.func)(x.self_value.clone(), args, kwargs);
                }
                if let Some(v) = py_find_class_var(base, name) {
                    return py_call(&v, args, kwargs);
                }
            }
            if name == "__init__" {
                if let Value::Obj(o) = &x.self_value {
                    o.borrow_mut()
                        .fields
                        .insert("args".to_string(), v_tuple(args.to_vec()));
                }
                return v_none();
            }
            py_attr_error(obj, name)
        }
        Value::Str(x) => {
            if is_str_predicate(name) {
                return v_bool(py_str_predicate_fast(x, name));
            }
            match py_str_method(x, name, args, kwargs) {
                Some(r) => r,
                None => {
                    if name == "__class__" {
                        py_call(&Value::Type(intern_str("str")), args, kwargs)
                    } else {
                        py_attr_error(obj, name)
                    }
                }
            }
        }
        Value::List(x) => match py_list_method(x, name, args, kwargs) {
            Some(r) => r,
            None => py_attr_error(obj, name),
        },
        Value::Tuple(x) => match py_tuple_method(x, name, args) {
            Some(r) => r,
            None => py_attr_error(obj, name),
        },
        Value::Dict(x) => match py_dict_method(x, name, args, kwargs) {
            Some(r) => r,
            None => py_attr_error(obj, name),
        },
        Value::Set(x) => match py_set_method(x, name, args, kwargs) {
            Some(r) => r,
            None => py_attr_error(obj, name),
        },
        Value::Bytes(x) => match py_bytes_method(x, name, args, kwargs) {
            Some(r) => r,
            None => py_attr_error(obj, name),
        },
        Value::ByteArray(x) => match py_byte_array_method(x, name, args, kwargs) {
            Some(r) => r,
            None => py_attr_error(obj, name),
        },
        _ => py_call(&py_attr(obj, name), args, kwargs),
    }
}

#[inline]
pub fn py_call_method_no_kw(obj: &Value, name: &str, args: &[Value]) -> Value {
    with_empty_kw(|kwargs| py_call_method(obj, name, args, kwargs))
}

// 📌 属性設定
pub fn py_set_attr(obj: &Value, name: &str, value: Value) {
    match obj {
        Value::Obj(x) => {
            let class = x.borrow().class.clone();
            if class.frozen.get() && !class.dataclass_fields.borrow().is_empty() {
                py_raise(
                    "AttributeError",
                    &format!("cannot assign to field '{}'", name),
                );
            }
            // 💡 既存フィールドへの代入はキー文字列を割り当てない
            let mut borrowed = x.borrow_mut();
            match borrowed.fields.get_mut(name) {
                Some(slot) => *slot = value,
                None => {
                    borrowed.fields.insert(name.to_string(), value);
                }
            }
        }
        Value::Class(x) => {
            let mut borrowed = x.class_vars.borrow_mut();
            match borrowed.get_mut(name) {
                Some(slot) => *slot = value,
                None => {
                    borrowed.insert(name.to_string(), value);
                }
            }
        }
        Value::Module(x) => {
            let mut borrowed = x.borrow_mut();
            match borrowed.attrs.get_mut(name) {
                Some(slot) => *slot = value,
                None => {
                    borrowed.attrs.insert(name.to_string(), value);
                }
            }
        }
        Value::File(_) => {
            // 💡 sys.stdout = ... の付け替え
            if name == "closed" {
                return;
            }
            py_attr_error(obj, name)
        }
        Value::LocalContext(x) => {
            if name == "prec" {
                py_set_local_context_prec(x, py_to_int64(&value));
                return;
            }
            py_attr_error(obj, name)
        }
        Value::Namespace(x) => {
            x.borrow_mut().set(name, value);
        }
        _ => py_attr_error(obj, name),
    }
}

// 📌 属性削除
pub fn py_del_attr(obj: &Value, name: &str) {
    if let Value::Obj(x) = obj {
        if x.borrow_mut().fields.remove(name).is_some() {
            return;
        }
    }
    py_attr_error(obj, name)
}

// 📌 属性の有無
pub fn py_has_attr(obj: &Value, name: &str) -> bool {
    // 💡 Go版のrecover相当（例外はpanicで伝わる前提）
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| py_attr(obj, name))).is_ok()
}

// 📌 リストメソッド
pub fn py_seq_index_range(args: &[Value], length: i64) -> (i64, i64) {
    let mut start: i64 = 0;
    let mut end: i64 = length;
    if args.len() > 1 {
        start = py_to_int64(&args[1]);
        if start < 0 {
            start += length;
            if start < 0 {
                start = 0;
            }
        }
    }
    if args.len() > 2 {
        end = py_to_int64(&args[2]);
        if end < 0 {
            end += length;
        }
        if end > length {
            end = length;
        }
    }
    (start, end)
}

// 💡 タプルのcount・index
pub fn py_tuple_method(items: &[Value], name: &str, args: &[Value]) -> Option<Value> {
    match name {
        "count" => {
            let mut n: i64 = 0;
            for e in items {
                if py_eq(e, &args[0]) {
                    n += 1;
                }
            }
            Some(v_int(n))
        }
        "index" => {
            let (start, end) = py_seq_index_range(args, items.len() as i64);
            let mut i = start;
            while i < end {
                if py_eq(&items[i as usize], &args[0]) {
                    return Some(v_int(i));
                }
                i += 1;
            }
            py_raise("ValueError", "tuple.index(x): x not in tuple")
        }
        _ => None,
    }
}

// 💡 リストメソッド本体
pub fn py_list_method(
    x: &Rc<RefCell<Vec<Value>>>,
    name: &str,
    args: &[Value],
    kwargs: &Kwargs,
) -> Option<Value> {
    let result: Value = match name {
        "append" => {
            x.borrow_mut().push(args[0].clone());
            v_none()
        }
        "extend" => {
            let items = py_iter_items(&args[0]);
            x.borrow_mut().extend(items);
            v_none()
        }
        "insert" => {
            let mut i = py_to_int64(&args[0]);
            let len = x.borrow().len() as i64;
            if i < 0 {
                i += len;
                if i < 0 {
                    i = 0;
                }
            }
            if i > len {
                i = len;
            }
            x.borrow_mut().insert(i as usize, args[1].clone());
            v_none()
        }
        "pop" => {
            let len = x.borrow().len();
            if len == 0 {
                py_raise("IndexError", "pop from empty list");
            }
            let i = if !args.is_empty() {
                py_index_int(&args[0], len, "list")
            } else {
                len - 1
            };
            x.borrow_mut().remove(i)
        }
        "remove" => {
            let pos = x.borrow().iter().position(|e| py_eq(e, &args[0]));
            match pos {
                Some(i) => {
                    x.borrow_mut().remove(i);
                    v_none()
                }
                None => py_raise("ValueError", "list.remove(x): x not in list"),
            }
        }
        "clear" => {
            x.borrow_mut().clear();
            v_none()
        }
        "copy" => v_list(x.borrow().clone()),
        "count" => {
            let mut n: i64 = 0;
            for e in x.borrow().iter() {
                if py_eq(e, &args[0]) {
                    n += 1;
                }
            }
            v_int(n)
        }
        "index" => {
            let (start, end) = py_seq_index_range(args, x.borrow().len() as i64);
            let mut i = start;
            while i < end {
                let item = match x.borrow().get(i as usize) {
                    Some(item) => item.clone(),
                    None => break,
                };
                if py_eq(&item, &args[0]) {
                    return Some(v_int(i));
                }
                i += 1;
            }
            py_raise(
                "ValueError",
                &format!("{} is not in list", py_repr(&args[0])),
            )
        }
        "reverse" => {
            x.borrow_mut().reverse();
            v_none()
        }
        "sort" => {
            py_sort_items(&mut x.borrow_mut(), kwargs);
            v_none()
        }
        _ => return None,
    };
    Some(result)
}

// 💡 安定ソート（key・reverse対応、比較はPythonの順序）
pub fn py_sort_items(items: &mut [Value], kwargs: &Kwargs) {
    let key_fn = kw_get(kwargs, "key").cloned();
    let reverse = match kw_get(kwargs, "reverse") {
        Some(v) => py_truthy(v),
        None => false,
    };
    let mut entries: Vec<(Value, Value)> = Vec::with_capacity(items.len());
    for e in items.iter() {
        let k = match &key_fn {
            Some(f) if !f.is_none() => py_call(f, std::slice::from_ref(e), &Vec::new()),
            _ => e.clone(),
        };
        entries.push((e.clone(), k));
    }
    // 💡 reverseは比較を反転し、安定性は保つ（Pythonと同じ）
    entries.sort_by(|a, b| {
        let c = py_compare(&a.1, &b.1);
        let ord = c.cmp(&0);
        if reverse {
            ord.reverse()
        } else {
            ord
        }
    });
    for (i, e) in entries.into_iter().enumerate() {
        items[i] = e.0;
    }
}

// 💡 辞書データへの代入（挿入順と版数を保つ）
pub fn py_dict_set_data(d: &mut DictData, key: Value, val: Value) {
    // 💡 既存キーへの代入は識別子を割り当てず上書きする
    let done = with_key_id(&key, |id| match d.vals.get_mut(id) {
        Some(slot) => {
            *slot = val.clone();
            true
        }
        None => false,
    });
    if !done {
        d.keys.push(key.clone());
        d.version += 1;
        d.vals.insert(py_key_id(&key), val);
    }
}

// 💡 大きさのバイト列（先頭ゼロなし、0は空列）
pub fn mag_bytes_be(n: &BigInt) -> Vec<u8> {
    let mut out: Vec<u8> = Vec::new();
    for i in (0..n.mag.len()).rev() {
        out.extend_from_slice(&n.mag[i].to_be_bytes());
    }
    while out.first() == Some(&0) {
        out.remove(0);
    }
    out
}

// 💡 os.environのメソッド
pub fn py_environ_method(name: &str) -> Value {
    let name_owned = intern_str(name);
    py_bound_method(name, move |args, kwargs| {
        let d = py_environ_dict();
        let dict = match &d {
            Value::Dict(dd) => dd.clone(),
            _ => py_raise("TypeError", "environ is not a dict"),
        };
        if let Some(r) = py_dict_method(&dict, &name_owned, args, kwargs) {
            // 💡 書き換え系は実環境へ反映する
            if matches!(&*name_owned, "pop" | "clear" | "update" | "setdefault") {
                for (k, _) in std::env::vars_os() {
                    std::env::remove_var(&k);
                }
                let dd = dict.borrow();
                for k in &dd.keys {
                    if let (Some(ks), Some(v)) = (
                        k.as_str(),
                        dd.vals.get(&py_key_id(k)).and_then(|v| v.as_str()),
                    ) {
                        std::env::set_var(ks, v);
                    }
                }
            }
            return r;
        }
        if &*name_owned == "copy" {
            return d;
        }
        py_attr_error(&v_none(), &name_owned)
    })
}

// 💡 空の辞書データ
pub fn make_dict_data() -> DictData {
    DictData {
        keys: Vec::new(),
        vals: HashMap::new(),
        version: 0,
    }
}

// 💡 要素列から集合データを作る
pub fn make_set_data(items: Vec<Value>, frozen: bool) -> SetData {
    let mut out = SetData {
        items: Vec::new(),
        set: HashSet::new(),
        frozen,
    };
    for e in items {
        if !with_key_id(&e, |id| out.set.contains(id)) {
            out.set.insert(py_key_id(&e));
            out.items.push(e);
        }
    }
    out
}

// 💡 集合値を包む
pub fn wrap_set(data: SetData) -> Value {
    Value::Set(Rc::new(RefCell::new(data)))
}

// 📌 辞書メソッド
pub fn py_dict_method(
    x: &Rc<RefCell<DictData>>,
    name: &str,
    args: &[Value],
    kwargs: &Kwargs,
) -> Option<Value> {
    let result: Value = match name {
        "get" => match with_key_id(&args[0], |id| x.borrow().vals.get(id).cloned()) {
            Some(v) => v,
            None => {
                if args.len() > 1 {
                    args[1].clone()
                } else {
                    v_none()
                }
            }
        },
        "keys" => Value::DictView(Rc::new(DictViewData {
            dict: x.clone(),
            kind: "keys",
        })),
        "values" => Value::DictView(Rc::new(DictViewData {
            dict: x.clone(),
            kind: "values",
        })),
        "items" => Value::DictView(Rc::new(DictViewData {
            dict: x.clone(),
            kind: "items",
        })),
        "pop" => {
            let found = with_key_id(&args[0], |id| x.borrow().vals.get(id).cloned());
            match found {
                Some(v) => {
                    py_del_item(&Value::Dict(x.clone()), &args[0]);
                    v
                }
                None => {
                    if args.len() > 1 {
                        args[1].clone()
                    } else {
                        py_raise_key_error(&args[0])
                    }
                }
            }
        }
        "popitem" => {
            let k = {
                let xx = x.borrow();
                if xx.keys.is_empty() {
                    py_raise("KeyError", "'popitem(): dictionary is empty'");
                }
                xx.keys[xx.keys.len() - 1].clone()
            };
            let v = with_key_id(&k, |id| x.borrow().vals.get(id).cloned()).unwrap_or_else(v_none);
            py_del_item(&Value::Dict(x.clone()), &k);
            v_tuple(vec![k, v])
        }
        "setdefault" => {
            let found = with_key_id(&args[0], |id| x.borrow().vals.get(id).cloned());
            match found {
                Some(v) => v,
                None => {
                    let def = if args.len() > 1 {
                        args[1].clone()
                    } else {
                        v_none()
                    };
                    py_dict_set_data(&mut x.borrow_mut(), args[0].clone(), def.clone());
                    def
                }
            }
        }
        "update" => {
            if !args.is_empty() && !args[0].is_none() {
                match &args[0] {
                    Value::Dict(src) => {
                        let pairs: Vec<(Value, Value)> = {
                            let s = src.borrow();
                            s.keys
                                .iter()
                                .filter_map(|k| {
                                    with_key_id(k, |id| s.vals.get(id).cloned())
                                        .map(|v| (k.clone(), v))
                                })
                                .collect()
                        };
                        let mut xx = x.borrow_mut();
                        for (k, v) in pairs {
                            py_dict_set_data(&mut xx, k, v);
                        }
                    }
                    _ => {
                        for pair in py_iter_items(&args[0]) {
                            let kv = py_unpack(&pair, 2);
                            py_dict_set_data(&mut x.borrow_mut(), kv[0].clone(), kv[1].clone());
                        }
                    }
                }
            }
            {
                let mut xx = x.borrow_mut();
                for (k, v) in kwargs {
                    py_dict_set_data(&mut xx, Value::Str(intern_str(k)), v.clone());
                }
            }
            v_none()
        }
        "clear" => {
            let mut xx = x.borrow_mut();
            xx.keys.clear();
            xx.vals.clear();
            xx.version += 1;
            v_none()
        }
        "copy" => {
            let out = Rc::new(RefCell::new(make_dict_data()));
            let pairs: Vec<(Value, Value)> = {
                let xx = x.borrow();
                xx.keys
                    .iter()
                    .filter_map(|k| {
                        with_key_id(k, |id| xx.vals.get(id).cloned()).map(|v| (k.clone(), v))
                    })
                    .collect()
            };
            {
                let mut oo = out.borrow_mut();
                for (k, v) in pairs {
                    py_dict_set_data(&mut oo, k, v);
                }
            }
            Value::Dict(out)
        }
        "fromkeys" => {
            let out = Rc::new(RefCell::new(make_dict_data()));
            let def = if args.len() > 1 {
                args[1].clone()
            } else {
                v_none()
            };
            {
                let mut oo = out.borrow_mut();
                for k in py_iter_items(&args[0]) {
                    py_dict_set_data(&mut oo, k, def.clone());
                }
            }
            Value::Dict(out)
        }
        _ => return None,
    };
    Some(result)
}

// 📌 集合メソッド
pub fn py_set_method(
    x: &Rc<RefCell<SetData>>,
    name: &str,
    args: &[Value],
    _kwargs: &Kwargs,
) -> Option<Value> {
    // 💡 相手を集合データとして読む
    fn other_set(v: &Value) -> SetData {
        match v {
            Value::Set(s) => {
                let ss = s.borrow();
                SetData {
                    items: ss.items.clone(),
                    set: ss.set.clone(),
                    frozen: ss.frozen,
                }
            }
            _ => make_set_data(py_iter_items(v), false),
        }
    }
    let result: Value = match name {
        "add" => {
            if x.borrow().frozen {
                py_attr_error(&Value::Set(x.clone()), name);
            }
            let mut xx = x.borrow_mut();
            if !with_key_id(&args[0], |id| xx.set.contains(id)) {
                xx.set.insert(py_key_id(&args[0]));
                xx.items.push(args[0].clone());
            }
            v_none()
        }
        "discard" => {
            let mut xx = x.borrow_mut();
            with_key_id(&args[0], |id| {
                if xx.set.remove(id) {
                    if let Some(pos) = xx.items.iter().position(|e| py_key_id_eq(e, id)) {
                        xx.items.remove(pos);
                    }
                }
            });
            v_none()
        }
        "remove" => {
            if !with_key_id(&args[0], |id| x.borrow().set.contains(id)) {
                py_raise_key_error(&args[0]);
            }
            return py_set_method(x, "discard", args, _kwargs);
        }
        "pop" => {
            let v = {
                let xx = x.borrow();
                if xx.items.is_empty() {
                    py_raise("KeyError", "'pop from an empty set'");
                }
                xx.items[0].clone()
            };
            py_set_method(x, "discard", std::slice::from_ref(&v), _kwargs);
            v
        }
        "clear" => {
            let mut xx = x.borrow_mut();
            xx.items.clear();
            xx.set.clear();
            v_none()
        }
        "copy" => {
            let xx = x.borrow();
            wrap_set(SetData {
                items: xx.items.clone(),
                set: xx.set.clone(),
                frozen: xx.frozen,
            })
        }
        "union" => {
            let frozen = x.borrow().frozen;
            let mut out = SetData {
                items: Vec::new(),
                set: HashSet::new(),
                frozen,
            };
            let mut sources = vec![Value::Set(x.clone())];
            sources.extend(args.iter().cloned());
            for src in &sources {
                for e in py_iter_items(src) {
                    if !with_key_id(&e, |id| out.set.contains(id)) {
                        out.set.insert(py_key_id(&e));
                        out.items.push(e);
                    }
                }
            }
            wrap_set(out)
        }
        "intersection" => {
            let frozen = x.borrow().frozen;
            let others: Vec<SetData> = args.iter().map(other_set).collect();
            let mut out = SetData {
                items: Vec::new(),
                set: HashSet::new(),
                frozen,
            };
            for e in x.borrow().items.clone() {
                if with_key_id(&e, |id| others.iter().all(|o| o.set.contains(id))) {
                    out.set.insert(py_key_id(&e));
                    out.items.push(e);
                }
            }
            wrap_set(out)
        }
        "difference" => {
            let frozen = x.borrow().frozen;
            let others: Vec<SetData> = args.iter().map(other_set).collect();
            let mut out = SetData {
                items: Vec::new(),
                set: HashSet::new(),
                frozen,
            };
            for e in x.borrow().items.clone() {
                if !with_key_id(&e, |id| others.iter().any(|o| o.set.contains(id))) {
                    out.set.insert(py_key_id(&e));
                    out.items.push(e);
                }
            }
            wrap_set(out)
        }
        "symmetric_difference" => {
            let other = other_set(&args[0]);
            let frozen = x.borrow().frozen;
            let mut out = SetData {
                items: Vec::new(),
                set: HashSet::new(),
                frozen,
            };
            for e in x.borrow().items.clone() {
                if !with_key_id(&e, |id| other.set.contains(id)) {
                    out.set.insert(py_key_id(&e));
                    out.items.push(e);
                }
            }
            for e in &other.items {
                if !with_key_id(e, |id| x.borrow().set.contains(id)) {
                    out.set.insert(py_key_id(e));
                    out.items.push(e.clone());
                }
            }
            wrap_set(out)
        }
        "issubset" => {
            let other = other_set(&args[0]);
            let ok = x
                .borrow()
                .items
                .iter()
                .all(|e| with_key_id(e, |id| other.set.contains(id)));
            v_bool(ok)
        }
        "issuperset" => {
            let other = other_set(&args[0]);
            let ok = other
                .items
                .iter()
                .all(|e| with_key_id(e, |id| x.borrow().set.contains(id)));
            v_bool(ok)
        }
        "isdisjoint" => {
            let other = other_set(&args[0]);
            let ok = !x
                .borrow()
                .items
                .iter()
                .any(|e| with_key_id(e, |id| other.set.contains(id)));
            v_bool(ok)
        }
        "update" => {
            for a in args {
                for e in py_iter_items(a) {
                    py_set_method(x, "add", std::slice::from_ref(&e), _kwargs);
                }
            }
            v_none()
        }
        "intersection_update" | "difference_update" | "symmetric_difference_update" => {
            let inner = match name {
                "intersection_update" => "intersection",
                "difference_update" => "difference",
                _ => "symmetric_difference",
            };
            let result = py_set_method(x, inner, args, _kwargs).unwrap_or_else(v_none);
            if let Value::Set(r) = result {
                let (items, set) = {
                    let rr = r.borrow();
                    (rr.items.clone(), rr.set.clone())
                };
                let mut xx = x.borrow_mut();
                xx.items = items;
                xx.set = set;
            }
            v_none()
        }
        _ => return None,
    };
    Some(result)
}

// 📌 bytesメソッド
pub fn py_bytes_method(x: &[u8], name: &str, args: &[Value], _kwargs: &Kwargs) -> Option<Value> {
    // 💡 Go版は文字列化して処理するため、壊れたUTF-8は置換文字になる
    let xs = String::from_utf8_lossy(x).into_owned();
    let result: Value = match name {
        "decode" => {
            let mut enc = "utf-8".to_string();
            if !args.is_empty() {
                enc = py_method_arg_str(args, 0, name);
            }
            let mut errors = "strict".to_string();
            if args.len() > 1 {
                errors = py_method_arg_str(args, 1, name);
            }
            v_string(py_decode_bytes(x, &enc, &errors))
        }
        "hex" => {
            let mut sep = String::new();
            if !args.is_empty() {
                sep = py_method_arg_str(args, 0, name);
            }
            let parts: Vec<String> = x.iter().map(|c| format!("{:02x}", c)).collect();
            v_string(parts.join(&sep))
        }
        "fromhex" => v_bytes(py_bytes_from_hex(&py_method_arg_str(args, 0, name))),
        "split" => {
            let mut sep: Option<Vec<u8>> = None;
            let mut maxsplit: i64 = -1;
            if !args.is_empty() && !args[0].is_none() {
                sep = Some(py_to_bytes(&args[0]));
            }
            if args.len() > 1 {
                maxsplit = py_arg_int(args, 1, name);
            }
            match sep {
                None => {
                    // 💡 Go版は空白分割でmaxsplitを無視する
                    let items: Vec<Value> = xs
                        .split_whitespace()
                        .map(|f| v_bytes(f.as_bytes().to_vec()))
                        .collect();
                    v_list(items)
                }
                Some(sep) => {
                    let parts = if maxsplit < 0 {
                        split_bytes(x, &sep)
                    } else {
                        split_bytes_n(x, &sep, maxsplit + 1)
                    };
                    v_list(parts.into_iter().map(v_bytes).collect())
                }
            }
        }
        "join" => {
            let items = py_iter_items(&args[0]);
            let mut out: Vec<u8> = Vec::new();
            for (i, e) in items.iter().enumerate() {
                if i > 0 {
                    out.extend_from_slice(x);
                }
                out.extend_from_slice(&py_to_bytes(e));
            }
            v_bytes(out)
        }
        "strip" | "lstrip" | "rstrip" => {
            let chars: Option<Vec<u8>> = if !args.is_empty() && !args[0].is_none() {
                Some(py_to_bytes(&args[0]))
            } else {
                None
            };
            let is_match = |c: u8| -> bool {
                match &chars {
                    Some(cs) => cs.contains(&c),
                    None => matches!(c, b' ' | b'\t' | b'\n' | b'\r' | 0x0b | 0x0c),
                }
            };
            let (mut lo, mut hi) = (0usize, x.len());
            if name != "rstrip" {
                while lo < hi && is_match(x[lo]) {
                    lo += 1;
                }
            }
            if name != "lstrip" {
                while hi > lo && is_match(x[hi - 1]) {
                    hi -= 1;
                }
            }
            v_bytes(x[lo..hi].to_vec())
        }
        "startswith" => {
            let p = py_to_bytes(&args[0]);
            v_bool(x.starts_with(&p))
        }
        "endswith" => {
            let p = py_to_bytes(&args[0]);
            v_bool(x.ends_with(&p))
        }
        "find" | "index" | "count" => {
            let sub = py_to_bytes(&args[0]);
            let idx = find_bytes(x, &sub);
            if name == "count" {
                if sub.is_empty() {
                    v_int(x.len() as i64 + 1)
                } else {
                    v_int(count_bytes(x, &sub) as i64)
                }
            } else {
                match idx {
                    None => {
                        if name == "index" {
                            py_raise("ValueError", "subsection not found");
                        }
                        v_int(-1)
                    }
                    Some(i) => v_int(i as i64),
                }
            }
        }
        "replace" => {
            let old = py_to_bytes(&args[0]);
            let new_b = py_to_bytes(&args[1]);
            let mut count: i64 = -1;
            if args.len() > 2 {
                count = py_arg_int(args, 2, name);
            }
            // 💡 Go版は文字列置換のため、空のoldは文字の間へ入る
            let old_s = String::from_utf8_lossy(&old).into_owned();
            let new_s = String::from_utf8_lossy(&new_b).into_owned();
            if count < 0 {
                v_bytes(xs.replace(&old_s, &new_s).into_bytes())
            } else {
                v_bytes(xs.replacen(&old_s, &new_s, count as usize).into_bytes())
            }
        }
        "upper" => v_bytes(xs.to_uppercase().into_bytes()),
        "lower" => v_bytes(xs.to_lowercase().into_bytes()),
        "title" => v_bytes(py_str_title(&xs).into_bytes()),
        "capitalize" => {
            if x.is_empty() {
                v_bytes(x.to_vec())
            } else {
                let head = String::from_utf8_lossy(&x[..1]).into_owned();
                let rest = String::from_utf8_lossy(&x[1..]).into_owned();
                v_bytes(format!("{}{}", head.to_uppercase(), rest.to_lowercase()).into_bytes())
            }
        }
        "zfill" => {
            let width = py_arg_int(args, 0, name);
            if width <= xs.len() as i64 {
                v_bytes(x.to_vec())
            } else if !xs.is_empty() && (xs.starts_with('+') || xs.starts_with('-')) {
                v_bytes(
                    format!(
                        "{}{}{}",
                        &xs[..1],
                        "0".repeat(width as usize - xs.len()),
                        &xs[1..]
                    )
                    .into_bytes(),
                )
            } else {
                v_bytes(format!("{}{}", "0".repeat(width as usize - xs.len()), xs).into_bytes())
            }
        }
        "center" | "ljust" | "rjust" => {
            let width = py_arg_int(args, 0, name);
            let mut fill = b' ';
            if args.len() > 1 {
                let fb = py_to_bytes(&args[1]);
                if fb.len() != 1 {
                    py_raise(
                        "TypeError",
                        "The fill character must be exactly one character long",
                    );
                }
                fill = fb[0];
            }
            if width <= x.len() as i64 {
                v_bytes(x.to_vec())
            } else {
                let pad = width as usize - x.len();
                match name {
                    "ljust" => {
                        let mut out = x.to_vec();
                        out.extend(std::iter::repeat_n(fill, pad));
                        v_bytes(out)
                    }
                    "rjust" => {
                        let mut out: Vec<u8> = std::iter::repeat_n(fill, pad).collect();
                        out.extend_from_slice(x);
                        v_bytes(out)
                    }
                    _ => {
                        let left = pad / 2 + ((pad as i64 & width & 1) as usize);
                        let mut out: Vec<u8> = std::iter::repeat_n(fill, left).collect();
                        out.extend_from_slice(x);
                        out.extend(std::iter::repeat_n(fill, pad - left));
                        v_bytes(out)
                    }
                }
            }
        }
        "removeprefix" => {
            let p = py_to_bytes(&args[0]);
            v_bytes(x.strip_prefix(p.as_slice()).unwrap_or(x).to_vec())
        }
        "removesuffix" => {
            let p = py_to_bytes(&args[0]);
            v_bytes(x.strip_suffix(p.as_slice()).unwrap_or(x).to_vec())
        }
        "partition" | "rpartition" => {
            let sep = py_to_bytes(&args[0]);
            let idx = if name == "partition" {
                find_bytes(x, &sep)
            } else {
                rfind_bytes(x, &sep)
            };
            match idx {
                None => {
                    if name == "partition" {
                        v_tuple(vec![v_bytes(x.to_vec()), v_bytes(vec![]), v_bytes(vec![])])
                    } else {
                        v_tuple(vec![v_bytes(vec![]), v_bytes(vec![]), v_bytes(x.to_vec())])
                    }
                }
                Some(idx) => v_tuple(vec![
                    v_bytes(x[..idx].to_vec()),
                    v_bytes(sep.clone()),
                    v_bytes(x[idx + sep.len()..].to_vec()),
                ]),
            }
        }
        "splitlines" => {
            let keep = !args.is_empty() && py_truthy(&args[0]);
            let parts = py_split_lines(&xs, keep);
            v_list(parts.into_iter().map(|p| v_bytes(p.into_bytes())).collect())
        }
        "isalpha" | "isdigit" | "isalnum" | "isspace" | "islower" | "isupper" | "istitle"
        | "isascii" => v_bool(py_str_predicate(&xs, name)),
        _ => return None,
    };
    Some(result)
}

// 💡 バイト列の部分検索
pub fn find_bytes(x: &[u8], sub: &[u8]) -> Option<usize> {
    if sub.is_empty() {
        return Some(0);
    }
    x.windows(sub.len()).position(|w| w == sub)
}

// 💡 バイト列の末尾側の部分検索
pub fn rfind_bytes(x: &[u8], sub: &[u8]) -> Option<usize> {
    if sub.is_empty() {
        return Some(x.len());
    }
    x.windows(sub.len()).rposition(|w| w == sub)
}

// 💡 バイト列の出現回数（重なりなし）
pub fn count_bytes(x: &[u8], sub: &[u8]) -> usize {
    let mut n = 0usize;
    let mut i = 0usize;
    while i + sub.len() <= x.len() {
        if &x[i..i + sub.len()] == sub {
            n += 1;
            i += sub.len();
        } else {
            i += 1;
        }
    }
    n
}

// 💡 バイト列の分割
pub fn split_bytes(x: &[u8], sep: &[u8]) -> Vec<Vec<u8>> {
    if sep.is_empty() {
        py_raise("ValueError", "empty separator");
    }
    let mut out: Vec<Vec<u8>> = Vec::new();
    let mut start = 0usize;
    let mut i = 0usize;
    while i + sep.len() <= x.len() {
        if &x[i..i + sep.len()] == sep {
            out.push(x[start..i].to_vec());
            i += sep.len();
            start = i;
        } else {
            i += 1;
        }
    }
    out.push(x[start..].to_vec());
    out
}

// 💡 バイト列の回数制限付き分割
pub fn split_bytes_n(x: &[u8], sep: &[u8], n: i64) -> Vec<Vec<u8>> {
    if sep.is_empty() {
        // 💡 Go版のSplitNは空区切りで文字ごとに割る
        let s = String::from_utf8_lossy(x).into_owned();
        if n <= 0 {
            return Vec::new();
        }
        let chars: Vec<String> = s.chars().map(|c| c.to_string()).collect();
        if chars.len() as i64 <= n {
            return chars.into_iter().map(|c| c.into_bytes()).collect();
        }
        let cut = (n - 1) as usize;
        let mut out: Vec<Vec<u8>> = chars[..cut]
            .iter()
            .map(|c| c.clone().into_bytes())
            .collect();
        out.push(chars[cut..].join("").into_bytes());
        return out;
    }
    if n <= 0 {
        return Vec::new();
    }
    let mut out: Vec<Vec<u8>> = Vec::new();
    let mut start = 0usize;
    let mut i = 0usize;
    while i + sep.len() <= x.len() && (out.len() as i64) < n - 1 {
        if &x[i..i + sep.len()] == sep {
            out.push(x[start..i].to_vec());
            i += sep.len();
            start = i;
        } else {
            i += 1;
        }
    }
    out.push(x[start..].to_vec());
    out
}

// 💡 16進文字列からバイト列へ
pub fn py_bytes_from_hex(s: &str) -> Vec<u8> {
    let s = s.replace(' ', "");
    if !s.len().is_multiple_of(2) {
        py_raise(
            "ValueError",
            "non-hexadecimal number found in fromhex() arg",
        );
    }
    let bytes = s.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(s.len() / 2);
    let mut i = 0usize;
    while i < bytes.len() {
        let hi = (bytes[i] as char).to_digit(16);
        let lo = (bytes[i + 1] as char).to_digit(16);
        match (hi, lo) {
            (Some(h), Some(l)) => out.push((h * 16 + l) as u8),
            _ => py_raise(
                "ValueError",
                "non-hexadecimal number found in fromhex() arg",
            ),
        }
        i += 2;
    }
    out
}

// 📌 bytearrayメソッド
pub fn py_byte_array_method(
    x: &Rc<RefCell<Vec<u8>>>,
    name: &str,
    args: &[Value],
    kwargs: &Kwargs,
) -> Option<Value> {
    let result: Value = match name {
        "append" => {
            let n = py_to_int64(&args[0]);
            if !(0..=255).contains(&n) {
                py_raise("ValueError", "byte must be in range(0, 256)");
            }
            x.borrow_mut().push(n as u8);
            v_none()
        }
        "extend" => {
            let data = py_to_bytes(&args[0]);
            x.borrow_mut().extend(data);
            v_none()
        }
        "insert" => {
            let mut i = py_to_int64(&args[0]);
            let n = py_to_int64(&args[1]);
            let len = x.borrow().len() as i64;
            if i < 0 {
                i += len;
                if i < 0 {
                    i = 0;
                }
            }
            if i > len {
                i = len;
            }
            // 💡 Go版は範囲外の値を切り捨てる
            x.borrow_mut().insert(i as usize, (n & 0xff) as u8);
            v_none()
        }
        "pop" => {
            let len = x.borrow().len();
            if len == 0 {
                py_raise("IndexError", "pop from empty bytearray");
            }
            let i = if !args.is_empty() {
                py_index_int(&args[0], len, "bytearray")
            } else {
                len - 1
            };
            v_int(x.borrow_mut().remove(i) as i64)
        }
        "clear" => {
            x.borrow_mut().clear();
            v_none()
        }
        "copy" => Value::ByteArray(Rc::new(RefCell::new(x.borrow().clone()))),
        "remove" => {
            // 💡 Go版は範囲外の値を切り捨てる
            let n = (py_to_int64(&args[0]) & 0xff) as u8;
            let pos = x.borrow().iter().position(|c| *c == n);
            match pos {
                Some(i) => {
                    x.borrow_mut().remove(i);
                    v_none()
                }
                None => py_raise("ValueError", "value not found in bytearray"),
            }
        }
        "reverse" => {
            x.borrow_mut().reverse();
            v_none()
        }
        _ => {
            let data = x.borrow().clone();
            {
                let r = py_bytes_method(&data, name, args, kwargs)?;
                if let Value::Bytes(b) = &r {
                    // 💡 変換系はbytearrayを返す
                    if matches!(
                        name,
                        "strip"
                            | "lstrip"
                            | "rstrip"
                            | "replace"
                            | "upper"
                            | "lower"
                            | "title"
                            | "capitalize"
                            | "zfill"
                            | "center"
                            | "ljust"
                            | "rjust"
                            | "removeprefix"
                            | "removesuffix"
                    ) {
                        return Some(Value::ByteArray(Rc::new(RefCell::new(b.as_ref().to_vec()))));
                    }
                }
                return Some(r);
            }
        }
    };
    Some(result)
}

// 📌 int / float属性
pub fn py_int_attr(x: &BigInt, name: &str) -> Value {
    match name {
        "bit_length" => {
            let n = x.clone();
            py_bound_method(name, move |_args, _kwargs| {
                let bytes = mag_bytes_be(&n);
                if bytes.is_empty() || (bytes.len() == 1 && bytes[0] == 0) {
                    return v_int(0);
                }
                let first = bytes[0];
                let bits = (bytes.len() - 1) as i64 * 8 + (8 - first.leading_zeros() as i64);
                v_int(bits)
            })
        }
        "bit_count" => {
            let n = x.clone();
            py_bound_method(name, move |_args, _kwargs| {
                // 💡 Pythonのbit_countは絶対値の1の数
                let count: u32 = n.mag.iter().map(|w| w.count_ones()).sum();
                v_int(count as i64)
            })
        }
        "to_bytes" => {
            let n = x.clone();
            let name_owned = intern_str(name);
            py_bound_method(name, move |args, kwargs| {
                let mut length: i64 = 1;
                let mut byteorder = "big".to_string();
                let mut signed = false;
                if !args.is_empty() {
                    length = py_to_int64(&args[0]);
                }
                if args.len() > 1 {
                    byteorder = py_method_arg_str(args, 1, &name_owned);
                }
                if let Some(v) = kw_get(kwargs, "length") {
                    length = py_to_int64(v);
                }
                if let Some(v) = kw_get(kwargs, "byteorder") {
                    byteorder = v.as_str().unwrap_or("").to_string();
                }
                if let Some(v) = kw_get(kwargs, "signed") {
                    signed = py_truthy(v);
                }
                v_bytes(py_int_to_bytes(&n, length, &byteorder, signed))
            })
        }
        "from_bytes" => {
            let name_owned = intern_str(name);
            py_bound_method(name, move |args, kwargs| {
                let mut byteorder = "big".to_string();
                let mut signed = false;
                if args.len() > 1 {
                    byteorder = py_method_arg_str(args, 1, &name_owned);
                }
                if let Some(v) = kw_get(kwargs, "byteorder") {
                    byteorder = v.as_str().unwrap_or("").to_string();
                }
                if let Some(v) = kw_get(kwargs, "signed") {
                    signed = py_truthy(v);
                }
                v_int_big(py_int_from_bytes(
                    &py_to_bytes(&args[0]),
                    &byteorder,
                    signed,
                ))
            })
        }
        "as_integer_ratio" => {
            let n = x.clone();
            py_bound_method(name, move |_args, _kwargs| {
                v_tuple(vec![v_int_big(n.clone()), v_int(1)])
            })
        }
        "is_integer" => py_bound_method(name, move |_args, _kwargs| v_bool(true)),
        "real" => v_int_big(x.clone()),
        "imag" => v_int(0),
        "numerator" => v_int_big(x.clone()),
        "denominator" => v_int(1),
        _ => py_raise(
            "AttributeError",
            &format!("'int' object has no attribute '{}'", name),
        ),
    }
}

// 💡 int.to_bytesの本体
pub fn py_int_to_bytes(x: &BigInt, length: i64, byteorder: &str, signed: bool) -> Vec<u8> {
    if length < 0 {
        py_raise("ValueError", "length argument must be non-negative");
    }
    let length = length as usize;
    let mut v = x.clone();
    if v.sign < 0 {
        if !signed {
            py_raise("OverflowError", "can't convert negative int to unsigned");
        }
        // 💡 2の補数
        let modulus = BigInt::from_i64(1).shl_bits(length * 8);
        v = v.add(&modulus);
        if v.sign < 0 {
            py_raise("OverflowError", "int too large to convert");
        }
    }
    let mut bytes = mag_bytes_be(&v);
    // 💡 先頭のゼロは落とす（0は空列として扱う）
    while bytes.len() > 1 && bytes[0] == 0 {
        bytes.remove(0);
    }
    if bytes.len() == 1 && bytes[0] == 0 {
        bytes.clear();
    }
    if bytes.len() > length {
        py_raise("OverflowError", "int too large to convert");
    }
    let mut out = vec![0u8; length];
    out[length - bytes.len()..].copy_from_slice(&bytes);
    if byteorder == "little" {
        out.reverse();
    } else if byteorder != "big" {
        py_raise("ValueError", "byteorder must be either 'little' or 'big'");
    }
    out
}

// 💡 int.from_bytesの本体
pub fn py_int_from_bytes(data: &[u8], byteorder: &str, signed: bool) -> BigInt {
    let mut bytes = data.to_vec();
    if byteorder == "little" {
        bytes.reverse();
    } else if byteorder != "big" {
        py_raise("ValueError", "byteorder must be either 'little' or 'big'");
    }
    let mut v = BigInt::from_bytes(&bytes, false, false);
    if signed && !bytes.is_empty() && bytes[0] & 0x80 != 0 {
        let modulus = BigInt::from_i64(1).shl_bits(bytes.len() * 8);
        v = v.sub(&modulus);
    }
    v
}

// 💡 float属性
pub fn py_float_attr(x: f64, name: &str) -> Value {
    match name {
        "is_integer" => py_bound_method(name, move |_args, _kwargs| {
            v_bool(x.is_finite() && x == x.trunc())
        }),
        "as_integer_ratio" => py_bound_method(name, move |_args, _kwargs| {
            if x.is_infinite() {
                py_raise("OverflowError", "cannot convert Infinity to integer ratio");
            }
            if x.is_nan() {
                py_raise("ValueError", "cannot convert NaN to integer ratio");
            }
            let (num, den) = float_ratio(x);
            v_tuple(vec![v_int_big(num), v_int_big(den)])
        }),
        "hex" => py_bound_method(name, move |_args, _kwargs| v_string(py_float_hex(x))),
        "fromhex" => {
            let name_owned = intern_str(name);
            py_bound_method(name, move |args, _kwargs| {
                v_float(py_float_from_hex(&py_method_arg_str(args, 0, &name_owned)))
            })
        }
        "real" => v_float(x),
        "imag" => v_float(0.0),
        _ => py_raise(
            "AttributeError",
            &format!("'float' object has no attribute '{}'", name),
        ),
    }
}

// 💡 floatを既約な整数比にする
pub fn float_ratio(x: f64) -> (BigInt, BigInt) {
    if x == 0.0 {
        return (BigInt::from_i64(0), BigInt::from_i64(1));
    }
    let bits = x.to_bits();
    let neg = bits >> 63 != 0;
    let exp = ((bits >> 52) & 0x7ff) as i64;
    let frac = bits & ((1u64 << 52) - 1);
    let (mut mant, mut e) = if exp == 0 {
        (frac, -1074i64)
    } else {
        (frac | (1u64 << 52), exp - 1075)
    };
    // 💡 末尾ゼロを落として既約にする
    while mant % 2 == 0 {
        mant /= 2;
        e += 1;
    }
    let m = BigInt::from_bytes(&mant.to_be_bytes(), false, false);
    let (num, den) = if e >= 0 {
        (m.shl_bits(e as usize), BigInt::from_i64(1))
    } else {
        (m, BigInt::from_i64(1).shl_bits((-e) as usize))
    };
    if neg {
        (num.neg(), den)
    } else {
        (num, den)
    }
}

// 💡 float.hexの本体
pub fn py_float_hex(f_in: f64) -> String {
    if f_in.is_nan() {
        return "nan".to_string();
    }
    if f_in == f64::INFINITY {
        return "inf".to_string();
    }
    if f_in == f64::NEG_INFINITY {
        return "-inf".to_string();
    }
    let mut f = f_in;
    let mut sign = "";
    if f.is_sign_negative() {
        sign = "-";
        f = -f;
    }
    if f == 0.0 {
        return format!("{}0x0.0p+0", sign);
    }
    // 💡 仮数を[1,2)に正規化する
    let bits = f.to_bits();
    let biased = ((bits >> 52) & 0x7ff) as i64;
    let (mantissa, exp) = if biased == 0 {
        // 💡 非正規化数はGo版のFrexp相当に寄せる
        let frac = bits & ((1u64 << 52) - 1);
        let shift = frac.leading_zeros() as i64 - 11;
        let m = (frac << (shift as u32)) & ((1u64 << 52) - 1);
        (m, -1022 - shift)
    } else {
        (bits & ((1u64 << 52) - 1), biased - 1023)
    };
    let mut hex_part = format!("{:013x}", mantissa);
    while hex_part.ends_with('0') {
        hex_part.pop();
    }
    if hex_part.is_empty() {
        hex_part = "0".to_string();
    }
    let exp_sign = if exp < 0 { "-" } else { "+" };
    format!("{}0x1.{}p{}{}", sign, hex_part, exp_sign, exp.abs())
}

// 💡 float.fromhexの本体
pub fn py_float_from_hex(s_in: &str) -> f64 {
    let mut s = s_in.trim().to_string();
    let mut neg = false;
    if let Some(rest) = s.strip_prefix('+') {
        s = rest.to_string();
    } else if let Some(rest) = s.strip_prefix('-') {
        neg = true;
        s = rest.to_string();
    }
    let lower = s.to_lowercase();
    if lower == "inf" || lower == "infinity" {
        return if neg {
            f64::NEG_INFINITY
        } else {
            f64::INFINITY
        };
    }
    if lower == "nan" {
        return f64::NAN;
    }
    let body = lower.strip_prefix("0x").unwrap_or(&lower).to_string();
    let (mant_part, exp) = match body.split_once('p') {
        Some((m, e)) => (m.to_string(), e.parse::<i64>().unwrap_or(0)),
        None => (body, 0),
    };
    let (int_part, frac_part) = match mant_part.split_once('.') {
        Some((a, b)) => (a.to_string(), b.to_string()),
        None => (mant_part, String::new()),
    };
    let mut value = 0.0f64;
    for c in int_part.bytes() {
        value = value * 16.0 + py_hex_digit(c) as f64;
    }
    let mut scale = 1.0f64 / 16.0;
    for c in frac_part.bytes() {
        value += py_hex_digit(c) as f64 * scale;
        scale /= 16.0;
    }
    let result = value * 2f64.powi(exp as i32);
    if neg {
        -result
    } else {
        result
    }
}

// 💡 16進1桁の値
pub fn py_hex_digit(c: u8) -> i64 {
    match c {
        b'0'..=b'9' => (c - b'0') as i64,
        b'a'..=b'f' => (c - b'a') as i64 + 10,
        b'A'..=b'F' => (c - b'A') as i64 + 10,
        _ => py_raise("ValueError", "invalid hexadecimal digit"),
    }
}

// 💡 組み込み型のクラスメソッド
pub fn py_type_attr(type_name: &str, name: &str) -> Option<Value> {
    match (type_name, name) {
        ("int", "from_bytes") => {
            let name_owned = intern_str(name);
            Some(py_bound_method(name, move |args, kwargs| {
                let mut byteorder = "big".to_string();
                let mut signed = false;
                if args.len() > 1 {
                    byteorder = py_method_arg_str(args, 1, &name_owned);
                }
                if let Some(v) = kw_get(kwargs, "byteorder") {
                    byteorder = v.as_str().unwrap_or("").to_string();
                }
                if let Some(v) = kw_get(kwargs, "signed") {
                    signed = py_truthy(v);
                }
                v_int_big(py_int_from_bytes(
                    &py_to_bytes(&args[0]),
                    &byteorder,
                    signed,
                ))
            }))
        }
        ("float", "fromhex") => {
            let name_owned = intern_str(name);
            Some(py_bound_method(name, move |args, _kwargs| {
                v_float(py_float_from_hex(&py_method_arg_str(args, 0, &name_owned)))
            }))
        }
        ("bytes", "fromhex") | ("bytearray", "fromhex") => {
            let name_owned = intern_str(name);
            let is_bytearray = type_name == "bytearray";
            Some(py_bound_method(name, move |args, _kwargs| {
                let data = py_bytes_from_hex(&py_method_arg_str(args, 0, &name_owned));
                if is_bytearray {
                    Value::ByteArray(Rc::new(RefCell::new(data)))
                } else {
                    v_bytes(data)
                }
            }))
        }
        ("dict", "fromkeys") => Some(py_bound_method(name, move |args, _kwargs| {
            let out = Rc::new(RefCell::new(make_dict_data()));
            let def = if args.len() > 1 {
                args[1].clone()
            } else {
                v_none()
            };
            {
                let mut oo = out.borrow_mut();
                for k in py_iter_items(&args[0]) {
                    py_dict_set_data(&mut oo, k, def.clone());
                }
            }
            Value::Dict(out)
        })),
        ("str", "maketrans") => Some(py_bound_method(name, move |args, kwargs| {
            py_str_maketrans(args, kwargs)
        })),
        _ => None,
    }
}

// 💡 str.maketransの本体
pub fn py_str_maketrans(args: &[Value], _kwargs: &Kwargs) -> Value {
    let out = Rc::new(RefCell::new(make_dict_data()));
    if args.len() == 1 {
        if let Value::Dict(d) = &args[0] {
            let pairs: Vec<(Value, Value)> = {
                let dd = d.borrow();
                dd.keys
                    .iter()
                    .filter_map(|k| {
                        with_key_id(k, |id| dd.vals.get(id).cloned()).map(|v| (k.clone(), v))
                    })
                    .collect()
            };
            {
                let mut oo = out.borrow_mut();
                for (k, v) in pairs {
                    let mut key = k.clone();
                    if let Some(s) = k.as_str() {
                        let cs: Vec<char> = s.chars().collect();
                        if cs.len() == 1 {
                            key = v_int(cs[0] as i64);
                        }
                    }
                    py_dict_set_data(&mut oo, key, v);
                }
            }
            return Value::Dict(out);
        }
    }
    if args.len() >= 2 {
        let from: Vec<char> = args[0].as_str().unwrap_or("").chars().collect();
        let to: Vec<char> = args[1].as_str().unwrap_or("").chars().collect();
        if from.len() != to.len() {
            py_raise(
                "ValueError",
                "the first two maketrans arguments must have equal length",
            );
        }
        let mut oo = out.borrow_mut();
        for i in 0..from.len() {
            py_dict_set_data(&mut oo, v_int(from[i] as i64), v_int(to[i] as i64));
        }
    }
    if args.len() >= 3 {
        let mut oo = out.borrow_mut();
        for r in args[2].as_str().unwrap_or("").chars() {
            py_dict_set_data(&mut oo, v_int(r as i64), v_none());
        }
    }
    Value::Dict(out)
}

// 📌 標準ライブラリ由来の値の属性
// 💡 py_attrの後段で使う追加属性
pub fn py_attr_extra(obj: &Value, name: &str) -> Option<Value> {
    match obj {
        Value::HashObj(x) => hash_attr(x, name),
        Value::HmacObj(x) => hmac_attr(x, name),
        Value::CsvReader(x) => csv_reader_attr(x, name),
        Value::CsvWriter(x) => csv_writer_attr(x, name),
        Value::LocalContext(x) => local_context_attr(x, name),
        Value::SeqMatcher(x) => seq_matcher_attr(x, name),
        Value::TimeTuple(x) => {
            let names = [
                "tm_year", "tm_mon", "tm_mday", "tm_hour", "tm_min", "tm_sec", "tm_wday",
                "tm_yday", "tm_isdst",
            ];
            for (i, n) in names.iter().enumerate() {
                if *n == name && i < x.len() {
                    return Some(x[i].clone());
                }
            }
            None
        }
        Value::NamedTuple(x) => {
            for (i, n) in x.names.iter().enumerate() {
                if n == name {
                    return Some(x.items[i].clone());
                }
            }
            if name == "count" || name == "index" {
                let items = x.items.clone();
                let name_owned = intern_str(name);
                return Some(py_bound_method(name, move |args, _kwargs| {
                    py_tuple_method(&items, &name_owned, args).unwrap_or_else(v_none)
                }));
            }
            None
        }
        Value::Namespace(x) => namespace_attr(x, name),
        Value::ArgParser(x) => argparse_attr(x, name),
        Value::Func(x) => {
            // 💡 datetime / date / timeクラスのクラスメソッド
            if &*x.name == "datetime" || &*x.name == "date" || &*x.name == "time" {
                if let Some(v) = py_datetime_class_attr(name) {
                    // 💡 date.todayは日付のみ、datetime.todayは日時
                    if name == "today" && &*x.name == "datetime" {
                        return Some(py_bound_method(name, move |_args, _kwargs| {
                            Value::DateTime(Rc::new(py_now_datetime()))
                        }));
                    }
                    return Some(v);
                }
            }
            if &*x.name == "Path" {
                match name {
                    "cwd" => {
                        return Some(py_bound_method(name, move |_args, _kwargs| {
                            match std::env::current_dir() {
                                Ok(cwd) => Value::Path(Rc::from(cwd.to_string_lossy().as_ref())),
                                Err(e) => py_raise("OSError", &e.to_string()),
                            }
                        }));
                    }
                    "home" => {
                        return Some(py_bound_method(name, move |_args, _kwargs| {
                            match std::env::var_os("HOME") {
                                Some(home) => {
                                    Value::Path(Rc::from(home.to_string_lossy().as_ref()))
                                }
                                None => {
                                    py_raise("RuntimeError", "Could not determine home directory")
                                }
                            }
                        }));
                    }
                    _ => {}
                }
            }
            if &*x.name == "Decimal" && name == "from_float" {
                return Some(py_bound_method(name, move |args, _kwargs| {
                    decimal_value(py_decimal_from_float(py_to_float(&args[0])))
                }));
            }
            if name == "__name__" {
                return Some(Value::Str(x.name.clone()));
            }
            None
        }
        Value::Iter(x) => {
            if name == "__next__" || name == "__iter__" {
                let iter = x.clone();
                let is_iter = name == "__iter__";
                return Some(py_bound_method(name, move |_args, _kwargs| {
                    if is_iter {
                        return Value::Iter(iter.clone());
                    }
                    match (iter.borrow_mut())() {
                        Some(v) => v,
                        None => py_raise("StopIteration", ""),
                    }
                }));
            }
            None
        }
        _ => None,
    }
}

// 💡 2桁ゼロ埋め
pub fn pad2(n: i64) -> String {
    let s = n.to_string();
    if s.len() < 2 {
        format!("0{}", s)
    } else {
        s
    }
}

// 💡 整数の文字列化
pub fn itoa(n: i64) -> String {
    n.to_string()
}

// 📌 文字列・バイト列・数値への変換
pub fn py_to_bytes(v: &Value) -> Vec<u8> {
    match v {
        Value::Bytes(x) => x.as_ref().to_vec(),
        Value::ByteArray(x) => x.borrow().clone(),
        Value::Str(_) => py_raise("TypeError", "string argument without an encoding"),
        Value::List(_) | Value::Tuple(_) => {
            let items = py_iter_items(v);
            let mut out: Vec<u8> = Vec::with_capacity(items.len());
            for e in &items {
                let n = py_to_int64(e);
                if !(0..=255).contains(&n) {
                    py_raise("ValueError", "bytes must be in range(0, 256)");
                }
                out.push(n as u8);
            }
            out
        }
        Value::Int(x) => {
            let n = py_to_int64(&Value::Int(x.clone()));
            if n < 0 {
                py_raise("ValueError", "negative count");
            }
            vec![0u8; n as usize]
        }
        _ => py_raise(
            "TypeError",
            &format!("cannot convert '{}' object to bytes", py_type_name(v)),
        ),
    }
}

// 💡 int変換
pub fn py_to_int_value(v: &Value, base: i64) -> BigInt {
    match v {
        Value::Int(x) => x.as_ref().clone(),
        Value::Bool(x) => BigInt::from_i64(if *x { 1 } else { 0 }),
        Value::Float(x) => {
            if x.is_nan() {
                py_raise("ValueError", "cannot convert float NaN to integer");
            }
            if x.is_infinite() {
                py_raise("OverflowError", "cannot convert float infinity to integer");
            }
            float_trunc_bigint(*x)
        }
        Value::Str(x) => py_parse_int_string(x, base),
        Value::Bytes(x) => py_parse_int_string(&String::from_utf8_lossy(x), base),
        Value::Decimal(x) => {
            let (num, den) = decimal_to_rat(x);
            num.divmod_trunc(&den).0
        }
        _ => py_raise(
            "TypeError",
            &format!(
                "int() argument must be a string, a bytes-like object or a real number, not '{}'",
                py_type_name(v)
            ),
        ),
    }
}

// 💡 floatの切り捨てを任意精度整数にする
pub fn float_trunc_bigint(x: f64) -> BigInt {
    if x.abs() < 9.0e18 {
        return BigInt::from_i64(x as i64);
    }
    let (num, den) = float_ratio(x);
    num.divmod_trunc(&den).0
}

// 💡 int文字列の解析
pub fn py_parse_int_string(s_in: &str, base_in: i64) -> BigInt {
    let orig = s_in;
    let mut s = s_in.trim().replace('_', "");
    let mut neg = false;
    if let Some(rest) = s.strip_prefix('+') {
        s = rest.to_string();
    } else if let Some(rest) = s.strip_prefix('-') {
        neg = true;
        s = rest.to_string();
    }
    let mut base = base_in;
    if base == 0 {
        let lower = s.to_lowercase();
        if lower.starts_with("0x") {
            base = 16;
            s = s[2..].to_string();
        } else if lower.starts_with("0o") {
            base = 8;
            s = s[2..].to_string();
        } else if lower.starts_with("0b") {
            base = 2;
            s = s[2..].to_string();
        } else {
            base = 10;
        }
    } else {
        // 💡 基数に合う接頭辞は読み飛ばす
        let lower = s.to_lowercase();
        if (base == 16 && lower.starts_with("0x"))
            || (base == 8 && lower.starts_with("0o"))
            || (base == 2 && lower.starts_with("0b"))
        {
            s = s[2..].to_string();
        }
    }
    if s.is_empty() {
        py_raise(
            "ValueError",
            &format!(
                "invalid literal for int() with base {}: {}",
                base,
                py_str_repr(orig)
            ),
        );
    }
    // 💡 Unicode数字をASCIIへ寄せる
    let mut normalized = String::new();
    for r in s.chars() {
        if r.is_ascii_alphanumeric() {
            normalized.push(r);
        } else if py_is_decimal_rune(r) {
            // 💡 Nd文字の値はカテゴリ表だけでは分からないため、
            // 💡 よくある全角数字だけ変換する
            if ('０'..='９').contains(&r) {
                normalized.push(char::from_u32('0' as u32 + (r as u32 - '０' as u32)).unwrap_or(r));
            } else {
                normalized.push(r);
            }
        } else {
            py_raise(
                "ValueError",
                &format!(
                    "invalid literal for int() with base {}: {}",
                    base,
                    py_str_repr(orig)
                ),
            );
        }
    }
    if base == 10 && normalized.len() > 4300 {
        py_raise(
            "ValueError",
            "Exceeds the limit (4300 digits) for integer string conversion; use sys.set_int_max_str_digits() to increase the limit",
        );
    }
    match BigInt::from_str_radix(&normalized, base as u32) {
        Some(n) => {
            if neg {
                n.neg()
            } else {
                n
            }
        }
        None => py_raise(
            "ValueError",
            &format!(
                "invalid literal for int() with base {}: {}",
                base,
                py_str_repr(orig)
            ),
        ),
    }
}

// 💡 float変換
pub fn py_convert_float_value(v: &Value) -> f64 {
    match v {
        Value::Float(x) => *x,
        Value::Int(_) | Value::Bool(_) => py_to_float(v),
        Value::Str(x) => py_parse_float_string(x),
        Value::Bytes(x) => py_parse_float_string(&String::from_utf8_lossy(x)),
        Value::Decimal(x) => decimal_to_f64(x),
        _ => py_raise(
            "TypeError",
            &format!(
                "float() argument must be a string or a real number, not '{}'",
                py_type_name(v)
            ),
        ),
    }
}

// 💡 float文字列の解析
pub fn py_parse_float_string(s_in: &str) -> f64 {
    let orig = s_in;
    let s = s_in.replace('_', "").trim().to_string();
    let lower = s.to_lowercase();
    match lower.as_str() {
        "inf" | "+inf" | "infinity" | "+infinity" => {
            return f64::INFINITY;
        }
        "-inf" | "-infinity" => {
            return f64::NEG_INFINITY;
        }
        "nan" | "+nan" | "-nan" => {
            return f64::NAN;
        }
        _ => {}
    }
    // 💡 Go版のParseFloatは16進floatも読む
    let unsigned = lower
        .strip_prefix('+')
        .or_else(|| lower.strip_prefix('-'))
        .unwrap_or(&lower);
    if unsigned.starts_with("0x") {
        if !unsigned.contains('p') {
            py_raise(
                "ValueError",
                &format!("could not convert string to float: {}", py_str_repr(orig)),
            );
        }
        return py_float_from_hex(&s);
    }
    match s.parse::<f64>() {
        Ok(f) => {
            // 💡 Go版は範囲外（無限大化・0化）でエラーになる
            if f.is_infinite() || (f == 0.0 && s.bytes().any(|b| (b'1'..=b'9').contains(&b))) {
                py_raise(
                    "ValueError",
                    &format!("could not convert string to float: {}", py_str_repr(orig)),
                );
            }
            f
        }
        Err(_) => py_raise(
            "ValueError",
            &format!("could not convert string to float: {}", py_str_repr(orig)),
        ),
    }
}

// 📌 組み込み型の生成
pub fn py_construct_builtin_type(name: &str, args: &[Value], kwargs: &Kwargs) -> Value {
    match name {
        "int" => {
            if args.is_empty() {
                return v_int(0);
            }
            if args.len() > 1 {
                let base = py_to_int64(&args[1]);
                return v_int_big(py_to_int_value(&args[0], base));
            }
            v_int_big(py_to_int_value(&args[0], 10))
        }
        "float" => {
            if args.is_empty() {
                return v_float(0.0);
            }
            v_float(py_convert_float_value(&args[0]))
        }
        "str" => {
            if args.is_empty() {
                return v_str("");
            }
            if args.len() >= 2 {
                // 💡 str(bytes, encoding)
                let enc = py_method_arg_str(args, 1, name);
                let mut errors = "strict".to_string();
                if args.len() > 2 {
                    errors = py_method_arg_str(args, 2, name);
                }
                return v_string(py_decode_bytes(&py_to_bytes(&args[0]), &enc, &errors));
            }
            v_string(py_str(&args[0]))
        }
        "bool" => {
            if args.is_empty() {
                return v_bool(false);
            }
            v_bool(py_truthy(&args[0]))
        }
        "list" => {
            if args.is_empty() {
                return v_list(vec![]);
            }
            v_list(py_iter_items(&args[0]))
        }
        "tuple" => {
            if args.is_empty() {
                return v_tuple(vec![]);
            }
            v_tuple(py_iter_items(&args[0]))
        }
        "dict" => {
            let d = Rc::new(RefCell::new(make_dict_data()));
            if !args.is_empty() && !args[0].is_none() {
                match &args[0] {
                    Value::Dict(src) => {
                        let pairs: Vec<(Value, Value)> = {
                            let s = src.borrow();
                            s.keys
                                .iter()
                                .filter_map(|k| {
                                    with_key_id(k, |id| s.vals.get(id).cloned())
                                        .map(|v| (k.clone(), v))
                                })
                                .collect()
                        };
                        let mut dd = d.borrow_mut();
                        for (k, v) in pairs {
                            py_dict_set_data(&mut dd, k, v);
                        }
                    }
                    _ => {
                        // 💡 keys()を持つもの（os.environ等）
                        if py_has_attr(&args[0], "keys") {
                            let keys = py_iter_items(&py_call(
                                &py_attr(&args[0], "keys"),
                                &[],
                                &Vec::new(),
                            ));
                            for k in keys {
                                let v = py_subscript(&args[0], &k);
                                py_dict_set_data(&mut d.borrow_mut(), k, v);
                            }
                        } else {
                            for pair in py_iter_items(&args[0]) {
                                let kv = py_unpack(&pair, 2);
                                py_dict_set_data(&mut d.borrow_mut(), kv[0].clone(), kv[1].clone());
                            }
                        }
                    }
                }
            }
            {
                let mut dd = d.borrow_mut();
                for (k, v) in kwargs {
                    py_dict_set_data(&mut dd, v_string(k.clone()), v.clone());
                }
            }
            Value::Dict(d)
        }
        "set" => {
            if args.is_empty() {
                return wrap_set(make_set_data(vec![], false));
            }
            wrap_set(make_set_data(py_iter_items(&args[0]), false))
        }
        "frozenset" => {
            if args.is_empty() {
                return wrap_set(make_set_data(vec![], true));
            }
            wrap_set(make_set_data(py_iter_items(&args[0]), true))
        }
        "bytes" => {
            if args.is_empty() {
                return v_bytes(vec![]);
            }
            if let Some(s) = args[0].as_str() {
                let mut enc = "utf-8".to_string();
                if args.len() > 1 {
                    enc = py_method_arg_str(args, 1, name);
                }
                let mut errors = "strict".to_string();
                if args.len() > 2 {
                    errors = py_method_arg_str(args, 2, name);
                }
                return v_bytes(py_encode_str(s, &enc, &errors));
            }
            v_bytes(py_to_bytes(&args[0]))
        }
        "bytearray" => {
            if args.is_empty() {
                return Value::ByteArray(Rc::new(RefCell::new(vec![])));
            }
            if let Some(s) = args[0].as_str() {
                let mut enc = "utf-8".to_string();
                if args.len() > 1 {
                    enc = py_method_arg_str(args, 1, name);
                }
                // 💡 Go版はerrors引数を無視する
                return Value::ByteArray(Rc::new(RefCell::new(py_encode_str(s, &enc, "strict"))));
            }
            Value::ByteArray(Rc::new(RefCell::new(py_to_bytes(&args[0]))))
        }
        "range" => py_make_range(args),
        "slice" => {
            let (mut start, mut stop, mut step) = (v_none(), v_none(), v_none());
            if args.len() == 1 {
                stop = args[0].clone();
            } else {
                if !args.is_empty() {
                    start = args[0].clone();
                }
                if args.len() > 1 {
                    stop = args[1].clone();
                }
                if args.len() > 2 {
                    step = args[2].clone();
                }
            }
            Value::Slice(Rc::new(SliceData { start, stop, step }))
        }
        "object" => Value::Obj(Rc::new(RefCell::new(ObjData {
            class: Rc::new(ClassData {
                name: "object".to_string(),
                bases: Vec::new(),
                methods: RefCell::new(HashMap::new()),
                class_vars: Rc::new(RefCell::new(HashMap::new())),
                dataclass_fields: RefCell::new(Vec::new()),
                frozen: std::cell::Cell::new(false),
                builtin: None,
            }),
            fields: HashMap::new(),
        }))),
        "type" => {
            if args.len() == 1 {
                return py_type_of(&args[0]);
            }
            py_raise("TypeError", "type() with 3 arguments is not supported")
        }
        "enumerate" => {
            let items = py_iter_items(&args[0]);
            let mut start: i64 = 0;
            if args.len() > 1 {
                start = py_to_int64(&args[1]);
            }
            if let Some(v) = kw_get(kwargs, "start") {
                start = py_to_int64(v);
            }
            let out: Vec<Value> = items
                .into_iter()
                .enumerate()
                .map(|(i, e)| v_tuple(vec![v_int(start + i as i64), e]))
                .collect();
            v_list(out)
        }
        "zip" => {
            let lists: Vec<Vec<Value>> = args.iter().map(py_iter_items).collect();
            let strict = match kw_get(kwargs, "strict") {
                Some(v) => py_truthy(v),
                None => false,
            };
            if lists.is_empty() {
                return v_list(vec![]);
            }
            let mut n = lists[0].len();
            for l in &lists[1..] {
                if strict && l.len() != n {
                    py_raise("ValueError", "zip() argument lengths differ");
                }
                if l.len() < n {
                    n = l.len();
                }
            }
            let mut out: Vec<Value> = Vec::with_capacity(n);
            for i in 0..n {
                let tuple: Vec<Value> = lists.iter().map(|l| l[i].clone()).collect();
                out.push(v_tuple(tuple));
            }
            v_list(out)
        }
        "reversed" => {
            let mut items = py_iter_items(&args[0]);
            items.reverse();
            v_list(items)
        }
        _ => py_raise("TypeError", &format!("'{}' object is not callable", name)),
    }
}

// 💡 rangeの生成
pub fn py_make_range(args: &[Value]) -> Value {
    let (start, stop, step) = match args.len() {
        1 => (
            BigInt::from_i64(0),
            py_to_big(&args[0]),
            BigInt::from_i64(1),
        ),
        2 => (
            py_to_big(&args[0]),
            py_to_big(&args[1]),
            BigInt::from_i64(1),
        ),
        3 => (
            py_to_big(&args[0]),
            py_to_big(&args[1]),
            py_to_big(&args[2]),
        ),
        _ => py_raise(
            "TypeError",
            &format!("range expected at most 3 arguments, got {}", args.len()),
        ),
    };
    if step.sign == 0 {
        py_raise("ValueError", "range() arg 3 must not be zero");
    }
    Value::Range(Rc::new(RangeData { start, stop, step }))
}
