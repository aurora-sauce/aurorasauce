// 📌 生成コード: src/asl/_evaluator_file_expansion.py から gen.py で変換（手編集しない）
#![allow(unused_variables, unused_mut, dead_code)]
use crate::*;

pub fn asl_init__evaluator_file_expansion() {
    g_set("_evaluator_file_expansion.os", py_module_of("os"));
    g_set("_evaluator_file_expansion.Path", py_attr(&py_module_of("pathlib"), "Path"));
    g_set("_evaluator_file_expansion.AslRuntimeError", py_load_global(&g_get("_evaluator_common.AslRuntimeError"), "AslRuntimeError"));
    g_set("_evaluator_file_expansion._path_suffix", py_load_global(&g_get("_evaluator_common._path_suffix"), "_path_suffix"));
    let t1_class_vars: std::rc::Rc<std::cell::RefCell<std::collections::HashMap<String, Value>>> = std::rc::Rc::new(std::cell::RefCell::new(std::collections::HashMap::new()));
    let t493_class = py_make_class("_FileExpansionMixin", vec![], vec![("_require_extension", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t2_bound = py_bind("_require_extension", &["value", "line", "name"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t2_bound[0].clone());
let v_line = cell(t2_bound[1].clone());
let v_name = cell(t2_bound[2].clone());
let v_extension = cell(v_unbound());
py_run_func({ let v_extension = v_extension.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_value = v_value.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("str")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の拡張子は文字列で書いてください"]))], &Vec::new()));
    }
    cell_store(&v_extension, py_call(&py_attr(&cell_load(&v_value, "value"), "removeprefix"), &vec![v_str(".")], &Vec::new()));
    if py_truthy(&py_or(&v_bool(!py_truthy(&cell_load(&v_extension, "extension"))), { let v_extension = v_extension.clone(); move || py_or(&v_bool((!py_eq(&cell_load(&v_extension, "extension"), &py_call(&py_attr(&cell_load(&v_extension, "extension"), "strip"), &Vec::new(), &Vec::new())))), { let v_extension = v_extension.clone(); move || py_call(&py_builtin("any"), &vec![{ let v_extension = v_extension.clone(); {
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
} }], &Vec::new()) }) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の拡張子に区切りや点や空白は入れられません"]))], &Vec::new()));
    }
    signal_return(cell_load(&v_extension, "extension"));
} })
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
py_run_func({ let v_base = v_base.clone(); let v_error = v_error.clone(); let v_extension = v_extension.clone(); let v_home = v_home.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_new_name = v_new_name.clone(); let v_parent = v_parent.clone(); let v_reserved = v_reserved.clone(); let v_self = v_self.clone(); let v_stem = v_stem.clone(); let v_stem_text = v_stem_text.clone(); let v_suffix = v_suffix.clone(); let v_target = v_target.clone(); let v_target_text = v_target_text.clone(); let v_value = v_value.clone(); let v_values = v_values.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_valid_file_name")))) {
        cell_store(&v_value, py_subscript(&cell_load(&v_values, "values"), &v_int(0)));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("str")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": is_valid_file_name の名前は文字列で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_value, "value"), "strip"), &Vec::new(), &Vec::new()))), { let v_value = v_value.clone(); move || py_or(&v_bool(py_contains(&v_tuple(vec![v_str("."), v_str("..")]), &cell_load(&v_value, "value"))), { let v_value = v_value.clone(); move || py_or(&v_bool((!py_eq(&cell_load(&v_value, "value"), &py_call(&py_attr(&cell_load(&v_value, "value"), "strip"), &Vec::new(), &Vec::new())))), { let v_value = v_value.clone(); move || py_or(&py_call(&py_attr(&cell_load(&v_value, "value"), "endswith"), &vec![v_str(".")], &Vec::new()), { let v_value = v_value.clone(); move || py_or(&py_call(&py_builtin("any"), &vec![{ let v_value = v_value.clone(); {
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
} }], &Vec::new()), { let v_value = v_value.clone(); move || py_call(&py_builtin("any"), &vec![{ let v_value = v_value.clone(); {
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
                return Some(v_bool(py_compare_op("<", &py_call(&py_builtin("ord"), &vec![cell_load(&v_mark, "mark")], &Vec::new()), &v_int(32))));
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
} }], &Vec::new()) }) }) }) }) })) {
            signal_return(v_bool(false));
        }
        cell_store(&v_stem, py_call(&py_attr(&py_subscript(&py_call(&py_attr(&cell_load(&v_value, "value"), "split"), &vec![v_str("."), v_int(1)], &Vec::new()), &v_int(0)), "upper"), &Vec::new(), &Vec::new()));
        cell_store(&v_reserved, py_bin_op("|", &py_set_literal(vec![v_str("CON"), v_str("PRN"), v_str("AUX"), v_str("NUL")]), &{
    let v_number = cell(v_unbound());
    let v_prefix = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t10_iter = py_iterate(&v_tuple(vec![v_str("COM"), v_str("LPT")]));
    loop {
        let Some(t11_item) = py_iter_next(&t10_iter) else { break; };
        cell_store(&v_prefix, t11_item);
        let t12_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(1), v_int(10)], &Vec::new()));
        loop {
            let Some(t13_item) = py_iter_next(&t12_iter) else { break; };
            cell_store(&v_number, t13_item);
            items.push(v_string(py_fstr(&[&py_fstr_value(&cell_load(&v_prefix, "prefix"), 0, ""), &py_fstr_value(&cell_load(&v_number, "number"), 0, "")])));
        }
    }
    py_to_set(&items)
}));
        signal_return(v_bool((!py_contains(&cell_load(&v_reserved, "reserved"), &cell_load(&v_stem, "stem")))));
    }
    cell_store(&v_target_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_path"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    cell_store(&v_target, py_call(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &vec![cell_load(&v_target_text, "target_text")], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("expand_home_path")))) {
        if py_truthy(&py_or(&v_bool(py_eq(&cell_load(&v_target_text, "target_text"), &v_str("~"))), { let v_target_text = v_target_text.clone(); move || py_call(&py_attr(&cell_load(&v_target_text, "target_text"), "startswith"), &vec![v_tuple(vec![v_str("~/"), v_str("~\\")])], &Vec::new()) })) {
            let t15_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_home = v_home.clone(); move || {
    cell_store(&v_home, py_call(&py_attr(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), "home"), &Vec::new(), &Vec::new()));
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
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ホームフォルダを確かめられません (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))], &Vec::new()));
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
                signal_return(py_call(&py_builtin("str"), &vec![cell_load(&v_home, "home")], &Vec::new()));
            }
            signal_return(py_call(&py_builtin("str"), &vec![py_call(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &vec![cell_load(&v_home, "home"), py_subscript(&cell_load(&v_target_text, "target_text"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(2), stop: v_none(), step: v_none() })))], &Vec::new())], &Vec::new()));
        }
        if py_truthy(&py_call(&py_attr(&cell_load(&v_target_text, "target_text"), "startswith"), &vec![v_str("~")], &Vec::new())) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": expand_home_path は先頭の「~」だけを広げられます（「~名前」の形は書けません）"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_target_text, "target_text"));
    }
    if py_truthy(&py_or(&v_bool(!py_truthy(&py_attr(&cell_load(&v_target, "target"), "name"))), { let v_target = v_target.clone(); move || v_bool(py_contains(&v_tuple(vec![v_str("."), v_str("..")]), &py_attr(&cell_load(&v_target, "target"), "name"))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のパスには名前が必要です"]))], &Vec::new()));
    }
    cell_store(&v_parent, py_call(&py_builtin("str"), &vec![py_attr(&cell_load(&v_target, "target"), "parent")], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("ensure_extension")))) {
        cell_store(&v_extension, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_extension"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&py_call(&py_load_global(&g_get("_evaluator_file_expansion._path_suffix"), "_path_suffix"), &vec![cell_load(&v_target, "target")], &Vec::new()), &v_string(py_fstr(&[".", &py_fstr_value(&cell_load(&v_extension, "extension"), 0, "")]))))) {
            signal_return(cell_load(&v_target_text, "target_text"));
        }
        cell_store(&v_base, cell_load(&v_target_text, "target_text"));
        if py_truthy(&py_call(&py_attr(&py_attr(&cell_load(&v_target, "target"), "name"), "endswith"), &vec![v_str(".")], &Vec::new())) {
            cell_store(&v_base, py_subscript(&cell_load(&v_target_text, "target_text"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_unary("-", &v_int(1)), step: v_none() }))));
        }
        signal_return(v_string(py_fstr(&[&py_fstr_value(&cell_load(&v_base, "base"), 0, ""), ".", &py_fstr_value(&cell_load(&v_extension, "extension"), 0, "")])));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("remove_extension")))) {
        cell_store(&v_stem, py_attr(&cell_load(&v_target, "target"), "stem"));
        if py_truthy(&py_and(&v_bool(!py_truthy(&py_call(&py_load_global(&g_get("_evaluator_file_expansion._path_suffix"), "_path_suffix"), &vec![cell_load(&v_target, "target")], &Vec::new()))), { let v_target = v_target.clone(); move || py_and(&py_call(&py_attr(&py_attr(&cell_load(&v_target, "target"), "name"), "endswith"), &vec![v_str(".")], &Vec::new()), { let v_target = v_target.clone(); move || v_bool((!py_contains(&v_tuple(vec![v_str("."), v_str("..")]), &py_attr(&cell_load(&v_target, "target"), "name")))) }) })) {
            cell_store(&v_stem, py_subscript(&py_attr(&cell_load(&v_target, "target"), "name"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_unary("-", &v_int(1)), step: v_none() }))));
        }
        signal_return(py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_parent, "parent"), &v_str(".")))), { let v_stem = v_stem.clone(); move || cell_load(&v_stem, "stem") }, { let v_parent = v_parent.clone(); let v_stem = v_stem.clone(); move || py_call(&py_builtin("str"), &vec![py_call(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &vec![cell_load(&v_parent, "parent"), cell_load(&v_stem, "stem")], &Vec::new())], &Vec::new()) }));
    }
    cell_store(&v_stem_text, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_stem_text, "stem_text"), py_builtin("str")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": with_path_stem の名前は文字列で書いてください"]))], &Vec::new()));
    }
    if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_stem_text, "stem_text"), "strip"), &Vec::new(), &Vec::new()))), { let v_stem_text = v_stem_text.clone(); move || py_or(&v_bool(py_contains(&v_tuple(vec![v_str("."), v_str("..")]), &cell_load(&v_stem_text, "stem_text"))), { let v_stem_text = v_stem_text.clone(); move || py_or(&v_bool((!py_eq(&cell_load(&v_stem_text, "stem_text"), &py_call(&py_attr(&cell_load(&v_stem_text, "stem_text"), "strip"), &Vec::new(), &Vec::new())))), { let v_stem_text = v_stem_text.clone(); move || py_or(&py_call(&py_attr(&cell_load(&v_stem_text, "stem_text"), "endswith"), &vec![v_str(".")], &Vec::new()), { let v_stem_text = v_stem_text.clone(); move || py_call(&py_builtin("any"), &vec![{ let v_stem_text = v_stem_text.clone(); {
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
} }], &Vec::new()) }) }) }) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": with_path_stem の名前に区切りは入れられません"]))], &Vec::new()));
    }
    cell_store(&v_suffix, py_call(&py_load_global(&g_get("_evaluator_file_expansion._path_suffix"), "_path_suffix"), &vec![cell_load(&v_target, "target")], &Vec::new()));
    if py_truthy(&py_and(&v_bool(!py_truthy(&cell_load(&v_suffix, "suffix"))), { let v_target = v_target.clone(); move || py_and(&py_call(&py_attr(&py_attr(&cell_load(&v_target, "target"), "name"), "endswith"), &vec![v_str(".")], &Vec::new()), { let v_target = v_target.clone(); move || v_bool((!py_contains(&v_tuple(vec![v_str("."), v_str("..")]), &py_attr(&cell_load(&v_target, "target"), "name")))) }) })) {
        cell_store(&v_suffix, v_str("."));
    }
    cell_store(&v_new_name, v_string(py_fstr(&[&py_fstr_value(&cell_load(&v_stem_text, "stem_text"), 0, ""), &py_fstr_value(&cell_load(&v_suffix, "suffix"), 0, "")])));
    signal_return(py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_parent, "parent"), &v_str(".")))), { let v_new_name = v_new_name.clone(); move || cell_load(&v_new_name, "new_name") }, { let v_parent = v_parent.clone(); let v_new_name = v_new_name.clone(); move || py_call(&py_builtin("str"), &vec![py_call(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &vec![cell_load(&v_parent, "parent"), cell_load(&v_new_name, "new_name")], &Vec::new())], &Vec::new()) }));
} })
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
py_run_func({ let v_entries = v_entries.clone(); let v_error = v_error.clone(); let v_extension = v_extension.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_path = v_path.clone(); let v_path_text = v_path_text.clone(); let v_self = v_self.clone(); let v_values = v_values.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_path, "path"), "is_dir"), &Vec::new(), &Vec::new())))) {
        if py_truthy(&py_or(&py_call(&py_attr(&cell_load(&v_path, "path"), "is_symlink"), &Vec::new(), &Vec::new()), { let v_path = v_path.clone(); move || py_call(&py_attr(&cell_load(&v_path, "path"), "exists"), &Vec::new(), &Vec::new()) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダではありません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))], &Vec::new()));
        }
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダが見つかりません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))], &Vec::new()));
    }
    let t23_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_entries = v_entries.clone(); let v_path = v_path.clone(); move || {
    cell_store(&v_entries, py_call(&py_builtin("list"), &vec![py_call(&py_attr(&cell_load(&v_path, "path"), "iterdir"), &Vec::new(), &Vec::new())], &Vec::new()));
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
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダの一覧を読めません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))], &Vec::new()));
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
        signal_return(py_call(&py_builtin("len"), &vec![cell_load(&v_entries, "entries")], &Vec::new()));
    }
    cell_store(&v_extension, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_extension"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    signal_return(py_call(&py_builtin("sorted"), &vec![{ let v_entries = v_entries.clone(); let v_extension = v_extension.clone(); {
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
                if !(py_truthy(&py_and(&py_call(&py_attr(&cell_load(&v_entry, "entry"), "is_file"), &Vec::new(), &Vec::new()), { let v_entry = v_entry.clone(); let v_extension = v_extension.clone(); move || py_and(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_entry, "entry"), "is_symlink"), &Vec::new(), &Vec::new()))), { let v_entry = v_entry.clone(); let v_extension = v_extension.clone(); move || v_bool(py_eq(&py_call(&py_load_global(&g_get("_evaluator_file_expansion._path_suffix"), "_path_suffix"), &vec![cell_load(&v_entry, "entry")], &Vec::new()), &v_string(py_fstr(&[".", &py_fstr_value(&cell_load(&v_extension, "extension"), 0, "")])))) }) }))) { continue; }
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
} }], &Vec::new()));
} })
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
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("str")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": sanitize_file_name の名前は文字列で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_cleaned, py_call(&py_attr(&py_call(&py_attr(&v_str(""), "join"), &vec![{ let v_value = v_value.clone(); {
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
                return Some(py_cond(py_truthy(&py_or(&v_bool(py_contains(&v_str("/\\<>:\"|?*"), &cell_load(&v_mark, "mark"))), { let v_mark = v_mark.clone(); move || v_bool(py_compare_op("<", &py_call(&py_builtin("ord"), &vec![cell_load(&v_mark, "mark")], &Vec::new()), &v_int(32))) })), move || v_str("_"), { let v_mark = v_mark.clone(); move || cell_load(&v_mark, "mark") }));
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
} }], &Vec::new()), "strip"), &Vec::new(), &Vec::new()));
        cell_store(&v_cleaned, py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_cleaned, "cleaned"), "rstrip"), &vec![v_str(". ")], &Vec::new()), "strip"), &Vec::new(), &Vec::new()));
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str(""), v_str("."), v_str("..")]), &cell_load(&v_cleaned, "cleaned")))) {
            signal_return(v_str("_"));
        }
        cell_store(&v_stem, py_call(&py_attr(&py_subscript(&py_call(&py_attr(&cell_load(&v_cleaned, "cleaned"), "split"), &vec![v_str("."), v_int(1)], &Vec::new()), &v_int(0)), "upper"), &Vec::new(), &Vec::new()));
        cell_store(&v_reserved, py_bin_op("|", &py_set_literal(vec![v_str("CON"), v_str("PRN"), v_str("AUX"), v_str("NUL")]), &{
    let v_number = cell(v_unbound());
    let v_prefix = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t32_iter = py_iterate(&v_tuple(vec![v_str("COM"), v_str("LPT")]));
    loop {
        let Some(t33_item) = py_iter_next(&t32_iter) else { break; };
        cell_store(&v_prefix, t33_item);
        let t34_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(1), v_int(10)], &Vec::new()));
        loop {
            let Some(t35_item) = py_iter_next(&t34_iter) else { break; };
            cell_store(&v_number, t35_item);
            items.push(v_string(py_fstr(&[&py_fstr_value(&cell_load(&v_prefix, "prefix"), 0, ""), &py_fstr_value(&cell_load(&v_number, "number"), 0, "")])));
        }
    }
    py_to_set(&items)
}));
        if py_truthy(&v_bool(py_contains(&cell_load(&v_reserved, "reserved"), &cell_load(&v_stem, "stem")))) {
            let t36_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_cleaned, "cleaned"), "partition"), &vec![v_str(".")], &Vec::new()), 3);
            cell_store(&v_head, t36_unpack[0].clone());
            cell_store(&v_dot, t36_unpack[1].clone());
            cell_store(&v_rest, t36_unpack[2].clone());
            cell_store(&v_cleaned, v_string(py_fstr(&[&py_fstr_value(&cell_load(&v_head, "head"), 0, ""), "_", &py_fstr_value(&cell_load(&v_dot, "dot"), 0, ""), &py_fstr_value(&cell_load(&v_rest, "rest"), 0, "")])));
        }
        signal_return(cell_load(&v_cleaned, "cleaned"));
    }
    cell_store(&v_target_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_path"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    cell_store(&v_target, py_call(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &vec![cell_load(&v_target_text, "target_text")], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_same_entry")))) {
        cell_store(&v_other_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_path"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        let t38_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_target = v_target.clone(); let v_other_text = v_other_text.clone(); move || {
    signal_return(py_call(&py_attr(&py_attr(&py_load_global(&g_get("_evaluator_file_expansion.os"), "os"), "path"), "samefile"), &vec![cell_load(&v_target, "target"), py_call(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &vec![cell_load(&v_other_text, "other_text")], &Vec::new())], &Vec::new()));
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
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_target, "target"), "is_absolute"), &Vec::new(), &Vec::new())))) {
            signal_return(cell_load(&v_target_text, "target_text"));
        }
        cell_store(&v_normalized, py_call(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &vec![py_call(&py_attr(&py_attr(&py_load_global(&g_get("_evaluator_file_expansion.os"), "os"), "path"), "normpath"), &vec![cell_load(&v_target_text, "target_text")], &Vec::new())], &Vec::new()));
        let t43_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_home = v_home.clone(); move || {
    cell_store(&v_home, py_call(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &vec![py_call(&py_attr(&py_attr(&py_load_global(&g_get("_evaluator_file_expansion.os"), "os"), "path"), "normpath"), &vec![py_call(&py_builtin("str"), &vec![py_call(&py_attr(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), "home"), &Vec::new(), &Vec::new())], &Vec::new())], &Vec::new())], &Vec::new()));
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
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ホームフォルダを確かめられません (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))], &Vec::new()));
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
    cell_store(&v_relative, py_call(&py_attr(&cell_load(&v_normalized, "normalized"), "relative_to"), &vec![cell_load(&v_home, "home")], &Vec::new()));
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
        signal_return(py_call(&py_builtin("str"), &vec![py_call(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &vec![v_str("~"), cell_load(&v_relative, "relative")], &Vec::new())], &Vec::new()));
    }
    if py_truthy(&py_or(&v_bool(!py_truthy(&py_attr(&cell_load(&v_target, "target"), "name"))), { let v_target = v_target.clone(); move || v_bool(py_contains(&v_tuple(vec![v_str("."), v_str("..")]), &py_attr(&cell_load(&v_target, "target"), "name"))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のパスには名前が必要です"]))], &Vec::new()));
    }
    cell_store(&v_parent, py_call(&py_builtin("str"), &vec![py_attr(&cell_load(&v_target, "target"), "parent")], &Vec::new()));
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("lower_path_extension"), v_str("upper_path_extension")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_load_global(&g_get("_evaluator_file_expansion._path_suffix"), "_path_suffix"), &vec![cell_load(&v_target, "target")], &Vec::new())))) {
            signal_return(cell_load(&v_target_text, "target_text"));
        }
        cell_store(&v_suffix, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("lower_path_extension")))), { let v_target = v_target.clone(); move || py_call(&py_attr(&py_call(&py_load_global(&g_get("_evaluator_file_expansion._path_suffix"), "_path_suffix"), &vec![cell_load(&v_target, "target")], &Vec::new()), "lower"), &Vec::new(), &Vec::new()) }, { let v_target = v_target.clone(); move || py_call(&py_attr(&py_call(&py_load_global(&g_get("_evaluator_file_expansion._path_suffix"), "_path_suffix"), &vec![cell_load(&v_target, "target")], &Vec::new()), "upper"), &Vec::new(), &Vec::new()) }));
        cell_store(&v_new_name, v_string(py_fstr(&[&py_fstr_value(&py_attr(&cell_load(&v_target, "target"), "stem"), 0, ""), &py_fstr_value(&cell_load(&v_suffix, "suffix"), 0, "")])));
        signal_return(py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_parent, "parent"), &v_str(".")))), { let v_new_name = v_new_name.clone(); move || cell_load(&v_new_name, "new_name") }, { let v_parent = v_parent.clone(); let v_new_name = v_new_name.clone(); move || py_call(&py_builtin("str"), &vec![py_call(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &vec![cell_load(&v_parent, "parent"), cell_load(&v_new_name, "new_name")], &Vec::new())], &Vec::new()) }));
    }
    if py_truthy(&py_and(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_target, "target"), "is_symlink"), &Vec::new(), &Vec::new()))), { let v_target = v_target.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_target, "target"), "exists"), &Vec::new(), &Vec::new()))) })) {
        signal_return(cell_load(&v_target_text, "target_text"));
    }
    cell_store(&v_stem, py_attr(&cell_load(&v_target, "target"), "stem"));
    cell_store(&v_suffix, py_call(&py_load_global(&g_get("_evaluator_file_expansion._path_suffix"), "_path_suffix"), &vec![cell_load(&v_target, "target")], &Vec::new()));
    if py_truthy(&py_and(&v_bool(!py_truthy(&cell_load(&v_suffix, "suffix"))), { let v_target = v_target.clone(); move || py_and(&py_call(&py_attr(&py_attr(&cell_load(&v_target, "target"), "name"), "endswith"), &vec![v_str(".")], &Vec::new()), { let v_target = v_target.clone(); move || v_bool((!py_contains(&v_tuple(vec![v_str("."), v_str("..")]), &py_attr(&cell_load(&v_target, "target"), "name")))) }) })) {
        cell_store(&v_stem, py_subscript(&py_attr(&cell_load(&v_target, "target"), "name"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_unary("-", &v_int(1)), step: v_none() }))));
        cell_store(&v_suffix, v_str("."));
    }
    cell_store(&v_number, v_int(1));
    while py_truthy(&v_bool(true)) {
        let t53_code = py_run_loop_body({ let v_candidate_name = v_candidate_name.clone(); let v_stem = v_stem.clone(); let v_number = v_number.clone(); let v_suffix = v_suffix.clone(); let v_candidate = v_candidate.clone(); let v_parent = v_parent.clone(); move || {
    cell_store(&v_candidate_name, v_string(py_fstr(&[&py_fstr_value(&cell_load(&v_stem, "stem"), 0, ""), "-", &py_fstr_value(&cell_load(&v_number, "number"), 0, ""), &py_fstr_value(&cell_load(&v_suffix, "suffix"), 0, "")])));
    cell_store(&v_candidate, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_parent, "parent"), &v_str(".")))), { let v_candidate_name = v_candidate_name.clone(); move || py_call(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &vec![cell_load(&v_candidate_name, "candidate_name")], &Vec::new()) }, { let v_parent = v_parent.clone(); let v_candidate_name = v_candidate_name.clone(); move || py_call(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &vec![cell_load(&v_parent, "parent"), cell_load(&v_candidate_name, "candidate_name")], &Vec::new()) }));
    if py_truthy(&py_and(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_candidate, "candidate"), "is_symlink"), &Vec::new(), &Vec::new()))), { let v_candidate = v_candidate.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_candidate, "candidate"), "exists"), &Vec::new(), &Vec::new()))) })) {
        signal_return(py_call(&py_builtin("str"), &vec![cell_load(&v_candidate, "candidate")], &Vec::new()));
    }
    cell_store(&v_number, py_aug_assign("+", &cell_load(&v_number, "number"), &v_int(1)));
} });
        if t53_code == 1 { break; }
    }
} })
})), ("_file_expansion6", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t54_bound = py_bind("_file_expansion6", &["name", "path", "path_text", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t54_bound[0].clone());
let v_path = cell(t54_bound[1].clone());
let v_path_text = cell(t54_bound[2].clone());
let v_line = cell(t54_bound[3].clone());
let v_self = cell(self_value.clone());
let v_counts = cell(v_unbound());
let v_entries = cell(v_unbound());
let v_entry = cell(v_unbound());
let v_error = cell(v_unbound());
let v_extension = cell(v_unbound());
py_run_func({ let v_counts = v_counts.clone(); let v_entries = v_entries.clone(); let v_entry = v_entry.clone(); let v_error = v_error.clone(); let v_extension = v_extension.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_path = v_path.clone(); let v_path_text = v_path_text.clone(); let v_self = v_self.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_path, "path"), "is_dir"), &Vec::new(), &Vec::new())))) {
        if py_truthy(&py_or(&py_call(&py_attr(&cell_load(&v_path, "path"), "is_symlink"), &Vec::new(), &Vec::new()), { let v_path = v_path.clone(); move || py_call(&py_attr(&cell_load(&v_path, "path"), "exists"), &Vec::new(), &Vec::new()) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダではありません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))], &Vec::new()));
        }
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダが見つかりません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))], &Vec::new()));
    }
    let t56_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_entries = v_entries.clone(); let v_path = v_path.clone(); move || {
    cell_store(&v_entries, py_call(&py_builtin("list"), &vec![py_call(&py_attr(&cell_load(&v_path, "path"), "iterdir"), &Vec::new(), &Vec::new())], &Vec::new()));
} }));
    match t56_result {
        Ok(()) => {}
        Err(t57_exc) => {
            let t57_exc = match t57_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t58_matched = false;
            if !t58_matched && py_exc_matches(&t57_exc, &py_builtin("OSError")) {
                t58_matched = true;
                py_current_exc_push(t57_exc.clone());
                cell_store(&v_error, t57_exc.clone());
                let t59_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダの一覧を読めません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                cell_store(&v_error, v_unbound());
                if let Err(payload) = t59_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t58_matched {
                py_raise_value(t57_exc);
            }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("list_hidden_entries")))) {
        signal_return(py_call(&py_builtin("sorted"), &vec![{ let v_entries = v_entries.clone(); {
    let v_entry = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_entries, "entries")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t60_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_entry = v_entry.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t60_pull = t60_pull.clone(); let v_entries = v_entries.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t61_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t61_item) = t61_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_entry, t61_item);
                if !(py_truthy(&py_call(&py_attr(&py_attr(&cell_load(&v_entry, "entry"), "name"), "startswith"), &vec![v_str(".")], &Vec::new()))) { continue; }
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
} }], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("list_symlinks")))) {
        signal_return(py_call(&py_builtin("sorted"), &vec![{ let v_entries = v_entries.clone(); {
    let v_entry = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_entries, "entries")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t62_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_entry = v_entry.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t62_pull = t62_pull.clone(); let v_entries = v_entries.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t63_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t63_item) = t63_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_entry, t63_item);
                if !(py_truthy(&py_call(&py_attr(&cell_load(&v_entry, "entry"), "is_symlink"), &Vec::new(), &Vec::new()))) { continue; }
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
} }], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_files")))) {
        signal_return(py_call(&py_builtin("sum"), &vec![{ let v_entries = v_entries.clone(); {
    let v_entry = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_entries, "entries")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t64_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_entry = v_entry.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t64_pull = t64_pull.clone(); let v_entries = v_entries.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t65_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t65_item) = t65_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_entry, t65_item);
                if !(py_truthy(&py_and(&py_call(&py_attr(&cell_load(&v_entry, "entry"), "is_file"), &Vec::new(), &Vec::new()), { let v_entry = v_entry.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_entry, "entry"), "is_symlink"), &Vec::new(), &Vec::new()))) }))) { continue; }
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
} }], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_folders")))) {
        signal_return(py_call(&py_builtin("sum"), &vec![{ let v_entries = v_entries.clone(); {
    let v_entry = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_entries, "entries")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t66_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_entry = v_entry.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t66_pull = t66_pull.clone(); let v_entries = v_entries.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t67_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t67_item) = t67_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_entry, t67_item);
                if !(py_truthy(&py_and(&py_call(&py_attr(&cell_load(&v_entry, "entry"), "is_dir"), &Vec::new(), &Vec::new()), { let v_entry = v_entry.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_entry, "entry"), "is_symlink"), &Vec::new(), &Vec::new()))) }))) { continue; }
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
} }], &Vec::new()));
    }
    cell_store(&v_counts, py_dict_literal(vec![]));
    let t68_iter = py_iterate(&cell_load(&v_entries, "entries"));
    loop {
        let Some(t70_item) = py_iter_next(&t68_iter) else { break; };
        cell_store(&v_entry, t70_item);
        let t71_code = py_run_loop_body({ let v_entry = v_entry.clone(); let v_extension = v_extension.clone(); let v_counts = v_counts.clone(); move || {
    if py_truthy(&py_and(&py_call(&py_attr(&cell_load(&v_entry, "entry"), "is_file"), &Vec::new(), &Vec::new()), { let v_entry = v_entry.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_entry, "entry"), "is_symlink"), &Vec::new(), &Vec::new()))) })) {
        cell_store(&v_extension, py_call(&py_attr(&py_call(&py_load_global(&g_get("_evaluator_file_expansion._path_suffix"), "_path_suffix"), &vec![cell_load(&v_entry, "entry")], &Vec::new()), "removeprefix"), &vec![v_str(".")], &Vec::new()));
        py_set_item(&cell_load(&v_counts, "counts"), &cell_load(&v_extension, "extension"), &py_bin_op("+", &py_call(&py_attr(&cell_load(&v_counts, "counts"), "get"), &vec![cell_load(&v_extension, "extension"), v_int(0)], &Vec::new()), &v_int(1)));
    }
} });
        if t71_code == 1 { break; }
    }
    signal_return({ let v_counts = v_counts.clone(); {
    let v_key = cell(v_unbound());
    let result = v_dict();
    let t72_iter = py_iterate(&py_call(&py_builtin("sorted"), &vec![cell_load(&v_counts, "counts")], &Vec::new()));
    loop {
        let Some(t73_item) = py_iter_next(&t72_iter) else { break; };
        cell_store(&v_key, t73_item);
        py_dict_set(&result, &cell_load(&v_key, "key"), &py_subscript(&cell_load(&v_counts, "counts"), &cell_load(&v_key, "key")));
    }
    result
} });
} })
})), ("_path_expansion7", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t74_bound = py_bind("_path_expansion7", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t74_bound[0].clone());
let v_values = cell(t74_bound[1].clone());
let v_line = cell(t74_bound[2].clone());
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
py_run_func({ let v_limit = v_limit.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_normalized = v_normalized.clone(); let v_normalized_path = v_normalized_path.clone(); let v_other = v_other.clone(); let v_other_normalized = v_other_normalized.clone(); let v_other_text = v_other_text.clone(); let v_part = v_part.clone(); let v_parts = v_parts.clone(); let v_position = v_position.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_target_text = v_target_text.clone(); let v_values = v_values.clone(); move || {
    cell_store(&v_target_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_path"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    cell_store(&v_target, py_call(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &vec![cell_load(&v_target_text, "target_text")], &Vec::new()));
    cell_store(&v_normalized, py_call(&py_attr(&py_attr(&py_load_global(&g_get("_evaluator_file_expansion.os"), "os"), "path"), "normpath"), &vec![cell_load(&v_target_text, "target_text")], &Vec::new()));
    cell_store(&v_normalized_path, py_call(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &vec![cell_load(&v_normalized, "normalized")], &Vec::new()));
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("has_same_extension"), v_str("has_same_folder")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_other_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_path"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_other, py_call(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &vec![cell_load(&v_other_text, "other_text")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("has_same_extension")))) {
            signal_return(v_bool(py_eq(&py_call(&py_load_global(&g_get("_evaluator_file_expansion._path_suffix"), "_path_suffix"), &vec![cell_load(&v_target, "target")], &Vec::new()), &py_call(&py_load_global(&g_get("_evaluator_file_expansion._path_suffix"), "_path_suffix"), &vec![cell_load(&v_other, "other")], &Vec::new()))));
        }
        if py_truthy(&v_bool((!py_eq(&py_call(&py_attr(&cell_load(&v_target, "target"), "is_absolute"), &Vec::new(), &Vec::new()), &py_call(&py_attr(&cell_load(&v_other, "other"), "is_absolute"), &Vec::new(), &Vec::new()))))) {
            signal_return(v_bool(false));
        }
        cell_store(&v_other_normalized, py_call(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &vec![py_call(&py_attr(&py_attr(&py_load_global(&g_get("_evaluator_file_expansion.os"), "os"), "path"), "normpath"), &vec![cell_load(&v_other_text, "other_text")], &Vec::new())], &Vec::new()));
        signal_return(v_bool(py_eq(&py_call(&py_builtin("str"), &vec![py_attr(&cell_load(&v_normalized_path, "normalized_path"), "parent")], &Vec::new()), &py_call(&py_builtin("str"), &vec![py_attr(&cell_load(&v_other_normalized, "other_normalized"), "parent")], &Vec::new()))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("parent_path")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_normalized, "normalized"), &v_str(".")))) {
            signal_return(v_str("."));
        }
        signal_return(py_call(&py_builtin("str"), &vec![py_attr(&cell_load(&v_normalized_path, "normalized_path"), "parent")], &Vec::new()));
    }
    cell_store(&v_parts, { let v_normalized_path = v_normalized_path.clone(); {
    let v_part = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t75_iter = py_iterate(&py_attr(&cell_load(&v_normalized_path, "normalized_path"), "parts"));
    loop {
        let Some(t76_item) = py_iter_next(&t75_iter) else { break; };
        cell_store(&v_part, t76_item);
        if py_truthy(&v_bool((!py_eq(&cell_load(&v_part, "part"), &py_attr(&cell_load(&v_normalized_path, "normalized_path"), "anchor"))))) {
            items.push(cell_load(&v_part, "part"));
        }
    }
    v_list(items)
} });
    if py_truthy(&v_bool(py_eq(&cell_load(&v_normalized, "normalized"), &v_str(".")))) {
        cell_store(&v_parts, v_list(vec![]));
    }
    cell_store(&v_position, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("位置")], &Vec::new()));
    cell_store(&v_limit, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("insert_path_part")))), { let v_parts = v_parts.clone(); move || py_call(&py_builtin("len"), &vec![cell_load(&v_parts, "parts")], &Vec::new()) }, { let v_parts = v_parts.clone(); move || py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_parts, "parts")], &Vec::new()), &v_int(1)) }));
    if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_position, "position"), &v_int(0))), { let v_position = v_position.clone(); let v_limit = v_limit.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_position, "position"), &cell_load(&v_limit, "limit"))) })) {
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_limit, "limit"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のパスには取り除ける部分がありません"]))], &Vec::new()));
        }
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の位置が範囲外です（0 から ", &py_fstr_value(&cell_load(&v_limit, "limit"), 0, ""), " までです）"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("remove_path_part")))) {
        py_del_item(&cell_load(&v_parts, "parts"), &cell_load(&v_position, "position"));
    } else {
        cell_store(&v_part, py_subscript(&cell_load(&v_values, "values"), &v_int(2)));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_part, "part"), py_builtin("str")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の部分は文字列で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_part, "part"), "strip"), &Vec::new(), &Vec::new()))), { let v_part = v_part.clone(); move || py_or(&v_bool(py_contains(&v_tuple(vec![v_str("."), v_str("..")]), &cell_load(&v_part, "part"))), { let v_part = v_part.clone(); move || py_or(&v_bool((!py_eq(&cell_load(&v_part, "part"), &py_call(&py_attr(&cell_load(&v_part, "part"), "strip"), &Vec::new(), &Vec::new())))), { let v_part = v_part.clone(); move || py_call(&py_builtin("any"), &vec![{ let v_part = v_part.clone(); {
    let v_mark = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&v_str("/\\\u{0}")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t77_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_mark = v_mark.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t77_pull = t77_pull.clone(); let v_part = v_part.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t78_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t78_item) = t78_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_mark, t78_item);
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
} }], &Vec::new()) }) }) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の部分に区切りは入れられません"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("insert_path_part")))) {
            let _ = py_call(&py_attr(&cell_load(&v_parts, "parts"), "insert"), &vec![cell_load(&v_position, "position"), cell_load(&v_part, "part")], &Vec::new());
        } else {
            py_set_item(&cell_load(&v_parts, "parts"), &cell_load(&v_position, "position"), &cell_load(&v_part, "part"));
        }
    }
    if py_truthy(&py_attr(&cell_load(&v_normalized_path, "normalized_path"), "anchor")) {
        signal_return(py_call(&py_builtin("str"), &vec![py_call(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &py_arg_list(vec![ArgPart::Arg(py_attr(&cell_load(&v_normalized_path, "normalized_path"), "anchor")), ArgPart::Star(cell_load(&v_parts, "parts"))]), &Vec::new())], &Vec::new()));
    }
    signal_return(py_cond(py_truthy(&cell_load(&v_parts, "parts")), { let v_parts = v_parts.clone(); move || py_call(&py_builtin("str"), &vec![py_call(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &py_arg_list(vec![ArgPart::Star(cell_load(&v_parts, "parts"))]), &Vec::new())], &Vec::new()) }, move || v_str(".")));
} })
})), ("_file_expansion7", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t79_bound = py_bind("_file_expansion7", &["name", "values", "path", "path_text", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t79_bound[0].clone());
let v_values = cell(t79_bound[1].clone());
let v_path = cell(t79_bound[2].clone());
let v_path_text = cell(t79_bound[3].clone());
let v_line = cell(t79_bound[4].clone());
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
        let t81_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_path = v_path.clone(); move || {
    signal_return(py_and(&py_call(&py_attr(&cell_load(&v_path, "path"), "is_file"), &Vec::new(), &Vec::new()), { let v_path = v_path.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_path, "path"), "is_symlink"), &Vec::new(), &Vec::new()))) }));
} }));
        match t81_result {
            Ok(()) => {}
            Err(t82_exc) => {
                let t82_exc = match t82_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t83_matched = false;
                if !t83_matched && py_exc_matches(&t82_exc, &py_builtin("OSError")) {
                    t83_matched = true;
                    py_current_exc_push(t82_exc.clone());
                    let t84_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
    signal_return(v_bool(false));
}));
                    py_current_exc_pop();
                    if let Err(payload) = t84_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t83_matched {
                    py_raise_value(t82_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_regular_folder")))) {
        let t86_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_path = v_path.clone(); move || {
    signal_return(py_and(&py_call(&py_attr(&cell_load(&v_path, "path"), "is_dir"), &Vec::new(), &Vec::new()), { let v_path = v_path.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_path, "path"), "is_symlink"), &Vec::new(), &Vec::new()))) }));
} }));
        match t86_result {
            Ok(()) => {}
            Err(t87_exc) => {
                let t87_exc = match t87_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t88_matched = false;
                if !t88_matched && py_exc_matches(&t87_exc, &py_builtin("OSError")) {
                    t88_matched = true;
                    py_current_exc_push(t87_exc.clone());
                    let t89_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
    signal_return(v_bool(false));
}));
                    py_current_exc_pop();
                    if let Err(payload) = t89_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t88_matched {
                    py_raise_value(t87_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_newer_file"), v_str("is_larger_file")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_other_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_path"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_other, py_call(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &vec![cell_load(&v_other_text, "other_text")], &Vec::new()));
        let t90_iter = py_iterate(&v_tuple(vec![v_tuple(vec![cell_load(&v_path, "path"), cell_load(&v_path_text, "path_text")]), v_tuple(vec![cell_load(&v_other, "other"), cell_load(&v_other_text, "other_text")])]));
        loop {
            let Some(t92_item) = py_iter_next(&t90_iter) else { break; };
            let t93_unpack = py_unpack(&t92_item, 2);
            cell_store(&v_target, t93_unpack[0].clone());
            cell_store(&v_target_text, t93_unpack[1].clone());
            let t94_code = py_run_loop_body({ let v_target = v_target.clone(); let v_line = v_line.clone(); let v_target_text = v_target_text.clone(); move || {
    if py_truthy(&py_call(&py_attr(&cell_load(&v_target, "target"), "is_dir"), &Vec::new(), &Vec::new())) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ファイルではありません（フォルダです）: ", &py_fstr_value(&cell_load(&v_target_text, "target_text"), 0, "")]))], &Vec::new()));
    }
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_target, "target"), "is_file"), &Vec::new(), &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ファイルが見つかりません: ", &py_fstr_value(&cell_load(&v_target_text, "target_text"), 0, "")]))], &Vec::new()));
    }
} });
            if t94_code == 1 { break; }
        }
        let t96_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_name = v_name.clone(); let v_path = v_path.clone(); let v_other = v_other.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_newer_file")))) {
        signal_return(v_bool(py_compare_op(">", &py_attr(&py_call(&py_attr(&cell_load(&v_path, "path"), "stat"), &Vec::new(), &Vec::new()), "st_mtime"), &py_attr(&py_call(&py_attr(&cell_load(&v_other, "other"), "stat"), &Vec::new(), &Vec::new()), "st_mtime"))));
    }
    signal_return(v_bool(py_compare_op(">", &py_attr(&py_call(&py_attr(&cell_load(&v_path, "path"), "stat"), &Vec::new(), &Vec::new()), "st_size"), &py_attr(&py_call(&py_attr(&cell_load(&v_other, "other"), "stat"), &Vec::new(), &Vec::new()), "st_size"))));
} }));
        match t96_result {
            Ok(()) => {}
            Err(t97_exc) => {
                let t97_exc = match t97_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t98_matched = false;
                if !t98_matched && py_exc_matches(&t97_exc, &py_builtin("OSError")) {
                    t98_matched = true;
                    py_current_exc_push(t97_exc.clone());
                    cell_store(&v_error, t97_exc.clone());
                    let t99_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ファイルの情報を読めません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))], &Vec::new()));
} }));
                    py_current_exc_pop();
                    cell_store(&v_error, v_unbound());
                    if let Err(payload) = t99_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t98_matched {
                    py_raise_value(t97_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_path, "path"), "is_dir"), &Vec::new(), &Vec::new())))) {
        if py_truthy(&py_or(&py_call(&py_attr(&cell_load(&v_path, "path"), "is_symlink"), &Vec::new(), &Vec::new()), { let v_path = v_path.clone(); move || py_call(&py_attr(&cell_load(&v_path, "path"), "exists"), &Vec::new(), &Vec::new()) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダではありません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))], &Vec::new()));
        }
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダが見つかりません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))], &Vec::new()));
    }
    let t101_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_entries = v_entries.clone(); let v_path = v_path.clone(); move || {
    cell_store(&v_entries, py_call(&py_builtin("list"), &vec![py_call(&py_attr(&cell_load(&v_path, "path"), "iterdir"), &Vec::new(), &Vec::new())], &Vec::new()));
} }));
    match t101_result {
        Ok(()) => {}
        Err(t102_exc) => {
            let t102_exc = match t102_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t103_matched = false;
            if !t103_matched && py_exc_matches(&t102_exc, &py_builtin("OSError")) {
                t103_matched = true;
                py_current_exc_push(t102_exc.clone());
                cell_store(&v_error, t102_exc.clone());
                let t104_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダの一覧を読めません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                cell_store(&v_error, v_unbound());
                if let Err(payload) = t104_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t103_matched {
                py_raise_value(t102_exc);
            }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_hidden_entries")))) {
        signal_return(py_call(&py_builtin("sum"), &vec![{ let v_entries = v_entries.clone(); {
    let v_entry = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_entries, "entries")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t105_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_entry = v_entry.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t105_pull = t105_pull.clone(); let v_entries = v_entries.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t106_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t106_item) = t106_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_entry, t106_item);
                if !(py_truthy(&py_call(&py_attr(&py_attr(&cell_load(&v_entry, "entry"), "name"), "startswith"), &vec![v_str(".")], &Vec::new()))) { continue; }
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
} }], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_symlinks")))) {
        signal_return(py_call(&py_builtin("sum"), &vec![{ let v_entries = v_entries.clone(); {
    let v_entry = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_entries, "entries")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t107_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_entry = v_entry.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t107_pull = t107_pull.clone(); let v_entries = v_entries.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t108_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t108_item) = t108_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_entry, t108_item);
                if !(py_truthy(&py_call(&py_attr(&cell_load(&v_entry, "entry"), "is_symlink"), &Vec::new(), &Vec::new()))) { continue; }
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
} }], &Vec::new()));
    }
    cell_store(&v_total, v_int(0));
    let t110_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_entry = v_entry.clone(); let v_entries = v_entries.clone(); let v_total = v_total.clone(); move || {
    let t112_iter = py_iterate(&cell_load(&v_entries, "entries"));
    loop {
        let Some(t114_item) = py_iter_next(&t112_iter) else { break; };
        cell_store(&v_entry, t114_item);
        let t115_code = py_run_loop_body({ let v_entry = v_entry.clone(); let v_total = v_total.clone(); move || {
    if py_truthy(&py_and(&py_call(&py_attr(&cell_load(&v_entry, "entry"), "is_file"), &Vec::new(), &Vec::new()), { let v_entry = v_entry.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_entry, "entry"), "is_symlink"), &Vec::new(), &Vec::new()))) })) {
        cell_store(&v_total, py_aug_assign("+", &cell_load(&v_total, "total"), &py_attr(&py_call(&py_attr(&cell_load(&v_entry, "entry"), "stat"), &Vec::new(), &Vec::new()), "st_size")));
    }
} });
        if t115_code == 1 { break; }
    }
} }));
    match t110_result {
        Ok(()) => {}
        Err(t111_exc) => {
            let t111_exc = match t111_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t116_matched = false;
            if !t116_matched && py_exc_matches(&t111_exc, &py_builtin("OSError")) {
                t116_matched = true;
                py_current_exc_push(t111_exc.clone());
                cell_store(&v_error, t111_exc.clone());
                let t117_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ファイルの情報を読めません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                cell_store(&v_error, v_unbound());
                if let Err(payload) = t117_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t116_matched {
                py_raise_value(t111_exc);
            }
        }
    }
    signal_return(cell_load(&v_total, "total"));
} })
})), ("_path_expansion8", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t118_bound = py_bind("_path_expansion8", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t118_bound[0].clone());
let v_values = cell(t118_bound[1].clone());
let v_line = cell(t118_bound[2].clone());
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
py_run_func({ let v_count = v_count.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_normalized = v_normalized.clone(); let v_normalized_path = v_normalized_path.clone(); let v_other_normalized = v_other_normalized.clone(); let v_other_parts = v_other_parts.clone(); let v_other_path = v_other_path.clone(); let v_other_text = v_other_text.clone(); let v_parts = v_parts.clone(); let v_position = v_position.clone(); let v_rebuild = v_rebuild.clone(); let v_self = v_self.clone(); let v_target_text = v_target_text.clone(); let v_values = v_values.clone(); move || {
    cell_store(&v_target_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_path"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    cell_store(&v_normalized, py_call(&py_attr(&py_attr(&py_load_global(&g_get("_evaluator_file_expansion.os"), "os"), "path"), "normpath"), &vec![cell_load(&v_target_text, "target_text")], &Vec::new()));
    cell_store(&v_normalized_path, py_call(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &vec![cell_load(&v_normalized, "normalized")], &Vec::new()));
    cell_store(&v_parts, { let v_normalized_path = v_normalized_path.clone(); {
    let v_part = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t119_iter = py_iterate(&py_attr(&cell_load(&v_normalized_path, "normalized_path"), "parts"));
    loop {
        let Some(t120_item) = py_iter_next(&t119_iter) else { break; };
        cell_store(&v_part, t120_item);
        if py_truthy(&v_bool((!py_eq(&cell_load(&v_part, "part"), &py_attr(&cell_load(&v_normalized_path, "normalized_path"), "anchor"))))) {
            items.push(cell_load(&v_part, "part"));
        }
    }
    v_list(items)
} });
    if py_truthy(&v_bool(py_eq(&cell_load(&v_normalized, "normalized"), &v_str(".")))) {
        cell_store(&v_parts, v_list(vec![]));
    }
    cell_store(&v_rebuild, { let v_normalized_path = v_normalized_path.clone(); py_func("rebuild", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t121_bound = py_bind("rebuild", &["new_parts"], vec![], &[], vec![], args, kwargs);
let v_new_parts = cell(t121_bound[0].clone());
py_run_func({ let v_new_parts = v_new_parts.clone(); let v_normalized_path = v_normalized_path.clone(); move || {
    if py_truthy(&py_attr(&cell_load(&v_normalized_path, "normalized_path"), "anchor")) {
        signal_return(py_call(&py_builtin("str"), &vec![py_call(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &py_arg_list(vec![ArgPart::Arg(py_attr(&cell_load(&v_normalized_path, "normalized_path"), "anchor")), ArgPart::Star(cell_load(&v_new_parts, "new_parts"))]), &Vec::new())], &Vec::new()));
    }
    signal_return(py_cond(py_truthy(&cell_load(&v_new_parts, "new_parts")), { let v_new_parts = v_new_parts.clone(); move || py_call(&py_builtin("str"), &vec![py_call(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &py_arg_list(vec![ArgPart::Star(cell_load(&v_new_parts, "new_parts"))]), &Vec::new())], &Vec::new()) }, move || v_str(".")));
} })
}) });
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("has_same_name"), v_str("is_path_ancestor")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_other_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_path"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_other_normalized, py_call(&py_attr(&py_attr(&py_load_global(&g_get("_evaluator_file_expansion.os"), "os"), "path"), "normpath"), &vec![cell_load(&v_other_text, "other_text")], &Vec::new()));
        cell_store(&v_other_path, py_call(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &vec![cell_load(&v_other_normalized, "other_normalized")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("has_same_name")))) {
            signal_return(v_bool(py_eq(&py_attr(&cell_load(&v_normalized_path, "normalized_path"), "name"), &py_attr(&cell_load(&v_other_path, "other_path"), "name"))));
        }
        if py_truthy(&v_bool((!py_eq(&py_call(&py_attr(&cell_load(&v_normalized_path, "normalized_path"), "is_absolute"), &Vec::new(), &Vec::new()), &py_call(&py_attr(&cell_load(&v_other_path, "other_path"), "is_absolute"), &Vec::new(), &Vec::new()))))) {
            signal_return(v_bool(false));
        }
        if py_truthy(&v_bool((!py_eq(&py_attr(&cell_load(&v_normalized_path, "normalized_path"), "anchor"), &py_attr(&cell_load(&v_other_path, "other_path"), "anchor"))))) {
            signal_return(v_bool(false));
        }
        cell_store(&v_other_parts, { let v_other_path = v_other_path.clone(); {
    let v_part = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t122_iter = py_iterate(&py_attr(&cell_load(&v_other_path, "other_path"), "parts"));
    loop {
        let Some(t123_item) = py_iter_next(&t122_iter) else { break; };
        cell_store(&v_part, t123_item);
        if py_truthy(&v_bool((!py_eq(&cell_load(&v_part, "part"), &py_attr(&cell_load(&v_other_path, "other_path"), "anchor"))))) {
            items.push(cell_load(&v_part, "part"));
        }
    }
    v_list(items)
} });
        if py_truthy(&v_bool(py_eq(&cell_load(&v_other_normalized, "other_normalized"), &v_str(".")))) {
            cell_store(&v_other_parts, v_list(vec![]));
        }
        signal_return(py_and(&v_bool(py_compare_op("<", &py_call(&py_builtin("len"), &vec![cell_load(&v_parts, "parts")], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_other_parts, "other_parts")], &Vec::new()))), { let v_other_parts = v_other_parts.clone(); let v_parts = v_parts.clone(); move || v_bool(py_eq(&py_subscript(&cell_load(&v_other_parts, "other_parts"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_call(&py_builtin("len"), &vec![cell_load(&v_parts, "parts")], &Vec::new()), step: v_none() }))), &cell_load(&v_parts, "parts"))) }));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("reverse_path_parts")))) {
        signal_return(py_call(&cell_load(&v_rebuild, "rebuild"), &vec![py_call(&py_builtin("list"), &vec![py_call(&py_builtin("reversed"), &vec![cell_load(&v_parts, "parts")], &Vec::new())], &Vec::new())], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("drop_first_path_part"), v_str("drop_last_path_part")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_parts, "parts")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のパスには取り除ける部分がありません"]))], &Vec::new()));
        }
        signal_return(py_call(&cell_load(&v_rebuild, "rebuild"), &vec![py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("drop_first_path_part")))), { let v_parts = v_parts.clone(); move || py_subscript(&cell_load(&v_parts, "parts"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))) }, { let v_parts = v_parts.clone(); move || py_subscript(&cell_load(&v_parts, "parts"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_unary("-", &v_int(1)), step: v_none() }))) })], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("path_part")))) {
        cell_store(&v_position, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("位置")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_position, "position"), &v_int(0))), { let v_position = v_position.clone(); let v_parts = v_parts.clone(); move || v_bool(py_compare_op(">=", &cell_load(&v_position, "position"), &py_call(&py_builtin("len"), &vec![cell_load(&v_parts, "parts")], &Vec::new()))) })) {
            if py_truthy(&v_bool(!py_truthy(&cell_load(&v_parts, "parts")))) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のパスには取り出せる部分がありません"]))], &Vec::new()));
            }
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の位置が範囲外です（0 から ", &py_fstr_value(&py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_parts, "parts")], &Vec::new()), &v_int(1)), 0, ""), " までです）"]))], &Vec::new()));
        }
        signal_return(py_subscript(&cell_load(&v_parts, "parts"), &cell_load(&v_position, "position")));
    }
    cell_store(&v_count, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("個数")], &Vec::new()));
    if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(0))), { let v_count = v_count.clone(); let v_parts = v_parts.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_count, "count"), &py_call(&py_builtin("len"), &vec![cell_load(&v_parts, "parts")], &Vec::new()))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の個数が範囲外です（0 から ", &py_fstr_value(&py_call(&py_builtin("len"), &vec![cell_load(&v_parts, "parts")], &Vec::new()), 0, ""), " までです）"]))], &Vec::new()));
    }
    signal_return(py_call(&cell_load(&v_rebuild, "rebuild"), &vec![py_subscript(&cell_load(&v_parts, "parts"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_count, "count"), step: v_none() })))], &Vec::new()));
} })
})), ("_file_expansion8", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t124_bound = py_bind("_file_expansion8", &["name", "values", "path", "path_text", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t124_bound[0].clone());
let v_values = cell(t124_bound[1].clone());
let v_path = cell(t124_bound[2].clone());
let v_path_text = cell(t124_bound[3].clone());
let v_line = cell(t124_bound[4].clone());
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
        cell_store(&v_other_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_path"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_other, py_call(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &vec![cell_load(&v_other_text, "other_text")], &Vec::new()));
        let t125_iter = py_iterate(&v_tuple(vec![v_tuple(vec![cell_load(&v_path, "path"), cell_load(&v_path_text, "path_text")]), v_tuple(vec![cell_load(&v_other, "other"), cell_load(&v_other_text, "other_text")])]));
        loop {
            let Some(t127_item) = py_iter_next(&t125_iter) else { break; };
            let t128_unpack = py_unpack(&t127_item, 2);
            cell_store(&v_target, t128_unpack[0].clone());
            cell_store(&v_target_text, t128_unpack[1].clone());
            let t129_code = py_run_loop_body({ let v_target = v_target.clone(); let v_line = v_line.clone(); let v_target_text = v_target_text.clone(); move || {
    if py_truthy(&py_call(&py_attr(&cell_load(&v_target, "target"), "is_dir"), &Vec::new(), &Vec::new())) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ファイルではありません（フォルダです）: ", &py_fstr_value(&cell_load(&v_target_text, "target_text"), 0, "")]))], &Vec::new()));
    }
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_target, "target"), "is_file"), &Vec::new(), &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ファイルが見つかりません: ", &py_fstr_value(&cell_load(&v_target_text, "target_text"), 0, "")]))], &Vec::new()));
    }
} });
            if t129_code == 1 { break; }
        }
        let t131_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_name = v_name.clone(); let v_path = v_path.clone(); let v_other = v_other.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_older_file")))) {
        signal_return(v_bool(py_compare_op("<", &py_attr(&py_call(&py_attr(&cell_load(&v_path, "path"), "stat"), &Vec::new(), &Vec::new()), "st_mtime"), &py_attr(&py_call(&py_attr(&cell_load(&v_other, "other"), "stat"), &Vec::new(), &Vec::new()), "st_mtime"))));
    }
    signal_return(v_bool(py_compare_op("<", &py_attr(&py_call(&py_attr(&cell_load(&v_path, "path"), "stat"), &Vec::new(), &Vec::new()), "st_size"), &py_attr(&py_call(&py_attr(&cell_load(&v_other, "other"), "stat"), &Vec::new(), &Vec::new()), "st_size"))));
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
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ファイルの情報を読めません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))], &Vec::new()));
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
    }
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_path, "path"), "is_dir"), &Vec::new(), &Vec::new())))) {
        if py_truthy(&py_or(&py_call(&py_attr(&cell_load(&v_path, "path"), "is_symlink"), &Vec::new(), &Vec::new()), { let v_path = v_path.clone(); move || py_call(&py_attr(&cell_load(&v_path, "path"), "exists"), &Vec::new(), &Vec::new()) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダではありません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))], &Vec::new()));
        }
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダが見つかりません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))], &Vec::new()));
    }
    let t136_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_entries = v_entries.clone(); let v_path = v_path.clone(); move || {
    cell_store(&v_entries, py_call(&py_builtin("list"), &vec![py_call(&py_attr(&cell_load(&v_path, "path"), "iterdir"), &Vec::new(), &Vec::new())], &Vec::new()));
} }));
    match t136_result {
        Ok(()) => {}
        Err(t137_exc) => {
            let t137_exc = match t137_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t138_matched = false;
            if !t138_matched && py_exc_matches(&t137_exc, &py_builtin("OSError")) {
                t138_matched = true;
                py_current_exc_push(t137_exc.clone());
                cell_store(&v_error, t137_exc.clone());
                let t139_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダの一覧を読めません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                cell_store(&v_error, v_unbound());
                if let Err(payload) = t139_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t138_matched {
                py_raise_value(t137_exc);
            }
        }
    }
    let t141_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_files = v_files.clone(); let v_entries = v_entries.clone(); move || {
    cell_store(&v_files, { let v_entries = v_entries.clone(); {
    let v_entry = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t143_iter = py_iterate(&cell_load(&v_entries, "entries"));
    loop {
        let Some(t144_item) = py_iter_next(&t143_iter) else { break; };
        cell_store(&v_entry, t144_item);
        if py_truthy(&py_and(&py_call(&py_attr(&cell_load(&v_entry, "entry"), "is_file"), &Vec::new(), &Vec::new()), { let v_entry = v_entry.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_entry, "entry"), "is_symlink"), &Vec::new(), &Vec::new()))) })) {
            items.push(v_tuple(vec![cell_load(&v_entry, "entry"), py_attr(&py_call(&py_attr(&cell_load(&v_entry, "entry"), "stat"), &Vec::new(), &Vec::new()), "st_size")]));
        }
    }
    v_list(items)
} });
} }));
    match t141_result {
        Ok(()) => {}
        Err(t142_exc) => {
            let t142_exc = match t142_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t145_matched = false;
            if !t145_matched && py_exc_matches(&t142_exc, &py_builtin("OSError")) {
                t145_matched = true;
                py_current_exc_push(t142_exc.clone());
                cell_store(&v_error, t142_exc.clone());
                let t146_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ファイルの情報を読めません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                cell_store(&v_error, v_unbound());
                if let Err(payload) = t146_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t145_matched {
                py_raise_value(t142_exc);
            }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("list_empty_files")))) {
        signal_return(py_call(&py_builtin("sorted"), &vec![{ let v_files = v_files.clone(); {
    let v_entry = cell(v_unbound());
    let v_size = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_files, "files")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t147_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_entry = v_entry.clone(); let v_size = v_size.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t147_pull = t147_pull.clone(); let v_files = v_files.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t148_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t148_item) = t148_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t149_unpack = py_unpack(&t148_item, 2);
                cell_store(&v_entry, t149_unpack[0].clone());
                cell_store(&v_size, t149_unpack[1].clone());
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
} }], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_empty_files")))) {
        signal_return(py_call(&py_builtin("sum"), &vec![{ let v_files = v_files.clone(); {
    let v__entry = cell(v_unbound());
    let v_size = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_files, "files")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t150_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v__entry = v__entry.clone(); let v_size = v_size.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t150_pull = t150_pull.clone(); let v_files = v_files.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t151_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t151_item) = t151_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t152_unpack = py_unpack(&t151_item, 2);
                cell_store(&v__entry, t152_unpack[0].clone());
                cell_store(&v_size, t152_unpack[1].clone());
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
} }], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("average_file_size")))) {
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_files, "files")))) {
            signal_return(v_int(0));
        }
        signal_return(py_bin_op("/", &py_call(&py_builtin("sum"), &vec![{ let v_files = v_files.clone(); {
    let v__entry = cell(v_unbound());
    let v_size = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_files, "files")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t153_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v__entry = v__entry.clone(); let v_size = v_size.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t153_pull = t153_pull.clone(); let v_files = v_files.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t154_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t154_item) = t154_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t155_unpack = py_unpack(&t154_item, 2);
                cell_store(&v__entry, t155_unpack[0].clone());
                cell_store(&v_size, t155_unpack[1].clone());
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
} }], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_files, "files")], &Vec::new())));
    }
    cell_store(&v_totals, py_dict_literal(vec![]));
    let t156_iter = py_iterate(&cell_load(&v_files, "files"));
    loop {
        let Some(t158_item) = py_iter_next(&t156_iter) else { break; };
        let t159_unpack = py_unpack(&t158_item, 2);
        cell_store(&v_entry, t159_unpack[0].clone());
        cell_store(&v_size, t159_unpack[1].clone());
        let t160_code = py_run_loop_body({ let v_extension = v_extension.clone(); let v_entry = v_entry.clone(); let v_totals = v_totals.clone(); let v_size = v_size.clone(); move || {
    cell_store(&v_extension, py_call(&py_attr(&py_call(&py_load_global(&g_get("_evaluator_file_expansion._path_suffix"), "_path_suffix"), &vec![cell_load(&v_entry, "entry")], &Vec::new()), "removeprefix"), &vec![v_str(".")], &Vec::new()));
    py_set_item(&cell_load(&v_totals, "totals"), &cell_load(&v_extension, "extension"), &py_bin_op("+", &py_call(&py_attr(&cell_load(&v_totals, "totals"), "get"), &vec![cell_load(&v_extension, "extension"), v_int(0)], &Vec::new()), &cell_load(&v_size, "size")));
} });
        if t160_code == 1 { break; }
    }
    signal_return({ let v_totals = v_totals.clone(); {
    let v_key = cell(v_unbound());
    let result = v_dict();
    let t161_iter = py_iterate(&py_call(&py_builtin("sorted"), &vec![cell_load(&v_totals, "totals")], &Vec::new()));
    loop {
        let Some(t162_item) = py_iter_next(&t161_iter) else { break; };
        cell_store(&v_key, t162_item);
        py_dict_set(&result, &cell_load(&v_key, "key"), &py_subscript(&cell_load(&v_totals, "totals"), &cell_load(&v_key, "key")));
    }
    result
} });
} })
})), ("_path_expansion9", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t163_bound = py_bind("_path_expansion9", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t163_bound[0].clone());
let v_values = cell(t163_bound[1].clone());
let v_line = cell(t163_bound[2].clone());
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
py_run_func({ let v_count = v_count.clone(); let v_end = v_end.clone(); let v_line = v_line.clone(); let v_moved = v_moved.clone(); let v_name = v_name.clone(); let v_normalized = v_normalized.clone(); let v_normalized_path = v_normalized_path.clone(); let v_other_normalized = v_other_normalized.clone(); let v_other_parts = v_other_parts.clone(); let v_other_path = v_other_path.clone(); let v_other_text = v_other_text.clone(); let v_part = v_part.clone(); let v_parts = v_parts.clone(); let v_position = v_position.clone(); let v_positions = v_positions.clone(); let v_rebuild = v_rebuild.clone(); let v_self = v_self.clone(); let v_start = v_start.clone(); let v_stem_of = v_stem_of.clone(); let v_target_text = v_target_text.clone(); let v_values = v_values.clone(); move || {
    cell_store(&v_target_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_path"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    cell_store(&v_normalized, py_call(&py_attr(&py_attr(&py_load_global(&g_get("_evaluator_file_expansion.os"), "os"), "path"), "normpath"), &vec![cell_load(&v_target_text, "target_text")], &Vec::new()));
    cell_store(&v_normalized_path, py_call(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &vec![cell_load(&v_normalized, "normalized")], &Vec::new()));
    cell_store(&v_parts, { let v_normalized_path = v_normalized_path.clone(); {
    let v_part = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t164_iter = py_iterate(&py_attr(&cell_load(&v_normalized_path, "normalized_path"), "parts"));
    loop {
        let Some(t165_item) = py_iter_next(&t164_iter) else { break; };
        cell_store(&v_part, t165_item);
        if py_truthy(&v_bool((!py_eq(&cell_load(&v_part, "part"), &py_attr(&cell_load(&v_normalized_path, "normalized_path"), "anchor"))))) {
            items.push(cell_load(&v_part, "part"));
        }
    }
    v_list(items)
} });
    if py_truthy(&v_bool(py_eq(&cell_load(&v_normalized, "normalized"), &v_str(".")))) {
        cell_store(&v_parts, v_list(vec![]));
    }
    cell_store(&v_rebuild, { let v_normalized_path = v_normalized_path.clone(); py_func("rebuild", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t166_bound = py_bind("rebuild", &["new_parts"], vec![], &[], vec![], args, kwargs);
let v_new_parts = cell(t166_bound[0].clone());
py_run_func({ let v_new_parts = v_new_parts.clone(); let v_normalized_path = v_normalized_path.clone(); move || {
    if py_truthy(&py_attr(&cell_load(&v_normalized_path, "normalized_path"), "anchor")) {
        signal_return(py_call(&py_builtin("str"), &vec![py_call(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &py_arg_list(vec![ArgPart::Arg(py_attr(&cell_load(&v_normalized_path, "normalized_path"), "anchor")), ArgPart::Star(cell_load(&v_new_parts, "new_parts"))]), &Vec::new())], &Vec::new()));
    }
    signal_return(py_cond(py_truthy(&cell_load(&v_new_parts, "new_parts")), { let v_new_parts = v_new_parts.clone(); move || py_call(&py_builtin("str"), &vec![py_call(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &py_arg_list(vec![ArgPart::Star(cell_load(&v_new_parts, "new_parts"))]), &Vec::new())], &Vec::new()) }, move || v_str(".")));
} })
}) });
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("has_same_stem"), v_str("is_path_descendant")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_other_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_path"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_other_normalized, py_call(&py_attr(&py_attr(&py_load_global(&g_get("_evaluator_file_expansion.os"), "os"), "path"), "normpath"), &vec![cell_load(&v_other_text, "other_text")], &Vec::new()));
        cell_store(&v_other_path, py_call(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &vec![cell_load(&v_other_normalized, "other_normalized")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("has_same_stem")))) {
            cell_store(&v_stem_of, py_func("stem_of", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t167_bound = py_bind("stem_of", &["path"], vec![], &[], vec![], args, kwargs);
let v_path = cell(t167_bound[0].clone());
py_run_func({ let v_path = v_path.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_attr(&cell_load(&v_path, "path"), "name")))) {
        signal_return(v_str(""));
    }
    if py_truthy(&py_and(&v_bool(!py_truthy(&py_call(&py_load_global(&g_get("_evaluator_file_expansion._path_suffix"), "_path_suffix"), &vec![cell_load(&v_path, "path")], &Vec::new()))), { let v_path = v_path.clone(); move || py_and(&py_call(&py_attr(&py_attr(&cell_load(&v_path, "path"), "name"), "endswith"), &vec![v_str(".")], &Vec::new()), { let v_path = v_path.clone(); move || v_bool((!py_contains(&v_tuple(vec![v_str("."), v_str("..")]), &py_attr(&cell_load(&v_path, "path"), "name")))) }) })) {
        signal_return(py_subscript(&py_attr(&cell_load(&v_path, "path"), "name"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_unary("-", &v_int(1)), step: v_none() }))));
    }
    signal_return(py_attr(&cell_load(&v_path, "path"), "stem"));
} })
}));
            signal_return(v_bool(py_eq(&py_call(&cell_load(&v_stem_of, "stem_of"), &vec![cell_load(&v_normalized_path, "normalized_path")], &Vec::new()), &py_call(&cell_load(&v_stem_of, "stem_of"), &vec![cell_load(&v_other_path, "other_path")], &Vec::new()))));
        }
        if py_truthy(&v_bool((!py_eq(&py_call(&py_attr(&cell_load(&v_normalized_path, "normalized_path"), "is_absolute"), &Vec::new(), &Vec::new()), &py_call(&py_attr(&cell_load(&v_other_path, "other_path"), "is_absolute"), &Vec::new(), &Vec::new()))))) {
            signal_return(v_bool(false));
        }
        if py_truthy(&v_bool((!py_eq(&py_attr(&cell_load(&v_normalized_path, "normalized_path"), "anchor"), &py_attr(&cell_load(&v_other_path, "other_path"), "anchor"))))) {
            signal_return(v_bool(false));
        }
        cell_store(&v_other_parts, { let v_other_path = v_other_path.clone(); {
    let v_part = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t168_iter = py_iterate(&py_attr(&cell_load(&v_other_path, "other_path"), "parts"));
    loop {
        let Some(t169_item) = py_iter_next(&t168_iter) else { break; };
        cell_store(&v_part, t169_item);
        if py_truthy(&v_bool((!py_eq(&cell_load(&v_part, "part"), &py_attr(&cell_load(&v_other_path, "other_path"), "anchor"))))) {
            items.push(cell_load(&v_part, "part"));
        }
    }
    v_list(items)
} });
        if py_truthy(&v_bool(py_eq(&cell_load(&v_other_normalized, "other_normalized"), &v_str(".")))) {
            cell_store(&v_other_parts, v_list(vec![]));
        }
        signal_return(py_and(&v_bool(py_compare_op("<", &py_call(&py_builtin("len"), &vec![cell_load(&v_other_parts, "other_parts")], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_parts, "parts")], &Vec::new()))), { let v_parts = v_parts.clone(); let v_other_parts = v_other_parts.clone(); move || v_bool(py_eq(&py_subscript(&cell_load(&v_parts, "parts"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_call(&py_builtin("len"), &vec![cell_load(&v_other_parts, "other_parts")], &Vec::new()), step: v_none() }))), &cell_load(&v_other_parts, "other_parts"))) }));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("take_last_path_parts"), v_str("drop_path_parts"), v_str("drop_last_path_parts")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_count, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("個数")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(0))), { let v_count = v_count.clone(); let v_parts = v_parts.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_count, "count"), &py_call(&py_builtin("len"), &vec![cell_load(&v_parts, "parts")], &Vec::new()))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の個数が範囲外です（0 から ", &py_fstr_value(&py_call(&py_builtin("len"), &vec![cell_load(&v_parts, "parts")], &Vec::new()), 0, ""), " までです）"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("take_last_path_parts")))) {
            signal_return(py_call(&cell_load(&v_rebuild, "rebuild"), &vec![py_subscript(&cell_load(&v_parts, "parts"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_parts, "parts")], &Vec::new()), &cell_load(&v_count, "count")), stop: v_none(), step: v_none() })))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("drop_path_parts")))) {
            signal_return(py_call(&cell_load(&v_rebuild, "rebuild"), &vec![py_subscript(&cell_load(&v_parts, "parts"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_count, "count"), stop: v_none(), step: v_none() })))], &Vec::new()));
        }
        signal_return(py_call(&cell_load(&v_rebuild, "rebuild"), &vec![py_subscript(&cell_load(&v_parts, "parts"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_parts, "parts")], &Vec::new()), &cell_load(&v_count, "count")), step: v_none() })))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("slice_path_parts")))) {
        cell_store(&v_start, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("開始位置")], &Vec::new()));
        cell_store(&v_end, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("終了位置")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_start, "start"), &v_int(0))), { let v_end = v_end.clone(); let v_start = v_start.clone(); let v_parts = v_parts.clone(); move || py_or(&v_bool(py_compare_op("<", &cell_load(&v_end, "end"), &cell_load(&v_start, "start"))), { let v_end = v_end.clone(); let v_parts = v_parts.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_end, "end"), &py_call(&py_builtin("len"), &vec![cell_load(&v_parts, "parts")], &Vec::new()))) }) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の位置が範囲外です（0 から ", &py_fstr_value(&py_call(&py_builtin("len"), &vec![cell_load(&v_parts, "parts")], &Vec::new()), 0, ""), " までで、開始位置は終了位置以下です）"]))], &Vec::new()));
        }
        signal_return(py_call(&cell_load(&v_rebuild, "rebuild"), &vec![py_subscript(&cell_load(&v_parts, "parts"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: cell_load(&v_end, "end"), step: v_none() })))], &Vec::new()));
    }
    cell_store(&v_positions, v_list(vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("位置")], &Vec::new()), py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("位置")], &Vec::new())]));
    let t170_iter = py_iterate(&cell_load(&v_positions, "positions"));
    loop {
        let Some(t172_item) = py_iter_next(&t170_iter) else { break; };
        cell_store(&v_position, t172_item);
        let t173_code = py_run_loop_body({ let v_position = v_position.clone(); let v_parts = v_parts.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_position, "position"), &v_int(0))), { let v_position = v_position.clone(); let v_parts = v_parts.clone(); move || v_bool(py_compare_op(">=", &cell_load(&v_position, "position"), &py_call(&py_builtin("len"), &vec![cell_load(&v_parts, "parts")], &Vec::new()))) })) {
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_parts, "parts")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のパスには取り出せる部分がありません"]))], &Vec::new()));
        }
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の位置が範囲外です（0 から ", &py_fstr_value(&py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_parts, "parts")], &Vec::new()), &v_int(1)), 0, ""), " までです）"]))], &Vec::new()));
    }
} });
        if t173_code == 1 { break; }
    }
    cell_store(&v_moved, py_call(&py_builtin("list"), &vec![cell_load(&v_parts, "parts")], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("move_path_part")))) {
        cell_store(&v_part, py_call(&py_attr(&cell_load(&v_moved, "moved"), "pop"), &vec![py_subscript(&cell_load(&v_positions, "positions"), &v_int(0))], &Vec::new()));
        let _ = py_call(&py_attr(&cell_load(&v_moved, "moved"), "insert"), &vec![py_subscript(&cell_load(&v_positions, "positions"), &v_int(1)), cell_load(&v_part, "part")], &Vec::new());
    } else {
        let t174_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_moved, "moved"), &py_subscript(&cell_load(&v_positions, "positions"), &v_int(1))), py_subscript(&cell_load(&v_moved, "moved"), &py_subscript(&cell_load(&v_positions, "positions"), &v_int(0)))]), 2);
        py_set_item(&cell_load(&v_moved, "moved"), &py_subscript(&cell_load(&v_positions, "positions"), &v_int(0)), &t174_unpack[0].clone());
        py_set_item(&cell_load(&v_moved, "moved"), &py_subscript(&cell_load(&v_positions, "positions"), &v_int(1)), &t174_unpack[1].clone());
    }
    signal_return(py_call(&cell_load(&v_rebuild, "rebuild"), &vec![cell_load(&v_moved, "moved")], &Vec::new()));
} })
})), ("_file_expansion9", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t175_bound = py_bind("_file_expansion9", &["name", "values", "path", "path_text", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t175_bound[0].clone());
let v_values = cell(t175_bound[1].clone());
let v_path = cell(t175_bound[2].clone());
let v_path_text = cell(t175_bound[3].clone());
let v_line = cell(t175_bound[4].clone());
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
        cell_store(&v_other_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_path"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_other, py_call(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &vec![cell_load(&v_other_text, "other_text")], &Vec::new()));
        let t176_iter = py_iterate(&v_tuple(vec![v_tuple(vec![cell_load(&v_path, "path"), cell_load(&v_path_text, "path_text")]), v_tuple(vec![cell_load(&v_other, "other"), cell_load(&v_other_text, "other_text")])]));
        loop {
            let Some(t178_item) = py_iter_next(&t176_iter) else { break; };
            let t179_unpack = py_unpack(&t178_item, 2);
            cell_store(&v_target, t179_unpack[0].clone());
            cell_store(&v_target_text, t179_unpack[1].clone());
            let t180_code = py_run_loop_body({ let v_target = v_target.clone(); let v_line = v_line.clone(); let v_target_text = v_target_text.clone(); move || {
    if py_truthy(&py_call(&py_attr(&cell_load(&v_target, "target"), "is_dir"), &Vec::new(), &Vec::new())) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ファイルではありません（フォルダです）: ", &py_fstr_value(&cell_load(&v_target_text, "target_text"), 0, "")]))], &Vec::new()));
    }
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_target, "target"), "is_file"), &Vec::new(), &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ファイルが見つかりません: ", &py_fstr_value(&cell_load(&v_target_text, "target_text"), 0, "")]))], &Vec::new()));
    }
} });
            if t180_code == 1 { break; }
        }
        let t182_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_name = v_name.clone(); let v_path = v_path.clone(); let v_other = v_other.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_same_size_file")))) {
        signal_return(v_bool(py_eq(&py_attr(&py_call(&py_attr(&cell_load(&v_path, "path"), "stat"), &Vec::new(), &Vec::new()), "st_size"), &py_attr(&py_call(&py_attr(&cell_load(&v_other, "other"), "stat"), &Vec::new(), &Vec::new()), "st_size"))));
    }
    signal_return(v_bool(py_eq(&py_attr(&py_call(&py_attr(&cell_load(&v_path, "path"), "stat"), &Vec::new(), &Vec::new()), "st_mtime"), &py_attr(&py_call(&py_attr(&cell_load(&v_other, "other"), "stat"), &Vec::new(), &Vec::new()), "st_mtime"))));
} }));
        match t182_result {
            Ok(()) => {}
            Err(t183_exc) => {
                let t183_exc = match t183_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t184_matched = false;
                if !t184_matched && py_exc_matches(&t183_exc, &py_builtin("OSError")) {
                    t184_matched = true;
                    py_current_exc_push(t183_exc.clone());
                    cell_store(&v_error, t183_exc.clone());
                    let t185_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ファイルの情報を読めません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))], &Vec::new()));
} }));
                    py_current_exc_pop();
                    cell_store(&v_error, v_unbound());
                    if let Err(payload) = t185_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t184_matched {
                    py_raise_value(t183_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_path, "path"), "is_dir"), &Vec::new(), &Vec::new())))) {
        if py_truthy(&py_or(&py_call(&py_attr(&cell_load(&v_path, "path"), "is_symlink"), &Vec::new(), &Vec::new()), { let v_path = v_path.clone(); move || py_call(&py_attr(&cell_load(&v_path, "path"), "exists"), &Vec::new(), &Vec::new()) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダではありません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))], &Vec::new()));
        }
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダが見つかりません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))], &Vec::new()));
    }
    let t187_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_entries = v_entries.clone(); let v_path = v_path.clone(); move || {
    cell_store(&v_entries, py_call(&py_builtin("list"), &vec![py_call(&py_attr(&cell_load(&v_path, "path"), "iterdir"), &Vec::new(), &Vec::new())], &Vec::new()));
} }));
    match t187_result {
        Ok(()) => {}
        Err(t188_exc) => {
            let t188_exc = match t188_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t189_matched = false;
            if !t189_matched && py_exc_matches(&t188_exc, &py_builtin("OSError")) {
                t189_matched = true;
                py_current_exc_push(t188_exc.clone());
                cell_store(&v_error, t188_exc.clone());
                let t190_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダの一覧を読めません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                cell_store(&v_error, v_unbound());
                if let Err(payload) = t190_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t189_matched {
                py_raise_value(t188_exc);
            }
        }
    }
    let t192_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_files = v_files.clone(); let v_entries = v_entries.clone(); move || {
    cell_store(&v_files, { let v_entries = v_entries.clone(); {
    let v_entry = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t194_iter = py_iterate(&cell_load(&v_entries, "entries"));
    loop {
        let Some(t195_item) = py_iter_next(&t194_iter) else { break; };
        cell_store(&v_entry, t195_item);
        if py_truthy(&py_and(&py_call(&py_attr(&cell_load(&v_entry, "entry"), "is_file"), &Vec::new(), &Vec::new()), { let v_entry = v_entry.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_entry, "entry"), "is_symlink"), &Vec::new(), &Vec::new()))) })) {
            items.push(v_tuple(vec![cell_load(&v_entry, "entry"), py_attr(&py_call(&py_attr(&cell_load(&v_entry, "entry"), "stat"), &Vec::new(), &Vec::new()), "st_size")]));
        }
    }
    v_list(items)
} });
} }));
    match t192_result {
        Ok(()) => {}
        Err(t193_exc) => {
            let t193_exc = match t193_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t196_matched = false;
            if !t196_matched && py_exc_matches(&t193_exc, &py_builtin("OSError")) {
                t196_matched = true;
                py_current_exc_push(t193_exc.clone());
                cell_store(&v_error, t193_exc.clone());
                let t197_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ファイルの情報を読めません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                cell_store(&v_error, v_unbound());
                if let Err(payload) = t197_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t196_matched {
                py_raise_value(t193_exc);
            }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("list_nonempty_files")))) {
        signal_return(py_call(&py_builtin("sorted"), &vec![{ let v_files = v_files.clone(); {
    let v_entry = cell(v_unbound());
    let v_size = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_files, "files")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t198_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_entry = v_entry.clone(); let v_size = v_size.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t198_pull = t198_pull.clone(); let v_files = v_files.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t199_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t199_item) = t199_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t200_unpack = py_unpack(&t199_item, 2);
                cell_store(&v_entry, t200_unpack[0].clone());
                cell_store(&v_size, t200_unpack[1].clone());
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
} }], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_nonempty_files")))) {
        signal_return(py_call(&py_builtin("sum"), &vec![{ let v_files = v_files.clone(); {
    let v__entry = cell(v_unbound());
    let v_size = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_files, "files")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t201_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v__entry = v__entry.clone(); let v_size = v_size.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t201_pull = t201_pull.clone(); let v_files = v_files.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t202_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t202_item) = t202_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t203_unpack = py_unpack(&t202_item, 2);
                cell_store(&v__entry, t203_unpack[0].clone());
                cell_store(&v_size, t203_unpack[1].clone());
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
} }], &Vec::new()));
    }
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_files, "files")))) {
        signal_return(v_int(0));
    }
    cell_store(&v_sizes, py_call(&py_builtin("sorted"), &vec![{ let v_files = v_files.clone(); {
    let v__entry = cell(v_unbound());
    let v_size = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_files, "files")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t204_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v__entry = v__entry.clone(); let v_size = v_size.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t204_pull = t204_pull.clone(); let v_files = v_files.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t205_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t205_item) = t205_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t206_unpack = py_unpack(&t205_item, 2);
                cell_store(&v__entry, t206_unpack[0].clone());
                cell_store(&v_size, t206_unpack[1].clone());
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
} }], &Vec::new()));
    cell_store(&v_middle, py_bin_op("//", &py_call(&py_builtin("len"), &vec![cell_load(&v_sizes, "sizes")], &Vec::new()), &v_int(2)));
    if py_truthy(&py_bin_op("%", &py_call(&py_builtin("len"), &vec![cell_load(&v_sizes, "sizes")], &Vec::new()), &v_int(2))) {
        signal_return(py_subscript(&cell_load(&v_sizes, "sizes"), &cell_load(&v_middle, "middle")));
    }
    signal_return(py_bin_op("/", &py_bin_op("+", &py_subscript(&cell_load(&v_sizes, "sizes"), &py_bin_op("-", &cell_load(&v_middle, "middle"), &v_int(1))), &py_subscript(&cell_load(&v_sizes, "sizes"), &cell_load(&v_middle, "middle"))), &v_int(2)));
} })
})), ("_path_expansion10", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t207_bound = py_bind("_path_expansion10", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t207_bound[0].clone());
let v_values = cell(t207_bound[1].clone());
let v_line = cell(t207_bound[2].clone());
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
py_run_func({ let v_anchor = v_anchor.clone(); let v_duplicated = v_duplicated.clone(); let v_line = v_line.clone(); let v_middle = v_middle.clone(); let v_name = v_name.clone(); let v_offset = v_offset.clone(); let v_other_anchor = v_other_anchor.clone(); let v_other_parts = v_other_parts.clone(); let v_other_text = v_other_text.clone(); let v_part = v_part.clone(); let v_parts = v_parts.clone(); let v_position = v_position.clone(); let v_rebuild = v_rebuild.clone(); let v_seen = v_seen.clone(); let v_self = v_self.clone(); let v_shift = v_shift.clone(); let v_split_parts = v_split_parts.clone(); let v_target_text = v_target_text.clone(); let v_unique = v_unique.clone(); let v_values = v_values.clone(); move || {
    cell_store(&v_split_parts, py_func("split_parts", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t208_bound = py_bind("split_parts", &["text"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t208_bound[0].clone());
let v_normalized = cell(v_unbound());
let v_normalized_path = cell(v_unbound());
let v_parts = cell(v_unbound());
py_run_func({ let v_normalized = v_normalized.clone(); let v_normalized_path = v_normalized_path.clone(); let v_parts = v_parts.clone(); let v_text = v_text.clone(); move || {
    cell_store(&v_normalized, py_call(&py_attr(&py_attr(&py_load_global(&g_get("_evaluator_file_expansion.os"), "os"), "path"), "normpath"), &vec![cell_load(&v_text, "text")], &Vec::new()));
    cell_store(&v_normalized_path, py_call(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &vec![cell_load(&v_normalized, "normalized")], &Vec::new()));
    cell_store(&v_parts, { let v_normalized_path = v_normalized_path.clone(); {
    let v_part = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t209_iter = py_iterate(&py_attr(&cell_load(&v_normalized_path, "normalized_path"), "parts"));
    loop {
        let Some(t210_item) = py_iter_next(&t209_iter) else { break; };
        cell_store(&v_part, t210_item);
        if py_truthy(&v_bool((!py_eq(&cell_load(&v_part, "part"), &py_attr(&cell_load(&v_normalized_path, "normalized_path"), "anchor"))))) {
            items.push(cell_load(&v_part, "part"));
        }
    }
    v_list(items)
} });
    if py_truthy(&v_bool(py_eq(&cell_load(&v_normalized, "normalized"), &v_str(".")))) {
        cell_store(&v_parts, v_list(vec![]));
    }
    signal_return(v_tuple(vec![py_attr(&cell_load(&v_normalized_path, "normalized_path"), "anchor"), cell_load(&v_parts, "parts")]));
} })
}));
    cell_store(&v_target_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_path"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    let t211_unpack = py_unpack(&py_call(&cell_load(&v_split_parts, "split_parts"), &vec![cell_load(&v_target_text, "target_text")], &Vec::new()), 2);
    cell_store(&v_anchor, t211_unpack[0].clone());
    cell_store(&v_parts, t211_unpack[1].clone());
    cell_store(&v_rebuild, { let v_anchor = v_anchor.clone(); py_func("rebuild", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t212_bound = py_bind("rebuild", &["new_parts"], vec![], &[], vec![], args, kwargs);
let v_new_parts = cell(t212_bound[0].clone());
py_run_func({ let v_new_parts = v_new_parts.clone(); let v_anchor = v_anchor.clone(); move || {
    if py_truthy(&cell_load(&v_anchor, "anchor")) {
        signal_return(py_call(&py_builtin("str"), &vec![py_call(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &py_arg_list(vec![ArgPart::Arg(cell_load(&v_anchor, "anchor")), ArgPart::Star(cell_load(&v_new_parts, "new_parts"))]), &Vec::new())], &Vec::new()));
    }
    signal_return(py_cond(py_truthy(&cell_load(&v_new_parts, "new_parts")), { let v_new_parts = v_new_parts.clone(); move || py_call(&py_builtin("str"), &vec![py_call(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &py_arg_list(vec![ArgPart::Star(cell_load(&v_new_parts, "new_parts"))]), &Vec::new())], &Vec::new()) }, move || v_str(".")));
} })
}) });
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_path_child"), v_str("is_path_parent"), v_str("is_same_path_depth")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_other_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_path"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        let t213_unpack = py_unpack(&py_call(&cell_load(&v_split_parts, "split_parts"), &vec![cell_load(&v_other_text, "other_text")], &Vec::new()), 2);
        cell_store(&v_other_anchor, t213_unpack[0].clone());
        cell_store(&v_other_parts, t213_unpack[1].clone());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_same_path_depth")))) {
            signal_return(v_bool(py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_parts, "parts")], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_other_parts, "other_parts")], &Vec::new()))));
        }
        if py_truthy(&v_bool((!py_eq(&py_call(&py_builtin("bool"), &vec![cell_load(&v_anchor, "anchor")], &Vec::new()), &py_call(&py_builtin("bool"), &vec![cell_load(&v_other_anchor, "other_anchor")], &Vec::new()))))) {
            signal_return(v_bool(false));
        }
        if py_truthy(&v_bool((!py_eq(&cell_load(&v_anchor, "anchor"), &cell_load(&v_other_anchor, "other_anchor"))))) {
            signal_return(v_bool(false));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_path_child")))) {
            signal_return(py_and(&v_bool(py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_parts, "parts")], &Vec::new()), &py_bin_op("+", &py_call(&py_builtin("len"), &vec![cell_load(&v_other_parts, "other_parts")], &Vec::new()), &v_int(1)))), { let v_parts = v_parts.clone(); let v_other_parts = v_other_parts.clone(); move || v_bool(py_eq(&py_subscript(&cell_load(&v_parts, "parts"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_unary("-", &v_int(1)), step: v_none() }))), &cell_load(&v_other_parts, "other_parts"))) }));
        }
        signal_return(py_and(&v_bool(py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_other_parts, "other_parts")], &Vec::new()), &py_bin_op("+", &py_call(&py_builtin("len"), &vec![cell_load(&v_parts, "parts")], &Vec::new()), &v_int(1)))), { let v_other_parts = v_other_parts.clone(); let v_parts = v_parts.clone(); move || v_bool(py_eq(&py_subscript(&cell_load(&v_other_parts, "other_parts"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_unary("-", &v_int(1)), step: v_none() }))), &cell_load(&v_parts, "parts"))) }));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_path_part"), v_str("last_path_part"), v_str("center_path_parts")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_parts, "parts")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のパスには取り出せる部分がありません"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("first_path_part")))) {
            signal_return(py_subscript(&cell_load(&v_parts, "parts"), &v_int(0)));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("last_path_part")))) {
            signal_return(py_subscript(&cell_load(&v_parts, "parts"), &py_unary("-", &v_int(1))));
        }
        cell_store(&v_middle, py_bin_op("//", &py_call(&py_builtin("len"), &vec![cell_load(&v_parts, "parts")], &Vec::new()), &v_int(2)));
        if py_truthy(&py_bin_op("%", &py_call(&py_builtin("len"), &vec![cell_load(&v_parts, "parts")], &Vec::new()), &v_int(2))) {
            signal_return(v_list(vec![py_subscript(&cell_load(&v_parts, "parts"), &cell_load(&v_middle, "middle"))]));
        }
        signal_return(v_list(vec![py_subscript(&cell_load(&v_parts, "parts"), &py_bin_op("-", &cell_load(&v_middle, "middle"), &v_int(1))), py_subscript(&cell_load(&v_parts, "parts"), &cell_load(&v_middle, "middle"))]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("duplicate_path_part")))) {
        cell_store(&v_position, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("位置")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_position, "position"), &v_int(0))), { let v_position = v_position.clone(); let v_parts = v_parts.clone(); move || v_bool(py_compare_op(">=", &cell_load(&v_position, "position"), &py_call(&py_builtin("len"), &vec![cell_load(&v_parts, "parts")], &Vec::new()))) })) {
            if py_truthy(&v_bool(!py_truthy(&cell_load(&v_parts, "parts")))) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のパスには取り出せる部分がありません"]))], &Vec::new()));
            }
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の位置が範囲外です（0 から ", &py_fstr_value(&py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_parts, "parts")], &Vec::new()), &v_int(1)), 0, ""), " までです）"]))], &Vec::new()));
        }
        cell_store(&v_duplicated, py_call(&py_builtin("list"), &vec![cell_load(&v_parts, "parts")], &Vec::new()));
        let _ = py_call(&py_attr(&cell_load(&v_duplicated, "duplicated"), "insert"), &vec![py_bin_op("+", &cell_load(&v_position, "position"), &v_int(1)), py_subscript(&cell_load(&v_parts, "parts"), &cell_load(&v_position, "position"))], &Vec::new());
        signal_return(py_call(&cell_load(&v_rebuild, "rebuild"), &vec![cell_load(&v_duplicated, "duplicated")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("rotate_path_parts")))) {
        cell_store(&v_shift, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("ずらす数")], &Vec::new()));
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_parts, "parts")))) {
            signal_return(py_call(&cell_load(&v_rebuild, "rebuild"), &vec![cell_load(&v_parts, "parts")], &Vec::new()));
        }
        cell_store(&v_offset, py_bin_op("%", &cell_load(&v_shift, "shift"), &py_call(&py_builtin("len"), &vec![cell_load(&v_parts, "parts")], &Vec::new())));
        signal_return(py_call(&cell_load(&v_rebuild, "rebuild"), &vec![py_bin_op("+", &py_subscript(&cell_load(&v_parts, "parts"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_offset, "offset"), stop: v_none(), step: v_none() }))), &py_subscript(&cell_load(&v_parts, "parts"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_offset, "offset"), step: v_none() }))))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("sort_path_parts")))) {
        signal_return(py_call(&cell_load(&v_rebuild, "rebuild"), &vec![py_call(&py_builtin("sorted"), &vec![cell_load(&v_parts, "parts")], &Vec::new())], &Vec::new()));
    }
    cell_store(&v_seen, py_call(&py_builtin("set"), &Vec::new(), &Vec::new()));
    cell_store(&v_unique, v_list(vec![]));
    let t214_iter = py_iterate(&cell_load(&v_parts, "parts"));
    loop {
        let Some(t216_item) = py_iter_next(&t214_iter) else { break; };
        cell_store(&v_part, t216_item);
        let t217_code = py_run_loop_body({ let v_part = v_part.clone(); let v_seen = v_seen.clone(); let v_unique = v_unique.clone(); move || {
    if py_truthy(&v_bool((!py_contains(&cell_load(&v_seen, "seen"), &cell_load(&v_part, "part"))))) {
        let _ = py_call(&py_attr(&cell_load(&v_seen, "seen"), "add"), &vec![cell_load(&v_part, "part")], &Vec::new());
        let _ = py_call(&py_attr(&cell_load(&v_unique, "unique"), "append"), &vec![cell_load(&v_part, "part")], &Vec::new());
    }
} });
        if t217_code == 1 { break; }
    }
    signal_return(py_call(&cell_load(&v_rebuild, "rebuild"), &vec![cell_load(&v_unique, "unique")], &Vec::new()));
} })
})), ("_file_expansion10", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t218_bound = py_bind("_file_expansion10", &["name", "values", "path", "path_text", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t218_bound[0].clone());
let v_values = cell(t218_bound[1].clone());
let v_path = cell(t218_bound[2].clone());
let v_path_text = cell(t218_bound[3].clone());
let v_line = cell(t218_bound[4].clone());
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
py_run_func({ let v_counts = v_counts.clone(); let v_entries = v_entries.clone(); let v_entry = v_entry.clone(); let v_error = v_error.clone(); let v_extension = v_extension.clone(); let v_files = v_files.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_path = v_path.clone(); let v_path_text = v_path_text.clone(); let v_self = v_self.clone(); let v_size = v_size.clone(); let v_threshold = v_threshold.clone(); let v_totals = v_totals.clone(); let v_values = v_values.clone(); move || {
    cell_store(&v_threshold, v_int(0));
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("list_larger_files"), v_str("count_larger_files")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_threshold, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("大きさ")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_threshold, "threshold"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の大きさが範囲外です（0 以上です）"]))], &Vec::new()));
        }
    }
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_path, "path"), "is_dir"), &Vec::new(), &Vec::new())))) {
        if py_truthy(&py_or(&py_call(&py_attr(&cell_load(&v_path, "path"), "is_symlink"), &Vec::new(), &Vec::new()), { let v_path = v_path.clone(); move || py_call(&py_attr(&cell_load(&v_path, "path"), "exists"), &Vec::new(), &Vec::new()) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダではありません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))], &Vec::new()));
        }
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダが見つかりません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))], &Vec::new()));
    }
    let t220_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_entries = v_entries.clone(); let v_path = v_path.clone(); move || {
    cell_store(&v_entries, py_call(&py_builtin("list"), &vec![py_call(&py_attr(&cell_load(&v_path, "path"), "iterdir"), &Vec::new(), &Vec::new())], &Vec::new()));
} }));
    match t220_result {
        Ok(()) => {}
        Err(t221_exc) => {
            let t221_exc = match t221_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t222_matched = false;
            if !t222_matched && py_exc_matches(&t221_exc, &py_builtin("OSError")) {
                t222_matched = true;
                py_current_exc_push(t221_exc.clone());
                cell_store(&v_error, t221_exc.clone());
                let t223_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダの一覧を読めません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                cell_store(&v_error, v_unbound());
                if let Err(payload) = t223_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t222_matched {
                py_raise_value(t221_exc);
            }
        }
    }
    let t225_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_files = v_files.clone(); let v_entries = v_entries.clone(); move || {
    cell_store(&v_files, { let v_entries = v_entries.clone(); {
    let v_entry = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t227_iter = py_iterate(&cell_load(&v_entries, "entries"));
    loop {
        let Some(t228_item) = py_iter_next(&t227_iter) else { break; };
        cell_store(&v_entry, t228_item);
        if py_truthy(&py_and(&py_call(&py_attr(&cell_load(&v_entry, "entry"), "is_file"), &Vec::new(), &Vec::new()), { let v_entry = v_entry.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_entry, "entry"), "is_symlink"), &Vec::new(), &Vec::new()))) })) {
            items.push(v_tuple(vec![cell_load(&v_entry, "entry"), py_attr(&py_call(&py_attr(&cell_load(&v_entry, "entry"), "stat"), &Vec::new(), &Vec::new()), "st_size")]));
        }
    }
    v_list(items)
} });
} }));
    match t225_result {
        Ok(()) => {}
        Err(t226_exc) => {
            let t226_exc = match t226_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t229_matched = false;
            if !t229_matched && py_exc_matches(&t226_exc, &py_builtin("OSError")) {
                t229_matched = true;
                py_current_exc_push(t226_exc.clone());
                cell_store(&v_error, t226_exc.clone());
                let t230_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ファイルの情報を読めません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                cell_store(&v_error, v_unbound());
                if let Err(payload) = t230_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t229_matched {
                py_raise_value(t226_exc);
            }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("list_larger_files")))) {
        signal_return(py_call(&py_builtin("sorted"), &vec![{ let v_files = v_files.clone(); let v_threshold = v_threshold.clone(); {
    let v_entry = cell(v_unbound());
    let v_size = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_files, "files")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t231_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_entry = v_entry.clone(); let v_size = v_size.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t231_pull = t231_pull.clone(); let v_files = v_files.clone(); let v_threshold = v_threshold.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t232_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t232_item) = t232_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t233_unpack = py_unpack(&t232_item, 2);
                cell_store(&v_entry, t233_unpack[0].clone());
                cell_store(&v_size, t233_unpack[1].clone());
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
} }], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_larger_files")))) {
        signal_return(py_call(&py_builtin("sum"), &vec![{ let v_files = v_files.clone(); let v_threshold = v_threshold.clone(); {
    let v__entry = cell(v_unbound());
    let v_size = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_files, "files")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t234_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v__entry = v__entry.clone(); let v_size = v_size.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t234_pull = t234_pull.clone(); let v_files = v_files.clone(); let v_threshold = v_threshold.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t235_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t235_item) = t235_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t236_unpack = py_unpack(&t235_item, 2);
                cell_store(&v__entry, t236_unpack[0].clone());
                cell_store(&v_size, t236_unpack[1].clone());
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
} }], &Vec::new()));
    }
    cell_store(&v_totals, py_dict_literal(vec![]));
    cell_store(&v_counts, py_dict_literal(vec![]));
    let t237_iter = py_iterate(&cell_load(&v_files, "files"));
    loop {
        let Some(t239_item) = py_iter_next(&t237_iter) else { break; };
        let t240_unpack = py_unpack(&t239_item, 2);
        cell_store(&v_entry, t240_unpack[0].clone());
        cell_store(&v_size, t240_unpack[1].clone());
        let t241_code = py_run_loop_body({ let v_extension = v_extension.clone(); let v_entry = v_entry.clone(); let v_totals = v_totals.clone(); let v_size = v_size.clone(); let v_counts = v_counts.clone(); move || {
    cell_store(&v_extension, py_call(&py_attr(&py_call(&py_load_global(&g_get("_evaluator_file_expansion._path_suffix"), "_path_suffix"), &vec![cell_load(&v_entry, "entry")], &Vec::new()), "removeprefix"), &vec![v_str(".")], &Vec::new()));
    py_set_item(&cell_load(&v_totals, "totals"), &cell_load(&v_extension, "extension"), &py_bin_op("+", &py_call(&py_attr(&cell_load(&v_totals, "totals"), "get"), &vec![cell_load(&v_extension, "extension"), v_int(0)], &Vec::new()), &cell_load(&v_size, "size")));
    py_set_item(&cell_load(&v_counts, "counts"), &cell_load(&v_extension, "extension"), &py_bin_op("+", &py_call(&py_attr(&cell_load(&v_counts, "counts"), "get"), &vec![cell_load(&v_extension, "extension"), v_int(0)], &Vec::new()), &v_int(1)));
} });
        if t241_code == 1 { break; }
    }
    signal_return({ let v_totals = v_totals.clone(); let v_counts = v_counts.clone(); {
    let v_key = cell(v_unbound());
    let result = v_dict();
    let t242_iter = py_iterate(&py_call(&py_builtin("sorted"), &vec![cell_load(&v_totals, "totals")], &Vec::new()));
    loop {
        let Some(t243_item) = py_iter_next(&t242_iter) else { break; };
        cell_store(&v_key, t243_item);
        py_dict_set(&result, &cell_load(&v_key, "key"), &py_bin_op("/", &py_subscript(&cell_load(&v_totals, "totals"), &cell_load(&v_key, "key")), &py_subscript(&cell_load(&v_counts, "counts"), &cell_load(&v_key, "key"))));
    }
    result
} });
} })
})), ("_path_expansion11", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t244_bound = py_bind("_path_expansion11", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t244_bound[0].clone());
let v_values = cell(t244_bound[1].clone());
let v_line = cell(t244_bound[2].clone());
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
py_run_func({ let v_anchor = v_anchor.clone(); let v_changed = v_changed.clone(); let v_end = v_end.clone(); let v_lengths = v_lengths.clone(); let v_line = v_line.clone(); let v_lower = v_lower.clone(); let v_matched = v_matched.clone(); let v_middle = v_middle.clone(); let v_name = v_name.clone(); let v_normalized = v_normalized.clone(); let v_normalized_path = v_normalized_path.clone(); let v_offset = v_offset.clone(); let v_parts = v_parts.clone(); let v_rebuild = v_rebuild.clone(); let v_removed = v_removed.clone(); let v_segment = v_segment.clone(); let v_self = v_self.clone(); let v_shift = v_shift.clone(); let v_start = v_start.clone(); let v_target = v_target.clone(); let v_target_text = v_target_text.clone(); let v_upper = v_upper.clone(); let v_values = v_values.clone(); move || {
    cell_store(&v_target_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_path"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    cell_store(&v_normalized, py_call(&py_attr(&py_attr(&py_load_global(&g_get("_evaluator_file_expansion.os"), "os"), "path"), "normpath"), &vec![cell_load(&v_target_text, "target_text")], &Vec::new()));
    cell_store(&v_normalized_path, py_call(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &vec![cell_load(&v_normalized, "normalized")], &Vec::new()));
    cell_store(&v_anchor, py_attr(&cell_load(&v_normalized_path, "normalized_path"), "anchor"));
    cell_store(&v_parts, { let v_normalized_path = v_normalized_path.clone(); let v_anchor = v_anchor.clone(); {
    let v_part = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t245_iter = py_iterate(&py_attr(&cell_load(&v_normalized_path, "normalized_path"), "parts"));
    loop {
        let Some(t246_item) = py_iter_next(&t245_iter) else { break; };
        cell_store(&v_part, t246_item);
        if py_truthy(&v_bool((!py_eq(&cell_load(&v_part, "part"), &cell_load(&v_anchor, "anchor"))))) {
            items.push(cell_load(&v_part, "part"));
        }
    }
    v_list(items)
} });
    if py_truthy(&v_bool(py_eq(&cell_load(&v_normalized, "normalized"), &v_str(".")))) {
        cell_store(&v_parts, v_list(vec![]));
    }
    cell_store(&v_rebuild, { let v_anchor = v_anchor.clone(); py_func("rebuild", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t247_bound = py_bind("rebuild", &["new_parts"], vec![], &[], vec![], args, kwargs);
let v_new_parts = cell(t247_bound[0].clone());
py_run_func({ let v_new_parts = v_new_parts.clone(); let v_anchor = v_anchor.clone(); move || {
    if py_truthy(&cell_load(&v_anchor, "anchor")) {
        signal_return(py_call(&py_builtin("str"), &vec![py_call(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &py_arg_list(vec![ArgPart::Arg(cell_load(&v_anchor, "anchor")), ArgPart::Star(cell_load(&v_new_parts, "new_parts"))]), &Vec::new())], &Vec::new()));
    }
    signal_return(py_cond(py_truthy(&cell_load(&v_new_parts, "new_parts")), { let v_new_parts = v_new_parts.clone(); move || py_call(&py_builtin("str"), &vec![py_call(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &py_arg_list(vec![ArgPart::Star(cell_load(&v_new_parts, "new_parts"))]), &Vec::new())], &Vec::new()) }, move || v_str(".")));
} })
}) });
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_half_path_parts"), v_str("second_half_path_parts")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_middle, py_bin_op("//", &py_bin_op("+", &py_call(&py_builtin("len"), &vec![cell_load(&v_parts, "parts")], &Vec::new()), &v_int(1)), &v_int(2)));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("first_half_path_parts")))) {
            signal_return(py_subscript(&cell_load(&v_parts, "parts"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_middle, "middle"), step: v_none() }))));
        }
        signal_return(py_subscript(&cell_load(&v_parts, "parts"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_middle, "middle"), stop: v_none(), step: v_none() }))));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("even_index_path_parts"), v_str("odd_index_path_parts")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_start, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("even_index_path_parts")))), move || v_int(0), move || v_int(1)));
        signal_return(py_subscript(&cell_load(&v_parts, "parts"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: v_none(), step: v_int(2) }))));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("remove_shortest_path_part"), v_str("remove_longest_path_part")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_parts, "parts")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のパスには取り除ける部分がありません"]))], &Vec::new()));
        }
        cell_store(&v_lengths, { let v_parts = v_parts.clone(); {
    let v_part = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t248_iter = py_iterate(&cell_load(&v_parts, "parts"));
    loop {
        let Some(t249_item) = py_iter_next(&t248_iter) else { break; };
        cell_store(&v_part, t249_item);
        items.push(py_call(&py_builtin("len"), &vec![cell_load(&v_part, "part")], &Vec::new()));
    }
    v_list(items)
} });
        cell_store(&v_target, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("remove_shortest_path_part")))), { let v_lengths = v_lengths.clone(); move || py_call(&py_builtin("min"), &vec![cell_load(&v_lengths, "lengths")], &Vec::new()) }, { let v_lengths = v_lengths.clone(); move || py_call(&py_builtin("max"), &vec![cell_load(&v_lengths, "lengths")], &Vec::new()) }));
        cell_store(&v_removed, py_call(&py_builtin("list"), &vec![cell_load(&v_parts, "parts")], &Vec::new()));
        py_del_item(&cell_load(&v_removed, "removed"), &py_call(&py_attr(&cell_load(&v_lengths, "lengths"), "index"), &vec![cell_load(&v_target, "target")], &Vec::new()));
        signal_return(py_call(&cell_load(&v_rebuild, "rebuild"), &vec![cell_load(&v_removed, "removed")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("sort_range_path_parts"), v_str("rotate_range_path_parts")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_start, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("開始位置")], &Vec::new()));
        cell_store(&v_end, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("終了位置")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_start, "start"), &v_int(0))), { let v_end = v_end.clone(); let v_start = v_start.clone(); let v_parts = v_parts.clone(); move || py_or(&v_bool(py_compare_op("<", &cell_load(&v_end, "end"), &cell_load(&v_start, "start"))), { let v_end = v_end.clone(); let v_parts = v_parts.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_end, "end"), &py_call(&py_builtin("len"), &vec![cell_load(&v_parts, "parts")], &Vec::new()))) }) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の範囲が範囲外です（0 から ", &py_fstr_value(&py_call(&py_builtin("len"), &vec![cell_load(&v_parts, "parts")], &Vec::new()), 0, ""), " までで、開始位置は終了位置以下です）"]))], &Vec::new()));
        }
        cell_store(&v_changed, py_call(&py_builtin("list"), &vec![cell_load(&v_parts, "parts")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("sort_range_path_parts")))) {
            py_set_item(&cell_load(&v_changed, "changed"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: cell_load(&v_end, "end"), step: v_none() })), &py_call(&py_builtin("sorted"), &vec![py_subscript(&cell_load(&v_parts, "parts"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: cell_load(&v_end, "end"), step: v_none() })))], &Vec::new()));
        } else {
            cell_store(&v_shift, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(3)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("ずらす数")], &Vec::new()));
            cell_store(&v_segment, py_subscript(&cell_load(&v_parts, "parts"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: cell_load(&v_end, "end"), step: v_none() }))));
            if py_truthy(&cell_load(&v_segment, "segment")) {
                cell_store(&v_offset, py_bin_op("%", &cell_load(&v_shift, "shift"), &py_call(&py_builtin("len"), &vec![cell_load(&v_segment, "segment")], &Vec::new())));
                py_set_item(&cell_load(&v_changed, "changed"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: cell_load(&v_end, "end"), step: v_none() })), &py_bin_op("+", &py_subscript(&cell_load(&v_segment, "segment"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_offset, "offset"), stop: v_none(), step: v_none() }))), &py_subscript(&cell_load(&v_segment, "segment"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_offset, "offset"), step: v_none() })))));
            }
        }
        signal_return(py_call(&cell_load(&v_rebuild, "rebuild"), &vec![cell_load(&v_changed, "changed")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("path_parts_between_lengths"), v_str("count_path_parts_between")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_lower, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("下限")], &Vec::new()));
        cell_store(&v_upper, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("上限")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_lower, "lower"), &v_int(0))), { let v_upper = v_upper.clone(); let v_lower = v_lower.clone(); move || v_bool(py_compare_op("<", &cell_load(&v_upper, "upper"), &cell_load(&v_lower, "lower"))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の長さの範囲が範囲外です（下限・上限は 0 以上で、下限は上限以下です）"]))], &Vec::new()));
        }
        cell_store(&v_matched, { let v_parts = v_parts.clone(); let v_lower = v_lower.clone(); let v_upper = v_upper.clone(); {
    let v_part = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t250_iter = py_iterate(&cell_load(&v_parts, "parts"));
    loop {
        let Some(t251_item) = py_iter_next(&t250_iter) else { break; };
        cell_store(&v_part, t251_item);
        if py_truthy(&{
    let t252_cmp = cell_load(&v_lower, "lower");
    let mut t253_cmp_result = true;
    let t254_cmp = if t253_cmp_result { py_call(&py_builtin("len"), &vec![cell_load(&v_part, "part")], &Vec::new()) } else { v_none() };
    if t253_cmp_result && !py_compare_op("<=", &t252_cmp, &t254_cmp) { t253_cmp_result = false; }
    let t255_cmp = if t253_cmp_result { cell_load(&v_upper, "upper") } else { v_none() };
    if t253_cmp_result && !py_compare_op("<=", &t254_cmp, &t255_cmp) { t253_cmp_result = false; }
    v_bool(t253_cmp_result)
}) {
            items.push(cell_load(&v_part, "part"));
        }
    }
    v_list(items)
} });
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("path_parts_between_lengths")))) {
            signal_return(cell_load(&v_matched, "matched"));
        }
        signal_return(py_call(&py_builtin("len"), &vec![cell_load(&v_matched, "matched")], &Vec::new()));
    }
    signal_return(py_call(&py_builtin("len"), &vec![py_call(&py_builtin("set"), &vec![cell_load(&v_parts, "parts")], &Vec::new())], &Vec::new()));
} })
})), ("_file_expansion11", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t256_bound = py_bind("_file_expansion11", &["name", "values", "path", "path_text", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t256_bound[0].clone());
let v_values = cell(t256_bound[1].clone());
let v_path = cell(t256_bound[2].clone());
let v_path_text = cell(t256_bound[3].clone());
let v_line = cell(t256_bound[4].clone());
let v_self = cell(self_value.clone());
let v_entries = cell(v_unbound());
let v_error = cell(v_unbound());
let v_files = cell(v_unbound());
let v_threshold = cell(v_unbound());
py_run_func({ let v_entries = v_entries.clone(); let v_error = v_error.clone(); let v_files = v_files.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_path = v_path.clone(); let v_path_text = v_path_text.clone(); let v_self = v_self.clone(); let v_threshold = v_threshold.clone(); let v_values = v_values.clone(); move || {
    cell_store(&v_threshold, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("大きさ")], &Vec::new()));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_threshold, "threshold"), &v_int(0)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の大きさが範囲外です（0 以上です）"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_path, "path"), "is_dir"), &Vec::new(), &Vec::new())))) {
        if py_truthy(&py_or(&py_call(&py_attr(&cell_load(&v_path, "path"), "is_symlink"), &Vec::new(), &Vec::new()), { let v_path = v_path.clone(); move || py_call(&py_attr(&cell_load(&v_path, "path"), "exists"), &Vec::new(), &Vec::new()) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダではありません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))], &Vec::new()));
        }
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダが見つかりません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))], &Vec::new()));
    }
    let t258_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_entries = v_entries.clone(); let v_path = v_path.clone(); move || {
    cell_store(&v_entries, py_call(&py_builtin("list"), &vec![py_call(&py_attr(&cell_load(&v_path, "path"), "iterdir"), &Vec::new(), &Vec::new())], &Vec::new()));
} }));
    match t258_result {
        Ok(()) => {}
        Err(t259_exc) => {
            let t259_exc = match t259_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t260_matched = false;
            if !t260_matched && py_exc_matches(&t259_exc, &py_builtin("OSError")) {
                t260_matched = true;
                py_current_exc_push(t259_exc.clone());
                cell_store(&v_error, t259_exc.clone());
                let t261_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダの一覧を読めません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                cell_store(&v_error, v_unbound());
                if let Err(payload) = t261_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t260_matched {
                py_raise_value(t259_exc);
            }
        }
    }
    let t263_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_files = v_files.clone(); let v_entries = v_entries.clone(); move || {
    cell_store(&v_files, { let v_entries = v_entries.clone(); {
    let v_entry = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t265_iter = py_iterate(&cell_load(&v_entries, "entries"));
    loop {
        let Some(t266_item) = py_iter_next(&t265_iter) else { break; };
        cell_store(&v_entry, t266_item);
        if py_truthy(&py_and(&py_call(&py_attr(&cell_load(&v_entry, "entry"), "is_file"), &Vec::new(), &Vec::new()), { let v_entry = v_entry.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_entry, "entry"), "is_symlink"), &Vec::new(), &Vec::new()))) })) {
            items.push(v_tuple(vec![cell_load(&v_entry, "entry"), py_attr(&py_call(&py_attr(&cell_load(&v_entry, "entry"), "stat"), &Vec::new(), &Vec::new()), "st_size")]));
        }
    }
    v_list(items)
} });
} }));
    match t263_result {
        Ok(()) => {}
        Err(t264_exc) => {
            let t264_exc = match t264_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t267_matched = false;
            if !t267_matched && py_exc_matches(&t264_exc, &py_builtin("OSError")) {
                t267_matched = true;
                py_current_exc_push(t264_exc.clone());
                cell_store(&v_error, t264_exc.clone());
                let t268_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ファイルの情報を読めません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                cell_store(&v_error, v_unbound());
                if let Err(payload) = t268_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t267_matched {
                py_raise_value(t264_exc);
            }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("list_smaller_files")))) {
        signal_return(py_call(&py_builtin("sorted"), &vec![{ let v_files = v_files.clone(); let v_threshold = v_threshold.clone(); {
    let v_entry = cell(v_unbound());
    let v_size = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_files, "files")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t269_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_entry = v_entry.clone(); let v_size = v_size.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t269_pull = t269_pull.clone(); let v_files = v_files.clone(); let v_threshold = v_threshold.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t270_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t270_item) = t270_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t271_unpack = py_unpack(&t270_item, 2);
                cell_store(&v_entry, t271_unpack[0].clone());
                cell_store(&v_size, t271_unpack[1].clone());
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
} }], &Vec::new()));
    }
    signal_return(py_call(&py_builtin("sum"), &vec![{ let v_files = v_files.clone(); let v_threshold = v_threshold.clone(); {
    let v__entry = cell(v_unbound());
    let v_size = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_files, "files")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t272_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v__entry = v__entry.clone(); let v_size = v_size.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t272_pull = t272_pull.clone(); let v_files = v_files.clone(); let v_threshold = v_threshold.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t273_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t273_item) = t273_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t274_unpack = py_unpack(&t273_item, 2);
                cell_store(&v__entry, t274_unpack[0].clone());
                cell_store(&v_size, t274_unpack[1].clone());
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
} }], &Vec::new()));
} })
})), ("_path_expansion12", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t275_bound = py_bind("_path_expansion12", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t275_bound[0].clone());
let v_values = cell(t275_bound[1].clone());
let v_line = cell(t275_bound[2].clone());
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
py_run_func({ let v_anchor = v_anchor.clone(); let v_base = v_base.clone(); let v_bound = v_bound.clone(); let v_changed = v_changed.clone(); let v_chunks = v_chunks.clone(); let v_count = v_count.clone(); let v_end = v_end.clone(); let v_extra = v_extra.clone(); let v_index = v_index.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_normalized = v_normalized.clone(); let v_normalized_path = v_normalized_path.clone(); let v_order = v_order.clone(); let v_parts = v_parts.clone(); let v_rebuild = v_rebuild.clone(); let v_removed = v_removed.clone(); let v_self = v_self.clone(); let v_shortest = v_shortest.clone(); let v_size = v_size.clone(); let v_sizes = v_sizes.clone(); let v_start = v_start.clone(); let v_target_text = v_target_text.clone(); let v_values = v_values.clone(); move || {
    cell_store(&v_target_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_path"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    cell_store(&v_normalized, py_call(&py_attr(&py_attr(&py_load_global(&g_get("_evaluator_file_expansion.os"), "os"), "path"), "normpath"), &vec![cell_load(&v_target_text, "target_text")], &Vec::new()));
    cell_store(&v_normalized_path, py_call(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &vec![cell_load(&v_normalized, "normalized")], &Vec::new()));
    cell_store(&v_anchor, py_attr(&cell_load(&v_normalized_path, "normalized_path"), "anchor"));
    cell_store(&v_parts, { let v_normalized_path = v_normalized_path.clone(); let v_anchor = v_anchor.clone(); {
    let v_part = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t276_iter = py_iterate(&py_attr(&cell_load(&v_normalized_path, "normalized_path"), "parts"));
    loop {
        let Some(t277_item) = py_iter_next(&t276_iter) else { break; };
        cell_store(&v_part, t277_item);
        if py_truthy(&v_bool((!py_eq(&cell_load(&v_part, "part"), &cell_load(&v_anchor, "anchor"))))) {
            items.push(cell_load(&v_part, "part"));
        }
    }
    v_list(items)
} });
    if py_truthy(&v_bool(py_eq(&cell_load(&v_normalized, "normalized"), &v_str(".")))) {
        cell_store(&v_parts, v_list(vec![]));
    }
    cell_store(&v_rebuild, { let v_anchor = v_anchor.clone(); py_func("rebuild", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t278_bound = py_bind("rebuild", &["new_parts"], vec![], &[], vec![], args, kwargs);
let v_new_parts = cell(t278_bound[0].clone());
py_run_func({ let v_new_parts = v_new_parts.clone(); let v_anchor = v_anchor.clone(); move || {
    if py_truthy(&cell_load(&v_anchor, "anchor")) {
        signal_return(py_call(&py_builtin("str"), &vec![py_call(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &py_arg_list(vec![ArgPart::Arg(cell_load(&v_anchor, "anchor")), ArgPart::Star(cell_load(&v_new_parts, "new_parts"))]), &Vec::new())], &Vec::new()));
    }
    signal_return(py_cond(py_truthy(&cell_load(&v_new_parts, "new_parts")), { let v_new_parts = v_new_parts.clone(); move || py_call(&py_builtin("str"), &vec![py_call(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &py_arg_list(vec![ArgPart::Star(cell_load(&v_new_parts, "new_parts"))]), &Vec::new())], &Vec::new()) }, move || v_str(".")));
} })
}) });
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_third_path_parts"), v_str("middle_third_path_parts"), v_str("last_third_path_parts")]), &cell_load(&v_name, "name")))) {
        let t279_unpack = py_unpack(&py_call(&py_builtin("divmod"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_parts, "parts")], &Vec::new()), v_int(3)], &Vec::new()), 2);
        cell_store(&v_base, t279_unpack[0].clone());
        cell_store(&v_extra, t279_unpack[1].clone());
        cell_store(&v_sizes, { let v_base = v_base.clone(); let v_extra = v_extra.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t280_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(3)], &Vec::new()));
    loop {
        let Some(t281_item) = py_iter_next(&t280_iter) else { break; };
        cell_store(&v_index, t281_item);
        items.push(py_bin_op("+", &cell_load(&v_base, "base"), &py_cond(py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_index, "index"), &cell_load(&v_extra, "extra")))), move || v_int(1), move || v_int(0))));
    }
    v_list(items)
} });
        cell_store(&v_chunks, v_list(vec![]));
        cell_store(&v_start, v_int(0));
        let t282_iter = py_iterate(&cell_load(&v_sizes, "sizes"));
        loop {
            let Some(t284_item) = py_iter_next(&t282_iter) else { break; };
            cell_store(&v_size, t284_item);
            let t285_code = py_run_loop_body({ let v_chunks = v_chunks.clone(); let v_parts = v_parts.clone(); let v_start = v_start.clone(); let v_size = v_size.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_chunks, "chunks"), "append"), &vec![py_subscript(&cell_load(&v_parts, "parts"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_start, "start"), &cell_load(&v_size, "size")), step: v_none() })))], &Vec::new());
    cell_store(&v_start, py_aug_assign("+", &cell_load(&v_start, "start"), &cell_load(&v_size, "size")));
} });
            if t285_code == 1 { break; }
        }
        cell_store(&v_index, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("first_third_path_parts")))), move || v_int(0), { let v_name = v_name.clone(); move || py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("middle_third_path_parts")))), move || v_int(1), move || v_int(2)) }));
        signal_return(py_subscript(&cell_load(&v_chunks, "chunks"), &cell_load(&v_index, "index")));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("drop_shortest_path_parts"), v_str("drop_longest_path_parts"), v_str("keep_shortest_path_parts"), v_str("keep_longest_path_parts")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_count, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("個数")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(0))), { let v_count = v_count.clone(); let v_parts = v_parts.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_count, "count"), &py_call(&py_builtin("len"), &vec![cell_load(&v_parts, "parts")], &Vec::new()))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の個数は 0 から部分の個数（", &py_fstr_value(&py_call(&py_builtin("len"), &vec![cell_load(&v_parts, "parts")], &Vec::new()), 0, ""), " 個）までで書いてください"]))], &Vec::new()));
        }
        cell_store(&v_shortest, v_bool(py_contains(&v_tuple(vec![v_str("drop_shortest_path_parts"), v_str("keep_shortest_path_parts")]), &cell_load(&v_name, "name"))));
        cell_store(&v_order, py_call(&py_builtin("sorted"), &vec![py_call(&py_builtin("range"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_parts, "parts")], &Vec::new())], &Vec::new())], &py_kwargs(vec![(Some("key"), { let v_shortest = v_shortest.clone(); let v_parts = v_parts.clone(); py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t286_bound = py_bind("<lambda>", &["i"], vec![], &[], vec![], args, kwargs);
let v_i = cell(t286_bound[0].clone());
py_run_func({ let v_i = v_i.clone(); let v_shortest = v_shortest.clone(); let v_parts = v_parts.clone(); move || {
    signal_return(v_tuple(vec![py_cond(py_truthy(&cell_load(&v_shortest, "shortest")), { let v_parts = v_parts.clone(); let v_i = v_i.clone(); move || py_call(&py_builtin("len"), &vec![py_subscript(&cell_load(&v_parts, "parts"), &cell_load(&v_i, "i"))], &Vec::new()) }, { let v_parts = v_parts.clone(); let v_i = v_i.clone(); move || py_unary("-", &py_call(&py_builtin("len"), &vec![py_subscript(&cell_load(&v_parts, "parts"), &cell_load(&v_i, "i"))], &Vec::new())) }), cell_load(&v_i, "i")]));
} })
}) })])));
        if py_truthy(&py_call(&py_attr(&cell_load(&v_name, "name"), "startswith"), &vec![v_str("keep_")], &Vec::new())) {
            signal_return(py_call(&cell_load(&v_rebuild, "rebuild"), &vec![{ let v_order = v_order.clone(); let v_count = v_count.clone(); let v_parts = v_parts.clone(); {
    let v_i = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t287_iter = py_iterate(&py_subscript(&cell_load(&v_order, "order"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_count, "count"), step: v_none() }))));
    loop {
        let Some(t288_item) = py_iter_next(&t287_iter) else { break; };
        cell_store(&v_i, t288_item);
        items.push(py_subscript(&cell_load(&v_parts, "parts"), &cell_load(&v_i, "i")));
    }
    v_list(items)
} }], &Vec::new()));
        }
        cell_store(&v_removed, py_call(&py_builtin("set"), &vec![py_subscript(&cell_load(&v_order, "order"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_count, "count"), step: v_none() })))], &Vec::new()));
        signal_return(py_call(&cell_load(&v_rebuild, "rebuild"), &vec![{ let v_parts = v_parts.clone(); let v_removed = v_removed.clone(); {
    let v_i = cell(v_unbound());
    let v_part = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t289_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_parts, "parts")], &Vec::new()));
    loop {
        let Some(t290_item) = py_iter_next(&t289_iter) else { break; };
        let t291_unpack = py_unpack(&t290_item, 2);
        cell_store(&v_i, t291_unpack[0].clone());
        cell_store(&v_part, t291_unpack[1].clone());
        if py_truthy(&v_bool((!py_contains(&cell_load(&v_removed, "removed"), &cell_load(&v_i, "i"))))) {
            items.push(cell_load(&v_part, "part"));
        }
    }
    v_list(items)
} }], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("adjacent_path_part_length_differences")))) {
        signal_return({ let v_parts = v_parts.clone(); {
    let v_i = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t292_iter = py_iterate(&py_call(&py_builtin("range"), &vec![py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_parts, "parts")], &Vec::new()), &v_int(1))], &Vec::new()));
    loop {
        let Some(t293_item) = py_iter_next(&t292_iter) else { break; };
        cell_store(&v_i, t293_item);
        items.push(py_call(&py_builtin("abs"), &vec![py_bin_op("-", &py_call(&py_builtin("len"), &vec![py_subscript(&cell_load(&v_parts, "parts"), &py_bin_op("+", &cell_load(&v_i, "i"), &v_int(1)))], &Vec::new()), &py_call(&py_builtin("len"), &vec![py_subscript(&cell_load(&v_parts, "parts"), &cell_load(&v_i, "i"))], &Vec::new()))], &Vec::new()));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("reverse_sort_range_path_parts")))) {
        cell_store(&v_start, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("開始位置")], &Vec::new()));
        cell_store(&v_end, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("終了位置")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_start, "start"), &v_int(0))), { let v_end = v_end.clone(); let v_start = v_start.clone(); let v_parts = v_parts.clone(); move || py_or(&v_bool(py_compare_op("<", &cell_load(&v_end, "end"), &cell_load(&v_start, "start"))), { let v_end = v_end.clone(); let v_parts = v_parts.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_end, "end"), &py_call(&py_builtin("len"), &vec![cell_load(&v_parts, "parts")], &Vec::new()))) }) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の範囲が範囲外です（0 から ", &py_fstr_value(&py_call(&py_builtin("len"), &vec![cell_load(&v_parts, "parts")], &Vec::new()), 0, ""), " までで、開始位置は終了位置以下です）"]))], &Vec::new()));
        }
        cell_store(&v_changed, py_call(&py_builtin("list"), &vec![cell_load(&v_parts, "parts")], &Vec::new()));
        py_set_item(&cell_load(&v_changed, "changed"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: cell_load(&v_end, "end"), step: v_none() })), &py_call(&py_builtin("sorted"), &vec![py_subscript(&cell_load(&v_parts, "parts"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: cell_load(&v_end, "end"), step: v_none() })))], &py_kwargs(vec![(Some("reverse"), v_bool(true))])));
        signal_return(py_call(&cell_load(&v_rebuild, "rebuild"), &vec![cell_load(&v_changed, "changed")], &Vec::new()));
    }
    cell_store(&v_bound, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("境界")], &Vec::new()));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_bound, "bound"), &v_int(0)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の境界が範囲外です（0 以上です）"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_path_parts_longer_than")))) {
        signal_return(py_call(&py_builtin("sum"), &vec![{ let v_parts = v_parts.clone(); let v_bound = v_bound.clone(); {
    let v_part = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_parts, "parts")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t294_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_part = v_part.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t294_pull = t294_pull.clone(); let v_parts = v_parts.clone(); let v_bound = v_bound.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t295_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t295_item) = t295_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_part, t295_item);
                if !(py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_part, "part")], &Vec::new()), &cell_load(&v_bound, "bound"))))) { continue; }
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
} }], &Vec::new()));
    }
    signal_return(py_call(&py_builtin("sum"), &vec![{ let v_parts = v_parts.clone(); let v_bound = v_bound.clone(); {
    let v_part = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_parts, "parts")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t296_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_part = v_part.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t296_pull = t296_pull.clone(); let v_parts = v_parts.clone(); let v_bound = v_bound.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t297_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t297_item) = t297_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_part, t297_item);
                if !(py_truthy(&v_bool(py_compare_op("<", &py_call(&py_builtin("len"), &vec![cell_load(&v_part, "part")], &Vec::new()), &cell_load(&v_bound, "bound"))))) { continue; }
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
} }], &Vec::new()));
} })
})), ("_file_expansion12", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t298_bound = py_bind("_file_expansion12", &["name", "values", "path", "path_text", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t298_bound[0].clone());
let v_values = cell(t298_bound[1].clone());
let v_path = cell(t298_bound[2].clone());
let v_path_text = cell(t298_bound[3].clone());
let v_line = cell(t298_bound[4].clone());
let v_self = cell(self_value.clone());
let v_entries = cell(v_unbound());
let v_error = cell(v_unbound());
let v_files = cell(v_unbound());
let v_lower = cell(v_unbound());
let v_matched = cell(v_unbound());
let v_upper = cell(v_unbound());
py_run_func({ let v_entries = v_entries.clone(); let v_error = v_error.clone(); let v_files = v_files.clone(); let v_line = v_line.clone(); let v_lower = v_lower.clone(); let v_matched = v_matched.clone(); let v_name = v_name.clone(); let v_path = v_path.clone(); let v_path_text = v_path_text.clone(); let v_self = v_self.clone(); let v_upper = v_upper.clone(); let v_values = v_values.clone(); move || {
    cell_store(&v_lower, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("下限")], &Vec::new()));
    cell_store(&v_upper, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("上限")], &Vec::new()));
    if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_lower, "lower"), &v_int(0))), { let v_upper = v_upper.clone(); let v_lower = v_lower.clone(); move || v_bool(py_compare_op("<", &cell_load(&v_upper, "upper"), &cell_load(&v_lower, "lower"))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の大きさの範囲が範囲外です（下限・上限は 0 以上で、下限は上限以下です）"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_path, "path"), "is_dir"), &Vec::new(), &Vec::new())))) {
        if py_truthy(&py_or(&py_call(&py_attr(&cell_load(&v_path, "path"), "is_symlink"), &Vec::new(), &Vec::new()), { let v_path = v_path.clone(); move || py_call(&py_attr(&cell_load(&v_path, "path"), "exists"), &Vec::new(), &Vec::new()) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダではありません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))], &Vec::new()));
        }
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダが見つかりません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))], &Vec::new()));
    }
    let t300_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_entries = v_entries.clone(); let v_path = v_path.clone(); move || {
    cell_store(&v_entries, py_call(&py_builtin("list"), &vec![py_call(&py_attr(&cell_load(&v_path, "path"), "iterdir"), &Vec::new(), &Vec::new())], &Vec::new()));
} }));
    match t300_result {
        Ok(()) => {}
        Err(t301_exc) => {
            let t301_exc = match t301_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t302_matched = false;
            if !t302_matched && py_exc_matches(&t301_exc, &py_builtin("OSError")) {
                t302_matched = true;
                py_current_exc_push(t301_exc.clone());
                cell_store(&v_error, t301_exc.clone());
                let t303_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダの一覧を読めません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                cell_store(&v_error, v_unbound());
                if let Err(payload) = t303_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t302_matched {
                py_raise_value(t301_exc);
            }
        }
    }
    let t305_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_files = v_files.clone(); let v_entries = v_entries.clone(); move || {
    cell_store(&v_files, { let v_entries = v_entries.clone(); {
    let v_entry = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t307_iter = py_iterate(&cell_load(&v_entries, "entries"));
    loop {
        let Some(t308_item) = py_iter_next(&t307_iter) else { break; };
        cell_store(&v_entry, t308_item);
        if py_truthy(&py_and(&py_call(&py_attr(&cell_load(&v_entry, "entry"), "is_file"), &Vec::new(), &Vec::new()), { let v_entry = v_entry.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_entry, "entry"), "is_symlink"), &Vec::new(), &Vec::new()))) })) {
            items.push(v_tuple(vec![cell_load(&v_entry, "entry"), py_attr(&py_call(&py_attr(&cell_load(&v_entry, "entry"), "stat"), &Vec::new(), &Vec::new()), "st_size")]));
        }
    }
    v_list(items)
} });
} }));
    match t305_result {
        Ok(()) => {}
        Err(t306_exc) => {
            let t306_exc = match t306_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t309_matched = false;
            if !t309_matched && py_exc_matches(&t306_exc, &py_builtin("OSError")) {
                t309_matched = true;
                py_current_exc_push(t306_exc.clone());
                cell_store(&v_error, t306_exc.clone());
                let t310_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ファイルの情報を読めません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                cell_store(&v_error, v_unbound());
                if let Err(payload) = t310_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t309_matched {
                py_raise_value(t306_exc);
            }
        }
    }
    cell_store(&v_matched, { let v_files = v_files.clone(); let v_lower = v_lower.clone(); let v_upper = v_upper.clone(); {
    let v_entry = cell(v_unbound());
    let v_size = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t311_iter = py_iterate(&cell_load(&v_files, "files"));
    loop {
        let Some(t312_item) = py_iter_next(&t311_iter) else { break; };
        let t313_unpack = py_unpack(&t312_item, 2);
        cell_store(&v_entry, t313_unpack[0].clone());
        cell_store(&v_size, t313_unpack[1].clone());
        if py_truthy(&{
    let t314_cmp = cell_load(&v_lower, "lower");
    let mut t315_cmp_result = true;
    let t316_cmp = if t315_cmp_result { cell_load(&v_size, "size") } else { v_none() };
    if t315_cmp_result && !py_compare_op("<=", &t314_cmp, &t316_cmp) { t315_cmp_result = false; }
    let t317_cmp = if t315_cmp_result { cell_load(&v_upper, "upper") } else { v_none() };
    if t315_cmp_result && !py_compare_op("<=", &t316_cmp, &t317_cmp) { t315_cmp_result = false; }
    v_bool(t315_cmp_result)
}) {
            items.push(py_attr(&cell_load(&v_entry, "entry"), "name"));
        }
    }
    v_list(items)
} });
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("list_files_between_sizes")))) {
        signal_return(py_call(&py_builtin("sorted"), &vec![cell_load(&v_matched, "matched")], &Vec::new()));
    }
    signal_return(py_call(&py_builtin("len"), &vec![cell_load(&v_matched, "matched")], &Vec::new()));
} })
})), ("_path_expansion13", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t318_bound = py_bind("_path_expansion13", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t318_bound[0].clone());
let v_values = cell(t318_bound[1].clone());
let v_line = cell(t318_bound[2].clone());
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
py_run_func({ let v_anchor = v_anchor.clone(); let v_base = v_base.clone(); let v_bound = v_bound.clone(); let v_extra = v_extra.clone(); let v_index = v_index.clone(); let v_lengths = v_lengths.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_normalized = v_normalized.clone(); let v_normalized_path = v_normalized_path.clone(); let v_pairs = v_pairs.clone(); let v_parts = v_parts.clone(); let v_self = v_self.clone(); let v_size = v_size.clone(); let v_sizes = v_sizes.clone(); let v_start = v_start.clone(); let v_starts = v_starts.clone(); let v_target_text = v_target_text.clone(); let v_values = v_values.clone(); move || {
    cell_store(&v_target_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_path"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    cell_store(&v_normalized, py_call(&py_attr(&py_attr(&py_load_global(&g_get("_evaluator_file_expansion.os"), "os"), "path"), "normpath"), &vec![cell_load(&v_target_text, "target_text")], &Vec::new()));
    cell_store(&v_normalized_path, py_call(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &vec![cell_load(&v_normalized, "normalized")], &Vec::new()));
    cell_store(&v_anchor, py_attr(&cell_load(&v_normalized_path, "normalized_path"), "anchor"));
    cell_store(&v_parts, { let v_normalized_path = v_normalized_path.clone(); let v_anchor = v_anchor.clone(); {
    let v_part = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t319_iter = py_iterate(&py_attr(&cell_load(&v_normalized_path, "normalized_path"), "parts"));
    loop {
        let Some(t320_item) = py_iter_next(&t319_iter) else { break; };
        cell_store(&v_part, t320_item);
        if py_truthy(&v_bool((!py_eq(&cell_load(&v_part, "part"), &cell_load(&v_anchor, "anchor"))))) {
            items.push(cell_load(&v_part, "part"));
        }
    }
    v_list(items)
} });
    if py_truthy(&v_bool(py_eq(&cell_load(&v_normalized, "normalized"), &v_str(".")))) {
        cell_store(&v_parts, v_list(vec![]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_quarter_path_parts"), v_str("second_quarter_path_parts"), v_str("third_quarter_path_parts"), v_str("fourth_quarter_path_parts")]), &cell_load(&v_name, "name")))) {
        let t321_unpack = py_unpack(&py_call(&py_builtin("divmod"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_parts, "parts")], &Vec::new()), v_int(4)], &Vec::new()), 2);
        cell_store(&v_base, t321_unpack[0].clone());
        cell_store(&v_extra, t321_unpack[1].clone());
        cell_store(&v_sizes, { let v_base = v_base.clone(); let v_extra = v_extra.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t322_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(4)], &Vec::new()));
    loop {
        let Some(t323_item) = py_iter_next(&t322_iter) else { break; };
        cell_store(&v_index, t323_item);
        items.push(py_bin_op("+", &cell_load(&v_base, "base"), &py_cond(py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_index, "index"), &cell_load(&v_extra, "extra")))), move || v_int(1), move || v_int(0))));
    }
    v_list(items)
} });
        cell_store(&v_starts, v_list(vec![v_int(0)]));
        let t324_iter = py_iterate(&py_subscript(&cell_load(&v_sizes, "sizes"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_unary("-", &v_int(1)), step: v_none() }))));
        loop {
            let Some(t326_item) = py_iter_next(&t324_iter) else { break; };
            cell_store(&v_size, t326_item);
            let t327_code = py_run_loop_body({ let v_starts = v_starts.clone(); let v_size = v_size.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_starts, "starts"), "append"), &vec![py_bin_op("+", &py_subscript(&cell_load(&v_starts, "starts"), &py_unary("-", &v_int(1))), &cell_load(&v_size, "size"))], &Vec::new());
} });
            if t327_code == 1 { break; }
        }
        cell_store(&v_index, py_call(&py_attr(&v_tuple(vec![v_str("first_quarter_path_parts"), v_str("second_quarter_path_parts"), v_str("third_quarter_path_parts"), v_str("fourth_quarter_path_parts")]), "index"), &vec![cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_start, py_subscript(&cell_load(&v_starts, "starts"), &cell_load(&v_index, "index")));
        signal_return(py_subscript(&cell_load(&v_parts, "parts"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_start, "start"), &py_subscript(&cell_load(&v_sizes, "sizes"), &cell_load(&v_index, "index"))), step: v_none() }))));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("adjacent_path_part_length_maxima"), v_str("adjacent_path_part_length_minima"), v_str("adjacent_path_part_length_averages")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_lengths, { let v_parts = v_parts.clone(); {
    let v_part = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t328_iter = py_iterate(&cell_load(&v_parts, "parts"));
    loop {
        let Some(t329_item) = py_iter_next(&t328_iter) else { break; };
        cell_store(&v_part, t329_item);
        items.push(py_call(&py_builtin("len"), &vec![cell_load(&v_part, "part")], &Vec::new()));
    }
    v_list(items)
} });
        cell_store(&v_pairs, py_call(&py_builtin("list"), &vec![py_call(&py_builtin("zip"), &vec![cell_load(&v_lengths, "lengths"), py_subscript(&cell_load(&v_lengths, "lengths"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() })))], &py_kwargs(vec![(Some("strict"), v_bool(false))]))], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("adjacent_path_part_length_maxima")))) {
            signal_return({ let v_pairs = v_pairs.clone(); {
    let v_left = cell(v_unbound());
    let v_right = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t330_iter = py_iterate(&cell_load(&v_pairs, "pairs"));
    loop {
        let Some(t331_item) = py_iter_next(&t330_iter) else { break; };
        let t332_unpack = py_unpack(&t331_item, 2);
        cell_store(&v_left, t332_unpack[0].clone());
        cell_store(&v_right, t332_unpack[1].clone());
        items.push(py_call(&py_builtin("max"), &vec![cell_load(&v_left, "left"), cell_load(&v_right, "right")], &Vec::new()));
    }
    v_list(items)
} });
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("adjacent_path_part_length_minima")))) {
            signal_return({ let v_pairs = v_pairs.clone(); {
    let v_left = cell(v_unbound());
    let v_right = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t333_iter = py_iterate(&cell_load(&v_pairs, "pairs"));
    loop {
        let Some(t334_item) = py_iter_next(&t333_iter) else { break; };
        let t335_unpack = py_unpack(&t334_item, 2);
        cell_store(&v_left, t335_unpack[0].clone());
        cell_store(&v_right, t335_unpack[1].clone());
        items.push(py_call(&py_builtin("min"), &vec![cell_load(&v_left, "left"), cell_load(&v_right, "right")], &Vec::new()));
    }
    v_list(items)
} });
        }
        signal_return({ let v_pairs = v_pairs.clone(); let v_self = v_self.clone(); {
    let v_left = cell(v_unbound());
    let v_right = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t336_iter = py_iterate(&cell_load(&v_pairs, "pairs"));
    loop {
        let Some(t337_item) = py_iter_next(&t336_iter) else { break; };
        let t338_unpack = py_unpack(&t337_item, 2);
        cell_store(&v_left, t338_unpack[0].clone());
        cell_store(&v_right, t338_unpack[1].clone());
        items.push(py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![v_list(vec![cell_load(&v_left, "left"), cell_load(&v_right, "right")])], &Vec::new()), &v_int(2)));
    }
    v_list(items)
} });
    }
    cell_store(&v_bound, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("境界")], &Vec::new()));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_bound, "bound"), &v_int(0)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の境界が範囲外です（0 以上です）"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_path_parts_at_least_length")))) {
        signal_return(py_call(&py_builtin("sum"), &vec![{ let v_parts = v_parts.clone(); let v_bound = v_bound.clone(); {
    let v_part = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_parts, "parts")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t339_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_part = v_part.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t339_pull = t339_pull.clone(); let v_parts = v_parts.clone(); let v_bound = v_bound.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t340_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t340_item) = t340_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_part, t340_item);
                if !(py_truthy(&v_bool(py_compare_op(">=", &py_call(&py_builtin("len"), &vec![cell_load(&v_part, "part")], &Vec::new()), &cell_load(&v_bound, "bound"))))) { continue; }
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
} }], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_path_parts_at_most_length")))) {
        signal_return(py_call(&py_builtin("sum"), &vec![{ let v_parts = v_parts.clone(); let v_bound = v_bound.clone(); {
    let v_part = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_parts, "parts")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t341_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_part = v_part.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t341_pull = t341_pull.clone(); let v_parts = v_parts.clone(); let v_bound = v_bound.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t342_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t342_item) = t342_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_part, t342_item);
                if !(py_truthy(&v_bool(py_compare_op("<=", &py_call(&py_builtin("len"), &vec![cell_load(&v_part, "part")], &Vec::new()), &cell_load(&v_bound, "bound"))))) { continue; }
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
} }], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("path_parts_longer_than")))) {
        signal_return({ let v_parts = v_parts.clone(); let v_bound = v_bound.clone(); {
    let v_part = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t343_iter = py_iterate(&cell_load(&v_parts, "parts"));
    loop {
        let Some(t344_item) = py_iter_next(&t343_iter) else { break; };
        cell_store(&v_part, t344_item);
        if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_part, "part")], &Vec::new()), &cell_load(&v_bound, "bound")))) {
            items.push(cell_load(&v_part, "part"));
        }
    }
    v_list(items)
} });
    }
    signal_return({ let v_parts = v_parts.clone(); let v_bound = v_bound.clone(); {
    let v_part = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t345_iter = py_iterate(&cell_load(&v_parts, "parts"));
    loop {
        let Some(t346_item) = py_iter_next(&t345_iter) else { break; };
        cell_store(&v_part, t346_item);
        if py_truthy(&v_bool(py_compare_op("<", &py_call(&py_builtin("len"), &vec![cell_load(&v_part, "part")], &Vec::new()), &cell_load(&v_bound, "bound")))) {
            items.push(cell_load(&v_part, "part"));
        }
    }
    v_list(items)
} });
} })
})), ("_file_expansion13", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t347_bound = py_bind("_file_expansion13", &["name", "values", "path", "path_text", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t347_bound[0].clone());
let v_values = cell(t347_bound[1].clone());
let v_path = cell(t347_bound[2].clone());
let v_path_text = cell(t347_bound[3].clone());
let v_line = cell(t347_bound[4].clone());
let v_self = cell(self_value.clone());
let v_bound = cell(v_unbound());
let v_entries = cell(v_unbound());
let v_error = cell(v_unbound());
let v_files = cell(v_unbound());
let v_matched = cell(v_unbound());
py_run_func({ let v_bound = v_bound.clone(); let v_entries = v_entries.clone(); let v_error = v_error.clone(); let v_files = v_files.clone(); let v_line = v_line.clone(); let v_matched = v_matched.clone(); let v_name = v_name.clone(); let v_path = v_path.clone(); let v_path_text = v_path_text.clone(); let v_self = v_self.clone(); let v_values = v_values.clone(); move || {
    cell_store(&v_bound, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("境界")], &Vec::new()));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_bound, "bound"), &v_int(0)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の境界が範囲外です（0 以上です）"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_path, "path"), "is_dir"), &Vec::new(), &Vec::new())))) {
        if py_truthy(&py_or(&py_call(&py_attr(&cell_load(&v_path, "path"), "is_symlink"), &Vec::new(), &Vec::new()), { let v_path = v_path.clone(); move || py_call(&py_attr(&cell_load(&v_path, "path"), "exists"), &Vec::new(), &Vec::new()) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダではありません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))], &Vec::new()));
        }
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダが見つかりません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))], &Vec::new()));
    }
    let t349_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_entries = v_entries.clone(); let v_path = v_path.clone(); move || {
    cell_store(&v_entries, py_call(&py_builtin("list"), &vec![py_call(&py_attr(&cell_load(&v_path, "path"), "iterdir"), &Vec::new(), &Vec::new())], &Vec::new()));
} }));
    match t349_result {
        Ok(()) => {}
        Err(t350_exc) => {
            let t350_exc = match t350_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t351_matched = false;
            if !t351_matched && py_exc_matches(&t350_exc, &py_builtin("OSError")) {
                t351_matched = true;
                py_current_exc_push(t350_exc.clone());
                cell_store(&v_error, t350_exc.clone());
                let t352_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダの一覧を読めません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                cell_store(&v_error, v_unbound());
                if let Err(payload) = t352_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t351_matched {
                py_raise_value(t350_exc);
            }
        }
    }
    let t354_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_files = v_files.clone(); let v_entries = v_entries.clone(); move || {
    cell_store(&v_files, { let v_entries = v_entries.clone(); {
    let v_entry = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t356_iter = py_iterate(&cell_load(&v_entries, "entries"));
    loop {
        let Some(t357_item) = py_iter_next(&t356_iter) else { break; };
        cell_store(&v_entry, t357_item);
        if py_truthy(&py_and(&py_call(&py_attr(&cell_load(&v_entry, "entry"), "is_file"), &Vec::new(), &Vec::new()), { let v_entry = v_entry.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_entry, "entry"), "is_symlink"), &Vec::new(), &Vec::new()))) })) {
            items.push(v_tuple(vec![cell_load(&v_entry, "entry"), py_attr(&py_call(&py_attr(&cell_load(&v_entry, "entry"), "stat"), &Vec::new(), &Vec::new()), "st_size")]));
        }
    }
    v_list(items)
} });
} }));
    match t354_result {
        Ok(()) => {}
        Err(t355_exc) => {
            let t355_exc = match t355_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t358_matched = false;
            if !t358_matched && py_exc_matches(&t355_exc, &py_builtin("OSError")) {
                t358_matched = true;
                py_current_exc_push(t355_exc.clone());
                cell_store(&v_error, t355_exc.clone());
                let t359_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ファイルの情報を読めません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                cell_store(&v_error, v_unbound());
                if let Err(payload) = t359_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t358_matched {
                py_raise_value(t355_exc);
            }
        }
    }
    cell_store(&v_matched, { let v_files = v_files.clone(); let v_bound = v_bound.clone(); {
    let v_entry = cell(v_unbound());
    let v_size = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t360_iter = py_iterate(&cell_load(&v_files, "files"));
    loop {
        let Some(t361_item) = py_iter_next(&t360_iter) else { break; };
        let t362_unpack = py_unpack(&t361_item, 2);
        cell_store(&v_entry, t362_unpack[0].clone());
        cell_store(&v_size, t362_unpack[1].clone());
        if py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_size, "size"), &cell_load(&v_bound, "bound")))) {
            items.push(py_attr(&cell_load(&v_entry, "entry"), "name"));
        }
    }
    v_list(items)
} });
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("list_files_at_least_size")))) {
        signal_return(py_call(&py_builtin("sorted"), &vec![cell_load(&v_matched, "matched")], &Vec::new()));
    }
    signal_return(py_call(&py_builtin("len"), &vec![cell_load(&v_matched, "matched")], &Vec::new()));
} })
})), ("_path_expansion14", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t363_bound = py_bind("_path_expansion14", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t363_bound[0].clone());
let v_values = cell(t363_bound[1].clone());
let v_line = cell(t363_bound[2].clone());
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
py_run_func({ let v_anchor = v_anchor.clone(); let v_base = v_base.clone(); let v_bound = v_bound.clone(); let v_extra = v_extra.clone(); let v_fifths = v_fifths.clone(); let v_index = v_index.clone(); let v_lengths = v_lengths.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_normalized = v_normalized.clone(); let v_normalized_path = v_normalized_path.clone(); let v_parts = v_parts.clone(); let v_self = v_self.clone(); let v_size = v_size.clone(); let v_sizes = v_sizes.clone(); let v_start = v_start.clone(); let v_starts = v_starts.clone(); let v_target_text = v_target_text.clone(); let v_values = v_values.clone(); move || {
    cell_store(&v_target_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_path"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    cell_store(&v_normalized, py_call(&py_attr(&py_attr(&py_load_global(&g_get("_evaluator_file_expansion.os"), "os"), "path"), "normpath"), &vec![cell_load(&v_target_text, "target_text")], &Vec::new()));
    cell_store(&v_normalized_path, py_call(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &vec![cell_load(&v_normalized, "normalized")], &Vec::new()));
    cell_store(&v_anchor, py_attr(&cell_load(&v_normalized_path, "normalized_path"), "anchor"));
    cell_store(&v_parts, { let v_normalized_path = v_normalized_path.clone(); let v_anchor = v_anchor.clone(); {
    let v_part = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t364_iter = py_iterate(&py_attr(&cell_load(&v_normalized_path, "normalized_path"), "parts"));
    loop {
        let Some(t365_item) = py_iter_next(&t364_iter) else { break; };
        cell_store(&v_part, t365_item);
        if py_truthy(&v_bool((!py_eq(&cell_load(&v_part, "part"), &cell_load(&v_anchor, "anchor"))))) {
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
        let t366_unpack = py_unpack(&py_call(&py_builtin("divmod"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_parts, "parts")], &Vec::new()), v_int(5)], &Vec::new()), 2);
        cell_store(&v_base, t366_unpack[0].clone());
        cell_store(&v_extra, t366_unpack[1].clone());
        cell_store(&v_sizes, { let v_base = v_base.clone(); let v_extra = v_extra.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t367_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(5)], &Vec::new()));
    loop {
        let Some(t368_item) = py_iter_next(&t367_iter) else { break; };
        cell_store(&v_index, t368_item);
        items.push(py_bin_op("+", &cell_load(&v_base, "base"), &py_cond(py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_index, "index"), &cell_load(&v_extra, "extra")))), move || v_int(1), move || v_int(0))));
    }
    v_list(items)
} });
        cell_store(&v_starts, v_list(vec![v_int(0)]));
        let t369_iter = py_iterate(&py_subscript(&cell_load(&v_sizes, "sizes"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_unary("-", &v_int(1)), step: v_none() }))));
        loop {
            let Some(t371_item) = py_iter_next(&t369_iter) else { break; };
            cell_store(&v_size, t371_item);
            let t372_code = py_run_loop_body({ let v_starts = v_starts.clone(); let v_size = v_size.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_starts, "starts"), "append"), &vec![py_bin_op("+", &py_subscript(&cell_load(&v_starts, "starts"), &py_unary("-", &v_int(1))), &cell_load(&v_size, "size"))], &Vec::new());
} });
            if t372_code == 1 { break; }
        }
        cell_store(&v_index, py_call(&py_attr(&cell_load(&v_fifths, "fifths"), "index"), &vec![cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_start, py_subscript(&cell_load(&v_starts, "starts"), &cell_load(&v_index, "index")));
        signal_return(py_subscript(&cell_load(&v_parts, "parts"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_start, "start"), &py_subscript(&cell_load(&v_sizes, "sizes"), &cell_load(&v_index, "index"))), step: v_none() }))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("adjacent_path_part_length_sums")))) {
        cell_store(&v_lengths, { let v_parts = v_parts.clone(); {
    let v_part = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t373_iter = py_iterate(&cell_load(&v_parts, "parts"));
    loop {
        let Some(t374_item) = py_iter_next(&t373_iter) else { break; };
        cell_store(&v_part, t374_item);
        items.push(py_call(&py_builtin("len"), &vec![cell_load(&v_part, "part")], &Vec::new()));
    }
    v_list(items)
} });
        signal_return({ let v_lengths = v_lengths.clone(); {
    let v_left = cell(v_unbound());
    let v_right = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t375_iter = py_iterate(&py_call(&py_builtin("zip"), &vec![cell_load(&v_lengths, "lengths"), py_subscript(&cell_load(&v_lengths, "lengths"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() })))], &py_kwargs(vec![(Some("strict"), v_bool(false))])));
    loop {
        let Some(t376_item) = py_iter_next(&t375_iter) else { break; };
        let t377_unpack = py_unpack(&t376_item, 2);
        cell_store(&v_left, t377_unpack[0].clone());
        cell_store(&v_right, t377_unpack[1].clone());
        items.push(py_bin_op("+", &cell_load(&v_left, "left"), &cell_load(&v_right, "right")));
    }
    v_list(items)
} });
    }
    cell_store(&v_bound, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("境界")], &Vec::new()));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_bound, "bound"), &v_int(0)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の境界が範囲外です（0 以上です）"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("path_parts_at_least_length")))) {
        signal_return({ let v_parts = v_parts.clone(); let v_bound = v_bound.clone(); {
    let v_part = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t378_iter = py_iterate(&cell_load(&v_parts, "parts"));
    loop {
        let Some(t379_item) = py_iter_next(&t378_iter) else { break; };
        cell_store(&v_part, t379_item);
        if py_truthy(&v_bool(py_compare_op(">=", &py_call(&py_builtin("len"), &vec![cell_load(&v_part, "part")], &Vec::new()), &cell_load(&v_bound, "bound")))) {
            items.push(cell_load(&v_part, "part"));
        }
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("path_parts_at_most_length")))) {
        signal_return({ let v_parts = v_parts.clone(); let v_bound = v_bound.clone(); {
    let v_part = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t380_iter = py_iterate(&cell_load(&v_parts, "parts"));
    loop {
        let Some(t381_item) = py_iter_next(&t380_iter) else { break; };
        cell_store(&v_part, t381_item);
        if py_truthy(&v_bool(py_compare_op("<=", &py_call(&py_builtin("len"), &vec![cell_load(&v_part, "part")], &Vec::new()), &cell_load(&v_bound, "bound")))) {
            items.push(cell_load(&v_part, "part"));
        }
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("path_parts_exactly_length")))) {
        signal_return({ let v_parts = v_parts.clone(); let v_bound = v_bound.clone(); {
    let v_part = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t382_iter = py_iterate(&cell_load(&v_parts, "parts"));
    loop {
        let Some(t383_item) = py_iter_next(&t382_iter) else { break; };
        cell_store(&v_part, t383_item);
        if py_truthy(&v_bool(py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_part, "part")], &Vec::new()), &cell_load(&v_bound, "bound")))) {
            items.push(cell_load(&v_part, "part"));
        }
    }
    v_list(items)
} });
    }
    signal_return(py_call(&py_builtin("sum"), &vec![{ let v_parts = v_parts.clone(); let v_bound = v_bound.clone(); {
    let v_part = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_parts, "parts")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t384_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_part = v_part.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t384_pull = t384_pull.clone(); let v_parts = v_parts.clone(); let v_bound = v_bound.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t385_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t385_item) = t385_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_part, t385_item);
                if !(py_truthy(&v_bool(py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_part, "part")], &Vec::new()), &cell_load(&v_bound, "bound"))))) { continue; }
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
} }], &Vec::new()));
} })
})), ("_file_expansion14", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t386_bound = py_bind("_file_expansion14", &["name", "values", "path", "path_text", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t386_bound[0].clone());
let v_values = cell(t386_bound[1].clone());
let v_path = cell(t386_bound[2].clone());
let v_path_text = cell(t386_bound[3].clone());
let v_line = cell(t386_bound[4].clone());
let v_self = cell(self_value.clone());
let v_bound = cell(v_unbound());
let v_entries = cell(v_unbound());
let v_error = cell(v_unbound());
let v_files = cell(v_unbound());
let v_matched = cell(v_unbound());
py_run_func({ let v_bound = v_bound.clone(); let v_entries = v_entries.clone(); let v_error = v_error.clone(); let v_files = v_files.clone(); let v_line = v_line.clone(); let v_matched = v_matched.clone(); let v_name = v_name.clone(); let v_path = v_path.clone(); let v_path_text = v_path_text.clone(); let v_self = v_self.clone(); let v_values = v_values.clone(); move || {
    cell_store(&v_bound, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("境界")], &Vec::new()));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_bound, "bound"), &v_int(0)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の境界が範囲外です（0 以上です）"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_path, "path"), "is_dir"), &Vec::new(), &Vec::new())))) {
        if py_truthy(&py_or(&py_call(&py_attr(&cell_load(&v_path, "path"), "is_symlink"), &Vec::new(), &Vec::new()), { let v_path = v_path.clone(); move || py_call(&py_attr(&cell_load(&v_path, "path"), "exists"), &Vec::new(), &Vec::new()) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダではありません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))], &Vec::new()));
        }
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダが見つかりません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))], &Vec::new()));
    }
    let t388_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_entries = v_entries.clone(); let v_path = v_path.clone(); move || {
    cell_store(&v_entries, py_call(&py_builtin("list"), &vec![py_call(&py_attr(&cell_load(&v_path, "path"), "iterdir"), &Vec::new(), &Vec::new())], &Vec::new()));
} }));
    match t388_result {
        Ok(()) => {}
        Err(t389_exc) => {
            let t389_exc = match t389_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t390_matched = false;
            if !t390_matched && py_exc_matches(&t389_exc, &py_builtin("OSError")) {
                t390_matched = true;
                py_current_exc_push(t389_exc.clone());
                cell_store(&v_error, t389_exc.clone());
                let t391_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダの一覧を読めません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                cell_store(&v_error, v_unbound());
                if let Err(payload) = t391_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t390_matched {
                py_raise_value(t389_exc);
            }
        }
    }
    let t393_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_files = v_files.clone(); let v_entries = v_entries.clone(); move || {
    cell_store(&v_files, { let v_entries = v_entries.clone(); {
    let v_entry = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t395_iter = py_iterate(&cell_load(&v_entries, "entries"));
    loop {
        let Some(t396_item) = py_iter_next(&t395_iter) else { break; };
        cell_store(&v_entry, t396_item);
        if py_truthy(&py_and(&py_call(&py_attr(&cell_load(&v_entry, "entry"), "is_file"), &Vec::new(), &Vec::new()), { let v_entry = v_entry.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_entry, "entry"), "is_symlink"), &Vec::new(), &Vec::new()))) })) {
            items.push(v_tuple(vec![cell_load(&v_entry, "entry"), py_attr(&py_call(&py_attr(&cell_load(&v_entry, "entry"), "stat"), &Vec::new(), &Vec::new()), "st_size")]));
        }
    }
    v_list(items)
} });
} }));
    match t393_result {
        Ok(()) => {}
        Err(t394_exc) => {
            let t394_exc = match t394_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t397_matched = false;
            if !t397_matched && py_exc_matches(&t394_exc, &py_builtin("OSError")) {
                t397_matched = true;
                py_current_exc_push(t394_exc.clone());
                cell_store(&v_error, t394_exc.clone());
                let t398_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ファイルの情報を読めません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                cell_store(&v_error, v_unbound());
                if let Err(payload) = t398_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t397_matched {
                py_raise_value(t394_exc);
            }
        }
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("list_files_at_most_size"), v_str("count_files_at_most_size")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_matched, { let v_files = v_files.clone(); let v_bound = v_bound.clone(); {
    let v_entry = cell(v_unbound());
    let v_size = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t399_iter = py_iterate(&cell_load(&v_files, "files"));
    loop {
        let Some(t400_item) = py_iter_next(&t399_iter) else { break; };
        let t401_unpack = py_unpack(&t400_item, 2);
        cell_store(&v_entry, t401_unpack[0].clone());
        cell_store(&v_size, t401_unpack[1].clone());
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
    let t402_iter = py_iterate(&cell_load(&v_files, "files"));
    loop {
        let Some(t403_item) = py_iter_next(&t402_iter) else { break; };
        let t404_unpack = py_unpack(&t403_item, 2);
        cell_store(&v_entry, t404_unpack[0].clone());
        cell_store(&v_size, t404_unpack[1].clone());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_size, "size"), &cell_load(&v_bound, "bound")))) {
            items.push(py_attr(&cell_load(&v_entry, "entry"), "name"));
        }
    }
    v_list(items)
} });
    }
    if py_truthy(&py_call(&py_attr(&cell_load(&v_name, "name"), "startswith"), &vec![v_str("list_")], &Vec::new())) {
        signal_return(py_call(&py_builtin("sorted"), &vec![cell_load(&v_matched, "matched")], &Vec::new()));
    }
    signal_return(py_call(&py_builtin("len"), &vec![cell_load(&v_matched, "matched")], &Vec::new()));
} })
})), ("_path_expansion15", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t405_bound = py_bind("_path_expansion15", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t405_bound[0].clone());
let v_values = cell(t405_bound[1].clone());
let v_line = cell(t405_bound[2].clone());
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
py_run_func({ let v_anchor = v_anchor.clone(); let v_base = v_base.clone(); let v_bound = v_bound.clone(); let v_extra = v_extra.clone(); let v_index = v_index.clone(); let v_lengths = v_lengths.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_normalized = v_normalized.clone(); let v_normalized_path = v_normalized_path.clone(); let v_parts = v_parts.clone(); let v_self = v_self.clone(); let v_sixths = v_sixths.clone(); let v_size = v_size.clone(); let v_sizes = v_sizes.clone(); let v_start = v_start.clone(); let v_starts = v_starts.clone(); let v_target_text = v_target_text.clone(); let v_values = v_values.clone(); move || {
    cell_store(&v_target_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_path"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    cell_store(&v_normalized, py_call(&py_attr(&py_attr(&py_load_global(&g_get("_evaluator_file_expansion.os"), "os"), "path"), "normpath"), &vec![cell_load(&v_target_text, "target_text")], &Vec::new()));
    cell_store(&v_normalized_path, py_call(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &vec![cell_load(&v_normalized, "normalized")], &Vec::new()));
    cell_store(&v_anchor, py_attr(&cell_load(&v_normalized_path, "normalized_path"), "anchor"));
    cell_store(&v_parts, { let v_normalized_path = v_normalized_path.clone(); let v_anchor = v_anchor.clone(); {
    let v_part = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t406_iter = py_iterate(&py_attr(&cell_load(&v_normalized_path, "normalized_path"), "parts"));
    loop {
        let Some(t407_item) = py_iter_next(&t406_iter) else { break; };
        cell_store(&v_part, t407_item);
        if py_truthy(&v_bool((!py_eq(&cell_load(&v_part, "part"), &cell_load(&v_anchor, "anchor"))))) {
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
        let t408_unpack = py_unpack(&py_call(&py_builtin("divmod"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_parts, "parts")], &Vec::new()), v_int(6)], &Vec::new()), 2);
        cell_store(&v_base, t408_unpack[0].clone());
        cell_store(&v_extra, t408_unpack[1].clone());
        cell_store(&v_sizes, { let v_base = v_base.clone(); let v_extra = v_extra.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t409_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(6)], &Vec::new()));
    loop {
        let Some(t410_item) = py_iter_next(&t409_iter) else { break; };
        cell_store(&v_index, t410_item);
        items.push(py_bin_op("+", &cell_load(&v_base, "base"), &py_cond(py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_index, "index"), &cell_load(&v_extra, "extra")))), move || v_int(1), move || v_int(0))));
    }
    v_list(items)
} });
        cell_store(&v_starts, v_list(vec![v_int(0)]));
        let t411_iter = py_iterate(&py_subscript(&cell_load(&v_sizes, "sizes"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_unary("-", &v_int(1)), step: v_none() }))));
        loop {
            let Some(t413_item) = py_iter_next(&t411_iter) else { break; };
            cell_store(&v_size, t413_item);
            let t414_code = py_run_loop_body({ let v_starts = v_starts.clone(); let v_size = v_size.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_starts, "starts"), "append"), &vec![py_bin_op("+", &py_subscript(&cell_load(&v_starts, "starts"), &py_unary("-", &v_int(1))), &cell_load(&v_size, "size"))], &Vec::new());
} });
            if t414_code == 1 { break; }
        }
        cell_store(&v_index, py_call(&py_attr(&cell_load(&v_sixths, "sixths"), "index"), &vec![cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_start, py_subscript(&cell_load(&v_starts, "starts"), &cell_load(&v_index, "index")));
        signal_return(py_subscript(&cell_load(&v_parts, "parts"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_start, "start"), &py_subscript(&cell_load(&v_sizes, "sizes"), &cell_load(&v_index, "index"))), step: v_none() }))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("adjacent_path_part_length_products")))) {
        cell_store(&v_lengths, { let v_parts = v_parts.clone(); {
    let v_part = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t415_iter = py_iterate(&cell_load(&v_parts, "parts"));
    loop {
        let Some(t416_item) = py_iter_next(&t415_iter) else { break; };
        cell_store(&v_part, t416_item);
        items.push(py_call(&py_builtin("len"), &vec![cell_load(&v_part, "part")], &Vec::new()));
    }
    v_list(items)
} });
        signal_return({ let v_lengths = v_lengths.clone(); {
    let v_left = cell(v_unbound());
    let v_right = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t417_iter = py_iterate(&py_call(&py_builtin("zip"), &vec![cell_load(&v_lengths, "lengths"), py_subscript(&cell_load(&v_lengths, "lengths"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() })))], &py_kwargs(vec![(Some("strict"), v_bool(false))])));
    loop {
        let Some(t418_item) = py_iter_next(&t417_iter) else { break; };
        let t419_unpack = py_unpack(&t418_item, 2);
        cell_store(&v_left, t419_unpack[0].clone());
        cell_store(&v_right, t419_unpack[1].clone());
        items.push(py_bin_op("*", &cell_load(&v_left, "left"), &cell_load(&v_right, "right")));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("shortest_path_part_length"), v_str("longest_path_part_length")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_parts, "parts")))) {
            signal_return(v_int(0));
        }
        cell_store(&v_lengths, { let v_parts = v_parts.clone(); {
    let v_part = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t420_iter = py_iterate(&cell_load(&v_parts, "parts"));
    loop {
        let Some(t421_item) = py_iter_next(&t420_iter) else { break; };
        cell_store(&v_part, t421_item);
        items.push(py_call(&py_builtin("len"), &vec![cell_load(&v_part, "part")], &Vec::new()));
    }
    v_list(items)
} });
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("shortest_path_part_length")))) {
            signal_return(py_call(&py_builtin("min"), &vec![cell_load(&v_lengths, "lengths")], &Vec::new()));
        }
        signal_return(py_call(&py_builtin("max"), &vec![cell_load(&v_lengths, "lengths")], &Vec::new()));
    }
    cell_store(&v_bound, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("境界")], &Vec::new()));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_bound, "bound"), &v_int(0)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の境界が範囲外です（0 以上です）"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("path_parts_not_exactly_length")))) {
        signal_return({ let v_parts = v_parts.clone(); let v_bound = v_bound.clone(); {
    let v_part = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t422_iter = py_iterate(&cell_load(&v_parts, "parts"));
    loop {
        let Some(t423_item) = py_iter_next(&t422_iter) else { break; };
        cell_store(&v_part, t423_item);
        if py_truthy(&v_bool((!py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_part, "part")], &Vec::new()), &cell_load(&v_bound, "bound"))))) {
            items.push(cell_load(&v_part, "part"));
        }
    }
    v_list(items)
} });
    }
    signal_return(py_call(&py_builtin("sum"), &vec![{ let v_parts = v_parts.clone(); let v_bound = v_bound.clone(); {
    let v_part = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_parts, "parts")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t424_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_part = v_part.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t424_pull = t424_pull.clone(); let v_parts = v_parts.clone(); let v_bound = v_bound.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t425_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t425_item) = t425_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_part, t425_item);
                if !(py_truthy(&v_bool((!py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_part, "part")], &Vec::new()), &cell_load(&v_bound, "bound")))))) { continue; }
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
} }], &Vec::new()));
} })
})), ("_file_expansion15", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t426_bound = py_bind("_file_expansion15", &["name", "values", "path", "path_text", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t426_bound[0].clone());
let v_values = cell(t426_bound[1].clone());
let v_path = cell(t426_bound[2].clone());
let v_path_text = cell(t426_bound[3].clone());
let v_line = cell(t426_bound[4].clone());
let v_self = cell(self_value.clone());
let v_bound = cell(v_unbound());
let v_entries = cell(v_unbound());
let v_error = cell(v_unbound());
let v_files = cell(v_unbound());
let v_matched = cell(v_unbound());
py_run_func({ let v_bound = v_bound.clone(); let v_entries = v_entries.clone(); let v_error = v_error.clone(); let v_files = v_files.clone(); let v_line = v_line.clone(); let v_matched = v_matched.clone(); let v_name = v_name.clone(); let v_path = v_path.clone(); let v_path_text = v_path_text.clone(); let v_self = v_self.clone(); let v_values = v_values.clone(); move || {
    cell_store(&v_bound, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("境界")], &Vec::new()));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_bound, "bound"), &v_int(0)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の境界が範囲外です（0 以上です）"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_path, "path"), "is_dir"), &Vec::new(), &Vec::new())))) {
        if py_truthy(&py_or(&py_call(&py_attr(&cell_load(&v_path, "path"), "is_symlink"), &Vec::new(), &Vec::new()), { let v_path = v_path.clone(); move || py_call(&py_attr(&cell_load(&v_path, "path"), "exists"), &Vec::new(), &Vec::new()) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダではありません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))], &Vec::new()));
        }
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダが見つかりません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))], &Vec::new()));
    }
    let t428_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_entries = v_entries.clone(); let v_path = v_path.clone(); move || {
    cell_store(&v_entries, py_call(&py_builtin("list"), &vec![py_call(&py_attr(&cell_load(&v_path, "path"), "iterdir"), &Vec::new(), &Vec::new())], &Vec::new()));
} }));
    match t428_result {
        Ok(()) => {}
        Err(t429_exc) => {
            let t429_exc = match t429_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t430_matched = false;
            if !t430_matched && py_exc_matches(&t429_exc, &py_builtin("OSError")) {
                t430_matched = true;
                py_current_exc_push(t429_exc.clone());
                cell_store(&v_error, t429_exc.clone());
                let t431_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": フォルダの一覧を読めません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                cell_store(&v_error, v_unbound());
                if let Err(payload) = t431_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t430_matched {
                py_raise_value(t429_exc);
            }
        }
    }
    let t433_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_files = v_files.clone(); let v_entries = v_entries.clone(); move || {
    cell_store(&v_files, { let v_entries = v_entries.clone(); {
    let v_entry = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t435_iter = py_iterate(&cell_load(&v_entries, "entries"));
    loop {
        let Some(t436_item) = py_iter_next(&t435_iter) else { break; };
        cell_store(&v_entry, t436_item);
        if py_truthy(&py_and(&py_call(&py_attr(&cell_load(&v_entry, "entry"), "is_file"), &Vec::new(), &Vec::new()), { let v_entry = v_entry.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_entry, "entry"), "is_symlink"), &Vec::new(), &Vec::new()))) })) {
            items.push(v_tuple(vec![cell_load(&v_entry, "entry"), py_attr(&py_call(&py_attr(&cell_load(&v_entry, "entry"), "stat"), &Vec::new(), &Vec::new()), "st_size")]));
        }
    }
    v_list(items)
} });
} }));
    match t433_result {
        Ok(()) => {}
        Err(t434_exc) => {
            let t434_exc = match t434_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t437_matched = false;
            if !t437_matched && py_exc_matches(&t434_exc, &py_builtin("OSError")) {
                t437_matched = true;
                py_current_exc_push(t434_exc.clone());
                cell_store(&v_error, t434_exc.clone());
                let t438_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_path_text = v_path_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ファイルの情報を読めません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                cell_store(&v_error, v_unbound());
                if let Err(payload) = t438_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t437_matched {
                py_raise_value(t434_exc);
            }
        }
    }
    cell_store(&v_matched, { let v_files = v_files.clone(); let v_bound = v_bound.clone(); {
    let v_entry = cell(v_unbound());
    let v_size = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t439_iter = py_iterate(&cell_load(&v_files, "files"));
    loop {
        let Some(t440_item) = py_iter_next(&t439_iter) else { break; };
        let t441_unpack = py_unpack(&t440_item, 2);
        cell_store(&v_entry, t441_unpack[0].clone());
        cell_store(&v_size, t441_unpack[1].clone());
        if py_truthy(&v_bool((!py_eq(&cell_load(&v_size, "size"), &cell_load(&v_bound, "bound"))))) {
            items.push(py_attr(&cell_load(&v_entry, "entry"), "name"));
        }
    }
    v_list(items)
} });
    if py_truthy(&py_call(&py_attr(&cell_load(&v_name, "name"), "startswith"), &vec![v_str("list_")], &Vec::new())) {
        signal_return(py_call(&py_builtin("sorted"), &vec![cell_load(&v_matched, "matched")], &Vec::new()));
    }
    signal_return(py_call(&py_builtin("len"), &vec![cell_load(&v_matched, "matched")], &Vec::new()));
} })
})), ("_move_or_copy", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t442_bound = py_bind("_move_or_copy", &["name", "values", "path", "path_text", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t442_bound[0].clone());
let v_values = cell(t442_bound[1].clone());
let v_path = cell(t442_bound[2].clone());
let v_path_text = cell(t442_bound[3].clone());
let v_line = cell(t442_bound[4].clone());
let v_self = cell(self_value.clone());
let v_action = cell(v_unbound());
let v_chunk = cell(v_unbound());
let v_dest = cell(v_unbound());
let v_dest_text = cell(v_unbound());
let v_error = cell(v_unbound());
let v_source = cell(v_unbound());
let v_target = cell(v_unbound());
py_run_func({ let v_action = v_action.clone(); let v_chunk = v_chunk.clone(); let v_dest = v_dest.clone(); let v_dest_text = v_dest_text.clone(); let v_error = v_error.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_path = v_path.clone(); let v_path_text = v_path_text.clone(); let v_self = v_self.clone(); let v_source = v_source.clone(); let v_target = v_target.clone(); let v_values = v_values.clone(); move || {
    cell_store(&v_action, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("rename_file")))), move || v_str("名前を変更できません"), move || v_str("複写できません")));
    cell_store(&v_dest_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_path"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    cell_store(&v_dest, py_call(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &vec![cell_load(&v_dest_text, "dest_text")], &Vec::new()));
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_require_file"), &vec![cell_load(&v_path, "path"), cell_load(&v_path_text, "path_text"), cell_load(&v_line, "line"), cell_load(&v_action, "action")], &py_kwargs(vec![(Some("follow_symlink"), v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("copy_file"))))]));
    if py_truthy(&py_or(&py_call(&py_attr(&cell_load(&v_dest, "dest"), "is_symlink"), &Vec::new(), &Vec::new()), { let v_dest = v_dest.clone(); move || py_call(&py_attr(&cell_load(&v_dest, "dest"), "exists"), &Vec::new(), &Vec::new()) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ファイル", &py_fstr_value(&cell_load(&v_action, "action"), 0, ""), "（移動先にすでにあります）: ", &py_fstr_value(&cell_load(&v_dest_text, "dest_text"), 0, "")]))], &Vec::new()));
    }
    let t444_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_name = v_name.clone(); let v_self = v_self.clone(); let v_path = v_path.clone(); let v_dest = v_dest.clone(); let v_source = v_source.clone(); let v_target = v_target.clone(); let v_chunk = v_chunk.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("rename_file")))) {
        let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_rename_no_overwrite"), &vec![cell_load(&v_path, "path"), cell_load(&v_dest, "dest")], &Vec::new());
    } else {
        let t447_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_path = v_path.clone(); let v_source = v_source.clone(); let v_dest = v_dest.clone(); let v_target = v_target.clone(); let v_chunk = v_chunk.clone(); move || {
    let t449_mgr = py_call(&py_attr(&cell_load(&v_path, "path"), "open"), &vec![v_str("rb")], &Vec::new());
    let t450_entered = py_with_enter(&t449_mgr);
    cell_store(&v_source, t450_entered);
    let t451_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_dest = v_dest.clone(); let v_target = v_target.clone(); let v_chunk = v_chunk.clone(); let v_source = v_source.clone(); move || {
    let t452_mgr = py_call(&py_attr(&cell_load(&v_dest, "dest"), "open"), &vec![v_str("xb")], &Vec::new());
    let t453_entered = py_with_enter(&t452_mgr);
    cell_store(&v_target, t453_entered);
    let t454_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_chunk = v_chunk.clone(); let v_source = v_source.clone(); let v_target = v_target.clone(); move || {
    while py_truthy(&{
    let t456_walrus = py_call(&py_attr(&cell_load(&v_source, "source"), "read"), &vec![py_bin_op("*", &v_int(1024), &v_int(1024))], &Vec::new());
    cell_store(&v_chunk, t456_walrus.clone());
    t456_walrus
}) {
        let t457_code = py_run_loop_body({ let v_target = v_target.clone(); let v_chunk = v_chunk.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_target, "target"), "write"), &vec![cell_load(&v_chunk, "chunk")], &Vec::new());
} });
        if t457_code == 1 { break; }
    }
} }));
    match t454_result {
        Ok(()) => { py_with_exit(&t452_mgr, None); }
        Err(t458_payload) => {
            match t458_payload.downcast::<Value>() {
                Ok(boxed) => {
                    if !py_with_exit(&t452_mgr, Some(&*boxed)) {
                        py_raise_value(*boxed);
                    }
                }
                Err(payload) => {
                    py_with_exit(&t452_mgr, None);
                    std::panic::resume_unwind(payload);
                }
            }
        }
    }
} }));
    match t451_result {
        Ok(()) => { py_with_exit(&t449_mgr, None); }
        Err(t459_payload) => {
            match t459_payload.downcast::<Value>() {
                Ok(boxed) => {
                    if !py_with_exit(&t449_mgr, Some(&*boxed)) {
                        py_raise_value(*boxed);
                    }
                }
                Err(payload) => {
                    py_with_exit(&t449_mgr, None);
                    std::panic::resume_unwind(payload);
                }
            }
        }
    }
} }));
        match t447_result {
            Ok(()) => {}
            Err(t448_exc) => {
                let t448_exc = match t448_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t460_matched = false;
                if !t460_matched && py_exc_matches(&t448_exc, &py_builtin("OSError")) {
                    t460_matched = true;
                    py_current_exc_push(t448_exc.clone());
                    let t461_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_dest = v_dest.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_dest, "dest"), "unlink"), &Vec::new(), &py_kwargs(vec![(Some("missing_ok"), v_bool(true))]));
    py_reraise();
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t461_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t460_matched {
                    py_raise_value(t448_exc);
                }
            }
        }
    }
} }));
    match t444_result {
        Ok(()) => {}
        Err(t445_exc) => {
            let t445_exc = match t445_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t462_matched = false;
            if !t462_matched && py_exc_matches(&t445_exc, &py_builtin("OSError")) {
                t462_matched = true;
                py_current_exc_push(t445_exc.clone());
                cell_store(&v_error, t445_exc.clone());
                let t463_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_self = v_self.clone(); let v_action = v_action.clone(); let v_dest_text = v_dest_text.clone(); let v_error = v_error.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&py_call(&py_attr(&cell_load(&v_self, "self"), "_file_error"), &vec![cell_load(&v_action, "action"), cell_load(&v_dest_text, "dest_text"), cell_load(&v_error, "error")], &Vec::new()), 0, "")]))], &Vec::new()));
} }));
                py_current_exc_pop();
                cell_store(&v_error, v_unbound());
                if let Err(payload) = t463_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t462_matched {
                py_raise_value(t445_exc);
            }
        }
    }
    signal_return(cell_load(&v_dest_text, "dest_text"));
} })
})), ("_rename_no_overwrite", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t464_bound = py_bind("_rename_no_overwrite", &["path", "dest"], vec![], &[], vec![], args, kwargs);
let v_path = cell(t464_bound[0].clone());
let v_dest = cell(t464_bound[1].clone());
py_run_func({ let v_dest = v_dest.clone(); let v_path = v_path.clone(); move || {
    let t466_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_path = v_path.clone(); let v_dest = v_dest.clone(); move || {
    let _ = py_call(&py_attr(&py_load_global(&g_get("_evaluator_file_expansion.os"), "os"), "link"), &vec![cell_load(&v_path, "path"), cell_load(&v_dest, "dest")], &py_kwargs(vec![(Some("follow_symlinks"), v_bool(false))]));
} }));
    match t466_result {
        Ok(()) => {}
        Err(t467_exc) => {
            let t467_exc = match t467_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t468_matched = false;
            if !t468_matched && py_exc_matches(&t467_exc, &py_builtin("FileExistsError")) {
                t468_matched = true;
                py_current_exc_push(t467_exc.clone());
                let t469_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
    py_reraise();
}));
                py_current_exc_pop();
                if let Err(payload) = t469_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t468_matched && py_exc_matches(&t467_exc, &v_tuple(vec![py_builtin("OSError"), py_builtin("NotImplementedError")])) {
                t468_matched = true;
                py_current_exc_push(t467_exc.clone());
                let t479_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_dest = v_dest.clone(); let v_path = v_path.clone(); move || {
    let t470_mgr = py_call(&py_attr(&cell_load(&v_dest, "dest"), "open"), &vec![v_str("xb")], &Vec::new());
    let t471_entered = py_with_enter(&t470_mgr);
    let t472_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(move || {
    let _ = ();
}));
    match t472_result {
        Ok(()) => { py_with_exit(&t470_mgr, None); }
        Err(t473_payload) => {
            match t473_payload.downcast::<Value>() {
                Ok(boxed) => {
                    if !py_with_exit(&t470_mgr, Some(&*boxed)) {
                        py_raise_value(*boxed);
                    }
                }
                Err(payload) => {
                    py_with_exit(&t470_mgr, None);
                    std::panic::resume_unwind(payload);
                }
            }
        }
    }
    let t475_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_path = v_path.clone(); let v_dest = v_dest.clone(); move || {
    let _ = py_call(&py_attr(&py_load_global(&g_get("_evaluator_file_expansion.os"), "os"), "replace"), &vec![cell_load(&v_path, "path"), cell_load(&v_dest, "dest")], &Vec::new());
} }));
    match t475_result {
        Ok(()) => {}
        Err(t476_exc) => {
            let t476_exc = match t476_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t477_matched = false;
            if !t477_matched && py_exc_matches(&t476_exc, &py_builtin("OSError")) {
                t477_matched = true;
                py_current_exc_push(t476_exc.clone());
                let t478_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_dest = v_dest.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_dest, "dest"), "unlink"), &Vec::new(), &py_kwargs(vec![(Some("missing_ok"), v_bool(true))]));
    py_reraise();
} }));
                py_current_exc_pop();
                if let Err(payload) = t478_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t477_matched {
                py_raise_value(t476_exc);
            }
        }
    }
    signal_return(v_none());
} }));
                py_current_exc_pop();
                if let Err(payload) = t479_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t468_matched {
                py_raise_value(t467_exc);
            }
        }
    }
    let t481_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_path = v_path.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_path, "path"), "unlink"), &Vec::new(), &Vec::new());
} }));
    match t481_result {
        Ok(()) => {}
        Err(t482_exc) => {
            let t482_exc = match t482_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t483_matched = false;
            if !t483_matched && py_exc_matches(&t482_exc, &py_builtin("OSError")) {
                t483_matched = true;
                py_current_exc_push(t482_exc.clone());
                let t484_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_dest = v_dest.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_dest, "dest"), "unlink"), &Vec::new(), &py_kwargs(vec![(Some("missing_ok"), v_bool(true))]));
    py_reraise();
} }));
                py_current_exc_pop();
                if let Err(payload) = t484_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t483_matched {
                py_raise_value(t482_exc);
            }
        }
    }
} })
})), ("_require_file", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t485_bound = py_bind("_require_file", &["path", "path_text", "line", "action"], vec![], &["follow_symlink"], vec![v_bool(false)], args, kwargs);
let v_path = cell(t485_bound[0].clone());
let v_path_text = cell(t485_bound[1].clone());
let v_line = cell(t485_bound[2].clone());
let v_action = cell(t485_bound[3].clone());
let v_follow_symlink = cell(t485_bound[4].clone());
py_run_func({ let v_action = v_action.clone(); let v_follow_symlink = v_follow_symlink.clone(); let v_line = v_line.clone(); let v_path = v_path.clone(); let v_path_text = v_path_text.clone(); move || {
    if py_truthy(&cell_load(&v_follow_symlink, "follow_symlink")) {
        if py_truthy(&py_call(&py_attr(&cell_load(&v_path, "path"), "is_file"), &Vec::new(), &Vec::new())) {
            signal_return(v_none());
        }
    } else {
        if py_truthy(&py_or(&py_call(&py_attr(&cell_load(&v_path, "path"), "is_symlink"), &Vec::new(), &Vec::new()), { let v_path = v_path.clone(); move || py_call(&py_attr(&cell_load(&v_path, "path"), "is_file"), &Vec::new(), &Vec::new()) })) {
            signal_return(v_none());
        }
    }
    if py_truthy(&py_call(&py_attr(&cell_load(&v_path, "path"), "is_dir"), &Vec::new(), &Vec::new())) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ファイル", &py_fstr_value(&cell_load(&v_action, "action"), 0, ""), "（フォルダです）: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))], &Vec::new()));
    }
    if py_truthy(&py_call(&py_attr(&cell_load(&v_path, "path"), "exists"), &Vec::new(), &Vec::new())) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ファイル", &py_fstr_value(&cell_load(&v_action, "action"), 0, ""), "（ファイルではありません）: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))], &Vec::new()));
    }
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ファイルが見つかりません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")]))], &Vec::new()));
} })
})), ("_folder_error", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t486_bound = py_bind("_folder_error", &["path_text", "error"], vec![], &[], vec![], args, kwargs);
let v_path_text = cell(t486_bound[0].clone());
let v_error = cell(t486_bound[1].clone());
py_run_func({ let v_error = v_error.clone(); let v_path_text = v_path_text.clone(); move || {
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_error, "error"), py_builtin("FileNotFoundError")], &Vec::new())) {
        signal_return(v_string(py_fstr(&["フォルダを作れません（親フォルダがありません）: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")])));
    }
    if py_truthy(&py_or(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_error, "error"), py_builtin("NotADirectoryError")], &Vec::new()), { let v_path_text = v_path_text.clone(); move || py_call(&py_builtin("any"), &vec![{ let v_path_text = v_path_text.clone(); {
    let v_parent = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_attr(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &vec![cell_load(&v_path_text, "path_text")], &Vec::new()), "parents")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t487_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_parent = v_parent.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t487_pull = t487_pull.clone(); let v_path_text = v_path_text.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t488_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t488_item) = t488_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_parent, t488_item);
                return Some(py_call(&py_attr(&cell_load(&v_parent, "parent"), "is_file"), &Vec::new(), &Vec::new()));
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
} }], &Vec::new()) })) {
        signal_return(v_string(py_fstr(&["フォルダを作れません（途中のフォルダがありません）: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")])));
    }
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_error, "error"), py_builtin("PermissionError")], &Vec::new())) {
        signal_return(v_string(py_fstr(&["フォルダを作れません（権限がありません）: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")])));
    }
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_error, "error"), py_builtin("FileExistsError")], &Vec::new())) {
        signal_return(v_string(py_fstr(&["フォルダを作れません（すでにあります）: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")])));
    }
    signal_return(v_string(py_fstr(&["フォルダを作れません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"])));
} })
})), ("_require_path", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t489_bound = py_bind("_require_path", &["value", "line", "name"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t489_bound[0].clone());
let v_line = cell(t489_bound[1].clone());
let v_name = cell(t489_bound[2].clone());
py_run_func({ let v_line = v_line.clone(); let v_name = v_name.clone(); let v_value = v_value.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("str")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のパスは文字列で書いてください"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_value, "value"), "strip"), &Vec::new(), &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のパスは空にできません"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&cell_load(&v_value, "value"), &v_str("\u{0}")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のパスに使えない文字が含まれています"]))], &Vec::new()));
    }
    signal_return(cell_load(&v_value, "value"));
} })
})), ("_file_error", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t490_bound = py_bind("_file_error", &["action", "path_text", "error"], vec![], &[], vec![], args, kwargs);
let v_action = cell(t490_bound[0].clone());
let v_path_text = cell(t490_bound[1].clone());
let v_error = cell(t490_bound[2].clone());
py_run_func({ let v_action = v_action.clone(); let v_error = v_error.clone(); let v_path_text = v_path_text.clone(); move || {
    if py_truthy(&py_or(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_error, "error"), py_builtin("IsADirectoryError")], &Vec::new()), { let v_path_text = v_path_text.clone(); move || py_call(&py_attr(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &vec![cell_load(&v_path_text, "path_text")], &Vec::new()), "is_dir"), &Vec::new(), &Vec::new()) })) {
        signal_return(v_string(py_fstr(&["ファイル", &py_fstr_value(&cell_load(&v_action, "action"), 0, ""), "（ディレクトリです）: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")])));
    }
    if py_truthy(&py_or(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_error, "error"), py_builtin("NotADirectoryError")], &Vec::new()), { let v_path_text = v_path_text.clone(); move || py_call(&py_builtin("any"), &vec![{ let v_path_text = v_path_text.clone(); {
    let v_parent = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_attr(&py_call(&py_load_global(&g_get("_evaluator_file_expansion.Path"), "Path"), &vec![cell_load(&v_path_text, "path_text")], &Vec::new()), "parents")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t491_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_parent = v_parent.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t491_pull = t491_pull.clone(); let v_path_text = v_path_text.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t492_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t492_item) = t492_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_parent, t492_item);
                return Some(py_call(&py_attr(&cell_load(&v_parent, "parent"), "is_file"), &Vec::new(), &Vec::new()));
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
} }], &Vec::new()) })) {
        signal_return(v_string(py_fstr(&["ファイル", &py_fstr_value(&cell_load(&v_action, "action"), 0, ""), "（途中のフォルダがありません）: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")])));
    }
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_error, "error"), py_builtin("FileNotFoundError")], &Vec::new())) {
        signal_return(v_string(py_fstr(&["ファイルが見つかりません: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")])));
    }
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_error, "error"), py_builtin("PermissionError")], &Vec::new())) {
        signal_return(v_string(py_fstr(&["ファイル", &py_fstr_value(&cell_load(&v_action, "action"), 0, ""), "（権限がありません）: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")])));
    }
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_error, "error"), py_builtin("FileExistsError")], &Vec::new())) {
        signal_return(v_string(py_fstr(&["ファイル", &py_fstr_value(&cell_load(&v_action, "action"), 0, ""), "（移動先にすでにあります）: ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, "")])));
    }
    signal_return(v_string(py_fstr(&["ファイル", &py_fstr_value(&cell_load(&v_action, "action"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_path_text, "path_text"), 0, ""), " (", &py_fstr_value(&cell_load(&v_error, "error"), 0, ""), ")"])));
} })
}))], t1_class_vars.clone());
    g_set("_evaluator_file_expansion._FileExpansionMixin", t493_class);
}
