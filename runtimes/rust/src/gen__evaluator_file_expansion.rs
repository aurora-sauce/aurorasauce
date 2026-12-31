// 📌 生成コード: src/asl/_evaluator_file_expansion.py から gen.py で変換（手編集しない）
#![allow(unused_variables, unused_mut, dead_code, clippy::type_complexity, clippy::never_loop, clippy::needless_return)]
use crate::*;

pub fn asl_init__evaluator_file_expansion() {
    g_set("_evaluator_file_expansion.os", py_module_of("os"));
    g_set("_evaluator_file_expansion.Path", py_attr(&py_module_of("pathlib"), "Path"));
    g_set("_evaluator_file_expansion.AslRuntimeError", py_load_global(&g_get("_evaluator_common.AslRuntimeError"), "AslRuntimeError"));
    g_set("_evaluator_file_expansion._path_suffix", py_load_global(&g_get("_evaluator_common._path_suffix"), "_path_suffix"));
    let t1_class_vars: std::rc::Rc<std::cell::RefCell<std::collections::HashMap<String, Value>>> = std::rc::Rc::new(std::cell::RefCell::new(std::collections::HashMap::new()));
    let t478_class = py_make_class("_FileExpansionMixin", vec![], vec![("_require_extension", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t2_bound = py_bind("_require_extension", &["value", "line", "name"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t2_bound[0].clone());
let v_line = cell(t2_bound[1].clone());
let v_name = cell(t2_bound[2].clone());
let v_extension = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("str")])))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の拡張子は文字列で書いてください"]))]));
}
cell_store(&v_extension, py_call_method_no_kw(&cell_load(&v_value, "value"), "removeprefix", &[v_str(".")]));
if py_truthy(&py_or(&v_bool(!py_truthy(&cell_load(&v_extension, "extension"))), { let v_extension = v_extension.clone(); move || py_or(&v_bool(!py_eq(&cell_load(&v_extension, "extension"), &py_call_method_no_kw(&cell_load(&v_extension, "extension"), "strip", &[]))), { let v_extension = v_extension.clone(); move || py_call_no_kw(&py_builtin("any"), &[{ let v_extension = v_extension.clone(); {
    let v_mark = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&v_str("./\\\u{0}")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t3_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_mark = v_mark.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t3_pull = t3_pull.clone(); let v_extension = v_extension.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t4_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t4_item) = t4_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_mark, t4_item);
                return Some(v_bool(py_contains(&cell_load(&v_extension, "extension"), &cell_load(&v_mark, "mark"))));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }]) }) })) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の拡張子に区切りや点や空白は入れられません"]))]));
}
return cell_load(&v_extension, "extension");
})), ("_path_expansion5", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t5_bound = py_bind("_path_expansion5", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t5_bound[0].clone());
let v_values = cell(t5_bound[1].clone());
let v_line = cell(t5_bound[2].clone());
let v_self = cell(self_value.clone());
let v_base = cell(v_unbound());
let v_error = cell(v_unbound());
let v_extension = cell(v_unbound());
let v_home = cell(v_unbound());
let v_new_name = cell(v_unbound());
let v_parent = cell(v_unbound());
let v_reserved = cell(v_unbound());
let v_stem = cell(v_unbound());
let v_stem_text = cell(v_unbound());
let v_suffix = cell(v_unbound());
let v_target = cell(v_unbound());
let v_target_text = cell(v_unbound());
let v_value = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_valid_file_name")))) {
    cell_store(&v_value, py_subscript(&cell_load(&v_values, "values"), &v_int(0)));
    if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("str")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": is_valid_file_name の名前は文字列で書いてください"]))]));
    }
    if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_value, "value"), "strip", &[]))), { let v_value = v_value.clone(); move || py_or(&v_bool(py_contains(&v_tuple(vec![v_str("."), v_str("..")]), &cell_load(&v_value, "value"))), { let v_value = v_value.clone(); move || py_or(&v_bool(!py_eq(&cell_load(&v_value, "value"), &py_call_method_no_kw(&cell_load(&v_value, "value"), "strip", &[]))), { let v_value = v_value.clone(); move || py_or(&py_call_method_no_kw(&cell_load(&v_value, "value"), "endswith", &[v_str(".")]), { let v_value = v_value.clone(); move || py_or(&py_call_no_kw(&py_builtin("any"), &[{ let v_value = v_value.clone(); {
    let v_mark = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&v_str("/\\<>:\"|?*\u{0}")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t8_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_mark = v_mark.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t8_pull = t8_pull.clone(); let v_value = v_value.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t9_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t9_item) = t9_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_mark, t9_item);
                return Some(v_bool(py_contains(&cell_load(&v_value, "value"), &cell_load(&v_mark, "mark"))));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }]), { let v_value = v_value.clone(); move || py_call_no_kw(&py_builtin("any"), &[{ let v_value = v_value.clone(); {
    let v_mark = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_value, "value")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t6_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_mark = v_mark.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t6_pull = t6_pull.clone(); let v_value = v_value.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t7_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t7_item) = t7_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_mark, t7_item);
                return Some(v_bool(py_compare_op("<", &py_call_no_kw(&py_builtin("ord"), &[cell_load(&v_mark, "mark")]), &v_int(32))));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }]) }) }) }) }) })) {
        return v_bool(false);
    }
    cell_store(&v_stem, py_call_method_no_kw(&py_subscript(&py_call_method_no_kw(&cell_load(&v_value, "value"), "split", &[v_str("."), v_int(1)]), &v_int(0)), "upper", &[]));
    cell_store(&v_reserved, py_bin_op("|", &py_set_literal(vec![v_str("CON"), v_str("PRN"), v_str("AUX"), v_str("NUL")]), &{
    let v_number = cell(v_unbound());
    let v_prefix = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t10_iter = py_iterate(&v_tuple(vec![v_str("COM"), v_str("LPT")]));
    loop {
        let Some(t11_item) = py_iter_next(&t10_iter) else { break; };
        cell_store(&v_prefix, t11_item);
        let t12_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(1), v_int(10)]));
        loop {
            let Some(t13_item) = py_iter_next(&t12_iter) else { break; };
            cell_store(&v_number, t13_item);
            items.push(v_string(py_fstr(&[&py_fstr_value(&cell_load(&v_prefix, "prefix"), 0, ""), &py_fstr_value(&cell_load(&v_number, "number"), 0, "")])));
        }
    }
    py_to_set(&items)
}));
    return v_bool(!py_contains(&cell_load(&v_reserved, "reserved"), &cell_load(&v_stem, "stem")));
}
cell_store(&v_target_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_path", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
cell_store(&v_target, py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &[cell_load(&v_target_text, "target_text")]));
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("expand_home_path")))) {
    if py_truthy(&py_or(&v_bool(py_eq(&cell_load(&v_target_text, "target_text"), &v_str("~"))), { let v_target_text = v_target_text.clone(); move || py_call_method_no_kw(&cell_load(&v_target_text, "target_text"), "startswith", &[v_tuple(vec![v_str("~/"), v_str("~\\")])]) })) {
        let t15_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_home = v_home.clone(); move || {
    cell_store(&v_home, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), "home", &[]));
} }));
        match t15_result {
            Ok(()) => {}
            Err(t16_exc) => {
                let t16_exc = match t16_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t17_matched = false;
                if !t17_matched && py_exc_matches(&t16_exc, &v_tuple(vec![py_builtin("OSError"), py_builtin("RuntimeError")])) {
                    t17_matched = true;
                    py_current_exc_push(t16_exc.clone());
                    cell_store(&v_error, t16_exc.clone());
                    let t18_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ホームフォルダを確かめられません (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))]));
} }));
                    py_current_exc_pop();
                    cell_store(&v_error, v_unbound());
                    if let Err(payload) = t18_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t17_matched {
                    py_raise_value(t16_exc);
                }
            }
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_target_text, "target_text"), &v_str("~")))) {
            return py_call_no_kw(&py_builtin("str"), &[cell_load(&v_home, "home")]);
        }
        return py_call_no_kw(&py_builtin("str"), &[py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &[cell_load(&v_home, "home"), py_subscript(&cell_load(&v_target_text, "target_text"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(2), stop: v_none(), step: v_none() })))])]);
    }
    if py_truthy(&py_call_method_no_kw(&cell_load(&v_target_text, "target_text"), "startswith", &[v_str("~")])) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": expand_home_path は先頭の「~」だけを広げられます（「~名前」の形は書けません）"]))]));
    }
    return cell_load(&v_target_text, "target_text");
}
if py_truthy(&py_or(&v_bool(!py_truthy(&py_attr(&cell_load(&v_target, "target"), "name"))), { let v_target = v_target.clone(); move || v_bool(py_contains(&v_tuple(vec![v_str("."), v_str("..")]), &py_attr(&cell_load(&v_target, "target"), "name"))) })) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のパスには名前が必要です"]))]));
}
cell_store(&v_parent, py_call_no_kw(&py_builtin("str"), &[py_attr(&cell_load(&v_target, "target"), "parent")]));
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("ensure_extension")))) {
    cell_store(&v_extension, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_extension", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    if py_truthy(&v_bool(py_eq(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion._path_suffix"), "_path_suffix"), &[cell_load(&v_target, "target")]), &v_string(py_fstr(&[".", &py_fstr_value(&cell_load(&v_extension, "extension"), 0, "")]))))) {
        return cell_load(&v_target_text, "target_text");
    }
    cell_store(&v_base, cell_load(&v_target_text, "target_text"));
    if py_truthy(&py_call_method_no_kw(&py_attr(&cell_load(&v_target, "target"), "name"), "endswith", &[v_str(".")])) {
        cell_store(&v_base, py_subscript(&cell_load(&v_target_text, "target_text"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_unary("-", &v_int(1)), step: v_none() }))));
    }
    return v_string(py_fstr(&[&py_fstr_value(&cell_load(&v_base, "base"), 0, ""), ".", &py_fstr_value(&cell_load(&v_extension, "extension"), 0, "")]));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("remove_extension")))) {
    cell_store(&v_stem, py_attr(&cell_load(&v_target, "target"), "stem"));
    if py_truthy(&py_and(&v_bool(!py_truthy(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion._path_suffix"), "_path_suffix"), &[cell_load(&v_target, "target")]))), { let v_target = v_target.clone(); move || py_and(&py_call_method_no_kw(&py_attr(&cell_load(&v_target, "target"), "name"), "endswith", &[v_str(".")]), { let v_target = v_target.clone(); move || v_bool(!py_contains(&v_tuple(vec![v_str("."), v_str("..")]), &py_attr(&cell_load(&v_target, "target"), "name"))) }) })) {
        cell_store(&v_stem, py_subscript(&py_attr(&cell_load(&v_target, "target"), "name"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_unary("-", &v_int(1)), step: v_none() }))));
    }
    return py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_parent, "parent"), &v_str(".")))), { let v_stem = v_stem.clone(); move || cell_load(&v_stem, "stem") }, { let v_parent = v_parent.clone(); let v_stem = v_stem.clone(); move || py_call_no_kw(&py_builtin("str"), &[py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &[cell_load(&v_parent, "parent"), cell_load(&v_stem, "stem")])]) });
}
cell_store(&v_stem_text, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_stem_text, "stem_text"), py_builtin("str")])))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": with_path_stem の名前は文字列で書いてください"]))]));
}
if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_stem_text, "stem_text"), "strip", &[]))), { let v_stem_text = v_stem_text.clone(); move || py_or(&v_bool(py_contains(&v_tuple(vec![v_str("."), v_str("..")]), &cell_load(&v_stem_text, "stem_text"))), { let v_stem_text = v_stem_text.clone(); move || py_or(&v_bool(!py_eq(&cell_load(&v_stem_text, "stem_text"), &py_call_method_no_kw(&cell_load(&v_stem_text, "stem_text"), "strip", &[]))), { let v_stem_text = v_stem_text.clone(); move || py_or(&py_call_method_no_kw(&cell_load(&v_stem_text, "stem_text"), "endswith", &[v_str(".")]), { let v_stem_text = v_stem_text.clone(); move || py_call_no_kw(&py_builtin("any"), &[{ let v_stem_text = v_stem_text.clone(); {
    let v_mark = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&v_str("/\\\u{0}")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t19_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_mark = v_mark.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t19_pull = t19_pull.clone(); let v_stem_text = v_stem_text.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t20_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t20_item) = t20_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_mark, t20_item);
                return Some(v_bool(py_contains(&cell_load(&v_stem_text, "stem_text"), &cell_load(&v_mark, "mark"))));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }]) }) }) }) })) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": with_path_stem の名前に区切りは入れられません"]))]));
}
cell_store(&v_suffix, py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion._path_suffix"), "_path_suffix"), &[cell_load(&v_target, "target")]));
if py_truthy(&py_and(&v_bool(!py_truthy(&cell_load(&v_suffix, "suffix"))), { let v_target = v_target.clone(); move || py_and(&py_call_method_no_kw(&py_attr(&cell_load(&v_target, "target"), "name"), "endswith", &[v_str(".")]), { let v_target = v_target.clone(); move || v_bool(!py_contains(&v_tuple(vec![v_str("."), v_str("..")]), &py_attr(&cell_load(&v_target, "target"), "name"))) }) })) {
    cell_store(&v_suffix, v_str("."));
}
cell_store(&v_new_name, v_string(py_fstr(&[&py_fstr_value(&cell_load(&v_stem_text, "stem_text"), 0, ""), &py_fstr_value(&cell_load(&v_suffix, "suffix"), 0, "")])));
return py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_parent, "parent"), &v_str(".")))), { let v_new_name = v_new_name.clone(); move || cell_load(&v_new_name, "new_name") }, { let v_parent = v_parent.clone(); let v_new_name = v_new_name.clone(); move || py_call_no_kw(&py_builtin("str"), &[py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &[cell_load(&v_parent, "parent"), cell_load(&v_new_name, "new_name")])]) });
})), ("_file_expansion5", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t21_bound = py_bind("_file_expansion5", &["name", "values", "path", "path_text", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t21_bound[0].clone());
let v_values = cell(t21_bound[1].clone());
let v_path = cell(t21_bound[2].clone());
let v_path_text = cell(t21_bound[3].clone());
let v_line = cell(t21_bound[4].clone());
let v_self = cell(self_value.clone());
let v_entries = cell(v_unbound());
let v_error = cell(v_unbound());
let v_extension = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_path, "path"), "is_dir", &[])))) {
    if py_truthy(&py_or(&py_call_method_no_kw(&cell_load(&v_path, "path"), "is_symlink", &[]), { let v_path = v_path.clone(); move || py_call_method_no_kw(&cell_load(&v_path, "path"), "exists", &[]) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダではありません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))]));
    }
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダが見つかりません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))]));
}
let t23_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_entries = v_entries.clone(); let v_path = v_path.clone(); move || {
    cell_store(&v_entries, py_call_no_kw(&py_builtin("list"), &[py_call_method_no_kw(&cell_load(&v_path, "path"), "iterdir", &[])]));
} }));
match t23_result {
    Ok(()) => {}
    Err(t24_exc) => {
        let t24_exc = match t24_exc.downcast::<Value>() {
            Ok(boxed) => *boxed,
            Err(payload) => std::panic::resume_unwind(payload),
        };
        let mut t25_matched = false;
        if !t25_matched && py_exc_matches(&t24_exc, &py_builtin("OSError")) {
            t25_matched = true;
            py_current_exc_push(t24_exc.clone());
            cell_store(&v_error, t24_exc.clone());
            let t26_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダの一覧を読めません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))]));
} }));
            py_current_exc_pop();
            cell_store(&v_error, v_unbound());
            if let Err(payload) = t26_hresult {
                std::panic::resume_unwind(payload);
            }
        }
        if !t25_matched {
            py_raise_value(t24_exc);
        }
    }
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_entries")))) {
    return py_call_no_kw(&py_builtin("len"), &[cell_load(&v_entries, "entries")]);
}
cell_store(&v_extension, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_extension", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
return py_call_no_kw(&py_builtin("sorted"), &[{ let v_entries = v_entries.clone(); let v_extension = v_extension.clone(); {
    let v_entry = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_entries, "entries")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t27_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_entry = v_entry.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t27_pull = t27_pull.clone(); let v_entries = v_entries.clone(); let v_extension = v_extension.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t28_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t28_item) = t28_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_entry, t28_item);
                if !(py_truthy(&py_and(&py_call_method_no_kw(&cell_load(&v_entry, "entry"), "is_file", &[]), { let v_entry = v_entry.clone(); let v_extension = v_extension.clone(); move || py_and(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_entry, "entry"), "is_symlink", &[]))), { let v_entry = v_entry.clone(); let v_extension = v_extension.clone(); move || v_bool(py_eq(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion._path_suffix"), "_path_suffix"), &[cell_load(&v_entry, "entry")]), &v_string(py_fstr(&[".", &py_fstr_value(&cell_load(&v_extension, "extension"), 0, "")])))) }) }))) { continue; }
                return Some(py_attr(&cell_load(&v_entry, "entry"), "name"));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }]);
})), ("_path_expansion6", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t29_bound = py_bind("_path_expansion6", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t29_bound[0].clone());
let v_values = cell(t29_bound[1].clone());
let v_line = cell(t29_bound[2].clone());
let v_self = cell(self_value.clone());
let v_candidate = cell(v_unbound());
let v_candidate_name = cell(v_unbound());
let v_cleaned = cell(v_unbound());
let v_dot = cell(v_unbound());
let v_error = cell(v_unbound());
let v_head = cell(v_unbound());
let v_home = cell(v_unbound());
let v_new_name = cell(v_unbound());
let v_normalized = cell(v_unbound());
let v_number = cell(v_unbound());
let v_other_text = cell(v_unbound());
let v_parent = cell(v_unbound());
let v_relative = cell(v_unbound());
let v_reserved = cell(v_unbound());
let v_rest = cell(v_unbound());
let v_stem = cell(v_unbound());
let v_suffix = cell(v_unbound());
let v_target = cell(v_unbound());
let v_target_text = cell(v_unbound());
let v_value = cell(v_unbound());
py_run_func({ let v_candidate = v_candidate.clone(); let v_candidate_name = v_candidate_name.clone(); let v_cleaned = v_cleaned.clone(); let v_dot = v_dot.clone(); let v_error = v_error.clone(); let v_head = v_head.clone(); let v_home = v_home.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_new_name = v_new_name.clone(); let v_normalized = v_normalized.clone(); let v_number = v_number.clone(); let v_other_text = v_other_text.clone(); let v_parent = v_parent.clone(); let v_relative = v_relative.clone(); let v_reserved = v_reserved.clone(); let v_rest = v_rest.clone(); let v_self = v_self.clone(); let v_stem = v_stem.clone(); let v_suffix = v_suffix.clone(); let v_target = v_target.clone(); let v_target_text = v_target_text.clone(); let v_value = v_value.clone(); let v_values = v_values.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("sanitize_file_name")))) {
        cell_store(&v_value, py_subscript(&cell_load(&v_values, "values"), &v_int(0)));
        if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("str")])))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": sanitize_file_name の名前は文字列で書いてください"]))]));
        }
        cell_store(&v_cleaned, py_call_method_no_kw(&py_call_method_no_kw(&v_str(""), "join", &[{ let v_value = v_value.clone(); {
    let v_mark = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_value, "value")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t30_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_mark = v_mark.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t30_pull = t30_pull.clone(); let v_value = v_value.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t31_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t31_item) = t31_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_mark, t31_item);
                return Some(py_cond(py_truthy(&py_or(&v_bool(py_contains(&v_str("/\\<>:\"|?*"), &cell_load(&v_mark, "mark"))), { let v_mark = v_mark.clone(); move || v_bool(py_compare_op("<", &py_call_no_kw(&py_builtin("ord"), &[cell_load(&v_mark, "mark")]), &v_int(32))) })), move || v_str("_"), { let v_mark = v_mark.clone(); move || cell_load(&v_mark, "mark") }));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }]), "strip", &[]));
        cell_store(&v_cleaned, py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_cleaned, "cleaned"), "rstrip", &[v_str(". ")]), "strip", &[]));
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str(""), v_str("."), v_str("..")]), &cell_load(&v_cleaned, "cleaned")))) {
            signal_return(v_str("_"));
        }
        cell_store(&v_stem, py_call_method_no_kw(&py_subscript(&py_call_method_no_kw(&cell_load(&v_cleaned, "cleaned"), "split", &[v_str("."), v_int(1)]), &v_int(0)), "upper", &[]));
        cell_store(&v_reserved, py_bin_op("|", &py_set_literal(vec![v_str("CON"), v_str("PRN"), v_str("AUX"), v_str("NUL")]), &{
    let v_number = cell(v_unbound());
    let v_prefix = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t32_iter = py_iterate(&v_tuple(vec![v_str("COM"), v_str("LPT")]));
    loop {
        let Some(t33_item) = py_iter_next(&t32_iter) else { break; };
        cell_store(&v_prefix, t33_item);
        let t34_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(1), v_int(10)]));
        loop {
            let Some(t35_item) = py_iter_next(&t34_iter) else { break; };
            cell_store(&v_number, t35_item);
            items.push(v_string(py_fstr(&[&py_fstr_value(&cell_load(&v_prefix, "prefix"), 0, ""), &py_fstr_value(&cell_load(&v_number, "number"), 0, "")])));
        }
    }
    py_to_set(&items)
}));
        if py_truthy(&v_bool(py_contains(&cell_load(&v_reserved, "reserved"), &cell_load(&v_stem, "stem")))) {
            let t36_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_cleaned, "cleaned"), "partition", &[v_str(".")]), 3);
            cell_store(&v_head, t36_unpack[0].clone());
            cell_store(&v_dot, t36_unpack[1].clone());
            cell_store(&v_rest, t36_unpack[2].clone());
            cell_store(&v_cleaned, v_string(py_fstr(&[&py_fstr_value(&cell_load(&v_head, "head"), 0, ""), "_", &py_fstr_value(&cell_load(&v_dot, "dot"), 0, ""), &py_fstr_value(&cell_load(&v_rest, "rest"), 0, "")])));
        }
        signal_return(cell_load(&v_cleaned, "cleaned"));
    }
    cell_store(&v_target_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_path", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    cell_store(&v_target, py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &[cell_load(&v_target_text, "target_text")]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_same_entry")))) {
        cell_store(&v_other_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_path", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        let t38_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_target = v_target.clone(); let v_other_text = v_other_text.clone(); move || {
    signal_return(py_call_method_no_kw(&py_attr(&py_load_global(&g_get("_evaluator_file_expansion.os"), "os"), "path"), "samefile", &[cell_load(&v_target, "target"), py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &[cell_load(&v_other_text, "other_text")])]));
} }));
        match t38_result {
            Ok(()) => {}
            Err(t39_exc) => {
                let t39_exc = match t39_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t40_matched = false;
                if !t40_matched && py_exc_matches(&t39_exc, &py_builtin("OSError")) {
                    t40_matched = true;
                    py_current_exc_push(t39_exc.clone());
                    let t41_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
    signal_return(v_bool(false));
}));
                    py_current_exc_pop();
                    if let Err(payload) = t41_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t40_matched {
                    py_raise_value(t39_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("contract_home_path")))) {
        if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_target, "target"), "is_absolute", &[])))) {
            signal_return(cell_load(&v_target_text, "target_text"));
        }
        cell_store(&v_normalized, py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &[py_call_method_no_kw(&py_attr(&py_load_global(&g_get("_evaluator_file_expansion.os"), "os"), "path"), "normpath", &[cell_load(&v_target_text, "target_text")])]));
        let t43_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_home = v_home.clone(); move || {
    cell_store(&v_home, py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &[py_call_method_no_kw(&py_attr(&py_load_global(&g_get("_evaluator_file_expansion.os"), "os"), "path"), "normpath", &[py_call_no_kw(&py_builtin("str"), &[py_call_method_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), "home", &[])])])]));
} }));
        match t43_result {
            Ok(()) => {}
            Err(t44_exc) => {
                let t44_exc = match t44_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t45_matched = false;
                if !t45_matched && py_exc_matches(&t44_exc, &v_tuple(vec![py_builtin("OSError"), py_builtin("RuntimeError")])) {
                    t45_matched = true;
                    py_current_exc_push(t44_exc.clone());
                    cell_store(&v_error, t44_exc.clone());
                    let t46_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ホームフォルダを確かめられません (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))]));
} }));
                    py_current_exc_pop();
                    cell_store(&v_error, v_unbound());
                    if let Err(payload) = t46_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t45_matched {
                    py_raise_value(t44_exc);
                }
            }
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_normalized, "normalized"), &cell_load(&v_home, "home")))) {
            signal_return(v_str("~"));
        }
        let t48_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_relative = v_relative.clone(); let v_normalized = v_normalized.clone(); let v_home = v_home.clone(); move || {
    cell_store(&v_relative, py_call_method_no_kw(&cell_load(&v_normalized, "normalized"), "relative_to", &[cell_load(&v_home, "home")]));
} }));
        match t48_result {
            Ok(()) => {}
            Err(t49_exc) => {
                let t49_exc = match t49_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t50_matched = false;
                if !t50_matched && py_exc_matches(&t49_exc, &py_builtin("ValueError")) {
                    t50_matched = true;
                    py_current_exc_push(t49_exc.clone());
                    let t51_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_target_text = v_target_text.clone(); move || {
    signal_return(cell_load(&v_target_text, "target_text"));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t51_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t50_matched {
                    py_raise_value(t49_exc);
                }
            }
        }
        signal_return(py_call_no_kw(&py_builtin("str"), &[py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &[v_str("~"), cell_load(&v_relative, "relative")])]));
    }
    if py_truthy(&py_or(&v_bool(!py_truthy(&py_attr(&cell_load(&v_target, "target"), "name"))), { let v_target = v_target.clone(); move || v_bool(py_contains(&v_tuple(vec![v_str("."), v_str("..")]), &py_attr(&cell_load(&v_target, "target"), "name"))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のパスには名前が必要です"]))]));
    }
    cell_store(&v_parent, py_call_no_kw(&py_builtin("str"), &[py_attr(&cell_load(&v_target, "target"), "parent")]));
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("lower_path_extension"), v_str("upper_path_extension")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion._path_suffix"), "_path_suffix"), &[cell_load(&v_target, "target")])))) {
            signal_return(cell_load(&v_target_text, "target_text"));
        }
        cell_store(&v_suffix, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("lower_path_extension")))), { let v_target = v_target.clone(); move || py_call_method_no_kw(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion._path_suffix"), "_path_suffix"), &[cell_load(&v_target, "target")]), "lower", &[]) }, { let v_target = v_target.clone(); move || py_call_method_no_kw(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion._path_suffix"), "_path_suffix"), &[cell_load(&v_target, "target")]), "upper", &[]) }));
        cell_store(&v_new_name, v_string(py_fstr(&[&py_fstr_value(&py_attr(&cell_load(&v_target, "target"), "stem"), 0, ""), &py_fstr_value(&cell_load(&v_suffix, "suffix"), 0, "")])));
        signal_return(py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_parent, "parent"), &v_str(".")))), { let v_new_name = v_new_name.clone(); move || cell_load(&v_new_name, "new_name") }, { let v_parent = v_parent.clone(); let v_new_name = v_new_name.clone(); move || py_call_no_kw(&py_builtin("str"), &[py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &[cell_load(&v_parent, "parent"), cell_load(&v_new_name, "new_name")])]) }));
    }
    if py_truthy(&py_and(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_target, "target"), "is_symlink", &[]))), { let v_target = v_target.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_target, "target"), "exists", &[]))) })) {
        signal_return(cell_load(&v_target_text, "target_text"));
    }
    cell_store(&v_stem, py_attr(&cell_load(&v_target, "target"), "stem"));
    cell_store(&v_suffix, py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion._path_suffix"), "_path_suffix"), &[cell_load(&v_target, "target")]));
    if py_truthy(&py_and(&v_bool(!py_truthy(&cell_load(&v_suffix, "suffix"))), { let v_target = v_target.clone(); move || py_and(&py_call_method_no_kw(&py_attr(&cell_load(&v_target, "target"), "name"), "endswith", &[v_str(".")]), { let v_target = v_target.clone(); move || v_bool(!py_contains(&v_tuple(vec![v_str("."), v_str("..")]), &py_attr(&cell_load(&v_target, "target"), "name"))) }) })) {
        cell_store(&v_stem, py_subscript(&py_attr(&cell_load(&v_target, "target"), "name"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_unary("-", &v_int(1)), step: v_none() }))));
        cell_store(&v_suffix, v_str("."));
    }
    cell_store(&v_number, v_int(1));
    while py_truthy(&v_bool(true)) {
        cell_store(&v_candidate_name, v_string(py_fstr(&[&py_fstr_value(&cell_load(&v_stem, "stem"), 0, ""), "-", &py_fstr_value(&cell_load(&v_number, "number"), 0, ""), &py_fstr_value(&cell_load(&v_suffix, "suffix"), 0, "")])));
        cell_store(&v_candidate, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_parent, "parent"), &v_str(".")))), { let v_candidate_name = v_candidate_name.clone(); move || py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &[cell_load(&v_candidate_name, "candidate_name")]) }, { let v_parent = v_parent.clone(); let v_candidate_name = v_candidate_name.clone(); move || py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &[cell_load(&v_parent, "parent"), cell_load(&v_candidate_name, "candidate_name")]) }));
        if py_truthy(&py_and(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_candidate, "candidate"), "is_symlink", &[]))), { let v_candidate = v_candidate.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_candidate, "candidate"), "exists", &[]))) })) {
            signal_return(py_call_no_kw(&py_builtin("str"), &[cell_load(&v_candidate, "candidate")]));
        }
        cell_store(&v_number, py_aug_assign("+", &cell_load(&v_number, "number"), &v_int(1)));
    }
} })
})), ("_file_expansion6", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t53_bound = py_bind("_file_expansion6", &["name", "path", "path_text", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t53_bound[0].clone());
let v_path = cell(t53_bound[1].clone());
let v_path_text = cell(t53_bound[2].clone());
let v_line = cell(t53_bound[3].clone());
let v_self = cell(self_value.clone());
let v_counts = cell(v_unbound());
let v_entries = cell(v_unbound());
let v_entry = cell(v_unbound());
let v_error = cell(v_unbound());
let v_extension = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_path, "path"), "is_dir", &[])))) {
    if py_truthy(&py_or(&py_call_method_no_kw(&cell_load(&v_path, "path"), "is_symlink", &[]), { let v_path = v_path.clone(); move || py_call_method_no_kw(&cell_load(&v_path, "path"), "exists", &[]) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダではありません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))]));
    }
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダが見つかりません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))]));
}
let t55_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_entries = v_entries.clone(); let v_path = v_path.clone(); move || {
    cell_store(&v_entries, py_call_no_kw(&py_builtin("list"), &[py_call_method_no_kw(&cell_load(&v_path, "path"), "iterdir", &[])]));
} }));
match t55_result {
    Ok(()) => {}
    Err(t56_exc) => {
        let t56_exc = match t56_exc.downcast::<Value>() {
            Ok(boxed) => *boxed,
            Err(payload) => std::panic::resume_unwind(payload),
        };
        let mut t57_matched = false;
        if !t57_matched && py_exc_matches(&t56_exc, &py_builtin("OSError")) {
            t57_matched = true;
            py_current_exc_push(t56_exc.clone());
            cell_store(&v_error, t56_exc.clone());
            let t58_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダの一覧を読めません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))]));
} }));
            py_current_exc_pop();
            cell_store(&v_error, v_unbound());
            if let Err(payload) = t58_hresult {
                std::panic::resume_unwind(payload);
            }
        }
        if !t57_matched {
            py_raise_value(t56_exc);
        }
    }
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("list_hidden_entries")))) {
    return py_call_no_kw(&py_builtin("sorted"), &[{ let v_entries = v_entries.clone(); {
    let v_entry = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_entries, "entries")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t59_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_entry = v_entry.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t59_pull = t59_pull.clone(); let v_entries = v_entries.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t60_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t60_item) = t60_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_entry, t60_item);
                if !(py_truthy(&py_call_method_no_kw(&py_attr(&cell_load(&v_entry, "entry"), "name"), "startswith", &[v_str(".")]))) { continue; }
                return Some(py_attr(&cell_load(&v_entry, "entry"), "name"));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("list_symlinks")))) {
    return py_call_no_kw(&py_builtin("sorted"), &[{ let v_entries = v_entries.clone(); {
    let v_entry = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_entries, "entries")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t61_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_entry = v_entry.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t61_pull = t61_pull.clone(); let v_entries = v_entries.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t62_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t62_item) = t62_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_entry, t62_item);
                if !(py_truthy(&py_call_method_no_kw(&cell_load(&v_entry, "entry"), "is_symlink", &[]))) { continue; }
                return Some(py_attr(&cell_load(&v_entry, "entry"), "name"));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_files")))) {
    return py_call_no_kw(&py_builtin("sum"), &[{ let v_entries = v_entries.clone(); {
    let v_entry = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_entries, "entries")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t63_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_entry = v_entry.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t63_pull = t63_pull.clone(); let v_entries = v_entries.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t64_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t64_item) = t64_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_entry, t64_item);
                if !(py_truthy(&py_and(&py_call_method_no_kw(&cell_load(&v_entry, "entry"), "is_file", &[]), { let v_entry = v_entry.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_entry, "entry"), "is_symlink", &[]))) }))) { continue; }
                return Some(v_int(1));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_folders")))) {
    return py_call_no_kw(&py_builtin("sum"), &[{ let v_entries = v_entries.clone(); {
    let v_entry = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_entries, "entries")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t65_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_entry = v_entry.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t65_pull = t65_pull.clone(); let v_entries = v_entries.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t66_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t66_item) = t66_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_entry, t66_item);
                if !(py_truthy(&py_and(&py_call_method_no_kw(&cell_load(&v_entry, "entry"), "is_dir", &[]), { let v_entry = v_entry.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_entry, "entry"), "is_symlink", &[]))) }))) { continue; }
                return Some(v_int(1));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }]);
}
cell_store(&v_counts, py_dict_literal(vec![]));
let t67_iter = py_iterate(&cell_load(&v_entries, "entries"));
loop {
    let Some(t69_item) = py_iter_next(&t67_iter) else { break; };
    cell_store(&v_entry, t69_item);
    if py_truthy(&py_and(&py_call_method_no_kw(&cell_load(&v_entry, "entry"), "is_file", &[]), { let v_entry = v_entry.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_entry, "entry"), "is_symlink", &[]))) })) {
        cell_store(&v_extension, py_call_method_no_kw(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion._path_suffix"), "_path_suffix"), &[cell_load(&v_entry, "entry")]), "removeprefix", &[v_str(".")]));
        py_set_item(&cell_load(&v_counts, "counts"), &cell_load(&v_extension, "extension"), &py_bin_op("+", &py_call_method_no_kw(&cell_load(&v_counts, "counts"), "get", &[cell_load(&v_extension, "extension"), v_int(0)]), &v_int(1)));
    }
}
return { let v_counts = v_counts.clone(); {
    let v_key = cell(v_unbound());
    let result = v_dict();
    let t70_iter = py_iterate(&py_call_no_kw(&py_builtin("sorted"), &[cell_load(&v_counts, "counts")]));
    loop {
        let Some(t71_item) = py_iter_next(&t70_iter) else { break; };
        cell_store(&v_key, t71_item);
        py_dict_set(&result, &cell_load(&v_key, "key"), &py_subscript(&cell_load(&v_counts, "counts"), &cell_load(&v_key, "key")));
    }
    result
} };
})), ("_path_expansion7", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t72_bound = py_bind("_path_expansion7", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t72_bound[0].clone());
let v_values = cell(t72_bound[1].clone());
let v_line = cell(t72_bound[2].clone());
let v_self = cell(self_value.clone());
let v_limit = cell(v_unbound());
let v_normalized = cell(v_unbound());
let v_normalized_path = cell(v_unbound());
let v_other = cell(v_unbound());
let v_other_normalized = cell(v_unbound());
let v_other_text = cell(v_unbound());
let v_part = cell(v_unbound());
let v_parts = cell(v_unbound());
let v_position = cell(v_unbound());
let v_target = cell(v_unbound());
let v_target_text = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_target_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_path", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
cell_store(&v_target, py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &[cell_load(&v_target_text, "target_text")]));
cell_store(&v_normalized, py_call_method_no_kw(&py_attr(&py_load_global(&g_get("_evaluator_file_expansion.os"), "os"), "path"), "normpath", &[cell_load(&v_target_text, "target_text")]));
cell_store(&v_normalized_path, py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &[cell_load(&v_normalized, "normalized")]));
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("has_same_extension"), v_str("has_same_folder")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_other_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_path", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    cell_store(&v_other, py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &[cell_load(&v_other_text, "other_text")]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("has_same_extension")))) {
        return v_bool(py_eq(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion._path_suffix"), "_path_suffix"), &[cell_load(&v_target, "target")]), &py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion._path_suffix"), "_path_suffix"), &[cell_load(&v_other, "other")])));
    }
    if py_truthy(&v_bool(!py_eq(&py_call_method_no_kw(&cell_load(&v_target, "target"), "is_absolute", &[]), &py_call_method_no_kw(&cell_load(&v_other, "other"), "is_absolute", &[])))) {
        return v_bool(false);
    }
    cell_store(&v_other_normalized, py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &[py_call_method_no_kw(&py_attr(&py_load_global(&g_get("_evaluator_file_expansion.os"), "os"), "path"), "normpath", &[cell_load(&v_other_text, "other_text")])]));
    return v_bool(py_eq(&py_call_no_kw(&py_builtin("str"), &[py_attr(&cell_load(&v_normalized_path, "normalized_path"), "parent")]), &py_call_no_kw(&py_builtin("str"), &[py_attr(&cell_load(&v_other_normalized, "other_normalized"), "parent")])));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("parent_path")))) {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_normalized, "normalized"), &v_str(".")))) {
        return v_str(".");
    }
    return py_call_no_kw(&py_builtin("str"), &[py_attr(&cell_load(&v_normalized_path, "normalized_path"), "parent")]);
}
cell_store(&v_parts, { let v_normalized_path = v_normalized_path.clone(); {
    let v_part = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t73_iter = py_iterate(&py_attr(&cell_load(&v_normalized_path, "normalized_path"), "parts"));
    loop {
        let Some(t74_item) = py_iter_next(&t73_iter) else { break; };
        cell_store(&v_part, t74_item);
        if py_truthy(&v_bool(!py_eq(&cell_load(&v_part, "part"), &py_attr(&cell_load(&v_normalized_path, "normalized_path"), "anchor")))) {
            items.push(cell_load(&v_part, "part"));
        }
    }
    v_list(items)
} });
if py_truthy(&v_bool(py_eq(&cell_load(&v_normalized, "normalized"), &v_str(".")))) {
    cell_store(&v_parts, v_list(vec![]));
}
cell_store(&v_position, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("位置")]));
cell_store(&v_limit, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("insert_path_part")))), { let v_parts = v_parts.clone(); move || py_call_no_kw(&py_builtin("len"), &[cell_load(&v_parts, "parts")]) }, { let v_parts = v_parts.clone(); move || py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_parts, "parts")]), &v_int(1)) }));
if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_position, "position"), &v_int(0))), { let v_position = v_position.clone(); let v_limit = v_limit.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_position, "position"), &cell_load(&v_limit, "limit"))) })) {
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_limit, "limit"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のパスには取り除ける部分がありません"]))]));
    }
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の位置が範囲外です（0 から ", &py_fstr_value(&cell_load(&v_limit, "limit"), 0, ""), " までです）"]))]));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("remove_path_part")))) {
    py_del_item(&cell_load(&v_parts, "parts"), &cell_load(&v_position, "position"));
} else {
    cell_store(&v_part, py_subscript(&cell_load(&v_values, "values"), &v_int(2)));
    if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_part, "part"), py_builtin("str")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の部分は文字列で書いてください"]))]));
    }
    if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_part, "part"), "strip", &[]))), { let v_part = v_part.clone(); move || py_or(&v_bool(py_contains(&v_tuple(vec![v_str("."), v_str("..")]), &cell_load(&v_part, "part"))), { let v_part = v_part.clone(); move || py_or(&v_bool(!py_eq(&cell_load(&v_part, "part"), &py_call_method_no_kw(&cell_load(&v_part, "part"), "strip", &[]))), { let v_part = v_part.clone(); move || py_call_no_kw(&py_builtin("any"), &[{ let v_part = v_part.clone(); {
    let v_mark = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&v_str("/\\\u{0}")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t75_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_mark = v_mark.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t75_pull = t75_pull.clone(); let v_part = v_part.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t76_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t76_item) = t76_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_mark, t76_item);
                return Some(v_bool(py_contains(&cell_load(&v_part, "part"), &cell_load(&v_mark, "mark"))));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }]) }) }) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の部分に区切りは入れられません"]))]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("insert_path_part")))) {
        let _ = py_call_method_no_kw(&cell_load(&v_parts, "parts"), "insert", &[cell_load(&v_position, "position"), cell_load(&v_part, "part")]);
    } else {
        py_set_item(&cell_load(&v_parts, "parts"), &cell_load(&v_position, "position"), &cell_load(&v_part, "part"));
    }
}
if py_truthy(&py_attr(&cell_load(&v_normalized_path, "normalized_path"), "anchor")) {
    return py_call_no_kw(&py_builtin("str"), &[py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &py_arg_list(vec![ArgPart::Arg(py_attr(&cell_load(&v_normalized_path, "normalized_path"), "anchor")), ArgPart::Star(cell_load(&v_parts, "parts"))]))]);
}
return py_cond(py_truthy(&cell_load(&v_parts, "parts")), { let v_parts = v_parts.clone(); move || py_call_no_kw(&py_builtin("str"), &[py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &py_arg_list(vec![ArgPart::Star(cell_load(&v_parts, "parts"))]))]) }, move || v_str("."));
})), ("_file_expansion7", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t77_bound = py_bind("_file_expansion7", &["name", "values", "path", "path_text", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t77_bound[0].clone());
let v_values = cell(t77_bound[1].clone());
let v_path = cell(t77_bound[2].clone());
let v_path_text = cell(t77_bound[3].clone());
let v_line = cell(t77_bound[4].clone());
let v_self = cell(self_value.clone());
let v_entries = cell(v_unbound());
let v_entry = cell(v_unbound());
let v_error = cell(v_unbound());
let v_other = cell(v_unbound());
let v_other_text = cell(v_unbound());
let v_target = cell(v_unbound());
let v_target_text = cell(v_unbound());
let v_total = cell(v_unbound());
py_run_func({ let v_entries = v_entries.clone(); let v_entry = v_entry.clone(); let v_error = v_error.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_other = v_other.clone(); let v_other_text = v_other_text.clone(); let v_path = v_path.clone(); let v_path_text = v_path_text.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_target_text = v_target_text.clone(); let v_total = v_total.clone(); let v_values = v_values.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_regular_file")))) {
        let t79_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_path = v_path.clone(); move || {
    signal_return(py_and(&py_call_method_no_kw(&cell_load(&v_path, "path"), "is_file", &[]), { let v_path = v_path.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_path, "path"), "is_symlink", &[]))) }));
} }));
        match t79_result {
            Ok(()) => {}
            Err(t80_exc) => {
                let t80_exc = match t80_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t81_matched = false;
                if !t81_matched && py_exc_matches(&t80_exc, &py_builtin("OSError")) {
                    t81_matched = true;
                    py_current_exc_push(t80_exc.clone());
                    let t82_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
    signal_return(v_bool(false));
}));
                    py_current_exc_pop();
                    if let Err(payload) = t82_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t81_matched {
                    py_raise_value(t80_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_regular_folder")))) {
        let t84_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_path = v_path.clone(); move || {
    signal_return(py_and(&py_call_method_no_kw(&cell_load(&v_path, "path"), "is_dir", &[]), { let v_path = v_path.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_path, "path"), "is_symlink", &[]))) }));
} }));
        match t84_result {
            Ok(()) => {}
            Err(t85_exc) => {
                let t85_exc = match t85_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t86_matched = false;
                if !t86_matched && py_exc_matches(&t85_exc, &py_builtin("OSError")) {
                    t86_matched = true;
                    py_current_exc_push(t85_exc.clone());
                    let t87_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
    signal_return(v_bool(false));
}));
                    py_current_exc_pop();
                    if let Err(payload) = t87_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t86_matched {
                    py_raise_value(t85_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_newer_file"), v_str("is_larger_file")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_other_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_path", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_other, py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &[cell_load(&v_other_text, "other_text")]));
        let t88_iter = py_iterate(&v_tuple(vec![v_tuple(vec![cell_load(&v_path, "path"), cell_load(&v_path_text, "path_text")]), v_tuple(vec![cell_load(&v_other, "other"), cell_load(&v_other_text, "other_text")])]));
        loop {
            let Some(t90_item) = py_iter_next(&t88_iter) else { break; };
            let t91_unpack = py_unpack(&t90_item, 2);
            cell_store(&v_target, t91_unpack[0].clone());
            cell_store(&v_target_text, t91_unpack[1].clone());
            if py_truthy(&py_call_method_no_kw(&cell_load(&v_target, "target"), "is_dir", &[])) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ファイルではありません（フォルダです）: ", &py_fstr_value(&cell_load(&v_target_text, "target_text"), 0, "")]))]));
            }
            if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_target, "target"), "is_file", &[])))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ファイルが見つかりません: ", &py_fstr_value(&cell_load(&v_target_text, "target_text"), 0, "")]))]));
            }
        }
        let t93_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_name = v_name.clone(); let v_path = v_path.clone(); let v_other = v_other.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_newer_file")))) {
        signal_return(v_bool(py_compare_op(">", &py_attr(&py_call_method_no_kw(&cell_load(&v_path, "path"), "stat", &[]), "st_mtime"), &py_attr(&py_call_method_no_kw(&cell_load(&v_other, "other"), "stat", &[]), "st_mtime"))));
    }
    signal_return(v_bool(py_compare_op(">", &py_attr(&py_call_method_no_kw(&cell_load(&v_path, "path"), "stat", &[]), "st_size"), &py_attr(&py_call_method_no_kw(&cell_load(&v_other, "other"), "stat", &[]), "st_size"))));
} }));
        match t93_result {
            Ok(()) => {}
            Err(t94_exc) => {
                let t94_exc = match t94_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t95_matched = false;
                if !t95_matched && py_exc_matches(&t94_exc, &py_builtin("OSError")) {
                    t95_matched = true;
                    py_current_exc_push(t94_exc.clone());
                    cell_store(&v_error, t94_exc.clone());
                    let t96_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ファイルの情報を読めません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))]));
} }));
                    py_current_exc_pop();
                    cell_store(&v_error, v_unbound());
                    if let Err(payload) = t96_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t95_matched {
                    py_raise_value(t94_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_path, "path"), "is_dir", &[])))) {
        if py_truthy(&py_or(&py_call_method_no_kw(&cell_load(&v_path, "path"), "is_symlink", &[]), { let v_path = v_path.clone(); move || py_call_method_no_kw(&cell_load(&v_path, "path"), "exists", &[]) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダではありません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))]));
        }
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダが見つかりません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))]));
    }
    let t98_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_entries = v_entries.clone(); let v_path = v_path.clone(); move || {
    cell_store(&v_entries, py_call_no_kw(&py_builtin("list"), &[py_call_method_no_kw(&cell_load(&v_path, "path"), "iterdir", &[])]));
} }));
    match t98_result {
        Ok(()) => {}
        Err(t99_exc) => {
            let t99_exc = match t99_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t100_matched = false;
            if !t100_matched && py_exc_matches(&t99_exc, &py_builtin("OSError")) {
                t100_matched = true;
                py_current_exc_push(t99_exc.clone());
                cell_store(&v_error, t99_exc.clone());
                let t101_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダの一覧を読めません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))]));
} }));
                py_current_exc_pop();
                cell_store(&v_error, v_unbound());
                if let Err(payload) = t101_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t100_matched {
                py_raise_value(t99_exc);
            }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_hidden_entries")))) {
        signal_return(py_call_no_kw(&py_builtin("sum"), &[{ let v_entries = v_entries.clone(); {
    let v_entry = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_entries, "entries")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t102_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_entry = v_entry.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t102_pull = t102_pull.clone(); let v_entries = v_entries.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t103_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t103_item) = t103_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_entry, t103_item);
                if !(py_truthy(&py_call_method_no_kw(&py_attr(&cell_load(&v_entry, "entry"), "name"), "startswith", &[v_str(".")]))) { continue; }
                return Some(v_int(1));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_symlinks")))) {
        signal_return(py_call_no_kw(&py_builtin("sum"), &[{ let v_entries = v_entries.clone(); {
    let v_entry = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_entries, "entries")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t104_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_entry = v_entry.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t104_pull = t104_pull.clone(); let v_entries = v_entries.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t105_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t105_item) = t105_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_entry, t105_item);
                if !(py_truthy(&py_call_method_no_kw(&cell_load(&v_entry, "entry"), "is_symlink", &[]))) { continue; }
                return Some(v_int(1));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }]));
    }
    cell_store(&v_total, v_int(0));
    let t107_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_entry = v_entry.clone(); let v_entries = v_entries.clone(); let v_total = v_total.clone(); move || {
    let t109_iter = py_iterate(&cell_load(&v_entries, "entries"));
    loop {
        let Some(t111_item) = py_iter_next(&t109_iter) else { break; };
        cell_store(&v_entry, t111_item);
        if py_truthy(&py_and(&py_call_method_no_kw(&cell_load(&v_entry, "entry"), "is_file", &[]), { let v_entry = v_entry.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_entry, "entry"), "is_symlink", &[]))) })) {
            cell_store(&v_total, py_aug_assign("+", &cell_load(&v_total, "total"), &py_attr(&py_call_method_no_kw(&cell_load(&v_entry, "entry"), "stat", &[]), "st_size")));
        }
    }
} }));
    match t107_result {
        Ok(()) => {}
        Err(t108_exc) => {
            let t108_exc = match t108_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t112_matched = false;
            if !t112_matched && py_exc_matches(&t108_exc, &py_builtin("OSError")) {
                t112_matched = true;
                py_current_exc_push(t108_exc.clone());
                cell_store(&v_error, t108_exc.clone());
                let t113_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ファイルの情報を読めません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))]));
} }));
                py_current_exc_pop();
                cell_store(&v_error, v_unbound());
                if let Err(payload) = t113_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t112_matched {
                py_raise_value(t108_exc);
            }
        }
    }
    signal_return(cell_load(&v_total, "total"));
} })
})), ("_path_expansion8", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t114_bound = py_bind("_path_expansion8", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t114_bound[0].clone());
let v_values = cell(t114_bound[1].clone());
let v_line = cell(t114_bound[2].clone());
let v_self = cell(self_value.clone());
let v_count = cell(v_unbound());
let v_normalized = cell(v_unbound());
let v_normalized_path = cell(v_unbound());
let v_other_normalized = cell(v_unbound());
let v_other_parts = cell(v_unbound());
let v_other_path = cell(v_unbound());
let v_other_text = cell(v_unbound());
let v_parts = cell(v_unbound());
let v_position = cell(v_unbound());
let v_rebuild = cell(v_unbound());
let v_target_text = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_target_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_path", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
cell_store(&v_normalized, py_call_method_no_kw(&py_attr(&py_load_global(&g_get("_evaluator_file_expansion.os"), "os"), "path"), "normpath", &[cell_load(&v_target_text, "target_text")]));
cell_store(&v_normalized_path, py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &[cell_load(&v_normalized, "normalized")]));
cell_store(&v_parts, { let v_normalized_path = v_normalized_path.clone(); {
    let v_part = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t115_iter = py_iterate(&py_attr(&cell_load(&v_normalized_path, "normalized_path"), "parts"));
    loop {
        let Some(t116_item) = py_iter_next(&t115_iter) else { break; };
        cell_store(&v_part, t116_item);
        if py_truthy(&v_bool(!py_eq(&cell_load(&v_part, "part"), &py_attr(&cell_load(&v_normalized_path, "normalized_path"), "anchor")))) {
            items.push(cell_load(&v_part, "part"));
        }
    }
    v_list(items)
} });
if py_truthy(&v_bool(py_eq(&cell_load(&v_normalized, "normalized"), &v_str(".")))) {
    cell_store(&v_parts, v_list(vec![]));
}
cell_store(&v_rebuild, { let v_normalized_path = v_normalized_path.clone(); py_func("rebuild", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t117_bound = py_bind("rebuild", &["new_parts"], vec![], &[], vec![], args, kwargs);
let v_new_parts = cell(t117_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&py_attr(&cell_load(&v_normalized_path, "normalized_path"), "anchor")) {
    return py_call_no_kw(&py_builtin("str"), &[py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &py_arg_list(vec![ArgPart::Arg(py_attr(&cell_load(&v_normalized_path, "normalized_path"), "anchor")), ArgPart::Star(cell_load(&v_new_parts, "new_parts"))]))]);
}
return py_cond(py_truthy(&cell_load(&v_new_parts, "new_parts")), { let v_new_parts = v_new_parts.clone(); move || py_call_no_kw(&py_builtin("str"), &[py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &py_arg_list(vec![ArgPart::Star(cell_load(&v_new_parts, "new_parts"))]))]) }, move || v_str("."));
}) });
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("has_same_name"), v_str("is_path_ancestor")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_other_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_path", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    cell_store(&v_other_normalized, py_call_method_no_kw(&py_attr(&py_load_global(&g_get("_evaluator_file_expansion.os"), "os"), "path"), "normpath", &[cell_load(&v_other_text, "other_text")]));
    cell_store(&v_other_path, py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &[cell_load(&v_other_normalized, "other_normalized")]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("has_same_name")))) {
        return v_bool(py_eq(&py_attr(&cell_load(&v_normalized_path, "normalized_path"), "name"), &py_attr(&cell_load(&v_other_path, "other_path"), "name")));
    }
    if py_truthy(&v_bool(!py_eq(&py_call_method_no_kw(&cell_load(&v_normalized_path, "normalized_path"), "is_absolute", &[]), &py_call_method_no_kw(&cell_load(&v_other_path, "other_path"), "is_absolute", &[])))) {
        return v_bool(false);
    }
    if py_truthy(&v_bool(!py_eq(&py_attr(&cell_load(&v_normalized_path, "normalized_path"), "anchor"), &py_attr(&cell_load(&v_other_path, "other_path"), "anchor")))) {
        return v_bool(false);
    }
    cell_store(&v_other_parts, { let v_other_path = v_other_path.clone(); {
    let v_part = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t118_iter = py_iterate(&py_attr(&cell_load(&v_other_path, "other_path"), "parts"));
    loop {
        let Some(t119_item) = py_iter_next(&t118_iter) else { break; };
        cell_store(&v_part, t119_item);
        if py_truthy(&v_bool(!py_eq(&cell_load(&v_part, "part"), &py_attr(&cell_load(&v_other_path, "other_path"), "anchor")))) {
            items.push(cell_load(&v_part, "part"));
        }
    }
    v_list(items)
} });
    if py_truthy(&v_bool(py_eq(&cell_load(&v_other_normalized, "other_normalized"), &v_str(".")))) {
        cell_store(&v_other_parts, v_list(vec![]));
    }
    return py_and(&v_bool(py_compare_op("<", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_parts, "parts")]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_other_parts, "other_parts")]))), { let v_other_parts = v_other_parts.clone(); let v_parts = v_parts.clone(); move || v_bool(py_eq(&py_subscript(&cell_load(&v_other_parts, "other_parts"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_call_no_kw(&py_builtin("len"), &[cell_load(&v_parts, "parts")]), step: v_none() }))), &cell_load(&v_parts, "parts"))) });
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("reverse_path_parts")))) {
    return py_call_no_kw(&cell_load(&v_rebuild, "rebuild"), &[py_call_no_kw(&py_builtin("list"), &[py_call_no_kw(&py_builtin("reversed"), &[cell_load(&v_parts, "parts")])])]);
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("drop_first_path_part"), v_str("drop_last_path_part")]), &cell_load(&v_name, "name")))) {
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_parts, "parts")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のパスには取り除ける部分がありません"]))]));
    }
    return py_call_no_kw(&cell_load(&v_rebuild, "rebuild"), &[py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("drop_first_path_part")))), { let v_parts = v_parts.clone(); move || py_subscript(&cell_load(&v_parts, "parts"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))) }, { let v_parts = v_parts.clone(); move || py_subscript(&cell_load(&v_parts, "parts"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_unary("-", &v_int(1)), step: v_none() }))) })]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("path_part")))) {
    cell_store(&v_position, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("位置")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_position, "position"), &v_int(0))), { let v_position = v_position.clone(); let v_parts = v_parts.clone(); move || v_bool(py_compare_op(">=", &cell_load(&v_position, "position"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_parts, "parts")]))) })) {
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_parts, "parts")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のパスには取り出せる部分がありません"]))]));
        }
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の位置が範囲外です（0 から ", &py_fstr_value(&py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_parts, "parts")]), &v_int(1)), 0, ""), " までです）"]))]));
    }
    return py_subscript(&cell_load(&v_parts, "parts"), &cell_load(&v_position, "position"));
}
cell_store(&v_count, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("個数")]));
if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(0))), { let v_count = v_count.clone(); let v_parts = v_parts.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_count, "count"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_parts, "parts")]))) })) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の個数が範囲外です（0 から ", &py_fstr_value(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_parts, "parts")]), 0, ""), " までです）"]))]));
}
return py_call_no_kw(&cell_load(&v_rebuild, "rebuild"), &[py_subscript(&cell_load(&v_parts, "parts"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_count, "count"), step: v_none() })))]);
})), ("_file_expansion8", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t120_bound = py_bind("_file_expansion8", &["name", "values", "path", "path_text", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t120_bound[0].clone());
let v_values = cell(t120_bound[1].clone());
let v_path = cell(t120_bound[2].clone());
let v_path_text = cell(t120_bound[3].clone());
let v_line = cell(t120_bound[4].clone());
let v_self = cell(self_value.clone());
let v_entries = cell(v_unbound());
let v_entry = cell(v_unbound());
let v_error = cell(v_unbound());
let v_extension = cell(v_unbound());
let v_files = cell(v_unbound());
let v_other = cell(v_unbound());
let v_other_text = cell(v_unbound());
let v_size = cell(v_unbound());
let v_target = cell(v_unbound());
let v_target_text = cell(v_unbound());
let v_totals = cell(v_unbound());
py_run_func({ let v_entries = v_entries.clone(); let v_entry = v_entry.clone(); let v_error = v_error.clone(); let v_extension = v_extension.clone(); let v_files = v_files.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_other = v_other.clone(); let v_other_text = v_other_text.clone(); let v_path = v_path.clone(); let v_path_text = v_path_text.clone(); let v_self = v_self.clone(); let v_size = v_size.clone(); let v_target = v_target.clone(); let v_target_text = v_target_text.clone(); let v_totals = v_totals.clone(); let v_values = v_values.clone(); move || {
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_older_file"), v_str("is_smaller_file")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_other_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_path", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_other, py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &[cell_load(&v_other_text, "other_text")]));
        let t121_iter = py_iterate(&v_tuple(vec![v_tuple(vec![cell_load(&v_path, "path"), cell_load(&v_path_text, "path_text")]), v_tuple(vec![cell_load(&v_other, "other"), cell_load(&v_other_text, "other_text")])]));
        loop {
            let Some(t123_item) = py_iter_next(&t121_iter) else { break; };
            let t124_unpack = py_unpack(&t123_item, 2);
            cell_store(&v_target, t124_unpack[0].clone());
            cell_store(&v_target_text, t124_unpack[1].clone());
            if py_truthy(&py_call_method_no_kw(&cell_load(&v_target, "target"), "is_dir", &[])) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ファイルではありません（フォルダです）: ", &py_fstr_value(&cell_load(&v_target_text, "target_text"), 0, "")]))]));
            }
            if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_target, "target"), "is_file", &[])))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ファイルが見つかりません: ", &py_fstr_value(&cell_load(&v_target_text, "target_text"), 0, "")]))]));
            }
        }
        let t126_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_name = v_name.clone(); let v_path = v_path.clone(); let v_other = v_other.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_older_file")))) {
        signal_return(v_bool(py_compare_op("<", &py_attr(&py_call_method_no_kw(&cell_load(&v_path, "path"), "stat", &[]), "st_mtime"), &py_attr(&py_call_method_no_kw(&cell_load(&v_other, "other"), "stat", &[]), "st_mtime"))));
    }
    signal_return(v_bool(py_compare_op("<", &py_attr(&py_call_method_no_kw(&cell_load(&v_path, "path"), "stat", &[]), "st_size"), &py_attr(&py_call_method_no_kw(&cell_load(&v_other, "other"), "stat", &[]), "st_size"))));
} }));
        match t126_result {
            Ok(()) => {}
            Err(t127_exc) => {
                let t127_exc = match t127_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t128_matched = false;
                if !t128_matched && py_exc_matches(&t127_exc, &py_builtin("OSError")) {
                    t128_matched = true;
                    py_current_exc_push(t127_exc.clone());
                    cell_store(&v_error, t127_exc.clone());
                    let t129_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ファイルの情報を読めません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))]));
} }));
                    py_current_exc_pop();
                    cell_store(&v_error, v_unbound());
                    if let Err(payload) = t129_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t128_matched {
                    py_raise_value(t127_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_path, "path"), "is_dir", &[])))) {
        if py_truthy(&py_or(&py_call_method_no_kw(&cell_load(&v_path, "path"), "is_symlink", &[]), { let v_path = v_path.clone(); move || py_call_method_no_kw(&cell_load(&v_path, "path"), "exists", &[]) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダではありません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))]));
        }
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダが見つかりません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))]));
    }
    let t131_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_entries = v_entries.clone(); let v_path = v_path.clone(); move || {
    cell_store(&v_entries, py_call_no_kw(&py_builtin("list"), &[py_call_method_no_kw(&cell_load(&v_path, "path"), "iterdir", &[])]));
} }));
    match t131_result {
        Ok(()) => {}
        Err(t132_exc) => {
            let t132_exc = match t132_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t133_matched = false;
            if !t133_matched && py_exc_matches(&t132_exc, &py_builtin("OSError")) {
                t133_matched = true;
                py_current_exc_push(t132_exc.clone());
                cell_store(&v_error, t132_exc.clone());
                let t134_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダの一覧を読めません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))]));
} }));
                py_current_exc_pop();
                cell_store(&v_error, v_unbound());
                if let Err(payload) = t134_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t133_matched {
                py_raise_value(t132_exc);
            }
        }
    }
    let t136_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_files = v_files.clone(); let v_entries = v_entries.clone(); move || {
    cell_store(&v_files, { let v_entries = v_entries.clone(); {
    let v_entry = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t138_iter = py_iterate(&cell_load(&v_entries, "entries"));
    loop {
        let Some(t139_item) = py_iter_next(&t138_iter) else { break; };
        cell_store(&v_entry, t139_item);
        if py_truthy(&py_and(&py_call_method_no_kw(&cell_load(&v_entry, "entry"), "is_file", &[]), { let v_entry = v_entry.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_entry, "entry"), "is_symlink", &[]))) })) {
            items.push(v_tuple(vec![cell_load(&v_entry, "entry"), py_attr(&py_call_method_no_kw(&cell_load(&v_entry, "entry"), "stat", &[]), "st_size")]));
        }
    }
    v_list(items)
} });
} }));
    match t136_result {
        Ok(()) => {}
        Err(t137_exc) => {
            let t137_exc = match t137_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t140_matched = false;
            if !t140_matched && py_exc_matches(&t137_exc, &py_builtin("OSError")) {
                t140_matched = true;
                py_current_exc_push(t137_exc.clone());
                cell_store(&v_error, t137_exc.clone());
                let t141_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ファイルの情報を読めません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))]));
} }));
                py_current_exc_pop();
                cell_store(&v_error, v_unbound());
                if let Err(payload) = t141_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t140_matched {
                py_raise_value(t137_exc);
            }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("list_empty_files")))) {
        signal_return(py_call_no_kw(&py_builtin("sorted"), &[{ let v_files = v_files.clone(); {
    let v_entry = cell(v_unbound());
    let v_size = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_files, "files")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t142_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_entry = v_entry.clone(); let v_size = v_size.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t142_pull = t142_pull.clone(); let v_files = v_files.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t143_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t143_item) = t143_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t144_unpack = py_unpack(&t143_item, 2);
                cell_store(&v_entry, t144_unpack[0].clone());
                cell_store(&v_size, t144_unpack[1].clone());
                if !(py_truthy(&v_bool(py_eq(&cell_load(&v_size, "size"), &v_int(0))))) { continue; }
                return Some(py_attr(&cell_load(&v_entry, "entry"), "name"));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_empty_files")))) {
        signal_return(py_call_no_kw(&py_builtin("sum"), &[{ let v_files = v_files.clone(); {
    let v__entry = cell(v_unbound());
    let v_size = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_files, "files")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t145_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v__entry = v__entry.clone(); let v_size = v_size.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t145_pull = t145_pull.clone(); let v_files = v_files.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t146_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t146_item) = t146_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t147_unpack = py_unpack(&t146_item, 2);
                cell_store(&v__entry, t147_unpack[0].clone());
                cell_store(&v_size, t147_unpack[1].clone());
                if !(py_truthy(&v_bool(py_eq(&cell_load(&v_size, "size"), &v_int(0))))) { continue; }
                return Some(v_int(1));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("average_file_size")))) {
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_files, "files")))) {
            signal_return(v_int(0));
        }
        signal_return(py_bin_op("/", &py_call_no_kw(&py_builtin("sum"), &[{ let v_files = v_files.clone(); {
    let v__entry = cell(v_unbound());
    let v_size = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_files, "files")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t148_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v__entry = v__entry.clone(); let v_size = v_size.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t148_pull = t148_pull.clone(); let v_files = v_files.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t149_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t149_item) = t149_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t150_unpack = py_unpack(&t149_item, 2);
                cell_store(&v__entry, t150_unpack[0].clone());
                cell_store(&v_size, t150_unpack[1].clone());
                return Some(cell_load(&v_size, "size"));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_files, "files")])));
    }
    cell_store(&v_totals, py_dict_literal(vec![]));
    let t151_iter = py_iterate(&cell_load(&v_files, "files"));
    loop {
        let Some(t153_item) = py_iter_next(&t151_iter) else { break; };
        let t154_unpack = py_unpack(&t153_item, 2);
        cell_store(&v_entry, t154_unpack[0].clone());
        cell_store(&v_size, t154_unpack[1].clone());
        cell_store(&v_extension, py_call_method_no_kw(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion._path_suffix"), "_path_suffix"), &[cell_load(&v_entry, "entry")]), "removeprefix", &[v_str(".")]));
        py_set_item(&cell_load(&v_totals, "totals"), &cell_load(&v_extension, "extension"), &py_bin_op("+", &py_call_method_no_kw(&cell_load(&v_totals, "totals"), "get", &[cell_load(&v_extension, "extension"), v_int(0)]), &cell_load(&v_size, "size")));
    }
    signal_return({ let v_totals = v_totals.clone(); {
    let v_key = cell(v_unbound());
    let result = v_dict();
    let t155_iter = py_iterate(&py_call_no_kw(&py_builtin("sorted"), &[cell_load(&v_totals, "totals")]));
    loop {
        let Some(t156_item) = py_iter_next(&t155_iter) else { break; };
        cell_store(&v_key, t156_item);
        py_dict_set(&result, &cell_load(&v_key, "key"), &py_subscript(&cell_load(&v_totals, "totals"), &cell_load(&v_key, "key")));
    }
    result
} });
} })
})), ("_path_expansion9", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t157_bound = py_bind("_path_expansion9", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t157_bound[0].clone());
let v_values = cell(t157_bound[1].clone());
let v_line = cell(t157_bound[2].clone());
let v_self = cell(self_value.clone());
let v_count = cell(v_unbound());
let v_end = cell(v_unbound());
let v_moved = cell(v_unbound());
let v_normalized = cell(v_unbound());
let v_normalized_path = cell(v_unbound());
let v_other_normalized = cell(v_unbound());
let v_other_parts = cell(v_unbound());
let v_other_path = cell(v_unbound());
let v_other_text = cell(v_unbound());
let v_part = cell(v_unbound());
let v_parts = cell(v_unbound());
let v_position = cell(v_unbound());
let v_positions = cell(v_unbound());
let v_rebuild = cell(v_unbound());
let v_start = cell(v_unbound());
let v_stem_of = cell(v_unbound());
let v_target_text = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_target_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_path", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
cell_store(&v_normalized, py_call_method_no_kw(&py_attr(&py_load_global(&g_get("_evaluator_file_expansion.os"), "os"), "path"), "normpath", &[cell_load(&v_target_text, "target_text")]));
cell_store(&v_normalized_path, py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &[cell_load(&v_normalized, "normalized")]));
cell_store(&v_parts, { let v_normalized_path = v_normalized_path.clone(); {
    let v_part = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t158_iter = py_iterate(&py_attr(&cell_load(&v_normalized_path, "normalized_path"), "parts"));
    loop {
        let Some(t159_item) = py_iter_next(&t158_iter) else { break; };
        cell_store(&v_part, t159_item);
        if py_truthy(&v_bool(!py_eq(&cell_load(&v_part, "part"), &py_attr(&cell_load(&v_normalized_path, "normalized_path"), "anchor")))) {
            items.push(cell_load(&v_part, "part"));
        }
    }
    v_list(items)
} });
if py_truthy(&v_bool(py_eq(&cell_load(&v_normalized, "normalized"), &v_str(".")))) {
    cell_store(&v_parts, v_list(vec![]));
}
cell_store(&v_rebuild, { let v_normalized_path = v_normalized_path.clone(); py_func("rebuild", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t160_bound = py_bind("rebuild", &["new_parts"], vec![], &[], vec![], args, kwargs);
let v_new_parts = cell(t160_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&py_attr(&cell_load(&v_normalized_path, "normalized_path"), "anchor")) {
    return py_call_no_kw(&py_builtin("str"), &[py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &py_arg_list(vec![ArgPart::Arg(py_attr(&cell_load(&v_normalized_path, "normalized_path"), "anchor")), ArgPart::Star(cell_load(&v_new_parts, "new_parts"))]))]);
}
return py_cond(py_truthy(&cell_load(&v_new_parts, "new_parts")), { let v_new_parts = v_new_parts.clone(); move || py_call_no_kw(&py_builtin("str"), &[py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &py_arg_list(vec![ArgPart::Star(cell_load(&v_new_parts, "new_parts"))]))]) }, move || v_str("."));
}) });
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("has_same_stem"), v_str("is_path_descendant")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_other_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_path", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    cell_store(&v_other_normalized, py_call_method_no_kw(&py_attr(&py_load_global(&g_get("_evaluator_file_expansion.os"), "os"), "path"), "normpath", &[cell_load(&v_other_text, "other_text")]));
    cell_store(&v_other_path, py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &[cell_load(&v_other_normalized, "other_normalized")]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("has_same_stem")))) {
        cell_store(&v_stem_of, py_func("stem_of", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t161_bound = py_bind("stem_of", &["path"], vec![], &[], vec![], args, kwargs);
let v_path = cell(t161_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(!py_truthy(&py_attr(&cell_load(&v_path, "path"), "name")))) {
    return v_str("");
}
if py_truthy(&py_and(&v_bool(!py_truthy(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion._path_suffix"), "_path_suffix"), &[cell_load(&v_path, "path")]))), { let v_path = v_path.clone(); move || py_and(&py_call_method_no_kw(&py_attr(&cell_load(&v_path, "path"), "name"), "endswith", &[v_str(".")]), { let v_path = v_path.clone(); move || v_bool(!py_contains(&v_tuple(vec![v_str("."), v_str("..")]), &py_attr(&cell_load(&v_path, "path"), "name"))) }) })) {
    return py_subscript(&py_attr(&cell_load(&v_path, "path"), "name"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_unary("-", &v_int(1)), step: v_none() })));
}
return py_attr(&cell_load(&v_path, "path"), "stem");
}));
        return v_bool(py_eq(&py_call_no_kw(&cell_load(&v_stem_of, "stem_of"), &[cell_load(&v_normalized_path, "normalized_path")]), &py_call_no_kw(&cell_load(&v_stem_of, "stem_of"), &[cell_load(&v_other_path, "other_path")])));
    }
    if py_truthy(&v_bool(!py_eq(&py_call_method_no_kw(&cell_load(&v_normalized_path, "normalized_path"), "is_absolute", &[]), &py_call_method_no_kw(&cell_load(&v_other_path, "other_path"), "is_absolute", &[])))) {
        return v_bool(false);
    }
    if py_truthy(&v_bool(!py_eq(&py_attr(&cell_load(&v_normalized_path, "normalized_path"), "anchor"), &py_attr(&cell_load(&v_other_path, "other_path"), "anchor")))) {
        return v_bool(false);
    }
    cell_store(&v_other_parts, { let v_other_path = v_other_path.clone(); {
    let v_part = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t162_iter = py_iterate(&py_attr(&cell_load(&v_other_path, "other_path"), "parts"));
    loop {
        let Some(t163_item) = py_iter_next(&t162_iter) else { break; };
        cell_store(&v_part, t163_item);
        if py_truthy(&v_bool(!py_eq(&cell_load(&v_part, "part"), &py_attr(&cell_load(&v_other_path, "other_path"), "anchor")))) {
            items.push(cell_load(&v_part, "part"));
        }
    }
    v_list(items)
} });
    if py_truthy(&v_bool(py_eq(&cell_load(&v_other_normalized, "other_normalized"), &v_str(".")))) {
        cell_store(&v_other_parts, v_list(vec![]));
    }
    return py_and(&v_bool(py_compare_op("<", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_other_parts, "other_parts")]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_parts, "parts")]))), { let v_parts = v_parts.clone(); let v_other_parts = v_other_parts.clone(); move || v_bool(py_eq(&py_subscript(&cell_load(&v_parts, "parts"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_call_no_kw(&py_builtin("len"), &[cell_load(&v_other_parts, "other_parts")]), step: v_none() }))), &cell_load(&v_other_parts, "other_parts"))) });
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("take_last_path_parts"), v_str("drop_path_parts"), v_str("drop_last_path_parts")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_count, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("個数")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(0))), { let v_count = v_count.clone(); let v_parts = v_parts.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_count, "count"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_parts, "parts")]))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の個数が範囲外です（0 から ", &py_fstr_value(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_parts, "parts")]), 0, ""), " までです）"]))]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("take_last_path_parts")))) {
        return py_call_no_kw(&cell_load(&v_rebuild, "rebuild"), &[py_subscript(&cell_load(&v_parts, "parts"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_parts, "parts")]), &cell_load(&v_count, "count")), stop: v_none(), step: v_none() })))]);
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("drop_path_parts")))) {
        return py_call_no_kw(&cell_load(&v_rebuild, "rebuild"), &[py_subscript(&cell_load(&v_parts, "parts"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_count, "count"), stop: v_none(), step: v_none() })))]);
    }
    return py_call_no_kw(&cell_load(&v_rebuild, "rebuild"), &[py_subscript(&cell_load(&v_parts, "parts"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_parts, "parts")]), &cell_load(&v_count, "count")), step: v_none() })))]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("slice_path_parts")))) {
    cell_store(&v_start, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("開始位置")]));
    cell_store(&v_end, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("終了位置")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_start, "start"), &v_int(0))), { let v_end = v_end.clone(); let v_start = v_start.clone(); let v_parts = v_parts.clone(); move || py_or(&v_bool(py_compare_op("<", &cell_load(&v_end, "end"), &cell_load(&v_start, "start"))), { let v_end = v_end.clone(); let v_parts = v_parts.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_end, "end"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_parts, "parts")]))) }) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の位置が範囲外です（0 から ", &py_fstr_value(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_parts, "parts")]), 0, ""), " までで、開始位置は終了位置以下です）"]))]));
    }
    return py_call_no_kw(&cell_load(&v_rebuild, "rebuild"), &[py_subscript(&cell_load(&v_parts, "parts"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: cell_load(&v_end, "end"), step: v_none() })))]);
}
cell_store(&v_positions, v_list(vec![py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("位置")]), py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("位置")])]));
let t164_iter = py_iterate(&cell_load(&v_positions, "positions"));
loop {
    let Some(t166_item) = py_iter_next(&t164_iter) else { break; };
    cell_store(&v_position, t166_item);
    if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_position, "position"), &v_int(0))), { let v_position = v_position.clone(); let v_parts = v_parts.clone(); move || v_bool(py_compare_op(">=", &cell_load(&v_position, "position"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_parts, "parts")]))) })) {
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_parts, "parts")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のパスには取り出せる部分がありません"]))]));
        }
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の位置が範囲外です（0 から ", &py_fstr_value(&py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_parts, "parts")]), &v_int(1)), 0, ""), " までです）"]))]));
    }
}
cell_store(&v_moved, py_call_no_kw(&py_builtin("list"), &[cell_load(&v_parts, "parts")]));
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("move_path_part")))) {
    cell_store(&v_part, py_call_method_no_kw(&cell_load(&v_moved, "moved"), "pop", &[py_subscript(&cell_load(&v_positions, "positions"), &v_int(0))]));
    let _ = py_call_method_no_kw(&cell_load(&v_moved, "moved"), "insert", &[py_subscript(&cell_load(&v_positions, "positions"), &v_int(1)), cell_load(&v_part, "part")]);
} else {
    let t167_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_moved, "moved"), &py_subscript(&cell_load(&v_positions, "positions"), &v_int(1))), py_subscript(&cell_load(&v_moved, "moved"), &py_subscript(&cell_load(&v_positions, "positions"), &v_int(0)))]), 2);
    py_set_item(&cell_load(&v_moved, "moved"), &py_subscript(&cell_load(&v_positions, "positions"), &v_int(0)), &t167_unpack[0].clone());
    py_set_item(&cell_load(&v_moved, "moved"), &py_subscript(&cell_load(&v_positions, "positions"), &v_int(1)), &t167_unpack[1].clone());
}
return py_call_no_kw(&cell_load(&v_rebuild, "rebuild"), &[cell_load(&v_moved, "moved")]);
})), ("_file_expansion9", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t168_bound = py_bind("_file_expansion9", &["name", "values", "path", "path_text", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t168_bound[0].clone());
let v_values = cell(t168_bound[1].clone());
let v_path = cell(t168_bound[2].clone());
let v_path_text = cell(t168_bound[3].clone());
let v_line = cell(t168_bound[4].clone());
let v_self = cell(self_value.clone());
let v_entries = cell(v_unbound());
let v_error = cell(v_unbound());
let v_files = cell(v_unbound());
let v_middle = cell(v_unbound());
let v_other = cell(v_unbound());
let v_other_text = cell(v_unbound());
let v_sizes = cell(v_unbound());
let v_target = cell(v_unbound());
let v_target_text = cell(v_unbound());
py_run_func({ let v_entries = v_entries.clone(); let v_error = v_error.clone(); let v_files = v_files.clone(); let v_line = v_line.clone(); let v_middle = v_middle.clone(); let v_name = v_name.clone(); let v_other = v_other.clone(); let v_other_text = v_other_text.clone(); let v_path = v_path.clone(); let v_path_text = v_path_text.clone(); let v_self = v_self.clone(); let v_sizes = v_sizes.clone(); let v_target = v_target.clone(); let v_target_text = v_target_text.clone(); let v_values = v_values.clone(); move || {
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_same_size_file"), v_str("is_same_age_file")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_other_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_path", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_other, py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &[cell_load(&v_other_text, "other_text")]));
        let t169_iter = py_iterate(&v_tuple(vec![v_tuple(vec![cell_load(&v_path, "path"), cell_load(&v_path_text, "path_text")]), v_tuple(vec![cell_load(&v_other, "other"), cell_load(&v_other_text, "other_text")])]));
        loop {
            let Some(t171_item) = py_iter_next(&t169_iter) else { break; };
            let t172_unpack = py_unpack(&t171_item, 2);
            cell_store(&v_target, t172_unpack[0].clone());
            cell_store(&v_target_text, t172_unpack[1].clone());
            if py_truthy(&py_call_method_no_kw(&cell_load(&v_target, "target"), "is_dir", &[])) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ファイルではありません（フォルダです）: ", &py_fstr_value(&cell_load(&v_target_text, "target_text"), 0, "")]))]));
            }
            if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_target, "target"), "is_file", &[])))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ファイルが見つかりません: ", &py_fstr_value(&cell_load(&v_target_text, "target_text"), 0, "")]))]));
            }
        }
        let t174_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_name = v_name.clone(); let v_path = v_path.clone(); let v_other = v_other.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_same_size_file")))) {
        signal_return(v_bool(py_eq(&py_attr(&py_call_method_no_kw(&cell_load(&v_path, "path"), "stat", &[]), "st_size"), &py_attr(&py_call_method_no_kw(&cell_load(&v_other, "other"), "stat", &[]), "st_size"))));
    }
    signal_return(v_bool(py_eq(&py_attr(&py_call_method_no_kw(&cell_load(&v_path, "path"), "stat", &[]), "st_mtime"), &py_attr(&py_call_method_no_kw(&cell_load(&v_other, "other"), "stat", &[]), "st_mtime"))));
} }));
        match t174_result {
            Ok(()) => {}
            Err(t175_exc) => {
                let t175_exc = match t175_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t176_matched = false;
                if !t176_matched && py_exc_matches(&t175_exc, &py_builtin("OSError")) {
                    t176_matched = true;
                    py_current_exc_push(t175_exc.clone());
                    cell_store(&v_error, t175_exc.clone());
                    let t177_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ファイルの情報を読めません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))]));
} }));
                    py_current_exc_pop();
                    cell_store(&v_error, v_unbound());
                    if let Err(payload) = t177_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t176_matched {
                    py_raise_value(t175_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_path, "path"), "is_dir", &[])))) {
        if py_truthy(&py_or(&py_call_method_no_kw(&cell_load(&v_path, "path"), "is_symlink", &[]), { let v_path = v_path.clone(); move || py_call_method_no_kw(&cell_load(&v_path, "path"), "exists", &[]) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダではありません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))]));
        }
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダが見つかりません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))]));
    }
    let t179_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_entries = v_entries.clone(); let v_path = v_path.clone(); move || {
    cell_store(&v_entries, py_call_no_kw(&py_builtin("list"), &[py_call_method_no_kw(&cell_load(&v_path, "path"), "iterdir", &[])]));
} }));
    match t179_result {
        Ok(()) => {}
        Err(t180_exc) => {
            let t180_exc = match t180_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t181_matched = false;
            if !t181_matched && py_exc_matches(&t180_exc, &py_builtin("OSError")) {
                t181_matched = true;
                py_current_exc_push(t180_exc.clone());
                cell_store(&v_error, t180_exc.clone());
                let t182_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダの一覧を読めません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))]));
} }));
                py_current_exc_pop();
                cell_store(&v_error, v_unbound());
                if let Err(payload) = t182_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t181_matched {
                py_raise_value(t180_exc);
            }
        }
    }
    let t184_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_files = v_files.clone(); let v_entries = v_entries.clone(); move || {
    cell_store(&v_files, { let v_entries = v_entries.clone(); {
    let v_entry = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t186_iter = py_iterate(&cell_load(&v_entries, "entries"));
    loop {
        let Some(t187_item) = py_iter_next(&t186_iter) else { break; };
        cell_store(&v_entry, t187_item);
        if py_truthy(&py_and(&py_call_method_no_kw(&cell_load(&v_entry, "entry"), "is_file", &[]), { let v_entry = v_entry.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_entry, "entry"), "is_symlink", &[]))) })) {
            items.push(v_tuple(vec![cell_load(&v_entry, "entry"), py_attr(&py_call_method_no_kw(&cell_load(&v_entry, "entry"), "stat", &[]), "st_size")]));
        }
    }
    v_list(items)
} });
} }));
    match t184_result {
        Ok(()) => {}
        Err(t185_exc) => {
            let t185_exc = match t185_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t188_matched = false;
            if !t188_matched && py_exc_matches(&t185_exc, &py_builtin("OSError")) {
                t188_matched = true;
                py_current_exc_push(t185_exc.clone());
                cell_store(&v_error, t185_exc.clone());
                let t189_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ファイルの情報を読めません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))]));
} }));
                py_current_exc_pop();
                cell_store(&v_error, v_unbound());
                if let Err(payload) = t189_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t188_matched {
                py_raise_value(t185_exc);
            }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("list_nonempty_files")))) {
        signal_return(py_call_no_kw(&py_builtin("sorted"), &[{ let v_files = v_files.clone(); {
    let v_entry = cell(v_unbound());
    let v_size = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_files, "files")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t190_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_entry = v_entry.clone(); let v_size = v_size.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t190_pull = t190_pull.clone(); let v_files = v_files.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t191_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t191_item) = t191_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t192_unpack = py_unpack(&t191_item, 2);
                cell_store(&v_entry, t192_unpack[0].clone());
                cell_store(&v_size, t192_unpack[1].clone());
                if !(py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_size, "size"), &v_int(0))))) { continue; }
                return Some(py_attr(&cell_load(&v_entry, "entry"), "name"));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_nonempty_files")))) {
        signal_return(py_call_no_kw(&py_builtin("sum"), &[{ let v_files = v_files.clone(); {
    let v__entry = cell(v_unbound());
    let v_size = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_files, "files")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t193_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v__entry = v__entry.clone(); let v_size = v_size.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t193_pull = t193_pull.clone(); let v_files = v_files.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t194_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t194_item) = t194_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t195_unpack = py_unpack(&t194_item, 2);
                cell_store(&v__entry, t195_unpack[0].clone());
                cell_store(&v_size, t195_unpack[1].clone());
                if !(py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_size, "size"), &v_int(0))))) { continue; }
                return Some(v_int(1));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }]));
    }
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_files, "files")))) {
        signal_return(v_int(0));
    }
    cell_store(&v_sizes, py_call_no_kw(&py_builtin("sorted"), &[{ let v_files = v_files.clone(); {
    let v__entry = cell(v_unbound());
    let v_size = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_files, "files")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t196_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v__entry = v__entry.clone(); let v_size = v_size.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t196_pull = t196_pull.clone(); let v_files = v_files.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t197_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t197_item) = t197_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t198_unpack = py_unpack(&t197_item, 2);
                cell_store(&v__entry, t198_unpack[0].clone());
                cell_store(&v_size, t198_unpack[1].clone());
                return Some(cell_load(&v_size, "size"));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }]));
    cell_store(&v_middle, py_bin_op("//", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_sizes, "sizes")]), &v_int(2)));
    if py_truthy(&py_bin_op("%", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_sizes, "sizes")]), &v_int(2))) {
        signal_return(py_subscript(&cell_load(&v_sizes, "sizes"), &cell_load(&v_middle, "middle")));
    }
    signal_return(py_bin_op("/", &py_bin_op("+", &py_subscript(&cell_load(&v_sizes, "sizes"), &py_bin_op("-", &cell_load(&v_middle, "middle"), &v_int(1))), &py_subscript(&cell_load(&v_sizes, "sizes"), &cell_load(&v_middle, "middle"))), &v_int(2)));
} })
})), ("_path_expansion10", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t199_bound = py_bind("_path_expansion10", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t199_bound[0].clone());
let v_values = cell(t199_bound[1].clone());
let v_line = cell(t199_bound[2].clone());
let v_self = cell(self_value.clone());
let v_anchor = cell(v_unbound());
let v_duplicated = cell(v_unbound());
let v_middle = cell(v_unbound());
let v_offset = cell(v_unbound());
let v_other_anchor = cell(v_unbound());
let v_other_parts = cell(v_unbound());
let v_other_text = cell(v_unbound());
let v_part = cell(v_unbound());
let v_parts = cell(v_unbound());
let v_position = cell(v_unbound());
let v_rebuild = cell(v_unbound());
let v_seen = cell(v_unbound());
let v_shift = cell(v_unbound());
let v_split_parts = cell(v_unbound());
let v_target_text = cell(v_unbound());
let v_unique = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_split_parts, py_func("split_parts", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t200_bound = py_bind("split_parts", &["text"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t200_bound[0].clone());
let v_normalized = cell(v_unbound());
let v_normalized_path = cell(v_unbound());
let v_parts = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_normalized, py_call_method_no_kw(&py_attr(&py_load_global(&g_get("_evaluator_file_expansion.os"), "os"), "path"), "normpath", &[cell_load(&v_text, "text")]));
cell_store(&v_normalized_path, py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &[cell_load(&v_normalized, "normalized")]));
cell_store(&v_parts, { let v_normalized_path = v_normalized_path.clone(); {
    let v_part = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t201_iter = py_iterate(&py_attr(&cell_load(&v_normalized_path, "normalized_path"), "parts"));
    loop {
        let Some(t202_item) = py_iter_next(&t201_iter) else { break; };
        cell_store(&v_part, t202_item);
        if py_truthy(&v_bool(!py_eq(&cell_load(&v_part, "part"), &py_attr(&cell_load(&v_normalized_path, "normalized_path"), "anchor")))) {
            items.push(cell_load(&v_part, "part"));
        }
    }
    v_list(items)
} });
if py_truthy(&v_bool(py_eq(&cell_load(&v_normalized, "normalized"), &v_str(".")))) {
    cell_store(&v_parts, v_list(vec![]));
}
return v_tuple(vec![py_attr(&cell_load(&v_normalized_path, "normalized_path"), "anchor"), cell_load(&v_parts, "parts")]);
}));
cell_store(&v_target_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_path", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
let t203_unpack = py_unpack(&py_call_no_kw(&cell_load(&v_split_parts, "split_parts"), &[cell_load(&v_target_text, "target_text")]), 2);
cell_store(&v_anchor, t203_unpack[0].clone());
cell_store(&v_parts, t203_unpack[1].clone());
cell_store(&v_rebuild, { let v_anchor = v_anchor.clone(); py_func("rebuild", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t204_bound = py_bind("rebuild", &["new_parts"], vec![], &[], vec![], args, kwargs);
let v_new_parts = cell(t204_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&cell_load(&v_anchor, "anchor")) {
    return py_call_no_kw(&py_builtin("str"), &[py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &py_arg_list(vec![ArgPart::Arg(cell_load(&v_anchor, "anchor")), ArgPart::Star(cell_load(&v_new_parts, "new_parts"))]))]);
}
return py_cond(py_truthy(&cell_load(&v_new_parts, "new_parts")), { let v_new_parts = v_new_parts.clone(); move || py_call_no_kw(&py_builtin("str"), &[py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &py_arg_list(vec![ArgPart::Star(cell_load(&v_new_parts, "new_parts"))]))]) }, move || v_str("."));
}) });
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_path_child"), v_str("is_path_parent"), v_str("is_same_path_depth")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_other_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_path", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    let t205_unpack = py_unpack(&py_call_no_kw(&cell_load(&v_split_parts, "split_parts"), &[cell_load(&v_other_text, "other_text")]), 2);
    cell_store(&v_other_anchor, t205_unpack[0].clone());
    cell_store(&v_other_parts, t205_unpack[1].clone());
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_same_path_depth")))) {
        return v_bool(py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_parts, "parts")]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_other_parts, "other_parts")])));
    }
    if py_truthy(&v_bool(!py_eq(&py_call_no_kw(&py_builtin("bool"), &[cell_load(&v_anchor, "anchor")]), &py_call_no_kw(&py_builtin("bool"), &[cell_load(&v_other_anchor, "other_anchor")])))) {
        return v_bool(false);
    }
    if py_truthy(&v_bool(!py_eq(&cell_load(&v_anchor, "anchor"), &cell_load(&v_other_anchor, "other_anchor")))) {
        return v_bool(false);
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_path_child")))) {
        return py_and(&v_bool(py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_parts, "parts")]), &py_bin_op("+", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_other_parts, "other_parts")]), &v_int(1)))), { let v_parts = v_parts.clone(); let v_other_parts = v_other_parts.clone(); move || v_bool(py_eq(&py_subscript(&cell_load(&v_parts, "parts"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_unary("-", &v_int(1)), step: v_none() }))), &cell_load(&v_other_parts, "other_parts"))) });
    }
    return py_and(&v_bool(py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_other_parts, "other_parts")]), &py_bin_op("+", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_parts, "parts")]), &v_int(1)))), { let v_other_parts = v_other_parts.clone(); let v_parts = v_parts.clone(); move || v_bool(py_eq(&py_subscript(&cell_load(&v_other_parts, "other_parts"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_unary("-", &v_int(1)), step: v_none() }))), &cell_load(&v_parts, "parts"))) });
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_path_part"), v_str("last_path_part"), v_str("center_path_parts")]), &cell_load(&v_name, "name")))) {
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_parts, "parts")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のパスには取り出せる部分がありません"]))]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("first_path_part")))) {
        return py_subscript(&cell_load(&v_parts, "parts"), &v_int(0));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("last_path_part")))) {
        return py_subscript(&cell_load(&v_parts, "parts"), &py_unary("-", &v_int(1)));
    }
    cell_store(&v_middle, py_bin_op("//", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_parts, "parts")]), &v_int(2)));
    if py_truthy(&py_bin_op("%", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_parts, "parts")]), &v_int(2))) {
        return v_list(vec![py_subscript(&cell_load(&v_parts, "parts"), &cell_load(&v_middle, "middle"))]);
    }
    return v_list(vec![py_subscript(&cell_load(&v_parts, "parts"), &py_bin_op("-", &cell_load(&v_middle, "middle"), &v_int(1))), py_subscript(&cell_load(&v_parts, "parts"), &cell_load(&v_middle, "middle"))]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("duplicate_path_part")))) {
    cell_store(&v_position, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("位置")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_position, "position"), &v_int(0))), { let v_position = v_position.clone(); let v_parts = v_parts.clone(); move || v_bool(py_compare_op(">=", &cell_load(&v_position, "position"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_parts, "parts")]))) })) {
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_parts, "parts")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のパスには取り出せる部分がありません"]))]));
        }
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の位置が範囲外です（0 から ", &py_fstr_value(&py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_parts, "parts")]), &v_int(1)), 0, ""), " までです）"]))]));
    }
    cell_store(&v_duplicated, py_call_no_kw(&py_builtin("list"), &[cell_load(&v_parts, "parts")]));
    let _ = py_call_method_no_kw(&cell_load(&v_duplicated, "duplicated"), "insert", &[py_bin_op("+", &cell_load(&v_position, "position"), &v_int(1)), py_subscript(&cell_load(&v_parts, "parts"), &cell_load(&v_position, "position"))]);
    return py_call_no_kw(&cell_load(&v_rebuild, "rebuild"), &[cell_load(&v_duplicated, "duplicated")]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("rotate_path_parts")))) {
    cell_store(&v_shift, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("ずらす数")]));
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_parts, "parts")))) {
        return py_call_no_kw(&cell_load(&v_rebuild, "rebuild"), &[cell_load(&v_parts, "parts")]);
    }
    cell_store(&v_offset, py_bin_op("%", &cell_load(&v_shift, "shift"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_parts, "parts")])));
    return py_call_no_kw(&cell_load(&v_rebuild, "rebuild"), &[py_bin_op("+", &py_subscript(&cell_load(&v_parts, "parts"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_offset, "offset"), stop: v_none(), step: v_none() }))), &py_subscript(&cell_load(&v_parts, "parts"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_offset, "offset"), step: v_none() }))))]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("sort_path_parts")))) {
    return py_call_no_kw(&cell_load(&v_rebuild, "rebuild"), &[py_call_no_kw(&py_builtin("sorted"), &[cell_load(&v_parts, "parts")])]);
}
cell_store(&v_seen, py_call_no_kw(&py_builtin("set"), &[]));
cell_store(&v_unique, v_list(vec![]));
let t206_iter = py_iterate(&cell_load(&v_parts, "parts"));
loop {
    let Some(t208_item) = py_iter_next(&t206_iter) else { break; };
    cell_store(&v_part, t208_item);
    if py_truthy(&v_bool(!py_contains(&cell_load(&v_seen, "seen"), &cell_load(&v_part, "part")))) {
        let _ = py_call_method_no_kw(&cell_load(&v_seen, "seen"), "add", &[cell_load(&v_part, "part")]);
        let _ = py_call_method_no_kw(&cell_load(&v_unique, "unique"), "append", &[cell_load(&v_part, "part")]);
    }
}
return py_call_no_kw(&cell_load(&v_rebuild, "rebuild"), &[cell_load(&v_unique, "unique")]);
})), ("_file_expansion10", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t209_bound = py_bind("_file_expansion10", &["name", "values", "path", "path_text", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t209_bound[0].clone());
let v_values = cell(t209_bound[1].clone());
let v_path = cell(t209_bound[2].clone());
let v_path_text = cell(t209_bound[3].clone());
let v_line = cell(t209_bound[4].clone());
let v_self = cell(self_value.clone());
let v_counts = cell(v_unbound());
let v_entries = cell(v_unbound());
let v_entry = cell(v_unbound());
let v_error = cell(v_unbound());
let v_extension = cell(v_unbound());
let v_files = cell(v_unbound());
let v_size = cell(v_unbound());
let v_threshold = cell(v_unbound());
let v_totals = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_threshold, v_int(0));
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("list_larger_files"), v_str("count_larger_files")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_threshold, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("大きさ")]));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_threshold, "threshold"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の大きさが範囲外です（0 以上です）"]))]));
    }
}
if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_path, "path"), "is_dir", &[])))) {
    if py_truthy(&py_or(&py_call_method_no_kw(&cell_load(&v_path, "path"), "is_symlink", &[]), { let v_path = v_path.clone(); move || py_call_method_no_kw(&cell_load(&v_path, "path"), "exists", &[]) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダではありません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))]));
    }
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダが見つかりません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))]));
}
let t211_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_entries = v_entries.clone(); let v_path = v_path.clone(); move || {
    cell_store(&v_entries, py_call_no_kw(&py_builtin("list"), &[py_call_method_no_kw(&cell_load(&v_path, "path"), "iterdir", &[])]));
} }));
match t211_result {
    Ok(()) => {}
    Err(t212_exc) => {
        let t212_exc = match t212_exc.downcast::<Value>() {
            Ok(boxed) => *boxed,
            Err(payload) => std::panic::resume_unwind(payload),
        };
        let mut t213_matched = false;
        if !t213_matched && py_exc_matches(&t212_exc, &py_builtin("OSError")) {
            t213_matched = true;
            py_current_exc_push(t212_exc.clone());
            cell_store(&v_error, t212_exc.clone());
            let t214_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダの一覧を読めません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))]));
} }));
            py_current_exc_pop();
            cell_store(&v_error, v_unbound());
            if let Err(payload) = t214_hresult {
                std::panic::resume_unwind(payload);
            }
        }
        if !t213_matched {
            py_raise_value(t212_exc);
        }
    }
}
let t216_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_files = v_files.clone(); let v_entries = v_entries.clone(); move || {
    cell_store(&v_files, { let v_entries = v_entries.clone(); {
    let v_entry = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t218_iter = py_iterate(&cell_load(&v_entries, "entries"));
    loop {
        let Some(t219_item) = py_iter_next(&t218_iter) else { break; };
        cell_store(&v_entry, t219_item);
        if py_truthy(&py_and(&py_call_method_no_kw(&cell_load(&v_entry, "entry"), "is_file", &[]), { let v_entry = v_entry.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_entry, "entry"), "is_symlink", &[]))) })) {
            items.push(v_tuple(vec![cell_load(&v_entry, "entry"), py_attr(&py_call_method_no_kw(&cell_load(&v_entry, "entry"), "stat", &[]), "st_size")]));
        }
    }
    v_list(items)
} });
} }));
match t216_result {
    Ok(()) => {}
    Err(t217_exc) => {
        let t217_exc = match t217_exc.downcast::<Value>() {
            Ok(boxed) => *boxed,
            Err(payload) => std::panic::resume_unwind(payload),
        };
        let mut t220_matched = false;
        if !t220_matched && py_exc_matches(&t217_exc, &py_builtin("OSError")) {
            t220_matched = true;
            py_current_exc_push(t217_exc.clone());
            cell_store(&v_error, t217_exc.clone());
            let t221_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ファイルの情報を読めません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))]));
} }));
            py_current_exc_pop();
            cell_store(&v_error, v_unbound());
            if let Err(payload) = t221_hresult {
                std::panic::resume_unwind(payload);
            }
        }
        if !t220_matched {
            py_raise_value(t217_exc);
        }
    }
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("list_larger_files")))) {
    return py_call_no_kw(&py_builtin("sorted"), &[{ let v_files = v_files.clone(); let v_threshold = v_threshold.clone(); {
    let v_entry = cell(v_unbound());
    let v_size = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_files, "files")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t222_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_entry = v_entry.clone(); let v_size = v_size.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t222_pull = t222_pull.clone(); let v_files = v_files.clone(); let v_threshold = v_threshold.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t223_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t223_item) = t223_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t224_unpack = py_unpack(&t223_item, 2);
                cell_store(&v_entry, t224_unpack[0].clone());
                cell_store(&v_size, t224_unpack[1].clone());
                if !(py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_size, "size"), &cell_load(&v_threshold, "threshold"))))) { continue; }
                return Some(py_attr(&cell_load(&v_entry, "entry"), "name"));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_larger_files")))) {
    return py_call_no_kw(&py_builtin("sum"), &[{ let v_files = v_files.clone(); let v_threshold = v_threshold.clone(); {
    let v__entry = cell(v_unbound());
    let v_size = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_files, "files")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t225_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v__entry = v__entry.clone(); let v_size = v_size.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t225_pull = t225_pull.clone(); let v_files = v_files.clone(); let v_threshold = v_threshold.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t226_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t226_item) = t226_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t227_unpack = py_unpack(&t226_item, 2);
                cell_store(&v__entry, t227_unpack[0].clone());
                cell_store(&v_size, t227_unpack[1].clone());
                if !(py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_size, "size"), &cell_load(&v_threshold, "threshold"))))) { continue; }
                return Some(v_int(1));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }]);
}
cell_store(&v_totals, py_dict_literal(vec![]));
cell_store(&v_counts, py_dict_literal(vec![]));
let t228_iter = py_iterate(&cell_load(&v_files, "files"));
loop {
    let Some(t230_item) = py_iter_next(&t228_iter) else { break; };
    let t231_unpack = py_unpack(&t230_item, 2);
    cell_store(&v_entry, t231_unpack[0].clone());
    cell_store(&v_size, t231_unpack[1].clone());
    cell_store(&v_extension, py_call_method_no_kw(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion._path_suffix"), "_path_suffix"), &[cell_load(&v_entry, "entry")]), "removeprefix", &[v_str(".")]));
    py_set_item(&cell_load(&v_totals, "totals"), &cell_load(&v_extension, "extension"), &py_bin_op("+", &py_call_method_no_kw(&cell_load(&v_totals, "totals"), "get", &[cell_load(&v_extension, "extension"), v_int(0)]), &cell_load(&v_size, "size")));
    py_set_item(&cell_load(&v_counts, "counts"), &cell_load(&v_extension, "extension"), &py_bin_op("+", &py_call_method_no_kw(&cell_load(&v_counts, "counts"), "get", &[cell_load(&v_extension, "extension"), v_int(0)]), &v_int(1)));
}
return { let v_totals = v_totals.clone(); let v_counts = v_counts.clone(); {
    let v_key = cell(v_unbound());
    let result = v_dict();
    let t232_iter = py_iterate(&py_call_no_kw(&py_builtin("sorted"), &[cell_load(&v_totals, "totals")]));
    loop {
        let Some(t233_item) = py_iter_next(&t232_iter) else { break; };
        cell_store(&v_key, t233_item);
        py_dict_set(&result, &cell_load(&v_key, "key"), &py_bin_op("/", &py_subscript(&cell_load(&v_totals, "totals"), &cell_load(&v_key, "key")), &py_subscript(&cell_load(&v_counts, "counts"), &cell_load(&v_key, "key"))));
    }
    result
} };
})), ("_path_expansion11", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t234_bound = py_bind("_path_expansion11", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t234_bound[0].clone());
let v_values = cell(t234_bound[1].clone());
let v_line = cell(t234_bound[2].clone());
let v_self = cell(self_value.clone());
let v_anchor = cell(v_unbound());
let v_changed = cell(v_unbound());
let v_end = cell(v_unbound());
let v_lengths = cell(v_unbound());
let v_lower = cell(v_unbound());
let v_matched = cell(v_unbound());
let v_middle = cell(v_unbound());
let v_normalized = cell(v_unbound());
let v_normalized_path = cell(v_unbound());
let v_offset = cell(v_unbound());
let v_parts = cell(v_unbound());
let v_rebuild = cell(v_unbound());
let v_removed = cell(v_unbound());
let v_segment = cell(v_unbound());
let v_shift = cell(v_unbound());
let v_start = cell(v_unbound());
let v_target = cell(v_unbound());
let v_target_text = cell(v_unbound());
let v_upper = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_target_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_path", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
cell_store(&v_normalized, py_call_method_no_kw(&py_attr(&py_load_global(&g_get("_evaluator_file_expansion.os"), "os"), "path"), "normpath", &[cell_load(&v_target_text, "target_text")]));
cell_store(&v_normalized_path, py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &[cell_load(&v_normalized, "normalized")]));
cell_store(&v_anchor, py_attr(&cell_load(&v_normalized_path, "normalized_path"), "anchor"));
cell_store(&v_parts, { let v_normalized_path = v_normalized_path.clone(); let v_anchor = v_anchor.clone(); {
    let v_part = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t235_iter = py_iterate(&py_attr(&cell_load(&v_normalized_path, "normalized_path"), "parts"));
    loop {
        let Some(t236_item) = py_iter_next(&t235_iter) else { break; };
        cell_store(&v_part, t236_item);
        if py_truthy(&v_bool(!py_eq(&cell_load(&v_part, "part"), &cell_load(&v_anchor, "anchor")))) {
            items.push(cell_load(&v_part, "part"));
        }
    }
    v_list(items)
} });
if py_truthy(&v_bool(py_eq(&cell_load(&v_normalized, "normalized"), &v_str(".")))) {
    cell_store(&v_parts, v_list(vec![]));
}
cell_store(&v_rebuild, { let v_anchor = v_anchor.clone(); py_func("rebuild", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t237_bound = py_bind("rebuild", &["new_parts"], vec![], &[], vec![], args, kwargs);
let v_new_parts = cell(t237_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&cell_load(&v_anchor, "anchor")) {
    return py_call_no_kw(&py_builtin("str"), &[py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &py_arg_list(vec![ArgPart::Arg(cell_load(&v_anchor, "anchor")), ArgPart::Star(cell_load(&v_new_parts, "new_parts"))]))]);
}
return py_cond(py_truthy(&cell_load(&v_new_parts, "new_parts")), { let v_new_parts = v_new_parts.clone(); move || py_call_no_kw(&py_builtin("str"), &[py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &py_arg_list(vec![ArgPart::Star(cell_load(&v_new_parts, "new_parts"))]))]) }, move || v_str("."));
}) });
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_half_path_parts"), v_str("second_half_path_parts")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_middle, py_bin_op("//", &py_bin_op("+", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_parts, "parts")]), &v_int(1)), &v_int(2)));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("first_half_path_parts")))) {
        return py_subscript(&cell_load(&v_parts, "parts"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_middle, "middle"), step: v_none() })));
    }
    return py_subscript(&cell_load(&v_parts, "parts"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_middle, "middle"), stop: v_none(), step: v_none() })));
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("even_index_path_parts"), v_str("odd_index_path_parts")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_start, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("even_index_path_parts")))), move || v_int(0), move || v_int(1)));
    return py_subscript(&cell_load(&v_parts, "parts"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: v_none(), step: v_int(2) })));
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("remove_shortest_path_part"), v_str("remove_longest_path_part")]), &cell_load(&v_name, "name")))) {
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_parts, "parts")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のパスには取り除ける部分がありません"]))]));
    }
    cell_store(&v_lengths, { let v_parts = v_parts.clone(); {
    let v_part = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t238_iter = py_iterate(&cell_load(&v_parts, "parts"));
    loop {
        let Some(t239_item) = py_iter_next(&t238_iter) else { break; };
        cell_store(&v_part, t239_item);
        items.push(py_call_no_kw(&py_builtin("len"), &[cell_load(&v_part, "part")]));
    }
    v_list(items)
} });
    cell_store(&v_target, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("remove_shortest_path_part")))), { let v_lengths = v_lengths.clone(); move || py_call_no_kw(&py_builtin("min"), &[cell_load(&v_lengths, "lengths")]) }, { let v_lengths = v_lengths.clone(); move || py_call_no_kw(&py_builtin("max"), &[cell_load(&v_lengths, "lengths")]) }));
    cell_store(&v_removed, py_call_no_kw(&py_builtin("list"), &[cell_load(&v_parts, "parts")]));
    py_del_item(&cell_load(&v_removed, "removed"), &py_call_method_no_kw(&cell_load(&v_lengths, "lengths"), "index", &[cell_load(&v_target, "target")]));
    return py_call_no_kw(&cell_load(&v_rebuild, "rebuild"), &[cell_load(&v_removed, "removed")]);
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("sort_range_path_parts"), v_str("rotate_range_path_parts")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_start, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("開始位置")]));
    cell_store(&v_end, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("終了位置")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_start, "start"), &v_int(0))), { let v_end = v_end.clone(); let v_start = v_start.clone(); let v_parts = v_parts.clone(); move || py_or(&v_bool(py_compare_op("<", &cell_load(&v_end, "end"), &cell_load(&v_start, "start"))), { let v_end = v_end.clone(); let v_parts = v_parts.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_end, "end"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_parts, "parts")]))) }) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の範囲が範囲外です（0 から ", &py_fstr_value(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_parts, "parts")]), 0, ""), " までで、開始位置は終了位置以下です）"]))]));
    }
    cell_store(&v_changed, py_call_no_kw(&py_builtin("list"), &[cell_load(&v_parts, "parts")]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("sort_range_path_parts")))) {
        py_set_item(&cell_load(&v_changed, "changed"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: cell_load(&v_end, "end"), step: v_none() })), &py_call_no_kw(&py_builtin("sorted"), &[py_subscript(&cell_load(&v_parts, "parts"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: cell_load(&v_end, "end"), step: v_none() })))]));
    } else {
        cell_store(&v_shift, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(3)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("ずらす数")]));
        cell_store(&v_segment, py_subscript(&cell_load(&v_parts, "parts"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: cell_load(&v_end, "end"), step: v_none() }))));
        if py_truthy(&cell_load(&v_segment, "segment")) {
            cell_store(&v_offset, py_bin_op("%", &cell_load(&v_shift, "shift"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_segment, "segment")])));
            py_set_item(&cell_load(&v_changed, "changed"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: cell_load(&v_end, "end"), step: v_none() })), &py_bin_op("+", &py_subscript(&cell_load(&v_segment, "segment"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_offset, "offset"), stop: v_none(), step: v_none() }))), &py_subscript(&cell_load(&v_segment, "segment"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_offset, "offset"), step: v_none() })))));
        }
    }
    return py_call_no_kw(&cell_load(&v_rebuild, "rebuild"), &[cell_load(&v_changed, "changed")]);
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("path_parts_between_lengths"), v_str("count_path_parts_between")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_lower, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("下限")]));
    cell_store(&v_upper, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("上限")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_lower, "lower"), &v_int(0))), { let v_upper = v_upper.clone(); let v_lower = v_lower.clone(); move || v_bool(py_compare_op("<", &cell_load(&v_upper, "upper"), &cell_load(&v_lower, "lower"))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の長さの範囲が範囲外です（下限・上限は 0 以上で、下限は上限以下です）"]))]));
    }
    cell_store(&v_matched, { let v_parts = v_parts.clone(); let v_lower = v_lower.clone(); let v_upper = v_upper.clone(); {
    let v_part = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t240_iter = py_iterate(&cell_load(&v_parts, "parts"));
    loop {
        let Some(t241_item) = py_iter_next(&t240_iter) else { break; };
        cell_store(&v_part, t241_item);
        if py_truthy(&{
    let t242_cmp = cell_load(&v_lower, "lower");
    let mut t243_cmp_result = true;
    let t244_cmp = if t243_cmp_result { py_call_no_kw(&py_builtin("len"), &[cell_load(&v_part, "part")]) } else { v_none() };
    if t243_cmp_result && !py_compare_op("<=", &t242_cmp, &t244_cmp) { t243_cmp_result = false; }
    let t245_cmp = if t243_cmp_result { cell_load(&v_upper, "upper") } else { v_none() };
    if t243_cmp_result && !py_compare_op("<=", &t244_cmp, &t245_cmp) { t243_cmp_result = false; }
    v_bool(t243_cmp_result)
}) {
            items.push(cell_load(&v_part, "part"));
        }
    }
    v_list(items)
} });
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("path_parts_between_lengths")))) {
        return cell_load(&v_matched, "matched");
    }
    return py_call_no_kw(&py_builtin("len"), &[cell_load(&v_matched, "matched")]);
}
return py_call_no_kw(&py_builtin("len"), &[py_call_no_kw(&py_builtin("set"), &[cell_load(&v_parts, "parts")])]);
})), ("_file_expansion11", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t246_bound = py_bind("_file_expansion11", &["name", "values", "path", "path_text", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t246_bound[0].clone());
let v_values = cell(t246_bound[1].clone());
let v_path = cell(t246_bound[2].clone());
let v_path_text = cell(t246_bound[3].clone());
let v_line = cell(t246_bound[4].clone());
let v_self = cell(self_value.clone());
let v_entries = cell(v_unbound());
let v_error = cell(v_unbound());
let v_files = cell(v_unbound());
let v_threshold = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_threshold, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("大きさ")]));
if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_threshold, "threshold"), &v_int(0)))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の大きさが範囲外です（0 以上です）"]))]));
}
if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_path, "path"), "is_dir", &[])))) {
    if py_truthy(&py_or(&py_call_method_no_kw(&cell_load(&v_path, "path"), "is_symlink", &[]), { let v_path = v_path.clone(); move || py_call_method_no_kw(&cell_load(&v_path, "path"), "exists", &[]) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダではありません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))]));
    }
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダが見つかりません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))]));
}
let t248_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_entries = v_entries.clone(); let v_path = v_path.clone(); move || {
    cell_store(&v_entries, py_call_no_kw(&py_builtin("list"), &[py_call_method_no_kw(&cell_load(&v_path, "path"), "iterdir", &[])]));
} }));
match t248_result {
    Ok(()) => {}
    Err(t249_exc) => {
        let t249_exc = match t249_exc.downcast::<Value>() {
            Ok(boxed) => *boxed,
            Err(payload) => std::panic::resume_unwind(payload),
        };
        let mut t250_matched = false;
        if !t250_matched && py_exc_matches(&t249_exc, &py_builtin("OSError")) {
            t250_matched = true;
            py_current_exc_push(t249_exc.clone());
            cell_store(&v_error, t249_exc.clone());
            let t251_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダの一覧を読めません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))]));
} }));
            py_current_exc_pop();
            cell_store(&v_error, v_unbound());
            if let Err(payload) = t251_hresult {
                std::panic::resume_unwind(payload);
            }
        }
        if !t250_matched {
            py_raise_value(t249_exc);
        }
    }
}
let t253_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_files = v_files.clone(); let v_entries = v_entries.clone(); move || {
    cell_store(&v_files, { let v_entries = v_entries.clone(); {
    let v_entry = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t255_iter = py_iterate(&cell_load(&v_entries, "entries"));
    loop {
        let Some(t256_item) = py_iter_next(&t255_iter) else { break; };
        cell_store(&v_entry, t256_item);
        if py_truthy(&py_and(&py_call_method_no_kw(&cell_load(&v_entry, "entry"), "is_file", &[]), { let v_entry = v_entry.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_entry, "entry"), "is_symlink", &[]))) })) {
            items.push(v_tuple(vec![cell_load(&v_entry, "entry"), py_attr(&py_call_method_no_kw(&cell_load(&v_entry, "entry"), "stat", &[]), "st_size")]));
        }
    }
    v_list(items)
} });
} }));
match t253_result {
    Ok(()) => {}
    Err(t254_exc) => {
        let t254_exc = match t254_exc.downcast::<Value>() {
            Ok(boxed) => *boxed,
            Err(payload) => std::panic::resume_unwind(payload),
        };
        let mut t257_matched = false;
        if !t257_matched && py_exc_matches(&t254_exc, &py_builtin("OSError")) {
            t257_matched = true;
            py_current_exc_push(t254_exc.clone());
            cell_store(&v_error, t254_exc.clone());
            let t258_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ファイルの情報を読めません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))]));
} }));
            py_current_exc_pop();
            cell_store(&v_error, v_unbound());
            if let Err(payload) = t258_hresult {
                std::panic::resume_unwind(payload);
            }
        }
        if !t257_matched {
            py_raise_value(t254_exc);
        }
    }
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("list_smaller_files")))) {
    return py_call_no_kw(&py_builtin("sorted"), &[{ let v_files = v_files.clone(); let v_threshold = v_threshold.clone(); {
    let v_entry = cell(v_unbound());
    let v_size = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_files, "files")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t259_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_entry = v_entry.clone(); let v_size = v_size.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t259_pull = t259_pull.clone(); let v_files = v_files.clone(); let v_threshold = v_threshold.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t260_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t260_item) = t260_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t261_unpack = py_unpack(&t260_item, 2);
                cell_store(&v_entry, t261_unpack[0].clone());
                cell_store(&v_size, t261_unpack[1].clone());
                if !(py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_size, "size"), &cell_load(&v_threshold, "threshold"))))) { continue; }
                return Some(py_attr(&cell_load(&v_entry, "entry"), "name"));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }]);
}
return py_call_no_kw(&py_builtin("sum"), &[{ let v_files = v_files.clone(); let v_threshold = v_threshold.clone(); {
    let v__entry = cell(v_unbound());
    let v_size = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_files, "files")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t262_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v__entry = v__entry.clone(); let v_size = v_size.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t262_pull = t262_pull.clone(); let v_files = v_files.clone(); let v_threshold = v_threshold.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t263_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t263_item) = t263_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t264_unpack = py_unpack(&t263_item, 2);
                cell_store(&v__entry, t264_unpack[0].clone());
                cell_store(&v_size, t264_unpack[1].clone());
                if !(py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_size, "size"), &cell_load(&v_threshold, "threshold"))))) { continue; }
                return Some(v_int(1));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }]);
})), ("_path_expansion12", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t265_bound = py_bind("_path_expansion12", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t265_bound[0].clone());
let v_values = cell(t265_bound[1].clone());
let v_line = cell(t265_bound[2].clone());
let v_self = cell(self_value.clone());
let v_anchor = cell(v_unbound());
let v_base = cell(v_unbound());
let v_bound = cell(v_unbound());
let v_changed = cell(v_unbound());
let v_chunks = cell(v_unbound());
let v_count = cell(v_unbound());
let v_end = cell(v_unbound());
let v_extra = cell(v_unbound());
let v_index = cell(v_unbound());
let v_normalized = cell(v_unbound());
let v_normalized_path = cell(v_unbound());
let v_order = cell(v_unbound());
let v_parts = cell(v_unbound());
let v_rebuild = cell(v_unbound());
let v_removed = cell(v_unbound());
let v_shortest = cell(v_unbound());
let v_size = cell(v_unbound());
let v_sizes = cell(v_unbound());
let v_start = cell(v_unbound());
let v_target_text = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_target_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_path", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
cell_store(&v_normalized, py_call_method_no_kw(&py_attr(&py_load_global(&g_get("_evaluator_file_expansion.os"), "os"), "path"), "normpath", &[cell_load(&v_target_text, "target_text")]));
cell_store(&v_normalized_path, py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &[cell_load(&v_normalized, "normalized")]));
cell_store(&v_anchor, py_attr(&cell_load(&v_normalized_path, "normalized_path"), "anchor"));
cell_store(&v_parts, { let v_normalized_path = v_normalized_path.clone(); let v_anchor = v_anchor.clone(); {
    let v_part = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t266_iter = py_iterate(&py_attr(&cell_load(&v_normalized_path, "normalized_path"), "parts"));
    loop {
        let Some(t267_item) = py_iter_next(&t266_iter) else { break; };
        cell_store(&v_part, t267_item);
        if py_truthy(&v_bool(!py_eq(&cell_load(&v_part, "part"), &cell_load(&v_anchor, "anchor")))) {
            items.push(cell_load(&v_part, "part"));
        }
    }
    v_list(items)
} });
if py_truthy(&v_bool(py_eq(&cell_load(&v_normalized, "normalized"), &v_str(".")))) {
    cell_store(&v_parts, v_list(vec![]));
}
cell_store(&v_rebuild, { let v_anchor = v_anchor.clone(); py_func("rebuild", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t268_bound = py_bind("rebuild", &["new_parts"], vec![], &[], vec![], args, kwargs);
let v_new_parts = cell(t268_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&cell_load(&v_anchor, "anchor")) {
    return py_call_no_kw(&py_builtin("str"), &[py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &py_arg_list(vec![ArgPart::Arg(cell_load(&v_anchor, "anchor")), ArgPart::Star(cell_load(&v_new_parts, "new_parts"))]))]);
}
return py_cond(py_truthy(&cell_load(&v_new_parts, "new_parts")), { let v_new_parts = v_new_parts.clone(); move || py_call_no_kw(&py_builtin("str"), &[py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &py_arg_list(vec![ArgPart::Star(cell_load(&v_new_parts, "new_parts"))]))]) }, move || v_str("."));
}) });
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_third_path_parts"), v_str("middle_third_path_parts"), v_str("last_third_path_parts")]), &cell_load(&v_name, "name")))) {
    let t269_unpack = py_unpack(&py_call_no_kw(&py_builtin("divmod"), &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_parts, "parts")]), v_int(3)]), 2);
    cell_store(&v_base, t269_unpack[0].clone());
    cell_store(&v_extra, t269_unpack[1].clone());
    cell_store(&v_sizes, { let v_base = v_base.clone(); let v_extra = v_extra.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t270_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(3)]));
    loop {
        let Some(t271_item) = py_iter_next(&t270_iter) else { break; };
        cell_store(&v_index, t271_item);
        items.push(py_bin_op("+", &cell_load(&v_base, "base"), &py_cond(py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_index, "index"), &cell_load(&v_extra, "extra")))), move || v_int(1), move || v_int(0))));
    }
    v_list(items)
} });
    cell_store(&v_chunks, v_list(vec![]));
    cell_store(&v_start, v_int(0));
    let t272_iter = py_iterate(&cell_load(&v_sizes, "sizes"));
    loop {
        let Some(t274_item) = py_iter_next(&t272_iter) else { break; };
        cell_store(&v_size, t274_item);
        let _ = py_call_method_no_kw(&cell_load(&v_chunks, "chunks"), "append", &[py_subscript(&cell_load(&v_parts, "parts"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_start, "start"), &cell_load(&v_size, "size")), step: v_none() })))]);
        cell_store(&v_start, py_aug_assign("+", &cell_load(&v_start, "start"), &cell_load(&v_size, "size")));
    }
    cell_store(&v_index, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("first_third_path_parts")))), move || v_int(0), { let v_name = v_name.clone(); move || py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("middle_third_path_parts")))), move || v_int(1), move || v_int(2)) }));
    return py_subscript(&cell_load(&v_chunks, "chunks"), &cell_load(&v_index, "index"));
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("drop_shortest_path_parts"), v_str("drop_longest_path_parts"), v_str("keep_shortest_path_parts"), v_str("keep_longest_path_parts")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_count, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("個数")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(0))), { let v_count = v_count.clone(); let v_parts = v_parts.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_count, "count"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_parts, "parts")]))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の個数は 0 から部分の個数（", &py_fstr_value(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_parts, "parts")]), 0, ""), " 個）までで書いてください"]))]));
    }
    cell_store(&v_shortest, v_bool(py_contains(&v_tuple(vec![v_str("drop_shortest_path_parts"), v_str("keep_shortest_path_parts")]), &cell_load(&v_name, "name"))));
    cell_store(&v_order, py_call(&py_builtin("sorted"), &[py_call_no_kw(&py_builtin("range"), &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_parts, "parts")])])], &py_kwargs(vec![(Some("key"), { let v_shortest = v_shortest.clone(); let v_parts = v_parts.clone(); py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t275_bound = py_bind("<lambda>", &["i"], vec![], &[], vec![], args, kwargs);
let v_i = cell(t275_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
return v_tuple(vec![py_cond(py_truthy(&cell_load(&v_shortest, "shortest")), { let v_parts = v_parts.clone(); let v_i = v_i.clone(); move || py_call_no_kw(&py_builtin("len"), &[py_subscript(&cell_load(&v_parts, "parts"), &cell_load(&v_i, "i"))]) }, { let v_parts = v_parts.clone(); let v_i = v_i.clone(); move || py_unary("-", &py_call_no_kw(&py_builtin("len"), &[py_subscript(&cell_load(&v_parts, "parts"), &cell_load(&v_i, "i"))])) }), cell_load(&v_i, "i")]);
}) })])));
    if py_truthy(&py_call_method_no_kw(&cell_load(&v_name, "name"), "startswith", &[v_str("keep_")])) {
        return py_call_no_kw(&cell_load(&v_rebuild, "rebuild"), &[{ let v_order = v_order.clone(); let v_count = v_count.clone(); let v_parts = v_parts.clone(); {
    let v_i = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t276_iter = py_iterate(&py_subscript(&cell_load(&v_order, "order"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_count, "count"), step: v_none() }))));
    loop {
        let Some(t277_item) = py_iter_next(&t276_iter) else { break; };
        cell_store(&v_i, t277_item);
        items.push(py_subscript(&cell_load(&v_parts, "parts"), &cell_load(&v_i, "i")));
    }
    v_list(items)
} }]);
    }
    cell_store(&v_removed, py_call_no_kw(&py_builtin("set"), &[py_subscript(&cell_load(&v_order, "order"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_count, "count"), step: v_none() })))]));
    return py_call_no_kw(&cell_load(&v_rebuild, "rebuild"), &[{ let v_parts = v_parts.clone(); let v_removed = v_removed.clone(); {
    let v_i = cell(v_unbound());
    let v_part = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t278_iter = py_iterate(&py_call_no_kw(&py_builtin("enumerate"), &[cell_load(&v_parts, "parts")]));
    loop {
        let Some(t279_item) = py_iter_next(&t278_iter) else { break; };
        let t280_unpack = py_unpack(&t279_item, 2);
        cell_store(&v_i, t280_unpack[0].clone());
        cell_store(&v_part, t280_unpack[1].clone());
        if py_truthy(&v_bool(!py_contains(&cell_load(&v_removed, "removed"), &cell_load(&v_i, "i")))) {
            items.push(cell_load(&v_part, "part"));
        }
    }
    v_list(items)
} }]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("adjacent_path_part_length_differences")))) {
    return { let v_parts = v_parts.clone(); {
    let v_i = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t281_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_parts, "parts")]), &v_int(1))]));
    loop {
        let Some(t282_item) = py_iter_next(&t281_iter) else { break; };
        cell_store(&v_i, t282_item);
        items.push(py_call_no_kw(&py_builtin("abs"), &[py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[py_subscript(&cell_load(&v_parts, "parts"), &py_bin_op("+", &cell_load(&v_i, "i"), &v_int(1)))]), &py_call_no_kw(&py_builtin("len"), &[py_subscript(&cell_load(&v_parts, "parts"), &cell_load(&v_i, "i"))]))]));
    }
    v_list(items)
} };
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("reverse_sort_range_path_parts")))) {
    cell_store(&v_start, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("開始位置")]));
    cell_store(&v_end, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("終了位置")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_start, "start"), &v_int(0))), { let v_end = v_end.clone(); let v_start = v_start.clone(); let v_parts = v_parts.clone(); move || py_or(&v_bool(py_compare_op("<", &cell_load(&v_end, "end"), &cell_load(&v_start, "start"))), { let v_end = v_end.clone(); let v_parts = v_parts.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_end, "end"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_parts, "parts")]))) }) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の範囲が範囲外です（0 から ", &py_fstr_value(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_parts, "parts")]), 0, ""), " までで、開始位置は終了位置以下です）"]))]));
    }
    cell_store(&v_changed, py_call_no_kw(&py_builtin("list"), &[cell_load(&v_parts, "parts")]));
    py_set_item(&cell_load(&v_changed, "changed"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: cell_load(&v_end, "end"), step: v_none() })), &py_call(&py_builtin("sorted"), &[py_subscript(&cell_load(&v_parts, "parts"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: cell_load(&v_end, "end"), step: v_none() })))], &py_kwargs(vec![(Some("reverse"), v_bool(true))])));
    return py_call_no_kw(&cell_load(&v_rebuild, "rebuild"), &[cell_load(&v_changed, "changed")]);
}
cell_store(&v_bound, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("境界")]));
if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_bound, "bound"), &v_int(0)))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の境界が範囲外です（0 以上です）"]))]));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_path_parts_longer_than")))) {
    return py_call_no_kw(&py_builtin("sum"), &[{ let v_parts = v_parts.clone(); let v_bound = v_bound.clone(); {
    let v_part = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_parts, "parts")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t283_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_part = v_part.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t283_pull = t283_pull.clone(); let v_parts = v_parts.clone(); let v_bound = v_bound.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t284_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t284_item) = t284_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_part, t284_item);
                if !(py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_part, "part")]), &cell_load(&v_bound, "bound"))))) { continue; }
                return Some(v_int(1));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }]);
}
return py_call_no_kw(&py_builtin("sum"), &[{ let v_parts = v_parts.clone(); let v_bound = v_bound.clone(); {
    let v_part = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_parts, "parts")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t285_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_part = v_part.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t285_pull = t285_pull.clone(); let v_parts = v_parts.clone(); let v_bound = v_bound.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t286_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t286_item) = t286_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_part, t286_item);
                if !(py_truthy(&v_bool(py_compare_op("<", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_part, "part")]), &cell_load(&v_bound, "bound"))))) { continue; }
                return Some(v_int(1));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }]);
})), ("_file_expansion12", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t287_bound = py_bind("_file_expansion12", &["name", "values", "path", "path_text", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t287_bound[0].clone());
let v_values = cell(t287_bound[1].clone());
let v_path = cell(t287_bound[2].clone());
let v_path_text = cell(t287_bound[3].clone());
let v_line = cell(t287_bound[4].clone());
let v_self = cell(self_value.clone());
let v_entries = cell(v_unbound());
let v_error = cell(v_unbound());
let v_files = cell(v_unbound());
let v_lower = cell(v_unbound());
let v_matched = cell(v_unbound());
let v_upper = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_lower, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("下限")]));
cell_store(&v_upper, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("上限")]));
if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_lower, "lower"), &v_int(0))), { let v_upper = v_upper.clone(); let v_lower = v_lower.clone(); move || v_bool(py_compare_op("<", &cell_load(&v_upper, "upper"), &cell_load(&v_lower, "lower"))) })) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の大きさの範囲が範囲外です（下限・上限は 0 以上で、下限は上限以下です）"]))]));
}
if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_path, "path"), "is_dir", &[])))) {
    if py_truthy(&py_or(&py_call_method_no_kw(&cell_load(&v_path, "path"), "is_symlink", &[]), { let v_path = v_path.clone(); move || py_call_method_no_kw(&cell_load(&v_path, "path"), "exists", &[]) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダではありません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))]));
    }
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダが見つかりません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))]));
}
let t289_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_entries = v_entries.clone(); let v_path = v_path.clone(); move || {
    cell_store(&v_entries, py_call_no_kw(&py_builtin("list"), &[py_call_method_no_kw(&cell_load(&v_path, "path"), "iterdir", &[])]));
} }));
match t289_result {
    Ok(()) => {}
    Err(t290_exc) => {
        let t290_exc = match t290_exc.downcast::<Value>() {
            Ok(boxed) => *boxed,
            Err(payload) => std::panic::resume_unwind(payload),
        };
        let mut t291_matched = false;
        if !t291_matched && py_exc_matches(&t290_exc, &py_builtin("OSError")) {
            t291_matched = true;
            py_current_exc_push(t290_exc.clone());
            cell_store(&v_error, t290_exc.clone());
            let t292_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダの一覧を読めません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))]));
} }));
            py_current_exc_pop();
            cell_store(&v_error, v_unbound());
            if let Err(payload) = t292_hresult {
                std::panic::resume_unwind(payload);
            }
        }
        if !t291_matched {
            py_raise_value(t290_exc);
        }
    }
}
let t294_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_files = v_files.clone(); let v_entries = v_entries.clone(); move || {
    cell_store(&v_files, { let v_entries = v_entries.clone(); {
    let v_entry = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t296_iter = py_iterate(&cell_load(&v_entries, "entries"));
    loop {
        let Some(t297_item) = py_iter_next(&t296_iter) else { break; };
        cell_store(&v_entry, t297_item);
        if py_truthy(&py_and(&py_call_method_no_kw(&cell_load(&v_entry, "entry"), "is_file", &[]), { let v_entry = v_entry.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_entry, "entry"), "is_symlink", &[]))) })) {
            items.push(v_tuple(vec![cell_load(&v_entry, "entry"), py_attr(&py_call_method_no_kw(&cell_load(&v_entry, "entry"), "stat", &[]), "st_size")]));
        }
    }
    v_list(items)
} });
} }));
match t294_result {
    Ok(()) => {}
    Err(t295_exc) => {
        let t295_exc = match t295_exc.downcast::<Value>() {
            Ok(boxed) => *boxed,
            Err(payload) => std::panic::resume_unwind(payload),
        };
        let mut t298_matched = false;
        if !t298_matched && py_exc_matches(&t295_exc, &py_builtin("OSError")) {
            t298_matched = true;
            py_current_exc_push(t295_exc.clone());
            cell_store(&v_error, t295_exc.clone());
            let t299_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ファイルの情報を読めません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))]));
} }));
            py_current_exc_pop();
            cell_store(&v_error, v_unbound());
            if let Err(payload) = t299_hresult {
                std::panic::resume_unwind(payload);
            }
        }
        if !t298_matched {
            py_raise_value(t295_exc);
        }
    }
}
cell_store(&v_matched, { let v_files = v_files.clone(); let v_lower = v_lower.clone(); let v_upper = v_upper.clone(); {
    let v_entry = cell(v_unbound());
    let v_size = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t300_iter = py_iterate(&cell_load(&v_files, "files"));
    loop {
        let Some(t301_item) = py_iter_next(&t300_iter) else { break; };
        let t302_unpack = py_unpack(&t301_item, 2);
        cell_store(&v_entry, t302_unpack[0].clone());
        cell_store(&v_size, t302_unpack[1].clone());
        if py_truthy(&{
    let t303_cmp = cell_load(&v_lower, "lower");
    let mut t304_cmp_result = true;
    let t305_cmp = if t304_cmp_result { cell_load(&v_size, "size") } else { v_none() };
    if t304_cmp_result && !py_compare_op("<=", &t303_cmp, &t305_cmp) { t304_cmp_result = false; }
    let t306_cmp = if t304_cmp_result { cell_load(&v_upper, "upper") } else { v_none() };
    if t304_cmp_result && !py_compare_op("<=", &t305_cmp, &t306_cmp) { t304_cmp_result = false; }
    v_bool(t304_cmp_result)
}) {
            items.push(py_attr(&cell_load(&v_entry, "entry"), "name"));
        }
    }
    v_list(items)
} });
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("list_files_between_sizes")))) {
    return py_call_no_kw(&py_builtin("sorted"), &[cell_load(&v_matched, "matched")]);
}
return py_call_no_kw(&py_builtin("len"), &[cell_load(&v_matched, "matched")]);
})), ("_path_expansion13", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t307_bound = py_bind("_path_expansion13", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t307_bound[0].clone());
let v_values = cell(t307_bound[1].clone());
let v_line = cell(t307_bound[2].clone());
let v_self = cell(self_value.clone());
let v_anchor = cell(v_unbound());
let v_base = cell(v_unbound());
let v_bound = cell(v_unbound());
let v_extra = cell(v_unbound());
let v_index = cell(v_unbound());
let v_lengths = cell(v_unbound());
let v_normalized = cell(v_unbound());
let v_normalized_path = cell(v_unbound());
let v_pairs = cell(v_unbound());
let v_parts = cell(v_unbound());
let v_size = cell(v_unbound());
let v_sizes = cell(v_unbound());
let v_start = cell(v_unbound());
let v_starts = cell(v_unbound());
let v_target_text = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_target_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_path", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
cell_store(&v_normalized, py_call_method_no_kw(&py_attr(&py_load_global(&g_get("_evaluator_file_expansion.os"), "os"), "path"), "normpath", &[cell_load(&v_target_text, "target_text")]));
cell_store(&v_normalized_path, py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &[cell_load(&v_normalized, "normalized")]));
cell_store(&v_anchor, py_attr(&cell_load(&v_normalized_path, "normalized_path"), "anchor"));
cell_store(&v_parts, { let v_normalized_path = v_normalized_path.clone(); let v_anchor = v_anchor.clone(); {
    let v_part = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t308_iter = py_iterate(&py_attr(&cell_load(&v_normalized_path, "normalized_path"), "parts"));
    loop {
        let Some(t309_item) = py_iter_next(&t308_iter) else { break; };
        cell_store(&v_part, t309_item);
        if py_truthy(&v_bool(!py_eq(&cell_load(&v_part, "part"), &cell_load(&v_anchor, "anchor")))) {
            items.push(cell_load(&v_part, "part"));
        }
    }
    v_list(items)
} });
if py_truthy(&v_bool(py_eq(&cell_load(&v_normalized, "normalized"), &v_str(".")))) {
    cell_store(&v_parts, v_list(vec![]));
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_quarter_path_parts"), v_str("second_quarter_path_parts"), v_str("third_quarter_path_parts"), v_str("fourth_quarter_path_parts")]), &cell_load(&v_name, "name")))) {
    let t310_unpack = py_unpack(&py_call_no_kw(&py_builtin("divmod"), &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_parts, "parts")]), v_int(4)]), 2);
    cell_store(&v_base, t310_unpack[0].clone());
    cell_store(&v_extra, t310_unpack[1].clone());
    cell_store(&v_sizes, { let v_base = v_base.clone(); let v_extra = v_extra.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t311_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(4)]));
    loop {
        let Some(t312_item) = py_iter_next(&t311_iter) else { break; };
        cell_store(&v_index, t312_item);
        items.push(py_bin_op("+", &cell_load(&v_base, "base"), &py_cond(py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_index, "index"), &cell_load(&v_extra, "extra")))), move || v_int(1), move || v_int(0))));
    }
    v_list(items)
} });
    cell_store(&v_starts, v_list(vec![v_int(0)]));
    let t313_iter = py_iterate(&py_subscript(&cell_load(&v_sizes, "sizes"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_unary("-", &v_int(1)), step: v_none() }))));
    loop {
        let Some(t315_item) = py_iter_next(&t313_iter) else { break; };
        cell_store(&v_size, t315_item);
        let _ = py_call_method_no_kw(&cell_load(&v_starts, "starts"), "append", &[py_bin_op("+", &py_subscript(&cell_load(&v_starts, "starts"), &py_unary("-", &v_int(1))), &cell_load(&v_size, "size"))]);
    }
    cell_store(&v_index, py_call_method_no_kw(&v_tuple(vec![v_str("first_quarter_path_parts"), v_str("second_quarter_path_parts"), v_str("third_quarter_path_parts"), v_str("fourth_quarter_path_parts")]), "index", &[cell_load(&v_name, "name")]));
    cell_store(&v_start, py_subscript(&cell_load(&v_starts, "starts"), &cell_load(&v_index, "index")));
    return py_subscript(&cell_load(&v_parts, "parts"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_start, "start"), &py_subscript(&cell_load(&v_sizes, "sizes"), &cell_load(&v_index, "index"))), step: v_none() })));
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("adjacent_path_part_length_maxima"), v_str("adjacent_path_part_length_minima"), v_str("adjacent_path_part_length_averages")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_lengths, { let v_parts = v_parts.clone(); {
    let v_part = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t316_iter = py_iterate(&cell_load(&v_parts, "parts"));
    loop {
        let Some(t317_item) = py_iter_next(&t316_iter) else { break; };
        cell_store(&v_part, t317_item);
        items.push(py_call_no_kw(&py_builtin("len"), &[cell_load(&v_part, "part")]));
    }
    v_list(items)
} });
    cell_store(&v_pairs, py_call_no_kw(&py_builtin("list"), &[py_call(&py_builtin("zip"), &[cell_load(&v_lengths, "lengths"), py_subscript(&cell_load(&v_lengths, "lengths"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() })))], &py_kwargs(vec![(Some("strict"), v_bool(false))]))]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("adjacent_path_part_length_maxima")))) {
        return { let v_pairs = v_pairs.clone(); {
    let v_left = cell(v_unbound());
    let v_right = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t318_iter = py_iterate(&cell_load(&v_pairs, "pairs"));
    loop {
        let Some(t319_item) = py_iter_next(&t318_iter) else { break; };
        let t320_unpack = py_unpack(&t319_item, 2);
        cell_store(&v_left, t320_unpack[0].clone());
        cell_store(&v_right, t320_unpack[1].clone());
        items.push(py_call_no_kw(&py_builtin("max"), &[cell_load(&v_left, "left"), cell_load(&v_right, "right")]));
    }
    v_list(items)
} };
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("adjacent_path_part_length_minima")))) {
        return { let v_pairs = v_pairs.clone(); {
    let v_left = cell(v_unbound());
    let v_right = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t321_iter = py_iterate(&cell_load(&v_pairs, "pairs"));
    loop {
        let Some(t322_item) = py_iter_next(&t321_iter) else { break; };
        let t323_unpack = py_unpack(&t322_item, 2);
        cell_store(&v_left, t323_unpack[0].clone());
        cell_store(&v_right, t323_unpack[1].clone());
        items.push(py_call_no_kw(&py_builtin("min"), &[cell_load(&v_left, "left"), cell_load(&v_right, "right")]));
    }
    v_list(items)
} };
    }
    return { let v_pairs = v_pairs.clone(); let v_self = v_self.clone(); {
    let v_left = cell(v_unbound());
    let v_right = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t324_iter = py_iterate(&cell_load(&v_pairs, "pairs"));
    loop {
        let Some(t325_item) = py_iter_next(&t324_iter) else { break; };
        let t326_unpack = py_unpack(&t325_item, 2);
        cell_store(&v_left, t326_unpack[0].clone());
        cell_store(&v_right, t326_unpack[1].clone());
        items.push(py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[v_list(vec![cell_load(&v_left, "left"), cell_load(&v_right, "right")])]), &v_int(2)));
    }
    v_list(items)
} };
}
cell_store(&v_bound, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("境界")]));
if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_bound, "bound"), &v_int(0)))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の境界が範囲外です（0 以上です）"]))]));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_path_parts_at_least_length")))) {
    return py_call_no_kw(&py_builtin("sum"), &[{ let v_parts = v_parts.clone(); let v_bound = v_bound.clone(); {
    let v_part = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_parts, "parts")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t327_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_part = v_part.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t327_pull = t327_pull.clone(); let v_parts = v_parts.clone(); let v_bound = v_bound.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t328_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t328_item) = t328_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_part, t328_item);
                if !(py_truthy(&v_bool(py_compare_op(">=", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_part, "part")]), &cell_load(&v_bound, "bound"))))) { continue; }
                return Some(v_int(1));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_path_parts_at_most_length")))) {
    return py_call_no_kw(&py_builtin("sum"), &[{ let v_parts = v_parts.clone(); let v_bound = v_bound.clone(); {
    let v_part = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_parts, "parts")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t329_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_part = v_part.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t329_pull = t329_pull.clone(); let v_parts = v_parts.clone(); let v_bound = v_bound.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t330_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t330_item) = t330_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_part, t330_item);
                if !(py_truthy(&v_bool(py_compare_op("<=", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_part, "part")]), &cell_load(&v_bound, "bound"))))) { continue; }
                return Some(v_int(1));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("path_parts_longer_than")))) {
    return { let v_parts = v_parts.clone(); let v_bound = v_bound.clone(); {
    let v_part = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t331_iter = py_iterate(&cell_load(&v_parts, "parts"));
    loop {
        let Some(t332_item) = py_iter_next(&t331_iter) else { break; };
        cell_store(&v_part, t332_item);
        if py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_part, "part")]), &cell_load(&v_bound, "bound")))) {
            items.push(cell_load(&v_part, "part"));
        }
    }
    v_list(items)
} };
}
return { let v_parts = v_parts.clone(); let v_bound = v_bound.clone(); {
    let v_part = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t333_iter = py_iterate(&cell_load(&v_parts, "parts"));
    loop {
        let Some(t334_item) = py_iter_next(&t333_iter) else { break; };
        cell_store(&v_part, t334_item);
        if py_truthy(&v_bool(py_compare_op("<", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_part, "part")]), &cell_load(&v_bound, "bound")))) {
            items.push(cell_load(&v_part, "part"));
        }
    }
    v_list(items)
} };
})), ("_file_expansion13", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t335_bound = py_bind("_file_expansion13", &["name", "values", "path", "path_text", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t335_bound[0].clone());
let v_values = cell(t335_bound[1].clone());
let v_path = cell(t335_bound[2].clone());
let v_path_text = cell(t335_bound[3].clone());
let v_line = cell(t335_bound[4].clone());
let v_self = cell(self_value.clone());
let v_bound = cell(v_unbound());
let v_entries = cell(v_unbound());
let v_error = cell(v_unbound());
let v_files = cell(v_unbound());
let v_matched = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_bound, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("境界")]));
if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_bound, "bound"), &v_int(0)))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の境界が範囲外です（0 以上です）"]))]));
}
if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_path, "path"), "is_dir", &[])))) {
    if py_truthy(&py_or(&py_call_method_no_kw(&cell_load(&v_path, "path"), "is_symlink", &[]), { let v_path = v_path.clone(); move || py_call_method_no_kw(&cell_load(&v_path, "path"), "exists", &[]) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダではありません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))]));
    }
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダが見つかりません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))]));
}
let t337_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_entries = v_entries.clone(); let v_path = v_path.clone(); move || {
    cell_store(&v_entries, py_call_no_kw(&py_builtin("list"), &[py_call_method_no_kw(&cell_load(&v_path, "path"), "iterdir", &[])]));
} }));
match t337_result {
    Ok(()) => {}
    Err(t338_exc) => {
        let t338_exc = match t338_exc.downcast::<Value>() {
            Ok(boxed) => *boxed,
            Err(payload) => std::panic::resume_unwind(payload),
        };
        let mut t339_matched = false;
        if !t339_matched && py_exc_matches(&t338_exc, &py_builtin("OSError")) {
            t339_matched = true;
            py_current_exc_push(t338_exc.clone());
            cell_store(&v_error, t338_exc.clone());
            let t340_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダの一覧を読めません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))]));
} }));
            py_current_exc_pop();
            cell_store(&v_error, v_unbound());
            if let Err(payload) = t340_hresult {
                std::panic::resume_unwind(payload);
            }
        }
        if !t339_matched {
            py_raise_value(t338_exc);
        }
    }
}
let t342_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_files = v_files.clone(); let v_entries = v_entries.clone(); move || {
    cell_store(&v_files, { let v_entries = v_entries.clone(); {
    let v_entry = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t344_iter = py_iterate(&cell_load(&v_entries, "entries"));
    loop {
        let Some(t345_item) = py_iter_next(&t344_iter) else { break; };
        cell_store(&v_entry, t345_item);
        if py_truthy(&py_and(&py_call_method_no_kw(&cell_load(&v_entry, "entry"), "is_file", &[]), { let v_entry = v_entry.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_entry, "entry"), "is_symlink", &[]))) })) {
            items.push(v_tuple(vec![cell_load(&v_entry, "entry"), py_attr(&py_call_method_no_kw(&cell_load(&v_entry, "entry"), "stat", &[]), "st_size")]));
        }
    }
    v_list(items)
} });
} }));
match t342_result {
    Ok(()) => {}
    Err(t343_exc) => {
        let t343_exc = match t343_exc.downcast::<Value>() {
            Ok(boxed) => *boxed,
            Err(payload) => std::panic::resume_unwind(payload),
        };
        let mut t346_matched = false;
        if !t346_matched && py_exc_matches(&t343_exc, &py_builtin("OSError")) {
            t346_matched = true;
            py_current_exc_push(t343_exc.clone());
            cell_store(&v_error, t343_exc.clone());
            let t347_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ファイルの情報を読めません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))]));
} }));
            py_current_exc_pop();
            cell_store(&v_error, v_unbound());
            if let Err(payload) = t347_hresult {
                std::panic::resume_unwind(payload);
            }
        }
        if !t346_matched {
            py_raise_value(t343_exc);
        }
    }
}
cell_store(&v_matched, { let v_files = v_files.clone(); let v_bound = v_bound.clone(); {
    let v_entry = cell(v_unbound());
    let v_size = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t348_iter = py_iterate(&cell_load(&v_files, "files"));
    loop {
        let Some(t349_item) = py_iter_next(&t348_iter) else { break; };
        let t350_unpack = py_unpack(&t349_item, 2);
        cell_store(&v_entry, t350_unpack[0].clone());
        cell_store(&v_size, t350_unpack[1].clone());
        if py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_size, "size"), &cell_load(&v_bound, "bound")))) {
            items.push(py_attr(&cell_load(&v_entry, "entry"), "name"));
        }
    }
    v_list(items)
} });
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("list_files_at_least_size")))) {
    return py_call_no_kw(&py_builtin("sorted"), &[cell_load(&v_matched, "matched")]);
}
return py_call_no_kw(&py_builtin("len"), &[cell_load(&v_matched, "matched")]);
})), ("_path_expansion14", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t351_bound = py_bind("_path_expansion14", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t351_bound[0].clone());
let v_values = cell(t351_bound[1].clone());
let v_line = cell(t351_bound[2].clone());
let v_self = cell(self_value.clone());
let v_anchor = cell(v_unbound());
let v_base = cell(v_unbound());
let v_bound = cell(v_unbound());
let v_extra = cell(v_unbound());
let v_fifths = cell(v_unbound());
let v_index = cell(v_unbound());
let v_lengths = cell(v_unbound());
let v_normalized = cell(v_unbound());
let v_normalized_path = cell(v_unbound());
let v_parts = cell(v_unbound());
let v_size = cell(v_unbound());
let v_sizes = cell(v_unbound());
let v_start = cell(v_unbound());
let v_starts = cell(v_unbound());
let v_target_text = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_target_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_path", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
cell_store(&v_normalized, py_call_method_no_kw(&py_attr(&py_load_global(&g_get("_evaluator_file_expansion.os"), "os"), "path"), "normpath", &[cell_load(&v_target_text, "target_text")]));
cell_store(&v_normalized_path, py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &[cell_load(&v_normalized, "normalized")]));
cell_store(&v_anchor, py_attr(&cell_load(&v_normalized_path, "normalized_path"), "anchor"));
cell_store(&v_parts, { let v_normalized_path = v_normalized_path.clone(); let v_anchor = v_anchor.clone(); {
    let v_part = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t352_iter = py_iterate(&py_attr(&cell_load(&v_normalized_path, "normalized_path"), "parts"));
    loop {
        let Some(t353_item) = py_iter_next(&t352_iter) else { break; };
        cell_store(&v_part, t353_item);
        if py_truthy(&v_bool(!py_eq(&cell_load(&v_part, "part"), &cell_load(&v_anchor, "anchor")))) {
            items.push(cell_load(&v_part, "part"));
        }
    }
    v_list(items)
} });
if py_truthy(&v_bool(py_eq(&cell_load(&v_normalized, "normalized"), &v_str(".")))) {
    cell_store(&v_parts, v_list(vec![]));
}
cell_store(&v_fifths, v_tuple(vec![v_str("first_fifth_path_parts"), v_str("second_fifth_path_parts"), v_str("third_fifth_path_parts"), v_str("fourth_fifth_path_parts"), v_str("fifth_fifth_path_parts")]));
if py_truthy(&v_bool(py_contains(&cell_load(&v_fifths, "fifths"), &cell_load(&v_name, "name")))) {
    let t354_unpack = py_unpack(&py_call_no_kw(&py_builtin("divmod"), &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_parts, "parts")]), v_int(5)]), 2);
    cell_store(&v_base, t354_unpack[0].clone());
    cell_store(&v_extra, t354_unpack[1].clone());
    cell_store(&v_sizes, { let v_base = v_base.clone(); let v_extra = v_extra.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t355_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(5)]));
    loop {
        let Some(t356_item) = py_iter_next(&t355_iter) else { break; };
        cell_store(&v_index, t356_item);
        items.push(py_bin_op("+", &cell_load(&v_base, "base"), &py_cond(py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_index, "index"), &cell_load(&v_extra, "extra")))), move || v_int(1), move || v_int(0))));
    }
    v_list(items)
} });
    cell_store(&v_starts, v_list(vec![v_int(0)]));
    let t357_iter = py_iterate(&py_subscript(&cell_load(&v_sizes, "sizes"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_unary("-", &v_int(1)), step: v_none() }))));
    loop {
        let Some(t359_item) = py_iter_next(&t357_iter) else { break; };
        cell_store(&v_size, t359_item);
        let _ = py_call_method_no_kw(&cell_load(&v_starts, "starts"), "append", &[py_bin_op("+", &py_subscript(&cell_load(&v_starts, "starts"), &py_unary("-", &v_int(1))), &cell_load(&v_size, "size"))]);
    }
    cell_store(&v_index, py_call_method_no_kw(&cell_load(&v_fifths, "fifths"), "index", &[cell_load(&v_name, "name")]));
    cell_store(&v_start, py_subscript(&cell_load(&v_starts, "starts"), &cell_load(&v_index, "index")));
    return py_subscript(&cell_load(&v_parts, "parts"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_start, "start"), &py_subscript(&cell_load(&v_sizes, "sizes"), &cell_load(&v_index, "index"))), step: v_none() })));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("adjacent_path_part_length_sums")))) {
    cell_store(&v_lengths, { let v_parts = v_parts.clone(); {
    let v_part = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t360_iter = py_iterate(&cell_load(&v_parts, "parts"));
    loop {
        let Some(t361_item) = py_iter_next(&t360_iter) else { break; };
        cell_store(&v_part, t361_item);
        items.push(py_call_no_kw(&py_builtin("len"), &[cell_load(&v_part, "part")]));
    }
    v_list(items)
} });
    return { let v_lengths = v_lengths.clone(); {
    let v_left = cell(v_unbound());
    let v_right = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t362_iter = py_iterate(&py_call(&py_builtin("zip"), &[cell_load(&v_lengths, "lengths"), py_subscript(&cell_load(&v_lengths, "lengths"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() })))], &py_kwargs(vec![(Some("strict"), v_bool(false))])));
    loop {
        let Some(t363_item) = py_iter_next(&t362_iter) else { break; };
        let t364_unpack = py_unpack(&t363_item, 2);
        cell_store(&v_left, t364_unpack[0].clone());
        cell_store(&v_right, t364_unpack[1].clone());
        items.push(py_bin_op("+", &cell_load(&v_left, "left"), &cell_load(&v_right, "right")));
    }
    v_list(items)
} };
}
cell_store(&v_bound, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("境界")]));
if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_bound, "bound"), &v_int(0)))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の境界が範囲外です（0 以上です）"]))]));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("path_parts_at_least_length")))) {
    return { let v_parts = v_parts.clone(); let v_bound = v_bound.clone(); {
    let v_part = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t365_iter = py_iterate(&cell_load(&v_parts, "parts"));
    loop {
        let Some(t366_item) = py_iter_next(&t365_iter) else { break; };
        cell_store(&v_part, t366_item);
        if py_truthy(&v_bool(py_compare_op(">=", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_part, "part")]), &cell_load(&v_bound, "bound")))) {
            items.push(cell_load(&v_part, "part"));
        }
    }
    v_list(items)
} };
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("path_parts_at_most_length")))) {
    return { let v_parts = v_parts.clone(); let v_bound = v_bound.clone(); {
    let v_part = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t367_iter = py_iterate(&cell_load(&v_parts, "parts"));
    loop {
        let Some(t368_item) = py_iter_next(&t367_iter) else { break; };
        cell_store(&v_part, t368_item);
        if py_truthy(&v_bool(py_compare_op("<=", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_part, "part")]), &cell_load(&v_bound, "bound")))) {
            items.push(cell_load(&v_part, "part"));
        }
    }
    v_list(items)
} };
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("path_parts_exactly_length")))) {
    return { let v_parts = v_parts.clone(); let v_bound = v_bound.clone(); {
    let v_part = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t369_iter = py_iterate(&cell_load(&v_parts, "parts"));
    loop {
        let Some(t370_item) = py_iter_next(&t369_iter) else { break; };
        cell_store(&v_part, t370_item);
        if py_truthy(&v_bool(py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_part, "part")]), &cell_load(&v_bound, "bound")))) {
            items.push(cell_load(&v_part, "part"));
        }
    }
    v_list(items)
} };
}
return py_call_no_kw(&py_builtin("sum"), &[{ let v_parts = v_parts.clone(); let v_bound = v_bound.clone(); {
    let v_part = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_parts, "parts")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t371_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_part = v_part.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t371_pull = t371_pull.clone(); let v_parts = v_parts.clone(); let v_bound = v_bound.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t372_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t372_item) = t372_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_part, t372_item);
                if !(py_truthy(&v_bool(py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_part, "part")]), &cell_load(&v_bound, "bound"))))) { continue; }
                return Some(v_int(1));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }]);
})), ("_file_expansion14", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t373_bound = py_bind("_file_expansion14", &["name", "values", "path", "path_text", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t373_bound[0].clone());
let v_values = cell(t373_bound[1].clone());
let v_path = cell(t373_bound[2].clone());
let v_path_text = cell(t373_bound[3].clone());
let v_line = cell(t373_bound[4].clone());
let v_self = cell(self_value.clone());
let v_bound = cell(v_unbound());
let v_entries = cell(v_unbound());
let v_error = cell(v_unbound());
let v_files = cell(v_unbound());
let v_matched = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_bound, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("境界")]));
if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_bound, "bound"), &v_int(0)))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の境界が範囲外です（0 以上です）"]))]));
}
if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_path, "path"), "is_dir", &[])))) {
    if py_truthy(&py_or(&py_call_method_no_kw(&cell_load(&v_path, "path"), "is_symlink", &[]), { let v_path = v_path.clone(); move || py_call_method_no_kw(&cell_load(&v_path, "path"), "exists", &[]) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダではありません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))]));
    }
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダが見つかりません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))]));
}
let t375_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_entries = v_entries.clone(); let v_path = v_path.clone(); move || {
    cell_store(&v_entries, py_call_no_kw(&py_builtin("list"), &[py_call_method_no_kw(&cell_load(&v_path, "path"), "iterdir", &[])]));
} }));
match t375_result {
    Ok(()) => {}
    Err(t376_exc) => {
        let t376_exc = match t376_exc.downcast::<Value>() {
            Ok(boxed) => *boxed,
            Err(payload) => std::panic::resume_unwind(payload),
        };
        let mut t377_matched = false;
        if !t377_matched && py_exc_matches(&t376_exc, &py_builtin("OSError")) {
            t377_matched = true;
            py_current_exc_push(t376_exc.clone());
            cell_store(&v_error, t376_exc.clone());
            let t378_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダの一覧を読めません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))]));
} }));
            py_current_exc_pop();
            cell_store(&v_error, v_unbound());
            if let Err(payload) = t378_hresult {
                std::panic::resume_unwind(payload);
            }
        }
        if !t377_matched {
            py_raise_value(t376_exc);
        }
    }
}
let t380_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_files = v_files.clone(); let v_entries = v_entries.clone(); move || {
    cell_store(&v_files, { let v_entries = v_entries.clone(); {
    let v_entry = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t382_iter = py_iterate(&cell_load(&v_entries, "entries"));
    loop {
        let Some(t383_item) = py_iter_next(&t382_iter) else { break; };
        cell_store(&v_entry, t383_item);
        if py_truthy(&py_and(&py_call_method_no_kw(&cell_load(&v_entry, "entry"), "is_file", &[]), { let v_entry = v_entry.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_entry, "entry"), "is_symlink", &[]))) })) {
            items.push(v_tuple(vec![cell_load(&v_entry, "entry"), py_attr(&py_call_method_no_kw(&cell_load(&v_entry, "entry"), "stat", &[]), "st_size")]));
        }
    }
    v_list(items)
} });
} }));
match t380_result {
    Ok(()) => {}
    Err(t381_exc) => {
        let t381_exc = match t381_exc.downcast::<Value>() {
            Ok(boxed) => *boxed,
            Err(payload) => std::panic::resume_unwind(payload),
        };
        let mut t384_matched = false;
        if !t384_matched && py_exc_matches(&t381_exc, &py_builtin("OSError")) {
            t384_matched = true;
            py_current_exc_push(t381_exc.clone());
            cell_store(&v_error, t381_exc.clone());
            let t385_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ファイルの情報を読めません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))]));
} }));
            py_current_exc_pop();
            cell_store(&v_error, v_unbound());
            if let Err(payload) = t385_hresult {
                std::panic::resume_unwind(payload);
            }
        }
        if !t384_matched {
            py_raise_value(t381_exc);
        }
    }
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("list_files_at_most_size"), v_str("count_files_at_most_size")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_matched, { let v_files = v_files.clone(); let v_bound = v_bound.clone(); {
    let v_entry = cell(v_unbound());
    let v_size = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t386_iter = py_iterate(&cell_load(&v_files, "files"));
    loop {
        let Some(t387_item) = py_iter_next(&t386_iter) else { break; };
        let t388_unpack = py_unpack(&t387_item, 2);
        cell_store(&v_entry, t388_unpack[0].clone());
        cell_store(&v_size, t388_unpack[1].clone());
        if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_size, "size"), &cell_load(&v_bound, "bound")))) {
            items.push(py_attr(&cell_load(&v_entry, "entry"), "name"));
        }
    }
    v_list(items)
} });
} else {
    cell_store(&v_matched, { let v_files = v_files.clone(); let v_bound = v_bound.clone(); {
    let v_entry = cell(v_unbound());
    let v_size = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t389_iter = py_iterate(&cell_load(&v_files, "files"));
    loop {
        let Some(t390_item) = py_iter_next(&t389_iter) else { break; };
        let t391_unpack = py_unpack(&t390_item, 2);
        cell_store(&v_entry, t391_unpack[0].clone());
        cell_store(&v_size, t391_unpack[1].clone());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_size, "size"), &cell_load(&v_bound, "bound")))) {
            items.push(py_attr(&cell_load(&v_entry, "entry"), "name"));
        }
    }
    v_list(items)
} });
}
if py_truthy(&py_call_method_no_kw(&cell_load(&v_name, "name"), "startswith", &[v_str("list_")])) {
    return py_call_no_kw(&py_builtin("sorted"), &[cell_load(&v_matched, "matched")]);
}
return py_call_no_kw(&py_builtin("len"), &[cell_load(&v_matched, "matched")]);
})), ("_path_expansion15", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t392_bound = py_bind("_path_expansion15", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t392_bound[0].clone());
let v_values = cell(t392_bound[1].clone());
let v_line = cell(t392_bound[2].clone());
let v_self = cell(self_value.clone());
let v_anchor = cell(v_unbound());
let v_base = cell(v_unbound());
let v_bound = cell(v_unbound());
let v_extra = cell(v_unbound());
let v_index = cell(v_unbound());
let v_lengths = cell(v_unbound());
let v_normalized = cell(v_unbound());
let v_normalized_path = cell(v_unbound());
let v_parts = cell(v_unbound());
let v_sixths = cell(v_unbound());
let v_size = cell(v_unbound());
let v_sizes = cell(v_unbound());
let v_start = cell(v_unbound());
let v_starts = cell(v_unbound());
let v_target_text = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_target_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_path", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
cell_store(&v_normalized, py_call_method_no_kw(&py_attr(&py_load_global(&g_get("_evaluator_file_expansion.os"), "os"), "path"), "normpath", &[cell_load(&v_target_text, "target_text")]));
cell_store(&v_normalized_path, py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &[cell_load(&v_normalized, "normalized")]));
cell_store(&v_anchor, py_attr(&cell_load(&v_normalized_path, "normalized_path"), "anchor"));
cell_store(&v_parts, { let v_normalized_path = v_normalized_path.clone(); let v_anchor = v_anchor.clone(); {
    let v_part = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t393_iter = py_iterate(&py_attr(&cell_load(&v_normalized_path, "normalized_path"), "parts"));
    loop {
        let Some(t394_item) = py_iter_next(&t393_iter) else { break; };
        cell_store(&v_part, t394_item);
        if py_truthy(&v_bool(!py_eq(&cell_load(&v_part, "part"), &cell_load(&v_anchor, "anchor")))) {
            items.push(cell_load(&v_part, "part"));
        }
    }
    v_list(items)
} });
if py_truthy(&v_bool(py_eq(&cell_load(&v_normalized, "normalized"), &v_str(".")))) {
    cell_store(&v_parts, v_list(vec![]));
}
cell_store(&v_sixths, v_tuple(vec![v_str("first_sixth_path_parts"), v_str("second_sixth_path_parts"), v_str("third_sixth_path_parts"), v_str("fourth_sixth_path_parts"), v_str("fifth_sixth_path_parts"), v_str("sixth_sixth_path_parts")]));
if py_truthy(&v_bool(py_contains(&cell_load(&v_sixths, "sixths"), &cell_load(&v_name, "name")))) {
    let t395_unpack = py_unpack(&py_call_no_kw(&py_builtin("divmod"), &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_parts, "parts")]), v_int(6)]), 2);
    cell_store(&v_base, t395_unpack[0].clone());
    cell_store(&v_extra, t395_unpack[1].clone());
    cell_store(&v_sizes, { let v_base = v_base.clone(); let v_extra = v_extra.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t396_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(6)]));
    loop {
        let Some(t397_item) = py_iter_next(&t396_iter) else { break; };
        cell_store(&v_index, t397_item);
        items.push(py_bin_op("+", &cell_load(&v_base, "base"), &py_cond(py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_index, "index"), &cell_load(&v_extra, "extra")))), move || v_int(1), move || v_int(0))));
    }
    v_list(items)
} });
    cell_store(&v_starts, v_list(vec![v_int(0)]));
    let t398_iter = py_iterate(&py_subscript(&cell_load(&v_sizes, "sizes"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_unary("-", &v_int(1)), step: v_none() }))));
    loop {
        let Some(t400_item) = py_iter_next(&t398_iter) else { break; };
        cell_store(&v_size, t400_item);
        let _ = py_call_method_no_kw(&cell_load(&v_starts, "starts"), "append", &[py_bin_op("+", &py_subscript(&cell_load(&v_starts, "starts"), &py_unary("-", &v_int(1))), &cell_load(&v_size, "size"))]);
    }
    cell_store(&v_index, py_call_method_no_kw(&cell_load(&v_sixths, "sixths"), "index", &[cell_load(&v_name, "name")]));
    cell_store(&v_start, py_subscript(&cell_load(&v_starts, "starts"), &cell_load(&v_index, "index")));
    return py_subscript(&cell_load(&v_parts, "parts"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_start, "start"), &py_subscript(&cell_load(&v_sizes, "sizes"), &cell_load(&v_index, "index"))), step: v_none() })));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("adjacent_path_part_length_products")))) {
    cell_store(&v_lengths, { let v_parts = v_parts.clone(); {
    let v_part = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t401_iter = py_iterate(&cell_load(&v_parts, "parts"));
    loop {
        let Some(t402_item) = py_iter_next(&t401_iter) else { break; };
        cell_store(&v_part, t402_item);
        items.push(py_call_no_kw(&py_builtin("len"), &[cell_load(&v_part, "part")]));
    }
    v_list(items)
} });
    return { let v_lengths = v_lengths.clone(); {
    let v_left = cell(v_unbound());
    let v_right = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t403_iter = py_iterate(&py_call(&py_builtin("zip"), &[cell_load(&v_lengths, "lengths"), py_subscript(&cell_load(&v_lengths, "lengths"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() })))], &py_kwargs(vec![(Some("strict"), v_bool(false))])));
    loop {
        let Some(t404_item) = py_iter_next(&t403_iter) else { break; };
        let t405_unpack = py_unpack(&t404_item, 2);
        cell_store(&v_left, t405_unpack[0].clone());
        cell_store(&v_right, t405_unpack[1].clone());
        items.push(py_bin_op("*", &cell_load(&v_left, "left"), &cell_load(&v_right, "right")));
    }
    v_list(items)
} };
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("shortest_path_part_length"), v_str("longest_path_part_length")]), &cell_load(&v_name, "name")))) {
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_parts, "parts")))) {
        return v_int(0);
    }
    cell_store(&v_lengths, { let v_parts = v_parts.clone(); {
    let v_part = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t406_iter = py_iterate(&cell_load(&v_parts, "parts"));
    loop {
        let Some(t407_item) = py_iter_next(&t406_iter) else { break; };
        cell_store(&v_part, t407_item);
        items.push(py_call_no_kw(&py_builtin("len"), &[cell_load(&v_part, "part")]));
    }
    v_list(items)
} });
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("shortest_path_part_length")))) {
        return py_call_no_kw(&py_builtin("min"), &[cell_load(&v_lengths, "lengths")]);
    }
    return py_call_no_kw(&py_builtin("max"), &[cell_load(&v_lengths, "lengths")]);
}
cell_store(&v_bound, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("境界")]));
if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_bound, "bound"), &v_int(0)))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の境界が範囲外です（0 以上です）"]))]));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("path_parts_not_exactly_length")))) {
    return { let v_parts = v_parts.clone(); let v_bound = v_bound.clone(); {
    let v_part = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t408_iter = py_iterate(&cell_load(&v_parts, "parts"));
    loop {
        let Some(t409_item) = py_iter_next(&t408_iter) else { break; };
        cell_store(&v_part, t409_item);
        if py_truthy(&v_bool(!py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_part, "part")]), &cell_load(&v_bound, "bound")))) {
            items.push(cell_load(&v_part, "part"));
        }
    }
    v_list(items)
} };
}
return py_call_no_kw(&py_builtin("sum"), &[{ let v_parts = v_parts.clone(); let v_bound = v_bound.clone(); {
    let v_part = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_parts, "parts")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t410_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_part = v_part.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t410_pull = t410_pull.clone(); let v_parts = v_parts.clone(); let v_bound = v_bound.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t411_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t411_item) = t411_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_part, t411_item);
                if !(py_truthy(&v_bool(!py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_part, "part")]), &cell_load(&v_bound, "bound"))))) { continue; }
                return Some(v_int(1));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }]);
})), ("_file_expansion15", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t412_bound = py_bind("_file_expansion15", &["name", "values", "path", "path_text", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t412_bound[0].clone());
let v_values = cell(t412_bound[1].clone());
let v_path = cell(t412_bound[2].clone());
let v_path_text = cell(t412_bound[3].clone());
let v_line = cell(t412_bound[4].clone());
let v_self = cell(self_value.clone());
let v_bound = cell(v_unbound());
let v_entries = cell(v_unbound());
let v_error = cell(v_unbound());
let v_files = cell(v_unbound());
let v_matched = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_bound, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("境界")]));
if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_bound, "bound"), &v_int(0)))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の境界が範囲外です（0 以上です）"]))]));
}
if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_path, "path"), "is_dir", &[])))) {
    if py_truthy(&py_or(&py_call_method_no_kw(&cell_load(&v_path, "path"), "is_symlink", &[]), { let v_path = v_path.clone(); move || py_call_method_no_kw(&cell_load(&v_path, "path"), "exists", &[]) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダではありません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))]));
    }
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダが見つかりません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))]));
}
let t414_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_entries = v_entries.clone(); let v_path = v_path.clone(); move || {
    cell_store(&v_entries, py_call_no_kw(&py_builtin("list"), &[py_call_method_no_kw(&cell_load(&v_path, "path"), "iterdir", &[])]));
} }));
match t414_result {
    Ok(()) => {}
    Err(t415_exc) => {
        let t415_exc = match t415_exc.downcast::<Value>() {
            Ok(boxed) => *boxed,
            Err(payload) => std::panic::resume_unwind(payload),
        };
        let mut t416_matched = false;
        if !t416_matched && py_exc_matches(&t415_exc, &py_builtin("OSError")) {
            t416_matched = true;
            py_current_exc_push(t415_exc.clone());
            cell_store(&v_error, t415_exc.clone());
            let t417_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダの一覧を読めません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))]));
} }));
            py_current_exc_pop();
            cell_store(&v_error, v_unbound());
            if let Err(payload) = t417_hresult {
                std::panic::resume_unwind(payload);
            }
        }
        if !t416_matched {
            py_raise_value(t415_exc);
        }
    }
}
let t419_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_files = v_files.clone(); let v_entries = v_entries.clone(); move || {
    cell_store(&v_files, { let v_entries = v_entries.clone(); {
    let v_entry = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t421_iter = py_iterate(&cell_load(&v_entries, "entries"));
    loop {
        let Some(t422_item) = py_iter_next(&t421_iter) else { break; };
        cell_store(&v_entry, t422_item);
        if py_truthy(&py_and(&py_call_method_no_kw(&cell_load(&v_entry, "entry"), "is_file", &[]), { let v_entry = v_entry.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_entry, "entry"), "is_symlink", &[]))) })) {
            items.push(v_tuple(vec![cell_load(&v_entry, "entry"), py_attr(&py_call_method_no_kw(&cell_load(&v_entry, "entry"), "stat", &[]), "st_size")]));
        }
    }
    v_list(items)
} });
} }));
match t419_result {
    Ok(()) => {}
    Err(t420_exc) => {
        let t420_exc = match t420_exc.downcast::<Value>() {
            Ok(boxed) => *boxed,
            Err(payload) => std::panic::resume_unwind(payload),
        };
        let mut t423_matched = false;
        if !t423_matched && py_exc_matches(&t420_exc, &py_builtin("OSError")) {
            t423_matched = true;
            py_current_exc_push(t420_exc.clone());
            cell_store(&v_error, t420_exc.clone());
            let t424_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ファイルの情報を読めません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))]));
} }));
            py_current_exc_pop();
            cell_store(&v_error, v_unbound());
            if let Err(payload) = t424_hresult {
                std::panic::resume_unwind(payload);
            }
        }
        if !t423_matched {
            py_raise_value(t420_exc);
        }
    }
}
cell_store(&v_matched, { let v_files = v_files.clone(); let v_bound = v_bound.clone(); {
    let v_entry = cell(v_unbound());
    let v_size = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t425_iter = py_iterate(&cell_load(&v_files, "files"));
    loop {
        let Some(t426_item) = py_iter_next(&t425_iter) else { break; };
        let t427_unpack = py_unpack(&t426_item, 2);
        cell_store(&v_entry, t427_unpack[0].clone());
        cell_store(&v_size, t427_unpack[1].clone());
        if py_truthy(&v_bool(!py_eq(&cell_load(&v_size, "size"), &cell_load(&v_bound, "bound")))) {
            items.push(py_attr(&cell_load(&v_entry, "entry"), "name"));
        }
    }
    v_list(items)
} });
if py_truthy(&py_call_method_no_kw(&cell_load(&v_name, "name"), "startswith", &[v_str("list_")])) {
    return py_call_no_kw(&py_builtin("sorted"), &[cell_load(&v_matched, "matched")]);
}
return py_call_no_kw(&py_builtin("len"), &[cell_load(&v_matched, "matched")]);
})), ("_move_or_copy", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t428_bound = py_bind("_move_or_copy", &["name", "values", "path", "path_text", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t428_bound[0].clone());
let v_values = cell(t428_bound[1].clone());
let v_path = cell(t428_bound[2].clone());
let v_path_text = cell(t428_bound[3].clone());
let v_line = cell(t428_bound[4].clone());
let v_self = cell(self_value.clone());
let v_action = cell(v_unbound());
let v_chunk = cell(v_unbound());
let v_dest = cell(v_unbound());
let v_dest_text = cell(v_unbound());
let v_error = cell(v_unbound());
let v_source = cell(v_unbound());
let v_target = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_action, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("rename_file")))), move || v_str("名前を変更できません"), move || v_str("複写できません")));
cell_store(&v_dest_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_path", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
cell_store(&v_dest, py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &[cell_load(&v_dest_text, "dest_text")]));
let _ = py_call_method(&cell_load(&v_self, "self"), "_require_file", &[cell_load(&v_path, "path"), cell_load(&v_path_text, "path_text"), cell_load(&v_line, "line"), cell_load(&v_action, "action")], &py_kwargs(vec![(Some("follow_symlink"), v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("copy_file"))))]));
if py_truthy(&py_or(&py_call_method_no_kw(&cell_load(&v_dest, "dest"), "is_symlink", &[]), { let v_dest = v_dest.clone(); move || py_call_method_no_kw(&cell_load(&v_dest, "dest"), "exists", &[]) })) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ファイル", &py_fstr_value(&cell_load(&v_action, "action"), 0, ""), "（移動先にすでにあります）: ", &py_fstr_value(&cell_load(&v_dest_text, "dest_text"), 0, "")]))]));
}
let t430_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_name = v_name.clone(); let v_self = v_self.clone(); let v_path = v_path.clone(); let v_dest = v_dest.clone(); let v_source = v_source.clone(); let v_target = v_target.clone(); let v_chunk = v_chunk.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("rename_file")))) {
        let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_rename_no_overwrite", &[cell_load(&v_path, "path"), cell_load(&v_dest, "dest")]);
    } else {
        let t433_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_path = v_path.clone(); let v_source = v_source.clone(); let v_dest = v_dest.clone(); let v_target = v_target.clone(); let v_chunk = v_chunk.clone(); move || {
    let t435_mgr = py_call_method_no_kw(&cell_load(&v_path, "path"), "open", &[v_str("rb")]);
    let t436_entered = py_with_enter(&t435_mgr);
    cell_store(&v_source, t436_entered);
    let t437_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_dest = v_dest.clone(); let v_target = v_target.clone(); let v_chunk = v_chunk.clone(); let v_source = v_source.clone(); move || {
    let t438_mgr = py_call_method_no_kw(&cell_load(&v_dest, "dest"), "open", &[v_str("xb")]);
    let t439_entered = py_with_enter(&t438_mgr);
    cell_store(&v_target, t439_entered);
    let t440_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_chunk = v_chunk.clone(); let v_source = v_source.clone(); let v_target = v_target.clone(); move || {
    while py_truthy(&{
    let t442_walrus = py_call_method_no_kw(&cell_load(&v_source, "source"), "read", &[py_bin_op("*", &v_int(1024), &v_int(1024))]);
    cell_store(&v_chunk, t442_walrus.clone());
    t442_walrus
}) {
        let _ = py_call_method_no_kw(&cell_load(&v_target, "target"), "write", &[cell_load(&v_chunk, "chunk")]);
    }
} }));
    match t440_result {
        Ok(()) => { py_with_exit(&t438_mgr, None); }
        Err(t443_payload) => {
            match t443_payload.downcast::<Value>() {
                Ok(boxed) => {
                    if !py_with_exit(&t438_mgr, Some(&*boxed)) {
                        py_raise_value(*boxed);
                    }
                }
                Err(payload) => {
                    py_with_exit(&t438_mgr, None);
                    std::panic::resume_unwind(payload);
                }
            }
        }
    }
} }));
    match t437_result {
        Ok(()) => { py_with_exit(&t435_mgr, None); }
        Err(t444_payload) => {
            match t444_payload.downcast::<Value>() {
                Ok(boxed) => {
                    if !py_with_exit(&t435_mgr, Some(&*boxed)) {
                        py_raise_value(*boxed);
                    }
                }
                Err(payload) => {
                    py_with_exit(&t435_mgr, None);
                    std::panic::resume_unwind(payload);
                }
            }
        }
    }
} }));
        match t433_result {
            Ok(()) => {}
            Err(t434_exc) => {
                let t434_exc = match t434_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t445_matched = false;
                if !t445_matched && py_exc_matches(&t434_exc, &py_builtin("OSError")) {
                    t445_matched = true;
                    py_current_exc_push(t434_exc.clone());
                    let t446_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_dest = v_dest.clone(); move || {
    let _ = py_call_method(&cell_load(&v_dest, "dest"), "unlink", &[], &py_kwargs(vec![(Some("missing_ok"), v_bool(true))]));
    py_reraise();
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t446_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t445_matched {
                    py_raise_value(t434_exc);
                }
            }
        }
    }
} }));
match t430_result {
    Ok(()) => {}
    Err(t431_exc) => {
        let t431_exc = match t431_exc.downcast::<Value>() {
            Ok(boxed) => *boxed,
            Err(payload) => std::panic::resume_unwind(payload),
        };
        let mut t447_matched = false;
        if !t447_matched && py_exc_matches(&t431_exc, &py_builtin("OSError")) {
            t447_matched = true;
            py_current_exc_push(t431_exc.clone());
            cell_store(&v_error, t431_exc.clone());
            let t448_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_self = v_self.clone(); let v_action = v_action.clone(); let v_dest_text = v_dest_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_file_error", &[cell_load(&v_action, "action"), cell_load(&v_dest_text, "dest_text"), cell_load(&v_error, "error")]), 0, "")]))]));
} }));
            py_current_exc_pop();
            cell_store(&v_error, v_unbound());
            if let Err(payload) = t448_hresult {
                std::panic::resume_unwind(payload);
            }
        }
        if !t447_matched {
            py_raise_value(t431_exc);
        }
    }
}
return cell_load(&v_dest_text, "dest_text");
})), ("_rename_no_overwrite", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t449_bound = py_bind("_rename_no_overwrite", &["path", "dest"], vec![], &[], vec![], args, kwargs);
let v_path = cell(t449_bound[0].clone());
let v_dest = cell(t449_bound[1].clone());
py_run_func({ let v_dest = v_dest.clone(); let v_path = v_path.clone(); move || {
    let t451_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_path = v_path.clone(); let v_dest = v_dest.clone(); move || {
    let _ = py_call_method(&py_load_global(&g_get("_evaluator_file_expansion.os"), "os"), "link", &[cell_load(&v_path, "path"), cell_load(&v_dest, "dest")], &py_kwargs(vec![(Some("follow_symlinks"), v_bool(false))]));
} }));
    match t451_result {
        Ok(()) => {}
        Err(t452_exc) => {
            let t452_exc = match t452_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t453_matched = false;
            if !t453_matched && py_exc_matches(&t452_exc, &py_builtin("FileExistsError")) {
                t453_matched = true;
                py_current_exc_push(t452_exc.clone());
                let t454_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
    py_reraise();
}));
                py_current_exc_pop();
                if let Err(payload) = t454_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t453_matched && py_exc_matches(&t452_exc, &v_tuple(vec![py_builtin("OSError"), py_builtin("NotImplementedError")])) {
                t453_matched = true;
                py_current_exc_push(t452_exc.clone());
                let t464_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_dest = v_dest.clone(); let v_path = v_path.clone(); move || {
    let t455_mgr = py_call_method_no_kw(&cell_load(&v_dest, "dest"), "open", &[v_str("xb")]);
    let t456_entered = py_with_enter(&t455_mgr);
    let t457_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
    let _ = ();
}));
    match t457_result {
        Ok(()) => { py_with_exit(&t455_mgr, None); }
        Err(t458_payload) => {
            match t458_payload.downcast::<Value>() {
                Ok(boxed) => {
                    if !py_with_exit(&t455_mgr, Some(&*boxed)) {
                        py_raise_value(*boxed);
                    }
                }
                Err(payload) => {
                    py_with_exit(&t455_mgr, None);
                    std::panic::resume_unwind(payload);
                }
            }
        }
    }
    let t460_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_path = v_path.clone(); let v_dest = v_dest.clone(); move || {
    let _ = py_call_method_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.os"), "os"), "replace", &[cell_load(&v_path, "path"), cell_load(&v_dest, "dest")]);
} }));
    match t460_result {
        Ok(()) => {}
        Err(t461_exc) => {
            let t461_exc = match t461_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t462_matched = false;
            if !t462_matched && py_exc_matches(&t461_exc, &py_builtin("OSError")) {
                t462_matched = true;
                py_current_exc_push(t461_exc.clone());
                let t463_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_dest = v_dest.clone(); move || {
    let _ = py_call_method(&cell_load(&v_dest, "dest"), "unlink", &[], &py_kwargs(vec![(Some("missing_ok"), v_bool(true))]));
    py_reraise();
} }));
                py_current_exc_pop();
                if let Err(payload) = t463_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t462_matched {
                py_raise_value(t461_exc);
            }
        }
    }
    signal_return(v_none());
} }));
                py_current_exc_pop();
                if let Err(payload) = t464_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t453_matched {
                py_raise_value(t452_exc);
            }
        }
    }
    let t466_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_path = v_path.clone(); move || {
    let _ = py_call_method_no_kw(&cell_load(&v_path, "path"), "unlink", &[]);
} }));
    match t466_result {
        Ok(()) => {}
        Err(t467_exc) => {
            let t467_exc = match t467_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t468_matched = false;
            if !t468_matched && py_exc_matches(&t467_exc, &py_builtin("OSError")) {
                t468_matched = true;
                py_current_exc_push(t467_exc.clone());
                let t469_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_dest = v_dest.clone(); move || {
    let _ = py_call_method(&cell_load(&v_dest, "dest"), "unlink", &[], &py_kwargs(vec![(Some("missing_ok"), v_bool(true))]));
    py_reraise();
} }));
                py_current_exc_pop();
                if let Err(payload) = t469_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t468_matched {
                py_raise_value(t467_exc);
            }
        }
    }
} })
})), ("_require_file", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t470_bound = py_bind("_require_file", &["path", "path_text", "line", "action"], vec![], &["follow_symlink"], vec![v_bool(false)], args, kwargs);
let v_path = cell(t470_bound[0].clone());
let v_path_text = cell(t470_bound[1].clone());
let v_line = cell(t470_bound[2].clone());
let v_action = cell(t470_bound[3].clone());
let v_follow_symlink = cell(t470_bound[4].clone());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&cell_load(&v_follow_symlink, "follow_symlink")) {
    if py_truthy(&py_call_method_no_kw(&cell_load(&v_path, "path"), "is_file", &[])) {
        return v_none();
    }
} else {
    if py_truthy(&py_or(&py_call_method_no_kw(&cell_load(&v_path, "path"), "is_symlink", &[]), { let v_path = v_path.clone(); move || py_call_method_no_kw(&cell_load(&v_path, "path"), "is_file", &[]) })) {
        return v_none();
    }
}
if py_truthy(&py_call_method_no_kw(&cell_load(&v_path, "path"), "is_dir", &[])) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ファイル", &py_fstr_value(&cell_load(&v_action, "action"), 0, ""), "（フォルダです）: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))]));
}
if py_truthy(&py_call_method_no_kw(&cell_load(&v_path, "path"), "exists", &[])) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ファイル", &py_fstr_value(&cell_load(&v_action, "action"), 0, ""), "（ファイルではありません）: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))]));
}
py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ファイルが見つかりません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))]));
})), ("_folder_error", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t471_bound = py_bind("_folder_error", &["path_text", "error"], vec![], &[], vec![], args, kwargs);
let v_path_text = cell(t471_bound[0].clone());
let v_error = cell(t471_bound[1].clone());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_error, "error"), py_builtin("FileNotFoundError")])) {
    return v_string(py_fstr(&["フォルダを作れません（親フォルダがありません）: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]));
}
if py_truthy(&py_or(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_error, "error"), py_builtin("NotADirectoryError")]), { let v_path_text = v_path_text.clone(); move || py_call_no_kw(&py_builtin("any"), &[{ let v_path_text = v_path_text.clone(); {
    let v_parent = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_attr(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &[cell_load(&v_path_text, "path_text")]), "parents")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t472_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_parent = v_parent.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t472_pull = t472_pull.clone(); let v_path_text = v_path_text.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t473_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t473_item) = t473_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_parent, t473_item);
                return Some(py_call_method_no_kw(&cell_load(&v_parent, "parent"), "is_file", &[]));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }]) })) {
    return v_string(py_fstr(&["フォルダを作れません（途中のフォルダがありません）: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]));
}
if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_error, "error"), py_builtin("PermissionError")])) {
    return v_string(py_fstr(&["フォルダを作れません（権限がありません）: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]));
}
if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_error, "error"), py_builtin("FileExistsError")])) {
    return v_string(py_fstr(&["フォルダを作れません（すでにあります）: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]));
}
return v_string(py_fstr(&["フォルダを作れません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]));
})), ("_require_path", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t474_bound = py_bind("_require_path", &["value", "line", "name"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t474_bound[0].clone());
let v_line = cell(t474_bound[1].clone());
let v_name = cell(t474_bound[2].clone());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("str")])))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のパスは文字列で書いてください"]))]));
}
if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_value, "value"), "strip", &[])))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のパスは空にできません"]))]));
}
if py_truthy(&v_bool(py_contains(&cell_load(&v_value, "value"), &v_str("\u{0}")))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のパスに使えない文字が含まれています"]))]));
}
return cell_load(&v_value, "value");
})), ("_file_error", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t475_bound = py_bind("_file_error", &["action", "path_text", "error"], vec![], &[], vec![], args, kwargs);
let v_action = cell(t475_bound[0].clone());
let v_path_text = cell(t475_bound[1].clone());
let v_error = cell(t475_bound[2].clone());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&py_or(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_error, "error"), py_builtin("IsADirectoryError")]), { let v_path_text = v_path_text.clone(); move || py_call_method_no_kw(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &[cell_load(&v_path_text, "path_text")]), "is_dir", &[]) })) {
    return v_string(py_fstr(&["ファイル", &py_fstr_value(&cell_load(&v_action, "action"), 0, ""), "（ディレクトリです）: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]));
}
if py_truthy(&py_or(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_error, "error"), py_builtin("NotADirectoryError")]), { let v_path_text = v_path_text.clone(); move || py_call_no_kw(&py_builtin("any"), &[{ let v_path_text = v_path_text.clone(); {
    let v_parent = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_attr(&py_call_no_kw(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &[cell_load(&v_path_text, "path_text")]), "parents")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t476_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_parent = v_parent.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t476_pull = t476_pull.clone(); let v_path_text = v_path_text.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t477_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t477_item) = t477_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_parent, t477_item);
                return Some(py_call_method_no_kw(&cell_load(&v_parent, "parent"), "is_file", &[]));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }]) })) {
    return v_string(py_fstr(&["ファイル", &py_fstr_value(&cell_load(&v_action, "action"), 0, ""), "（途中のフォルダがありません）: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]));
}
if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_error, "error"), py_builtin("FileNotFoundError")])) {
    return v_string(py_fstr(&["ファイルが見つかりません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]));
}
if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_error, "error"), py_builtin("PermissionError")])) {
    return v_string(py_fstr(&["ファイル", &py_fstr_value(&cell_load(&v_action, "action"), 0, ""), "（権限がありません）: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]));
}
if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_error, "error"), py_builtin("FileExistsError")])) {
    return v_string(py_fstr(&["ファイル", &py_fstr_value(&cell_load(&v_action, "action"), 0, ""), "（移動先にすでにあります）: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]));
}
return v_string(py_fstr(&["ファイル", &py_fstr_value(&cell_load(&v_action, "action"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]));
}))], t1_class_vars.clone());
    g_set("_evaluator_file_expansion._FileExpansionMixin", t478_class);
}
