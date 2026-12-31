// 📌 生成コード: src/asl/_evaluator_dict_expansion.py から gen.py で変換（手編集しない）
#![allow(unused_variables, unused_mut, dead_code)]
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
    let t299_class = py_make_class("_DictExpansionMixin", vec![], vec![("_dict_expansion8_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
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
py_run_func({ let v_counts = v_counts.clone(); let v_descending = v_descending.clone(); let v_key = v_key.clone(); let v_labels = v_labels.clone(); let v_largest = v_largest.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_new_key = v_new_key.clone(); let v_numbers = v_numbers.clone(); let v_old_key = v_old_key.clone(); let v_ordered = v_ordered.clone(); let v_pattern = v_pattern.clone(); let v_result = v_result.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_total = v_total.clone(); let v_type_name = v_type_name.clone(); let v_value = v_value.clone(); let v_values = v_values.clone(); move || {
    cell_store(&v_target, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_dict"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("keys_starting_with"), v_str("keys_ending_with"), v_str("keys_containing")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_pattern, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
        cell_store(&v_labels, py_dict_literal(vec![(Some(v_str("keys_starting_with")), v_str("接頭辞")), (Some(v_str("keys_ending_with")), v_str("接尾辞")), (Some(v_str("keys_containing")), v_str("部分"))]));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_pattern, "pattern"), py_builtin("str")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の", &py_fstr_value(&py_subscript(&cell_load(&v_labels, "labels"), &cell_load(&v_name, "name")), 0, ""), "は文字列で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("keys_starting_with")))) {
            signal_return({ let v_target = v_target.clone(); let v_pattern = v_pattern.clone(); {
    let v_key = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t3_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t4_item) = py_iter_next(&t3_iter) else { break; };
        cell_store(&v_key, t4_item);
        if py_truthy(&py_call(&py_attr(&cell_load(&v_key, "key"), "startswith"), &vec![cell_load(&v_pattern, "pattern")], &Vec::new())) {
            items.push(cell_load(&v_key, "key"));
        }
    }
    v_list(items)
} });
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("keys_ending_with")))) {
            signal_return({ let v_target = v_target.clone(); let v_pattern = v_pattern.clone(); {
    let v_key = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t5_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t6_item) = py_iter_next(&t5_iter) else { break; };
        cell_store(&v_key, t6_item);
        if py_truthy(&py_call(&py_attr(&cell_load(&v_key, "key"), "endswith"), &vec![cell_load(&v_pattern, "pattern")], &Vec::new())) {
            items.push(cell_load(&v_key, "key"));
        }
    }
    v_list(items)
} });
        }
        signal_return({ let v_target = v_target.clone(); let v_pattern = v_pattern.clone(); {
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
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("rename_key")))) {
        cell_store(&v_old_key, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_key"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_new_key, py_subscript(&cell_load(&v_values, "values"), &v_int(2)));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_new_key, "new_key"), py_builtin("str")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": rename_key の新しい名前は文字列で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool((!py_contains(&cell_load(&v_target, "target"), &cell_load(&v_old_key, "old_key"))))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": キー '", &py_fstr_value(&cell_load(&v_old_key, "old_key"), 0, ""), "' は辞書にありません"]))], &Vec::new()));
        }
        if py_truthy(&py_and(&v_bool((!py_eq(&cell_load(&v_new_key, "new_key"), &cell_load(&v_old_key, "old_key")))), { let v_new_key = v_new_key.clone(); let v_target = v_target.clone(); move || v_bool(py_contains(&cell_load(&v_target, "target"), &cell_load(&v_new_key, "new_key"))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": rename_key の新しいキー '", &py_fstr_value(&cell_load(&v_new_key, "new_key"), 0, ""), "' が重なっています"]))], &Vec::new()));
        }
        signal_return({ let v_target = v_target.clone(); let v_old_key = v_old_key.clone(); let v_new_key = v_new_key.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let result = v_dict();
    let t9_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_target, "target"), "items"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t10_item) = py_iter_next(&t9_iter) else { break; };
        let t11_unpack = py_unpack(&t10_item, 2);
        cell_store(&v_key, t11_unpack[0].clone());
        cell_store(&v_value, t11_unpack[1].clone());
        py_dict_set(&result, &py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_key, "key"), &cell_load(&v_old_key, "old_key")))), { let v_new_key = v_new_key.clone(); move || cell_load(&v_new_key, "new_key") }, { let v_key = v_key.clone(); move || cell_load(&v_key, "key") }), &cell_load(&v_value, "value"));
    }
    result
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("put_if_absent")))) {
        cell_store(&v_key, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_key"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_result, py_call(&py_builtin("dict"), &vec![cell_load(&v_target, "target")], &Vec::new()));
        if py_truthy(&v_bool((!py_contains(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"))))) {
            py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"), &py_subscript(&cell_load(&v_values, "values"), &v_int(2)));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("replace_dict_value")))) {
        signal_return({ let v_target = v_target.clone(); let v_self = v_self.clone(); let v_values = v_values.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let result = v_dict();
    let t12_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_target, "target"), "items"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t13_item) = py_iter_next(&t12_iter) else { break; };
        let t14_unpack = py_unpack(&t13_item, 2);
        cell_store(&v_key, t14_unpack[0].clone());
        cell_store(&v_value, t14_unpack[1].clone());
        py_dict_set(&result, &cell_load(&v_key, "key"), &py_cond(py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_equal"), &vec![cell_load(&v_value, "value"), py_subscript(&cell_load(&v_values, "values"), &v_int(1)), py_call(&py_builtin("set"), &Vec::new(), &Vec::new())], &Vec::new())), { let v_values = v_values.clone(); move || py_subscript(&cell_load(&v_values, "values"), &v_int(2)) }, { let v_value = v_value.clone(); move || cell_load(&v_value, "value") }));
    }
    result
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("drop_type")))) {
        cell_store(&v_type_name, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
        if py_truthy(&v_bool((!py_contains(&v_tuple(vec![v_str("数値"), v_str("文字列"), v_str("真偽値"), v_str("リスト"), v_str("辞書")]), &cell_load(&v_type_name, "type_name"))))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": drop_type の型は \"数値\" / \"文字列\" / \"真偽値\" / \"リスト\" / \"辞書\" のどれかで書いてください"]))], &Vec::new()));
        }
        signal_return({ let v_target = v_target.clone(); let v_self = v_self.clone(); let v_type_name = v_type_name.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let result = v_dict();
    let t15_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_target, "target"), "items"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t16_item) = py_iter_next(&t15_iter) else { break; };
        let t17_unpack = py_unpack(&t16_item, 2);
        cell_store(&v_key, t17_unpack[0].clone());
        cell_store(&v_value, t17_unpack[1].clone());
        if py_truthy(&v_bool((!py_eq(&py_call(&py_attr(&cell_load(&v_self, "self"), "_type_builtin"), &vec![v_str("type_of"), cell_load(&v_value, "value")], &Vec::new()), &cell_load(&v_type_name, "type_name"))))) {
            py_dict_set(&result, &cell_load(&v_key, "key"), &cell_load(&v_value, "value"));
        }
    }
    result
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("sort_dict_by_value_length")))) {
        cell_store(&v_descending, py_call(&py_attr(&cell_load(&v_self, "self"), "_sort_descending"), &vec![cell_load(&v_values, "values"), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        let t18_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_target, "target"), "items"), &Vec::new(), &Vec::new()));
        loop {
            let Some(t20_item) = py_iter_next(&t18_iter) else { break; };
            let t21_unpack = py_unpack(&t20_item, 2);
            cell_store(&v_key, t21_unpack[0].clone());
            cell_store(&v_value, t21_unpack[1].clone());
            let t22_code = py_run_loop_body({ let v_value = v_value.clone(); let v_line = v_line.clone(); let v_key = v_key.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), v_tuple(vec![py_builtin("str"), py_builtin("list"), py_builtin("dict")])], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": sort_dict_by_value_length のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の値は文字列・リスト・辞書で書いてください"]))], &Vec::new()));
    }
} });
            if t22_code == 1 { break; }
        }
        cell_store(&v_ordered, py_call(&py_builtin("sorted"), &vec![py_call(&py_attr(&cell_load(&v_target, "target"), "items"), &Vec::new(), &Vec::new())], &py_kwargs(vec![(Some("key"), py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t23_bound = py_bind("<lambda>", &["item"], vec![], &[], vec![], args, kwargs);
let v_item = cell(t23_bound[0].clone());
py_run_func({ let v_item = v_item.clone(); move || {
    signal_return(py_call(&py_builtin("len"), &vec![py_subscript(&cell_load(&v_item, "item"), &v_int(1))], &Vec::new()));
} })
})), (Some("reverse"), cell_load(&v_descending, "descending"))])));
        signal_return(py_call(&py_builtin("dict"), &vec![cell_load(&v_ordered, "ordered")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("key_length_counts")))) {
        cell_store(&v_counts, py_dict_literal(vec![]));
        let t24_iter = py_iterate(&cell_load(&v_target, "target"));
        loop {
            let Some(t26_item) = py_iter_next(&t24_iter) else { break; };
            cell_store(&v_key, t26_item);
            let t27_code = py_run_loop_body({ let v_counts = v_counts.clone(); let v_key = v_key.clone(); move || {
    py_set_item(&cell_load(&v_counts, "counts"), &py_call(&py_builtin("len"), &vec![cell_load(&v_key, "key")], &Vec::new()), &py_bin_op("+", &py_call(&py_attr(&cell_load(&v_counts, "counts"), "get"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_key, "key")], &Vec::new()), v_int(0)], &Vec::new()), &v_int(1)));
} });
            if t27_code == 1 { break; }
        }
        signal_return({ let v_counts = v_counts.clone(); {
    let v_length = cell(v_unbound());
    let result = v_dict();
    let t28_iter = py_iterate(&py_call(&py_builtin("sorted"), &vec![cell_load(&v_counts, "counts")], &Vec::new()));
    loop {
        let Some(t29_item) = py_iter_next(&t28_iter) else { break; };
        cell_store(&v_length, t29_item);
        py_dict_set(&result, &py_call(&py_builtin("str"), &vec![cell_load(&v_length, "length")], &Vec::new()), &py_subscript(&cell_load(&v_counts, "counts"), &cell_load(&v_length, "length")));
    }
    result
} });
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("longest_key"), v_str("shortest_key")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_target, "target")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 空の辞書の", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), "は取り出せません"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("longest_key")))) {
            signal_return(py_call(&py_builtin("max"), &vec![cell_load(&v_target, "target")], &py_kwargs(vec![(Some("key"), py_builtin("len"))])));
        }
        signal_return(py_call(&py_builtin("min"), &vec![cell_load(&v_target, "target")], &py_kwargs(vec![(Some("key"), py_builtin("len"))])));
    }
    cell_store(&v_numbers, py_call(&py_attr(&cell_load(&v_self, "self"), "_numeric_dict_values"), &vec![cell_load(&v_target, "target"), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("sum_squares_values")))) {
        if py_truthy(&py_call(&py_builtin("all"), &vec![{ let v_numbers = v_numbers.clone(); {
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_attr(&cell_load(&v_numbers, "numbers"), "values"), &Vec::new(), &Vec::new())));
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
                return Some(py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("int")], &Vec::new()));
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
} }], &Vec::new())) {
            signal_return(py_call(&py_builtin("sum"), &vec![{ let v_numbers = v_numbers.clone(); {
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_attr(&cell_load(&v_numbers, "numbers"), "values"), &Vec::new(), &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t32_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t32_pull = t32_pull.clone(); let v_numbers = v_numbers.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t33_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t33_item) = t33_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_value, t33_item);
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
} }], &Vec::new()));
        }
        let t35_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_total = v_total.clone(); let v_numbers = v_numbers.clone(); move || {
    cell_store(&v_total, py_call(&py_attr(&py_load_global(&g_get("_evaluator_dict_expansion.math"), "math"), "fsum"), &vec![{ let v_numbers = v_numbers.clone(); {
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_attr(&cell_load(&v_numbers, "numbers"), "values"), &Vec::new(), &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t37_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t37_pull = t37_pull.clone(); let v_numbers = v_numbers.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t38_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t38_item) = t38_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_value, t38_item);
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
} }], &Vec::new()));
} }));
        match t35_result {
            Ok(()) => {}
            Err(t36_exc) => {
                let t36_exc = match t36_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t39_matched = false;
                if !t39_matched && py_exc_matches(&t36_exc, &py_builtin("OverflowError")) {
                    t39_matched = true;
                    py_current_exc_push(t36_exc.clone());
                    let t40_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_total = v_total.clone(); move || {
    cell_store(&v_total, py_attr(&py_load_global(&g_get("_evaluator_dict_expansion.math"), "math"), "inf"));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t40_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t39_matched {
                    py_raise_value(t36_exc);
                }
            }
        }
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_dict_expansion.math"), "math"), "isfinite"), &vec![cell_load(&v_total, "total")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": sum_squares_values の結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_total, "total"));
    }
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_numbers, "numbers")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 空の辞書の", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), "は求められません"]))], &Vec::new()));
    }
    cell_store(&v_largest, py_call(&py_builtin("max"), &vec![{ let v_numbers = v_numbers.clone(); {
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_attr(&cell_load(&v_numbers, "numbers"), "values"), &Vec::new(), &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t41_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t41_pull = t41_pull.clone(); let v_numbers = v_numbers.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t42_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t42_item) = t42_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_value, t42_item);
                return Some(py_call(&py_builtin("abs"), &vec![cell_load(&v_value, "value")], &Vec::new()));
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
    if py_truthy(&v_bool(py_eq(&cell_load(&v_largest, "largest"), &v_int(0)))) {
        signal_return(v_float(0.0));
    }
    let t44_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_result = v_result.clone(); let v_largest = v_largest.clone(); let v_numbers = v_numbers.clone(); move || {
    cell_store(&v_result, py_bin_op("*", &cell_load(&v_largest, "largest"), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_dict_expansion.math"), "math"), "sqrt"), &vec![py_bin_op("/", &py_call(&py_attr(&py_load_global(&g_get("_evaluator_dict_expansion.math"), "math"), "fsum"), &vec![{ let v_numbers = v_numbers.clone(); let v_largest = v_largest.clone(); {
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_attr(&cell_load(&v_numbers, "numbers"), "values"), &Vec::new(), &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t46_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t46_pull = t46_pull.clone(); let v_numbers = v_numbers.clone(); let v_largest = v_largest.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t47_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t47_item) = t47_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_value, t47_item);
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
} }], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_numbers, "numbers")], &Vec::new()))], &Vec::new())));
} }));
    match t44_result {
        Ok(()) => {}
        Err(t45_exc) => {
            let t45_exc = match t45_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t48_matched = false;
            if !t48_matched && py_exc_matches(&t45_exc, &py_builtin("OverflowError")) {
                t48_matched = true;
                py_current_exc_push(t45_exc.clone());
                let t49_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_result = v_result.clone(); move || {
    cell_store(&v_result, py_attr(&py_load_global(&g_get("_evaluator_dict_expansion.math"), "math"), "inf"));
} }));
                py_current_exc_pop();
                if let Err(payload) = t49_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t48_matched {
                py_raise_value(t45_exc);
            }
        }
    }
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_dict_expansion.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
    }
    signal_return(cell_load(&v_result, "result"));
} })
})), ("_dict_expansion9_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t50_bound = py_bind("_dict_expansion9_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t50_bound[0].clone());
let v_values = cell(t50_bound[1].clone());
let v_line = cell(t50_bound[2].clone());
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
py_run_func({ let v_amount = v_amount.clone(); let v_counts = v_counts.clone(); let v_end = v_end.clone(); let v_grouped = v_grouped.clone(); let v_items = v_items.clone(); let v_key = v_key.clone(); let v_length = v_length.clone(); let v_lengths = v_lengths.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_numbers = v_numbers.clone(); let v_position = v_position.clone(); let v_result = v_result.clone(); let v_self = v_self.clone(); let v_size = v_size.clone(); let v_start = v_start.clone(); let v_target = v_target.clone(); let v_threshold = v_threshold.clone(); let v_total = v_total.clone(); let v_type_name = v_type_name.clone(); let v_value = v_value.clone(); let v_values = v_values.clone(); let v_wanted = v_wanted.clone(); move || {
    cell_store(&v_target, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_dict"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    cell_store(&v_items, py_call(&py_builtin("list"), &vec![py_call(&py_attr(&cell_load(&v_target, "target"), "items"), &Vec::new(), &Vec::new())], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("slice_entries")))) {
        cell_store(&v_start, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("開始位置")], &Vec::new()));
        cell_store(&v_end, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("終了位置")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_start, "start"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": slice_entries の開始位置は 0 以上で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_start, "start"), &cell_load(&v_end, "end")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": slice_entries の開始位置は終了位置以下で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_end, "end"), &py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": slice_entries の終了位置 ", &py_fstr_value(&cell_load(&v_end, "end"), 0, ""), " は範囲外です（組は ", &py_fstr_value(&py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new()), 0, ""), " 個です）"]))], &Vec::new()));
        }
        signal_return(py_call(&py_builtin("dict"), &vec![py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: cell_load(&v_end, "end"), step: v_none() })))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("split_entries")))) {
        cell_store(&v_position, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("位置")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_position, "position"), &v_int(0))), { let v_position = v_position.clone(); let v_items = v_items.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_position, "position"), &py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new()))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": split_entries の位置 ", &py_fstr_value(&cell_load(&v_position, "position"), 0, ""), " は範囲外です（組は ", &py_fstr_value(&py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new()), 0, ""), " 個です）"]))], &Vec::new()));
        }
        signal_return(v_list(vec![py_call(&py_builtin("dict"), &vec![py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_position, "position"), step: v_none() })))], &Vec::new()), py_call(&py_builtin("dict"), &vec![py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_position, "position"), stop: v_none(), step: v_none() })))], &Vec::new())]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("chunk_entries")))) {
        cell_store(&v_size, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("大きさ")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_size, "size"), &v_int(1)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": chunk_entries の大きさは 1 以上で書いてください"]))], &Vec::new()));
        }
        signal_return({ let v_items = v_items.clone(); let v_size = v_size.clone(); {
    let v_start = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t51_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(0), py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new()), cell_load(&v_size, "size")], &Vec::new()));
    loop {
        let Some(t52_item) = py_iter_next(&t51_iter) else { break; };
        cell_store(&v_start, t52_item);
        items.push(py_call(&py_builtin("dict"), &vec![py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_start, "start"), &cell_load(&v_size, "size")), step: v_none() })))], &Vec::new()));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("keys_above_value"), v_str("keys_below_value")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_threshold, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
        if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion._is_number"), "_is_number"), &vec![cell_load(&v_threshold, "threshold")], &Vec::new()))), { let v_threshold = v_threshold.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_dict_expansion.math"), "math"), "isfinite"), &vec![cell_load(&v_threshold, "threshold")], &Vec::new()))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のしきい値は有限の数値で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_numbers, py_call(&py_attr(&cell_load(&v_self, "self"), "_numeric_dict_values"), &vec![cell_load(&v_target, "target"), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("keys_above_value")))) {
            signal_return({ let v_numbers = v_numbers.clone(); let v_threshold = v_threshold.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t53_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_numbers, "numbers"), "items"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t54_item) = py_iter_next(&t53_iter) else { break; };
        let t55_unpack = py_unpack(&t54_item, 2);
        cell_store(&v_key, t55_unpack[0].clone());
        cell_store(&v_value, t55_unpack[1].clone());
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_value, "value"), &cell_load(&v_threshold, "threshold")))) {
            items.push(cell_load(&v_key, "key"));
        }
    }
    v_list(items)
} });
        }
        signal_return({ let v_numbers = v_numbers.clone(); let v_threshold = v_threshold.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t56_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_numbers, "numbers"), "items"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t57_item) = py_iter_next(&t56_iter) else { break; };
        let t58_unpack = py_unpack(&t57_item, 2);
        cell_store(&v_key, t58_unpack[0].clone());
        cell_store(&v_value, t58_unpack[1].clone());
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &cell_load(&v_threshold, "threshold")))) {
            items.push(cell_load(&v_key, "key"));
        }
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("remove_empty_values")))) {
        signal_return({ let v_items = v_items.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let result = v_dict();
    let t59_iter = py_iterate(&cell_load(&v_items, "items"));
    loop {
        let Some(t60_item) = py_iter_next(&t59_iter) else { break; };
        let t61_unpack = py_unpack(&t60_item, 2);
        cell_store(&v_key, t61_unpack[0].clone());
        cell_store(&v_value, t61_unpack[1].clone());
        if py_truthy(&v_bool(!py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), v_tuple(vec![py_builtin("str"), py_builtin("list"), py_builtin("dict")])], &Vec::new()), { let v_value = v_value.clone(); move || v_bool(py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_value, "value")], &Vec::new()), &v_int(0))) })))) {
            py_dict_set(&result, &cell_load(&v_key, "key"), &cell_load(&v_value, "value"));
        }
    }
    result
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("fill_missing_keys")))) {
        cell_store(&v_wanted, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_key_list"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_result, py_call(&py_builtin("dict"), &vec![cell_load(&v_target, "target")], &Vec::new()));
        let t62_iter = py_iterate(&cell_load(&v_wanted, "wanted"));
        loop {
            let Some(t64_item) = py_iter_next(&t62_iter) else { break; };
            cell_store(&v_key, t64_item);
            let t65_code = py_run_loop_body({ let v_key = v_key.clone(); let v_result = v_result.clone(); let v_values = v_values.clone(); move || {
    if py_truthy(&v_bool((!py_contains(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"))))) {
        py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"), &py_subscript(&cell_load(&v_values, "values"), &v_int(2)));
    }
} });
            if t65_code == 1 { break; }
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("group_keys_by_type")))) {
        cell_store(&v_grouped, py_dict_literal(vec![]));
        let t66_iter = py_iterate(&cell_load(&v_items, "items"));
        loop {
            let Some(t68_item) = py_iter_next(&t66_iter) else { break; };
            let t69_unpack = py_unpack(&t68_item, 2);
            cell_store(&v_key, t69_unpack[0].clone());
            cell_store(&v_value, t69_unpack[1].clone());
            let t70_code = py_run_loop_body({ let v_type_name = v_type_name.clone(); let v_self = v_self.clone(); let v_value = v_value.clone(); let v_grouped = v_grouped.clone(); let v_key = v_key.clone(); move || {
    cell_store(&v_type_name, py_call(&py_attr(&cell_load(&v_self, "self"), "_type_builtin"), &vec![v_str("type_of"), cell_load(&v_value, "value")], &Vec::new()));
    py_assert(py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_type_name, "type_name"), py_builtin("str")], &Vec::new())), &v_none());
    let _ = py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_grouped, "grouped"), "setdefault"), &vec![cell_load(&v_type_name, "type_name"), v_list(vec![])], &Vec::new()), "append"), &vec![cell_load(&v_key, "key")], &Vec::new());
} });
            if t70_code == 1 { break; }
        }
        signal_return(cell_load(&v_grouped, "grouped"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("increment_values")))) {
        cell_store(&v_amount, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
        if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion._is_number"), "_is_number"), &vec![cell_load(&v_amount, "amount")], &Vec::new()))), { let v_amount = v_amount.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_dict_expansion.math"), "math"), "isfinite"), &vec![cell_load(&v_amount, "amount")], &Vec::new()))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": increment_values の足す数は有限の数値で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_numbers, py_call(&py_attr(&cell_load(&v_self, "self"), "_numeric_dict_values"), &vec![cell_load(&v_target, "target"), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_result, py_dict_literal(vec![]));
        let t71_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_numbers, "numbers"), "items"), &Vec::new(), &Vec::new()));
        loop {
            let Some(t73_item) = py_iter_next(&t71_iter) else { break; };
            let t74_unpack = py_unpack(&t73_item, 2);
            cell_store(&v_key, t74_unpack[0].clone());
            cell_store(&v_value, t74_unpack[1].clone());
            let t75_code = py_run_loop_body({ let v_total = v_total.clone(); let v_value = v_value.clone(); let v_amount = v_amount.clone(); let v_line = v_line.clone(); let v_key = v_key.clone(); let v_result = v_result.clone(); move || {
    cell_store(&v_total, py_bin_op("+", &cell_load(&v_value, "value"), &cell_load(&v_amount, "amount")));
    if py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_total, "total"), py_builtin("float")], &Vec::new()), { let v_total = v_total.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_dict_expansion.math"), "math"), "isfinite"), &vec![cell_load(&v_total, "total")], &Vec::new()))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": increment_values のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の結果が大きすぎます"]))], &Vec::new()));
    }
    py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"), &cell_load(&v_total, "total"));
} });
            if t75_code == 1 { break; }
        }
        signal_return(cell_load(&v_result, "result"));
    }
    cell_store(&v_lengths, py_dict_literal(vec![]));
    let t76_iter = py_iterate(&cell_load(&v_items, "items"));
    loop {
        let Some(t78_item) = py_iter_next(&t76_iter) else { break; };
        let t79_unpack = py_unpack(&t78_item, 2);
        cell_store(&v_key, t79_unpack[0].clone());
        cell_store(&v_value, t79_unpack[1].clone());
        let t80_code = py_run_loop_body({ let v_value = v_value.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_key = v_key.clone(); let v_lengths = v_lengths.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), v_tuple(vec![py_builtin("str"), py_builtin("list"), py_builtin("dict")])], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の値は文字列・リスト・辞書で書いてください"]))], &Vec::new()));
    }
    py_set_item(&cell_load(&v_lengths, "lengths"), &cell_load(&v_key, "key"), &py_call(&py_builtin("len"), &vec![cell_load(&v_value, "value")], &Vec::new()));
} });
        if t80_code == 1 { break; }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("value_length_counts")))) {
        cell_store(&v_counts, py_dict_literal(vec![]));
        let t81_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_lengths, "lengths"), "values"), &Vec::new(), &Vec::new()));
        loop {
            let Some(t83_item) = py_iter_next(&t81_iter) else { break; };
            cell_store(&v_length, t83_item);
            let t84_code = py_run_loop_body({ let v_counts = v_counts.clone(); let v_length = v_length.clone(); move || {
    py_set_item(&cell_load(&v_counts, "counts"), &cell_load(&v_length, "length"), &py_bin_op("+", &py_call(&py_attr(&cell_load(&v_counts, "counts"), "get"), &vec![cell_load(&v_length, "length"), v_int(0)], &Vec::new()), &v_int(1)));
} });
            if t84_code == 1 { break; }
        }
        signal_return({ let v_counts = v_counts.clone(); {
    let v_length = cell(v_unbound());
    let result = v_dict();
    let t85_iter = py_iterate(&py_call(&py_builtin("sorted"), &vec![cell_load(&v_counts, "counts")], &Vec::new()));
    loop {
        let Some(t86_item) = py_iter_next(&t85_iter) else { break; };
        cell_store(&v_length, t86_item);
        py_dict_set(&result, &py_call(&py_builtin("str"), &vec![cell_load(&v_length, "length")], &Vec::new()), &py_subscript(&cell_load(&v_counts, "counts"), &cell_load(&v_length, "length")));
    }
    result
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("total_value_length")))) {
        signal_return(py_call(&py_builtin("sum"), &vec![py_call(&py_attr(&cell_load(&v_lengths, "lengths"), "values"), &Vec::new(), &Vec::new())], &Vec::new()));
    }
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_lengths, "lengths")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 空の辞書の", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), "は取り出せません"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("longest_value_key")))) {
        signal_return(py_call(&py_builtin("max"), &vec![cell_load(&v_lengths, "lengths")], &py_kwargs(vec![(Some("key"), { let v_lengths = v_lengths.clone(); py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t87_bound = py_bind("<lambda>", &["key"], vec![], &[], vec![], args, kwargs);
let v_key = cell(t87_bound[0].clone());
py_run_func({ let v_key = v_key.clone(); let v_lengths = v_lengths.clone(); move || {
    signal_return(py_subscript(&cell_load(&v_lengths, "lengths"), &cell_load(&v_key, "key")));
} })
}) })])));
    }
    signal_return(py_call(&py_builtin("min"), &vec![cell_load(&v_lengths, "lengths")], &py_kwargs(vec![(Some("key"), { let v_lengths = v_lengths.clone(); py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t88_bound = py_bind("<lambda>", &["key"], vec![], &[], vec![], args, kwargs);
let v_key = cell(t88_bound[0].clone());
py_run_func({ let v_key = v_key.clone(); let v_lengths = v_lengths.clone(); move || {
    signal_return(py_subscript(&cell_load(&v_lengths, "lengths"), &cell_load(&v_key, "key")));
} })
}) })])));
} })
})), ("_dict_expansion10_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t89_bound = py_bind("_dict_expansion10_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t89_bound[0].clone());
let v_values = cell(t89_bound[1].clone());
let v_line = cell(t89_bound[2].clone());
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
py_run_func({ let v_converted = v_converted.clone(); let v_end = v_end.clone(); let v_items = v_items.clone(); let v_key = v_key.clone(); let v_line = v_line.clone(); let v_middle = v_middle.clone(); let v_name = v_name.clone(); let v_numbers = v_numbers.clone(); let v_prefix = v_prefix.clone(); let v_reciprocal = v_reciprocal.clone(); let v_result = v_result.clone(); let v_self = v_self.clone(); let v_start = v_start.clone(); let v_step = v_step.clone(); let v_suffix = v_suffix.clone(); let v_target = v_target.clone(); let v_threshold = v_threshold.clone(); let v_total = v_total.clone(); let v_value = v_value.clone(); let v_values = v_values.clone(); move || {
    cell_store(&v_target, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_dict"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    cell_store(&v_items, py_call(&py_builtin("list"), &vec![py_call(&py_attr(&cell_load(&v_target, "target"), "items"), &Vec::new(), &Vec::new())], &Vec::new()));
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("keys_at_least_value"), v_str("keys_at_most_value")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_threshold, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
        if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion._is_number"), "_is_number"), &vec![cell_load(&v_threshold, "threshold")], &Vec::new()))), { let v_threshold = v_threshold.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_dict_expansion.math"), "math"), "isfinite"), &vec![cell_load(&v_threshold, "threshold")], &Vec::new()))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のしきい値は有限の数値で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_numbers, py_call(&py_attr(&cell_load(&v_self, "self"), "_numeric_dict_values"), &vec![cell_load(&v_target, "target"), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("keys_at_least_value")))) {
            signal_return({ let v_numbers = v_numbers.clone(); let v_threshold = v_threshold.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t90_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_numbers, "numbers"), "items"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t91_item) = py_iter_next(&t90_iter) else { break; };
        let t92_unpack = py_unpack(&t91_item, 2);
        cell_store(&v_key, t92_unpack[0].clone());
        cell_store(&v_value, t92_unpack[1].clone());
        if py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_value, "value"), &cell_load(&v_threshold, "threshold")))) {
            items.push(cell_load(&v_key, "key"));
        }
    }
    v_list(items)
} });
        }
        signal_return({ let v_numbers = v_numbers.clone(); let v_threshold = v_threshold.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t93_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_numbers, "numbers"), "items"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t94_item) = py_iter_next(&t93_iter) else { break; };
        let t95_unpack = py_unpack(&t94_item, 2);
        cell_store(&v_key, t95_unpack[0].clone());
        cell_store(&v_value, t95_unpack[1].clone());
        if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_value, "value"), &cell_load(&v_threshold, "threshold")))) {
            items.push(cell_load(&v_key, "key"));
        }
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("center_entries")))) {
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_items, "items")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 空の辞書のcenter_entriesは取り出せません"]))], &Vec::new()));
        }
        cell_store(&v_middle, py_bin_op("//", &py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new()), &v_int(2)));
        if py_truthy(&py_bin_op("%", &py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new()), &v_int(2))) {
            signal_return(py_call(&py_builtin("dict"), &vec![py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_middle, "middle"), stop: py_bin_op("+", &cell_load(&v_middle, "middle"), &v_int(1)), step: v_none() })))], &Vec::new()));
        }
        signal_return(py_call(&py_builtin("dict"), &vec![py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_bin_op("-", &cell_load(&v_middle, "middle"), &v_int(1)), stop: py_bin_op("+", &cell_load(&v_middle, "middle"), &v_int(1)), step: v_none() })))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("every_nth_entry")))) {
        cell_store(&v_step, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("間隔")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_step, "step"), &v_int(1)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": every_nth_entry の間隔は 1 以上で書いてください"]))], &Vec::new()));
        }
        signal_return(py_call(&py_builtin("dict"), &vec![py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: v_none(), step: cell_load(&v_step, "step") })))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("reverse_range_entries")))) {
        cell_store(&v_start, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("開始位置")], &Vec::new()));
        cell_store(&v_end, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("終了位置")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_start, "start"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": reverse_range_entries の開始位置は 0 以上で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_start, "start"), &cell_load(&v_end, "end")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": reverse_range_entries の開始位置は終了位置以下で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_end, "end"), &py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": reverse_range_entries の終了位置 ", &py_fstr_value(&cell_load(&v_end, "end"), 0, ""), " は範囲外です（組は ", &py_fstr_value(&py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new()), 0, ""), " 個です）"]))], &Vec::new()));
        }
        signal_return(py_call(&py_builtin("dict"), &vec![py_bin_op("+", &py_bin_op("+", &py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_start, "start"), step: v_none() }))), &py_call(&py_builtin("list"), &vec![py_call(&py_builtin("reversed"), &vec![py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: cell_load(&v_end, "end"), step: v_none() })))], &Vec::new())], &Vec::new())), &py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_end, "end"), stop: v_none(), step: v_none() }))))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("wrap_values")))) {
        let t96_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), py_subscript(&cell_load(&v_values, "values"), &v_int(2))]), 2);
        cell_store(&v_prefix, t96_unpack[0].clone());
        cell_store(&v_suffix, t96_unpack[1].clone());
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_prefix, "prefix"), py_builtin("str")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": wrap_values の前に付ける文字列は文字列で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_suffix, "suffix"), py_builtin("str")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": wrap_values の後ろに付ける文字列は文字列で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_result, py_dict_literal(vec![]));
        let t97_iter = py_iterate(&cell_load(&v_items, "items"));
        loop {
            let Some(t99_item) = py_iter_next(&t97_iter) else { break; };
            let t100_unpack = py_unpack(&t99_item, 2);
            cell_store(&v_key, t100_unpack[0].clone());
            cell_store(&v_value, t100_unpack[1].clone());
            let t101_code = py_run_loop_body({ let v_value = v_value.clone(); let v_line = v_line.clone(); let v_key = v_key.clone(); let v_result = v_result.clone(); let v_prefix = v_prefix.clone(); let v_suffix = v_suffix.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("str")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": wrap_values のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の値は文字列で書いてください"]))], &Vec::new()));
    }
    py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"), &py_bin_op("+", &py_bin_op("+", &cell_load(&v_prefix, "prefix"), &cell_load(&v_value, "value")), &cell_load(&v_suffix, "suffix")));
} });
            if t101_code == 1 { break; }
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("average_value_length")))) {
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_items, "items")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 空の辞書の平均は求められません"]))], &Vec::new()));
        }
        cell_store(&v_total, v_int(0));
        let t102_iter = py_iterate(&cell_load(&v_items, "items"));
        loop {
            let Some(t104_item) = py_iter_next(&t102_iter) else { break; };
            let t105_unpack = py_unpack(&t104_item, 2);
            cell_store(&v_key, t105_unpack[0].clone());
            cell_store(&v_value, t105_unpack[1].clone());
            let t106_code = py_run_loop_body({ let v_value = v_value.clone(); let v_line = v_line.clone(); let v_key = v_key.clone(); let v_total = v_total.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), v_tuple(vec![py_builtin("str"), py_builtin("list"), py_builtin("dict")])], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": average_value_length のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の値は文字列・リスト・辞書で書いてください"]))], &Vec::new()));
    }
    cell_store(&v_total, py_aug_assign("+", &cell_load(&v_total, "total"), &py_call(&py_builtin("len"), &vec![cell_load(&v_value, "value")], &Vec::new())));
} });
            if t106_code == 1 { break; }
        }
        signal_return(py_bin_op("/", &cell_load(&v_total, "total"), &py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new())));
    }
    cell_store(&v_numbers, py_call(&py_attr(&cell_load(&v_self, "self"), "_numeric_dict_values"), &vec![cell_load(&v_target, "target"), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_positive_values")))) {
        signal_return(py_call(&py_builtin("sum"), &vec![{ let v_numbers = v_numbers.clone(); {
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_attr(&cell_load(&v_numbers, "numbers"), "values"), &Vec::new(), &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t107_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t107_pull = t107_pull.clone(); let v_numbers = v_numbers.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t108_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t108_item) = t108_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_value, t108_item);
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
} }], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_negative_values")))) {
        signal_return(py_call(&py_builtin("sum"), &vec![{ let v_numbers = v_numbers.clone(); {
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_attr(&cell_load(&v_numbers, "numbers"), "values"), &Vec::new(), &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t109_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t109_pull = t109_pull.clone(); let v_numbers = v_numbers.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t110_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t110_item) = t110_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_value, t110_item);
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
} }], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_zero_values")))) {
        signal_return(py_call(&py_builtin("sum"), &vec![{ let v_numbers = v_numbers.clone(); {
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_attr(&cell_load(&v_numbers, "numbers"), "values"), &Vec::new(), &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t111_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t111_pull = t111_pull.clone(); let v_numbers = v_numbers.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t112_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t112_item) = t112_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_value, t112_item);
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
} }], &Vec::new()));
    }
    cell_store(&v_converted, py_dict_literal(vec![]));
    let t113_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_numbers, "numbers"), "items"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t115_item) = py_iter_next(&t113_iter) else { break; };
        let t116_unpack = py_unpack(&t115_item, 2);
        cell_store(&v_key, t116_unpack[0].clone());
        cell_store(&v_value, t116_unpack[1].clone());
        let t117_code = py_run_loop_body({ let v_name = v_name.clone(); let v_converted = v_converted.clone(); let v_key = v_key.clone(); let v_value = v_value.clone(); let v_line = v_line.clone(); let v_reciprocal = v_reciprocal.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("negate_values")))) {
        py_set_item(&cell_load(&v_converted, "converted"), &cell_load(&v_key, "key"), &py_unary("-", &cell_load(&v_value, "value")));
    } else {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("absolute_values")))) {
            py_set_item(&cell_load(&v_converted, "converted"), &cell_load(&v_key, "key"), &py_call(&py_builtin("abs"), &vec![cell_load(&v_value, "value")], &Vec::new()));
        } else {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0)))) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": reciprocal_values のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の値は 0 ではない数値で書いてください"]))], &Vec::new()));
            }
            cell_store(&v_reciprocal, py_bin_op("/", &v_int(1), &cell_load(&v_value, "value")));
            if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_dict_expansion.math"), "math"), "isfinite"), &vec![cell_load(&v_reciprocal, "reciprocal")], &Vec::new())))) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": reciprocal_values のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の結果が大きすぎます"]))], &Vec::new()));
            }
            py_set_item(&cell_load(&v_converted, "converted"), &cell_load(&v_key, "key"), &cell_load(&v_reciprocal, "reciprocal"));
        }
    }
} });
        if t117_code == 1 { break; }
    }
    signal_return(cell_load(&v_converted, "converted"));
} })
})), ("_dict_expansion11_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t118_bound = py_bind("_dict_expansion11_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t118_bound[0].clone());
let v_values = cell(t118_bound[1].clone());
let v_line = cell(t118_bound[2].clone());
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
py_run_func({ let v_bound = v_bound.clone(); let v_converted = v_converted.clone(); let v_end = v_end.clone(); let v_high = v_high.clone(); let v_index = v_index.clone(); let v_items = v_items.clone(); let v_key = v_key.clone(); let v_keys = v_keys.clone(); let v_line = v_line.clone(); let v_low = v_low.clone(); let v_middle = v_middle.clone(); let v_name = v_name.clone(); let v_numbers = v_numbers.clone(); let v_segment = v_segment.clone(); let v_self = v_self.clone(); let v_shift = v_shift.clone(); let v_squared = v_squared.clone(); let v_start = v_start.clone(); let v_target = v_target.clone(); let v_value = v_value.clone(); let v_values = v_values.clone(); move || {
    cell_store(&v_target, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_dict"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    cell_store(&v_items, py_call(&py_builtin("list"), &vec![py_call(&py_attr(&cell_load(&v_target, "target"), "items"), &Vec::new(), &Vec::new())], &Vec::new()));
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_half_entries"), v_str("second_half_entries")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_middle, py_bin_op("//", &py_bin_op("+", &py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new()), &v_int(1)), &v_int(2)));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("first_half_entries")))) {
            signal_return(py_call(&py_builtin("dict"), &vec![py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_middle, "middle"), step: v_none() })))], &Vec::new()));
        }
        signal_return(py_call(&py_builtin("dict"), &vec![py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_middle, "middle"), stop: v_none(), step: v_none() })))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("even_index_entries"), v_str("odd_index_entries")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_start, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("even_index_entries")))), move || v_int(0), move || v_int(1)));
        signal_return(py_call(&py_builtin("dict"), &vec![py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: v_none(), step: v_int(2) })))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("sort_range_entries"), v_str("rotate_range_entries")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_start, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("開始位置")], &Vec::new()));
        cell_store(&v_end, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("終了位置")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_start, "start"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の開始位置は 0 以上で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_start, "start"), &cell_load(&v_end, "end")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の開始位置は終了位置以下で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_end, "end"), &py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の終了位置 ", &py_fstr_value(&cell_load(&v_end, "end"), 0, ""), " は範囲外です（組は ", &py_fstr_value(&py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new()), 0, ""), " 個です）"]))], &Vec::new()));
        }
        cell_store(&v_segment, py_call(&py_builtin("list"), &vec![py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: cell_load(&v_end, "end"), step: v_none() })))], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("sort_range_entries")))) {
            let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_require_orderable_dict_values"), &vec![cell_load(&v_segment, "segment"), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new());
            let _ = py_call(&py_attr(&cell_load(&v_segment, "segment"), "sort"), &Vec::new(), &py_kwargs(vec![(Some("key"), py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t119_bound = py_bind("<lambda>", &["item"], vec![], &[], vec![], args, kwargs);
let v_item = cell(t119_bound[0].clone());
py_run_func({ let v_item = v_item.clone(); move || {
    signal_return(py_subscript(&cell_load(&v_item, "item"), &v_int(1)));
} })
}))]));
        } else {
            cell_store(&v_shift, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(3)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("ずらす数")], &Vec::new()));
            if py_truthy(&cell_load(&v_segment, "segment")) {
                cell_store(&v_shift, py_aug_assign("%", &cell_load(&v_shift, "shift"), &py_call(&py_builtin("len"), &vec![cell_load(&v_segment, "segment")], &Vec::new())));
                cell_store(&v_segment, py_bin_op("+", &py_subscript(&cell_load(&v_segment, "segment"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_shift, "shift"), stop: v_none(), step: v_none() }))), &py_subscript(&cell_load(&v_segment, "segment"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_shift, "shift"), step: v_none() })))));
            }
        }
        signal_return(py_call(&py_builtin("dict"), &vec![py_bin_op("+", &py_bin_op("+", &py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_start, "start"), step: v_none() }))), &cell_load(&v_segment, "segment")), &py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_end, "end"), stop: v_none(), step: v_none() }))))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("keys_between_values"), v_str("count_values_between")]), &cell_load(&v_name, "name")))) {
        let t120_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), py_subscript(&cell_load(&v_values, "values"), &v_int(2))]), 2);
        cell_store(&v_low, t120_unpack[0].clone());
        cell_store(&v_high, t120_unpack[1].clone());
        let t121_iter = py_iterate(&v_tuple(vec![cell_load(&v_low, "low"), cell_load(&v_high, "high")]));
        loop {
            let Some(t123_item) = py_iter_next(&t121_iter) else { break; };
            cell_store(&v_bound, t123_item);
            let t124_code = py_run_loop_body({ let v_bound = v_bound.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion._is_number"), "_is_number"), &vec![cell_load(&v_bound, "bound")], &Vec::new()))), { let v_bound = v_bound.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_dict_expansion.math"), "math"), "isfinite"), &vec![cell_load(&v_bound, "bound")], &Vec::new()))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の下限と上限は有限の数値で書いてください"]))], &Vec::new()));
    }
} });
            if t124_code == 1 { break; }
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_low, "low"), &cell_load(&v_high, "high")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の下限は上限以下で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_numbers, py_call(&py_attr(&cell_load(&v_self, "self"), "_numeric_dict_values"), &vec![cell_load(&v_target, "target"), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_keys, { let v_numbers = v_numbers.clone(); let v_low = v_low.clone(); let v_high = v_high.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t125_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_numbers, "numbers"), "items"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t126_item) = py_iter_next(&t125_iter) else { break; };
        let t127_unpack = py_unpack(&t126_item, 2);
        cell_store(&v_key, t127_unpack[0].clone());
        cell_store(&v_value, t127_unpack[1].clone());
        if py_truthy(&{
    let t128_cmp = cell_load(&v_low, "low");
    let mut t129_cmp_result = true;
    let t130_cmp = if t129_cmp_result { cell_load(&v_value, "value") } else { v_none() };
    if t129_cmp_result && !py_compare_op("<=", &t128_cmp, &t130_cmp) { t129_cmp_result = false; }
    let t131_cmp = if t129_cmp_result { cell_load(&v_high, "high") } else { v_none() };
    if t129_cmp_result && !py_compare_op("<=", &t130_cmp, &t131_cmp) { t129_cmp_result = false; }
    v_bool(t129_cmp_result)
}) {
            items.push(cell_load(&v_key, "key"));
        }
    }
    v_list(items)
} });
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("keys_between_values")))) {
            signal_return(cell_load(&v_keys, "keys"));
        }
        signal_return(py_call(&py_builtin("len"), &vec![cell_load(&v_keys, "keys")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("square_values"), v_str("sqrt_values"), v_str("sign_values")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_numbers, py_call(&py_attr(&cell_load(&v_self, "self"), "_numeric_dict_values"), &vec![cell_load(&v_target, "target"), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_converted, py_dict_literal(vec![]));
        let t132_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_numbers, "numbers"), "items"), &Vec::new(), &Vec::new()));
        loop {
            let Some(t134_item) = py_iter_next(&t132_iter) else { break; };
            let t135_unpack = py_unpack(&t134_item, 2);
            cell_store(&v_key, t135_unpack[0].clone());
            cell_store(&v_value, t135_unpack[1].clone());
            let t136_code = py_run_loop_body({ let v_name = v_name.clone(); let v_converted = v_converted.clone(); let v_key = v_key.clone(); let v_value = v_value.clone(); let v_line = v_line.clone(); let v_squared = v_squared.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("sign_values")))) {
        py_set_item(&cell_load(&v_converted, "converted"), &cell_load(&v_key, "key"), &py_cond(py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_value, "value"), &v_int(0)))), move || v_int(1), { let v_value = v_value.clone(); move || py_cond(py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))), move || py_unary("-", &v_int(1)), move || v_int(0)) }));
    } else {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("sqrt_values")))) {
            if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": sqrt_values のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の値は 0 以上の数値で書いてください"]))], &Vec::new()));
            }
            py_set_item(&cell_load(&v_converted, "converted"), &cell_load(&v_key, "key"), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_dict_expansion.math"), "math"), "sqrt"), &vec![cell_load(&v_value, "value")], &Vec::new()));
        } else {
            let t138_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_squared = v_squared.clone(); let v_value = v_value.clone(); move || {
    cell_store(&v_squared, py_bin_op("*", &cell_load(&v_value, "value"), &cell_load(&v_value, "value")));
} }));
            match t138_result {
                Ok(()) => {}
                Err(t139_exc) => {
                    let t139_exc = match t139_exc.downcast::<Value>() {
                        Ok(boxed) => *boxed,
                        Err(payload) => std::panic::resume_unwind(payload),
                    };
                    let mut t140_matched = false;
                    if !t140_matched && py_exc_matches(&t139_exc, &py_builtin("OverflowError")) {
                        t140_matched = true;
                        py_current_exc_push(t139_exc.clone());
                        let t141_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_key = v_key.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": square_values のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の結果が大きすぎます"]))], &Vec::new()));
} }));
                        py_current_exc_pop();
                        if let Err(payload) = t141_hresult {
                            std::panic::resume_unwind(payload);
                        }
                    }
                    if !t140_matched {
                        py_raise_value(t139_exc);
                    }
                }
            }
            if py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_squared, "squared"), py_builtin("float")], &Vec::new()), { let v_squared = v_squared.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_dict_expansion.math"), "math"), "isfinite"), &vec![cell_load(&v_squared, "squared")], &Vec::new()))) })) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": square_values のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の結果が大きすぎます"]))], &Vec::new()));
            }
            py_set_item(&cell_load(&v_converted, "converted"), &cell_load(&v_key, "key"), &cell_load(&v_squared, "squared"));
        }
    }
} });
            if t136_code == 1 { break; }
        }
        signal_return(cell_load(&v_converted, "converted"));
    }
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_items, "items")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 空の辞書には ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できる組がありません"]))], &Vec::new()));
    }
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_require_orderable_dict_values"), &vec![cell_load(&v_items, "items"), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new());
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("remove_min_entry")))) {
        cell_store(&v_index, py_call(&py_builtin("min"), &vec![py_call(&py_builtin("range"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new())], &Vec::new())], &py_kwargs(vec![(Some("key"), { let v_items = v_items.clone(); py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t142_bound = py_bind("<lambda>", &["i"], vec![], &[], vec![], args, kwargs);
let v_i = cell(t142_bound[0].clone());
py_run_func({ let v_i = v_i.clone(); let v_items = v_items.clone(); move || {
    signal_return(py_subscript(&py_subscript(&cell_load(&v_items, "items"), &cell_load(&v_i, "i")), &v_int(1)));
} })
}) })])));
    } else {
        cell_store(&v_index, py_call(&py_builtin("max"), &vec![py_call(&py_builtin("range"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new())], &Vec::new())], &py_kwargs(vec![(Some("key"), { let v_items = v_items.clone(); py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t143_bound = py_bind("<lambda>", &["i"], vec![], &[], vec![], args, kwargs);
let v_i = cell(t143_bound[0].clone());
py_run_func({ let v_i = v_i.clone(); let v_items = v_items.clone(); move || {
    signal_return(py_subscript(&py_subscript(&cell_load(&v_items, "items"), &cell_load(&v_i, "i")), &v_int(1)));
} })
}) })])));
    }
    signal_return(py_call(&py_builtin("dict"), &vec![py_bin_op("+", &py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_index, "index"), step: v_none() }))), &py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1)), stop: v_none(), step: v_none() }))))], &Vec::new()));
} })
})), ("_dict_expansion12_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t144_bound = py_bind("_dict_expansion12_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t144_bound[0].clone());
let v_values = cell(t144_bound[1].clone());
let v_line = cell(t144_bound[2].clone());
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
py_run_func({ let v_after = v_after.clone(); let v_base = v_base.clone(); let v_before = v_before.clone(); let v_bound = v_bound.clone(); let v_bounds = v_bounds.clone(); let v_chosen = v_chosen.clone(); let v_count = v_count.clone(); let v_difference = v_difference.clone(); let v_differences = v_differences.clone(); let v_end = v_end.clone(); let v_extra = v_extra.clone(); let v_high = v_high.clone(); let v_index = v_index.clone(); let v_items = v_items.clone(); let v_line = v_line.clone(); let v_low = v_low.clone(); let v_name = v_name.clone(); let v_numbers = v_numbers.clone(); let v_numeric_bounds = v_numeric_bounds.clone(); let v_order = v_order.clone(); let v_ordered = v_ordered.clone(); let v_segment = v_segment.clone(); let v_selected = v_selected.clone(); let v_self = v_self.clone(); let v_sizes = v_sizes.clone(); let v_start = v_start.clone(); let v_starts = v_starts.clone(); let v_string_bounds = v_string_bounds.clone(); let v_target = v_target.clone(); let v_values = v_values.clone(); let v_values_are_numeric = v_values_are_numeric.clone(); move || {
    cell_store(&v_target, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_dict"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    cell_store(&v_items, py_call(&py_builtin("list"), &vec![py_call(&py_attr(&cell_load(&v_target, "target"), "items"), &Vec::new(), &Vec::new())], &Vec::new()));
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_third_entries"), v_str("middle_third_entries"), v_str("last_third_entries")]), &cell_load(&v_name, "name")))) {
        let t145_unpack = py_unpack(&py_call(&py_builtin("divmod"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new()), v_int(3)], &Vec::new()), 2);
        cell_store(&v_base, t145_unpack[0].clone());
        cell_store(&v_extra, t145_unpack[1].clone());
        cell_store(&v_sizes, { let v_base = v_base.clone(); let v_extra = v_extra.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t146_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(3)], &Vec::new()));
    loop {
        let Some(t147_item) = py_iter_next(&t146_iter) else { break; };
        cell_store(&v_index, t147_item);
        items.push(py_bin_op("+", &cell_load(&v_base, "base"), &py_cond(py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_index, "index"), &cell_load(&v_extra, "extra")))), move || v_int(1), move || v_int(0))));
    }
    v_list(items)
} });
        cell_store(&v_starts, v_list(vec![v_int(0), py_subscript(&cell_load(&v_sizes, "sizes"), &v_int(0)), py_bin_op("+", &py_subscript(&cell_load(&v_sizes, "sizes"), &v_int(0)), &py_subscript(&cell_load(&v_sizes, "sizes"), &v_int(1)))]));
        cell_store(&v_index, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("first_third_entries")))), move || v_int(0), { let v_name = v_name.clone(); move || py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("middle_third_entries")))), move || v_int(1), move || v_int(2)) }));
        signal_return(py_call(&py_builtin("dict"), &vec![py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_subscript(&cell_load(&v_starts, "starts"), &cell_load(&v_index, "index")), stop: py_bin_op("+", &py_subscript(&cell_load(&v_starts, "starts"), &cell_load(&v_index, "index")), &py_subscript(&cell_load(&v_sizes, "sizes"), &cell_load(&v_index, "index"))), step: v_none() })))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("drop_smallest_entries"), v_str("drop_largest_entries"), v_str("keep_smallest_entries"), v_str("keep_largest_entries")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_count, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("個数")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(0))), { let v_count = v_count.clone(); let v_items = v_items.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_count, "count"), &py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new()))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の個数は 0 から ", &py_fstr_value(&py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new()), 0, ""), " までで書いてください"]))], &Vec::new()));
        }
        let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_require_orderable_dict_values"), &vec![cell_load(&v_items, "items"), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new());
        cell_store(&v_order, py_call(&py_builtin("sorted"), &vec![py_call(&py_builtin("range"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new())], &Vec::new())], &py_kwargs(vec![(Some("key"), { let v_items = v_items.clone(); py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t148_bound = py_bind("<lambda>", &["index"], vec![], &[], vec![], args, kwargs);
let v_index = cell(t148_bound[0].clone());
py_run_func({ let v_index = v_index.clone(); let v_items = v_items.clone(); move || {
    signal_return(py_subscript(&py_subscript(&cell_load(&v_items, "items"), &cell_load(&v_index, "index")), &v_int(1)));
} })
}) }), (Some("reverse"), v_bool(py_contains(&v_tuple(vec![v_str("drop_largest_entries"), v_str("keep_largest_entries")]), &cell_load(&v_name, "name"))))])));
        cell_store(&v_chosen, py_call(&py_builtin("set"), &vec![py_subscript(&cell_load(&v_order, "order"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_count, "count"), step: v_none() })))], &Vec::new()));
        if py_truthy(&py_call(&py_attr(&cell_load(&v_name, "name"), "startswith"), &vec![v_str("keep_")], &Vec::new())) {
            signal_return(py_call(&py_builtin("dict"), &vec![{ let v_order = v_order.clone(); let v_count = v_count.clone(); let v_items = v_items.clone(); {
    let v_index = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_subscript(&cell_load(&v_order, "order"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_count, "count"), step: v_none() })))));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t149_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_index = v_index.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t149_pull = t149_pull.clone(); let v_order = v_order.clone(); let v_count = v_count.clone(); let v_items = v_items.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t150_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t150_item) = t150_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_index, t150_item);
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
} }], &Vec::new()));
        }
        signal_return(py_call(&py_builtin("dict"), &vec![{ let v_items = v_items.clone(); let v_chosen = v_chosen.clone(); {
    let v_index = cell(v_unbound());
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_items, "items")], &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t151_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_index = v_index.clone(); let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t151_pull = t151_pull.clone(); let v_items = v_items.clone(); let v_chosen = v_chosen.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t152_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t152_item) = t152_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t153_unpack = py_unpack(&t152_item, 2);
                cell_store(&v_index, t153_unpack[0].clone());
                cell_store(&v_item, t153_unpack[1].clone());
                if !(py_truthy(&v_bool((!py_contains(&cell_load(&v_chosen, "chosen"), &cell_load(&v_index, "index")))))) { continue; }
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
} }], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("adjacent_value_differences")))) {
        cell_store(&v_numbers, py_call(&py_attr(&cell_load(&v_self, "self"), "_numeric_dict_values"), &vec![cell_load(&v_target, "target"), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_ordered, py_call(&py_builtin("list"), &vec![py_call(&py_attr(&cell_load(&v_numbers, "numbers"), "values"), &Vec::new(), &Vec::new())], &Vec::new()));
        cell_store(&v_differences, v_list(vec![]));
        let t154_iter = py_iterate(&py_call(&py_builtin("zip"), &vec![cell_load(&v_ordered, "ordered"), py_subscript(&cell_load(&v_ordered, "ordered"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() })))], &Vec::new()));
        loop {
            let Some(t156_item) = py_iter_next(&t154_iter) else { break; };
            let t157_unpack = py_unpack(&t156_item, 2);
            cell_store(&v_before, t157_unpack[0].clone());
            cell_store(&v_after, t157_unpack[1].clone());
            let t158_code = py_run_loop_body({ let v_difference = v_difference.clone(); let v_after = v_after.clone(); let v_before = v_before.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_differences = v_differences.clone(); move || {
    cell_store(&v_difference, py_call(&py_builtin("abs"), &vec![py_bin_op("-", &cell_load(&v_after, "after"), &cell_load(&v_before, "before"))], &Vec::new()));
    if py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_difference, "difference"), py_builtin("float")], &Vec::new()), { let v_difference = v_difference.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_dict_expansion.math"), "math"), "isfinite"), &vec![cell_load(&v_difference, "difference")], &Vec::new()))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
    }
    let _ = py_call(&py_attr(&cell_load(&v_differences, "differences"), "append"), &vec![cell_load(&v_difference, "difference")], &Vec::new());
} });
            if t158_code == 1 { break; }
        }
        signal_return(cell_load(&v_differences, "differences"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("reverse_sort_range_entries")))) {
        cell_store(&v_start, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("開始位置")], &Vec::new()));
        cell_store(&v_end, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("終了位置")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_start, "start"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の開始位置は 0 以上で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_start, "start"), &cell_load(&v_end, "end")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の開始位置は終了位置以下で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_end, "end"), &py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の終了位置 ", &py_fstr_value(&cell_load(&v_end, "end"), 0, ""), " は範囲外です（組は ", &py_fstr_value(&py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new()), 0, ""), " 個です）"]))], &Vec::new()));
        }
        cell_store(&v_segment, py_call(&py_builtin("list"), &vec![py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: cell_load(&v_end, "end"), step: v_none() })))], &Vec::new()));
        let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_require_orderable_dict_values"), &vec![cell_load(&v_segment, "segment"), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new());
        let _ = py_call(&py_attr(&cell_load(&v_segment, "segment"), "sort"), &Vec::new(), &py_kwargs(vec![(Some("key"), py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t159_bound = py_bind("<lambda>", &["item"], vec![], &[], vec![], args, kwargs);
let v_item = cell(t159_bound[0].clone());
py_run_func({ let v_item = v_item.clone(); move || {
    signal_return(py_subscript(&cell_load(&v_item, "item"), &v_int(1)));
} })
})), (Some("reverse"), v_bool(true))]));
        signal_return(py_call(&py_builtin("dict"), &vec![py_bin_op("+", &py_bin_op("+", &py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_start, "start"), step: v_none() }))), &cell_load(&v_segment, "segment")), &py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_end, "end"), stop: v_none(), step: v_none() }))))], &Vec::new()));
    }
    cell_store(&v_bounds, py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))));
    cell_store(&v_numeric_bounds, py_call(&py_builtin("all"), &vec![{ let v_bounds = v_bounds.clone(); {
    let v_bound = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_bounds, "bounds")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t160_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_bound = v_bound.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t160_pull = t160_pull.clone(); let v_bounds = v_bounds.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t161_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t161_item) = t161_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_bound, t161_item);
                return Some(py_and(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion._is_number"), "_is_number"), &vec![cell_load(&v_bound, "bound")], &Vec::new()), { let v_bound = v_bound.clone(); move || py_call(&py_attr(&py_load_global(&g_get("_evaluator_dict_expansion.math"), "math"), "isfinite"), &vec![cell_load(&v_bound, "bound")], &Vec::new()) }));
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
    cell_store(&v_string_bounds, py_call(&py_builtin("all"), &vec![{ let v_bounds = v_bounds.clone(); {
    let v_bound = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_bounds, "bounds")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t162_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_bound = v_bound.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t162_pull = t162_pull.clone(); let v_bounds = v_bounds.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t163_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t163_item) = t163_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_bound, t163_item);
                return Some(py_call(&py_builtin("isinstance"), &vec![cell_load(&v_bound, "bound"), py_builtin("str")], &Vec::new()));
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
    if py_truthy(&v_bool(!py_truthy(&py_or(&cell_load(&v_numeric_bounds, "numeric_bounds"), { let v_string_bounds = v_string_bounds.clone(); move || cell_load(&v_string_bounds, "string_bounds") })))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の境界は有限の数値か文字列で書いてください"]))], &Vec::new()));
    }
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_require_orderable_dict_values"), &vec![cell_load(&v_items, "items"), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new());
    if py_truthy(&cell_load(&v_items, "items")) {
        cell_store(&v_values_are_numeric, py_call(&py_load_global(&g_get("_evaluator_dict_expansion._is_number"), "_is_number"), &vec![py_subscript(&py_subscript(&cell_load(&v_items, "items"), &v_int(0)), &v_int(1))], &Vec::new()));
        if py_truthy(&v_bool((!py_eq(&cell_load(&v_values_are_numeric, "values_are_numeric"), &cell_load(&v_numeric_bounds, "numeric_bounds"))))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の境界は値と同じ種類で書いてください"]))], &Vec::new()));
        }
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("count_values_above"), v_str("count_values_below")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_bound, py_subscript(&cell_load(&v_bounds, "bounds"), &v_int(0)));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_values_above")))) {
            signal_return(py_call(&py_builtin("sum"), &vec![{ let v_items = v_items.clone(); let v_bound = v_bound.clone(); {
    let v__ = cell(v_unbound());
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_items, "items")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t164_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v__ = v__.clone(); let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t164_pull = t164_pull.clone(); let v_items = v_items.clone(); let v_bound = v_bound.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t165_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t165_item) = t165_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t166_unpack = py_unpack(&t165_item, 2);
                cell_store(&v__, t166_unpack[0].clone());
                cell_store(&v_value, t166_unpack[1].clone());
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
} }], &Vec::new()));
        }
        signal_return(py_call(&py_builtin("sum"), &vec![{ let v_items = v_items.clone(); let v_bound = v_bound.clone(); {
    let v__ = cell(v_unbound());
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_items, "items")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t167_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v__ = v__.clone(); let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t167_pull = t167_pull.clone(); let v_items = v_items.clone(); let v_bound = v_bound.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t168_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t168_item) = t168_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t169_unpack = py_unpack(&t168_item, 2);
                cell_store(&v__, t169_unpack[0].clone());
                cell_store(&v_value, t169_unpack[1].clone());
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
} }], &Vec::new()));
    }
    let t170_unpack = py_unpack(&cell_load(&v_bounds, "bounds"), 2);
    cell_store(&v_low, t170_unpack[0].clone());
    cell_store(&v_high, t170_unpack[1].clone());
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_low, "low"), &cell_load(&v_high, "high")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の下限は上限以下で書いてください"]))], &Vec::new()));
    }
    cell_store(&v_selected, { let v_items = v_items.clone(); let v_low = v_low.clone(); let v_high = v_high.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t171_iter = py_iterate(&cell_load(&v_items, "items"));
    loop {
        let Some(t172_item) = py_iter_next(&t171_iter) else { break; };
        cell_store(&v_item, t172_item);
        if py_truthy(&{
    let t173_cmp = cell_load(&v_low, "low");
    let mut t174_cmp_result = true;
    let t175_cmp = if t174_cmp_result { py_subscript(&cell_load(&v_item, "item"), &v_int(1)) } else { v_none() };
    if t174_cmp_result && !py_compare_op("<=", &t173_cmp, &t175_cmp) { t174_cmp_result = false; }
    let t176_cmp = if t174_cmp_result { cell_load(&v_high, "high") } else { v_none() };
    if t174_cmp_result && !py_compare_op("<=", &t175_cmp, &t176_cmp) { t174_cmp_result = false; }
    v_bool(t174_cmp_result)
}) {
            items.push(cell_load(&v_item, "item"));
        }
    }
    v_list(items)
} });
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("entries_between_values")))) {
        signal_return(py_call(&py_builtin("dict"), &vec![cell_load(&v_selected, "selected")], &Vec::new()));
    }
    signal_return({ let v_selected = v_selected.clone(); {
    let v__ = cell(v_unbound());
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t177_iter = py_iterate(&cell_load(&v_selected, "selected"));
    loop {
        let Some(t178_item) = py_iter_next(&t177_iter) else { break; };
        let t179_unpack = py_unpack(&t178_item, 2);
        cell_store(&v__, t179_unpack[0].clone());
        cell_store(&v_value, t179_unpack[1].clone());
        items.push(cell_load(&v_value, "value"));
    }
    v_list(items)
} });
} })
})), ("_dict_expansion13_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t180_bound = py_bind("_dict_expansion13_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t180_bound[0].clone());
let v_values = cell(t180_bound[1].clone());
let v_line = cell(t180_bound[2].clone());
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
py_run_func({ let v_after = v_after.clone(); let v_averages = v_averages.clone(); let v_base = v_base.clone(); let v_before = v_before.clone(); let v_bound = v_bound.clone(); let v_extra = v_extra.clone(); let v_index = v_index.clone(); let v_items = v_items.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_numbers = v_numbers.clone(); let v_numeric_bound = v_numeric_bound.clone(); let v_ordered = v_ordered.clone(); let v_pick = v_pick.clone(); let v_selected = v_selected.clone(); let v_self = v_self.clone(); let v_size = v_size.clone(); let v_sizes = v_sizes.clone(); let v_start = v_start.clone(); let v_starts = v_starts.clone(); let v_string_bound = v_string_bound.clone(); let v_target = v_target.clone(); let v_value = v_value.clone(); let v_values = v_values.clone(); let v_values_are_numeric = v_values_are_numeric.clone(); move || {
    cell_store(&v_target, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_dict"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    cell_store(&v_items, py_call(&py_builtin("list"), &vec![py_call(&py_attr(&cell_load(&v_target, "target"), "items"), &Vec::new(), &Vec::new())], &Vec::new()));
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_quarter_entries"), v_str("second_quarter_entries"), v_str("third_quarter_entries"), v_str("fourth_quarter_entries")]), &cell_load(&v_name, "name")))) {
        let t181_unpack = py_unpack(&py_call(&py_builtin("divmod"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new()), v_int(4)], &Vec::new()), 2);
        cell_store(&v_base, t181_unpack[0].clone());
        cell_store(&v_extra, t181_unpack[1].clone());
        cell_store(&v_sizes, { let v_base = v_base.clone(); let v_extra = v_extra.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t182_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(4)], &Vec::new()));
    loop {
        let Some(t183_item) = py_iter_next(&t182_iter) else { break; };
        cell_store(&v_index, t183_item);
        items.push(py_bin_op("+", &cell_load(&v_base, "base"), &py_cond(py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_index, "index"), &cell_load(&v_extra, "extra")))), move || v_int(1), move || v_int(0))));
    }
    v_list(items)
} });
        cell_store(&v_starts, v_list(vec![v_int(0)]));
        let t184_iter = py_iterate(&py_subscript(&cell_load(&v_sizes, "sizes"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_unary("-", &v_int(1)), step: v_none() }))));
        loop {
            let Some(t186_item) = py_iter_next(&t184_iter) else { break; };
            cell_store(&v_size, t186_item);
            let t187_code = py_run_loop_body({ let v_starts = v_starts.clone(); let v_size = v_size.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_starts, "starts"), "append"), &vec![py_bin_op("+", &py_subscript(&cell_load(&v_starts, "starts"), &py_unary("-", &v_int(1))), &cell_load(&v_size, "size"))], &Vec::new());
} });
            if t187_code == 1 { break; }
        }
        cell_store(&v_index, py_call(&py_attr(&v_tuple(vec![v_str("first_quarter_entries"), v_str("second_quarter_entries"), v_str("third_quarter_entries"), v_str("fourth_quarter_entries")]), "index"), &vec![cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_start, py_subscript(&cell_load(&v_starts, "starts"), &cell_load(&v_index, "index")));
        signal_return(py_call(&py_builtin("dict"), &vec![py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_start, "start"), &py_subscript(&cell_load(&v_sizes, "sizes"), &cell_load(&v_index, "index"))), step: v_none() })))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("adjacent_value_averages")))) {
        cell_store(&v_numbers, py_call(&py_attr(&cell_load(&v_self, "self"), "_numeric_dict_values"), &vec![cell_load(&v_target, "target"), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_ordered, py_call(&py_builtin("list"), &vec![py_call(&py_attr(&cell_load(&v_numbers, "numbers"), "values"), &Vec::new(), &Vec::new())], &Vec::new()));
        cell_store(&v_averages, v_list(vec![]));
        let t188_iter = py_iterate(&py_call(&py_builtin("zip"), &vec![cell_load(&v_ordered, "ordered"), py_subscript(&cell_load(&v_ordered, "ordered"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() })))], &Vec::new()));
        loop {
            let Some(t190_item) = py_iter_next(&t188_iter) else { break; };
            let t191_unpack = py_unpack(&t190_item, 2);
            cell_store(&v_before, t191_unpack[0].clone());
            cell_store(&v_after, t191_unpack[1].clone());
            let t192_code = py_run_loop_body({ let v_value = v_value.clone(); let v_self = v_self.clone(); let v_before = v_before.clone(); let v_after = v_after.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_averages = v_averages.clone(); move || {
    let t194_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_value = v_value.clone(); let v_self = v_self.clone(); let v_before = v_before.clone(); let v_after = v_after.clone(); move || {
    cell_store(&v_value, py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![v_list(vec![cell_load(&v_before, "before"), cell_load(&v_after, "after")])], &Vec::new()), &v_int(2)));
} }));
    match t194_result {
        Ok(()) => {}
        Err(t195_exc) => {
            let t195_exc = match t195_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t196_matched = false;
            if !t196_matched && py_exc_matches(&t195_exc, &py_builtin("OverflowError")) {
                t196_matched = true;
                py_current_exc_push(t195_exc.clone());
                let t197_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                if let Err(payload) = t197_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t196_matched {
                py_raise_value(t195_exc);
            }
        }
    }
    if py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("float")], &Vec::new()), { let v_value = v_value.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_dict_expansion.math"), "math"), "isfinite"), &vec![cell_load(&v_value, "value")], &Vec::new()))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
    }
    let _ = py_call(&py_attr(&cell_load(&v_averages, "averages"), "append"), &vec![cell_load(&v_value, "value")], &Vec::new());
} });
            if t192_code == 1 { break; }
        }
        signal_return(cell_load(&v_averages, "averages"));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("adjacent_value_maxima"), v_str("adjacent_value_minima")]), &cell_load(&v_name, "name")))) {
        let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_require_orderable_dict_values"), &vec![cell_load(&v_items, "items"), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new());
        cell_store(&v_ordered, { let v_items = v_items.clone(); {
    let v__ = cell(v_unbound());
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t198_iter = py_iterate(&cell_load(&v_items, "items"));
    loop {
        let Some(t199_item) = py_iter_next(&t198_iter) else { break; };
        let t200_unpack = py_unpack(&t199_item, 2);
        cell_store(&v__, t200_unpack[0].clone());
        cell_store(&v_value, t200_unpack[1].clone());
        items.push(cell_load(&v_value, "value"));
    }
    v_list(items)
} });
        cell_store(&v_pick, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("adjacent_value_maxima")))), move || py_builtin("max"), move || py_builtin("min")));
        signal_return({ let v_ordered = v_ordered.clone(); let v_pick = v_pick.clone(); {
    let v_after = cell(v_unbound());
    let v_before = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t201_iter = py_iterate(&py_call(&py_builtin("zip"), &vec![cell_load(&v_ordered, "ordered"), py_subscript(&cell_load(&v_ordered, "ordered"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() })))], &Vec::new()));
    loop {
        let Some(t202_item) = py_iter_next(&t201_iter) else { break; };
        let t203_unpack = py_unpack(&t202_item, 2);
        cell_store(&v_before, t203_unpack[0].clone());
        cell_store(&v_after, t203_unpack[1].clone());
        items.push(py_call(&cell_load(&v_pick, "pick"), &vec![cell_load(&v_before, "before"), cell_load(&v_after, "after")], &Vec::new()));
    }
    v_list(items)
} });
    }
    cell_store(&v_bound, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
    cell_store(&v_numeric_bound, py_and(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion._is_number"), "_is_number"), &vec![cell_load(&v_bound, "bound")], &Vec::new()), { let v_bound = v_bound.clone(); move || py_call(&py_attr(&py_load_global(&g_get("_evaluator_dict_expansion.math"), "math"), "isfinite"), &vec![cell_load(&v_bound, "bound")], &Vec::new()) }));
    cell_store(&v_string_bound, py_call(&py_builtin("isinstance"), &vec![cell_load(&v_bound, "bound"), py_builtin("str")], &Vec::new()));
    if py_truthy(&v_bool(!py_truthy(&py_or(&cell_load(&v_numeric_bound, "numeric_bound"), { let v_string_bound = v_string_bound.clone(); move || cell_load(&v_string_bound, "string_bound") })))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の境界は有限の数値か文字列で書いてください"]))], &Vec::new()));
    }
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_require_orderable_dict_values"), &vec![cell_load(&v_items, "items"), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new());
    if py_truthy(&cell_load(&v_items, "items")) {
        cell_store(&v_values_are_numeric, py_call(&py_load_global(&g_get("_evaluator_dict_expansion._is_number"), "_is_number"), &vec![py_subscript(&py_subscript(&cell_load(&v_items, "items"), &v_int(0)), &v_int(1))], &Vec::new()));
        if py_truthy(&v_bool((!py_eq(&cell_load(&v_values_are_numeric, "values_are_numeric"), &cell_load(&v_numeric_bound, "numeric_bound"))))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の境界は値と同じ種類で書いてください"]))], &Vec::new()));
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_values_at_least")))) {
        signal_return(py_call(&py_builtin("sum"), &vec![{ let v_items = v_items.clone(); let v_bound = v_bound.clone(); {
    let v__ = cell(v_unbound());
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_items, "items")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t204_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v__ = v__.clone(); let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t204_pull = t204_pull.clone(); let v_items = v_items.clone(); let v_bound = v_bound.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t205_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t205_item) = t205_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t206_unpack = py_unpack(&t205_item, 2);
                cell_store(&v__, t206_unpack[0].clone());
                cell_store(&v_value, t206_unpack[1].clone());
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
} }], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_values_at_most")))) {
        signal_return(py_call(&py_builtin("sum"), &vec![{ let v_items = v_items.clone(); let v_bound = v_bound.clone(); {
    let v__ = cell(v_unbound());
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_items, "items")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t207_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v__ = v__.clone(); let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t207_pull = t207_pull.clone(); let v_items = v_items.clone(); let v_bound = v_bound.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t208_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t208_item) = t208_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t209_unpack = py_unpack(&t208_item, 2);
                cell_store(&v__, t209_unpack[0].clone());
                cell_store(&v_value, t209_unpack[1].clone());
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
} }], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("entries_above_values"), v_str("values_above_values")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_selected, { let v_items = v_items.clone(); let v_bound = v_bound.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t210_iter = py_iterate(&cell_load(&v_items, "items"));
    loop {
        let Some(t211_item) = py_iter_next(&t210_iter) else { break; };
        cell_store(&v_item, t211_item);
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
    let t212_iter = py_iterate(&cell_load(&v_items, "items"));
    loop {
        let Some(t213_item) = py_iter_next(&t212_iter) else { break; };
        cell_store(&v_item, t213_item);
        if py_truthy(&v_bool(py_compare_op("<", &py_subscript(&cell_load(&v_item, "item"), &v_int(1)), &cell_load(&v_bound, "bound")))) {
            items.push(cell_load(&v_item, "item"));
        }
    }
    v_list(items)
} });
    }
    if py_truthy(&py_call(&py_attr(&cell_load(&v_name, "name"), "startswith"), &vec![v_str("entries_")], &Vec::new())) {
        signal_return(py_call(&py_builtin("dict"), &vec![cell_load(&v_selected, "selected")], &Vec::new()));
    }
    signal_return({ let v_selected = v_selected.clone(); {
    let v__ = cell(v_unbound());
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t214_iter = py_iterate(&cell_load(&v_selected, "selected"));
    loop {
        let Some(t215_item) = py_iter_next(&t214_iter) else { break; };
        let t216_unpack = py_unpack(&t215_item, 2);
        cell_store(&v__, t216_unpack[0].clone());
        cell_store(&v_value, t216_unpack[1].clone());
        items.push(cell_load(&v_value, "value"));
    }
    v_list(items)
} });
} })
})), ("_require_orderable_dict_values", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t217_bound = py_bind("_require_orderable_dict_values", &["items", "line", "name"], vec![], &[], vec![], args, kwargs);
let v_items = cell(t217_bound[0].clone());
let v_line = cell(t217_bound[1].clone());
let v_name = cell(t217_bound[2].clone());
let v_values = cell(v_unbound());
py_run_func({ let v_items = v_items.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_values = v_values.clone(); move || {
    cell_store(&v_values, { let v_items = v_items.clone(); {
    let v__ = cell(v_unbound());
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t218_iter = py_iterate(&cell_load(&v_items, "items"));
    loop {
        let Some(t219_item) = py_iter_next(&t218_iter) else { break; };
        let t220_unpack = py_unpack(&t219_item, 2);
        cell_store(&v__, t220_unpack[0].clone());
        cell_store(&v_value, t220_unpack[1].clone());
        items.push(cell_load(&v_value, "value"));
    }
    v_list(items)
} });
    if py_truthy(&v_bool(!py_truthy(&py_or(&py_call(&py_builtin("all"), &vec![{ let v_values = v_values.clone(); {
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_values, "values")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t223_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t223_pull = t223_pull.clone(); let v_values = v_values.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t224_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t224_item) = t224_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_value, t224_item);
                return Some(py_and(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion._is_number"), "_is_number"), &vec![cell_load(&v_value, "value")], &Vec::new()), { let v_value = v_value.clone(); move || py_call(&py_attr(&py_load_global(&g_get("_evaluator_dict_expansion.math"), "math"), "isfinite"), &vec![cell_load(&v_value, "value")], &Vec::new()) }));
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
} }], &Vec::new()), { let v_values = v_values.clone(); move || py_call(&py_builtin("all"), &vec![{ let v_values = v_values.clone(); {
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_values, "values")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t221_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t221_pull = t221_pull.clone(); let v_values = v_values.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t222_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t222_item) = t222_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_value, t222_item);
                return Some(py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("str")], &Vec::new()));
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
} }], &Vec::new()) })))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは値が有限の数値だけか文字列だけの辞書です"]))], &Vec::new()));
    }
} })
})), ("_round_dict_value", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t225_bound = py_bind("_round_dict_value", &["value", "digits", "line"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t225_bound[0].clone());
let v_digits = cell(t225_bound[1].clone());
let v_line = cell(t225_bound[2].clone());
let v_context = cell(v_unbound());
let v_decimal_value = cell(v_unbound());
let v_precision = cell(v_unbound());
let v_result = cell(v_unbound());
let v_rounded = cell(v_unbound());
py_run_func({ let v_context = v_context.clone(); let v_decimal_value = v_decimal_value.clone(); let v_digits = v_digits.clone(); let v_line = v_line.clone(); let v_precision = v_precision.clone(); let v_result = v_result.clone(); let v_rounded = v_rounded.clone(); let v_value = v_value.clone(); move || {
    if py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("int")], &Vec::new()), { let v_digits = v_digits.clone(); move || v_bool(py_compare_op(">=", &cell_load(&v_digits, "digits"), &v_int(0))) })) {
        signal_return(cell_load(&v_value, "value"));
    }
    cell_store(&v_decimal_value, py_cond(py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("int")], &Vec::new())), { let v_value = v_value.clone(); move || py_call(&py_load_global(&g_get("_evaluator_dict_expansion.Decimal"), "Decimal"), &vec![cell_load(&v_value, "value")], &Vec::new()) }, { let v_value = v_value.clone(); move || py_call(&py_load_global(&g_get("_evaluator_dict_expansion.Decimal"), "Decimal"), &vec![py_call(&py_builtin("str"), &vec![cell_load(&v_value, "value")], &Vec::new())], &Vec::new()) }));
    cell_store(&v_precision, py_call(&py_builtin("max"), &vec![v_int(50), py_bin_op("+", &py_bin_op("+", &py_call(&py_builtin("len"), &vec![py_attr(&py_call(&py_attr(&cell_load(&v_decimal_value, "decimal_value"), "as_tuple"), &Vec::new(), &Vec::new()), "digits")], &Vec::new()), &py_call(&py_builtin("abs"), &vec![cell_load(&v_digits, "digits")], &Vec::new())), &v_int(10)), py_cond(py_truthy(&cell_load(&v_decimal_value, "decimal_value")), { let v_decimal_value = v_decimal_value.clone(); let v_digits = v_digits.clone(); move || py_bin_op("+", &py_bin_op("+", &py_call(&py_attr(&cell_load(&v_decimal_value, "decimal_value"), "adjusted"), &Vec::new(), &Vec::new()), &py_call(&py_builtin("abs"), &vec![cell_load(&v_digits, "digits")], &Vec::new())), &v_int(10)) }, move || v_int(50))], &Vec::new()));
    let t226_mgr = py_call(&py_load_global(&g_get("_evaluator_dict_expansion.localcontext"), "localcontext"), &Vec::new(), &Vec::new());
    let t227_entered = py_with_enter(&t226_mgr);
    cell_store(&v_context, t227_entered);
    let t228_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_context = v_context.clone(); let v_precision = v_precision.clone(); let v_rounded = v_rounded.clone(); let v_decimal_value = v_decimal_value.clone(); let v_digits = v_digits.clone(); move || {
    py_set_attr(&cell_load(&v_context, "context"), "prec", cell_load(&v_precision, "precision"));
    cell_store(&v_rounded, py_call(&py_attr(&cell_load(&v_decimal_value, "decimal_value"), "quantize"), &vec![py_call(&py_attr(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.Decimal"), "Decimal"), &vec![v_int(1)], &Vec::new()), "scaleb"), &vec![py_unary("-", &cell_load(&v_digits, "digits"))], &Vec::new())], &py_kwargs(vec![(Some("rounding"), py_load_global(&g_get("_evaluator_dict_expansion.ROUND_HALF_UP"), "ROUND_HALF_UP"))])));
} }));
    match t228_result {
        Ok(()) => { py_with_exit(&t226_mgr, None); }
        Err(t229_payload) => {
            match t229_payload.downcast::<Value>() {
                Ok(boxed) => {
                    if !py_with_exit(&t226_mgr, Some(&*boxed)) {
                        py_raise_value(*boxed);
                    }
                }
                Err(payload) => {
                    py_with_exit(&t226_mgr, None);
                    std::panic::resume_unwind(payload);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_digits, "digits"), &v_int(0)))) {
        signal_return(py_call(&py_builtin("int"), &vec![cell_load(&v_rounded, "rounded")], &Vec::new()));
    }
    cell_store(&v_result, py_call(&py_builtin("float"), &vec![cell_load(&v_rounded, "rounded")], &Vec::new()));
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_dict_expansion.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": round_values の結果が大きすぎます"]))], &Vec::new()));
    }
    signal_return(cell_load(&v_result, "result"));
} })
})), ("_map_keys_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t230_bound = py_bind("_map_keys_builtin", &["target", "operation", "line"], vec![], &[], vec![], args, kwargs);
let v_target = cell(t230_bound[0].clone());
let v_operation = cell(t230_bound[1].clone());
let v_line = cell(t230_bound[2].clone());
let v_self = cell(self_value.clone());
let v_key = cell(v_unbound());
let v_new_key = cell(v_unbound());
let v_result = cell(v_unbound());
let v_value = cell(v_unbound());
py_run_func({ let v_key = v_key.clone(); let v_line = v_line.clone(); let v_new_key = v_new_key.clone(); let v_operation = v_operation.clone(); let v_result = v_result.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_value = v_value.clone(); move || {
    if py_truthy(&v_bool((!py_contains(&v_tuple(vec![v_str("upper"), v_str("lower"), v_str("trim")]), &cell_load(&v_operation, "operation"))))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": map_keys の変換は \"upper\" / \"lower\" / \"trim\" のどれかで書いてください"]))], &Vec::new()));
    }
    cell_store(&v_result, py_dict_literal(vec![]));
    let t231_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_target, "target"), "items"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t233_item) = py_iter_next(&t231_iter) else { break; };
        let t234_unpack = py_unpack(&t233_item, 2);
        cell_store(&v_key, t234_unpack[0].clone());
        cell_store(&v_value, t234_unpack[1].clone());
        let t235_code = py_run_loop_body({ let v_operation = v_operation.clone(); let v_new_key = v_new_key.clone(); let v_key = v_key.clone(); let v_line = v_line.clone(); let v_result = v_result.clone(); let v_value = v_value.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_operation, "operation"), &v_str("upper")))) {
        cell_store(&v_new_key, py_call(&py_attr(&cell_load(&v_key, "key"), "upper"), &Vec::new(), &Vec::new()));
    } else {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_operation, "operation"), &v_str("lower")))) {
            cell_store(&v_new_key, py_call(&py_attr(&cell_load(&v_key, "key"), "lower"), &Vec::new(), &Vec::new()));
        } else {
            cell_store(&v_new_key, py_call(&py_attr(&cell_load(&v_key, "key"), "strip"), &Vec::new(), &Vec::new()));
        }
    }
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_new_key, "new_key")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": map_keys のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' は変換すると空になります"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&cell_load(&v_result, "result"), &cell_load(&v_new_key, "new_key")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": map_keys の新しいキー '", &py_fstr_value(&cell_load(&v_new_key, "new_key"), 0, ""), "' が重なっています"]))], &Vec::new()));
    }
    py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_new_key, "new_key"), &cell_load(&v_value, "value"));
} });
        if t235_code == 1 { break; }
    }
    signal_return(cell_load(&v_result, "result"));
} })
})), ("_unflatten_dict", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t236_bound = py_bind("_unflatten_dict", &["target", "separator", "line"], vec![], &[], vec![], args, kwargs);
let v_target = cell(t236_bound[0].clone());
let v_separator = cell(t236_bound[1].clone());
let v_line = cell(t236_bound[2].clone());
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
py_run_func({ let v_created = v_created.clone(); let v_current = v_current.clone(); let v_existing = v_existing.clone(); let v_key = v_key.clone(); let v_last = v_last.clone(); let v_line = v_line.clone(); let v_nested = v_nested.clone(); let v_part = v_part.clone(); let v_parts = v_parts.clone(); let v_result = v_result.clone(); let v_separator = v_separator.clone(); let v_target = v_target.clone(); let v_value = v_value.clone(); move || {
    cell_store(&v_result, py_dict_literal(vec![]));
    cell_store(&v_created, py_call(&py_builtin("set"), &Vec::new(), &Vec::new()));
    let t237_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_target, "target"), "items"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t239_item) = py_iter_next(&t237_iter) else { break; };
        let t240_unpack = py_unpack(&t239_item, 2);
        cell_store(&v_key, t240_unpack[0].clone());
        cell_store(&v_value, t240_unpack[1].clone());
        let t241_code = py_run_loop_body({ let v_parts = v_parts.clone(); let v_key = v_key.clone(); let v_separator = v_separator.clone(); let v_line = v_line.clone(); let v_current = v_current.clone(); let v_result = v_result.clone(); let v_part = v_part.clone(); let v_existing = v_existing.clone(); let v_nested = v_nested.clone(); let v_created = v_created.clone(); let v_last = v_last.clone(); let v_value = v_value.clone(); move || {
    cell_store(&v_parts, py_call(&py_attr(&cell_load(&v_key, "key"), "split"), &vec![cell_load(&v_separator, "separator")], &Vec::new()));
    if py_truthy(&py_call(&py_builtin("any"), &vec![{ let v_parts = v_parts.clone(); {
    let v_part = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_parts, "parts")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t242_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_part = v_part.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t242_pull = t242_pull.clone(); let v_parts = v_parts.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t243_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t243_item) = t243_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_part, t243_item);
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
} }], &Vec::new())) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": unflatten_dict のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' に空の部分があります"]))], &Vec::new()));
    }
    cell_store(&v_current, cell_load(&v_result, "result"));
    let t244_iter = py_iterate(&py_subscript(&cell_load(&v_parts, "parts"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_unary("-", &v_int(1)), step: v_none() }))));
    loop {
        let Some(t246_item) = py_iter_next(&t244_iter) else { break; };
        cell_store(&v_part, t246_item);
        let t247_code = py_run_loop_body({ let v_existing = v_existing.clone(); let v_current = v_current.clone(); let v_part = v_part.clone(); let v_nested = v_nested.clone(); let v_created = v_created.clone(); let v_line = v_line.clone(); let v_key = v_key.clone(); move || {
    cell_store(&v_existing, py_call(&py_attr(&cell_load(&v_current, "current"), "get"), &vec![cell_load(&v_part, "part")], &Vec::new()));
    if py_truthy(&v_bool((!py_contains(&cell_load(&v_current, "current"), &cell_load(&v_part, "part"))))) {
        cell_store(&v_nested, py_dict_literal(vec![]));
        py_set_item(&cell_load(&v_current, "current"), &cell_load(&v_part, "part"), &cell_load(&v_nested, "nested"));
        let _ = py_call(&py_attr(&cell_load(&v_created, "created"), "add"), &vec![py_call(&py_builtin("id"), &vec![cell_load(&v_nested, "nested")], &Vec::new())], &Vec::new());
        cell_store(&v_current, cell_load(&v_nested, "nested"));
    } else {
        if py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_existing, "existing"), py_builtin("dict")], &Vec::new()), { let v_existing = v_existing.clone(); let v_created = v_created.clone(); move || v_bool(py_contains(&cell_load(&v_created, "created"), &py_call(&py_builtin("id"), &vec![cell_load(&v_existing, "existing")], &Vec::new()))) })) {
            cell_store(&v_current, cell_load(&v_existing, "existing"));
        } else {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": unflatten_dict のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' が他のキーと衝突しています"]))], &Vec::new()));
        }
    }
} });
        if t247_code == 1 { break; }
    }
    cell_store(&v_last, py_subscript(&cell_load(&v_parts, "parts"), &py_unary("-", &v_int(1))));
    if py_truthy(&v_bool(py_contains(&cell_load(&v_current, "current"), &cell_load(&v_last, "last")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": unflatten_dict のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' が他のキーと衝突しています"]))], &Vec::new()));
    }
    py_set_item(&cell_load(&v_current, "current"), &cell_load(&v_last, "last"), &cell_load(&v_value, "value"));
} });
        if t241_code == 1 { break; }
    }
    signal_return(cell_load(&v_result, "result"));
} })
})), ("_ranked_entries_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t248_bound = py_bind("_ranked_entries_builtin", &["name", "target", "count_value", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t248_bound[0].clone());
let v_target = cell(t248_bound[1].clone());
let v_count_value = cell(t248_bound[2].clone());
let v_line = cell(t248_bound[3].clone());
let v_self = cell(self_value.clone());
let v_count = cell(v_unbound());
let v_kinds = cell(v_unbound());
let v_ordered = cell(v_unbound());
py_run_func({ let v_count = v_count.clone(); let v_count_value = v_count_value.clone(); let v_kinds = v_kinds.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_ordered = v_ordered.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); move || {
    cell_store(&v_count, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![cell_load(&v_count_value, "count_value"), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("個数")], &Vec::new()));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(0)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の個数は 0 以上で書いてください"]))], &Vec::new()));
    }
    if py_truthy(&py_or(&v_bool(py_eq(&cell_load(&v_count, "count"), &v_int(0))), { let v_target = v_target.clone(); move || v_bool(!py_truthy(&cell_load(&v_target, "target"))) })) {
        signal_return(v_list(vec![]));
    }
    cell_store(&v_kinds, { let v_target = v_target.clone(); {
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t249_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_target, "target"), "values"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t250_item) = py_iter_next(&t249_iter) else { break; };
        cell_store(&v_value, t250_item);
        if py_truthy(&py_or(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion._is_number"), "_is_number"), &vec![cell_load(&v_value, "value")], &Vec::new()), { let v_value = v_value.clone(); move || py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("str")], &Vec::new()) })) {
            items.push(py_cond(py_truthy(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion._is_number"), "_is_number"), &vec![cell_load(&v_value, "value")], &Vec::new())), move || v_str("数値"), move || v_str("文字列")));
        }
    }
    py_to_set(&items)
} });
    if py_truthy(&py_or(&v_bool((!py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_kinds, "kinds")], &Vec::new()), &v_int(1)))), { let v_target = v_target.clone(); move || py_call(&py_builtin("any"), &vec![{ let v_target = v_target.clone(); {
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_attr(&cell_load(&v_target, "target"), "values"), &Vec::new(), &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t251_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t251_pull = t251_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t252_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t252_item) = t252_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_value, t252_item);
                return Some(v_bool(!py_truthy(&py_or(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion._is_number"), "_is_number"), &vec![cell_load(&v_value, "value")], &Vec::new()), { let v_value = v_value.clone(); move || py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("str")], &Vec::new()) }))));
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
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは値が数値だけ・文字列だけの辞書です"]))], &Vec::new()));
    }
    if py_truthy(&py_and(&v_bool(py_eq(&cell_load(&v_kinds, "kinds"), &py_set_literal(vec![v_str("数値")]))), { let v_target = v_target.clone(); move || py_call(&py_builtin("any"), &vec![{ let v_target = v_target.clone(); {
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_attr(&cell_load(&v_target, "target"), "values"), &Vec::new(), &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t253_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t253_pull = t253_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t254_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t254_item) = t254_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_value, t254_item);
                if !(py_truthy(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion._is_number"), "_is_number"), &vec![cell_load(&v_value, "value")], &Vec::new()))) { continue; }
                return Some(v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_dict_expansion.math"), "math"), "isfinite"), &vec![cell_load(&v_value, "value")], &Vec::new()))));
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
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の値は有限の数値で書いてください"]))], &Vec::new()));
    }
    cell_store(&v_ordered, py_call(&py_builtin("sorted"), &vec![py_call(&py_attr(&cell_load(&v_target, "target"), "items"), &Vec::new(), &Vec::new())], &py_kwargs(vec![(Some("key"), py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t255_bound = py_bind("<lambda>", &["item"], vec![], &[], vec![], args, kwargs);
let v_item = cell(t255_bound[0].clone());
py_run_func({ let v_item = v_item.clone(); move || {
    signal_return(py_subscript(&cell_load(&v_item, "item"), &v_int(1)));
} })
})), (Some("reverse"), v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("top_entries"))))])));
    signal_return({ let v_ordered = v_ordered.clone(); let v_count = v_count.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t256_iter = py_iterate(&py_subscript(&cell_load(&v_ordered, "ordered"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_count, "count"), step: v_none() }))));
    loop {
        let Some(t257_item) = py_iter_next(&t256_iter) else { break; };
        let t258_unpack = py_unpack(&t257_item, 2);
        cell_store(&v_key, t258_unpack[0].clone());
        cell_store(&v_value, t258_unpack[1].clone());
        items.push(py_dict_literal(vec![(Some(v_str("key")), cell_load(&v_key, "key")), (Some(v_str("value")), cell_load(&v_value, "value"))]));
    }
    v_list(items)
} });
} })
})), ("_require_path_keys", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t259_bound = py_bind("_require_path_keys", &["name", "path", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t259_bound[0].clone());
let v_path = cell(t259_bound[1].clone());
let v_line = cell(t259_bound[2].clone());
let v_index = cell(v_unbound());
let v_key = cell(v_unbound());
py_run_func({ let v_index = v_index.clone(); let v_key = v_key.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_path = v_path.clone(); move || {
    if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_path, "path"), py_builtin("list")], &Vec::new()))), { let v_path = v_path.clone(); move || v_bool(!py_truthy(&cell_load(&v_path, "path"))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のパスは空でない文字列のリストで書いてください"]))], &Vec::new()));
    }
    let t260_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_path, "path")], &py_kwargs(vec![(Some("start"), v_int(1))])));
    loop {
        let Some(t262_item) = py_iter_next(&t260_iter) else { break; };
        let t263_unpack = py_unpack(&t262_item, 2);
        cell_store(&v_index, t263_unpack[0].clone());
        cell_store(&v_key, t263_unpack[1].clone());
        let t264_code = py_run_loop_body({ let v_key = v_key.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_index = v_index.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_key, "key"), py_builtin("str")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のパスの ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 番目は文字列で書いてください"]))], &Vec::new()));
    }
} });
        if t264_code == 1 { break; }
    }
    signal_return(py_call(&py_builtin("list"), &vec![cell_load(&v_path, "path")], &Vec::new()));
} })
})), ("_set_path_dict", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t265_bound = py_bind("_set_path_dict", &["target", "path", "value", "line"], vec![], &[], vec![], args, kwargs);
let v_target = cell(t265_bound[0].clone());
let v_path = cell(t265_bound[1].clone());
let v_value = cell(t265_bound[2].clone());
let v_line = cell(t265_bound[3].clone());
let v_self = cell(self_value.clone());
let v_existing = cell(v_unbound());
let v_key = cell(v_unbound());
let v_result = cell(v_unbound());
py_run_func({ let v_existing = v_existing.clone(); let v_key = v_key.clone(); let v_line = v_line.clone(); let v_path = v_path.clone(); let v_result = v_result.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_value = v_value.clone(); move || {
    cell_store(&v_result, py_call(&py_builtin("dict"), &vec![cell_load(&v_target, "target")], &Vec::new()));
    cell_store(&v_key, py_subscript(&cell_load(&v_path, "path"), &v_int(0)));
    if py_truthy(&v_bool(py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_path, "path")], &Vec::new()), &v_int(1)))) {
        py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"), &cell_load(&v_value, "value"));
        signal_return(cell_load(&v_result, "result"));
    }
    cell_store(&v_existing, py_call(&py_attr(&cell_load(&v_target, "target"), "get"), &vec![cell_load(&v_key, "key")], &Vec::new()));
    if py_truthy(&v_bool((!py_contains(&cell_load(&v_target, "target"), &cell_load(&v_key, "key"))))) {
        cell_store(&v_existing, py_dict_literal(vec![]));
    } else {
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_existing, "existing"), py_builtin("dict")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": set_path のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の手前は辞書ではありません"]))], &Vec::new()));
        }
    }
    py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"), &py_call(&py_attr(&cell_load(&v_self, "self"), "_set_path_dict"), &vec![cell_load(&v_existing, "existing"), py_subscript(&cell_load(&v_path, "path"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))), cell_load(&v_value, "value"), cell_load(&v_line, "line")], &Vec::new()));
    signal_return(cell_load(&v_result, "result"));
} })
})), ("_remove_path_dict", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t266_bound = py_bind("_remove_path_dict", &["target", "path", "line"], vec![], &[], vec![], args, kwargs);
let v_target = cell(t266_bound[0].clone());
let v_path = cell(t266_bound[1].clone());
let v_line = cell(t266_bound[2].clone());
let v_self = cell(self_value.clone());
let v_existing = cell(v_unbound());
let v_key = cell(v_unbound());
let v_result = cell(v_unbound());
py_run_func({ let v_existing = v_existing.clone(); let v_key = v_key.clone(); let v_line = v_line.clone(); let v_path = v_path.clone(); let v_result = v_result.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); move || {
    cell_store(&v_key, py_subscript(&cell_load(&v_path, "path"), &v_int(0)));
    if py_truthy(&v_bool((!py_contains(&cell_load(&v_target, "target"), &cell_load(&v_key, "key"))))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": キー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' は辞書にありません", &py_fstr_value(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion._suggestion"), "_suggestion"), &vec![cell_load(&v_key, "key"), cell_load(&v_target, "target")], &Vec::new()), 0, "")]))], &Vec::new()));
    }
    cell_store(&v_result, py_call(&py_builtin("dict"), &vec![cell_load(&v_target, "target")], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_path, "path")], &Vec::new()), &v_int(1)))) {
        py_del_item(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"));
        signal_return(cell_load(&v_result, "result"));
    }
    cell_store(&v_existing, py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_key, "key")));
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_existing, "existing"), py_builtin("dict")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": remove_path のキー '", &py_fstr_value(&py_subscript(&cell_load(&v_path, "path"), &v_int(1)), 0, ""), "' の手前は辞書ではありません"]))], &Vec::new()));
    }
    py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"), &py_call(&py_attr(&cell_load(&v_self, "self"), "_remove_path_dict"), &vec![cell_load(&v_existing, "existing"), py_subscript(&cell_load(&v_path, "path"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))), cell_load(&v_line, "line")], &Vec::new()));
    signal_return(cell_load(&v_result, "result"));
} })
})), ("_numeric_dict_values", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t267_bound = py_bind("_numeric_dict_values", &["target", "line", "name"], vec![], &[], vec![], args, kwargs);
let v_target = cell(t267_bound[0].clone());
let v_line = cell(t267_bound[1].clone());
let v_name = cell(t267_bound[2].clone());
let v_key = cell(v_unbound());
let v_numbers = cell(v_unbound());
let v_value = cell(v_unbound());
py_run_func({ let v_key = v_key.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_numbers = v_numbers.clone(); let v_target = v_target.clone(); let v_value = v_value.clone(); move || {
    cell_store(&v_numbers, py_dict_literal(vec![]));
    let t268_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_target, "target"), "items"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t270_item) = py_iter_next(&t268_iter) else { break; };
        let t271_unpack = py_unpack(&t270_item, 2);
        cell_store(&v_key, t271_unpack[0].clone());
        cell_store(&v_value, t271_unpack[1].clone());
        let t272_code = py_run_loop_body({ let v_value = v_value.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_key = v_key.clone(); let v_numbers = v_numbers.clone(); move || {
    if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion._is_number"), "_is_number"), &vec![cell_load(&v_value, "value")], &Vec::new()))), { let v_value = v_value.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_dict_expansion.math"), "math"), "isfinite"), &vec![cell_load(&v_value, "value")], &Vec::new()))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の値は有限の数値で書いてください"]))], &Vec::new()));
    }
    py_set_item(&cell_load(&v_numbers, "numbers"), &cell_load(&v_key, "key"), &cell_load(&v_value, "value"));
} });
        if t272_code == 1 { break; }
    }
    signal_return(cell_load(&v_numbers, "numbers"));
} })
})), ("_extreme_entry_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t273_bound = py_bind("_extreme_entry_builtin", &["name", "target", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t273_bound[0].clone());
let v_target = cell(t273_bound[1].clone());
let v_line = cell(t273_bound[2].clone());
let v_self = cell(self_value.clone());
let v_key = cell(v_unbound());
let v_kinds = cell(v_unbound());
let v_pick = cell(v_unbound());
let v_value = cell(v_unbound());
py_run_func({ let v_key = v_key.clone(); let v_kinds = v_kinds.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_pick = v_pick.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_value = v_value.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_target, "target")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 空の辞書の", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), "は取り出せません"]))], &Vec::new()));
    }
    cell_store(&v_kinds, { let v_target = v_target.clone(); {
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t274_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_target, "target"), "values"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t275_item) = py_iter_next(&t274_iter) else { break; };
        cell_store(&v_value, t275_item);
        if py_truthy(&py_or(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion._is_number"), "_is_number"), &vec![cell_load(&v_value, "value")], &Vec::new()), { let v_value = v_value.clone(); move || py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("str")], &Vec::new()) })) {
            items.push(py_cond(py_truthy(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion._is_number"), "_is_number"), &vec![cell_load(&v_value, "value")], &Vec::new())), move || v_str("数値"), move || v_str("文字列")));
        }
    }
    py_to_set(&items)
} });
    if py_truthy(&py_or(&v_bool((!py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_kinds, "kinds")], &Vec::new()), &v_int(1)))), { let v_target = v_target.clone(); move || py_call(&py_builtin("any"), &vec![{ let v_target = v_target.clone(); {
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_attr(&cell_load(&v_target, "target"), "values"), &Vec::new(), &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t276_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t276_pull = t276_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t277_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t277_item) = t277_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_value, t277_item);
                return Some(v_bool(!py_truthy(&py_or(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion._is_number"), "_is_number"), &vec![cell_load(&v_value, "value")], &Vec::new()), { let v_value = v_value.clone(); move || py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("str")], &Vec::new()) }))));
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
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは値が数値だけ・文字列だけの辞書です"]))], &Vec::new()));
    }
    if py_truthy(&py_and(&v_bool(py_eq(&cell_load(&v_kinds, "kinds"), &py_set_literal(vec![v_str("数値")]))), { let v_target = v_target.clone(); move || py_call(&py_builtin("any"), &vec![{ let v_target = v_target.clone(); {
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_attr(&cell_load(&v_target, "target"), "values"), &Vec::new(), &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t278_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t278_pull = t278_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t279_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t279_item) = t279_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_value, t279_item);
                if !(py_truthy(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion._is_number"), "_is_number"), &vec![cell_load(&v_value, "value")], &Vec::new()))) { continue; }
                return Some(v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_dict_expansion.math"), "math"), "isfinite"), &vec![cell_load(&v_value, "value")], &Vec::new()))));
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
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の値は有限の数値で書いてください"]))], &Vec::new()));
    }
    cell_store(&v_pick, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("min_entry")))), move || py_builtin("min"), move || py_builtin("max")));
    let t281_unpack = py_unpack(&py_call(&cell_load(&v_pick, "pick"), &vec![py_call(&py_attr(&cell_load(&v_target, "target"), "items"), &Vec::new(), &Vec::new())], &py_kwargs(vec![(Some("key"), py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t280_bound = py_bind("<lambda>", &["item"], vec![], &[], vec![], args, kwargs);
let v_item = cell(t280_bound[0].clone());
py_run_func({ let v_item = v_item.clone(); move || {
    signal_return(py_subscript(&cell_load(&v_item, "item"), &v_int(1)));
} })
}))])), 2);
    cell_store(&v_key, t281_unpack[0].clone());
    cell_store(&v_value, t281_unpack[1].clone());
    signal_return(py_dict_literal(vec![(Some(v_str("key")), cell_load(&v_key, "key")), (Some(v_str("value")), cell_load(&v_value, "value"))]));
} })
})), ("_deep_merge_dicts", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t282_bound = py_bind("_deep_merge_dicts", &["target", "other"], vec![], &[], vec![], args, kwargs);
let v_target = cell(t282_bound[0].clone());
let v_other = cell(t282_bound[1].clone());
let v_self = cell(self_value.clone());
let v_key = cell(v_unbound());
let v_result = cell(v_unbound());
let v_value = cell(v_unbound());
py_run_func({ let v_key = v_key.clone(); let v_other = v_other.clone(); let v_result = v_result.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_value = v_value.clone(); move || {
    cell_store(&v_result, py_dict_literal(vec![]));
    let t283_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_target, "target"), "items"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t285_item) = py_iter_next(&t283_iter) else { break; };
        let t286_unpack = py_unpack(&t285_item, 2);
        cell_store(&v_key, t286_unpack[0].clone());
        cell_store(&v_value, t286_unpack[1].clone());
        let t287_code = py_run_loop_body({ let v_key = v_key.clone(); let v_other = v_other.clone(); let v_result = v_result.clone(); let v_value = v_value.clone(); let v_self = v_self.clone(); move || {
    if py_truthy(&v_bool((!py_contains(&cell_load(&v_other, "other"), &cell_load(&v_key, "key"))))) {
        py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"), &cell_load(&v_value, "value"));
    } else {
        if py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("dict")], &Vec::new()), { let v_other = v_other.clone(); let v_key = v_key.clone(); move || py_call(&py_builtin("isinstance"), &vec![py_subscript(&cell_load(&v_other, "other"), &cell_load(&v_key, "key")), py_builtin("dict")], &Vec::new()) })) {
            py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"), &py_call(&py_attr(&cell_load(&v_self, "self"), "_deep_merge_dicts"), &vec![cell_load(&v_value, "value"), py_subscript(&cell_load(&v_other, "other"), &cell_load(&v_key, "key"))], &Vec::new()));
        } else {
            py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"), &py_subscript(&cell_load(&v_other, "other"), &cell_load(&v_key, "key")));
        }
    }
} });
        if t287_code == 1 { break; }
    }
    let t288_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_other, "other"), "items"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t290_item) = py_iter_next(&t288_iter) else { break; };
        let t291_unpack = py_unpack(&t290_item, 2);
        cell_store(&v_key, t291_unpack[0].clone());
        cell_store(&v_value, t291_unpack[1].clone());
        let t292_code = py_run_loop_body({ let v_key = v_key.clone(); let v_target = v_target.clone(); let v_result = v_result.clone(); let v_value = v_value.clone(); move || {
    if py_truthy(&v_bool((!py_contains(&cell_load(&v_target, "target"), &cell_load(&v_key, "key"))))) {
        py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"), &cell_load(&v_value, "value"));
    }
} });
        if t292_code == 1 { break; }
    }
    signal_return(cell_load(&v_result, "result"));
} })
})), ("_flatten_dict_into", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t293_bound = py_bind("_flatten_dict_into", &["target", "prefix", "separator", "result", "line"], vec![], &[], vec![], args, kwargs);
let v_target = cell(t293_bound[0].clone());
let v_prefix = cell(t293_bound[1].clone());
let v_separator = cell(t293_bound[2].clone());
let v_result = cell(t293_bound[3].clone());
let v_line = cell(t293_bound[4].clone());
let v_self = cell(self_value.clone());
let v_flat_key = cell(v_unbound());
let v_key = cell(v_unbound());
let v_value = cell(v_unbound());
py_run_func({ let v_flat_key = v_flat_key.clone(); let v_key = v_key.clone(); let v_line = v_line.clone(); let v_prefix = v_prefix.clone(); let v_result = v_result.clone(); let v_self = v_self.clone(); let v_separator = v_separator.clone(); let v_target = v_target.clone(); let v_value = v_value.clone(); move || {
    let t294_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_target, "target"), "items"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t296_item) = py_iter_next(&t294_iter) else { break; };
        let t297_unpack = py_unpack(&t296_item, 2);
        cell_store(&v_key, t297_unpack[0].clone());
        cell_store(&v_value, t297_unpack[1].clone());
        let t298_code = py_run_loop_body({ let v_flat_key = v_flat_key.clone(); let v_prefix = v_prefix.clone(); let v_key = v_key.clone(); let v_separator = v_separator.clone(); let v_value = v_value.clone(); let v_self = v_self.clone(); let v_result = v_result.clone(); let v_line = v_line.clone(); move || {
    cell_store(&v_flat_key, py_cond(py_truthy(&v_bool(!py_truthy(&cell_load(&v_prefix, "prefix")))), { let v_prefix = v_prefix.clone(); let v_key = v_key.clone(); move || py_bin_op("+", &cell_load(&v_prefix, "prefix"), &cell_load(&v_key, "key")) }, { let v_prefix = v_prefix.clone(); let v_separator = v_separator.clone(); let v_key = v_key.clone(); move || py_bin_op("+", &py_bin_op("+", &cell_load(&v_prefix, "prefix"), &cell_load(&v_separator, "separator")), &cell_load(&v_key, "key")) }));
    if py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("dict")], &Vec::new()), { let v_value = v_value.clone(); move || cell_load(&v_value, "value") })) {
        let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_flatten_dict_into"), &vec![cell_load(&v_value, "value"), cell_load(&v_flat_key, "flat_key"), cell_load(&v_separator, "separator"), cell_load(&v_result, "result"), cell_load(&v_line, "line")], &Vec::new());
    } else {
        if py_truthy(&v_bool(py_contains(&cell_load(&v_result, "result"), &cell_load(&v_flat_key, "flat_key")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": flatten_dict のキー '", &py_fstr_value(&cell_load(&v_flat_key, "flat_key"), 0, ""), "' が重なっています"]))], &Vec::new()));
        } else {
            py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_flat_key, "flat_key"), &cell_load(&v_value, "value"));
        }
    }
} });
        if t298_code == 1 { break; }
    }
} })
}))], t1_class_vars.clone());
    g_set("_evaluator_dict_expansion._DictExpansionMixin", t299_class);
}
