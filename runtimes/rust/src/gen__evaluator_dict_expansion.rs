// 📌 生成コード: src/asl/_evaluator_dict_expansion.py から gen.py で変換（手編集しない）
#![allow(unused_variables, unused_mut, dead_code, clippy::type_complexity, clippy::never_loop, clippy::needless_return)]
use crate::*;

pub fn asl_init__evaluator_dict_expansion() {
    g_set("_evaluator_dict_expansion.math", py_module_of("math"));
    g_set("_evaluator_dict_expansion.ROUND_HALF_UP", py_attr(&py_module_of("decimal"), "ROUND_HALF_UP"));
    g_set("_evaluator_dict_expansion.Decimal", py_attr(&py_module_of("decimal"), "Decimal"));
    g_set("_evaluator_dict_expansion.localcontext", py_attr(&py_module_of("decimal"), "localcontext"));
    g_set("_evaluator_dict_expansion.AslRuntimeError", py_load_global(&g_get("_evaluator_common.AslRuntimeError"), "AslRuntimeError"));
    g_set("_evaluator_dict_expansion._is_number", py_load_global(&g_get("_evaluator_common._is_number"), "_is_number"));
    g_set("_evaluator_dict_expansion._suggestion", py_load_global(&g_get("suggestions.suggestion"), "suggestion"));
    let t1_class_vars: std::rc::Rc<std::cell::RefCell<std::collections::HashMap<String, Value>>> = std::rc::Rc::new(std::cell::RefCell::new(std::collections::HashMap::new()));
    let t276_class = py_make_class("_DictExpansionMixin", vec![], vec![("_dict_expansion8_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t2_bound = py_bind("_dict_expansion8_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t2_bound[0].clone());
let v_values = cell(t2_bound[1].clone());
let v_line = cell(t2_bound[2].clone());
let v_self = cell(self_value.clone());
let v_counts = cell(v_unbound());
let v_descending = cell(v_unbound());
let v_key = cell(v_unbound());
let v_labels = cell(v_unbound());
let v_largest = cell(v_unbound());
let v_new_key = cell(v_unbound());
let v_numbers = cell(v_unbound());
let v_old_key = cell(v_unbound());
let v_ordered = cell(v_unbound());
let v_pattern = cell(v_unbound());
let v_result = cell(v_unbound());
let v_target = cell(v_unbound());
let v_total = cell(v_unbound());
let v_type_name = cell(v_unbound());
let v_value = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_target, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_dict", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("keys_starting_with"), v_str("keys_ending_with"), v_str("keys_containing")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_pattern, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
    cell_store(&v_labels, py_dict_literal(vec![(Some(v_str("keys_starting_with")), v_str("接頭辞")), (Some(v_str("keys_ending_with")), v_str("接尾辞")), (Some(v_str("keys_containing")), v_str("部分"))]));
    if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_pattern, "pattern"), py_builtin("str")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の", &py_fstr_value(&py_subscript(&cell_load(&v_labels, "labels"), &cell_load(&v_name, "name")), 0, ""), "は文字列で書いてください"]))]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("keys_starting_with")))) {
        return { let v_target = v_target.clone(); let v_pattern = v_pattern.clone(); {
    let v_key = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t3_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t4_item) = py_iter_next(&t3_iter) else { break; };
        cell_store(&v_key, t4_item);
        if py_truthy(&py_call_method_no_kw(&cell_load(&v_key, "key"), "startswith", &[cell_load(&v_pattern, "pattern")])) {
            items.push(cell_load(&v_key, "key"));
        }
    }
    v_list(items)
} };
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("keys_ending_with")))) {
        return { let v_target = v_target.clone(); let v_pattern = v_pattern.clone(); {
    let v_key = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t5_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t6_item) = py_iter_next(&t5_iter) else { break; };
        cell_store(&v_key, t6_item);
        if py_truthy(&py_call_method_no_kw(&cell_load(&v_key, "key"), "endswith", &[cell_load(&v_pattern, "pattern")])) {
            items.push(cell_load(&v_key, "key"));
        }
    }
    v_list(items)
} };
    }
    return { let v_target = v_target.clone(); let v_pattern = v_pattern.clone(); {
    let v_key = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t7_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t8_item) = py_iter_next(&t7_iter) else { break; };
        cell_store(&v_key, t8_item);
        if py_truthy(&v_bool(py_contains(&cell_load(&v_key, "key"), &cell_load(&v_pattern, "pattern")))) {
            items.push(cell_load(&v_key, "key"));
        }
    }
    v_list(items)
} };
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("rename_key")))) {
    cell_store(&v_old_key, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_key", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    cell_store(&v_new_key, py_subscript(&cell_load(&v_values, "values"), &v_int(2)));
    if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_new_key, "new_key"), py_builtin("str")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": rename_key の新しい名前は文字列で書いてください"]))]));
    }
    if py_truthy(&v_bool(!py_contains(&cell_load(&v_target, "target"), &cell_load(&v_old_key, "old_key")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": キー '", &py_fstr_value(&cell_load(&v_old_key, "old_key"), 0, ""), "' は辞書にありません"]))]));
    }
    if py_truthy(&py_and(&v_bool(!py_eq(&cell_load(&v_new_key, "new_key"), &cell_load(&v_old_key, "old_key"))), { let v_new_key = v_new_key.clone(); let v_target = v_target.clone(); move || v_bool(py_contains(&cell_load(&v_target, "target"), &cell_load(&v_new_key, "new_key"))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": rename_key の新しいキー '", &py_fstr_value(&cell_load(&v_new_key, "new_key"), 0, ""), "' が重なっています"]))]));
    }
    return { let v_target = v_target.clone(); let v_old_key = v_old_key.clone(); let v_new_key = v_new_key.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let result = v_dict();
    let t9_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_target, "target"), "items", &[]));
    loop {
        let Some(t10_item) = py_iter_next(&t9_iter) else { break; };
        let t11_unpack = py_unpack(&t10_item, 2);
        cell_store(&v_key, t11_unpack[0].clone());
        cell_store(&v_value, t11_unpack[1].clone());
        py_dict_set(&result, &py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_key, "key"), &cell_load(&v_old_key, "old_key")))), { let v_new_key = v_new_key.clone(); move || cell_load(&v_new_key, "new_key") }, { let v_key = v_key.clone(); move || cell_load(&v_key, "key") }), &cell_load(&v_value, "value"));
    }
    result
} };
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("put_if_absent")))) {
    cell_store(&v_key, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_key", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    cell_store(&v_result, py_call_no_kw(&py_builtin("dict"), &[cell_load(&v_target, "target")]));
    if py_truthy(&v_bool(!py_contains(&cell_load(&v_result, "result"), &cell_load(&v_key, "key")))) {
        py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"), &py_subscript(&cell_load(&v_values, "values"), &v_int(2)));
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("replace_dict_value")))) {
    return { let v_target = v_target.clone(); let v_self = v_self.clone(); let v_values = v_values.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let result = v_dict();
    let t12_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_target, "target"), "items", &[]));
    loop {
        let Some(t13_item) = py_iter_next(&t12_iter) else { break; };
        let t14_unpack = py_unpack(&t13_item, 2);
        cell_store(&v_key, t14_unpack[0].clone());
        cell_store(&v_value, t14_unpack[1].clone());
        py_dict_set(&result, &cell_load(&v_key, "key"), &py_cond(py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_equal", &[cell_load(&v_value, "value"), py_subscript(&cell_load(&v_values, "values"), &v_int(1)), py_call_no_kw(&py_builtin("set"), &[])])), { let v_values = v_values.clone(); move || py_subscript(&cell_load(&v_values, "values"), &v_int(2)) }, { let v_value = v_value.clone(); move || cell_load(&v_value, "value") }));
    }
    result
} };
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("drop_type")))) {
    cell_store(&v_type_name, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
    if py_truthy(&v_bool(!py_contains(&v_tuple(vec![v_str("数値"), v_str("文字列"), v_str("真偽値"), v_str("リスト"), v_str("辞書")]), &cell_load(&v_type_name, "type_name")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": drop_type の型は \"数値\" / \"文字列\" / \"真偽値\" / \"リスト\" / \"辞書\" のどれかで書いてください"]))]));
    }
    return { let v_target = v_target.clone(); let v_self = v_self.clone(); let v_type_name = v_type_name.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let result = v_dict();
    let t15_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_target, "target"), "items", &[]));
    loop {
        let Some(t16_item) = py_iter_next(&t15_iter) else { break; };
        let t17_unpack = py_unpack(&t16_item, 2);
        cell_store(&v_key, t17_unpack[0].clone());
        cell_store(&v_value, t17_unpack[1].clone());
        if py_truthy(&v_bool(!py_eq(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_type_builtin", &[v_str("type_of"), cell_load(&v_value, "value")]), &cell_load(&v_type_name, "type_name")))) {
            py_dict_set(&result, &cell_load(&v_key, "key"), &cell_load(&v_value, "value"));
        }
    }
    result
} };
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("sort_dict_by_value_length")))) {
    cell_store(&v_descending, py_call_method_no_kw(&cell_load(&v_self, "self"), "_sort_descending", &[cell_load(&v_values, "values"), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    let t18_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_target, "target"), "items", &[]));
    loop {
        let Some(t20_item) = py_iter_next(&t18_iter) else { break; };
        let t21_unpack = py_unpack(&t20_item, 2);
        cell_store(&v_key, t21_unpack[0].clone());
        cell_store(&v_value, t21_unpack[1].clone());
        if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), v_tuple(vec![py_builtin("str"), py_builtin("list"), py_builtin("dict")])])))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": sort_dict_by_value_length のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の値は文字列・リスト・辞書で書いてください"]))]));
        }
    }
    cell_store(&v_ordered, py_call(&py_builtin("sorted"), &[py_call_method_no_kw(&cell_load(&v_target, "target"), "items", &[])], &py_kwargs(vec![(Some("key"), py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t22_bound = py_bind("<lambda>", &["item"], vec![], &[], vec![], args, kwargs);
let v_item = cell(t22_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
return py_call_no_kw(&py_builtin("len"), &[py_subscript(&cell_load(&v_item, "item"), &v_int(1))]);
})), (Some("reverse"), cell_load(&v_descending, "descending"))])));
    return py_call_no_kw(&py_builtin("dict"), &[cell_load(&v_ordered, "ordered")]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("key_length_counts")))) {
    cell_store(&v_counts, py_dict_literal(vec![]));
    let t23_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t25_item) = py_iter_next(&t23_iter) else { break; };
        cell_store(&v_key, t25_item);
        py_set_item(&cell_load(&v_counts, "counts"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_key, "key")]), &py_bin_op("+", &py_call_method_no_kw(&cell_load(&v_counts, "counts"), "get", &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_key, "key")]), v_int(0)]), &v_int(1)));
    }
    return { let v_counts = v_counts.clone(); {
    let v_length = cell(v_unbound());
    let result = v_dict();
    let t26_iter = py_iterate(&py_call_no_kw(&py_builtin("sorted"), &[cell_load(&v_counts, "counts")]));
    loop {
        let Some(t27_item) = py_iter_next(&t26_iter) else { break; };
        cell_store(&v_length, t27_item);
        py_dict_set(&result, &py_call_no_kw(&py_builtin("str"), &[cell_load(&v_length, "length")]), &py_subscript(&cell_load(&v_counts, "counts"), &cell_load(&v_length, "length")));
    }
    result
} };
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("longest_key"), v_str("shortest_key")]), &cell_load(&v_name, "name")))) {
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_target, "target")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 空の辞書の", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), "は取り出せません"]))]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("longest_key")))) {
        return py_call(&py_builtin("max"), &[cell_load(&v_target, "target")], &py_kwargs(vec![(Some("key"), py_builtin("len"))]));
    }
    return py_call(&py_builtin("min"), &[cell_load(&v_target, "target")], &py_kwargs(vec![(Some("key"), py_builtin("len"))]));
}
cell_store(&v_numbers, py_call_method_no_kw(&cell_load(&v_self, "self"), "_numeric_dict_values", &[cell_load(&v_target, "target"), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("sum_squares_values")))) {
    if py_truthy(&py_call_no_kw(&py_builtin("all"), &[{ let v_numbers = v_numbers.clone(); {
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_method_no_kw(&cell_load(&v_numbers, "numbers"), "values", &[])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t28_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t28_pull = t28_pull.clone(); let v_numbers = v_numbers.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t29_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t29_item) = t29_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_value, t29_item);
                return Some(py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("int")]));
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
} }])) {
        return py_call_no_kw(&py_builtin("sum"), &[{ let v_numbers = v_numbers.clone(); {
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_method_no_kw(&cell_load(&v_numbers, "numbers"), "values", &[])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t30_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t30_pull = t30_pull.clone(); let v_numbers = v_numbers.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t31_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t31_item) = t31_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_value, t31_item);
                return Some(py_bin_op("*", &cell_load(&v_value, "value"), &cell_load(&v_value, "value")));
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
    let t33_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_total = v_total.clone(); let v_numbers = v_numbers.clone(); move || {
    cell_store(&v_total, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.math"), "math"), "fsum", &[{ let v_numbers = v_numbers.clone(); {
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_method_no_kw(&cell_load(&v_numbers, "numbers"), "values", &[])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t35_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t35_pull = t35_pull.clone(); let v_numbers = v_numbers.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t36_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t36_item) = t36_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_value, t36_item);
                return Some(py_bin_op("*", &cell_load(&v_value, "value"), &cell_load(&v_value, "value")));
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
} }));
    match t33_result {
        Ok(()) => {}
        Err(t34_exc) => {
            let t34_exc = match t34_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t37_matched = false;
            if !t37_matched && py_exc_matches(&t34_exc, &py_builtin("OverflowError")) {
                t37_matched = true;
                py_current_exc_push(t34_exc.clone());
                let t38_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_total = v_total.clone(); move || {
    cell_store(&v_total, py_attr(&py_load_global(&g_get("_evaluator_dict_expansion.math"), "math"), "inf"));
} }));
                py_current_exc_pop();
                if let Err(payload) = t38_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t37_matched {
                py_raise_value(t34_exc);
            }
        }
    }
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.math"), "math"), "isfinite", &[cell_load(&v_total, "total")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": sum_squares_values の結果が大きすぎます"]))]));
    }
    return cell_load(&v_total, "total");
}
if py_truthy(&v_bool(!py_truthy(&cell_load(&v_numbers, "numbers")))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 空の辞書の", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), "は求められません"]))]));
}
cell_store(&v_largest, py_call_no_kw(&py_builtin("max"), &[{ let v_numbers = v_numbers.clone(); {
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_method_no_kw(&cell_load(&v_numbers, "numbers"), "values", &[])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t39_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t39_pull = t39_pull.clone(); let v_numbers = v_numbers.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t40_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t40_item) = t40_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_value, t40_item);
                return Some(py_call_no_kw(&py_builtin("abs"), &[cell_load(&v_value, "value")]));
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
if py_truthy(&v_bool(py_eq(&cell_load(&v_largest, "largest"), &v_int(0)))) {
    return v_float(0.0);
}
let t42_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_result = v_result.clone(); let v_largest = v_largest.clone(); let v_numbers = v_numbers.clone(); move || {
    cell_store(&v_result, py_bin_op("*", &cell_load(&v_largest, "largest"), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.math"), "math"), "sqrt", &[py_bin_op("/", &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.math"), "math"), "fsum", &[{ let v_numbers = v_numbers.clone(); let v_largest = v_largest.clone(); {
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_method_no_kw(&cell_load(&v_numbers, "numbers"), "values", &[])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t44_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t44_pull = t44_pull.clone(); let v_numbers = v_numbers.clone(); let v_largest = v_largest.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t45_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t45_item) = t45_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_value, t45_item);
                return Some(py_bin_op("**", &py_bin_op("/", &cell_load(&v_value, "value"), &cell_load(&v_largest, "largest")), &v_int(2)));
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
} }]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_numbers, "numbers")]))])));
} }));
match t42_result {
    Ok(()) => {}
    Err(t43_exc) => {
        let t43_exc = match t43_exc.downcast::<Value>() {
            Ok(boxed) => *boxed,
            Err(payload) => std::panic::resume_unwind(payload),
        };
        let mut t46_matched = false;
        if !t46_matched && py_exc_matches(&t43_exc, &py_builtin("OverflowError")) {
            t46_matched = true;
            py_current_exc_push(t43_exc.clone());
            let t47_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_result = v_result.clone(); move || {
    cell_store(&v_result, py_attr(&py_load_global(&g_get("_evaluator_dict_expansion.math"), "math"), "inf"));
} }));
            py_current_exc_pop();
            if let Err(payload) = t47_hresult {
                std::panic::resume_unwind(payload);
            }
        }
        if !t46_matched {
            py_raise_value(t43_exc);
        }
    }
}
if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
}
return cell_load(&v_result, "result");
})), ("_dict_expansion9_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t48_bound = py_bind("_dict_expansion9_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t48_bound[0].clone());
let v_values = cell(t48_bound[1].clone());
let v_line = cell(t48_bound[2].clone());
let v_self = cell(self_value.clone());
let v_amount = cell(v_unbound());
let v_counts = cell(v_unbound());
let v_end = cell(v_unbound());
let v_grouped = cell(v_unbound());
let v_items = cell(v_unbound());
let v_key = cell(v_unbound());
let v_length = cell(v_unbound());
let v_lengths = cell(v_unbound());
let v_numbers = cell(v_unbound());
let v_position = cell(v_unbound());
let v_result = cell(v_unbound());
let v_size = cell(v_unbound());
let v_start = cell(v_unbound());
let v_target = cell(v_unbound());
let v_threshold = cell(v_unbound());
let v_total = cell(v_unbound());
let v_type_name = cell(v_unbound());
let v_value = cell(v_unbound());
let v_wanted = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_target, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_dict", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
cell_store(&v_items, py_call_no_kw(&py_builtin("list"), &[py_call_method_no_kw(&cell_load(&v_target, "target"), "items", &[])]));
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("slice_entries")))) {
    cell_store(&v_start, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("開始位置")]));
    cell_store(&v_end, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("終了位置")]));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_start, "start"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": slice_entries の開始位置は 0 以上で書いてください"]))]));
    }
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_start, "start"), &cell_load(&v_end, "end")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": slice_entries の開始位置は終了位置以下で書いてください"]))]));
    }
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_end, "end"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": slice_entries の終了位置 ", &py_fstr_value(&cell_load(&v_end, "end"), 0, ""), " は範囲外です（組は ", &py_fstr_value(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")]), 0, ""), " 個です）"]))]));
    }
    return py_call_no_kw(&py_builtin("dict"), &[py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: cell_load(&v_end, "end"), step: v_none() })))]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("split_entries")))) {
    cell_store(&v_position, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("位置")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_position, "position"), &v_int(0))), { let v_position = v_position.clone(); let v_items = v_items.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_position, "position"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")]))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": split_entries の位置 ", &py_fstr_value(&cell_load(&v_position, "position"), 0, ""), " は範囲外です（組は ", &py_fstr_value(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")]), 0, ""), " 個です）"]))]));
    }
    return v_list(vec![py_call_no_kw(&py_builtin("dict"), &[py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_position, "position"), step: v_none() })))]), py_call_no_kw(&py_builtin("dict"), &[py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_position, "position"), stop: v_none(), step: v_none() })))])]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("chunk_entries")))) {
    cell_store(&v_size, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("大きさ")]));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_size, "size"), &v_int(1)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": chunk_entries の大きさは 1 以上で書いてください"]))]));
    }
    return { let v_items = v_items.clone(); let v_size = v_size.clone(); {
    let v_start = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t49_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(0), py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")]), cell_load(&v_size, "size")]));
    loop {
        let Some(t50_item) = py_iter_next(&t49_iter) else { break; };
        cell_store(&v_start, t50_item);
        items.push(py_call_no_kw(&py_builtin("dict"), &[py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_start, "start"), &cell_load(&v_size, "size")), step: v_none() })))]));
    }
    v_list(items)
} };
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("keys_above_value"), v_str("keys_below_value")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_threshold, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
    if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion._is_number"), "_is_number"), &[cell_load(&v_threshold, "threshold")]))), { let v_threshold = v_threshold.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.math"), "math"), "isfinite", &[cell_load(&v_threshold, "threshold")]))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のしきい値は有限の数値で書いてください"]))]));
    }
    cell_store(&v_numbers, py_call_method_no_kw(&cell_load(&v_self, "self"), "_numeric_dict_values", &[cell_load(&v_target, "target"), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("keys_above_value")))) {
        return { let v_numbers = v_numbers.clone(); let v_threshold = v_threshold.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t51_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_numbers, "numbers"), "items", &[]));
    loop {
        let Some(t52_item) = py_iter_next(&t51_iter) else { break; };
        let t53_unpack = py_unpack(&t52_item, 2);
        cell_store(&v_key, t53_unpack[0].clone());
        cell_store(&v_value, t53_unpack[1].clone());
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_value, "value"), &cell_load(&v_threshold, "threshold")))) {
            items.push(cell_load(&v_key, "key"));
        }
    }
    v_list(items)
} };
    }
    return { let v_numbers = v_numbers.clone(); let v_threshold = v_threshold.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t54_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_numbers, "numbers"), "items", &[]));
    loop {
        let Some(t55_item) = py_iter_next(&t54_iter) else { break; };
        let t56_unpack = py_unpack(&t55_item, 2);
        cell_store(&v_key, t56_unpack[0].clone());
        cell_store(&v_value, t56_unpack[1].clone());
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &cell_load(&v_threshold, "threshold")))) {
            items.push(cell_load(&v_key, "key"));
        }
    }
    v_list(items)
} };
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("remove_empty_values")))) {
    return { let v_items = v_items.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let result = v_dict();
    let t57_iter = py_iterate(&cell_load(&v_items, "items"));
    loop {
        let Some(t58_item) = py_iter_next(&t57_iter) else { break; };
        let t59_unpack = py_unpack(&t58_item, 2);
        cell_store(&v_key, t59_unpack[0].clone());
        cell_store(&v_value, t59_unpack[1].clone());
        if py_truthy(&v_bool(!py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), v_tuple(vec![py_builtin("str"), py_builtin("list"), py_builtin("dict")])]), { let v_value = v_value.clone(); move || v_bool(py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_value, "value")]), &v_int(0))) })))) {
            py_dict_set(&result, &cell_load(&v_key, "key"), &cell_load(&v_value, "value"));
        }
    }
    result
} };
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("fill_missing_keys")))) {
    cell_store(&v_wanted, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_key_list", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    cell_store(&v_result, py_call_no_kw(&py_builtin("dict"), &[cell_load(&v_target, "target")]));
    let t60_iter = py_iterate(&cell_load(&v_wanted, "wanted"));
    loop {
        let Some(t62_item) = py_iter_next(&t60_iter) else { break; };
        cell_store(&v_key, t62_item);
        if py_truthy(&v_bool(!py_contains(&cell_load(&v_result, "result"), &cell_load(&v_key, "key")))) {
            py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"), &py_subscript(&cell_load(&v_values, "values"), &v_int(2)));
        }
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("group_keys_by_type")))) {
    cell_store(&v_grouped, py_dict_literal(vec![]));
    let t63_iter = py_iterate(&cell_load(&v_items, "items"));
    loop {
        let Some(t65_item) = py_iter_next(&t63_iter) else { break; };
        let t66_unpack = py_unpack(&t65_item, 2);
        cell_store(&v_key, t66_unpack[0].clone());
        cell_store(&v_value, t66_unpack[1].clone());
        cell_store(&v_type_name, py_call_method_no_kw(&cell_load(&v_self, "self"), "_type_builtin", &[v_str("type_of"), cell_load(&v_value, "value")]));
        py_assert(py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_type_name, "type_name"), py_builtin("str")])), &v_none());
        let _ = py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_grouped, "grouped"), "setdefault", &[cell_load(&v_type_name, "type_name"), v_list(vec![])]), "append", &[cell_load(&v_key, "key")]);
    }
    return cell_load(&v_grouped, "grouped");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("increment_values")))) {
    cell_store(&v_amount, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
    if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion._is_number"), "_is_number"), &[cell_load(&v_amount, "amount")]))), { let v_amount = v_amount.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.math"), "math"), "isfinite", &[cell_load(&v_amount, "amount")]))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": increment_values の足す数は有限の数値で書いてください"]))]));
    }
    cell_store(&v_numbers, py_call_method_no_kw(&cell_load(&v_self, "self"), "_numeric_dict_values", &[cell_load(&v_target, "target"), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    cell_store(&v_result, py_dict_literal(vec![]));
    let t67_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_numbers, "numbers"), "items", &[]));
    loop {
        let Some(t69_item) = py_iter_next(&t67_iter) else { break; };
        let t70_unpack = py_unpack(&t69_item, 2);
        cell_store(&v_key, t70_unpack[0].clone());
        cell_store(&v_value, t70_unpack[1].clone());
        cell_store(&v_total, py_bin_op("+", &cell_load(&v_value, "value"), &cell_load(&v_amount, "amount")));
        if py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_total, "total"), py_builtin("float")]), { let v_total = v_total.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.math"), "math"), "isfinite", &[cell_load(&v_total, "total")]))) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": increment_values のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の結果が大きすぎます"]))]));
        }
        py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"), &cell_load(&v_total, "total"));
    }
    return cell_load(&v_result, "result");
}
cell_store(&v_lengths, py_dict_literal(vec![]));
let t71_iter = py_iterate(&cell_load(&v_items, "items"));
loop {
    let Some(t73_item) = py_iter_next(&t71_iter) else { break; };
    let t74_unpack = py_unpack(&t73_item, 2);
    cell_store(&v_key, t74_unpack[0].clone());
    cell_store(&v_value, t74_unpack[1].clone());
    if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), v_tuple(vec![py_builtin("str"), py_builtin("list"), py_builtin("dict")])])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の値は文字列・リスト・辞書で書いてください"]))]));
    }
    py_set_item(&cell_load(&v_lengths, "lengths"), &cell_load(&v_key, "key"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_value, "value")]));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("value_length_counts")))) {
    cell_store(&v_counts, py_dict_literal(vec![]));
    let t75_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_lengths, "lengths"), "values", &[]));
    loop {
        let Some(t77_item) = py_iter_next(&t75_iter) else { break; };
        cell_store(&v_length, t77_item);
        py_set_item(&cell_load(&v_counts, "counts"), &cell_load(&v_length, "length"), &py_bin_op("+", &py_call_method_no_kw(&cell_load(&v_counts, "counts"), "get", &[cell_load(&v_length, "length"), v_int(0)]), &v_int(1)));
    }
    return { let v_counts = v_counts.clone(); {
    let v_length = cell(v_unbound());
    let result = v_dict();
    let t78_iter = py_iterate(&py_call_no_kw(&py_builtin("sorted"), &[cell_load(&v_counts, "counts")]));
    loop {
        let Some(t79_item) = py_iter_next(&t78_iter) else { break; };
        cell_store(&v_length, t79_item);
        py_dict_set(&result, &py_call_no_kw(&py_builtin("str"), &[cell_load(&v_length, "length")]), &py_subscript(&cell_load(&v_counts, "counts"), &cell_load(&v_length, "length")));
    }
    result
} };
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("total_value_length")))) {
    return py_call_no_kw(&py_builtin("sum"), &[py_call_method_no_kw(&cell_load(&v_lengths, "lengths"), "values", &[])]);
}
if py_truthy(&v_bool(!py_truthy(&cell_load(&v_lengths, "lengths")))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 空の辞書の", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), "は取り出せません"]))]));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("longest_value_key")))) {
    return py_call(&py_builtin("max"), &[cell_load(&v_lengths, "lengths")], &py_kwargs(vec![(Some("key"), { let v_lengths = v_lengths.clone(); py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t80_bound = py_bind("<lambda>", &["key"], vec![], &[], vec![], args, kwargs);
let v_key = cell(t80_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
return py_subscript(&cell_load(&v_lengths, "lengths"), &cell_load(&v_key, "key"));
}) })]));
}
return py_call(&py_builtin("min"), &[cell_load(&v_lengths, "lengths")], &py_kwargs(vec![(Some("key"), { let v_lengths = v_lengths.clone(); py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t81_bound = py_bind("<lambda>", &["key"], vec![], &[], vec![], args, kwargs);
let v_key = cell(t81_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
return py_subscript(&cell_load(&v_lengths, "lengths"), &cell_load(&v_key, "key"));
}) })]));
})), ("_dict_expansion10_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t82_bound = py_bind("_dict_expansion10_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t82_bound[0].clone());
let v_values = cell(t82_bound[1].clone());
let v_line = cell(t82_bound[2].clone());
let v_self = cell(self_value.clone());
let v_converted = cell(v_unbound());
let v_end = cell(v_unbound());
let v_items = cell(v_unbound());
let v_key = cell(v_unbound());
let v_middle = cell(v_unbound());
let v_numbers = cell(v_unbound());
let v_prefix = cell(v_unbound());
let v_reciprocal = cell(v_unbound());
let v_result = cell(v_unbound());
let v_start = cell(v_unbound());
let v_step = cell(v_unbound());
let v_suffix = cell(v_unbound());
let v_target = cell(v_unbound());
let v_threshold = cell(v_unbound());
let v_total = cell(v_unbound());
let v_value = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_target, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_dict", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
cell_store(&v_items, py_call_no_kw(&py_builtin("list"), &[py_call_method_no_kw(&cell_load(&v_target, "target"), "items", &[])]));
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("keys_at_least_value"), v_str("keys_at_most_value")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_threshold, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
    if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion._is_number"), "_is_number"), &[cell_load(&v_threshold, "threshold")]))), { let v_threshold = v_threshold.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.math"), "math"), "isfinite", &[cell_load(&v_threshold, "threshold")]))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のしきい値は有限の数値で書いてください"]))]));
    }
    cell_store(&v_numbers, py_call_method_no_kw(&cell_load(&v_self, "self"), "_numeric_dict_values", &[cell_load(&v_target, "target"), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("keys_at_least_value")))) {
        return { let v_numbers = v_numbers.clone(); let v_threshold = v_threshold.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t83_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_numbers, "numbers"), "items", &[]));
    loop {
        let Some(t84_item) = py_iter_next(&t83_iter) else { break; };
        let t85_unpack = py_unpack(&t84_item, 2);
        cell_store(&v_key, t85_unpack[0].clone());
        cell_store(&v_value, t85_unpack[1].clone());
        if py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_value, "value"), &cell_load(&v_threshold, "threshold")))) {
            items.push(cell_load(&v_key, "key"));
        }
    }
    v_list(items)
} };
    }
    return { let v_numbers = v_numbers.clone(); let v_threshold = v_threshold.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t86_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_numbers, "numbers"), "items", &[]));
    loop {
        let Some(t87_item) = py_iter_next(&t86_iter) else { break; };
        let t88_unpack = py_unpack(&t87_item, 2);
        cell_store(&v_key, t88_unpack[0].clone());
        cell_store(&v_value, t88_unpack[1].clone());
        if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_value, "value"), &cell_load(&v_threshold, "threshold")))) {
            items.push(cell_load(&v_key, "key"));
        }
    }
    v_list(items)
} };
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("center_entries")))) {
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_items, "items")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 空の辞書のcenter_entriesは取り出せません"]))]));
    }
    cell_store(&v_middle, py_bin_op("//", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")]), &v_int(2)));
    if py_truthy(&py_bin_op("%", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")]), &v_int(2))) {
        return py_call_no_kw(&py_builtin("dict"), &[py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_middle, "middle"), stop: py_bin_op("+", &cell_load(&v_middle, "middle"), &v_int(1)), step: v_none() })))]);
    }
    return py_call_no_kw(&py_builtin("dict"), &[py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_bin_op("-", &cell_load(&v_middle, "middle"), &v_int(1)), stop: py_bin_op("+", &cell_load(&v_middle, "middle"), &v_int(1)), step: v_none() })))]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("every_nth_entry")))) {
    cell_store(&v_step, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("間隔")]));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_step, "step"), &v_int(1)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": every_nth_entry の間隔は 1 以上で書いてください"]))]));
    }
    return py_call_no_kw(&py_builtin("dict"), &[py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: v_none(), step: cell_load(&v_step, "step") })))]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("reverse_range_entries")))) {
    cell_store(&v_start, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("開始位置")]));
    cell_store(&v_end, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("終了位置")]));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_start, "start"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": reverse_range_entries の開始位置は 0 以上で書いてください"]))]));
    }
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_start, "start"), &cell_load(&v_end, "end")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": reverse_range_entries の開始位置は終了位置以下で書いてください"]))]));
    }
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_end, "end"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": reverse_range_entries の終了位置 ", &py_fstr_value(&cell_load(&v_end, "end"), 0, ""), " は範囲外です（組は ", &py_fstr_value(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")]), 0, ""), " 個です）"]))]));
    }
    return py_call_no_kw(&py_builtin("dict"), &[py_bin_op("+", &py_bin_op("+", &py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_start, "start"), step: v_none() }))), &py_call_no_kw(&py_builtin("list"), &[py_call_no_kw(&py_builtin("reversed"), &[py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: cell_load(&v_end, "end"), step: v_none() })))])])), &py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_end, "end"), stop: v_none(), step: v_none() }))))]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("wrap_values")))) {
    let t89_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), py_subscript(&cell_load(&v_values, "values"), &v_int(2))]), 2);
    cell_store(&v_prefix, t89_unpack[0].clone());
    cell_store(&v_suffix, t89_unpack[1].clone());
    if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_prefix, "prefix"), py_builtin("str")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": wrap_values の前に付ける文字列は文字列で書いてください"]))]));
    }
    if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_suffix, "suffix"), py_builtin("str")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": wrap_values の後ろに付ける文字列は文字列で書いてください"]))]));
    }
    cell_store(&v_result, py_dict_literal(vec![]));
    let t90_iter = py_iterate(&cell_load(&v_items, "items"));
    loop {
        let Some(t92_item) = py_iter_next(&t90_iter) else { break; };
        let t93_unpack = py_unpack(&t92_item, 2);
        cell_store(&v_key, t93_unpack[0].clone());
        cell_store(&v_value, t93_unpack[1].clone());
        if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("str")])))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": wrap_values のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の値は文字列で書いてください"]))]));
        }
        py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"), &py_bin_op("+", &py_bin_op("+", &cell_load(&v_prefix, "prefix"), &cell_load(&v_value, "value")), &cell_load(&v_suffix, "suffix")));
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("average_value_length")))) {
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_items, "items")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 空の辞書の平均は求められません"]))]));
    }
    cell_store(&v_total, v_int(0));
    let t94_iter = py_iterate(&cell_load(&v_items, "items"));
    loop {
        let Some(t96_item) = py_iter_next(&t94_iter) else { break; };
        let t97_unpack = py_unpack(&t96_item, 2);
        cell_store(&v_key, t97_unpack[0].clone());
        cell_store(&v_value, t97_unpack[1].clone());
        if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), v_tuple(vec![py_builtin("str"), py_builtin("list"), py_builtin("dict")])])))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": average_value_length のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の値は文字列・リスト・辞書で書いてください"]))]));
        }
        cell_store(&v_total, py_aug_assign("+", &cell_load(&v_total, "total"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_value, "value")])));
    }
    return py_bin_op("/", &cell_load(&v_total, "total"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")]));
}
cell_store(&v_numbers, py_call_method_no_kw(&cell_load(&v_self, "self"), "_numeric_dict_values", &[cell_load(&v_target, "target"), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_positive_values")))) {
    return py_call_no_kw(&py_builtin("sum"), &[{ let v_numbers = v_numbers.clone(); {
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_method_no_kw(&cell_load(&v_numbers, "numbers"), "values", &[])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t98_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t98_pull = t98_pull.clone(); let v_numbers = v_numbers.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t99_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t99_item) = t99_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_value, t99_item);
                if !(py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_value, "value"), &v_int(0))))) { continue; }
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
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_negative_values")))) {
    return py_call_no_kw(&py_builtin("sum"), &[{ let v_numbers = v_numbers.clone(); {
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_method_no_kw(&cell_load(&v_numbers, "numbers"), "values", &[])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t100_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t100_pull = t100_pull.clone(); let v_numbers = v_numbers.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t101_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t101_item) = t101_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_value, t101_item);
                if !(py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0))))) { continue; }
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
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_zero_values")))) {
    return py_call_no_kw(&py_builtin("sum"), &[{ let v_numbers = v_numbers.clone(); {
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_method_no_kw(&cell_load(&v_numbers, "numbers"), "values", &[])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t102_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t102_pull = t102_pull.clone(); let v_numbers = v_numbers.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t103_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t103_item) = t103_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_value, t103_item);
                if !(py_truthy(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0))))) { continue; }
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
cell_store(&v_converted, py_dict_literal(vec![]));
let t104_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_numbers, "numbers"), "items", &[]));
loop {
    let Some(t106_item) = py_iter_next(&t104_iter) else { break; };
    let t107_unpack = py_unpack(&t106_item, 2);
    cell_store(&v_key, t107_unpack[0].clone());
    cell_store(&v_value, t107_unpack[1].clone());
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("negate_values")))) {
        py_set_item(&cell_load(&v_converted, "converted"), &cell_load(&v_key, "key"), &py_unary("-", &cell_load(&v_value, "value")));
    } else {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("absolute_values")))) {
            py_set_item(&cell_load(&v_converted, "converted"), &cell_load(&v_key, "key"), &py_call_no_kw(&py_builtin("abs"), &[cell_load(&v_value, "value")]));
        } else {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0)))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": reciprocal_values のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の値は 0 ではない数値で書いてください"]))]));
            }
            cell_store(&v_reciprocal, py_bin_op("/", &v_int(1), &cell_load(&v_value, "value")));
            if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.math"), "math"), "isfinite", &[cell_load(&v_reciprocal, "reciprocal")])))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": reciprocal_values のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の結果が大きすぎます"]))]));
            }
            py_set_item(&cell_load(&v_converted, "converted"), &cell_load(&v_key, "key"), &cell_load(&v_reciprocal, "reciprocal"));
        }
    }
}
return cell_load(&v_converted, "converted");
})), ("_dict_expansion11_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t108_bound = py_bind("_dict_expansion11_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t108_bound[0].clone());
let v_values = cell(t108_bound[1].clone());
let v_line = cell(t108_bound[2].clone());
let v_self = cell(self_value.clone());
let v_bound = cell(v_unbound());
let v_converted = cell(v_unbound());
let v_end = cell(v_unbound());
let v_high = cell(v_unbound());
let v_index = cell(v_unbound());
let v_items = cell(v_unbound());
let v_key = cell(v_unbound());
let v_keys = cell(v_unbound());
let v_low = cell(v_unbound());
let v_middle = cell(v_unbound());
let v_numbers = cell(v_unbound());
let v_segment = cell(v_unbound());
let v_shift = cell(v_unbound());
let v_squared = cell(v_unbound());
let v_start = cell(v_unbound());
let v_target = cell(v_unbound());
let v_value = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_target, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_dict", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
cell_store(&v_items, py_call_no_kw(&py_builtin("list"), &[py_call_method_no_kw(&cell_load(&v_target, "target"), "items", &[])]));
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_half_entries"), v_str("second_half_entries")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_middle, py_bin_op("//", &py_bin_op("+", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")]), &v_int(1)), &v_int(2)));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("first_half_entries")))) {
        return py_call_no_kw(&py_builtin("dict"), &[py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_middle, "middle"), step: v_none() })))]);
    }
    return py_call_no_kw(&py_builtin("dict"), &[py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_middle, "middle"), stop: v_none(), step: v_none() })))]);
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("even_index_entries"), v_str("odd_index_entries")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_start, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("even_index_entries")))), move || v_int(0), move || v_int(1)));
    return py_call_no_kw(&py_builtin("dict"), &[py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: v_none(), step: v_int(2) })))]);
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("sort_range_entries"), v_str("rotate_range_entries")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_start, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("開始位置")]));
    cell_store(&v_end, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("終了位置")]));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_start, "start"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の開始位置は 0 以上で書いてください"]))]));
    }
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_start, "start"), &cell_load(&v_end, "end")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の開始位置は終了位置以下で書いてください"]))]));
    }
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_end, "end"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の終了位置 ", &py_fstr_value(&cell_load(&v_end, "end"), 0, ""), " は範囲外です（組は ", &py_fstr_value(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")]), 0, ""), " 個です）"]))]));
    }
    cell_store(&v_segment, py_call_no_kw(&py_builtin("list"), &[py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: cell_load(&v_end, "end"), step: v_none() })))]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("sort_range_entries")))) {
        let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_orderable_dict_values", &[cell_load(&v_segment, "segment"), cell_load(&v_line, "line"), cell_load(&v_name, "name")]);
        let _ = py_call_method(&cell_load(&v_segment, "segment"), "sort", &[], &py_kwargs(vec![(Some("key"), py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t109_bound = py_bind("<lambda>", &["item"], vec![], &[], vec![], args, kwargs);
let v_item = cell(t109_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
return py_subscript(&cell_load(&v_item, "item"), &v_int(1));
}))]));
    } else {
        cell_store(&v_shift, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(3)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("ずらす数")]));
        if py_truthy(&cell_load(&v_segment, "segment")) {
            cell_store(&v_shift, py_aug_assign("%", &cell_load(&v_shift, "shift"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_segment, "segment")])));
            cell_store(&v_segment, py_bin_op("+", &py_subscript(&cell_load(&v_segment, "segment"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_shift, "shift"), stop: v_none(), step: v_none() }))), &py_subscript(&cell_load(&v_segment, "segment"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_shift, "shift"), step: v_none() })))));
        }
    }
    return py_call_no_kw(&py_builtin("dict"), &[py_bin_op("+", &py_bin_op("+", &py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_start, "start"), step: v_none() }))), &cell_load(&v_segment, "segment")), &py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_end, "end"), stop: v_none(), step: v_none() }))))]);
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("keys_between_values"), v_str("count_values_between")]), &cell_load(&v_name, "name")))) {
    let t110_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), py_subscript(&cell_load(&v_values, "values"), &v_int(2))]), 2);
    cell_store(&v_low, t110_unpack[0].clone());
    cell_store(&v_high, t110_unpack[1].clone());
    let t111_iter = py_iterate(&v_tuple(vec![cell_load(&v_low, "low"), cell_load(&v_high, "high")]));
    loop {
        let Some(t113_item) = py_iter_next(&t111_iter) else { break; };
        cell_store(&v_bound, t113_item);
        if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion._is_number"), "_is_number"), &[cell_load(&v_bound, "bound")]))), { let v_bound = v_bound.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.math"), "math"), "isfinite", &[cell_load(&v_bound, "bound")]))) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の下限と上限は有限の数値で書いてください"]))]));
        }
    }
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_low, "low"), &cell_load(&v_high, "high")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の下限は上限以下で書いてください"]))]));
    }
    cell_store(&v_numbers, py_call_method_no_kw(&cell_load(&v_self, "self"), "_numeric_dict_values", &[cell_load(&v_target, "target"), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    cell_store(&v_keys, { let v_numbers = v_numbers.clone(); let v_low = v_low.clone(); let v_high = v_high.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t114_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_numbers, "numbers"), "items", &[]));
    loop {
        let Some(t115_item) = py_iter_next(&t114_iter) else { break; };
        let t116_unpack = py_unpack(&t115_item, 2);
        cell_store(&v_key, t116_unpack[0].clone());
        cell_store(&v_value, t116_unpack[1].clone());
        if py_truthy(&{
    let t117_cmp = cell_load(&v_low, "low");
    let mut t118_cmp_result = true;
    let t119_cmp = if t118_cmp_result { cell_load(&v_value, "value") } else { v_none() };
    if t118_cmp_result && !py_compare_op("<=", &t117_cmp, &t119_cmp) { t118_cmp_result = false; }
    let t120_cmp = if t118_cmp_result { cell_load(&v_high, "high") } else { v_none() };
    if t118_cmp_result && !py_compare_op("<=", &t119_cmp, &t120_cmp) { t118_cmp_result = false; }
    v_bool(t118_cmp_result)
}) {
            items.push(cell_load(&v_key, "key"));
        }
    }
    v_list(items)
} });
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("keys_between_values")))) {
        return cell_load(&v_keys, "keys");
    }
    return py_call_no_kw(&py_builtin("len"), &[cell_load(&v_keys, "keys")]);
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("square_values"), v_str("sqrt_values"), v_str("sign_values")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_numbers, py_call_method_no_kw(&cell_load(&v_self, "self"), "_numeric_dict_values", &[cell_load(&v_target, "target"), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    cell_store(&v_converted, py_dict_literal(vec![]));
    let t121_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_numbers, "numbers"), "items", &[]));
    loop {
        let Some(t123_item) = py_iter_next(&t121_iter) else { break; };
        let t124_unpack = py_unpack(&t123_item, 2);
        cell_store(&v_key, t124_unpack[0].clone());
        cell_store(&v_value, t124_unpack[1].clone());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("sign_values")))) {
            py_set_item(&cell_load(&v_converted, "converted"), &cell_load(&v_key, "key"), &py_cond(py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_value, "value"), &v_int(0)))), move || v_int(1), { let v_value = v_value.clone(); move || py_cond(py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))), move || py_unary("-", &v_int(1)), move || v_int(0)) }));
        } else {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("sqrt_values")))) {
                if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
                    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": sqrt_values のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の値は 0 以上の数値で書いてください"]))]));
                }
                py_set_item(&cell_load(&v_converted, "converted"), &cell_load(&v_key, "key"), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.math"), "math"), "sqrt", &[cell_load(&v_value, "value")]));
            } else {
                let t126_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_squared = v_squared.clone(); let v_value = v_value.clone(); move || {
    cell_store(&v_squared, py_bin_op("*", &cell_load(&v_value, "value"), &cell_load(&v_value, "value")));
} }));
                match t126_result {
                    Ok(()) => {}
                    Err(t127_exc) => {
                        let t127_exc = match t127_exc.downcast::<Value>() {
                            Ok(boxed) => *boxed,
                            Err(payload) => std::panic::resume_unwind(payload),
                        };
                        let mut t128_matched = false;
                        if !t128_matched && py_exc_matches(&t127_exc, &py_builtin("OverflowError")) {
                            t128_matched = true;
                            py_current_exc_push(t127_exc.clone());
                            let t129_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_key = v_key.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": square_values のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の結果が大きすぎます"]))]));
} }));
                            py_current_exc_pop();
                            if let Err(payload) = t129_hresult {
                                std::panic::resume_unwind(payload);
                            }
                        }
                        if !t128_matched {
                            py_raise_value(t127_exc);
                        }
                    }
                }
                if py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_squared, "squared"), py_builtin("float")]), { let v_squared = v_squared.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.math"), "math"), "isfinite", &[cell_load(&v_squared, "squared")]))) })) {
                    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": square_values のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の結果が大きすぎます"]))]));
                }
                py_set_item(&cell_load(&v_converted, "converted"), &cell_load(&v_key, "key"), &cell_load(&v_squared, "squared"));
            }
        }
    }
    return cell_load(&v_converted, "converted");
}
if py_truthy(&v_bool(!py_truthy(&cell_load(&v_items, "items")))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 空の辞書には ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できる組がありません"]))]));
}
let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_orderable_dict_values", &[cell_load(&v_items, "items"), cell_load(&v_line, "line"), cell_load(&v_name, "name")]);
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("remove_min_entry")))) {
    cell_store(&v_index, py_call(&py_builtin("min"), &[py_call_no_kw(&py_builtin("range"), &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")])])], &py_kwargs(vec![(Some("key"), { let v_items = v_items.clone(); py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t130_bound = py_bind("<lambda>", &["i"], vec![], &[], vec![], args, kwargs);
let v_i = cell(t130_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
return py_subscript(&py_subscript(&cell_load(&v_items, "items"), &cell_load(&v_i, "i")), &v_int(1));
}) })])));
} else {
    cell_store(&v_index, py_call(&py_builtin("max"), &[py_call_no_kw(&py_builtin("range"), &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")])])], &py_kwargs(vec![(Some("key"), { let v_items = v_items.clone(); py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t131_bound = py_bind("<lambda>", &["i"], vec![], &[], vec![], args, kwargs);
let v_i = cell(t131_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
return py_subscript(&py_subscript(&cell_load(&v_items, "items"), &cell_load(&v_i, "i")), &v_int(1));
}) })])));
}
return py_call_no_kw(&py_builtin("dict"), &[py_bin_op("+", &py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_index, "index"), step: v_none() }))), &py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1)), stop: v_none(), step: v_none() }))))]);
})), ("_dict_expansion12_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t132_bound = py_bind("_dict_expansion12_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t132_bound[0].clone());
let v_values = cell(t132_bound[1].clone());
let v_line = cell(t132_bound[2].clone());
let v_self = cell(self_value.clone());
let v_after = cell(v_unbound());
let v_base = cell(v_unbound());
let v_before = cell(v_unbound());
let v_bound = cell(v_unbound());
let v_bounds = cell(v_unbound());
let v_chosen = cell(v_unbound());
let v_count = cell(v_unbound());
let v_difference = cell(v_unbound());
let v_differences = cell(v_unbound());
let v_end = cell(v_unbound());
let v_extra = cell(v_unbound());
let v_high = cell(v_unbound());
let v_index = cell(v_unbound());
let v_items = cell(v_unbound());
let v_low = cell(v_unbound());
let v_numbers = cell(v_unbound());
let v_numeric_bounds = cell(v_unbound());
let v_order = cell(v_unbound());
let v_ordered = cell(v_unbound());
let v_segment = cell(v_unbound());
let v_selected = cell(v_unbound());
let v_sizes = cell(v_unbound());
let v_start = cell(v_unbound());
let v_starts = cell(v_unbound());
let v_string_bounds = cell(v_unbound());
let v_target = cell(v_unbound());
let v_values_are_numeric = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_target, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_dict", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
cell_store(&v_items, py_call_no_kw(&py_builtin("list"), &[py_call_method_no_kw(&cell_load(&v_target, "target"), "items", &[])]));
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_third_entries"), v_str("middle_third_entries"), v_str("last_third_entries")]), &cell_load(&v_name, "name")))) {
    let t133_unpack = py_unpack(&py_call_no_kw(&py_builtin("divmod"), &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")]), v_int(3)]), 2);
    cell_store(&v_base, t133_unpack[0].clone());
    cell_store(&v_extra, t133_unpack[1].clone());
    cell_store(&v_sizes, { let v_base = v_base.clone(); let v_extra = v_extra.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t134_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(3)]));
    loop {
        let Some(t135_item) = py_iter_next(&t134_iter) else { break; };
        cell_store(&v_index, t135_item);
        items.push(py_bin_op("+", &cell_load(&v_base, "base"), &py_cond(py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_index, "index"), &cell_load(&v_extra, "extra")))), move || v_int(1), move || v_int(0))));
    }
    v_list(items)
} });
    cell_store(&v_starts, v_list(vec![v_int(0), py_subscript(&cell_load(&v_sizes, "sizes"), &v_int(0)), py_bin_op("+", &py_subscript(&cell_load(&v_sizes, "sizes"), &v_int(0)), &py_subscript(&cell_load(&v_sizes, "sizes"), &v_int(1)))]));
    cell_store(&v_index, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("first_third_entries")))), move || v_int(0), { let v_name = v_name.clone(); move || py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("middle_third_entries")))), move || v_int(1), move || v_int(2)) }));
    return py_call_no_kw(&py_builtin("dict"), &[py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_subscript(&cell_load(&v_starts, "starts"), &cell_load(&v_index, "index")), stop: py_bin_op("+", &py_subscript(&cell_load(&v_starts, "starts"), &cell_load(&v_index, "index")), &py_subscript(&cell_load(&v_sizes, "sizes"), &cell_load(&v_index, "index"))), step: v_none() })))]);
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("drop_smallest_entries"), v_str("drop_largest_entries"), v_str("keep_smallest_entries"), v_str("keep_largest_entries")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_count, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("個数")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(0))), { let v_count = v_count.clone(); let v_items = v_items.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_count, "count"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")]))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の個数は 0 から ", &py_fstr_value(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")]), 0, ""), " までで書いてください"]))]));
    }
    let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_orderable_dict_values", &[cell_load(&v_items, "items"), cell_load(&v_line, "line"), cell_load(&v_name, "name")]);
    cell_store(&v_order, py_call(&py_builtin("sorted"), &[py_call_no_kw(&py_builtin("range"), &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")])])], &py_kwargs(vec![(Some("key"), { let v_items = v_items.clone(); py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t136_bound = py_bind("<lambda>", &["index"], vec![], &[], vec![], args, kwargs);
let v_index = cell(t136_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
return py_subscript(&py_subscript(&cell_load(&v_items, "items"), &cell_load(&v_index, "index")), &v_int(1));
}) }), (Some("reverse"), v_bool(py_contains(&v_tuple(vec![v_str("drop_largest_entries"), v_str("keep_largest_entries")]), &cell_load(&v_name, "name"))))])));
    cell_store(&v_chosen, py_call_no_kw(&py_builtin("set"), &[py_subscript(&cell_load(&v_order, "order"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_count, "count"), step: v_none() })))]));
    if py_truthy(&py_call_method_no_kw(&cell_load(&v_name, "name"), "startswith", &[v_str("keep_")])) {
        return py_call_no_kw(&py_builtin("dict"), &[{ let v_order = v_order.clone(); let v_count = v_count.clone(); let v_items = v_items.clone(); {
    let v_index = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_subscript(&cell_load(&v_order, "order"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_count, "count"), step: v_none() })))));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t137_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_index = v_index.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t137_pull = t137_pull.clone(); let v_order = v_order.clone(); let v_count = v_count.clone(); let v_items = v_items.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t138_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t138_item) = t138_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_index, t138_item);
                return Some(py_subscript(&cell_load(&v_items, "items"), &cell_load(&v_index, "index")));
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
    return py_call_no_kw(&py_builtin("dict"), &[{ let v_items = v_items.clone(); let v_chosen = v_chosen.clone(); {
    let v_index = cell(v_unbound());
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_no_kw(&py_builtin("enumerate"), &[cell_load(&v_items, "items")])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t139_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_index = v_index.clone(); let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t139_pull = t139_pull.clone(); let v_items = v_items.clone(); let v_chosen = v_chosen.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t140_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t140_item) = t140_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t141_unpack = py_unpack(&t140_item, 2);
                cell_store(&v_index, t141_unpack[0].clone());
                cell_store(&v_item, t141_unpack[1].clone());
                if !(py_truthy(&v_bool(!py_contains(&cell_load(&v_chosen, "chosen"), &cell_load(&v_index, "index"))))) { continue; }
                return Some(cell_load(&v_item, "item"));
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
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("adjacent_value_differences")))) {
    cell_store(&v_numbers, py_call_method_no_kw(&cell_load(&v_self, "self"), "_numeric_dict_values", &[cell_load(&v_target, "target"), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    cell_store(&v_ordered, py_call_no_kw(&py_builtin("list"), &[py_call_method_no_kw(&cell_load(&v_numbers, "numbers"), "values", &[])]));
    cell_store(&v_differences, v_list(vec![]));
    let t142_iter = py_iterate(&py_call(&py_builtin("zip"), &[cell_load(&v_ordered, "ordered"), py_subscript(&cell_load(&v_ordered, "ordered"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() })))], &py_kwargs(vec![(Some("strict"), v_bool(false))])));
    loop {
        let Some(t144_item) = py_iter_next(&t142_iter) else { break; };
        let t145_unpack = py_unpack(&t144_item, 2);
        cell_store(&v_before, t145_unpack[0].clone());
        cell_store(&v_after, t145_unpack[1].clone());
        cell_store(&v_difference, py_call_no_kw(&py_builtin("abs"), &[py_bin_op("-", &cell_load(&v_after, "after"), &cell_load(&v_before, "before"))]));
        if py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_difference, "difference"), py_builtin("float")]), { let v_difference = v_difference.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.math"), "math"), "isfinite", &[cell_load(&v_difference, "difference")]))) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
        }
        let _ = py_call_method_no_kw(&cell_load(&v_differences, "differences"), "append", &[cell_load(&v_difference, "difference")]);
    }
    return cell_load(&v_differences, "differences");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("reverse_sort_range_entries")))) {
    cell_store(&v_start, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("開始位置")]));
    cell_store(&v_end, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("終了位置")]));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_start, "start"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の開始位置は 0 以上で書いてください"]))]));
    }
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_start, "start"), &cell_load(&v_end, "end")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の開始位置は終了位置以下で書いてください"]))]));
    }
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_end, "end"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の終了位置 ", &py_fstr_value(&cell_load(&v_end, "end"), 0, ""), " は範囲外です（組は ", &py_fstr_value(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")]), 0, ""), " 個です）"]))]));
    }
    cell_store(&v_segment, py_call_no_kw(&py_builtin("list"), &[py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: cell_load(&v_end, "end"), step: v_none() })))]));
    let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_orderable_dict_values", &[cell_load(&v_segment, "segment"), cell_load(&v_line, "line"), cell_load(&v_name, "name")]);
    let _ = py_call_method(&cell_load(&v_segment, "segment"), "sort", &[], &py_kwargs(vec![(Some("key"), py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t146_bound = py_bind("<lambda>", &["item"], vec![], &[], vec![], args, kwargs);
let v_item = cell(t146_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
return py_subscript(&cell_load(&v_item, "item"), &v_int(1));
})), (Some("reverse"), v_bool(true))]));
    return py_call_no_kw(&py_builtin("dict"), &[py_bin_op("+", &py_bin_op("+", &py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_start, "start"), step: v_none() }))), &cell_load(&v_segment, "segment")), &py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_end, "end"), stop: v_none(), step: v_none() }))))]);
}
cell_store(&v_bounds, py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))));
cell_store(&v_numeric_bounds, py_call_no_kw(&py_builtin("all"), &[{ let v_bounds = v_bounds.clone(); {
    let v_bound = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_bounds, "bounds")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t147_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_bound = v_bound.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t147_pull = t147_pull.clone(); let v_bounds = v_bounds.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t148_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t148_item) = t148_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_bound, t148_item);
                return Some(py_and(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion._is_number"), "_is_number"), &[cell_load(&v_bound, "bound")]), { let v_bound = v_bound.clone(); move || py_call_method_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.math"), "math"), "isfinite", &[cell_load(&v_bound, "bound")]) }));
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
cell_store(&v_string_bounds, py_call_no_kw(&py_builtin("all"), &[{ let v_bounds = v_bounds.clone(); {
    let v_bound = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_bounds, "bounds")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t149_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_bound = v_bound.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t149_pull = t149_pull.clone(); let v_bounds = v_bounds.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t150_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t150_item) = t150_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_bound, t150_item);
                return Some(py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_bound, "bound"), py_builtin("str")]));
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
if py_truthy(&v_bool(!py_truthy(&py_or(&cell_load(&v_numeric_bounds, "numeric_bounds"), { let v_string_bounds = v_string_bounds.clone(); move || cell_load(&v_string_bounds, "string_bounds") })))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の境界は有限の数値か文字列で書いてください"]))]));
}
let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_orderable_dict_values", &[cell_load(&v_items, "items"), cell_load(&v_line, "line"), cell_load(&v_name, "name")]);
if py_truthy(&cell_load(&v_items, "items")) {
    cell_store(&v_values_are_numeric, py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion._is_number"), "_is_number"), &[py_subscript(&py_subscript(&cell_load(&v_items, "items"), &v_int(0)), &v_int(1))]));
    if py_truthy(&v_bool(!py_eq(&cell_load(&v_values_are_numeric, "values_are_numeric"), &cell_load(&v_numeric_bounds, "numeric_bounds")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の境界は値と同じ種類で書いてください"]))]));
    }
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("count_values_above"), v_str("count_values_below")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_bound, py_subscript(&cell_load(&v_bounds, "bounds"), &v_int(0)));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_values_above")))) {
        return py_call_no_kw(&py_builtin("sum"), &[{ let v_items = v_items.clone(); let v_bound = v_bound.clone(); {
    let v__ = cell(v_unbound());
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_items, "items")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t151_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v__ = v__.clone(); let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t151_pull = t151_pull.clone(); let v_items = v_items.clone(); let v_bound = v_bound.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t152_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t152_item) = t152_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t153_unpack = py_unpack(&t152_item, 2);
                cell_store(&v__, t153_unpack[0].clone());
                cell_store(&v_value, t153_unpack[1].clone());
                if !(py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_value, "value"), &cell_load(&v_bound, "bound"))))) { continue; }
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
    return py_call_no_kw(&py_builtin("sum"), &[{ let v_items = v_items.clone(); let v_bound = v_bound.clone(); {
    let v__ = cell(v_unbound());
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_items, "items")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t154_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v__ = v__.clone(); let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t154_pull = t154_pull.clone(); let v_items = v_items.clone(); let v_bound = v_bound.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t155_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t155_item) = t155_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t156_unpack = py_unpack(&t155_item, 2);
                cell_store(&v__, t156_unpack[0].clone());
                cell_store(&v_value, t156_unpack[1].clone());
                if !(py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &cell_load(&v_bound, "bound"))))) { continue; }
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
let t157_unpack = py_unpack(&cell_load(&v_bounds, "bounds"), 2);
cell_store(&v_low, t157_unpack[0].clone());
cell_store(&v_high, t157_unpack[1].clone());
if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_low, "low"), &cell_load(&v_high, "high")))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の下限は上限以下で書いてください"]))]));
}
cell_store(&v_selected, { let v_items = v_items.clone(); let v_low = v_low.clone(); let v_high = v_high.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t158_iter = py_iterate(&cell_load(&v_items, "items"));
    loop {
        let Some(t159_item) = py_iter_next(&t158_iter) else { break; };
        cell_store(&v_item, t159_item);
        if py_truthy(&{
    let t160_cmp = cell_load(&v_low, "low");
    let mut t161_cmp_result = true;
    let t162_cmp = if t161_cmp_result { py_subscript(&cell_load(&v_item, "item"), &v_int(1)) } else { v_none() };
    if t161_cmp_result && !py_compare_op("<=", &t160_cmp, &t162_cmp) { t161_cmp_result = false; }
    let t163_cmp = if t161_cmp_result { cell_load(&v_high, "high") } else { v_none() };
    if t161_cmp_result && !py_compare_op("<=", &t162_cmp, &t163_cmp) { t161_cmp_result = false; }
    v_bool(t161_cmp_result)
}) {
            items.push(cell_load(&v_item, "item"));
        }
    }
    v_list(items)
} });
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("entries_between_values")))) {
    return py_call_no_kw(&py_builtin("dict"), &[cell_load(&v_selected, "selected")]);
}
return { let v_selected = v_selected.clone(); {
    let v__ = cell(v_unbound());
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t164_iter = py_iterate(&cell_load(&v_selected, "selected"));
    loop {
        let Some(t165_item) = py_iter_next(&t164_iter) else { break; };
        let t166_unpack = py_unpack(&t165_item, 2);
        cell_store(&v__, t166_unpack[0].clone());
        cell_store(&v_value, t166_unpack[1].clone());
        items.push(cell_load(&v_value, "value"));
    }
    v_list(items)
} };
})), ("_dict_expansion13_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t167_bound = py_bind("_dict_expansion13_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t167_bound[0].clone());
let v_values = cell(t167_bound[1].clone());
let v_line = cell(t167_bound[2].clone());
let v_self = cell(self_value.clone());
let v_after = cell(v_unbound());
let v_averages = cell(v_unbound());
let v_base = cell(v_unbound());
let v_before = cell(v_unbound());
let v_bound = cell(v_unbound());
let v_extra = cell(v_unbound());
let v_index = cell(v_unbound());
let v_items = cell(v_unbound());
let v_numbers = cell(v_unbound());
let v_numeric_bound = cell(v_unbound());
let v_ordered = cell(v_unbound());
let v_pick = cell(v_unbound());
let v_selected = cell(v_unbound());
let v_size = cell(v_unbound());
let v_sizes = cell(v_unbound());
let v_start = cell(v_unbound());
let v_starts = cell(v_unbound());
let v_string_bound = cell(v_unbound());
let v_target = cell(v_unbound());
let v_value = cell(v_unbound());
let v_values_are_numeric = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_target, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_dict", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
cell_store(&v_items, py_call_no_kw(&py_builtin("list"), &[py_call_method_no_kw(&cell_load(&v_target, "target"), "items", &[])]));
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_quarter_entries"), v_str("second_quarter_entries"), v_str("third_quarter_entries"), v_str("fourth_quarter_entries")]), &cell_load(&v_name, "name")))) {
    let t168_unpack = py_unpack(&py_call_no_kw(&py_builtin("divmod"), &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")]), v_int(4)]), 2);
    cell_store(&v_base, t168_unpack[0].clone());
    cell_store(&v_extra, t168_unpack[1].clone());
    cell_store(&v_sizes, { let v_base = v_base.clone(); let v_extra = v_extra.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t169_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(4)]));
    loop {
        let Some(t170_item) = py_iter_next(&t169_iter) else { break; };
        cell_store(&v_index, t170_item);
        items.push(py_bin_op("+", &cell_load(&v_base, "base"), &py_cond(py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_index, "index"), &cell_load(&v_extra, "extra")))), move || v_int(1), move || v_int(0))));
    }
    v_list(items)
} });
    cell_store(&v_starts, v_list(vec![v_int(0)]));
    let t171_iter = py_iterate(&py_subscript(&cell_load(&v_sizes, "sizes"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_unary("-", &v_int(1)), step: v_none() }))));
    loop {
        let Some(t173_item) = py_iter_next(&t171_iter) else { break; };
        cell_store(&v_size, t173_item);
        let _ = py_call_method_no_kw(&cell_load(&v_starts, "starts"), "append", &[py_bin_op("+", &py_subscript(&cell_load(&v_starts, "starts"), &py_unary("-", &v_int(1))), &cell_load(&v_size, "size"))]);
    }
    cell_store(&v_index, py_call_method_no_kw(&v_tuple(vec![v_str("first_quarter_entries"), v_str("second_quarter_entries"), v_str("third_quarter_entries"), v_str("fourth_quarter_entries")]), "index", &[cell_load(&v_name, "name")]));
    cell_store(&v_start, py_subscript(&cell_load(&v_starts, "starts"), &cell_load(&v_index, "index")));
    return py_call_no_kw(&py_builtin("dict"), &[py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_start, "start"), &py_subscript(&cell_load(&v_sizes, "sizes"), &cell_load(&v_index, "index"))), step: v_none() })))]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("adjacent_value_averages")))) {
    cell_store(&v_numbers, py_call_method_no_kw(&cell_load(&v_self, "self"), "_numeric_dict_values", &[cell_load(&v_target, "target"), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    cell_store(&v_ordered, py_call_no_kw(&py_builtin("list"), &[py_call_method_no_kw(&cell_load(&v_numbers, "numbers"), "values", &[])]));
    cell_store(&v_averages, v_list(vec![]));
    let t174_iter = py_iterate(&py_call(&py_builtin("zip"), &[cell_load(&v_ordered, "ordered"), py_subscript(&cell_load(&v_ordered, "ordered"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() })))], &py_kwargs(vec![(Some("strict"), v_bool(false))])));
    loop {
        let Some(t176_item) = py_iter_next(&t174_iter) else { break; };
        let t177_unpack = py_unpack(&t176_item, 2);
        cell_store(&v_before, t177_unpack[0].clone());
        cell_store(&v_after, t177_unpack[1].clone());
        let t179_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_value = v_value.clone(); let v_self = v_self.clone(); let v_before = v_before.clone(); let v_after = v_after.clone(); move || {
    cell_store(&v_value, py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[v_list(vec![cell_load(&v_before, "before"), cell_load(&v_after, "after")])]), &v_int(2)));
} }));
        match t179_result {
            Ok(()) => {}
            Err(t180_exc) => {
                let t180_exc = match t180_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t181_matched = false;
                if !t181_matched && py_exc_matches(&t180_exc, &py_builtin("OverflowError")) {
                    t181_matched = true;
                    py_current_exc_push(t180_exc.clone());
                    let t182_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t182_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t181_matched {
                    py_raise_value(t180_exc);
                }
            }
        }
        if py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("float")]), { let v_value = v_value.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.math"), "math"), "isfinite", &[cell_load(&v_value, "value")]))) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
        }
        let _ = py_call_method_no_kw(&cell_load(&v_averages, "averages"), "append", &[cell_load(&v_value, "value")]);
    }
    return cell_load(&v_averages, "averages");
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("adjacent_value_maxima"), v_str("adjacent_value_minima")]), &cell_load(&v_name, "name")))) {
    let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_orderable_dict_values", &[cell_load(&v_items, "items"), cell_load(&v_line, "line"), cell_load(&v_name, "name")]);
    cell_store(&v_ordered, { let v_items = v_items.clone(); {
    let v__ = cell(v_unbound());
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t183_iter = py_iterate(&cell_load(&v_items, "items"));
    loop {
        let Some(t184_item) = py_iter_next(&t183_iter) else { break; };
        let t185_unpack = py_unpack(&t184_item, 2);
        cell_store(&v__, t185_unpack[0].clone());
        cell_store(&v_value, t185_unpack[1].clone());
        items.push(cell_load(&v_value, "value"));
    }
    v_list(items)
} });
    cell_store(&v_pick, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("adjacent_value_maxima")))), move || py_builtin("max"), move || py_builtin("min")));
    return { let v_ordered = v_ordered.clone(); let v_pick = v_pick.clone(); {
    let v_after = cell(v_unbound());
    let v_before = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t186_iter = py_iterate(&py_call(&py_builtin("zip"), &[cell_load(&v_ordered, "ordered"), py_subscript(&cell_load(&v_ordered, "ordered"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() })))], &py_kwargs(vec![(Some("strict"), v_bool(false))])));
    loop {
        let Some(t187_item) = py_iter_next(&t186_iter) else { break; };
        let t188_unpack = py_unpack(&t187_item, 2);
        cell_store(&v_before, t188_unpack[0].clone());
        cell_store(&v_after, t188_unpack[1].clone());
        items.push(py_call_no_kw(&cell_load(&v_pick, "pick"), &[cell_load(&v_before, "before"), cell_load(&v_after, "after")]));
    }
    v_list(items)
} };
}
cell_store(&v_bound, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
cell_store(&v_numeric_bound, py_and(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion._is_number"), "_is_number"), &[cell_load(&v_bound, "bound")]), { let v_bound = v_bound.clone(); move || py_call_method_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.math"), "math"), "isfinite", &[cell_load(&v_bound, "bound")]) }));
cell_store(&v_string_bound, py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_bound, "bound"), py_builtin("str")]));
if py_truthy(&v_bool(!py_truthy(&py_or(&cell_load(&v_numeric_bound, "numeric_bound"), { let v_string_bound = v_string_bound.clone(); move || cell_load(&v_string_bound, "string_bound") })))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の境界は有限の数値か文字列で書いてください"]))]));
}
let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_orderable_dict_values", &[cell_load(&v_items, "items"), cell_load(&v_line, "line"), cell_load(&v_name, "name")]);
if py_truthy(&cell_load(&v_items, "items")) {
    cell_store(&v_values_are_numeric, py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion._is_number"), "_is_number"), &[py_subscript(&py_subscript(&cell_load(&v_items, "items"), &v_int(0)), &v_int(1))]));
    if py_truthy(&v_bool(!py_eq(&cell_load(&v_values_are_numeric, "values_are_numeric"), &cell_load(&v_numeric_bound, "numeric_bound")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の境界は値と同じ種類で書いてください"]))]));
    }
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_values_at_least")))) {
    return py_call_no_kw(&py_builtin("sum"), &[{ let v_items = v_items.clone(); let v_bound = v_bound.clone(); {
    let v__ = cell(v_unbound());
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_items, "items")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t189_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v__ = v__.clone(); let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t189_pull = t189_pull.clone(); let v_items = v_items.clone(); let v_bound = v_bound.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t190_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t190_item) = t190_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t191_unpack = py_unpack(&t190_item, 2);
                cell_store(&v__, t191_unpack[0].clone());
                cell_store(&v_value, t191_unpack[1].clone());
                if !(py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_value, "value"), &cell_load(&v_bound, "bound"))))) { continue; }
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
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_values_at_most")))) {
    return py_call_no_kw(&py_builtin("sum"), &[{ let v_items = v_items.clone(); let v_bound = v_bound.clone(); {
    let v__ = cell(v_unbound());
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_items, "items")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t192_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v__ = v__.clone(); let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t192_pull = t192_pull.clone(); let v_items = v_items.clone(); let v_bound = v_bound.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t193_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t193_item) = t193_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t194_unpack = py_unpack(&t193_item, 2);
                cell_store(&v__, t194_unpack[0].clone());
                cell_store(&v_value, t194_unpack[1].clone());
                if !(py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_value, "value"), &cell_load(&v_bound, "bound"))))) { continue; }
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
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("entries_above_values"), v_str("values_above_values")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_selected, { let v_items = v_items.clone(); let v_bound = v_bound.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t195_iter = py_iterate(&cell_load(&v_items, "items"));
    loop {
        let Some(t196_item) = py_iter_next(&t195_iter) else { break; };
        cell_store(&v_item, t196_item);
        if py_truthy(&v_bool(py_compare_op(">", &py_subscript(&cell_load(&v_item, "item"), &v_int(1)), &cell_load(&v_bound, "bound")))) {
            items.push(cell_load(&v_item, "item"));
        }
    }
    v_list(items)
} });
} else {
    cell_store(&v_selected, { let v_items = v_items.clone(); let v_bound = v_bound.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t197_iter = py_iterate(&cell_load(&v_items, "items"));
    loop {
        let Some(t198_item) = py_iter_next(&t197_iter) else { break; };
        cell_store(&v_item, t198_item);
        if py_truthy(&v_bool(py_compare_op("<", &py_subscript(&cell_load(&v_item, "item"), &v_int(1)), &cell_load(&v_bound, "bound")))) {
            items.push(cell_load(&v_item, "item"));
        }
    }
    v_list(items)
} });
}
if py_truthy(&py_call_method_no_kw(&cell_load(&v_name, "name"), "startswith", &[v_str("entries_")])) {
    return py_call_no_kw(&py_builtin("dict"), &[cell_load(&v_selected, "selected")]);
}
return { let v_selected = v_selected.clone(); {
    let v__ = cell(v_unbound());
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t199_iter = py_iterate(&cell_load(&v_selected, "selected"));
    loop {
        let Some(t200_item) = py_iter_next(&t199_iter) else { break; };
        let t201_unpack = py_unpack(&t200_item, 2);
        cell_store(&v__, t201_unpack[0].clone());
        cell_store(&v_value, t201_unpack[1].clone());
        items.push(cell_load(&v_value, "value"));
    }
    v_list(items)
} };
})), ("_require_orderable_dict_values", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t202_bound = py_bind("_require_orderable_dict_values", &["items", "line", "name"], vec![], &[], vec![], args, kwargs);
let v_items = cell(t202_bound[0].clone());
let v_line = cell(t202_bound[1].clone());
let v_name = cell(t202_bound[2].clone());
let v_values = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_values, { let v_items = v_items.clone(); {
    let v__ = cell(v_unbound());
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t203_iter = py_iterate(&cell_load(&v_items, "items"));
    loop {
        let Some(t204_item) = py_iter_next(&t203_iter) else { break; };
        let t205_unpack = py_unpack(&t204_item, 2);
        cell_store(&v__, t205_unpack[0].clone());
        cell_store(&v_value, t205_unpack[1].clone());
        items.push(cell_load(&v_value, "value"));
    }
    v_list(items)
} });
if py_truthy(&v_bool(!py_truthy(&py_or(&py_call_no_kw(&py_builtin("all"), &[{ let v_values = v_values.clone(); {
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_values, "values")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t208_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t208_pull = t208_pull.clone(); let v_values = v_values.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t209_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t209_item) = t209_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_value, t209_item);
                return Some(py_and(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion._is_number"), "_is_number"), &[cell_load(&v_value, "value")]), { let v_value = v_value.clone(); move || py_call_method_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.math"), "math"), "isfinite", &[cell_load(&v_value, "value")]) }));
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
} }]), { let v_values = v_values.clone(); move || py_call_no_kw(&py_builtin("all"), &[{ let v_values = v_values.clone(); {
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_values, "values")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t206_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t206_pull = t206_pull.clone(); let v_values = v_values.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t207_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t207_item) = t207_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_value, t207_item);
                return Some(py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("str")]));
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
} }]) })))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは値が有限の数値だけか文字列だけの辞書です"]))]));
}
v_none()
})), ("_round_dict_value", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t210_bound = py_bind("_round_dict_value", &["value", "digits", "line"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t210_bound[0].clone());
let v_digits = cell(t210_bound[1].clone());
let v_line = cell(t210_bound[2].clone());
let v_context = cell(v_unbound());
let v_decimal_value = cell(v_unbound());
let v_precision = cell(v_unbound());
let v_result = cell(v_unbound());
let v_rounded = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("int")]), { let v_digits = v_digits.clone(); move || v_bool(py_compare_op(">=", &cell_load(&v_digits, "digits"), &v_int(0))) })) {
    return cell_load(&v_value, "value");
}
cell_store(&v_decimal_value, py_cond(py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("int")])), { let v_value = v_value.clone(); move || py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.Decimal"), "Decimal"), &[cell_load(&v_value, "value")]) }, { let v_value = v_value.clone(); move || py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.Decimal"), "Decimal"), &[py_call_no_kw(&py_builtin("str"), &[cell_load(&v_value, "value")])]) }));
cell_store(&v_precision, py_call_no_kw(&py_builtin("max"), &[v_int(50), py_bin_op("+", &py_bin_op("+", &py_call_no_kw(&py_builtin("len"), &[py_attr(&py_call_method_no_kw(&cell_load(&v_decimal_value, "decimal_value"), "as_tuple", &[]), "digits")]), &py_call_no_kw(&py_builtin("abs"), &[cell_load(&v_digits, "digits")])), &v_int(10)), py_cond(py_truthy(&cell_load(&v_decimal_value, "decimal_value")), { let v_decimal_value = v_decimal_value.clone(); let v_digits = v_digits.clone(); move || py_bin_op("+", &py_bin_op("+", &py_call_method_no_kw(&cell_load(&v_decimal_value, "decimal_value"), "adjusted", &[]), &py_call_no_kw(&py_builtin("abs"), &[cell_load(&v_digits, "digits")])), &v_int(10)) }, move || v_int(50))]));
let t211_mgr = py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.localcontext"), "localcontext"), &[]);
let t212_entered = py_with_enter(&t211_mgr);
cell_store(&v_context, t212_entered);
let t213_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_context = v_context.clone(); let v_precision = v_precision.clone(); let v_rounded = v_rounded.clone(); let v_decimal_value = v_decimal_value.clone(); let v_digits = v_digits.clone(); move || {
    py_set_attr(&cell_load(&v_context, "context"), "prec", cell_load(&v_precision, "precision"));
    cell_store(&v_rounded, py_call_method(&cell_load(&v_decimal_value, "decimal_value"), "quantize", &[py_call_method_no_kw(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.Decimal"), "Decimal"), &[v_int(1)]), "scaleb", &[py_unary("-", &cell_load(&v_digits, "digits"))])], &py_kwargs(vec![(Some("rounding"), py_load_global(&g_get("_evaluator_dict_expansion.ROUND_HALF_UP"), "ROUND_HALF_UP"))])));
} }));
match t213_result {
    Ok(()) => { py_with_exit(&t211_mgr, None); }
    Err(t214_payload) => {
        match t214_payload.downcast::<Value>() {
            Ok(boxed) => {
                if !py_with_exit(&t211_mgr, Some(&*boxed)) {
                    py_raise_value(*boxed);
                }
            }
            Err(payload) => {
                py_with_exit(&t211_mgr, None);
                std::panic::resume_unwind(payload);
            }
        }
    }
}
if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_digits, "digits"), &v_int(0)))) {
    return py_call_no_kw(&py_builtin("int"), &[cell_load(&v_rounded, "rounded")]);
}
cell_store(&v_result, py_call_no_kw(&py_builtin("float"), &[cell_load(&v_rounded, "rounded")]));
if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": round_values の結果が大きすぎます"]))]));
}
return cell_load(&v_result, "result");
})), ("_map_keys_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t215_bound = py_bind("_map_keys_builtin", &["target", "operation", "line"], vec![], &[], vec![], args, kwargs);
let v_target = cell(t215_bound[0].clone());
let v_operation = cell(t215_bound[1].clone());
let v_line = cell(t215_bound[2].clone());
let v_self = cell(self_value.clone());
let v_key = cell(v_unbound());
let v_new_key = cell(v_unbound());
let v_result = cell(v_unbound());
let v_value = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(!py_contains(&v_tuple(vec![v_str("upper"), v_str("lower"), v_str("trim")]), &cell_load(&v_operation, "operation")))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": map_keys の変換は \"upper\" / \"lower\" / \"trim\" のどれかで書いてください"]))]));
}
cell_store(&v_result, py_dict_literal(vec![]));
let t216_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_target, "target"), "items", &[]));
loop {
    let Some(t218_item) = py_iter_next(&t216_iter) else { break; };
    let t219_unpack = py_unpack(&t218_item, 2);
    cell_store(&v_key, t219_unpack[0].clone());
    cell_store(&v_value, t219_unpack[1].clone());
    if py_truthy(&v_bool(py_eq(&cell_load(&v_operation, "operation"), &v_str("upper")))) {
        cell_store(&v_new_key, py_call_method_no_kw(&cell_load(&v_key, "key"), "upper", &[]));
    } else {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_operation, "operation"), &v_str("lower")))) {
            cell_store(&v_new_key, py_call_method_no_kw(&cell_load(&v_key, "key"), "lower", &[]));
        } else {
            cell_store(&v_new_key, py_call_method_no_kw(&cell_load(&v_key, "key"), "strip", &[]));
        }
    }
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_new_key, "new_key")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": map_keys のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' は変換すると空になります"]))]));
    }
    if py_truthy(&v_bool(py_contains(&cell_load(&v_result, "result"), &cell_load(&v_new_key, "new_key")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": map_keys の新しいキー '", &py_fstr_value(&cell_load(&v_new_key, "new_key"), 0, ""), "' が重なっています"]))]));
    }
    py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_new_key, "new_key"), &cell_load(&v_value, "value"));
}
return cell_load(&v_result, "result");
})), ("_unflatten_dict", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t220_bound = py_bind("_unflatten_dict", &["target", "separator", "line"], vec![], &[], vec![], args, kwargs);
let v_target = cell(t220_bound[0].clone());
let v_separator = cell(t220_bound[1].clone());
let v_line = cell(t220_bound[2].clone());
let v_created = cell(v_unbound());
let v_current = cell(v_unbound());
let v_existing = cell(v_unbound());
let v_key = cell(v_unbound());
let v_last = cell(v_unbound());
let v_nested = cell(v_unbound());
let v_part = cell(v_unbound());
let v_parts = cell(v_unbound());
let v_result = cell(v_unbound());
let v_value = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_result, py_dict_literal(vec![]));
cell_store(&v_created, py_call_no_kw(&py_builtin("set"), &[]));
let t221_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_target, "target"), "items", &[]));
loop {
    let Some(t223_item) = py_iter_next(&t221_iter) else { break; };
    let t224_unpack = py_unpack(&t223_item, 2);
    cell_store(&v_key, t224_unpack[0].clone());
    cell_store(&v_value, t224_unpack[1].clone());
    cell_store(&v_parts, py_call_method_no_kw(&cell_load(&v_key, "key"), "split", &[cell_load(&v_separator, "separator")]));
    if py_truthy(&py_call_no_kw(&py_builtin("any"), &[{ let v_parts = v_parts.clone(); {
    let v_part = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_parts, "parts")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t225_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_part = v_part.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t225_pull = t225_pull.clone(); let v_parts = v_parts.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t226_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t226_item) = t226_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_part, t226_item);
                return Some(v_bool(!py_truthy(&cell_load(&v_part, "part"))));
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
} }])) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": unflatten_dict のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' に空の部分があります"]))]));
    }
    cell_store(&v_current, cell_load(&v_result, "result"));
    let t227_iter = py_iterate(&py_subscript(&cell_load(&v_parts, "parts"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_unary("-", &v_int(1)), step: v_none() }))));
    loop {
        let Some(t229_item) = py_iter_next(&t227_iter) else { break; };
        cell_store(&v_part, t229_item);
        cell_store(&v_existing, py_call_method_no_kw(&cell_load(&v_current, "current"), "get", &[cell_load(&v_part, "part")]));
        if py_truthy(&v_bool(!py_contains(&cell_load(&v_current, "current"), &cell_load(&v_part, "part")))) {
            cell_store(&v_nested, py_dict_literal(vec![]));
            py_set_item(&cell_load(&v_current, "current"), &cell_load(&v_part, "part"), &cell_load(&v_nested, "nested"));
            let _ = py_call_method_no_kw(&cell_load(&v_created, "created"), "add", &[py_call_no_kw(&py_builtin("id"), &[cell_load(&v_nested, "nested")])]);
            cell_store(&v_current, cell_load(&v_nested, "nested"));
        } else {
            if py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_existing, "existing"), py_builtin("dict")]), { let v_existing = v_existing.clone(); let v_created = v_created.clone(); move || v_bool(py_contains(&cell_load(&v_created, "created"), &py_call_no_kw(&py_builtin("id"), &[cell_load(&v_existing, "existing")]))) })) {
                cell_store(&v_current, cell_load(&v_existing, "existing"));
            } else {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": unflatten_dict のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' が他のキーと衝突しています"]))]));
            }
        }
    }
    cell_store(&v_last, py_subscript(&cell_load(&v_parts, "parts"), &py_unary("-", &v_int(1))));
    if py_truthy(&v_bool(py_contains(&cell_load(&v_current, "current"), &cell_load(&v_last, "last")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": unflatten_dict のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' が他のキーと衝突しています"]))]));
    }
    py_set_item(&cell_load(&v_current, "current"), &cell_load(&v_last, "last"), &cell_load(&v_value, "value"));
}
return cell_load(&v_result, "result");
})), ("_ranked_entries_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t230_bound = py_bind("_ranked_entries_builtin", &["name", "target", "count_value", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t230_bound[0].clone());
let v_target = cell(t230_bound[1].clone());
let v_count_value = cell(t230_bound[2].clone());
let v_line = cell(t230_bound[3].clone());
let v_self = cell(self_value.clone());
let v_count = cell(v_unbound());
let v_kinds = cell(v_unbound());
let v_ordered = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_count, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[cell_load(&v_count_value, "count_value"), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("個数")]));
if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(0)))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の個数は 0 以上で書いてください"]))]));
}
if py_truthy(&py_or(&v_bool(py_eq(&cell_load(&v_count, "count"), &v_int(0))), { let v_target = v_target.clone(); move || v_bool(!py_truthy(&cell_load(&v_target, "target"))) })) {
    return v_list(vec![]);
}
cell_store(&v_kinds, { let v_target = v_target.clone(); {
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t231_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_target, "target"), "values", &[]));
    loop {
        let Some(t232_item) = py_iter_next(&t231_iter) else { break; };
        cell_store(&v_value, t232_item);
        if py_truthy(&py_or(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion._is_number"), "_is_number"), &[cell_load(&v_value, "value")]), { let v_value = v_value.clone(); move || py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("str")]) })) {
            items.push(py_cond(py_truthy(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion._is_number"), "_is_number"), &[cell_load(&v_value, "value")])), move || v_str("数値"), move || v_str("文字列")));
        }
    }
    py_to_set(&items)
} });
if py_truthy(&py_or(&v_bool(!py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_kinds, "kinds")]), &v_int(1))), { let v_target = v_target.clone(); move || py_call_no_kw(&py_builtin("any"), &[{ let v_target = v_target.clone(); {
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_method_no_kw(&cell_load(&v_target, "target"), "values", &[])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t233_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t233_pull = t233_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t234_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t234_item) = t234_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_value, t234_item);
                return Some(v_bool(!py_truthy(&py_or(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion._is_number"), "_is_number"), &[cell_load(&v_value, "value")]), { let v_value = v_value.clone(); move || py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("str")]) }))));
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
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは値が数値だけ・文字列だけの辞書です"]))]));
}
if py_truthy(&py_and(&v_bool(py_eq(&cell_load(&v_kinds, "kinds"), &py_set_literal(vec![v_str("数値")]))), { let v_target = v_target.clone(); move || py_call_no_kw(&py_builtin("any"), &[{ let v_target = v_target.clone(); {
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_method_no_kw(&cell_load(&v_target, "target"), "values", &[])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t235_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t235_pull = t235_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t236_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t236_item) = t236_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_value, t236_item);
                if !(py_truthy(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion._is_number"), "_is_number"), &[cell_load(&v_value, "value")]))) { continue; }
                return Some(v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.math"), "math"), "isfinite", &[cell_load(&v_value, "value")]))));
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
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の値は有限の数値で書いてください"]))]));
}
cell_store(&v_ordered, py_call(&py_builtin("sorted"), &[py_call_method_no_kw(&cell_load(&v_target, "target"), "items", &[])], &py_kwargs(vec![(Some("key"), py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t237_bound = py_bind("<lambda>", &["item"], vec![], &[], vec![], args, kwargs);
let v_item = cell(t237_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
return py_subscript(&cell_load(&v_item, "item"), &v_int(1));
})), (Some("reverse"), v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("top_entries"))))])));
return { let v_ordered = v_ordered.clone(); let v_count = v_count.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t238_iter = py_iterate(&py_subscript(&cell_load(&v_ordered, "ordered"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_count, "count"), step: v_none() }))));
    loop {
        let Some(t239_item) = py_iter_next(&t238_iter) else { break; };
        let t240_unpack = py_unpack(&t239_item, 2);
        cell_store(&v_key, t240_unpack[0].clone());
        cell_store(&v_value, t240_unpack[1].clone());
        items.push(py_dict_literal(vec![(Some(v_str("key")), cell_load(&v_key, "key")), (Some(v_str("value")), cell_load(&v_value, "value"))]));
    }
    v_list(items)
} };
})), ("_require_path_keys", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t241_bound = py_bind("_require_path_keys", &["name", "path", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t241_bound[0].clone());
let v_path = cell(t241_bound[1].clone());
let v_line = cell(t241_bound[2].clone());
let v_index = cell(v_unbound());
let v_key = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_path, "path"), py_builtin("list")]))), { let v_path = v_path.clone(); move || v_bool(!py_truthy(&cell_load(&v_path, "path"))) })) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のパスは空でない文字列のリストで書いてください"]))]));
}
let t242_iter = py_iterate(&py_call(&py_builtin("enumerate"), &[cell_load(&v_path, "path")], &py_kwargs(vec![(Some("start"), v_int(1))])));
loop {
    let Some(t244_item) = py_iter_next(&t242_iter) else { break; };
    let t245_unpack = py_unpack(&t244_item, 2);
    cell_store(&v_index, t245_unpack[0].clone());
    cell_store(&v_key, t245_unpack[1].clone());
    if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_key, "key"), py_builtin("str")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のパスの ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 番目は文字列で書いてください"]))]));
    }
}
return py_call_no_kw(&py_builtin("list"), &[cell_load(&v_path, "path")]);
})), ("_set_path_dict", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t246_bound = py_bind("_set_path_dict", &["target", "path", "value", "line"], vec![], &[], vec![], args, kwargs);
let v_target = cell(t246_bound[0].clone());
let v_path = cell(t246_bound[1].clone());
let v_value = cell(t246_bound[2].clone());
let v_line = cell(t246_bound[3].clone());
let v_self = cell(self_value.clone());
let v_existing = cell(v_unbound());
let v_key = cell(v_unbound());
let v_result = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_result, py_call_no_kw(&py_builtin("dict"), &[cell_load(&v_target, "target")]));
cell_store(&v_key, py_subscript(&cell_load(&v_path, "path"), &v_int(0)));
if py_truthy(&v_bool(py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_path, "path")]), &v_int(1)))) {
    py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"), &cell_load(&v_value, "value"));
    return cell_load(&v_result, "result");
}
cell_store(&v_existing, py_call_method_no_kw(&cell_load(&v_target, "target"), "get", &[cell_load(&v_key, "key")]));
if py_truthy(&v_bool(!py_contains(&cell_load(&v_target, "target"), &cell_load(&v_key, "key")))) {
    cell_store(&v_existing, py_dict_literal(vec![]));
} else {
    if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_existing, "existing"), py_builtin("dict")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": set_path のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の手前は辞書ではありません"]))]));
    }
}
py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_set_path_dict", &[cell_load(&v_existing, "existing"), py_subscript(&cell_load(&v_path, "path"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))), cell_load(&v_value, "value"), cell_load(&v_line, "line")]));
return cell_load(&v_result, "result");
})), ("_remove_path_dict", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t247_bound = py_bind("_remove_path_dict", &["target", "path", "line"], vec![], &[], vec![], args, kwargs);
let v_target = cell(t247_bound[0].clone());
let v_path = cell(t247_bound[1].clone());
let v_line = cell(t247_bound[2].clone());
let v_self = cell(self_value.clone());
let v_existing = cell(v_unbound());
let v_key = cell(v_unbound());
let v_result = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_key, py_subscript(&cell_load(&v_path, "path"), &v_int(0)));
if py_truthy(&v_bool(!py_contains(&cell_load(&v_target, "target"), &cell_load(&v_key, "key")))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": キー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' は辞書にありません", &py_fstr_value(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion._suggestion"), "_suggestion"), &[cell_load(&v_key, "key"), cell_load(&v_target, "target")]), 0, "")]))]));
}
cell_store(&v_result, py_call_no_kw(&py_builtin("dict"), &[cell_load(&v_target, "target")]));
if py_truthy(&v_bool(py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_path, "path")]), &v_int(1)))) {
    py_del_item(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"));
    return cell_load(&v_result, "result");
}
cell_store(&v_existing, py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_key, "key")));
if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_existing, "existing"), py_builtin("dict")])))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": remove_path のキー '", &py_fstr_value(&py_subscript(&cell_load(&v_path, "path"), &v_int(1)), 0, ""), "' の手前は辞書ではありません"]))]));
}
py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_remove_path_dict", &[cell_load(&v_existing, "existing"), py_subscript(&cell_load(&v_path, "path"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))), cell_load(&v_line, "line")]));
return cell_load(&v_result, "result");
})), ("_numeric_dict_values", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t248_bound = py_bind("_numeric_dict_values", &["target", "line", "name"], vec![], &[], vec![], args, kwargs);
let v_target = cell(t248_bound[0].clone());
let v_line = cell(t248_bound[1].clone());
let v_name = cell(t248_bound[2].clone());
let v_key = cell(v_unbound());
let v_numbers = cell(v_unbound());
let v_value = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_numbers, py_dict_literal(vec![]));
let t249_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_target, "target"), "items", &[]));
loop {
    let Some(t251_item) = py_iter_next(&t249_iter) else { break; };
    let t252_unpack = py_unpack(&t251_item, 2);
    cell_store(&v_key, t252_unpack[0].clone());
    cell_store(&v_value, t252_unpack[1].clone());
    if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion._is_number"), "_is_number"), &[cell_load(&v_value, "value")]))), { let v_value = v_value.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.math"), "math"), "isfinite", &[cell_load(&v_value, "value")]))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の値は有限の数値で書いてください"]))]));
    }
    py_set_item(&cell_load(&v_numbers, "numbers"), &cell_load(&v_key, "key"), &cell_load(&v_value, "value"));
}
return cell_load(&v_numbers, "numbers");
})), ("_extreme_entry_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t253_bound = py_bind("_extreme_entry_builtin", &["name", "target", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t253_bound[0].clone());
let v_target = cell(t253_bound[1].clone());
let v_line = cell(t253_bound[2].clone());
let v_self = cell(self_value.clone());
let v_key = cell(v_unbound());
let v_kinds = cell(v_unbound());
let v_pick = cell(v_unbound());
let v_value = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(!py_truthy(&cell_load(&v_target, "target")))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 空の辞書の", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), "は取り出せません"]))]));
}
cell_store(&v_kinds, { let v_target = v_target.clone(); {
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t254_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_target, "target"), "values", &[]));
    loop {
        let Some(t255_item) = py_iter_next(&t254_iter) else { break; };
        cell_store(&v_value, t255_item);
        if py_truthy(&py_or(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion._is_number"), "_is_number"), &[cell_load(&v_value, "value")]), { let v_value = v_value.clone(); move || py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("str")]) })) {
            items.push(py_cond(py_truthy(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion._is_number"), "_is_number"), &[cell_load(&v_value, "value")])), move || v_str("数値"), move || v_str("文字列")));
        }
    }
    py_to_set(&items)
} });
if py_truthy(&py_or(&v_bool(!py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_kinds, "kinds")]), &v_int(1))), { let v_target = v_target.clone(); move || py_call_no_kw(&py_builtin("any"), &[{ let v_target = v_target.clone(); {
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_method_no_kw(&cell_load(&v_target, "target"), "values", &[])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t256_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t256_pull = t256_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t257_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t257_item) = t257_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_value, t257_item);
                return Some(v_bool(!py_truthy(&py_or(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion._is_number"), "_is_number"), &[cell_load(&v_value, "value")]), { let v_value = v_value.clone(); move || py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("str")]) }))));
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
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは値が数値だけ・文字列だけの辞書です"]))]));
}
if py_truthy(&py_and(&v_bool(py_eq(&cell_load(&v_kinds, "kinds"), &py_set_literal(vec![v_str("数値")]))), { let v_target = v_target.clone(); move || py_call_no_kw(&py_builtin("any"), &[{ let v_target = v_target.clone(); {
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_method_no_kw(&cell_load(&v_target, "target"), "values", &[])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t258_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t258_pull = t258_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t259_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t259_item) = t259_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_value, t259_item);
                if !(py_truthy(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion._is_number"), "_is_number"), &[cell_load(&v_value, "value")]))) { continue; }
                return Some(v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.math"), "math"), "isfinite", &[cell_load(&v_value, "value")]))));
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
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の値は有限の数値で書いてください"]))]));
}
cell_store(&v_pick, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("min_entry")))), move || py_builtin("min"), move || py_builtin("max")));
let t261_unpack = py_unpack(&py_call(&cell_load(&v_pick, "pick"), &[py_call_method_no_kw(&cell_load(&v_target, "target"), "items", &[])], &py_kwargs(vec![(Some("key"), py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t260_bound = py_bind("<lambda>", &["item"], vec![], &[], vec![], args, kwargs);
let v_item = cell(t260_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
return py_subscript(&cell_load(&v_item, "item"), &v_int(1));
}))])), 2);
cell_store(&v_key, t261_unpack[0].clone());
cell_store(&v_value, t261_unpack[1].clone());
return py_dict_literal(vec![(Some(v_str("key")), cell_load(&v_key, "key")), (Some(v_str("value")), cell_load(&v_value, "value"))]);
})), ("_deep_merge_dicts", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t262_bound = py_bind("_deep_merge_dicts", &["target", "other"], vec![], &[], vec![], args, kwargs);
let v_target = cell(t262_bound[0].clone());
let v_other = cell(t262_bound[1].clone());
let v_self = cell(self_value.clone());
let v_key = cell(v_unbound());
let v_result = cell(v_unbound());
let v_value = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_result, py_dict_literal(vec![]));
let t263_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_target, "target"), "items", &[]));
loop {
    let Some(t265_item) = py_iter_next(&t263_iter) else { break; };
    let t266_unpack = py_unpack(&t265_item, 2);
    cell_store(&v_key, t266_unpack[0].clone());
    cell_store(&v_value, t266_unpack[1].clone());
    if py_truthy(&v_bool(!py_contains(&cell_load(&v_other, "other"), &cell_load(&v_key, "key")))) {
        py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"), &cell_load(&v_value, "value"));
    } else {
        if py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("dict")]), { let v_other = v_other.clone(); let v_key = v_key.clone(); move || py_call_no_kw(&py_builtin("isinstance"), &[py_subscript(&cell_load(&v_other, "other"), &cell_load(&v_key, "key")), py_builtin("dict")]) })) {
            py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_deep_merge_dicts", &[cell_load(&v_value, "value"), py_subscript(&cell_load(&v_other, "other"), &cell_load(&v_key, "key"))]));
        } else {
            py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"), &py_subscript(&cell_load(&v_other, "other"), &cell_load(&v_key, "key")));
        }
    }
}
let t267_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_other, "other"), "items", &[]));
loop {
    let Some(t269_item) = py_iter_next(&t267_iter) else { break; };
    let t270_unpack = py_unpack(&t269_item, 2);
    cell_store(&v_key, t270_unpack[0].clone());
    cell_store(&v_value, t270_unpack[1].clone());
    if py_truthy(&v_bool(!py_contains(&cell_load(&v_target, "target"), &cell_load(&v_key, "key")))) {
        py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"), &cell_load(&v_value, "value"));
    }
}
return cell_load(&v_result, "result");
})), ("_flatten_dict_into", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t271_bound = py_bind("_flatten_dict_into", &["target", "prefix", "separator", "result", "line"], vec![], &[], vec![], args, kwargs);
let v_target = cell(t271_bound[0].clone());
let v_prefix = cell(t271_bound[1].clone());
let v_separator = cell(t271_bound[2].clone());
let v_result = cell(t271_bound[3].clone());
let v_line = cell(t271_bound[4].clone());
let v_self = cell(self_value.clone());
let v_flat_key = cell(v_unbound());
let v_key = cell(v_unbound());
let v_value = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
let t272_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_target, "target"), "items", &[]));
loop {
    let Some(t274_item) = py_iter_next(&t272_iter) else { break; };
    let t275_unpack = py_unpack(&t274_item, 2);
    cell_store(&v_key, t275_unpack[0].clone());
    cell_store(&v_value, t275_unpack[1].clone());
    cell_store(&v_flat_key, py_cond(py_truthy(&v_bool(!py_truthy(&cell_load(&v_prefix, "prefix")))), { let v_prefix = v_prefix.clone(); let v_key = v_key.clone(); move || py_bin_op("+", &cell_load(&v_prefix, "prefix"), &cell_load(&v_key, "key")) }, { let v_prefix = v_prefix.clone(); let v_separator = v_separator.clone(); let v_key = v_key.clone(); move || py_bin_op("+", &py_bin_op("+", &cell_load(&v_prefix, "prefix"), &cell_load(&v_separator, "separator")), &cell_load(&v_key, "key")) }));
    if py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("dict")]), { let v_value = v_value.clone(); move || cell_load(&v_value, "value") })) {
        let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_flatten_dict_into", &[cell_load(&v_value, "value"), cell_load(&v_flat_key, "flat_key"), cell_load(&v_separator, "separator"), cell_load(&v_result, "result"), cell_load(&v_line, "line")]);
    } else {
        if py_truthy(&v_bool(py_contains(&cell_load(&v_result, "result"), &cell_load(&v_flat_key, "flat_key")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": flatten_dict のキー '", &py_fstr_value(&cell_load(&v_flat_key, "flat_key"), 0, ""), "' が重なっています"]))]));
        } else {
            py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_flat_key, "flat_key"), &cell_load(&v_value, "value"));
        }
    }
}
v_none()
}))], t1_class_vars.clone());
    g_set("_evaluator_dict_expansion._DictExpansionMixin", t276_class);
}
