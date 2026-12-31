// 📌 生成コード: src/asl/_evaluator_dict.py から gen.py で変換（手編集しない）
#![allow(unused_variables, unused_mut, dead_code)]
use crate::*;

pub fn asl_init__evaluator_dict() {
    g_set("_evaluator_dict.math", py_module_of("math"));
    g_set("_evaluator_dict.AslRuntimeError", py_load_global(&g_get("_evaluator_common.AslRuntimeError"), "AslRuntimeError"));
    g_set("_evaluator_dict._is_number", py_load_global(&g_get("_evaluator_common._is_number"), "_is_number"));
    g_set("_evaluator_dict._suggestion", py_load_global(&g_get("suggestions.suggestion"), "suggestion"));
    let t1_class_vars: std::rc::Rc<std::cell::RefCell<std::collections::HashMap<String, Value>>> = std::rc::Rc::new(std::cell::RefCell::new(std::collections::HashMap::new()));
    let t280_class = py_make_class("_DictMixin", vec![], vec![("_dict_expansion_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t2_bound = py_bind("_dict_expansion_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t2_bound[0].clone());
let v_values = cell(t2_bound[1].clone());
let v_line = cell(t2_bound[2].clone());
let v_self = cell(self_value.clone());
let v_key = cell(v_unbound());
let v_omitted = cell(v_unbound());
let v_other = cell(v_unbound());
let v_target = cell(v_unbound());
let v_wanted = cell(v_unbound());
py_run_func({ let v_key = v_key.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_omitted = v_omitted.clone(); let v_other = v_other.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_values = v_values.clone(); let v_wanted = v_wanted.clone(); move || {
    cell_store(&v_target, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_dict"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("merge_dicts")))) {
        cell_store(&v_other, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_dict"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        signal_return(py_dict_literal(vec![(None, cell_load(&v_target, "target")), (None, cell_load(&v_other, "other"))]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("get_or")))) {
        cell_store(&v_key, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_key"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        signal_return(py_cond(py_truthy(&v_bool(py_contains(&cell_load(&v_target, "target"), &cell_load(&v_key, "key")))), { let v_target = v_target.clone(); let v_key = v_key.clone(); move || py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_key, "key")) }, { let v_values = v_values.clone(); move || py_subscript(&cell_load(&v_values, "values"), &v_int(2)) }));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("entries")))) {
        signal_return({ let v_target = v_target.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t3_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_target, "target"), "items"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t4_item) = py_iter_next(&t3_iter) else { break; };
        let t5_unpack = py_unpack(&t4_item, 2);
        cell_store(&v_key, t5_unpack[0].clone());
        cell_store(&v_value, t5_unpack[1].clone());
        items.push(py_dict_literal(vec![(Some(v_str("key")), cell_load(&v_key, "key")), (Some(v_str("value")), cell_load(&v_value, "value"))]));
    }
    v_list(items)
} });
    }
    cell_store(&v_wanted, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_key_list"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    let t6_iter = py_iterate(&cell_load(&v_wanted, "wanted"));
    loop {
        let Some(t8_item) = py_iter_next(&t6_iter) else { break; };
        cell_store(&v_key, t8_item);
        let t9_code = py_run_loop_body({ let v_key = v_key.clone(); let v_target = v_target.clone(); let v_line = v_line.clone(); move || {
    if py_truthy(&v_bool((!py_contains(&cell_load(&v_target, "target"), &cell_load(&v_key, "key"))))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": キー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' は辞書にありません", &py_fstr_value(&py_call(&py_load_global(&g_get("_evaluator_dict._suggestion"), "_suggestion"), &vec![cell_load(&v_key, "key"), cell_load(&v_target, "target")], &Vec::new()), 0, "")]))], &Vec::new()));
    }
} });
        if t9_code == 1 { break; }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pick")))) {
        signal_return({ let v_wanted = v_wanted.clone(); let v_target = v_target.clone(); {
    let v_key = cell(v_unbound());
    let result = v_dict();
    let t10_iter = py_iterate(&cell_load(&v_wanted, "wanted"));
    loop {
        let Some(t11_item) = py_iter_next(&t10_iter) else { break; };
        cell_store(&v_key, t11_item);
        py_dict_set(&result, &cell_load(&v_key, "key"), &py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_key, "key")));
    }
    result
} });
    }
    cell_store(&v_omitted, py_call(&py_builtin("set"), &vec![cell_load(&v_wanted, "wanted")], &Vec::new()));
    signal_return({ let v_target = v_target.clone(); let v_omitted = v_omitted.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let result = v_dict();
    let t12_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_target, "target"), "items"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t13_item) = py_iter_next(&t12_iter) else { break; };
        let t14_unpack = py_unpack(&t13_item, 2);
        cell_store(&v_key, t14_unpack[0].clone());
        cell_store(&v_value, t14_unpack[1].clone());
        if py_truthy(&v_bool((!py_contains(&cell_load(&v_omitted, "omitted"), &cell_load(&v_key, "key"))))) {
            py_dict_set(&result, &cell_load(&v_key, "key"), &cell_load(&v_value, "value"));
        }
    }
    result
} });
} })
})), ("_from_entries_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t15_bound = py_bind("_from_entries_builtin", &["value", "line"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t15_bound[0].clone());
let v_line = cell(t15_bound[1].clone());
let v_self = cell(self_value.clone());
let v_entries = cell(v_unbound());
let v_entry = cell(v_unbound());
let v_index = cell(v_unbound());
let v_key = cell(v_unbound());
let v_result = cell(v_unbound());
py_run_func({ let v_entries = v_entries.clone(); let v_entry = v_entry.clone(); let v_index = v_index.clone(); let v_key = v_key.clone(); let v_line = v_line.clone(); let v_result = v_result.clone(); let v_self = v_self.clone(); let v_value = v_value.clone(); move || {
    cell_store(&v_entries, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_list"), &vec![cell_load(&v_value, "value"), cell_load(&v_line, "line"), v_str("from_entries")], &Vec::new()));
    cell_store(&v_result, py_dict_literal(vec![]));
    let t16_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_entries, "entries")], &py_kwargs(vec![(Some("start"), v_int(1))])));
    loop {
        let Some(t18_item) = py_iter_next(&t16_iter) else { break; };
        let t19_unpack = py_unpack(&t18_item, 2);
        cell_store(&v_index, t19_unpack[0].clone());
        cell_store(&v_entry, t19_unpack[1].clone());
        let t20_code = py_run_loop_body({ let v_entry = v_entry.clone(); let v_line = v_line.clone(); let v_index = v_index.clone(); let v_key = v_key.clone(); let v_result = v_result.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_entry, "entry"), py_builtin("dict")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": from_entries の ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 番目は辞書で書いてください"]))], &Vec::new()));
    }
    if py_truthy(&v_bool((!py_eq(&py_call(&py_builtin("set"), &vec![cell_load(&v_entry, "entry")], &Vec::new()), &py_set_literal(vec![v_str("key"), v_str("value")]))))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": from_entries の ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 番目はkey と value だけを持つ辞書で書いてください"]))], &Vec::new()));
    }
    cell_store(&v_key, py_subscript(&cell_load(&v_entry, "entry"), &v_str("key")));
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_key, "key"), py_builtin("str")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": from_entries の ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 番目のkey は文字列で書いてください"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&cell_load(&v_result, "result"), &cell_load(&v_key, "key")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": from_entries のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' が重なっています"]))], &Vec::new()));
    }
    py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"), &py_subscript(&cell_load(&v_entry, "entry"), &v_str("value")));
} });
        if t20_code == 1 { break; }
    }
    signal_return(cell_load(&v_result, "result"));
} })
})), ("_require_key_list", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t21_bound = py_bind("_require_key_list", &["value", "line", "name"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t21_bound[0].clone());
let v_line = cell(t21_bound[1].clone());
let v_name = cell(t21_bound[2].clone());
let v_index = cell(v_unbound());
let v_key = cell(v_unbound());
let v_keys = cell(v_unbound());
py_run_func({ let v_index = v_index.clone(); let v_key = v_key.clone(); let v_keys = v_keys.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_value = v_value.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("list")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のキーは文字列のリストで書いてください"]))], &Vec::new()));
    }
    cell_store(&v_keys, v_list(vec![]));
    let t22_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_value, "value")], &py_kwargs(vec![(Some("start"), v_int(1))])));
    loop {
        let Some(t24_item) = py_iter_next(&t22_iter) else { break; };
        let t25_unpack = py_unpack(&t24_item, 2);
        cell_store(&v_index, t25_unpack[0].clone());
        cell_store(&v_key, t25_unpack[1].clone());
        let t26_code = py_run_loop_body({ let v_key = v_key.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_index = v_index.clone(); let v_keys = v_keys.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_key, "key"), py_builtin("str")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のキーの ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 番目は文字列で書いてください"]))], &Vec::new()));
    }
    if py_truthy(&v_bool((!py_contains(&cell_load(&v_keys, "keys"), &cell_load(&v_key, "key"))))) {
        let _ = py_call(&py_attr(&cell_load(&v_keys, "keys"), "append"), &vec![cell_load(&v_key, "key")], &Vec::new());
    }
} });
        if t26_code == 1 { break; }
    }
    signal_return(cell_load(&v_keys, "keys"));
} })
})), ("_dict_expansion2_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t27_bound = py_bind("_dict_expansion2_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t27_bound[0].clone());
let v_values = cell(t27_bound[1].clone());
let v_line = cell(t27_bound[2].clone());
let v_self = cell(self_value.clone());
let v_defaults = cell(v_unbound());
let v_descending = cell(v_unbound());
let v_inverted = cell(v_unbound());
let v_key = cell(v_unbound());
let v_kinds = cell(v_unbound());
let v_matched = cell(v_unbound());
let v_matched_set = cell(v_unbound());
let v_ordered = cell(v_unbound());
let v_result = cell(v_unbound());
let v_target = cell(v_unbound());
let v_value = cell(v_unbound());
py_run_func({ let v_defaults = v_defaults.clone(); let v_descending = v_descending.clone(); let v_inverted = v_inverted.clone(); let v_key = v_key.clone(); let v_kinds = v_kinds.clone(); let v_line = v_line.clone(); let v_matched = v_matched.clone(); let v_matched_set = v_matched_set.clone(); let v_name = v_name.clone(); let v_ordered = v_ordered.clone(); let v_result = v_result.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_value = v_value.clone(); let v_values = v_values.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("zip_dict")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_zip_dict_builtin"), &vec![cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    cell_store(&v_target, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_dict"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("map_values")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_map_values_builtin"), &vec![cell_load(&v_target, "target"), py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("filter_type")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_filter_type_builtin"), &vec![cell_load(&v_target, "target"), py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("keep_value"), v_str("drop_value"), v_str("has_value"), v_str("keys_with_value")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_matched, { let v_target = v_target.clone(); let v_self = v_self.clone(); let v_values = v_values.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t28_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_target, "target"), "items"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t29_item) = py_iter_next(&t28_iter) else { break; };
        let t30_unpack = py_unpack(&t29_item, 2);
        cell_store(&v_key, t30_unpack[0].clone());
        cell_store(&v_value, t30_unpack[1].clone());
        if py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_equal"), &vec![cell_load(&v_value, "value"), py_subscript(&cell_load(&v_values, "values"), &v_int(1)), py_call(&py_builtin("set"), &Vec::new(), &Vec::new())], &Vec::new())) {
            items.push(cell_load(&v_key, "key"));
        }
    }
    v_list(items)
} });
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("has_value")))) {
            signal_return(py_call(&py_builtin("bool"), &vec![cell_load(&v_matched, "matched")], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("keys_with_value")))) {
            signal_return(cell_load(&v_matched, "matched"));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("keep_value")))) {
            signal_return({ let v_matched = v_matched.clone(); let v_target = v_target.clone(); {
    let v_key = cell(v_unbound());
    let result = v_dict();
    let t31_iter = py_iterate(&cell_load(&v_matched, "matched"));
    loop {
        let Some(t32_item) = py_iter_next(&t31_iter) else { break; };
        cell_store(&v_key, t32_item);
        py_dict_set(&result, &cell_load(&v_key, "key"), &py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_key, "key")));
    }
    result
} });
        }
        cell_store(&v_matched_set, py_call(&py_builtin("set"), &vec![cell_load(&v_matched, "matched")], &Vec::new()));
        signal_return({ let v_target = v_target.clone(); let v_matched_set = v_matched_set.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let result = v_dict();
    let t33_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_target, "target"), "items"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t34_item) = py_iter_next(&t33_iter) else { break; };
        let t35_unpack = py_unpack(&t34_item, 2);
        cell_store(&v_key, t35_unpack[0].clone());
        cell_store(&v_value, t35_unpack[1].clone());
        if py_truthy(&v_bool((!py_contains(&cell_load(&v_matched_set, "matched_set"), &cell_load(&v_key, "key"))))) {
            py_dict_set(&result, &cell_load(&v_key, "key"), &cell_load(&v_value, "value"));
        }
    }
    result
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("invert_dict")))) {
        cell_store(&v_inverted, py_dict_literal(vec![]));
        let t36_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_target, "target"), "items"), &Vec::new(), &Vec::new()));
        loop {
            let Some(t38_item) = py_iter_next(&t36_iter) else { break; };
            let t39_unpack = py_unpack(&t38_item, 2);
            cell_store(&v_key, t39_unpack[0].clone());
            cell_store(&v_value, t39_unpack[1].clone());
            let t40_code = py_run_loop_body({ let v_value = v_value.clone(); let v_line = v_line.clone(); let v_key = v_key.clone(); let v_inverted = v_inverted.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("str")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": invert_dict のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の値は文字列で書いてください"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&cell_load(&v_inverted, "inverted"), &cell_load(&v_value, "value")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": invert_dict の値 '", &py_fstr_value(&cell_load(&v_value, "value"), 0, ""), "' が重なっています"]))], &Vec::new()));
    }
    py_set_item(&cell_load(&v_inverted, "inverted"), &cell_load(&v_value, "value"), &cell_load(&v_key, "key"));
} });
            if t40_code == 1 { break; }
        }
        signal_return(cell_load(&v_inverted, "inverted"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("rename_keys")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_rename_keys_builtin"), &vec![cell_load(&v_target, "target"), py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("fill_defaults")))) {
        cell_store(&v_defaults, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_dict"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_result, py_call(&py_builtin("dict"), &vec![cell_load(&v_target, "target")], &Vec::new()));
        let t41_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_defaults, "defaults"), "items"), &Vec::new(), &Vec::new()));
        loop {
            let Some(t43_item) = py_iter_next(&t41_iter) else { break; };
            let t44_unpack = py_unpack(&t43_item, 2);
            cell_store(&v_key, t44_unpack[0].clone());
            cell_store(&v_value, t44_unpack[1].clone());
            let t45_code = py_run_loop_body({ let v_key = v_key.clone(); let v_result = v_result.clone(); let v_value = v_value.clone(); move || {
    if py_truthy(&v_bool((!py_contains(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"))))) {
        py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"), &cell_load(&v_value, "value"));
    }
} });
            if t45_code == 1 { break; }
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("get_path"), v_str("get_path_or")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_get_path_builtin"), &vec![cell_load(&v_name, "name"), cell_load(&v_target, "target"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    cell_store(&v_descending, py_call(&py_attr(&cell_load(&v_self, "self"), "_sort_descending"), &vec![cell_load(&v_values, "values"), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("sort_dict_by_key")))) {
        cell_store(&v_ordered, py_call(&py_builtin("sorted"), &vec![py_call(&py_attr(&cell_load(&v_target, "target"), "items"), &Vec::new(), &Vec::new())], &py_kwargs(vec![(Some("key"), py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t46_bound = py_bind("<lambda>", &["item"], vec![], &[], vec![], args, kwargs);
let v_item = cell(t46_bound[0].clone());
py_run_func({ let v_item = v_item.clone(); move || {
    signal_return(py_subscript(&cell_load(&v_item, "item"), &v_int(0)));
} })
})), (Some("reverse"), cell_load(&v_descending, "descending"))])));
        signal_return(py_call(&py_builtin("dict"), &vec![cell_load(&v_ordered, "ordered")], &Vec::new()));
    }
    cell_store(&v_kinds, { let v_target = v_target.clone(); {
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t47_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_target, "target"), "values"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t48_item) = py_iter_next(&t47_iter) else { break; };
        cell_store(&v_value, t48_item);
        if py_truthy(&py_or(&py_call(&py_load_global(&g_get("_evaluator_dict._is_number"), "_is_number"), &vec![cell_load(&v_value, "value")], &Vec::new()), { let v_value = v_value.clone(); move || py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("str")], &Vec::new()) })) {
            items.push(py_cond(py_truthy(&py_call(&py_load_global(&g_get("_evaluator_dict._is_number"), "_is_number"), &vec![cell_load(&v_value, "value")], &Vec::new())), move || v_str("数値"), move || v_str("文字列")));
        }
    }
    py_to_set(&items)
} });
    if py_truthy(&py_and(&cell_load(&v_target, "target"), { let v_kinds = v_kinds.clone(); let v_target = v_target.clone(); move || py_or(&v_bool((!py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_kinds, "kinds")], &Vec::new()), &v_int(1)))), { let v_target = v_target.clone(); move || py_call(&py_builtin("any"), &vec![{ let v_target = v_target.clone(); {
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_attr(&cell_load(&v_target, "target"), "values"), &Vec::new(), &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t49_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t49_pull = t49_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t50_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t50_item) = t50_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_value, t50_item);
                return Some(v_bool(!py_truthy(&py_or(&py_call(&py_load_global(&g_get("_evaluator_dict._is_number"), "_is_number"), &vec![cell_load(&v_value, "value")], &Vec::new()), { let v_value = v_value.clone(); move || py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("str")], &Vec::new()) }))));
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
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": sort_dict_by_value できるのは値が数値だけ・文字列だけの辞書です"]))], &Vec::new()));
    }
    if py_truthy(&py_and(&v_bool(py_eq(&cell_load(&v_kinds, "kinds"), &py_set_literal(vec![v_str("数値")]))), { let v_target = v_target.clone(); move || py_call(&py_builtin("any"), &vec![{ let v_target = v_target.clone(); {
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_attr(&cell_load(&v_target, "target"), "values"), &Vec::new(), &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t51_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t51_pull = t51_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t52_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t52_item) = t52_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_value, t52_item);
                if !(py_truthy(&py_call(&py_load_global(&g_get("_evaluator_dict._is_number"), "_is_number"), &vec![cell_load(&v_value, "value")], &Vec::new()))) { continue; }
                return Some(v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_dict.math"), "math"), "isfinite"), &vec![cell_load(&v_value, "value")], &Vec::new()))));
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
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": sort_dict_by_value の値は有限の数値で書いてください"]))], &Vec::new()));
    }
    cell_store(&v_ordered, py_call(&py_builtin("sorted"), &vec![py_call(&py_attr(&cell_load(&v_target, "target"), "items"), &Vec::new(), &Vec::new())], &py_kwargs(vec![(Some("key"), py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t53_bound = py_bind("<lambda>", &["item"], vec![], &[], vec![], args, kwargs);
let v_item = cell(t53_bound[0].clone());
py_run_func({ let v_item = v_item.clone(); move || {
    signal_return(py_subscript(&cell_load(&v_item, "item"), &v_int(1)));
} })
})), (Some("reverse"), cell_load(&v_descending, "descending"))])));
    signal_return(py_call(&py_builtin("dict"), &vec![cell_load(&v_ordered, "ordered")], &Vec::new()));
} })
})), ("_sort_descending", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t54_bound = py_bind("_sort_descending", &["values", "line", "name"], vec![], &[], vec![], args, kwargs);
let v_values = cell(t54_bound[0].clone());
let v_line = cell(t54_bound[1].clone());
let v_name = cell(t54_bound[2].clone());
let v_direction = cell(v_unbound());
py_run_func({ let v_direction = v_direction.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_values = v_values.clone(); move || {
    if py_truthy(&v_bool(py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_values, "values")], &Vec::new()), &v_int(1)))) {
        signal_return(v_bool(false));
    }
    cell_store(&v_direction, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_direction, "direction"), &v_str("asc")))) {
        signal_return(v_bool(false));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_direction, "direction"), &v_str("desc")))) {
        signal_return(v_bool(true));
    }
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の向きは \"asc\" か \"desc\" で書いてください"]))], &Vec::new()));
} })
})), ("_map_values_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t55_bound = py_bind("_map_values_builtin", &["target", "operation", "line"], vec![], &[], vec![], args, kwargs);
let v_target = cell(t55_bound[0].clone());
let v_operation = cell(t55_bound[1].clone());
let v_line = cell(t55_bound[2].clone());
let v_self = cell(self_value.clone());
let v_key = cell(v_unbound());
let v_result = cell(v_unbound());
let v_value = cell(v_unbound());
py_run_func({ let v_key = v_key.clone(); let v_line = v_line.clone(); let v_operation = v_operation.clone(); let v_result = v_result.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_value = v_value.clone(); move || {
    if py_truthy(&v_bool((!py_contains(&v_tuple(vec![v_str("text"), v_str("number"), v_str("upper"), v_str("lower"), v_str("trim")]), &cell_load(&v_operation, "operation"))))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": map_values の変換は \"text\" / \"number\" / \"upper\" / \"lower\" / \"trim\" のどれかで書いてください"]))], &Vec::new()));
    }
    cell_store(&v_result, py_dict_literal(vec![]));
    let t56_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_target, "target"), "items"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t58_item) = py_iter_next(&t56_iter) else { break; };
        let t59_unpack = py_unpack(&t58_item, 2);
        cell_store(&v_key, t59_unpack[0].clone());
        cell_store(&v_value, t59_unpack[1].clone());
        let t60_code = py_run_loop_body({ let v_operation = v_operation.clone(); let v_result = v_result.clone(); let v_key = v_key.clone(); let v_self = v_self.clone(); let v_value = v_value.clone(); let v_line = v_line.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_operation, "operation"), &v_str("text")))) {
        py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"), &py_call(&py_attr(&cell_load(&v_self, "self"), "_display"), &vec![cell_load(&v_value, "value")], &Vec::new()));
    } else {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_operation, "operation"), &v_str("number")))) {
            let t62_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_result = v_result.clone(); let v_key = v_key.clone(); let v_self = v_self.clone(); let v_value = v_value.clone(); let v_line = v_line.clone(); move || {
    py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"), &py_call(&py_attr(&cell_load(&v_self, "self"), "_to_number"), &vec![cell_load(&v_value, "value"), cell_load(&v_line, "line")], &Vec::new()));
} }));
            match t62_result {
                Ok(()) => {}
                Err(t63_exc) => {
                    let t63_exc = match t63_exc.downcast::<Value>() {
                        Ok(boxed) => *boxed,
                        Err(payload) => std::panic::resume_unwind(payload),
                    };
                    let mut t64_matched = false;
                    if !t64_matched && py_exc_matches(&t63_exc, &py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError")) {
                        t64_matched = true;
                        py_current_exc_push(t63_exc.clone());
                        let t65_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_key = v_key.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": map_values のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の値を数値に変換できません"]))], &Vec::new()));
} }));
                        py_current_exc_pop();
                        if let Err(payload) = t65_hresult {
                            std::panic::resume_unwind(payload);
                        }
                    }
                    if !t64_matched {
                        py_raise_value(t63_exc);
                    }
                }
            }
        } else {
            if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("str")], &Vec::new())))) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": map_values のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の値は文字列で書いてください"]))], &Vec::new()));
            }
            if py_truthy(&v_bool(py_eq(&cell_load(&v_operation, "operation"), &v_str("upper")))) {
                py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"), &py_call(&py_attr(&cell_load(&v_value, "value"), "upper"), &Vec::new(), &Vec::new()));
            } else {
                if py_truthy(&v_bool(py_eq(&cell_load(&v_operation, "operation"), &v_str("lower")))) {
                    py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"), &py_call(&py_attr(&cell_load(&v_value, "value"), "lower"), &Vec::new(), &Vec::new()));
                } else {
                    py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"), &py_call(&py_attr(&cell_load(&v_value, "value"), "strip"), &Vec::new(), &Vec::new()));
                }
            }
        }
    }
} });
        if t60_code == 1 { break; }
    }
    signal_return(cell_load(&v_result, "result"));
} })
})), ("_filter_type_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t66_bound = py_bind("_filter_type_builtin", &["target", "type_name", "line"], vec![], &[], vec![], args, kwargs);
let v_target = cell(t66_bound[0].clone());
let v_type_name = cell(t66_bound[1].clone());
let v_line = cell(t66_bound[2].clone());
let v_self = cell(self_value.clone());
py_run_func({ let v_line = v_line.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_type_name = v_type_name.clone(); move || {
    if py_truthy(&v_bool((!py_contains(&v_tuple(vec![v_str("数値"), v_str("文字列"), v_str("真偽値"), v_str("リスト"), v_str("辞書")]), &cell_load(&v_type_name, "type_name"))))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": filter_type の型は \"数値\" / \"文字列\" / \"真偽値\" / \"リスト\" / \"辞書\" のどれかで書いてください"]))], &Vec::new()));
    }
    signal_return({ let v_target = v_target.clone(); let v_self = v_self.clone(); let v_type_name = v_type_name.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let result = v_dict();
    let t67_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_target, "target"), "items"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t68_item) = py_iter_next(&t67_iter) else { break; };
        let t69_unpack = py_unpack(&t68_item, 2);
        cell_store(&v_key, t69_unpack[0].clone());
        cell_store(&v_value, t69_unpack[1].clone());
        if py_truthy(&v_bool(py_eq(&py_call(&py_attr(&cell_load(&v_self, "self"), "_type_builtin"), &vec![v_str("type_of"), cell_load(&v_value, "value")], &Vec::new()), &cell_load(&v_type_name, "type_name")))) {
            py_dict_set(&result, &cell_load(&v_key, "key"), &cell_load(&v_value, "value"));
        }
    }
    result
} });
} })
})), ("_rename_keys_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t70_bound = py_bind("_rename_keys_builtin", &["target", "mapping_value", "line"], vec![], &[], vec![], args, kwargs);
let v_target = cell(t70_bound[0].clone());
let v_mapping_value = cell(t70_bound[1].clone());
let v_line = cell(t70_bound[2].clone());
let v_self = cell(self_value.clone());
let v_key = cell(v_unbound());
let v_mapping = cell(v_unbound());
let v_new_key = cell(v_unbound());
let v_old_key = cell(v_unbound());
let v_result = cell(v_unbound());
let v_value = cell(v_unbound());
py_run_func({ let v_key = v_key.clone(); let v_line = v_line.clone(); let v_mapping = v_mapping.clone(); let v_mapping_value = v_mapping_value.clone(); let v_new_key = v_new_key.clone(); let v_old_key = v_old_key.clone(); let v_result = v_result.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_value = v_value.clone(); move || {
    cell_store(&v_mapping, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_dict"), &vec![cell_load(&v_mapping_value, "mapping_value"), cell_load(&v_line, "line"), v_str("rename_keys")], &Vec::new()));
    let t71_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_mapping, "mapping"), "items"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t73_item) = py_iter_next(&t71_iter) else { break; };
        let t74_unpack = py_unpack(&t73_item, 2);
        cell_store(&v_old_key, t74_unpack[0].clone());
        cell_store(&v_new_key, t74_unpack[1].clone());
        let t75_code = py_run_loop_body({ let v_old_key = v_old_key.clone(); let v_target = v_target.clone(); let v_line = v_line.clone(); let v_new_key = v_new_key.clone(); move || {
    if py_truthy(&v_bool((!py_contains(&cell_load(&v_target, "target"), &cell_load(&v_old_key, "old_key"))))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": キー '", &py_fstr_value(&cell_load(&v_old_key, "old_key"), 0, ""), "' は辞書にありません", &py_fstr_value(&py_call(&py_load_global(&g_get("_evaluator_dict._suggestion"), "_suggestion"), &vec![cell_load(&v_old_key, "old_key"), cell_load(&v_target, "target")], &Vec::new()), 0, "")]))], &Vec::new()));
    }
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_new_key, "new_key"), py_builtin("str")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": rename_keys のキー '", &py_fstr_value(&cell_load(&v_old_key, "old_key"), 0, ""), "' の新しい名前は文字列で書いてください"]))], &Vec::new()));
    }
} });
        if t75_code == 1 { break; }
    }
    cell_store(&v_result, py_dict_literal(vec![]));
    let t76_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_target, "target"), "items"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t78_item) = py_iter_next(&t76_iter) else { break; };
        let t79_unpack = py_unpack(&t78_item, 2);
        cell_store(&v_key, t79_unpack[0].clone());
        cell_store(&v_value, t79_unpack[1].clone());
        let t80_code = py_run_loop_body({ let v_new_key = v_new_key.clone(); let v_mapping = v_mapping.clone(); let v_key = v_key.clone(); let v_result = v_result.clone(); let v_line = v_line.clone(); let v_value = v_value.clone(); move || {
    cell_store(&v_new_key, py_call(&py_attr(&cell_load(&v_mapping, "mapping"), "get"), &vec![cell_load(&v_key, "key"), cell_load(&v_key, "key")], &Vec::new()));
    if py_truthy(&v_bool(py_contains(&cell_load(&v_result, "result"), &cell_load(&v_new_key, "new_key")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": rename_keys の新しいキー '", &py_fstr_value(&cell_load(&v_new_key, "new_key"), 0, ""), "' が重なっています"]))], &Vec::new()));
    }
    py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_new_key, "new_key"), &cell_load(&v_value, "value"));
} });
        if t80_code == 1 { break; }
    }
    signal_return(cell_load(&v_result, "result"));
} })
})), ("_get_path_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t81_bound = py_bind("_get_path_builtin", &["name", "target", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t81_bound[0].clone());
let v_target = cell(t81_bound[1].clone());
let v_values = cell(t81_bound[2].clone());
let v_line = cell(t81_bound[3].clone());
let v_self = cell(self_value.clone());
let v_current = cell(v_unbound());
let v_index = cell(v_unbound());
let v_key = cell(v_unbound());
let v_path = cell(v_unbound());
py_run_func({ let v_current = v_current.clone(); let v_index = v_index.clone(); let v_key = v_key.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_path = v_path.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_values = v_values.clone(); move || {
    cell_store(&v_path, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
    if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_path, "path"), py_builtin("list")], &Vec::new()))), { let v_path = v_path.clone(); move || v_bool(!py_truthy(&cell_load(&v_path, "path"))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のパスは空でない文字列のリストで書いてください"]))], &Vec::new()));
    }
    let t82_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_path, "path")], &py_kwargs(vec![(Some("start"), v_int(1))])));
    loop {
        let Some(t84_item) = py_iter_next(&t82_iter) else { break; };
        let t85_unpack = py_unpack(&t84_item, 2);
        cell_store(&v_index, t85_unpack[0].clone());
        cell_store(&v_key, t85_unpack[1].clone());
        let t86_code = py_run_loop_body({ let v_key = v_key.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_index = v_index.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_key, "key"), py_builtin("str")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のパスの ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 番目は文字列で書いてください"]))], &Vec::new()));
    }
} });
        if t86_code == 1 { break; }
    }
    cell_store(&v_current, cell_load(&v_target, "target"));
    let t87_iter = py_iterate(&cell_load(&v_path, "path"));
    loop {
        let Some(t89_item) = py_iter_next(&t87_iter) else { break; };
        cell_store(&v_key, t89_item);
        let t90_code = py_run_loop_body({ let v_current = v_current.clone(); let v_key = v_key.clone(); let v_name = v_name.clone(); let v_values = v_values.clone(); let v_line = v_line.clone(); let v_target = v_target.clone(); move || {
    if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_current, "current"), py_builtin("dict")], &Vec::new()))), { let v_key = v_key.clone(); let v_current = v_current.clone(); move || v_bool((!py_contains(&cell_load(&v_current, "current"), &cell_load(&v_key, "key")))) })) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("get_path_or")))) {
            signal_return(py_subscript(&cell_load(&v_values, "values"), &v_int(2)));
        }
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_current, "current"), py_builtin("dict")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の手前は辞書ではありません"]))], &Vec::new()));
        }
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": キー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' は辞書にありません", &py_fstr_value(&py_call(&py_load_global(&g_get("_evaluator_dict._suggestion"), "_suggestion"), &vec![cell_load(&v_key, "key"), cell_load(&v_target, "target")], &Vec::new()), 0, "")]))], &Vec::new()));
    }
    cell_store(&v_current, py_subscript(&cell_load(&v_current, "current"), &cell_load(&v_key, "key")));
} });
        if t90_code == 1 { break; }
    }
    signal_return(cell_load(&v_current, "current"));
} })
})), ("_zip_dict_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t91_bound = py_bind("_zip_dict_builtin", &["values", "line"], vec![], &[], vec![], args, kwargs);
let v_values = cell(t91_bound[0].clone());
let v_line = cell(t91_bound[1].clone());
let v_self = cell(self_value.clone());
let v_index = cell(v_unbound());
let v_items = cell(v_unbound());
let v_key = cell(v_unbound());
let v_keys = cell(v_unbound());
let v_result = cell(v_unbound());
let v_value = cell(v_unbound());
py_run_func({ let v_index = v_index.clone(); let v_items = v_items.clone(); let v_key = v_key.clone(); let v_keys = v_keys.clone(); let v_line = v_line.clone(); let v_result = v_result.clone(); let v_self = v_self.clone(); let v_value = v_value.clone(); let v_values = v_values.clone(); move || {
    cell_store(&v_keys, py_subscript(&cell_load(&v_values, "values"), &v_int(0)));
    cell_store(&v_items, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_list"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), v_str("zip_dict")], &Vec::new()));
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_keys, "keys"), py_builtin("list")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": zip_dict のキーは文字列のリストで書いてください"]))], &Vec::new()));
    }
    let t92_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_keys, "keys")], &py_kwargs(vec![(Some("start"), v_int(1))])));
    loop {
        let Some(t94_item) = py_iter_next(&t92_iter) else { break; };
        let t95_unpack = py_unpack(&t94_item, 2);
        cell_store(&v_index, t95_unpack[0].clone());
        cell_store(&v_key, t95_unpack[1].clone());
        let t96_code = py_run_loop_body({ let v_key = v_key.clone(); let v_line = v_line.clone(); let v_index = v_index.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_key, "key"), py_builtin("str")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": zip_dict のキーの ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 番目は文字列で書いてください"]))], &Vec::new()));
    }
} });
        if t96_code == 1 { break; }
    }
    if py_truthy(&v_bool((!py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_keys, "keys")], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new()))))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": zip_dict のキーと値は同じ長さで書いてください（", &py_fstr_value(&py_call(&py_builtin("len"), &vec![cell_load(&v_keys, "keys")], &Vec::new()), 0, ""), " 個と ", &py_fstr_value(&py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new()), 0, ""), " 個です）"]))], &Vec::new()));
    }
    cell_store(&v_result, py_dict_literal(vec![]));
    let t97_iter = py_iterate(&py_call(&py_builtin("zip"), &vec![cell_load(&v_keys, "keys"), cell_load(&v_items, "items")], &py_kwargs(vec![(Some("strict"), v_bool(true))])));
    loop {
        let Some(t99_item) = py_iter_next(&t97_iter) else { break; };
        let t100_unpack = py_unpack(&t99_item, 2);
        cell_store(&v_key, t100_unpack[0].clone());
        cell_store(&v_value, t100_unpack[1].clone());
        let t101_code = py_run_loop_body({ let v_key = v_key.clone(); let v_result = v_result.clone(); let v_line = v_line.clone(); let v_value = v_value.clone(); move || {
    if py_truthy(&v_bool(py_contains(&cell_load(&v_result, "result"), &cell_load(&v_key, "key")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": zip_dict のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' が重なっています"]))], &Vec::new()));
    }
    py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"), &cell_load(&v_value, "value"));
} });
        if t101_code == 1 { break; }
    }
    signal_return(cell_load(&v_result, "result"));
} })
})), ("_dict_expansion3_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t102_bound = py_bind("_dict_expansion3_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t102_bound[0].clone());
let v_values = cell(t102_bound[1].clone());
let v_line = cell(t102_bound[2].clone());
let v_self = cell(self_value.clone());
let v_counts = cell(v_unbound());
let v_factor = cell(v_unbound());
let v_numbers = cell(v_unbound());
let v_other = cell(v_unbound());
let v_prefix = cell(v_unbound());
let v_result = cell(v_unbound());
let v_separator = cell(v_unbound());
let v_target = cell(v_unbound());
let v_type_name = cell(v_unbound());
let v_value = cell(v_unbound());
py_run_func({ let v_counts = v_counts.clone(); let v_factor = v_factor.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_numbers = v_numbers.clone(); let v_other = v_other.clone(); let v_prefix = v_prefix.clone(); let v_result = v_result.clone(); let v_self = v_self.clone(); let v_separator = v_separator.clone(); let v_target = v_target.clone(); let v_type_name = v_type_name.clone(); let v_value = v_value.clone(); let v_values = v_values.clone(); move || {
    cell_store(&v_target, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_dict"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("sum_values"), v_str("average_values"), v_str("scale_values")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_numbers, py_call(&py_attr(&cell_load(&v_self, "self"), "_numeric_dict_values"), &vec![cell_load(&v_target, "target"), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("sum_values")))) {
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![py_call(&py_attr(&cell_load(&v_numbers, "numbers"), "values"), &Vec::new(), &Vec::new())], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("average_values")))) {
            if py_truthy(&v_bool(!py_truthy(&cell_load(&v_numbers, "numbers")))) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 空の辞書の平均は求められません"]))], &Vec::new()));
            }
            signal_return(py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![py_call(&py_attr(&cell_load(&v_numbers, "numbers"), "values"), &Vec::new(), &Vec::new())], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_numbers, "numbers")], &Vec::new())));
        }
        cell_store(&v_factor, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
        if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_load_global(&g_get("_evaluator_dict._is_number"), "_is_number"), &vec![cell_load(&v_factor, "factor")], &Vec::new()))), { let v_factor = v_factor.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_dict.math"), "math"), "isfinite"), &vec![cell_load(&v_factor, "factor")], &Vec::new()))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": scale_values の倍率は有限の数値で書いてください"]))], &Vec::new()));
        }
        signal_return({ let v_numbers = v_numbers.clone(); let v_factor = v_factor.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let result = v_dict();
    let t103_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_numbers, "numbers"), "items"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t104_item) = py_iter_next(&t103_iter) else { break; };
        let t105_unpack = py_unpack(&t104_item, 2);
        cell_store(&v_key, t105_unpack[0].clone());
        cell_store(&v_value, t105_unpack[1].clone());
        py_dict_set(&result, &cell_load(&v_key, "key"), &py_bin_op("*", &cell_load(&v_value, "value"), &cell_load(&v_factor, "factor")));
    }
    result
} });
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("min_entry"), v_str("max_entry")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_extreme_entry_builtin"), &vec![cell_load(&v_name, "name"), cell_load(&v_target, "target"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("type_counts")))) {
        cell_store(&v_counts, py_dict_literal(vec![]));
        let t106_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_target, "target"), "values"), &Vec::new(), &Vec::new()));
        loop {
            let Some(t108_item) = py_iter_next(&t106_iter) else { break; };
            cell_store(&v_value, t108_item);
            let t109_code = py_run_loop_body({ let v_type_name = v_type_name.clone(); let v_self = v_self.clone(); let v_value = v_value.clone(); let v_counts = v_counts.clone(); move || {
    cell_store(&v_type_name, py_call(&py_attr(&cell_load(&v_self, "self"), "_type_builtin"), &vec![v_str("type_of"), cell_load(&v_value, "value")], &Vec::new()));
    py_set_item(&cell_load(&v_counts, "counts"), &cell_load(&v_type_name, "type_name"), &py_bin_op("+", &py_call(&py_attr(&cell_load(&v_counts, "counts"), "get"), &vec![cell_load(&v_type_name, "type_name"), v_int(0)], &Vec::new()), &v_int(1)));
} });
            if t109_code == 1 { break; }
        }
        signal_return(cell_load(&v_counts, "counts"));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("common_keys"), v_str("diff_keys"), v_str("changed_keys"), v_str("deep_merge")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_other, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_dict"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("common_keys")))) {
            signal_return({ let v_target = v_target.clone(); let v_other = v_other.clone(); {
    let v_key = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t110_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t111_item) = py_iter_next(&t110_iter) else { break; };
        cell_store(&v_key, t111_item);
        if py_truthy(&v_bool(py_contains(&cell_load(&v_other, "other"), &cell_load(&v_key, "key")))) {
            items.push(cell_load(&v_key, "key"));
        }
    }
    v_list(items)
} });
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("diff_keys")))) {
            signal_return({ let v_target = v_target.clone(); let v_other = v_other.clone(); {
    let v_key = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t112_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t113_item) = py_iter_next(&t112_iter) else { break; };
        cell_store(&v_key, t113_item);
        if py_truthy(&v_bool((!py_contains(&cell_load(&v_other, "other"), &cell_load(&v_key, "key"))))) {
            items.push(cell_load(&v_key, "key"));
        }
    }
    v_list(items)
} });
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("changed_keys")))) {
            signal_return({ let v_target = v_target.clone(); let v_other = v_other.clone(); let v_self = v_self.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t114_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_target, "target"), "items"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t115_item) = py_iter_next(&t114_iter) else { break; };
        let t116_unpack = py_unpack(&t115_item, 2);
        cell_store(&v_key, t116_unpack[0].clone());
        cell_store(&v_value, t116_unpack[1].clone());
        if py_truthy(&py_and(&v_bool(py_contains(&cell_load(&v_other, "other"), &cell_load(&v_key, "key"))), { let v_self = v_self.clone(); let v_value = v_value.clone(); let v_other = v_other.clone(); let v_key = v_key.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_equal"), &vec![cell_load(&v_value, "value"), py_subscript(&cell_load(&v_other, "other"), &cell_load(&v_key, "key")), py_call(&py_builtin("set"), &Vec::new(), &Vec::new())], &Vec::new()))) })) {
            items.push(cell_load(&v_key, "key"));
        }
    }
    v_list(items)
} });
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_deep_merge_dicts"), &vec![cell_load(&v_target, "target"), cell_load(&v_other, "other")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("flatten_dict")))) {
        cell_store(&v_separator, py_cond(py_truthy(&v_bool(py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_values, "values")], &Vec::new()), &v_int(2)))), { let v_values = v_values.clone(); move || py_subscript(&cell_load(&v_values, "values"), &v_int(1)) }, move || v_str(".")));
        if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_separator, "separator"), py_builtin("str")], &Vec::new()))), { let v_separator = v_separator.clone(); move || v_bool(!py_truthy(&cell_load(&v_separator, "separator"))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": flatten_dict の区切りは空でない文字列で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_result, py_dict_literal(vec![]));
        let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_flatten_dict_into"), &vec![cell_load(&v_target, "target"), v_str(""), cell_load(&v_separator, "separator"), cell_load(&v_result, "result"), cell_load(&v_line, "line")], &Vec::new());
        signal_return(cell_load(&v_result, "result"));
    }
    cell_store(&v_prefix, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_prefix, "prefix"), py_builtin("str")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": prefix_keys の接頭辞は文字列で書いてください"]))], &Vec::new()));
    }
    signal_return({ let v_target = v_target.clone(); let v_prefix = v_prefix.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let result = v_dict();
    let t117_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_target, "target"), "items"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t118_item) = py_iter_next(&t117_iter) else { break; };
        let t119_unpack = py_unpack(&t118_item, 2);
        cell_store(&v_key, t119_unpack[0].clone());
        cell_store(&v_value, t119_unpack[1].clone());
        py_dict_set(&result, &py_bin_op("+", &cell_load(&v_prefix, "prefix"), &cell_load(&v_key, "key")), &cell_load(&v_value, "value"));
    }
    result
} });
} })
})), ("_dict_expansion4_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t120_bound = py_bind("_dict_expansion4_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t120_bound[0].clone());
let v_values = cell(t120_bound[1].clone());
let v_line = cell(t120_bound[2].clone());
let v_self = cell(self_value.clone());
let v_affix = cell(v_unbound());
let v_counts = cell(v_unbound());
let v_current = cell(v_unbound());
let v_key = cell(v_unbound());
let v_label = cell(v_unbound());
let v_middle = cell(v_unbound());
let v_new_key = cell(v_unbound());
let v_numbers = cell(v_unbound());
let v_ordered = cell(v_unbound());
let v_other = cell(v_unbound());
let v_path = cell(v_unbound());
let v_product = cell(v_unbound());
let v_result = cell(v_unbound());
let v_separator = cell(v_unbound());
let v_target = cell(v_unbound());
let v_value = cell(v_unbound());
py_run_func({ let v_affix = v_affix.clone(); let v_counts = v_counts.clone(); let v_current = v_current.clone(); let v_key = v_key.clone(); let v_label = v_label.clone(); let v_line = v_line.clone(); let v_middle = v_middle.clone(); let v_name = v_name.clone(); let v_new_key = v_new_key.clone(); let v_numbers = v_numbers.clone(); let v_ordered = v_ordered.clone(); let v_other = v_other.clone(); let v_path = v_path.clone(); let v_product = v_product.clone(); let v_result = v_result.clone(); let v_self = v_self.clone(); let v_separator = v_separator.clone(); let v_target = v_target.clone(); let v_value = v_value.clone(); let v_values = v_values.clone(); move || {
    cell_store(&v_target, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_dict"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("map_keys")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_map_keys_builtin"), &vec![cell_load(&v_target, "target"), py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("suffix_keys"), v_str("strip_key_prefix")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_affix, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
        cell_store(&v_label, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("suffix_keys")))), move || v_str("接尾辞"), move || v_str("接頭辞")));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_affix, "affix"), py_builtin("str")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の", &py_fstr_value(&cell_load(&v_label, "label"), 0, ""), "は文字列で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_result, py_dict_literal(vec![]));
        let t121_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_target, "target"), "items"), &Vec::new(), &Vec::new()));
        loop {
            let Some(t123_item) = py_iter_next(&t121_iter) else { break; };
            let t124_unpack = py_unpack(&t123_item, 2);
            cell_store(&v_key, t124_unpack[0].clone());
            cell_store(&v_value, t124_unpack[1].clone());
            let t125_code = py_run_loop_body({ let v_name = v_name.clone(); let v_new_key = v_new_key.clone(); let v_key = v_key.clone(); let v_affix = v_affix.clone(); let v_line = v_line.clone(); let v_result = v_result.clone(); let v_value = v_value.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("suffix_keys")))) {
        cell_store(&v_new_key, py_bin_op("+", &cell_load(&v_key, "key"), &cell_load(&v_affix, "affix")));
    } else {
        if py_truthy(&py_and(&cell_load(&v_affix, "affix"), { let v_key = v_key.clone(); let v_affix = v_affix.clone(); move || py_call(&py_attr(&cell_load(&v_key, "key"), "startswith"), &vec![cell_load(&v_affix, "affix")], &Vec::new()) })) {
            cell_store(&v_new_key, py_subscript(&cell_load(&v_key, "key"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_call(&py_builtin("len"), &vec![cell_load(&v_affix, "affix")], &Vec::new()), stop: v_none(), step: v_none() }))));
            if py_truthy(&v_bool(!py_truthy(&cell_load(&v_new_key, "new_key")))) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": strip_key_prefix のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' は接頭辞だけのキーです"]))], &Vec::new()));
            }
        } else {
            cell_store(&v_new_key, cell_load(&v_key, "key"));
        }
    }
    if py_truthy(&v_bool(py_contains(&cell_load(&v_result, "result"), &cell_load(&v_new_key, "new_key")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の新しいキー '", &py_fstr_value(&cell_load(&v_new_key, "new_key"), 0, ""), "' が重なっています"]))], &Vec::new()));
    }
    py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_new_key, "new_key"), &cell_load(&v_value, "value"));
} });
            if t125_code == 1 { break; }
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("unflatten_dict")))) {
        cell_store(&v_separator, py_cond(py_truthy(&v_bool(py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_values, "values")], &Vec::new()), &v_int(2)))), { let v_values = v_values.clone(); move || py_subscript(&cell_load(&v_values, "values"), &v_int(1)) }, move || v_str(".")));
        if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_separator, "separator"), py_builtin("str")], &Vec::new()))), { let v_separator = v_separator.clone(); move || v_bool(!py_truthy(&cell_load(&v_separator, "separator"))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": unflatten_dict の区切りは空でない文字列で書いてください"]))], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_unflatten_dict"), &vec![cell_load(&v_target, "target"), cell_load(&v_separator, "separator"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("value_counts")))) {
        cell_store(&v_counts, py_dict_literal(vec![]));
        let t126_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_target, "target"), "items"), &Vec::new(), &Vec::new()));
        loop {
            let Some(t128_item) = py_iter_next(&t126_iter) else { break; };
            let t129_unpack = py_unpack(&t128_item, 2);
            cell_store(&v_key, t129_unpack[0].clone());
            cell_store(&v_value, t129_unpack[1].clone());
            let t130_code = py_run_loop_body({ let v_value = v_value.clone(); let v_line = v_line.clone(); let v_key = v_key.clone(); let v_counts = v_counts.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("str")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": value_counts のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の値は文字列で書いてください"]))], &Vec::new()));
    }
    py_set_item(&cell_load(&v_counts, "counts"), &cell_load(&v_value, "value"), &py_bin_op("+", &py_call(&py_attr(&cell_load(&v_counts, "counts"), "get"), &vec![cell_load(&v_value, "value"), v_int(0)], &Vec::new()), &v_int(1)));
} });
            if t130_code == 1 { break; }
        }
        signal_return(cell_load(&v_counts, "counts"));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("median_values"), v_str("product_values")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_numbers, py_call(&py_attr(&cell_load(&v_self, "self"), "_numeric_dict_values"), &vec![cell_load(&v_target, "target"), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("product_values")))) {
            cell_store(&v_product, v_int(1));
            let t131_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_numbers, "numbers"), "values"), &Vec::new(), &Vec::new()));
            loop {
                let Some(t133_item) = py_iter_next(&t131_iter) else { break; };
                cell_store(&v_value, t133_item);
                let t134_code = py_run_loop_body({ let v_product = v_product.clone(); let v_value = v_value.clone(); move || {
    cell_store(&v_product, py_aug_assign("*", &cell_load(&v_product, "product"), &cell_load(&v_value, "value")));
} });
                if t134_code == 1 { break; }
            }
            if py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_product, "product"), py_builtin("float")], &Vec::new()), { let v_product = v_product.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_dict.math"), "math"), "isfinite"), &vec![cell_load(&v_product, "product")], &Vec::new()))) })) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": product_values の結果が大きすぎます"]))], &Vec::new()));
            }
            signal_return(cell_load(&v_product, "product"));
        }
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_numbers, "numbers")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 空の辞書の中央値は求められません"]))], &Vec::new()));
        }
        cell_store(&v_ordered, py_call(&py_builtin("sorted"), &vec![py_call(&py_attr(&cell_load(&v_numbers, "numbers"), "values"), &Vec::new(), &Vec::new())], &Vec::new()));
        cell_store(&v_middle, py_bin_op("//", &py_call(&py_builtin("len"), &vec![cell_load(&v_ordered, "ordered")], &Vec::new()), &v_int(2)));
        if py_truthy(&py_bin_op("%", &py_call(&py_builtin("len"), &vec![cell_load(&v_ordered, "ordered")], &Vec::new()), &v_int(2))) {
            signal_return(py_subscript(&cell_load(&v_ordered, "ordered"), &cell_load(&v_middle, "middle")));
        }
        signal_return(py_bin_op("/", &py_bin_op("+", &py_subscript(&cell_load(&v_ordered, "ordered"), &py_bin_op("-", &cell_load(&v_middle, "middle"), &v_int(1))), &py_subscript(&cell_load(&v_ordered, "ordered"), &cell_load(&v_middle, "middle"))), &v_int(2)));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("top_entries"), v_str("bottom_entries")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_ranked_entries_builtin"), &vec![cell_load(&v_name, "name"), cell_load(&v_target, "target"), py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("has_path"), v_str("set_path"), v_str("remove_path")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_path, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_path_keys"), &vec![cell_load(&v_name, "name"), py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("has_path")))) {
            cell_store(&v_current, cell_load(&v_target, "target"));
            let t135_iter = py_iterate(&cell_load(&v_path, "path"));
            loop {
                let Some(t137_item) = py_iter_next(&t135_iter) else { break; };
                cell_store(&v_key, t137_item);
                let t138_code = py_run_loop_body({ let v_current = v_current.clone(); let v_key = v_key.clone(); move || {
    if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_current, "current"), py_builtin("dict")], &Vec::new()))), { let v_key = v_key.clone(); let v_current = v_current.clone(); move || v_bool((!py_contains(&cell_load(&v_current, "current"), &cell_load(&v_key, "key")))) })) {
        signal_return(v_bool(false));
    }
    cell_store(&v_current, py_subscript(&cell_load(&v_current, "current"), &cell_load(&v_key, "key")));
} });
                if t138_code == 1 { break; }
            }
            signal_return(v_bool(true));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("set_path")))) {
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_set_path_dict"), &vec![cell_load(&v_target, "target"), cell_load(&v_path, "path"), py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line")], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_remove_path_dict"), &vec![cell_load(&v_target, "target"), cell_load(&v_path, "path"), cell_load(&v_line, "line")], &Vec::new()));
    }
    cell_store(&v_other, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_dict"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    signal_return(py_dict_literal(vec![(Some(v_str("added")), { let v_other = v_other.clone(); let v_target = v_target.clone(); {
    let v_key = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t139_iter = py_iterate(&cell_load(&v_other, "other"));
    loop {
        let Some(t140_item) = py_iter_next(&t139_iter) else { break; };
        cell_store(&v_key, t140_item);
        if py_truthy(&v_bool((!py_contains(&cell_load(&v_target, "target"), &cell_load(&v_key, "key"))))) {
            items.push(cell_load(&v_key, "key"));
        }
    }
    v_list(items)
} }), (Some(v_str("removed")), { let v_target = v_target.clone(); let v_other = v_other.clone(); {
    let v_key = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t141_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t142_item) = py_iter_next(&t141_iter) else { break; };
        cell_store(&v_key, t142_item);
        if py_truthy(&v_bool((!py_contains(&cell_load(&v_other, "other"), &cell_load(&v_key, "key"))))) {
            items.push(cell_load(&v_key, "key"));
        }
    }
    v_list(items)
} }), (Some(v_str("changed")), { let v_target = v_target.clone(); let v_other = v_other.clone(); let v_self = v_self.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t143_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_target, "target"), "items"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t144_item) = py_iter_next(&t143_iter) else { break; };
        let t145_unpack = py_unpack(&t144_item, 2);
        cell_store(&v_key, t145_unpack[0].clone());
        cell_store(&v_value, t145_unpack[1].clone());
        if py_truthy(&py_and(&v_bool(py_contains(&cell_load(&v_other, "other"), &cell_load(&v_key, "key"))), { let v_self = v_self.clone(); let v_value = v_value.clone(); let v_other = v_other.clone(); let v_key = v_key.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_equal"), &vec![cell_load(&v_value, "value"), py_subscript(&cell_load(&v_other, "other"), &cell_load(&v_key, "key")), py_call(&py_builtin("set"), &Vec::new(), &Vec::new())], &Vec::new()))) })) {
            items.push(cell_load(&v_key, "key"));
        }
    }
    v_list(items)
} })]));
} })
})), ("_dict_expansion5_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t146_bound = py_bind("_dict_expansion5_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t146_bound[0].clone());
let v_values = cell(t146_bound[1].clone());
let v_line = cell(t146_bound[2].clone());
let v_self = cell(self_value.clone());
let v_affix = cell(v_unbound());
let v_count = cell(v_unbound());
let v_grouped = cell(v_unbound());
let v_items = cell(v_unbound());
let v_key = cell(v_unbound());
let v_label = cell(v_unbound());
let v_labels = cell(v_unbound());
let v_left = cell(v_unbound());
let v_mean = cell(v_unbound());
let v_new_key = cell(v_unbound());
let v_numbers = cell(v_unbound());
let v_other = cell(v_unbound());
let v_result = cell(v_unbound());
let v_right = cell(v_unbound());
let v_target = cell(v_unbound());
let v_total = cell(v_unbound());
let v_value = cell(v_unbound());
let v_variance = cell(v_unbound());
let v_width = cell(v_unbound());
py_run_func({ let v_affix = v_affix.clone(); let v_count = v_count.clone(); let v_grouped = v_grouped.clone(); let v_items = v_items.clone(); let v_key = v_key.clone(); let v_label = v_label.clone(); let v_labels = v_labels.clone(); let v_left = v_left.clone(); let v_line = v_line.clone(); let v_mean = v_mean.clone(); let v_name = v_name.clone(); let v_new_key = v_new_key.clone(); let v_numbers = v_numbers.clone(); let v_other = v_other.clone(); let v_result = v_result.clone(); let v_right = v_right.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_total = v_total.clone(); let v_value = v_value.clone(); let v_values = v_values.clone(); let v_variance = v_variance.clone(); let v_width = v_width.clone(); move || {
    cell_store(&v_target, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_dict"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("reverse_dict")))) {
        signal_return(py_call(&py_builtin("dict"), &vec![py_call(&py_builtin("reversed"), &vec![py_call(&py_builtin("list"), &vec![py_call(&py_attr(&cell_load(&v_target, "target"), "items"), &Vec::new(), &Vec::new())], &Vec::new())], &Vec::new())], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("take_entries"), v_str("drop_entries")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_count, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("個数")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の個数は 0 以上で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_items, py_call(&py_builtin("list"), &vec![py_call(&py_attr(&cell_load(&v_target, "target"), "items"), &Vec::new(), &Vec::new())], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("take_entries")))) {
            signal_return(py_call(&py_builtin("dict"), &vec![py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_count, "count"), step: v_none() })))], &Vec::new()));
        }
        signal_return(py_call(&py_builtin("dict"), &vec![py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_count, "count"), stop: v_none(), step: v_none() })))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("filter_key_prefix"), v_str("filter_key_suffix"), v_str("strip_key_suffix")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_affix, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
        cell_store(&v_label, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("filter_key_prefix")))), move || v_str("接頭辞"), move || v_str("接尾辞")));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_affix, "affix"), py_builtin("str")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の", &py_fstr_value(&cell_load(&v_label, "label"), 0, ""), "は文字列で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_result, py_dict_literal(vec![]));
        let t147_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_target, "target"), "items"), &Vec::new(), &Vec::new()));
        loop {
            let Some(t149_item) = py_iter_next(&t147_iter) else { break; };
            let t150_unpack = py_unpack(&t149_item, 2);
            cell_store(&v_key, t150_unpack[0].clone());
            cell_store(&v_value, t150_unpack[1].clone());
            let t151_code = py_run_loop_body({ let v_name = v_name.clone(); let v_key = v_key.clone(); let v_affix = v_affix.clone(); let v_result = v_result.clone(); let v_value = v_value.clone(); let v_new_key = v_new_key.clone(); let v_line = v_line.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("filter_key_prefix")))) {
        if py_truthy(&py_call(&py_attr(&cell_load(&v_key, "key"), "startswith"), &vec![cell_load(&v_affix, "affix")], &Vec::new())) {
            py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"), &cell_load(&v_value, "value"));
        }
    } else {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("filter_key_suffix")))) {
            if py_truthy(&py_call(&py_attr(&cell_load(&v_key, "key"), "endswith"), &vec![cell_load(&v_affix, "affix")], &Vec::new())) {
                py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"), &cell_load(&v_value, "value"));
            }
        } else {
            if py_truthy(&py_and(&cell_load(&v_affix, "affix"), { let v_key = v_key.clone(); let v_affix = v_affix.clone(); move || py_call(&py_attr(&cell_load(&v_key, "key"), "endswith"), &vec![cell_load(&v_affix, "affix")], &Vec::new()) })) {
                cell_store(&v_new_key, py_subscript(&cell_load(&v_key, "key"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_unary("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_affix, "affix")], &Vec::new())), step: v_none() }))));
                if py_truthy(&v_bool(!py_truthy(&cell_load(&v_new_key, "new_key")))) {
                    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": strip_key_suffix のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' は接尾辞だけのキーです"]))], &Vec::new()));
                }
            } else {
                cell_store(&v_new_key, cell_load(&v_key, "key"));
            }
            if py_truthy(&v_bool(py_contains(&cell_load(&v_result, "result"), &cell_load(&v_new_key, "new_key")))) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": strip_key_suffix の新しいキー '", &py_fstr_value(&cell_load(&v_new_key, "new_key"), 0, ""), "' が重なっています"]))], &Vec::new()));
            }
            py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_new_key, "new_key"), &cell_load(&v_value, "value"));
        }
    }
} });
            if t151_code == 1 { break; }
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("keys_by_value")))) {
        cell_store(&v_grouped, py_dict_literal(vec![]));
        let t152_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_target, "target"), "items"), &Vec::new(), &Vec::new()));
        loop {
            let Some(t154_item) = py_iter_next(&t152_iter) else { break; };
            let t155_unpack = py_unpack(&t154_item, 2);
            cell_store(&v_key, t155_unpack[0].clone());
            cell_store(&v_value, t155_unpack[1].clone());
            let t156_code = py_run_loop_body({ let v_value = v_value.clone(); let v_line = v_line.clone(); let v_key = v_key.clone(); let v_grouped = v_grouped.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("str")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": keys_by_value のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の値は文字列で書いてください"]))], &Vec::new()));
    }
    let _ = py_call(&py_attr(&py_call(&py_attr(&cell_load(&v_grouped, "grouped"), "setdefault"), &vec![cell_load(&v_value, "value"), v_list(vec![])], &Vec::new()), "append"), &vec![cell_load(&v_key, "key")], &Vec::new());
} });
            if t156_code == 1 { break; }
        }
        signal_return(cell_load(&v_grouped, "grouped"));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("add_dicts"), v_str("subtract_dicts")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_left, py_call(&py_attr(&cell_load(&v_self, "self"), "_numeric_dict_values"), &vec![cell_load(&v_target, "target"), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_other, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_dict"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_right, py_call(&py_attr(&cell_load(&v_self, "self"), "_numeric_dict_values"), &vec![cell_load(&v_other, "other"), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_result, py_dict_literal(vec![]));
        let t157_iter = py_iterate(&v_list(py_arg_list(vec![ArgPart::Star(cell_load(&v_left, "left")), ArgPart::Star({ let v_right = v_right.clone(); let v_left = v_left.clone(); {
    let v_k = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_right, "right")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t159_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_k = v_k.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t159_pull = t159_pull.clone(); let v_right = v_right.clone(); let v_left = v_left.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t160_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t160_item) = t160_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_k, t160_item);
                if !(py_truthy(&v_bool((!py_contains(&cell_load(&v_left, "left"), &cell_load(&v_k, "k")))))) { continue; }
                return Some(cell_load(&v_k, "k"));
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
} })])));
        loop {
            let Some(t161_item) = py_iter_next(&t157_iter) else { break; };
            cell_store(&v_key, t161_item);
            let t162_code = py_run_loop_body({ let v_name = v_name.clone(); let v_total = v_total.clone(); let v_left = v_left.clone(); let v_key = v_key.clone(); let v_right = v_right.clone(); let v_line = v_line.clone(); let v_result = v_result.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("add_dicts")))) {
        cell_store(&v_total, py_bin_op("+", &py_call(&py_attr(&cell_load(&v_left, "left"), "get"), &vec![cell_load(&v_key, "key"), v_int(0)], &Vec::new()), &py_call(&py_attr(&cell_load(&v_right, "right"), "get"), &vec![cell_load(&v_key, "key"), v_int(0)], &Vec::new())));
    } else {
        cell_store(&v_total, py_bin_op("-", &py_call(&py_attr(&cell_load(&v_left, "left"), "get"), &vec![cell_load(&v_key, "key"), v_int(0)], &Vec::new()), &py_call(&py_attr(&cell_load(&v_right, "right"), "get"), &vec![cell_load(&v_key, "key"), v_int(0)], &Vec::new())));
    }
    if py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_total, "total"), py_builtin("float")], &Vec::new()), { let v_total = v_total.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_dict.math"), "math"), "isfinite"), &vec![cell_load(&v_total, "total")], &Vec::new()))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の結果が大きすぎます"]))], &Vec::new()));
    }
    py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"), &cell_load(&v_total, "total"));
} });
            if t162_code == 1 { break; }
        }
        signal_return(cell_load(&v_result, "result"));
    }
    cell_store(&v_numbers, py_call(&py_attr(&cell_load(&v_self, "self"), "_numeric_dict_values"), &vec![cell_load(&v_target, "target"), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("normalize_values")))) {
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_numbers, "numbers")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 空の辞書は割合に直せません"]))], &Vec::new()));
        }
        let t163_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_numbers, "numbers"), "items"), &Vec::new(), &Vec::new()));
        loop {
            let Some(t165_item) = py_iter_next(&t163_iter) else { break; };
            let t166_unpack = py_unpack(&t165_item, 2);
            cell_store(&v_key, t166_unpack[0].clone());
            cell_store(&v_value, t166_unpack[1].clone());
            let t167_code = py_run_loop_body({ let v_value = v_value.clone(); let v_line = v_line.clone(); let v_key = v_key.clone(); move || {
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": normalize_values のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の値は 0 以上で書いてください"]))], &Vec::new()));
    }
} });
            if t167_code == 1 { break; }
        }
        cell_store(&v_total, py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![py_call(&py_attr(&cell_load(&v_numbers, "numbers"), "values"), &Vec::new(), &Vec::new())], &Vec::new()));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_dict.math"), "math"), "isfinite"), &vec![cell_load(&v_total, "total")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": normalize_values の合計が大きすぎます"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_total, "total"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 合計が 0 の辞書は割合に直せません"]))], &Vec::new()));
        }
        signal_return({ let v_numbers = v_numbers.clone(); let v_total = v_total.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let result = v_dict();
    let t168_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_numbers, "numbers"), "items"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t169_item) = py_iter_next(&t168_iter) else { break; };
        let t170_unpack = py_unpack(&t169_item, 2);
        cell_store(&v_key, t170_unpack[0].clone());
        cell_store(&v_value, t170_unpack[1].clone());
        py_dict_set(&result, &cell_load(&v_key, "key"), &py_bin_op("/", &cell_load(&v_value, "value"), &cell_load(&v_total, "total")));
    }
    result
} });
    }
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_numbers, "numbers")))) {
        cell_store(&v_labels, py_dict_literal(vec![(Some(v_str("range_values")), v_str("値の幅")), (Some(v_str("variance_values")), v_str("分散")), (Some(v_str("stddev_values")), v_str("標準偏差"))]));
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 空の辞書の", &py_fstr_value(&py_subscript(&cell_load(&v_labels, "labels"), &cell_load(&v_name, "name")), 0, ""), "は求められません"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("range_values")))) {
        cell_store(&v_width, py_bin_op("-", &py_call(&py_builtin("max"), &vec![py_call(&py_attr(&cell_load(&v_numbers, "numbers"), "values"), &Vec::new(), &Vec::new())], &Vec::new()), &py_call(&py_builtin("min"), &vec![py_call(&py_attr(&cell_load(&v_numbers, "numbers"), "values"), &Vec::new(), &Vec::new())], &Vec::new())));
        if py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_width, "width"), py_builtin("float")], &Vec::new()), { let v_width = v_width.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_dict.math"), "math"), "isfinite"), &vec![cell_load(&v_width, "width")], &Vec::new()))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": range_values の結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_width, "width"));
    }
    cell_store(&v_mean, py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![py_call(&py_attr(&cell_load(&v_numbers, "numbers"), "values"), &Vec::new(), &Vec::new())], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_numbers, "numbers")], &Vec::new())));
    cell_store(&v_variance, py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_numbers = v_numbers.clone(); let v_mean = v_mean.clone(); {
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_attr(&cell_load(&v_numbers, "numbers"), "values"), &Vec::new(), &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t171_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t171_pull = t171_pull.clone(); let v_numbers = v_numbers.clone(); let v_mean = v_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t172_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t172_item) = t172_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_value, t172_item);
                return Some(py_bin_op("**", &py_bin_op("-", &cell_load(&v_value, "value"), &cell_load(&v_mean, "mean")), &v_int(2)));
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
} }], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_numbers, "numbers")], &Vec::new())));
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_dict.math"), "math"), "isfinite"), &vec![cell_load(&v_variance, "variance")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("variance_values")))) {
        signal_return(cell_load(&v_variance, "variance"));
    }
    signal_return(py_call(&py_attr(&py_load_global(&g_get("_evaluator_dict.math"), "math"), "sqrt"), &vec![cell_load(&v_variance, "variance")], &Vec::new()));
} })
})), ("_dict_expansion6_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t173_bound = py_bind("_dict_expansion6_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t173_bound[0].clone());
let v_values = cell(t173_bound[1].clone());
let v_line = cell(t173_bound[2].clone());
let v_self = cell(self_value.clone());
let v_bound = cell(v_unbound());
let v_count = cell(v_unbound());
let v_digits = cell(v_unbound());
let v_index = cell(v_unbound());
let v_items = cell(v_unbound());
let v_key = cell(v_unbound());
let v_keys = cell(v_unbound());
let v_label = cell(v_unbound());
let v_left = cell(v_unbound());
let v_lower = cell(v_unbound());
let v_numbers = cell(v_unbound());
let v_other = cell(v_unbound());
let v_part = cell(v_unbound());
let v_result = cell(v_unbound());
let v_result_values = cell(v_unbound());
let v_right = cell(v_unbound());
let v_target = cell(v_unbound());
let v_total = cell(v_unbound());
let v_upper = cell(v_unbound());
let v_value = cell(v_unbound());
py_run_func({ let v_bound = v_bound.clone(); let v_count = v_count.clone(); let v_digits = v_digits.clone(); let v_index = v_index.clone(); let v_items = v_items.clone(); let v_key = v_key.clone(); let v_keys = v_keys.clone(); let v_label = v_label.clone(); let v_left = v_left.clone(); let v_line = v_line.clone(); let v_lower = v_lower.clone(); let v_name = v_name.clone(); let v_numbers = v_numbers.clone(); let v_other = v_other.clone(); let v_part = v_part.clone(); let v_result = v_result.clone(); let v_result_values = v_result_values.clone(); let v_right = v_right.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_total = v_total.clone(); let v_upper = v_upper.clone(); let v_value = v_value.clone(); let v_values = v_values.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("dict_from_keys")))) {
        cell_store(&v_keys, py_subscript(&cell_load(&v_values, "values"), &v_int(0)));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_keys, "keys"), py_builtin("list")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": dict_from_keys のキーは文字列のリストで書いてください"]))], &Vec::new()));
        }
        cell_store(&v_result, py_dict_literal(vec![]));
        let t174_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_keys, "keys")], &py_kwargs(vec![(Some("start"), v_int(1))])));
        loop {
            let Some(t176_item) = py_iter_next(&t174_iter) else { break; };
            let t177_unpack = py_unpack(&t176_item, 2);
            cell_store(&v_index, t177_unpack[0].clone());
            cell_store(&v_key, t177_unpack[1].clone());
            let t178_code = py_run_loop_body({ let v_key = v_key.clone(); let v_line = v_line.clone(); let v_index = v_index.clone(); let v_result = v_result.clone(); let v_values = v_values.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_key, "key"), py_builtin("str")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": dict_from_keys のキーの ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 番目は文字列で書いてください"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&cell_load(&v_result, "result"), &cell_load(&v_key, "key")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": dict_from_keys のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' が重なっています"]))], &Vec::new()));
    }
    py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"), &py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
} });
            if t178_code == 1 { break; }
        }
        signal_return(cell_load(&v_result, "result"));
    }
    cell_store(&v_target, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_dict"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("take_last_entries"), v_str("drop_last_entries")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_count, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("個数")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の個数は 0 以上で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_items, py_call(&py_builtin("list"), &vec![py_call(&py_attr(&cell_load(&v_target, "target"), "items"), &Vec::new(), &Vec::new())], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("take_last_entries")))) {
            signal_return(py_call(&py_builtin("dict"), &vec![py_cond(py_truthy(&cell_load(&v_count, "count")), { let v_items = v_items.clone(); let v_count = v_count.clone(); move || py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_unary("-", &cell_load(&v_count, "count")), stop: v_none(), step: v_none() }))) }, move || v_list(vec![]))], &Vec::new()));
        }
        signal_return(py_call(&py_builtin("dict"), &vec![py_cond(py_truthy(&cell_load(&v_count, "count")), { let v_items = v_items.clone(); let v_count = v_count.clone(); move || py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_unary("-", &cell_load(&v_count, "count")), step: v_none() }))) }, { let v_items = v_items.clone(); move || cell_load(&v_items, "items") })], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_entry"), v_str("last_entry"), v_str("entry_at")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_target, "target")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 空の辞書の", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), "は取り出せません"]))], &Vec::new()));
        }
        cell_store(&v_items, py_call(&py_builtin("list"), &vec![py_call(&py_attr(&cell_load(&v_target, "target"), "items"), &Vec::new(), &Vec::new())], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("entry_at")))) {
            cell_store(&v_index, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("位置")], &Vec::new()));
            if py_truthy(&v_bool(!py_truthy(&{
    let t179_cmp = v_int(0);
    let mut t180_cmp_result = true;
    let t181_cmp = if t180_cmp_result { cell_load(&v_index, "index") } else { v_none() };
    if t180_cmp_result && !py_compare_op("<=", &t179_cmp, &t181_cmp) { t180_cmp_result = false; }
    let t182_cmp = if t180_cmp_result { py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new()) } else { v_none() };
    if t180_cmp_result && !py_compare_op("<", &t181_cmp, &t182_cmp) { t180_cmp_result = false; }
    v_bool(t180_cmp_result)
}))) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": entry_at の位置は 0 から ", &py_fstr_value(&py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new()), &v_int(1)), 0, ""), " までで書いてください"]))], &Vec::new()));
            }
            let t183_unpack = py_unpack(&py_subscript(&cell_load(&v_items, "items"), &cell_load(&v_index, "index")), 2);
            cell_store(&v_key, t183_unpack[0].clone());
            cell_store(&v_value, t183_unpack[1].clone());
        } else {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("first_entry")))) {
                let t184_unpack = py_unpack(&py_subscript(&cell_load(&v_items, "items"), &v_int(0)), 2);
                cell_store(&v_key, t184_unpack[0].clone());
                cell_store(&v_value, t184_unpack[1].clone());
            } else {
                let t185_unpack = py_unpack(&py_subscript(&cell_load(&v_items, "items"), &py_unary("-", &v_int(1))), 2);
                cell_store(&v_key, t185_unpack[0].clone());
                cell_store(&v_value, t185_unpack[1].clone());
            }
        }
        signal_return(py_dict_literal(vec![(Some(v_str("key")), cell_load(&v_key, "key")), (Some(v_str("value")), cell_load(&v_value, "value"))]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("filter_key_contains")))) {
        cell_store(&v_part, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_part, "part"), py_builtin("str")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": filter_key_contains の部分は文字列で書いてください"]))], &Vec::new()));
        }
        signal_return({ let v_target = v_target.clone(); let v_part = v_part.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let result = v_dict();
    let t186_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_target, "target"), "items"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t187_item) = py_iter_next(&t186_iter) else { break; };
        let t188_unpack = py_unpack(&t187_item, 2);
        cell_store(&v_key, t188_unpack[0].clone());
        cell_store(&v_value, t188_unpack[1].clone());
        if py_truthy(&v_bool(py_contains(&cell_load(&v_key, "key"), &cell_load(&v_part, "part")))) {
            py_dict_set(&result, &cell_load(&v_key, "key"), &cell_load(&v_value, "value"));
        }
    }
    result
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("distinct_values")))) {
        cell_store(&v_result_values, v_list(vec![]));
        let t189_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_target, "target"), "values"), &Vec::new(), &Vec::new()));
        loop {
            let Some(t191_item) = py_iter_next(&t189_iter) else { break; };
            cell_store(&v_value, t191_item);
            let t192_code = py_run_loop_body({ let v_result_values = v_result_values.clone(); let v_self = v_self.clone(); let v_value = v_value.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("any"), &vec![{ let v_result_values = v_result_values.clone(); let v_self = v_self.clone(); let v_value = v_value.clone(); {
    let v_kept = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_result_values, "result_values")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t193_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_kept = v_kept.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t193_pull = t193_pull.clone(); let v_result_values = v_result_values.clone(); let v_self = v_self.clone(); let v_value = v_value.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t194_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t194_item) = t194_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_kept, t194_item);
                return Some(py_call(&py_attr(&cell_load(&v_self, "self"), "_equal"), &vec![cell_load(&v_value, "value"), cell_load(&v_kept, "kept"), py_call(&py_builtin("set"), &Vec::new(), &Vec::new())], &Vec::new()));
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
} }], &Vec::new())))) {
        let _ = py_call(&py_attr(&cell_load(&v_result_values, "result_values"), "append"), &vec![cell_load(&v_value, "value")], &Vec::new());
    }
} });
            if t192_code == 1 { break; }
        }
        signal_return(cell_load(&v_result_values, "result_values"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("multiply_dicts")))) {
        cell_store(&v_left, py_call(&py_attr(&cell_load(&v_self, "self"), "_numeric_dict_values"), &vec![cell_load(&v_target, "target"), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_other, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_dict"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_right, py_call(&py_attr(&cell_load(&v_self, "self"), "_numeric_dict_values"), &vec![cell_load(&v_other, "other"), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_result, py_dict_literal(vec![]));
        let t195_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_left, "left"), "items"), &Vec::new(), &Vec::new()));
        loop {
            let Some(t197_item) = py_iter_next(&t195_iter) else { break; };
            let t198_unpack = py_unpack(&t197_item, 2);
            cell_store(&v_key, t198_unpack[0].clone());
            cell_store(&v_value, t198_unpack[1].clone());
            let t199_code = py_run_loop_body({ let v_key = v_key.clone(); let v_right = v_right.clone(); let v_total = v_total.clone(); let v_value = v_value.clone(); let v_line = v_line.clone(); let v_result = v_result.clone(); move || {
    if py_truthy(&v_bool((!py_contains(&cell_load(&v_right, "right"), &cell_load(&v_key, "key"))))) {
        signal_continue();
    }
    cell_store(&v_total, py_bin_op("*", &cell_load(&v_value, "value"), &py_subscript(&cell_load(&v_right, "right"), &cell_load(&v_key, "key"))));
    if py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_total, "total"), py_builtin("float")], &Vec::new()), { let v_total = v_total.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_dict.math"), "math"), "isfinite"), &vec![cell_load(&v_total, "total")], &Vec::new()))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": multiply_dicts のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の結果が大きすぎます"]))], &Vec::new()));
    }
    py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"), &cell_load(&v_total, "total"));
} });
            if t199_code == 1 { break; }
        }
        signal_return(cell_load(&v_result, "result"));
    }
    cell_store(&v_numbers, py_call(&py_attr(&cell_load(&v_self, "self"), "_numeric_dict_values"), &vec![cell_load(&v_target, "target"), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("clamp_values")))) {
        cell_store(&v_lower, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
        cell_store(&v_upper, py_subscript(&cell_load(&v_values, "values"), &v_int(2)));
        let t200_iter = py_iterate(&v_tuple(vec![v_tuple(vec![v_str("下限"), cell_load(&v_lower, "lower")]), v_tuple(vec![v_str("上限"), cell_load(&v_upper, "upper")])]));
        loop {
            let Some(t202_item) = py_iter_next(&t200_iter) else { break; };
            let t203_unpack = py_unpack(&t202_item, 2);
            cell_store(&v_label, t203_unpack[0].clone());
            cell_store(&v_bound, t203_unpack[1].clone());
            let t204_code = py_run_loop_body({ let v_bound = v_bound.clone(); let v_line = v_line.clone(); let v_label = v_label.clone(); move || {
    if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_load_global(&g_get("_evaluator_dict._is_number"), "_is_number"), &vec![cell_load(&v_bound, "bound")], &Vec::new()))), { let v_bound = v_bound.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_dict.math"), "math"), "isfinite"), &vec![cell_load(&v_bound, "bound")], &Vec::new()))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": clamp_values の", &py_fstr_value(&cell_load(&v_label, "label"), 0, ""), "は有限の数値で書いてください"]))], &Vec::new()));
    }
} });
            if t204_code == 1 { break; }
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_lower, "lower"), &cell_load(&v_upper, "upper")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": clamp_values の下限は上限以下で書いてください"]))], &Vec::new()));
        }
        signal_return({ let v_numbers = v_numbers.clone(); let v_lower = v_lower.clone(); let v_upper = v_upper.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let result = v_dict();
    let t205_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_numbers, "numbers"), "items"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t206_item) = py_iter_next(&t205_iter) else { break; };
        let t207_unpack = py_unpack(&t206_item, 2);
        cell_store(&v_key, t207_unpack[0].clone());
        cell_store(&v_value, t207_unpack[1].clone());
        py_dict_set(&result, &cell_load(&v_key, "key"), &py_call(&py_builtin("min"), &vec![py_call(&py_builtin("max"), &vec![cell_load(&v_value, "value"), cell_load(&v_lower, "lower")], &Vec::new()), cell_load(&v_upper, "upper")], &Vec::new()));
    }
    result
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("round_values")))) {
        cell_store(&v_digits, py_cond(py_truthy(&v_bool(py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_values, "values")], &Vec::new()), &v_int(2)))), { let v_self = v_self.clone(); let v_values = v_values.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); move || py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("桁数")], &Vec::new()) }, move || v_int(0)));
        if py_truthy(&v_bool(!py_truthy(&{
    let t208_cmp = py_unary("-", &v_int(100));
    let mut t209_cmp_result = true;
    let t210_cmp = if t209_cmp_result { cell_load(&v_digits, "digits") } else { v_none() };
    if t209_cmp_result && !py_compare_op("<=", &t208_cmp, &t210_cmp) { t209_cmp_result = false; }
    let t211_cmp = if t209_cmp_result { v_int(100) } else { v_none() };
    if t209_cmp_result && !py_compare_op("<=", &t210_cmp, &t211_cmp) { t209_cmp_result = false; }
    v_bool(t209_cmp_result)
}))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": round_values の桁数は -100 から 100 までで書いてください"]))], &Vec::new()));
        }
        signal_return({ let v_numbers = v_numbers.clone(); let v_self = v_self.clone(); let v_digits = v_digits.clone(); let v_line = v_line.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let result = v_dict();
    let t212_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_numbers, "numbers"), "items"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t213_item) = py_iter_next(&t212_iter) else { break; };
        let t214_unpack = py_unpack(&t213_item, 2);
        cell_store(&v_key, t214_unpack[0].clone());
        cell_store(&v_value, t214_unpack[1].clone());
        py_dict_set(&result, &cell_load(&v_key, "key"), &py_call(&py_attr(&cell_load(&v_self, "self"), "_round_dict_value"), &vec![cell_load(&v_value, "value"), cell_load(&v_digits, "digits"), cell_load(&v_line, "line")], &Vec::new()));
    }
    result
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("cumulative_values")))) {
        cell_store(&v_result, py_dict_literal(vec![]));
        cell_store(&v_total, v_int(0));
        let t215_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_numbers, "numbers"), "items"), &Vec::new(), &Vec::new()));
        loop {
            let Some(t217_item) = py_iter_next(&t215_iter) else { break; };
            let t218_unpack = py_unpack(&t217_item, 2);
            cell_store(&v_key, t218_unpack[0].clone());
            cell_store(&v_value, t218_unpack[1].clone());
            let t219_code = py_run_loop_body({ let v_total = v_total.clone(); let v_value = v_value.clone(); let v_line = v_line.clone(); let v_key = v_key.clone(); let v_result = v_result.clone(); move || {
    cell_store(&v_total, py_aug_assign("+", &cell_load(&v_total, "total"), &cell_load(&v_value, "value")));
    if py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_total, "total"), py_builtin("float")], &Vec::new()), { let v_total = v_total.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_dict.math"), "math"), "isfinite"), &vec![cell_load(&v_total, "total")], &Vec::new()))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": cumulative_values のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の結果が大きすぎます"]))], &Vec::new()));
    }
    py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"), &cell_load(&v_total, "total"));
} });
            if t219_code == 1 { break; }
        }
        signal_return(cell_load(&v_result, "result"));
    }
    signal_return({ let v_numbers = v_numbers.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let result = v_dict();
    let t220_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_numbers, "numbers"), "items"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t221_item) = py_iter_next(&t220_iter) else { break; };
        let t222_unpack = py_unpack(&t221_item, 2);
        cell_store(&v_key, t222_unpack[0].clone());
        cell_store(&v_value, t222_unpack[1].clone());
        py_dict_set(&result, &cell_load(&v_key, "key"), &py_bin_op("+", &v_int(1), &py_call(&py_builtin("sum"), &vec![{ let v_numbers = v_numbers.clone(); let v_value = v_value.clone(); {
    let v_other = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_attr(&cell_load(&v_numbers, "numbers"), "values"), &Vec::new(), &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t223_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_other = v_other.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t223_pull = t223_pull.clone(); let v_numbers = v_numbers.clone(); let v_value = v_value.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t224_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t224_item) = t224_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_other, t224_item);
                if !(py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_other, "other"), &cell_load(&v_value, "value"))))) { continue; }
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
} }], &Vec::new())));
    }
    result
} });
} })
})), ("_dict_expansion7_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t225_bound = py_bind("_dict_expansion7_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t225_bound[0].clone());
let v_values = cell(t225_bound[1].clone());
let v_line = cell(t225_bound[2].clone());
let v_self = cell(self_value.clone());
let v_count = cell(v_unbound());
let v_descending = cell(v_unbound());
let v_items = cell(v_unbound());
let v_key = cell(v_unbound());
let v_keys = cell(v_unbound());
let v_left = cell(v_unbound());
let v_lower = cell(v_unbound());
let v_matched = cell(v_unbound());
let v_numbers = cell(v_unbound());
let v_numeric_bounds = cell(v_unbound());
let v_ordered = cell(v_unbound());
let v_ordered_values = cell(v_unbound());
let v_other = cell(v_unbound());
let v_position = cell(v_unbound());
let v_result = cell(v_unbound());
let v_right = cell(v_unbound());
let v_seen = cell(v_unbound());
let v_shift = cell(v_unbound());
let v_smallest = cell(v_unbound());
let v_target = cell(v_unbound());
let v_text_bounds = cell(v_unbound());
let v_total = cell(v_unbound());
let v_type_name = cell(v_unbound());
let v_upper = cell(v_unbound());
let v_value = cell(v_unbound());
py_run_func({ let v_count = v_count.clone(); let v_descending = v_descending.clone(); let v_items = v_items.clone(); let v_key = v_key.clone(); let v_keys = v_keys.clone(); let v_left = v_left.clone(); let v_line = v_line.clone(); let v_lower = v_lower.clone(); let v_matched = v_matched.clone(); let v_name = v_name.clone(); let v_numbers = v_numbers.clone(); let v_numeric_bounds = v_numeric_bounds.clone(); let v_ordered = v_ordered.clone(); let v_ordered_values = v_ordered_values.clone(); let v_other = v_other.clone(); let v_position = v_position.clone(); let v_result = v_result.clone(); let v_right = v_right.clone(); let v_seen = v_seen.clone(); let v_self = v_self.clone(); let v_shift = v_shift.clone(); let v_smallest = v_smallest.clone(); let v_target = v_target.clone(); let v_text_bounds = v_text_bounds.clone(); let v_total = v_total.clone(); let v_type_name = v_type_name.clone(); let v_upper = v_upper.clone(); let v_value = v_value.clone(); let v_values = v_values.clone(); move || {
    cell_store(&v_target, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_dict"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("keys_with_type")))) {
        cell_store(&v_type_name, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
        if py_truthy(&v_bool((!py_contains(&v_tuple(vec![v_str("数値"), v_str("文字列"), v_str("真偽値"), v_str("リスト"), v_str("辞書")]), &cell_load(&v_type_name, "type_name"))))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": keys_with_type の型は \"数値\" / \"文字列\" / \"真偽値\" / \"リスト\" / \"辞書\" のどれかで書いてください"]))], &Vec::new()));
        }
        signal_return({ let v_target = v_target.clone(); let v_self = v_self.clone(); let v_type_name = v_type_name.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t226_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_target, "target"), "items"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t227_item) = py_iter_next(&t226_iter) else { break; };
        let t228_unpack = py_unpack(&t227_item, 2);
        cell_store(&v_key, t228_unpack[0].clone());
        cell_store(&v_value, t228_unpack[1].clone());
        if py_truthy(&v_bool(py_eq(&py_call(&py_attr(&cell_load(&v_self, "self"), "_type_builtin"), &vec![v_str("type_of"), cell_load(&v_value, "value")], &Vec::new()), &cell_load(&v_type_name, "type_name")))) {
            items.push(cell_load(&v_key, "key"));
        }
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("entry_with_value"), v_str("last_entry_with_value"), v_str("count_entries_with_value")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_matched, { let v_target = v_target.clone(); let v_self = v_self.clone(); let v_values = v_values.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t229_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_target, "target"), "items"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t230_item) = py_iter_next(&t229_iter) else { break; };
        let t231_unpack = py_unpack(&t230_item, 2);
        cell_store(&v_key, t231_unpack[0].clone());
        cell_store(&v_value, t231_unpack[1].clone());
        if py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_equal"), &vec![cell_load(&v_value, "value"), py_subscript(&cell_load(&v_values, "values"), &v_int(1)), py_call(&py_builtin("set"), &Vec::new(), &Vec::new())], &Vec::new())) {
            items.push(v_tuple(vec![cell_load(&v_key, "key"), cell_load(&v_value, "value")]));
        }
    }
    v_list(items)
} });
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_entries_with_value")))) {
            signal_return(py_call(&py_builtin("len"), &vec![cell_load(&v_matched, "matched")], &Vec::new()));
        }
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_matched, "matched")))) {
            signal_return(py_dict_literal(vec![]));
        }
        let t232_unpack = py_unpack(&py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("entry_with_value")))), { let v_matched = v_matched.clone(); move || py_subscript(&cell_load(&v_matched, "matched"), &v_int(0)) }, { let v_matched = v_matched.clone(); move || py_subscript(&cell_load(&v_matched, "matched"), &py_unary("-", &v_int(1))) }), 2);
        cell_store(&v_key, t232_unpack[0].clone());
        cell_store(&v_value, t232_unpack[1].clone());
        signal_return(py_dict_literal(vec![(Some(v_str("key")), cell_load(&v_key, "key")), (Some(v_str("value")), cell_load(&v_value, "value"))]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("has_duplicate_values")))) {
        cell_store(&v_seen, v_list(vec![]));
        let t233_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_target, "target"), "values"), &Vec::new(), &Vec::new()));
        loop {
            let Some(t235_item) = py_iter_next(&t233_iter) else { break; };
            cell_store(&v_value, t235_item);
            let t236_code = py_run_loop_body({ let v_seen = v_seen.clone(); let v_self = v_self.clone(); let v_value = v_value.clone(); move || {
    if py_truthy(&py_call(&py_builtin("any"), &vec![{ let v_seen = v_seen.clone(); let v_self = v_self.clone(); let v_value = v_value.clone(); {
    let v_kept = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_seen, "seen")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t237_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_kept = v_kept.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t237_pull = t237_pull.clone(); let v_seen = v_seen.clone(); let v_self = v_self.clone(); let v_value = v_value.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t238_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t238_item) = t238_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_kept, t238_item);
                return Some(py_call(&py_attr(&cell_load(&v_self, "self"), "_equal"), &vec![cell_load(&v_value, "value"), cell_load(&v_kept, "kept"), py_call(&py_builtin("set"), &Vec::new(), &Vec::new())], &Vec::new()));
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
        signal_return(v_bool(true));
    }
    let _ = py_call(&py_attr(&cell_load(&v_seen, "seen"), "append"), &vec![cell_load(&v_value, "value")], &Vec::new());
} });
            if t236_code == 1 { break; }
        }
        signal_return(v_bool(false));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("swap_keys")))) {
        cell_store(&v_keys, v_list(vec![]));
        let t239_iter = py_iterate(&py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))));
        loop {
            let Some(t241_item) = py_iter_next(&t239_iter) else { break; };
            cell_store(&v_key, t241_item);
            let t242_code = py_run_loop_body({ let v_key = v_key.clone(); let v_line = v_line.clone(); let v_target = v_target.clone(); let v_keys = v_keys.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_key, "key"), py_builtin("str")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": swap_keys のキーは文字列で書いてください"]))], &Vec::new()));
    }
    if py_truthy(&v_bool((!py_contains(&cell_load(&v_target, "target"), &cell_load(&v_key, "key"))))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": キー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' は辞書にありません"]))], &Vec::new()));
    }
    let _ = py_call(&py_attr(&cell_load(&v_keys, "keys"), "append"), &vec![cell_load(&v_key, "key")], &Vec::new());
} });
            if t242_code == 1 { break; }
        }
        cell_store(&v_result, py_call(&py_builtin("dict"), &vec![cell_load(&v_target, "target")], &Vec::new()));
        let t243_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_target, "target"), &py_subscript(&cell_load(&v_keys, "keys"), &v_int(1))), py_subscript(&cell_load(&v_target, "target"), &py_subscript(&cell_load(&v_keys, "keys"), &v_int(0)))]), 2);
        py_set_item(&cell_load(&v_result, "result"), &py_subscript(&cell_load(&v_keys, "keys"), &v_int(0)), &t243_unpack[0].clone());
        py_set_item(&cell_load(&v_result, "result"), &py_subscript(&cell_load(&v_keys, "keys"), &v_int(1)), &t243_unpack[1].clone());
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("move_key")))) {
        cell_store(&v_key, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_key, "key"), py_builtin("str")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": move_key のキーは文字列で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool((!py_contains(&cell_load(&v_target, "target"), &cell_load(&v_key, "key"))))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": キー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' は辞書にありません", &py_fstr_value(&py_call(&py_load_global(&g_get("_evaluator_dict._suggestion"), "_suggestion"), &vec![cell_load(&v_key, "key"), cell_load(&v_target, "target")], &Vec::new()), 0, "")]))], &Vec::new()));
        }
        cell_store(&v_position, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("位置")], &Vec::new()));
        if py_truthy(&v_bool(!py_truthy(&{
    let t244_cmp = v_int(0);
    let mut t245_cmp_result = true;
    let t246_cmp = if t245_cmp_result { cell_load(&v_position, "position") } else { v_none() };
    if t245_cmp_result && !py_compare_op("<=", &t244_cmp, &t246_cmp) { t245_cmp_result = false; }
    let t247_cmp = if t245_cmp_result { py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()) } else { v_none() };
    if t245_cmp_result && !py_compare_op("<", &t246_cmp, &t247_cmp) { t245_cmp_result = false; }
    v_bool(t245_cmp_result)
}))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": move_key の位置は 0 から ", &py_fstr_value(&py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &v_int(1)), 0, ""), " までで書いてください"]))], &Vec::new()));
        }
        cell_store(&v_items, { let v_target = v_target.clone(); let v_key = v_key.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t248_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_target, "target"), "items"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t249_item) = py_iter_next(&t248_iter) else { break; };
        cell_store(&v_item, t249_item);
        if py_truthy(&v_bool((!py_eq(&py_subscript(&cell_load(&v_item, "item"), &v_int(0)), &cell_load(&v_key, "key"))))) {
            items.push(cell_load(&v_item, "item"));
        }
    }
    v_list(items)
} });
        let _ = py_call(&py_attr(&cell_load(&v_items, "items"), "insert"), &vec![cell_load(&v_position, "position"), v_tuple(vec![cell_load(&v_key, "key"), py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_key, "key"))])], &Vec::new());
        signal_return(py_call(&py_builtin("dict"), &vec![cell_load(&v_items, "items")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("rotate_entries")))) {
        cell_store(&v_count, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("個数")], &Vec::new()));
        cell_store(&v_items, py_call(&py_builtin("list"), &vec![py_call(&py_attr(&cell_load(&v_target, "target"), "items"), &Vec::new(), &Vec::new())], &Vec::new()));
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_items, "items")))) {
            signal_return(py_dict_literal(vec![]));
        }
        cell_store(&v_shift, py_bin_op("%", &cell_load(&v_count, "count"), &py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new())));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_shift, "shift"), &v_int(0)))) {
            signal_return(py_call(&py_builtin("dict"), &vec![cell_load(&v_items, "items")], &Vec::new()));
        }
        signal_return(py_call(&py_builtin("dict"), &vec![py_bin_op("+", &py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_unary("-", &cell_load(&v_shift, "shift")), stop: v_none(), step: v_none() }))), &py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_unary("-", &cell_load(&v_shift, "shift")), step: v_none() }))))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("sort_dict_by_key_length")))) {
        cell_store(&v_descending, py_call(&py_attr(&cell_load(&v_self, "self"), "_sort_descending"), &vec![cell_load(&v_values, "values"), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_ordered, py_call(&py_builtin("sorted"), &vec![py_call(&py_attr(&cell_load(&v_target, "target"), "items"), &Vec::new(), &Vec::new())], &py_kwargs(vec![(Some("key"), py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t250_bound = py_bind("<lambda>", &["item"], vec![], &[], vec![], args, kwargs);
let v_item = cell(t250_bound[0].clone());
py_run_func({ let v_item = v_item.clone(); move || {
    signal_return(py_call(&py_builtin("len"), &vec![py_subscript(&cell_load(&v_item, "item"), &v_int(0))], &Vec::new()));
} })
})), (Some("reverse"), cell_load(&v_descending, "descending"))])));
        signal_return(py_call(&py_builtin("dict"), &vec![cell_load(&v_ordered, "ordered")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("divide_dicts")))) {
        cell_store(&v_left, py_call(&py_attr(&cell_load(&v_self, "self"), "_numeric_dict_values"), &vec![cell_load(&v_target, "target"), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_other, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_dict"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_right, py_call(&py_attr(&cell_load(&v_self, "self"), "_numeric_dict_values"), &vec![cell_load(&v_other, "other"), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_result, py_dict_literal(vec![]));
        let t251_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_left, "left"), "items"), &Vec::new(), &Vec::new()));
        loop {
            let Some(t253_item) = py_iter_next(&t251_iter) else { break; };
            let t254_unpack = py_unpack(&t253_item, 2);
            cell_store(&v_key, t254_unpack[0].clone());
            cell_store(&v_value, t254_unpack[1].clone());
            let t255_code = py_run_loop_body({ let v_key = v_key.clone(); let v_right = v_right.clone(); let v_line = v_line.clone(); let v_total = v_total.clone(); let v_value = v_value.clone(); let v_result = v_result.clone(); move || {
    if py_truthy(&v_bool((!py_contains(&cell_load(&v_right, "right"), &cell_load(&v_key, "key"))))) {
        signal_continue();
    }
    if py_truthy(&v_bool(py_eq(&py_subscript(&cell_load(&v_right, "right"), &cell_load(&v_key, "key")), &v_int(0)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": divide_dicts のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' は 0 で割れません"]))], &Vec::new()));
    }
    cell_store(&v_total, py_bin_op("/", &cell_load(&v_value, "value"), &py_subscript(&cell_load(&v_right, "right"), &cell_load(&v_key, "key"))));
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_dict.math"), "math"), "isfinite"), &vec![cell_load(&v_total, "total")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": divide_dicts のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の結果が大きすぎます"]))], &Vec::new()));
    }
    py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"), &cell_load(&v_total, "total"));
} });
            if t255_code == 1 { break; }
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("filter_value_range")))) {
        let t256_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), py_subscript(&cell_load(&v_values, "values"), &v_int(2))]), 2);
        cell_store(&v_lower, t256_unpack[0].clone());
        cell_store(&v_upper, t256_unpack[1].clone());
        cell_store(&v_numeric_bounds, py_and(&py_call(&py_load_global(&g_get("_evaluator_dict._is_number"), "_is_number"), &vec![cell_load(&v_lower, "lower")], &Vec::new()), { let v_lower = v_lower.clone(); let v_upper = v_upper.clone(); move || py_and(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_dict.math"), "math"), "isfinite"), &vec![cell_load(&v_lower, "lower")], &Vec::new()), { let v_upper = v_upper.clone(); move || py_and(&py_call(&py_load_global(&g_get("_evaluator_dict._is_number"), "_is_number"), &vec![cell_load(&v_upper, "upper")], &Vec::new()), { let v_upper = v_upper.clone(); move || py_call(&py_attr(&py_load_global(&g_get("_evaluator_dict.math"), "math"), "isfinite"), &vec![cell_load(&v_upper, "upper")], &Vec::new()) }) }) }));
        cell_store(&v_text_bounds, py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_lower, "lower"), py_builtin("str")], &Vec::new()), { let v_upper = v_upper.clone(); move || py_call(&py_builtin("isinstance"), &vec![cell_load(&v_upper, "upper"), py_builtin("str")], &Vec::new()) }));
        if py_truthy(&v_bool(!py_truthy(&py_or(&cell_load(&v_numeric_bounds, "numeric_bounds"), { let v_text_bounds = v_text_bounds.clone(); move || cell_load(&v_text_bounds, "text_bounds") })))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": filter_value_range の下限と上限は両方とも有限の数値か、両方とも文字列で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_lower, "lower"), &cell_load(&v_upper, "upper")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": filter_value_range の下限は上限以下で書いてください"]))], &Vec::new()));
        }
        let t257_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_target, "target"), "items"), &Vec::new(), &Vec::new()));
        loop {
            let Some(t259_item) = py_iter_next(&t257_iter) else { break; };
            let t260_unpack = py_unpack(&t259_item, 2);
            cell_store(&v_key, t260_unpack[0].clone());
            cell_store(&v_value, t260_unpack[1].clone());
            let t261_code = py_run_loop_body({ let v_numeric_bounds = v_numeric_bounds.clone(); let v_value = v_value.clone(); let v_line = v_line.clone(); let v_key = v_key.clone(); move || {
    if py_truthy(&cell_load(&v_numeric_bounds, "numeric_bounds")) {
        if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_load_global(&g_get("_evaluator_dict._is_number"), "_is_number"), &vec![cell_load(&v_value, "value")], &Vec::new()))), { let v_value = v_value.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_dict.math"), "math"), "isfinite"), &vec![cell_load(&v_value, "value")], &Vec::new()))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": filter_value_range のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の値は有限の数値で書いてください"]))], &Vec::new()));
        }
    } else {
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("str")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": filter_value_range のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の値は文字列で書いてください"]))], &Vec::new()));
        }
    }
} });
            if t261_code == 1 { break; }
        }
        signal_return({ let v_target = v_target.clone(); let v_lower = v_lower.clone(); let v_upper = v_upper.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let result = v_dict();
    let t262_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_target, "target"), "items"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t263_item) = py_iter_next(&t262_iter) else { break; };
        let t264_unpack = py_unpack(&t263_item, 2);
        cell_store(&v_key, t264_unpack[0].clone());
        cell_store(&v_value, t264_unpack[1].clone());
        if py_truthy(&{
    let t265_cmp = cell_load(&v_lower, "lower");
    let mut t266_cmp_result = true;
    let t267_cmp = if t266_cmp_result { cell_load(&v_value, "value") } else { v_none() };
    if t266_cmp_result && !py_compare_op("<=", &t265_cmp, &t267_cmp) { t266_cmp_result = false; }
    let t268_cmp = if t266_cmp_result { cell_load(&v_upper, "upper") } else { v_none() };
    if t266_cmp_result && !py_compare_op("<=", &t267_cmp, &t268_cmp) { t266_cmp_result = false; }
    v_bool(t266_cmp_result)
}) {
            py_dict_set(&result, &cell_load(&v_key, "key"), &cell_load(&v_value, "value"));
        }
    }
    result
} });
    }
    cell_store(&v_numbers, py_call(&py_attr(&cell_load(&v_self, "self"), "_numeric_dict_values"), &vec![cell_load(&v_target, "target"), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_numbers, "numbers")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 空の辞書の", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), "は求められません"]))], &Vec::new()));
    }
    let t269_iter = py_iterate(&py_call(&py_attr(&cell_load(&v_numbers, "numbers"), "items"), &Vec::new(), &Vec::new()));
    loop {
        let Some(t271_item) = py_iter_next(&t269_iter) else { break; };
        let t272_unpack = py_unpack(&t271_item, 2);
        cell_store(&v_key, t272_unpack[0].clone());
        cell_store(&v_value, t272_unpack[1].clone());
        let t273_code = py_run_loop_body({ let v_value = v_value.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_key = v_key.clone(); move || {
    if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_value, "value"), &v_int(0)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の値は正の数値で書いてください"]))], &Vec::new()));
    }
} });
        if t273_code == 1 { break; }
    }
    cell_store(&v_ordered_values, py_call(&py_builtin("list"), &vec![py_call(&py_attr(&cell_load(&v_numbers, "numbers"), "values"), &Vec::new(), &Vec::new())], &Vec::new()));
    if py_truthy(&py_call(&py_builtin("all"), &vec![{ let v_ordered_values = v_ordered_values.clone(); {
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_ordered_values, "ordered_values")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t274_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t274_pull = t274_pull.clone(); let v_ordered_values = v_ordered_values.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t275_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t275_item) = t275_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_value, t275_item);
                return Some(v_bool(py_eq(&cell_load(&v_value, "value"), &py_subscript(&cell_load(&v_ordered_values, "ordered_values"), &v_int(0)))));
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
        signal_return(py_call(&py_builtin("float"), &vec![py_subscript(&cell_load(&v_ordered_values, "ordered_values"), &v_int(0))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("geometric_mean_values")))) {
        signal_return(py_call(&py_attr(&py_load_global(&g_get("_evaluator_dict.math"), "math"), "exp"), &vec![py_bin_op("/", &py_call(&py_attr(&py_load_global(&g_get("_evaluator_dict.math"), "math"), "fsum"), &vec![{ let v_numbers = v_numbers.clone(); {
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_attr(&cell_load(&v_numbers, "numbers"), "values"), &Vec::new(), &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t276_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t276_pull = t276_pull.clone(); let v_numbers = v_numbers.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t277_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t277_item) = t277_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_value, t277_item);
                return Some(py_call(&py_attr(&py_load_global(&g_get("_evaluator_dict.math"), "math"), "log"), &vec![cell_load(&v_value, "value")], &Vec::new()));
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
} }], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_numbers, "numbers")], &Vec::new()))], &Vec::new()));
    }
    cell_store(&v_smallest, py_call(&py_builtin("min"), &vec![py_call(&py_attr(&cell_load(&v_numbers, "numbers"), "values"), &Vec::new(), &Vec::new())], &Vec::new()));
    signal_return(py_bin_op("/", &py_bin_op("*", &py_call(&py_builtin("len"), &vec![cell_load(&v_numbers, "numbers")], &Vec::new()), &cell_load(&v_smallest, "smallest")), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_dict.math"), "math"), "fsum"), &vec![{ let v_numbers = v_numbers.clone(); let v_smallest = v_smallest.clone(); {
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_attr(&cell_load(&v_numbers, "numbers"), "values"), &Vec::new(), &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t278_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t278_pull = t278_pull.clone(); let v_numbers = v_numbers.clone(); let v_smallest = v_smallest.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t279_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t279_item) = t279_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_value, t279_item);
                return Some(py_bin_op("/", &cell_load(&v_smallest, "smallest"), &cell_load(&v_value, "value")));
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
} }], &Vec::new())));
} })
}))], t1_class_vars.clone());
    g_set("_evaluator_dict._DictMixin", t280_class);
}
