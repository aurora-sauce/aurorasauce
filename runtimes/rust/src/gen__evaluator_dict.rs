// 📌 生成コード: src/asl/_evaluator_dict.py から gen.py で変換（手編集しない）
#![allow(unused_variables, unused_mut, dead_code, clippy::type_complexity, clippy::never_loop, clippy::needless_return)]
use crate::*;

pub fn asl_init__evaluator_dict() {
    g_set("_evaluator_dict.math", py_module_of("math"));
    g_set("_evaluator_dict.AslRuntimeError", py_load_global(&g_get("_evaluator_common.AslRuntimeError"), "AslRuntimeError"));
    g_set("_evaluator_dict._is_number", py_load_global(&g_get("_evaluator_common._is_number"), "_is_number"));
    g_set("_evaluator_dict._suggestion", py_load_global(&g_get("suggestions.suggestion"), "suggestion"));
    let t1_class_vars: std::rc::Rc<std::cell::RefCell<std::collections::HashMap<String, Value>>> = std::rc::Rc::new(std::cell::RefCell::new(std::collections::HashMap::new()));
    let t249_class = py_make_class("_DictMixin", vec![], vec![("_dict_expansion_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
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
let _py_depth = PyDepthGuard::enter();
cell_store(&v_target, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_dict", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("merge_dicts")))) {
    cell_store(&v_other, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_dict", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    return py_dict_literal(vec![(None, cell_load(&v_target, "target")), (None, cell_load(&v_other, "other"))]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("get_or")))) {
    cell_store(&v_key, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_key", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    return py_cond(py_truthy(&v_bool(py_contains(&cell_load(&v_target, "target"), &cell_load(&v_key, "key")))), { let v_target = v_target.clone(); let v_key = v_key.clone(); move || py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_key, "key")) }, { let v_values = v_values.clone(); move || py_subscript(&cell_load(&v_values, "values"), &v_int(2)) });
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("entries")))) {
    return { let v_target = v_target.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t3_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_target, "target"), "items", &[]));
    loop {
        let Some(t4_item) = py_iter_next(&t3_iter) else { break; };
        let t5_unpack = py_unpack(&t4_item, 2);
        cell_store(&v_key, t5_unpack[0].clone());
        cell_store(&v_value, t5_unpack[1].clone());
        items.push(py_dict_literal(vec![(Some(v_str("key")), cell_load(&v_key, "key")), (Some(v_str("value")), cell_load(&v_value, "value"))]));
    }
    v_list(items)
} };
}
cell_store(&v_wanted, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_key_list", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
let t6_iter = py_iterate(&cell_load(&v_wanted, "wanted"));
loop {
    let Some(t8_item) = py_iter_next(&t6_iter) else { break; };
    cell_store(&v_key, t8_item);
    if py_truthy(&v_bool(!py_contains(&cell_load(&v_target, "target"), &cell_load(&v_key, "key")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": キー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' は辞書にありません", &py_fstr_value(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict._suggestion"), "_suggestion"), &[cell_load(&v_key, "key"), cell_load(&v_target, "target")]), 0, "")]))]));
    }
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pick")))) {
    return { let v_wanted = v_wanted.clone(); let v_target = v_target.clone(); {
    let v_key = cell(v_unbound());
    let result = v_dict();
    let t9_iter = py_iterate(&cell_load(&v_wanted, "wanted"));
    loop {
        let Some(t10_item) = py_iter_next(&t9_iter) else { break; };
        cell_store(&v_key, t10_item);
        py_dict_set(&result, &cell_load(&v_key, "key"), &py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_key, "key")));
    }
    result
} };
}
cell_store(&v_omitted, py_call_no_kw(&py_builtin("set"), &[cell_load(&v_wanted, "wanted")]));
return { let v_target = v_target.clone(); let v_omitted = v_omitted.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let result = v_dict();
    let t11_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_target, "target"), "items", &[]));
    loop {
        let Some(t12_item) = py_iter_next(&t11_iter) else { break; };
        let t13_unpack = py_unpack(&t12_item, 2);
        cell_store(&v_key, t13_unpack[0].clone());
        cell_store(&v_value, t13_unpack[1].clone());
        if py_truthy(&v_bool(!py_contains(&cell_load(&v_omitted, "omitted"), &cell_load(&v_key, "key")))) {
            py_dict_set(&result, &cell_load(&v_key, "key"), &cell_load(&v_value, "value"));
        }
    }
    result
} };
})), ("_from_entries_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t14_bound = py_bind("_from_entries_builtin", &["value", "line"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t14_bound[0].clone());
let v_line = cell(t14_bound[1].clone());
let v_self = cell(self_value.clone());
let v_entries = cell(v_unbound());
let v_entry = cell(v_unbound());
let v_index = cell(v_unbound());
let v_key = cell(v_unbound());
let v_result = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_entries, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_list", &[cell_load(&v_value, "value"), cell_load(&v_line, "line"), v_str("from_entries")]));
cell_store(&v_result, py_dict_literal(vec![]));
let t15_iter = py_iterate(&py_call(&py_builtin("enumerate"), &[cell_load(&v_entries, "entries")], &py_kwargs(vec![(Some("start"), v_int(1))])));
loop {
    let Some(t17_item) = py_iter_next(&t15_iter) else { break; };
    let t18_unpack = py_unpack(&t17_item, 2);
    cell_store(&v_index, t18_unpack[0].clone());
    cell_store(&v_entry, t18_unpack[1].clone());
    if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_entry, "entry"), py_builtin("dict")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": from_entries の ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 番目は辞書で書いてください"]))]));
    }
    if py_truthy(&v_bool(!py_eq(&py_call_no_kw(&py_builtin("set"), &[cell_load(&v_entry, "entry")]), &py_set_literal(vec![v_str("key"), v_str("value")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": from_entries の ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 番目はkey と value だけを持つ辞書で書いてください"]))]));
    }
    cell_store(&v_key, py_subscript(&cell_load(&v_entry, "entry"), &v_str("key")));
    if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_key, "key"), py_builtin("str")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": from_entries の ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 番目のkey は文字列で書いてください"]))]));
    }
    if py_truthy(&v_bool(py_contains(&cell_load(&v_result, "result"), &cell_load(&v_key, "key")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": from_entries のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' が重なっています"]))]));
    }
    py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"), &py_subscript(&cell_load(&v_entry, "entry"), &v_str("value")));
}
return cell_load(&v_result, "result");
})), ("_require_key_list", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t19_bound = py_bind("_require_key_list", &["value", "line", "name"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t19_bound[0].clone());
let v_line = cell(t19_bound[1].clone());
let v_name = cell(t19_bound[2].clone());
let v_index = cell(v_unbound());
let v_key = cell(v_unbound());
let v_keys = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("list")])))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のキーは文字列のリストで書いてください"]))]));
}
cell_store(&v_keys, v_list(vec![]));
let t20_iter = py_iterate(&py_call(&py_builtin("enumerate"), &[cell_load(&v_value, "value")], &py_kwargs(vec![(Some("start"), v_int(1))])));
loop {
    let Some(t22_item) = py_iter_next(&t20_iter) else { break; };
    let t23_unpack = py_unpack(&t22_item, 2);
    cell_store(&v_index, t23_unpack[0].clone());
    cell_store(&v_key, t23_unpack[1].clone());
    if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_key, "key"), py_builtin("str")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のキーの ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 番目は文字列で書いてください"]))]));
    }
    if py_truthy(&v_bool(!py_contains(&cell_load(&v_keys, "keys"), &cell_load(&v_key, "key")))) {
        let _ = py_call_method_no_kw(&cell_load(&v_keys, "keys"), "append", &[cell_load(&v_key, "key")]);
    }
}
return cell_load(&v_keys, "keys");
})), ("_dict_expansion2_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t24_bound = py_bind("_dict_expansion2_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t24_bound[0].clone());
let v_values = cell(t24_bound[1].clone());
let v_line = cell(t24_bound[2].clone());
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
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("zip_dict")))) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_zip_dict_builtin", &[cell_load(&v_values, "values"), cell_load(&v_line, "line")]);
}
cell_store(&v_target, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_dict", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("map_values")))) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_map_values_builtin", &[cell_load(&v_target, "target"), py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line")]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("filter_type")))) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_filter_type_builtin", &[cell_load(&v_target, "target"), py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line")]);
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("keep_value"), v_str("drop_value"), v_str("has_value"), v_str("keys_with_value")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_matched, { let v_target = v_target.clone(); let v_self = v_self.clone(); let v_values = v_values.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t25_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_target, "target"), "items", &[]));
    loop {
        let Some(t26_item) = py_iter_next(&t25_iter) else { break; };
        let t27_unpack = py_unpack(&t26_item, 2);
        cell_store(&v_key, t27_unpack[0].clone());
        cell_store(&v_value, t27_unpack[1].clone());
        if py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_equal", &[cell_load(&v_value, "value"), py_subscript(&cell_load(&v_values, "values"), &v_int(1)), py_call_no_kw(&py_builtin("set"), &[])])) {
            items.push(cell_load(&v_key, "key"));
        }
    }
    v_list(items)
} });
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("has_value")))) {
        return py_call_no_kw(&py_builtin("bool"), &[cell_load(&v_matched, "matched")]);
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("keys_with_value")))) {
        return cell_load(&v_matched, "matched");
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("keep_value")))) {
        return { let v_matched = v_matched.clone(); let v_target = v_target.clone(); {
    let v_key = cell(v_unbound());
    let result = v_dict();
    let t28_iter = py_iterate(&cell_load(&v_matched, "matched"));
    loop {
        let Some(t29_item) = py_iter_next(&t28_iter) else { break; };
        cell_store(&v_key, t29_item);
        py_dict_set(&result, &cell_load(&v_key, "key"), &py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_key, "key")));
    }
    result
} };
    }
    cell_store(&v_matched_set, py_call_no_kw(&py_builtin("set"), &[cell_load(&v_matched, "matched")]));
    return { let v_target = v_target.clone(); let v_matched_set = v_matched_set.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let result = v_dict();
    let t30_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_target, "target"), "items", &[]));
    loop {
        let Some(t31_item) = py_iter_next(&t30_iter) else { break; };
        let t32_unpack = py_unpack(&t31_item, 2);
        cell_store(&v_key, t32_unpack[0].clone());
        cell_store(&v_value, t32_unpack[1].clone());
        if py_truthy(&v_bool(!py_contains(&cell_load(&v_matched_set, "matched_set"), &cell_load(&v_key, "key")))) {
            py_dict_set(&result, &cell_load(&v_key, "key"), &cell_load(&v_value, "value"));
        }
    }
    result
} };
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("invert_dict")))) {
    cell_store(&v_inverted, py_dict_literal(vec![]));
    let t33_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_target, "target"), "items", &[]));
    loop {
        let Some(t35_item) = py_iter_next(&t33_iter) else { break; };
        let t36_unpack = py_unpack(&t35_item, 2);
        cell_store(&v_key, t36_unpack[0].clone());
        cell_store(&v_value, t36_unpack[1].clone());
        if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("str")])))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": invert_dict のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の値は文字列で書いてください"]))]));
        }
        if py_truthy(&v_bool(py_contains(&cell_load(&v_inverted, "inverted"), &cell_load(&v_value, "value")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": invert_dict の値 '", &py_fstr_value(&cell_load(&v_value, "value"), 0, ""), "' が重なっています"]))]));
        }
        py_set_item(&cell_load(&v_inverted, "inverted"), &cell_load(&v_value, "value"), &cell_load(&v_key, "key"));
    }
    return cell_load(&v_inverted, "inverted");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("rename_keys")))) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_rename_keys_builtin", &[cell_load(&v_target, "target"), py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line")]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("fill_defaults")))) {
    cell_store(&v_defaults, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_dict", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    cell_store(&v_result, py_call_no_kw(&py_builtin("dict"), &[cell_load(&v_target, "target")]));
    let t37_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_defaults, "defaults"), "items", &[]));
    loop {
        let Some(t39_item) = py_iter_next(&t37_iter) else { break; };
        let t40_unpack = py_unpack(&t39_item, 2);
        cell_store(&v_key, t40_unpack[0].clone());
        cell_store(&v_value, t40_unpack[1].clone());
        if py_truthy(&v_bool(!py_contains(&cell_load(&v_result, "result"), &cell_load(&v_key, "key")))) {
            py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"), &cell_load(&v_value, "value"));
        }
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("get_path"), v_str("get_path_or")]), &cell_load(&v_name, "name")))) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_get_path_builtin", &[cell_load(&v_name, "name"), cell_load(&v_target, "target"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]);
}
cell_store(&v_descending, py_call_method_no_kw(&cell_load(&v_self, "self"), "_sort_descending", &[cell_load(&v_values, "values"), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("sort_dict_by_key")))) {
    cell_store(&v_ordered, py_call(&py_builtin("sorted"), &[py_call_method_no_kw(&cell_load(&v_target, "target"), "items", &[])], &py_kwargs(vec![(Some("key"), py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t41_bound = py_bind("<lambda>", &["item"], vec![], &[], vec![], args, kwargs);
let v_item = cell(t41_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
return py_subscript(&cell_load(&v_item, "item"), &v_int(0));
})), (Some("reverse"), cell_load(&v_descending, "descending"))])));
    return py_call_no_kw(&py_builtin("dict"), &[cell_load(&v_ordered, "ordered")]);
}
cell_store(&v_kinds, { let v_target = v_target.clone(); {
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t42_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_target, "target"), "values", &[]));
    loop {
        let Some(t43_item) = py_iter_next(&t42_iter) else { break; };
        cell_store(&v_value, t43_item);
        if py_truthy(&py_or(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict._is_number"), "_is_number"), &[cell_load(&v_value, "value")]), { let v_value = v_value.clone(); move || py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("str")]) })) {
            items.push(py_cond(py_truthy(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict._is_number"), "_is_number"), &[cell_load(&v_value, "value")])), move || v_str("数値"), move || v_str("文字列")));
        }
    }
    py_to_set(&items)
} });
if py_truthy(&py_and(&cell_load(&v_target, "target"), { let v_kinds = v_kinds.clone(); let v_target = v_target.clone(); move || py_or(&v_bool(!py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_kinds, "kinds")]), &v_int(1))), { let v_target = v_target.clone(); move || py_call_no_kw(&py_builtin("any"), &[{ let v_target = v_target.clone(); {
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_method_no_kw(&cell_load(&v_target, "target"), "values", &[])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t44_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t44_pull = t44_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t45_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t45_item) = t45_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_value, t45_item);
                return Some(v_bool(!py_truthy(&py_or(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict._is_number"), "_is_number"), &[cell_load(&v_value, "value")]), { let v_value = v_value.clone(); move || py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("str")]) }))));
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
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": sort_dict_by_value できるのは値が数値だけ・文字列だけの辞書です"]))]));
}
if py_truthy(&py_and(&v_bool(py_eq(&cell_load(&v_kinds, "kinds"), &py_set_literal(vec![v_str("数値")]))), { let v_target = v_target.clone(); move || py_call_no_kw(&py_builtin("any"), &[{ let v_target = v_target.clone(); {
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_method_no_kw(&cell_load(&v_target, "target"), "values", &[])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t46_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t46_pull = t46_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t47_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t47_item) = t47_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_value, t47_item);
                if !(py_truthy(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict._is_number"), "_is_number"), &[cell_load(&v_value, "value")]))) { continue; }
                return Some(v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_dict.math"), "math"), "isfinite", &[cell_load(&v_value, "value")]))));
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
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": sort_dict_by_value の値は有限の数値で書いてください"]))]));
}
cell_store(&v_ordered, py_call(&py_builtin("sorted"), &[py_call_method_no_kw(&cell_load(&v_target, "target"), "items", &[])], &py_kwargs(vec![(Some("key"), py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t48_bound = py_bind("<lambda>", &["item"], vec![], &[], vec![], args, kwargs);
let v_item = cell(t48_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
return py_subscript(&cell_load(&v_item, "item"), &v_int(1));
})), (Some("reverse"), cell_load(&v_descending, "descending"))])));
return py_call_no_kw(&py_builtin("dict"), &[cell_load(&v_ordered, "ordered")]);
})), ("_sort_descending", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t49_bound = py_bind("_sort_descending", &["values", "line", "name"], vec![], &[], vec![], args, kwargs);
let v_values = cell(t49_bound[0].clone());
let v_line = cell(t49_bound[1].clone());
let v_name = cell(t49_bound[2].clone());
let v_direction = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_values, "values")]), &v_int(1)))) {
    return v_bool(false);
}
cell_store(&v_direction, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
if py_truthy(&v_bool(py_eq(&cell_load(&v_direction, "direction"), &v_str("asc")))) {
    return v_bool(false);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_direction, "direction"), &v_str("desc")))) {
    return v_bool(true);
}
py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の向きは \"asc\" か \"desc\" で書いてください"]))]));
})), ("_map_values_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t50_bound = py_bind("_map_values_builtin", &["target", "operation", "line"], vec![], &[], vec![], args, kwargs);
let v_target = cell(t50_bound[0].clone());
let v_operation = cell(t50_bound[1].clone());
let v_line = cell(t50_bound[2].clone());
let v_self = cell(self_value.clone());
let v_key = cell(v_unbound());
let v_result = cell(v_unbound());
let v_value = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(!py_contains(&v_tuple(vec![v_str("text"), v_str("number"), v_str("upper"), v_str("lower"), v_str("trim")]), &cell_load(&v_operation, "operation")))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": map_values の変換は \"text\" / \"number\" / \"upper\" / \"lower\" / \"trim\" のどれかで書いてください"]))]));
}
cell_store(&v_result, py_dict_literal(vec![]));
let t51_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_target, "target"), "items", &[]));
loop {
    let Some(t53_item) = py_iter_next(&t51_iter) else { break; };
    let t54_unpack = py_unpack(&t53_item, 2);
    cell_store(&v_key, t54_unpack[0].clone());
    cell_store(&v_value, t54_unpack[1].clone());
    if py_truthy(&v_bool(py_eq(&cell_load(&v_operation, "operation"), &v_str("text")))) {
        py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_display", &[cell_load(&v_value, "value")]));
    } else {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_operation, "operation"), &v_str("number")))) {
            let t56_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_result = v_result.clone(); let v_key = v_key.clone(); let v_self = v_self.clone(); let v_value = v_value.clone(); let v_line = v_line.clone(); move || {
    py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_to_number", &[cell_load(&v_value, "value"), cell_load(&v_line, "line")]));
} }));
            match t56_result {
                Ok(()) => {}
                Err(t57_exc) => {
                    let t57_exc = match t57_exc.downcast::<Value>() {
                        Ok(boxed) => *boxed,
                        Err(payload) => std::panic::resume_unwind(payload),
                    };
                    let mut t58_matched = false;
                    if !t58_matched && py_exc_matches(&t57_exc, &py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError")) {
                        t58_matched = true;
                        py_current_exc_push(t57_exc.clone());
                        let t59_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_key = v_key.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": map_values のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の値を数値に変換できません"]))]));
} }));
                        py_current_exc_pop();
                        if let Err(payload) = t59_hresult {
                            std::panic::resume_unwind(payload);
                        }
                    }
                    if !t58_matched {
                        py_raise_value(t57_exc);
                    }
                }
            }
        } else {
            if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("str")])))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": map_values のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の値は文字列で書いてください"]))]));
            }
            if py_truthy(&v_bool(py_eq(&cell_load(&v_operation, "operation"), &v_str("upper")))) {
                py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"), &py_call_method_no_kw(&cell_load(&v_value, "value"), "upper", &[]));
            } else {
                if py_truthy(&v_bool(py_eq(&cell_load(&v_operation, "operation"), &v_str("lower")))) {
                    py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"), &py_call_method_no_kw(&cell_load(&v_value, "value"), "lower", &[]));
                } else {
                    py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"), &py_call_method_no_kw(&cell_load(&v_value, "value"), "strip", &[]));
                }
            }
        }
    }
}
return cell_load(&v_result, "result");
})), ("_filter_type_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t60_bound = py_bind("_filter_type_builtin", &["target", "type_name", "line"], vec![], &[], vec![], args, kwargs);
let v_target = cell(t60_bound[0].clone());
let v_type_name = cell(t60_bound[1].clone());
let v_line = cell(t60_bound[2].clone());
let v_self = cell(self_value.clone());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(!py_contains(&v_tuple(vec![v_str("数値"), v_str("文字列"), v_str("真偽値"), v_str("リスト"), v_str("辞書")]), &cell_load(&v_type_name, "type_name")))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": filter_type の型は \"数値\" / \"文字列\" / \"真偽値\" / \"リスト\" / \"辞書\" のどれかで書いてください"]))]));
}
return { let v_target = v_target.clone(); let v_self = v_self.clone(); let v_type_name = v_type_name.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let result = v_dict();
    let t61_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_target, "target"), "items", &[]));
    loop {
        let Some(t62_item) = py_iter_next(&t61_iter) else { break; };
        let t63_unpack = py_unpack(&t62_item, 2);
        cell_store(&v_key, t63_unpack[0].clone());
        cell_store(&v_value, t63_unpack[1].clone());
        if py_truthy(&v_bool(py_eq(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_type_builtin", &[v_str("type_of"), cell_load(&v_value, "value")]), &cell_load(&v_type_name, "type_name")))) {
            py_dict_set(&result, &cell_load(&v_key, "key"), &cell_load(&v_value, "value"));
        }
    }
    result
} };
})), ("_rename_keys_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t64_bound = py_bind("_rename_keys_builtin", &["target", "mapping_value", "line"], vec![], &[], vec![], args, kwargs);
let v_target = cell(t64_bound[0].clone());
let v_mapping_value = cell(t64_bound[1].clone());
let v_line = cell(t64_bound[2].clone());
let v_self = cell(self_value.clone());
let v_key = cell(v_unbound());
let v_mapping = cell(v_unbound());
let v_new_key = cell(v_unbound());
let v_old_key = cell(v_unbound());
let v_result = cell(v_unbound());
let v_value = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_mapping, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_dict", &[cell_load(&v_mapping_value, "mapping_value"), cell_load(&v_line, "line"), v_str("rename_keys")]));
let t65_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_mapping, "mapping"), "items", &[]));
loop {
    let Some(t67_item) = py_iter_next(&t65_iter) else { break; };
    let t68_unpack = py_unpack(&t67_item, 2);
    cell_store(&v_old_key, t68_unpack[0].clone());
    cell_store(&v_new_key, t68_unpack[1].clone());
    if py_truthy(&v_bool(!py_contains(&cell_load(&v_target, "target"), &cell_load(&v_old_key, "old_key")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": キー '", &py_fstr_value(&cell_load(&v_old_key, "old_key"), 0, ""), "' は辞書にありません", &py_fstr_value(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict._suggestion"), "_suggestion"), &[cell_load(&v_old_key, "old_key"), cell_load(&v_target, "target")]), 0, "")]))]));
    }
    if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_new_key, "new_key"), py_builtin("str")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": rename_keys のキー '", &py_fstr_value(&cell_load(&v_old_key, "old_key"), 0, ""), "' の新しい名前は文字列で書いてください"]))]));
    }
}
cell_store(&v_result, py_dict_literal(vec![]));
let t69_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_target, "target"), "items", &[]));
loop {
    let Some(t71_item) = py_iter_next(&t69_iter) else { break; };
    let t72_unpack = py_unpack(&t71_item, 2);
    cell_store(&v_key, t72_unpack[0].clone());
    cell_store(&v_value, t72_unpack[1].clone());
    cell_store(&v_new_key, py_call_method_no_kw(&cell_load(&v_mapping, "mapping"), "get", &[cell_load(&v_key, "key"), cell_load(&v_key, "key")]));
    if py_truthy(&v_bool(py_contains(&cell_load(&v_result, "result"), &cell_load(&v_new_key, "new_key")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": rename_keys の新しいキー '", &py_fstr_value(&cell_load(&v_new_key, "new_key"), 0, ""), "' が重なっています"]))]));
    }
    py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_new_key, "new_key"), &cell_load(&v_value, "value"));
}
return cell_load(&v_result, "result");
})), ("_get_path_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t73_bound = py_bind("_get_path_builtin", &["name", "target", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t73_bound[0].clone());
let v_target = cell(t73_bound[1].clone());
let v_values = cell(t73_bound[2].clone());
let v_line = cell(t73_bound[3].clone());
let v_self = cell(self_value.clone());
let v_current = cell(v_unbound());
let v_index = cell(v_unbound());
let v_key = cell(v_unbound());
let v_path = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_path, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_path, "path"), py_builtin("list")]))), { let v_path = v_path.clone(); move || v_bool(!py_truthy(&cell_load(&v_path, "path"))) })) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のパスは空でない文字列のリストで書いてください"]))]));
}
let t74_iter = py_iterate(&py_call(&py_builtin("enumerate"), &[cell_load(&v_path, "path")], &py_kwargs(vec![(Some("start"), v_int(1))])));
loop {
    let Some(t76_item) = py_iter_next(&t74_iter) else { break; };
    let t77_unpack = py_unpack(&t76_item, 2);
    cell_store(&v_index, t77_unpack[0].clone());
    cell_store(&v_key, t77_unpack[1].clone());
    if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_key, "key"), py_builtin("str")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のパスの ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 番目は文字列で書いてください"]))]));
    }
}
cell_store(&v_current, cell_load(&v_target, "target"));
let t78_iter = py_iterate(&cell_load(&v_path, "path"));
loop {
    let Some(t80_item) = py_iter_next(&t78_iter) else { break; };
    cell_store(&v_key, t80_item);
    if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_current, "current"), py_builtin("dict")]))), { let v_key = v_key.clone(); let v_current = v_current.clone(); move || v_bool(!py_contains(&cell_load(&v_current, "current"), &cell_load(&v_key, "key"))) })) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("get_path_or")))) {
            return py_subscript(&cell_load(&v_values, "values"), &v_int(2));
        }
        if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_current, "current"), py_builtin("dict")])))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の手前は辞書ではありません"]))]));
        }
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": キー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' は辞書にありません", &py_fstr_value(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict._suggestion"), "_suggestion"), &[cell_load(&v_key, "key"), cell_load(&v_target, "target")]), 0, "")]))]));
    }
    cell_store(&v_current, py_subscript(&cell_load(&v_current, "current"), &cell_load(&v_key, "key")));
}
return cell_load(&v_current, "current");
})), ("_zip_dict_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t81_bound = py_bind("_zip_dict_builtin", &["values", "line"], vec![], &[], vec![], args, kwargs);
let v_values = cell(t81_bound[0].clone());
let v_line = cell(t81_bound[1].clone());
let v_self = cell(self_value.clone());
let v_index = cell(v_unbound());
let v_items = cell(v_unbound());
let v_key = cell(v_unbound());
let v_keys = cell(v_unbound());
let v_result = cell(v_unbound());
let v_value = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_keys, py_subscript(&cell_load(&v_values, "values"), &v_int(0)));
cell_store(&v_items, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_list", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), v_str("zip_dict")]));
if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_keys, "keys"), py_builtin("list")])))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": zip_dict のキーは文字列のリストで書いてください"]))]));
}
let t82_iter = py_iterate(&py_call(&py_builtin("enumerate"), &[cell_load(&v_keys, "keys")], &py_kwargs(vec![(Some("start"), v_int(1))])));
loop {
    let Some(t84_item) = py_iter_next(&t82_iter) else { break; };
    let t85_unpack = py_unpack(&t84_item, 2);
    cell_store(&v_index, t85_unpack[0].clone());
    cell_store(&v_key, t85_unpack[1].clone());
    if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_key, "key"), py_builtin("str")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": zip_dict のキーの ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 番目は文字列で書いてください"]))]));
    }
}
if py_truthy(&v_bool(!py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_keys, "keys")]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")])))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": zip_dict のキーと値は同じ長さで書いてください（", &py_fstr_value(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_keys, "keys")]), 0, ""), " 個と ", &py_fstr_value(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")]), 0, ""), " 個です）"]))]));
}
cell_store(&v_result, py_dict_literal(vec![]));
let t86_iter = py_iterate(&py_call(&py_builtin("zip"), &[cell_load(&v_keys, "keys"), cell_load(&v_items, "items")], &py_kwargs(vec![(Some("strict"), v_bool(true))])));
loop {
    let Some(t88_item) = py_iter_next(&t86_iter) else { break; };
    let t89_unpack = py_unpack(&t88_item, 2);
    cell_store(&v_key, t89_unpack[0].clone());
    cell_store(&v_value, t89_unpack[1].clone());
    if py_truthy(&v_bool(py_contains(&cell_load(&v_result, "result"), &cell_load(&v_key, "key")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": zip_dict のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' が重なっています"]))]));
    }
    py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"), &cell_load(&v_value, "value"));
}
return cell_load(&v_result, "result");
})), ("_dict_expansion3_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t90_bound = py_bind("_dict_expansion3_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t90_bound[0].clone());
let v_values = cell(t90_bound[1].clone());
let v_line = cell(t90_bound[2].clone());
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
let _py_depth = PyDepthGuard::enter();
cell_store(&v_target, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_dict", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("sum_values"), v_str("average_values"), v_str("scale_values")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_numbers, py_call_method_no_kw(&cell_load(&v_self, "self"), "_numeric_dict_values", &[cell_load(&v_target, "target"), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("sum_values")))) {
        return py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[py_call_method_no_kw(&cell_load(&v_numbers, "numbers"), "values", &[])]);
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("average_values")))) {
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_numbers, "numbers")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 空の辞書の平均は求められません"]))]));
        }
        return py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[py_call_method_no_kw(&cell_load(&v_numbers, "numbers"), "values", &[])]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_numbers, "numbers")]));
    }
    cell_store(&v_factor, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
    if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict._is_number"), "_is_number"), &[cell_load(&v_factor, "factor")]))), { let v_factor = v_factor.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_dict.math"), "math"), "isfinite", &[cell_load(&v_factor, "factor")]))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": scale_values の倍率は有限の数値で書いてください"]))]));
    }
    return { let v_numbers = v_numbers.clone(); let v_factor = v_factor.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let result = v_dict();
    let t91_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_numbers, "numbers"), "items", &[]));
    loop {
        let Some(t92_item) = py_iter_next(&t91_iter) else { break; };
        let t93_unpack = py_unpack(&t92_item, 2);
        cell_store(&v_key, t93_unpack[0].clone());
        cell_store(&v_value, t93_unpack[1].clone());
        py_dict_set(&result, &cell_load(&v_key, "key"), &py_bin_op("*", &cell_load(&v_value, "value"), &cell_load(&v_factor, "factor")));
    }
    result
} };
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("min_entry"), v_str("max_entry")]), &cell_load(&v_name, "name")))) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_extreme_entry_builtin", &[cell_load(&v_name, "name"), cell_load(&v_target, "target"), cell_load(&v_line, "line")]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("type_counts")))) {
    cell_store(&v_counts, py_dict_literal(vec![]));
    let t94_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_target, "target"), "values", &[]));
    loop {
        let Some(t96_item) = py_iter_next(&t94_iter) else { break; };
        cell_store(&v_value, t96_item);
        cell_store(&v_type_name, py_call_method_no_kw(&cell_load(&v_self, "self"), "_type_builtin", &[v_str("type_of"), cell_load(&v_value, "value")]));
        py_set_item(&cell_load(&v_counts, "counts"), &cell_load(&v_type_name, "type_name"), &py_bin_op("+", &py_call_method_no_kw(&cell_load(&v_counts, "counts"), "get", &[cell_load(&v_type_name, "type_name"), v_int(0)]), &v_int(1)));
    }
    return cell_load(&v_counts, "counts");
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("common_keys"), v_str("diff_keys"), v_str("changed_keys"), v_str("deep_merge")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_other, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_dict", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("common_keys")))) {
        return { let v_target = v_target.clone(); let v_other = v_other.clone(); {
    let v_key = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t97_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t98_item) = py_iter_next(&t97_iter) else { break; };
        cell_store(&v_key, t98_item);
        if py_truthy(&v_bool(py_contains(&cell_load(&v_other, "other"), &cell_load(&v_key, "key")))) {
            items.push(cell_load(&v_key, "key"));
        }
    }
    v_list(items)
} };
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("diff_keys")))) {
        return { let v_target = v_target.clone(); let v_other = v_other.clone(); {
    let v_key = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t99_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t100_item) = py_iter_next(&t99_iter) else { break; };
        cell_store(&v_key, t100_item);
        if py_truthy(&v_bool(!py_contains(&cell_load(&v_other, "other"), &cell_load(&v_key, "key")))) {
            items.push(cell_load(&v_key, "key"));
        }
    }
    v_list(items)
} };
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("changed_keys")))) {
        return { let v_target = v_target.clone(); let v_other = v_other.clone(); let v_self = v_self.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t101_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_target, "target"), "items", &[]));
    loop {
        let Some(t102_item) = py_iter_next(&t101_iter) else { break; };
        let t103_unpack = py_unpack(&t102_item, 2);
        cell_store(&v_key, t103_unpack[0].clone());
        cell_store(&v_value, t103_unpack[1].clone());
        if py_truthy(&py_and(&v_bool(py_contains(&cell_load(&v_other, "other"), &cell_load(&v_key, "key"))), { let v_self = v_self.clone(); let v_value = v_value.clone(); let v_other = v_other.clone(); let v_key = v_key.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_equal", &[cell_load(&v_value, "value"), py_subscript(&cell_load(&v_other, "other"), &cell_load(&v_key, "key")), py_call_no_kw(&py_builtin("set"), &[])]))) })) {
            items.push(cell_load(&v_key, "key"));
        }
    }
    v_list(items)
} };
    }
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_deep_merge_dicts", &[cell_load(&v_target, "target"), cell_load(&v_other, "other")]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("flatten_dict")))) {
    cell_store(&v_separator, py_cond(py_truthy(&v_bool(py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_values, "values")]), &v_int(2)))), { let v_values = v_values.clone(); move || py_subscript(&cell_load(&v_values, "values"), &v_int(1)) }, move || v_str(".")));
    if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_separator, "separator"), py_builtin("str")]))), { let v_separator = v_separator.clone(); move || v_bool(!py_truthy(&cell_load(&v_separator, "separator"))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": flatten_dict の区切りは空でない文字列で書いてください"]))]));
    }
    cell_store(&v_result, py_dict_literal(vec![]));
    let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_flatten_dict_into", &[cell_load(&v_target, "target"), v_str(""), cell_load(&v_separator, "separator"), cell_load(&v_result, "result"), cell_load(&v_line, "line")]);
    return cell_load(&v_result, "result");
}
cell_store(&v_prefix, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_prefix, "prefix"), py_builtin("str")])))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": prefix_keys の接頭辞は文字列で書いてください"]))]));
}
return { let v_target = v_target.clone(); let v_prefix = v_prefix.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let result = v_dict();
    let t104_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_target, "target"), "items", &[]));
    loop {
        let Some(t105_item) = py_iter_next(&t104_iter) else { break; };
        let t106_unpack = py_unpack(&t105_item, 2);
        cell_store(&v_key, t106_unpack[0].clone());
        cell_store(&v_value, t106_unpack[1].clone());
        py_dict_set(&result, &py_bin_op("+", &cell_load(&v_prefix, "prefix"), &cell_load(&v_key, "key")), &cell_load(&v_value, "value"));
    }
    result
} };
})), ("_dict_expansion4_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t107_bound = py_bind("_dict_expansion4_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t107_bound[0].clone());
let v_values = cell(t107_bound[1].clone());
let v_line = cell(t107_bound[2].clone());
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
let _py_depth = PyDepthGuard::enter();
cell_store(&v_target, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_dict", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("map_keys")))) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_map_keys_builtin", &[cell_load(&v_target, "target"), py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line")]);
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("suffix_keys"), v_str("strip_key_prefix")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_affix, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
    cell_store(&v_label, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("suffix_keys")))), move || v_str("接尾辞"), move || v_str("接頭辞")));
    if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_affix, "affix"), py_builtin("str")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の", &py_fstr_value(&cell_load(&v_label, "label"), 0, ""), "は文字列で書いてください"]))]));
    }
    cell_store(&v_result, py_dict_literal(vec![]));
    let t108_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_target, "target"), "items", &[]));
    loop {
        let Some(t110_item) = py_iter_next(&t108_iter) else { break; };
        let t111_unpack = py_unpack(&t110_item, 2);
        cell_store(&v_key, t111_unpack[0].clone());
        cell_store(&v_value, t111_unpack[1].clone());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("suffix_keys")))) {
            cell_store(&v_new_key, py_bin_op("+", &cell_load(&v_key, "key"), &cell_load(&v_affix, "affix")));
        } else {
            if py_truthy(&py_and(&cell_load(&v_affix, "affix"), { let v_key = v_key.clone(); let v_affix = v_affix.clone(); move || py_call_method_no_kw(&cell_load(&v_key, "key"), "startswith", &[cell_load(&v_affix, "affix")]) })) {
                cell_store(&v_new_key, py_subscript(&cell_load(&v_key, "key"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_call_no_kw(&py_builtin("len"), &[cell_load(&v_affix, "affix")]), stop: v_none(), step: v_none() }))));
                if py_truthy(&v_bool(!py_truthy(&cell_load(&v_new_key, "new_key")))) {
                    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": strip_key_prefix のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' は接頭辞だけのキーです"]))]));
                }
            } else {
                cell_store(&v_new_key, cell_load(&v_key, "key"));
            }
        }
        if py_truthy(&v_bool(py_contains(&cell_load(&v_result, "result"), &cell_load(&v_new_key, "new_key")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の新しいキー '", &py_fstr_value(&cell_load(&v_new_key, "new_key"), 0, ""), "' が重なっています"]))]));
        }
        py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_new_key, "new_key"), &cell_load(&v_value, "value"));
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("unflatten_dict")))) {
    cell_store(&v_separator, py_cond(py_truthy(&v_bool(py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_values, "values")]), &v_int(2)))), { let v_values = v_values.clone(); move || py_subscript(&cell_load(&v_values, "values"), &v_int(1)) }, move || v_str(".")));
    if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_separator, "separator"), py_builtin("str")]))), { let v_separator = v_separator.clone(); move || v_bool(!py_truthy(&cell_load(&v_separator, "separator"))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": unflatten_dict の区切りは空でない文字列で書いてください"]))]));
    }
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_unflatten_dict", &[cell_load(&v_target, "target"), cell_load(&v_separator, "separator"), cell_load(&v_line, "line")]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("value_counts")))) {
    cell_store(&v_counts, py_dict_literal(vec![]));
    let t112_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_target, "target"), "items", &[]));
    loop {
        let Some(t114_item) = py_iter_next(&t112_iter) else { break; };
        let t115_unpack = py_unpack(&t114_item, 2);
        cell_store(&v_key, t115_unpack[0].clone());
        cell_store(&v_value, t115_unpack[1].clone());
        if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("str")])))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": value_counts のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の値は文字列で書いてください"]))]));
        }
        py_set_item(&cell_load(&v_counts, "counts"), &cell_load(&v_value, "value"), &py_bin_op("+", &py_call_method_no_kw(&cell_load(&v_counts, "counts"), "get", &[cell_load(&v_value, "value"), v_int(0)]), &v_int(1)));
    }
    return cell_load(&v_counts, "counts");
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("median_values"), v_str("product_values")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_numbers, py_call_method_no_kw(&cell_load(&v_self, "self"), "_numeric_dict_values", &[cell_load(&v_target, "target"), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("product_values")))) {
        cell_store(&v_product, v_int(1));
        let t116_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_numbers, "numbers"), "values", &[]));
        loop {
            let Some(t118_item) = py_iter_next(&t116_iter) else { break; };
            cell_store(&v_value, t118_item);
            cell_store(&v_product, py_aug_assign("*", &cell_load(&v_product, "product"), &cell_load(&v_value, "value")));
        }
        if py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_product, "product"), py_builtin("float")]), { let v_product = v_product.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_dict.math"), "math"), "isfinite", &[cell_load(&v_product, "product")]))) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": product_values の結果が大きすぎます"]))]));
        }
        return cell_load(&v_product, "product");
    }
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_numbers, "numbers")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 空の辞書の中央値は求められません"]))]));
    }
    cell_store(&v_ordered, py_call_no_kw(&py_builtin("sorted"), &[py_call_method_no_kw(&cell_load(&v_numbers, "numbers"), "values", &[])]));
    cell_store(&v_middle, py_bin_op("//", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_ordered, "ordered")]), &v_int(2)));
    if py_truthy(&py_bin_op("%", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_ordered, "ordered")]), &v_int(2))) {
        return py_subscript(&cell_load(&v_ordered, "ordered"), &cell_load(&v_middle, "middle"));
    }
    return py_bin_op("/", &py_bin_op("+", &py_subscript(&cell_load(&v_ordered, "ordered"), &py_bin_op("-", &cell_load(&v_middle, "middle"), &v_int(1))), &py_subscript(&cell_load(&v_ordered, "ordered"), &cell_load(&v_middle, "middle"))), &v_int(2));
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("top_entries"), v_str("bottom_entries")]), &cell_load(&v_name, "name")))) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_ranked_entries_builtin", &[cell_load(&v_name, "name"), cell_load(&v_target, "target"), py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line")]);
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("has_path"), v_str("set_path"), v_str("remove_path")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_path, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_path_keys", &[cell_load(&v_name, "name"), py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line")]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("has_path")))) {
        cell_store(&v_current, cell_load(&v_target, "target"));
        let t119_iter = py_iterate(&cell_load(&v_path, "path"));
        loop {
            let Some(t121_item) = py_iter_next(&t119_iter) else { break; };
            cell_store(&v_key, t121_item);
            if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_current, "current"), py_builtin("dict")]))), { let v_key = v_key.clone(); let v_current = v_current.clone(); move || v_bool(!py_contains(&cell_load(&v_current, "current"), &cell_load(&v_key, "key"))) })) {
                return v_bool(false);
            }
            cell_store(&v_current, py_subscript(&cell_load(&v_current, "current"), &cell_load(&v_key, "key")));
        }
        return v_bool(true);
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("set_path")))) {
        return py_call_method_no_kw(&cell_load(&v_self, "self"), "_set_path_dict", &[cell_load(&v_target, "target"), cell_load(&v_path, "path"), py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line")]);
    }
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_remove_path_dict", &[cell_load(&v_target, "target"), cell_load(&v_path, "path"), cell_load(&v_line, "line")]);
}
cell_store(&v_other, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_dict", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
return py_dict_literal(vec![(Some(v_str("added")), { let v_other = v_other.clone(); let v_target = v_target.clone(); {
    let v_key = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t122_iter = py_iterate(&cell_load(&v_other, "other"));
    loop {
        let Some(t123_item) = py_iter_next(&t122_iter) else { break; };
        cell_store(&v_key, t123_item);
        if py_truthy(&v_bool(!py_contains(&cell_load(&v_target, "target"), &cell_load(&v_key, "key")))) {
            items.push(cell_load(&v_key, "key"));
        }
    }
    v_list(items)
} }), (Some(v_str("removed")), { let v_target = v_target.clone(); let v_other = v_other.clone(); {
    let v_key = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t124_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t125_item) = py_iter_next(&t124_iter) else { break; };
        cell_store(&v_key, t125_item);
        if py_truthy(&v_bool(!py_contains(&cell_load(&v_other, "other"), &cell_load(&v_key, "key")))) {
            items.push(cell_load(&v_key, "key"));
        }
    }
    v_list(items)
} }), (Some(v_str("changed")), { let v_target = v_target.clone(); let v_other = v_other.clone(); let v_self = v_self.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t126_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_target, "target"), "items", &[]));
    loop {
        let Some(t127_item) = py_iter_next(&t126_iter) else { break; };
        let t128_unpack = py_unpack(&t127_item, 2);
        cell_store(&v_key, t128_unpack[0].clone());
        cell_store(&v_value, t128_unpack[1].clone());
        if py_truthy(&py_and(&v_bool(py_contains(&cell_load(&v_other, "other"), &cell_load(&v_key, "key"))), { let v_self = v_self.clone(); let v_value = v_value.clone(); let v_other = v_other.clone(); let v_key = v_key.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_equal", &[cell_load(&v_value, "value"), py_subscript(&cell_load(&v_other, "other"), &cell_load(&v_key, "key")), py_call_no_kw(&py_builtin("set"), &[])]))) })) {
            items.push(cell_load(&v_key, "key"));
        }
    }
    v_list(items)
} })]);
})), ("_dict_expansion5_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t129_bound = py_bind("_dict_expansion5_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t129_bound[0].clone());
let v_values = cell(t129_bound[1].clone());
let v_line = cell(t129_bound[2].clone());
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
let _py_depth = PyDepthGuard::enter();
cell_store(&v_target, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_dict", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("reverse_dict")))) {
    return py_call_no_kw(&py_builtin("dict"), &[py_call_no_kw(&py_builtin("reversed"), &[py_call_no_kw(&py_builtin("list"), &[py_call_method_no_kw(&cell_load(&v_target, "target"), "items", &[])])])]);
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("take_entries"), v_str("drop_entries")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_count, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("個数")]));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の個数は 0 以上で書いてください"]))]));
    }
    cell_store(&v_items, py_call_no_kw(&py_builtin("list"), &[py_call_method_no_kw(&cell_load(&v_target, "target"), "items", &[])]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("take_entries")))) {
        return py_call_no_kw(&py_builtin("dict"), &[py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_count, "count"), step: v_none() })))]);
    }
    return py_call_no_kw(&py_builtin("dict"), &[py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_count, "count"), stop: v_none(), step: v_none() })))]);
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("filter_key_prefix"), v_str("filter_key_suffix"), v_str("strip_key_suffix")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_affix, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
    cell_store(&v_label, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("filter_key_prefix")))), move || v_str("接頭辞"), move || v_str("接尾辞")));
    if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_affix, "affix"), py_builtin("str")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の", &py_fstr_value(&cell_load(&v_label, "label"), 0, ""), "は文字列で書いてください"]))]));
    }
    cell_store(&v_result, py_dict_literal(vec![]));
    let t130_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_target, "target"), "items", &[]));
    loop {
        let Some(t132_item) = py_iter_next(&t130_iter) else { break; };
        let t133_unpack = py_unpack(&t132_item, 2);
        cell_store(&v_key, t133_unpack[0].clone());
        cell_store(&v_value, t133_unpack[1].clone());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("filter_key_prefix")))) {
            if py_truthy(&py_call_method_no_kw(&cell_load(&v_key, "key"), "startswith", &[cell_load(&v_affix, "affix")])) {
                py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"), &cell_load(&v_value, "value"));
            }
        } else {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("filter_key_suffix")))) {
                if py_truthy(&py_call_method_no_kw(&cell_load(&v_key, "key"), "endswith", &[cell_load(&v_affix, "affix")])) {
                    py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"), &cell_load(&v_value, "value"));
                }
            } else {
                if py_truthy(&py_and(&cell_load(&v_affix, "affix"), { let v_key = v_key.clone(); let v_affix = v_affix.clone(); move || py_call_method_no_kw(&cell_load(&v_key, "key"), "endswith", &[cell_load(&v_affix, "affix")]) })) {
                    cell_store(&v_new_key, py_subscript(&cell_load(&v_key, "key"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_unary("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_affix, "affix")])), step: v_none() }))));
                    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_new_key, "new_key")))) {
                        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": strip_key_suffix のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' は接尾辞だけのキーです"]))]));
                    }
                } else {
                    cell_store(&v_new_key, cell_load(&v_key, "key"));
                }
                if py_truthy(&v_bool(py_contains(&cell_load(&v_result, "result"), &cell_load(&v_new_key, "new_key")))) {
                    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": strip_key_suffix の新しいキー '", &py_fstr_value(&cell_load(&v_new_key, "new_key"), 0, ""), "' が重なっています"]))]));
                }
                py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_new_key, "new_key"), &cell_load(&v_value, "value"));
            }
        }
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("keys_by_value")))) {
    cell_store(&v_grouped, py_dict_literal(vec![]));
    let t134_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_target, "target"), "items", &[]));
    loop {
        let Some(t136_item) = py_iter_next(&t134_iter) else { break; };
        let t137_unpack = py_unpack(&t136_item, 2);
        cell_store(&v_key, t137_unpack[0].clone());
        cell_store(&v_value, t137_unpack[1].clone());
        if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("str")])))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": keys_by_value のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の値は文字列で書いてください"]))]));
        }
        let _ = py_call_method_no_kw(&py_call_method_no_kw(&cell_load(&v_grouped, "grouped"), "setdefault", &[cell_load(&v_value, "value"), v_list(vec![])]), "append", &[cell_load(&v_key, "key")]);
    }
    return cell_load(&v_grouped, "grouped");
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("add_dicts"), v_str("subtract_dicts")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_left, py_call_method_no_kw(&cell_load(&v_self, "self"), "_numeric_dict_values", &[cell_load(&v_target, "target"), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    cell_store(&v_other, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_dict", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    cell_store(&v_right, py_call_method_no_kw(&cell_load(&v_self, "self"), "_numeric_dict_values", &[cell_load(&v_other, "other"), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    cell_store(&v_result, py_dict_literal(vec![]));
    let t138_iter = py_iterate(&v_list(py_arg_list(vec![ArgPart::Star(cell_load(&v_left, "left")), ArgPart::Star({ let v_right = v_right.clone(); let v_left = v_left.clone(); {
    let v_k = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_right, "right")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t140_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_k = v_k.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t140_pull = t140_pull.clone(); let v_right = v_right.clone(); let v_left = v_left.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t141_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t141_item) = t141_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_k, t141_item);
                if !(py_truthy(&v_bool(!py_contains(&cell_load(&v_left, "left"), &cell_load(&v_k, "k"))))) { continue; }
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
        let Some(t142_item) = py_iter_next(&t138_iter) else { break; };
        cell_store(&v_key, t142_item);
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("add_dicts")))) {
            cell_store(&v_total, py_bin_op("+", &py_call_method_no_kw(&cell_load(&v_left, "left"), "get", &[cell_load(&v_key, "key"), v_int(0)]), &py_call_method_no_kw(&cell_load(&v_right, "right"), "get", &[cell_load(&v_key, "key"), v_int(0)])));
        } else {
            cell_store(&v_total, py_bin_op("-", &py_call_method_no_kw(&cell_load(&v_left, "left"), "get", &[cell_load(&v_key, "key"), v_int(0)]), &py_call_method_no_kw(&cell_load(&v_right, "right"), "get", &[cell_load(&v_key, "key"), v_int(0)])));
        }
        if py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_total, "total"), py_builtin("float")]), { let v_total = v_total.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_dict.math"), "math"), "isfinite", &[cell_load(&v_total, "total")]))) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の結果が大きすぎます"]))]));
        }
        py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"), &cell_load(&v_total, "total"));
    }
    return cell_load(&v_result, "result");
}
cell_store(&v_numbers, py_call_method_no_kw(&cell_load(&v_self, "self"), "_numeric_dict_values", &[cell_load(&v_target, "target"), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("normalize_values")))) {
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_numbers, "numbers")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 空の辞書は割合に直せません"]))]));
    }
    let t143_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_numbers, "numbers"), "items", &[]));
    loop {
        let Some(t145_item) = py_iter_next(&t143_iter) else { break; };
        let t146_unpack = py_unpack(&t145_item, 2);
        cell_store(&v_key, t146_unpack[0].clone());
        cell_store(&v_value, t146_unpack[1].clone());
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": normalize_values のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の値は 0 以上で書いてください"]))]));
        }
    }
    cell_store(&v_total, py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[py_call_method_no_kw(&cell_load(&v_numbers, "numbers"), "values", &[])]));
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_dict.math"), "math"), "isfinite", &[cell_load(&v_total, "total")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": normalize_values の合計が大きすぎます"]))]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_total, "total"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 合計が 0 の辞書は割合に直せません"]))]));
    }
    return { let v_numbers = v_numbers.clone(); let v_total = v_total.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let result = v_dict();
    let t147_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_numbers, "numbers"), "items", &[]));
    loop {
        let Some(t148_item) = py_iter_next(&t147_iter) else { break; };
        let t149_unpack = py_unpack(&t148_item, 2);
        cell_store(&v_key, t149_unpack[0].clone());
        cell_store(&v_value, t149_unpack[1].clone());
        py_dict_set(&result, &cell_load(&v_key, "key"), &py_bin_op("/", &cell_load(&v_value, "value"), &cell_load(&v_total, "total")));
    }
    result
} };
}
if py_truthy(&v_bool(!py_truthy(&cell_load(&v_numbers, "numbers")))) {
    cell_store(&v_labels, py_dict_literal(vec![(Some(v_str("range_values")), v_str("値の幅")), (Some(v_str("variance_values")), v_str("分散")), (Some(v_str("stddev_values")), v_str("標準偏差"))]));
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 空の辞書の", &py_fstr_value(&py_subscript(&cell_load(&v_labels, "labels"), &cell_load(&v_name, "name")), 0, ""), "は求められません"]))]));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("range_values")))) {
    cell_store(&v_width, py_bin_op("-", &py_call_no_kw(&py_builtin("max"), &[py_call_method_no_kw(&cell_load(&v_numbers, "numbers"), "values", &[])]), &py_call_no_kw(&py_builtin("min"), &[py_call_method_no_kw(&cell_load(&v_numbers, "numbers"), "values", &[])])));
    if py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_width, "width"), py_builtin("float")]), { let v_width = v_width.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_dict.math"), "math"), "isfinite", &[cell_load(&v_width, "width")]))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": range_values の結果が大きすぎます"]))]));
    }
    return cell_load(&v_width, "width");
}
cell_store(&v_mean, py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[py_call_method_no_kw(&cell_load(&v_numbers, "numbers"), "values", &[])]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_numbers, "numbers")])));
cell_store(&v_variance, py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_numbers = v_numbers.clone(); let v_mean = v_mean.clone(); {
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_method_no_kw(&cell_load(&v_numbers, "numbers"), "values", &[])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t150_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t150_pull = t150_pull.clone(); let v_numbers = v_numbers.clone(); let v_mean = v_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t151_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t151_item) = t151_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_value, t151_item);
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
} }]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_numbers, "numbers")])));
if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_dict.math"), "math"), "isfinite", &[cell_load(&v_variance, "variance")])))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("variance_values")))) {
    return cell_load(&v_variance, "variance");
}
return py_call_method_no_kw(&py_load_global(&g_get("_evaluator_dict.math"), "math"), "sqrt", &[cell_load(&v_variance, "variance")]);
})), ("_dict_expansion6_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t152_bound = py_bind("_dict_expansion6_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t152_bound[0].clone());
let v_values = cell(t152_bound[1].clone());
let v_line = cell(t152_bound[2].clone());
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
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("dict_from_keys")))) {
    cell_store(&v_keys, py_subscript(&cell_load(&v_values, "values"), &v_int(0)));
    if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_keys, "keys"), py_builtin("list")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": dict_from_keys のキーは文字列のリストで書いてください"]))]));
    }
    cell_store(&v_result, py_dict_literal(vec![]));
    let t153_iter = py_iterate(&py_call(&py_builtin("enumerate"), &[cell_load(&v_keys, "keys")], &py_kwargs(vec![(Some("start"), v_int(1))])));
    loop {
        let Some(t155_item) = py_iter_next(&t153_iter) else { break; };
        let t156_unpack = py_unpack(&t155_item, 2);
        cell_store(&v_index, t156_unpack[0].clone());
        cell_store(&v_key, t156_unpack[1].clone());
        if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_key, "key"), py_builtin("str")])))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": dict_from_keys のキーの ", &py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " 番目は文字列で書いてください"]))]));
        }
        if py_truthy(&v_bool(py_contains(&cell_load(&v_result, "result"), &cell_load(&v_key, "key")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": dict_from_keys のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' が重なっています"]))]));
        }
        py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"), &py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
    }
    return cell_load(&v_result, "result");
}
cell_store(&v_target, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_dict", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("take_last_entries"), v_str("drop_last_entries")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_count, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("個数")]));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の個数は 0 以上で書いてください"]))]));
    }
    cell_store(&v_items, py_call_no_kw(&py_builtin("list"), &[py_call_method_no_kw(&cell_load(&v_target, "target"), "items", &[])]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("take_last_entries")))) {
        return py_call_no_kw(&py_builtin("dict"), &[py_cond(py_truthy(&cell_load(&v_count, "count")), { let v_items = v_items.clone(); let v_count = v_count.clone(); move || py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_unary("-", &cell_load(&v_count, "count")), stop: v_none(), step: v_none() }))) }, move || v_list(vec![]))]);
    }
    return py_call_no_kw(&py_builtin("dict"), &[py_cond(py_truthy(&cell_load(&v_count, "count")), { let v_items = v_items.clone(); let v_count = v_count.clone(); move || py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_unary("-", &cell_load(&v_count, "count")), step: v_none() }))) }, { let v_items = v_items.clone(); move || cell_load(&v_items, "items") })]);
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_entry"), v_str("last_entry"), v_str("entry_at")]), &cell_load(&v_name, "name")))) {
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_target, "target")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 空の辞書の", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), "は取り出せません"]))]));
    }
    cell_store(&v_items, py_call_no_kw(&py_builtin("list"), &[py_call_method_no_kw(&cell_load(&v_target, "target"), "items", &[])]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("entry_at")))) {
        cell_store(&v_index, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("位置")]));
        if py_truthy(&v_bool(!py_truthy(&{
    let t157_cmp = v_int(0);
    let mut t158_cmp_result = true;
    let t159_cmp = if t158_cmp_result { cell_load(&v_index, "index") } else { v_none() };
    if t158_cmp_result && !py_compare_op("<=", &t157_cmp, &t159_cmp) { t158_cmp_result = false; }
    let t160_cmp = if t158_cmp_result { py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")]) } else { v_none() };
    if t158_cmp_result && !py_compare_op("<", &t159_cmp, &t160_cmp) { t158_cmp_result = false; }
    v_bool(t158_cmp_result)
}))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": entry_at の位置は 0 から ", &py_fstr_value(&py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")]), &v_int(1)), 0, ""), " までで書いてください"]))]));
        }
        let t161_unpack = py_unpack(&py_subscript(&cell_load(&v_items, "items"), &cell_load(&v_index, "index")), 2);
        cell_store(&v_key, t161_unpack[0].clone());
        cell_store(&v_value, t161_unpack[1].clone());
    } else {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("first_entry")))) {
            let t162_unpack = py_unpack(&py_subscript(&cell_load(&v_items, "items"), &v_int(0)), 2);
            cell_store(&v_key, t162_unpack[0].clone());
            cell_store(&v_value, t162_unpack[1].clone());
        } else {
            let t163_unpack = py_unpack(&py_subscript(&cell_load(&v_items, "items"), &py_unary("-", &v_int(1))), 2);
            cell_store(&v_key, t163_unpack[0].clone());
            cell_store(&v_value, t163_unpack[1].clone());
        }
    }
    return py_dict_literal(vec![(Some(v_str("key")), cell_load(&v_key, "key")), (Some(v_str("value")), cell_load(&v_value, "value"))]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("filter_key_contains")))) {
    cell_store(&v_part, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
    if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_part, "part"), py_builtin("str")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": filter_key_contains の部分は文字列で書いてください"]))]));
    }
    return { let v_target = v_target.clone(); let v_part = v_part.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let result = v_dict();
    let t164_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_target, "target"), "items", &[]));
    loop {
        let Some(t165_item) = py_iter_next(&t164_iter) else { break; };
        let t166_unpack = py_unpack(&t165_item, 2);
        cell_store(&v_key, t166_unpack[0].clone());
        cell_store(&v_value, t166_unpack[1].clone());
        if py_truthy(&v_bool(py_contains(&cell_load(&v_key, "key"), &cell_load(&v_part, "part")))) {
            py_dict_set(&result, &cell_load(&v_key, "key"), &cell_load(&v_value, "value"));
        }
    }
    result
} };
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("distinct_values")))) {
    cell_store(&v_result_values, v_list(vec![]));
    let t167_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_target, "target"), "values", &[]));
    loop {
        let Some(t169_item) = py_iter_next(&t167_iter) else { break; };
        cell_store(&v_value, t169_item);
        if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("any"), &[{ let v_result_values = v_result_values.clone(); let v_self = v_self.clone(); let v_value = v_value.clone(); {
    let v_kept = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_result_values, "result_values")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t170_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_kept = v_kept.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t170_pull = t170_pull.clone(); let v_result_values = v_result_values.clone(); let v_self = v_self.clone(); let v_value = v_value.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t171_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t171_item) = t171_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_kept, t171_item);
                return Some(py_call_method_no_kw(&cell_load(&v_self, "self"), "_equal", &[cell_load(&v_value, "value"), cell_load(&v_kept, "kept"), py_call_no_kw(&py_builtin("set"), &[])]));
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
} }])))) {
            let _ = py_call_method_no_kw(&cell_load(&v_result_values, "result_values"), "append", &[cell_load(&v_value, "value")]);
        }
    }
    return cell_load(&v_result_values, "result_values");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("multiply_dicts")))) {
    cell_store(&v_left, py_call_method_no_kw(&cell_load(&v_self, "self"), "_numeric_dict_values", &[cell_load(&v_target, "target"), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    cell_store(&v_other, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_dict", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    cell_store(&v_right, py_call_method_no_kw(&cell_load(&v_self, "self"), "_numeric_dict_values", &[cell_load(&v_other, "other"), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    cell_store(&v_result, py_dict_literal(vec![]));
    let t172_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_left, "left"), "items", &[]));
    loop {
        let Some(t174_item) = py_iter_next(&t172_iter) else { break; };
        let t175_unpack = py_unpack(&t174_item, 2);
        cell_store(&v_key, t175_unpack[0].clone());
        cell_store(&v_value, t175_unpack[1].clone());
        if py_truthy(&v_bool(!py_contains(&cell_load(&v_right, "right"), &cell_load(&v_key, "key")))) {
            continue;
        }
        cell_store(&v_total, py_bin_op("*", &cell_load(&v_value, "value"), &py_subscript(&cell_load(&v_right, "right"), &cell_load(&v_key, "key"))));
        if py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_total, "total"), py_builtin("float")]), { let v_total = v_total.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_dict.math"), "math"), "isfinite", &[cell_load(&v_total, "total")]))) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": multiply_dicts のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の結果が大きすぎます"]))]));
        }
        py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"), &cell_load(&v_total, "total"));
    }
    return cell_load(&v_result, "result");
}
cell_store(&v_numbers, py_call_method_no_kw(&cell_load(&v_self, "self"), "_numeric_dict_values", &[cell_load(&v_target, "target"), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("clamp_values")))) {
    cell_store(&v_lower, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
    cell_store(&v_upper, py_subscript(&cell_load(&v_values, "values"), &v_int(2)));
    let t176_iter = py_iterate(&v_tuple(vec![v_tuple(vec![v_str("下限"), cell_load(&v_lower, "lower")]), v_tuple(vec![v_str("上限"), cell_load(&v_upper, "upper")])]));
    loop {
        let Some(t178_item) = py_iter_next(&t176_iter) else { break; };
        let t179_unpack = py_unpack(&t178_item, 2);
        cell_store(&v_label, t179_unpack[0].clone());
        cell_store(&v_bound, t179_unpack[1].clone());
        if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict._is_number"), "_is_number"), &[cell_load(&v_bound, "bound")]))), { let v_bound = v_bound.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_dict.math"), "math"), "isfinite", &[cell_load(&v_bound, "bound")]))) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": clamp_values の", &py_fstr_value(&cell_load(&v_label, "label"), 0, ""), "は有限の数値で書いてください"]))]));
        }
    }
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_lower, "lower"), &cell_load(&v_upper, "upper")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": clamp_values の下限は上限以下で書いてください"]))]));
    }
    return { let v_numbers = v_numbers.clone(); let v_lower = v_lower.clone(); let v_upper = v_upper.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let result = v_dict();
    let t180_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_numbers, "numbers"), "items", &[]));
    loop {
        let Some(t181_item) = py_iter_next(&t180_iter) else { break; };
        let t182_unpack = py_unpack(&t181_item, 2);
        cell_store(&v_key, t182_unpack[0].clone());
        cell_store(&v_value, t182_unpack[1].clone());
        py_dict_set(&result, &cell_load(&v_key, "key"), &py_call_no_kw(&py_builtin("min"), &[py_call_no_kw(&py_builtin("max"), &[cell_load(&v_value, "value"), cell_load(&v_lower, "lower")]), cell_load(&v_upper, "upper")]));
    }
    result
} };
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("round_values")))) {
    cell_store(&v_digits, py_cond(py_truthy(&v_bool(py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_values, "values")]), &v_int(2)))), { let v_self = v_self.clone(); let v_values = v_values.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); move || py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("桁数")]) }, move || v_int(0)));
    if py_truthy(&v_bool(!py_truthy(&{
    let t183_cmp = py_unary("-", &v_int(100));
    let mut t184_cmp_result = true;
    let t185_cmp = if t184_cmp_result { cell_load(&v_digits, "digits") } else { v_none() };
    if t184_cmp_result && !py_compare_op("<=", &t183_cmp, &t185_cmp) { t184_cmp_result = false; }
    let t186_cmp = if t184_cmp_result { v_int(100) } else { v_none() };
    if t184_cmp_result && !py_compare_op("<=", &t185_cmp, &t186_cmp) { t184_cmp_result = false; }
    v_bool(t184_cmp_result)
}))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": round_values の桁数は -100 から 100 までで書いてください"]))]));
    }
    return { let v_numbers = v_numbers.clone(); let v_self = v_self.clone(); let v_digits = v_digits.clone(); let v_line = v_line.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let result = v_dict();
    let t187_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_numbers, "numbers"), "items", &[]));
    loop {
        let Some(t188_item) = py_iter_next(&t187_iter) else { break; };
        let t189_unpack = py_unpack(&t188_item, 2);
        cell_store(&v_key, t189_unpack[0].clone());
        cell_store(&v_value, t189_unpack[1].clone());
        py_dict_set(&result, &cell_load(&v_key, "key"), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_round_dict_value", &[cell_load(&v_value, "value"), cell_load(&v_digits, "digits"), cell_load(&v_line, "line")]));
    }
    result
} };
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("cumulative_values")))) {
    cell_store(&v_result, py_dict_literal(vec![]));
    cell_store(&v_total, v_int(0));
    let t190_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_numbers, "numbers"), "items", &[]));
    loop {
        let Some(t192_item) = py_iter_next(&t190_iter) else { break; };
        let t193_unpack = py_unpack(&t192_item, 2);
        cell_store(&v_key, t193_unpack[0].clone());
        cell_store(&v_value, t193_unpack[1].clone());
        cell_store(&v_total, py_aug_assign("+", &cell_load(&v_total, "total"), &cell_load(&v_value, "value")));
        if py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_total, "total"), py_builtin("float")]), { let v_total = v_total.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_dict.math"), "math"), "isfinite", &[cell_load(&v_total, "total")]))) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": cumulative_values のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の結果が大きすぎます"]))]));
        }
        py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"), &cell_load(&v_total, "total"));
    }
    return cell_load(&v_result, "result");
}
return { let v_numbers = v_numbers.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let result = v_dict();
    let t194_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_numbers, "numbers"), "items", &[]));
    loop {
        let Some(t195_item) = py_iter_next(&t194_iter) else { break; };
        let t196_unpack = py_unpack(&t195_item, 2);
        cell_store(&v_key, t196_unpack[0].clone());
        cell_store(&v_value, t196_unpack[1].clone());
        py_dict_set(&result, &cell_load(&v_key, "key"), &py_bin_op("+", &v_int(1), &py_call_no_kw(&py_builtin("sum"), &[{ let v_numbers = v_numbers.clone(); let v_value = v_value.clone(); {
    let v_other = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_method_no_kw(&cell_load(&v_numbers, "numbers"), "values", &[])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t197_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_other = v_other.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t197_pull = t197_pull.clone(); let v_numbers = v_numbers.clone(); let v_value = v_value.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t198_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t198_item) = t198_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_other, t198_item);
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
} }])));
    }
    result
} };
})), ("_dict_expansion7_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t199_bound = py_bind("_dict_expansion7_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t199_bound[0].clone());
let v_values = cell(t199_bound[1].clone());
let v_line = cell(t199_bound[2].clone());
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
let _py_depth = PyDepthGuard::enter();
cell_store(&v_target, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_dict", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("keys_with_type")))) {
    cell_store(&v_type_name, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
    if py_truthy(&v_bool(!py_contains(&v_tuple(vec![v_str("数値"), v_str("文字列"), v_str("真偽値"), v_str("リスト"), v_str("辞書")]), &cell_load(&v_type_name, "type_name")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": keys_with_type の型は \"数値\" / \"文字列\" / \"真偽値\" / \"リスト\" / \"辞書\" のどれかで書いてください"]))]));
    }
    return { let v_target = v_target.clone(); let v_self = v_self.clone(); let v_type_name = v_type_name.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t200_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_target, "target"), "items", &[]));
    loop {
        let Some(t201_item) = py_iter_next(&t200_iter) else { break; };
        let t202_unpack = py_unpack(&t201_item, 2);
        cell_store(&v_key, t202_unpack[0].clone());
        cell_store(&v_value, t202_unpack[1].clone());
        if py_truthy(&v_bool(py_eq(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_type_builtin", &[v_str("type_of"), cell_load(&v_value, "value")]), &cell_load(&v_type_name, "type_name")))) {
            items.push(cell_load(&v_key, "key"));
        }
    }
    v_list(items)
} };
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("entry_with_value"), v_str("last_entry_with_value"), v_str("count_entries_with_value")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_matched, { let v_target = v_target.clone(); let v_self = v_self.clone(); let v_values = v_values.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t203_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_target, "target"), "items", &[]));
    loop {
        let Some(t204_item) = py_iter_next(&t203_iter) else { break; };
        let t205_unpack = py_unpack(&t204_item, 2);
        cell_store(&v_key, t205_unpack[0].clone());
        cell_store(&v_value, t205_unpack[1].clone());
        if py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_equal", &[cell_load(&v_value, "value"), py_subscript(&cell_load(&v_values, "values"), &v_int(1)), py_call_no_kw(&py_builtin("set"), &[])])) {
            items.push(v_tuple(vec![cell_load(&v_key, "key"), cell_load(&v_value, "value")]));
        }
    }
    v_list(items)
} });
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_entries_with_value")))) {
        return py_call_no_kw(&py_builtin("len"), &[cell_load(&v_matched, "matched")]);
    }
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_matched, "matched")))) {
        return py_dict_literal(vec![]);
    }
    let t206_unpack = py_unpack(&py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("entry_with_value")))), { let v_matched = v_matched.clone(); move || py_subscript(&cell_load(&v_matched, "matched"), &v_int(0)) }, { let v_matched = v_matched.clone(); move || py_subscript(&cell_load(&v_matched, "matched"), &py_unary("-", &v_int(1))) }), 2);
    cell_store(&v_key, t206_unpack[0].clone());
    cell_store(&v_value, t206_unpack[1].clone());
    return py_dict_literal(vec![(Some(v_str("key")), cell_load(&v_key, "key")), (Some(v_str("value")), cell_load(&v_value, "value"))]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("has_duplicate_values")))) {
    cell_store(&v_seen, v_list(vec![]));
    let t207_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_target, "target"), "values", &[]));
    loop {
        let Some(t209_item) = py_iter_next(&t207_iter) else { break; };
        cell_store(&v_value, t209_item);
        if py_truthy(&py_call_no_kw(&py_builtin("any"), &[{ let v_seen = v_seen.clone(); let v_self = v_self.clone(); let v_value = v_value.clone(); {
    let v_kept = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_seen, "seen")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t210_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_kept = v_kept.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t210_pull = t210_pull.clone(); let v_seen = v_seen.clone(); let v_self = v_self.clone(); let v_value = v_value.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t211_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t211_item) = t211_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_kept, t211_item);
                return Some(py_call_method_no_kw(&cell_load(&v_self, "self"), "_equal", &[cell_load(&v_value, "value"), cell_load(&v_kept, "kept"), py_call_no_kw(&py_builtin("set"), &[])]));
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
            return v_bool(true);
        }
        let _ = py_call_method_no_kw(&cell_load(&v_seen, "seen"), "append", &[cell_load(&v_value, "value")]);
    }
    return v_bool(false);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("swap_keys")))) {
    cell_store(&v_keys, v_list(vec![]));
    let t212_iter = py_iterate(&py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))));
    loop {
        let Some(t214_item) = py_iter_next(&t212_iter) else { break; };
        cell_store(&v_key, t214_item);
        if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_key, "key"), py_builtin("str")])))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": swap_keys のキーは文字列で書いてください"]))]));
        }
        if py_truthy(&v_bool(!py_contains(&cell_load(&v_target, "target"), &cell_load(&v_key, "key")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": キー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' は辞書にありません"]))]));
        }
        let _ = py_call_method_no_kw(&cell_load(&v_keys, "keys"), "append", &[cell_load(&v_key, "key")]);
    }
    cell_store(&v_result, py_call_no_kw(&py_builtin("dict"), &[cell_load(&v_target, "target")]));
    let t215_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_target, "target"), &py_subscript(&cell_load(&v_keys, "keys"), &v_int(1))), py_subscript(&cell_load(&v_target, "target"), &py_subscript(&cell_load(&v_keys, "keys"), &v_int(0)))]), 2);
    py_set_item(&cell_load(&v_result, "result"), &py_subscript(&cell_load(&v_keys, "keys"), &v_int(0)), &t215_unpack[0].clone());
    py_set_item(&cell_load(&v_result, "result"), &py_subscript(&cell_load(&v_keys, "keys"), &v_int(1)), &t215_unpack[1].clone());
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("move_key")))) {
    cell_store(&v_key, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
    if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_key, "key"), py_builtin("str")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": move_key のキーは文字列で書いてください"]))]));
    }
    if py_truthy(&v_bool(!py_contains(&cell_load(&v_target, "target"), &cell_load(&v_key, "key")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": キー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' は辞書にありません", &py_fstr_value(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict._suggestion"), "_suggestion"), &[cell_load(&v_key, "key"), cell_load(&v_target, "target")]), 0, "")]))]));
    }
    cell_store(&v_position, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("位置")]));
    if py_truthy(&v_bool(!py_truthy(&{
    let t216_cmp = v_int(0);
    let mut t217_cmp_result = true;
    let t218_cmp = if t217_cmp_result { cell_load(&v_position, "position") } else { v_none() };
    if t217_cmp_result && !py_compare_op("<=", &t216_cmp, &t218_cmp) { t217_cmp_result = false; }
    let t219_cmp = if t217_cmp_result { py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]) } else { v_none() };
    if t217_cmp_result && !py_compare_op("<", &t218_cmp, &t219_cmp) { t217_cmp_result = false; }
    v_bool(t217_cmp_result)
}))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": move_key の位置は 0 から ", &py_fstr_value(&py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &v_int(1)), 0, ""), " までで書いてください"]))]));
    }
    cell_store(&v_items, { let v_target = v_target.clone(); let v_key = v_key.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t220_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_target, "target"), "items", &[]));
    loop {
        let Some(t221_item) = py_iter_next(&t220_iter) else { break; };
        cell_store(&v_item, t221_item);
        if py_truthy(&v_bool(!py_eq(&py_subscript(&cell_load(&v_item, "item"), &v_int(0)), &cell_load(&v_key, "key")))) {
            items.push(cell_load(&v_item, "item"));
        }
    }
    v_list(items)
} });
    let _ = py_call_method_no_kw(&cell_load(&v_items, "items"), "insert", &[cell_load(&v_position, "position"), v_tuple(vec![cell_load(&v_key, "key"), py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_key, "key"))])]);
    return py_call_no_kw(&py_builtin("dict"), &[cell_load(&v_items, "items")]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("rotate_entries")))) {
    cell_store(&v_count, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("個数")]));
    cell_store(&v_items, py_call_no_kw(&py_builtin("list"), &[py_call_method_no_kw(&cell_load(&v_target, "target"), "items", &[])]));
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_items, "items")))) {
        return py_dict_literal(vec![]);
    }
    cell_store(&v_shift, py_bin_op("%", &cell_load(&v_count, "count"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")])));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_shift, "shift"), &v_int(0)))) {
        return py_call_no_kw(&py_builtin("dict"), &[cell_load(&v_items, "items")]);
    }
    return py_call_no_kw(&py_builtin("dict"), &[py_bin_op("+", &py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_unary("-", &cell_load(&v_shift, "shift")), stop: v_none(), step: v_none() }))), &py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_unary("-", &cell_load(&v_shift, "shift")), step: v_none() }))))]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("sort_dict_by_key_length")))) {
    cell_store(&v_descending, py_call_method_no_kw(&cell_load(&v_self, "self"), "_sort_descending", &[cell_load(&v_values, "values"), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    cell_store(&v_ordered, py_call(&py_builtin("sorted"), &[py_call_method_no_kw(&cell_load(&v_target, "target"), "items", &[])], &py_kwargs(vec![(Some("key"), py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t222_bound = py_bind("<lambda>", &["item"], vec![], &[], vec![], args, kwargs);
let v_item = cell(t222_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
return py_call_no_kw(&py_builtin("len"), &[py_subscript(&cell_load(&v_item, "item"), &v_int(0))]);
})), (Some("reverse"), cell_load(&v_descending, "descending"))])));
    return py_call_no_kw(&py_builtin("dict"), &[cell_load(&v_ordered, "ordered")]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("divide_dicts")))) {
    cell_store(&v_left, py_call_method_no_kw(&cell_load(&v_self, "self"), "_numeric_dict_values", &[cell_load(&v_target, "target"), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    cell_store(&v_other, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_dict", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    cell_store(&v_right, py_call_method_no_kw(&cell_load(&v_self, "self"), "_numeric_dict_values", &[cell_load(&v_other, "other"), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    cell_store(&v_result, py_dict_literal(vec![]));
    let t223_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_left, "left"), "items", &[]));
    loop {
        let Some(t225_item) = py_iter_next(&t223_iter) else { break; };
        let t226_unpack = py_unpack(&t225_item, 2);
        cell_store(&v_key, t226_unpack[0].clone());
        cell_store(&v_value, t226_unpack[1].clone());
        if py_truthy(&v_bool(!py_contains(&cell_load(&v_right, "right"), &cell_load(&v_key, "key")))) {
            continue;
        }
        if py_truthy(&v_bool(py_eq(&py_subscript(&cell_load(&v_right, "right"), &cell_load(&v_key, "key")), &v_int(0)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": divide_dicts のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' は 0 で割れません"]))]));
        }
        cell_store(&v_total, py_bin_op("/", &cell_load(&v_value, "value"), &py_subscript(&cell_load(&v_right, "right"), &cell_load(&v_key, "key"))));
        if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_dict.math"), "math"), "isfinite", &[cell_load(&v_total, "total")])))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": divide_dicts のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の結果が大きすぎます"]))]));
        }
        py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_key, "key"), &cell_load(&v_total, "total"));
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("filter_value_range")))) {
    let t227_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), py_subscript(&cell_load(&v_values, "values"), &v_int(2))]), 2);
    cell_store(&v_lower, t227_unpack[0].clone());
    cell_store(&v_upper, t227_unpack[1].clone());
    cell_store(&v_numeric_bounds, py_and(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict._is_number"), "_is_number"), &[cell_load(&v_lower, "lower")]), { let v_lower = v_lower.clone(); let v_upper = v_upper.clone(); move || py_and(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_dict.math"), "math"), "isfinite", &[cell_load(&v_lower, "lower")]), { let v_upper = v_upper.clone(); move || py_and(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict._is_number"), "_is_number"), &[cell_load(&v_upper, "upper")]), { let v_upper = v_upper.clone(); move || py_call_method_no_kw(&py_load_global(&g_get("_evaluator_dict.math"), "math"), "isfinite", &[cell_load(&v_upper, "upper")]) }) }) }));
    cell_store(&v_text_bounds, py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_lower, "lower"), py_builtin("str")]), { let v_upper = v_upper.clone(); move || py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_upper, "upper"), py_builtin("str")]) }));
    if py_truthy(&v_bool(!py_truthy(&py_or(&cell_load(&v_numeric_bounds, "numeric_bounds"), { let v_text_bounds = v_text_bounds.clone(); move || cell_load(&v_text_bounds, "text_bounds") })))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": filter_value_range の下限と上限は両方とも有限の数値か、両方とも文字列で書いてください"]))]));
    }
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_lower, "lower"), &cell_load(&v_upper, "upper")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": filter_value_range の下限は上限以下で書いてください"]))]));
    }
    let t228_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_target, "target"), "items", &[]));
    loop {
        let Some(t230_item) = py_iter_next(&t228_iter) else { break; };
        let t231_unpack = py_unpack(&t230_item, 2);
        cell_store(&v_key, t231_unpack[0].clone());
        cell_store(&v_value, t231_unpack[1].clone());
        if py_truthy(&cell_load(&v_numeric_bounds, "numeric_bounds")) {
            if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict._is_number"), "_is_number"), &[cell_load(&v_value, "value")]))), { let v_value = v_value.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_dict.math"), "math"), "isfinite", &[cell_load(&v_value, "value")]))) })) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": filter_value_range のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の値は有限の数値で書いてください"]))]));
            }
        } else {
            if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("str")])))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": filter_value_range のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の値は文字列で書いてください"]))]));
            }
        }
    }
    return { let v_target = v_target.clone(); let v_lower = v_lower.clone(); let v_upper = v_upper.clone(); {
    let v_key = cell(v_unbound());
    let v_value = cell(v_unbound());
    let result = v_dict();
    let t232_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_target, "target"), "items", &[]));
    loop {
        let Some(t233_item) = py_iter_next(&t232_iter) else { break; };
        let t234_unpack = py_unpack(&t233_item, 2);
        cell_store(&v_key, t234_unpack[0].clone());
        cell_store(&v_value, t234_unpack[1].clone());
        if py_truthy(&{
    let t235_cmp = cell_load(&v_lower, "lower");
    let mut t236_cmp_result = true;
    let t237_cmp = if t236_cmp_result { cell_load(&v_value, "value") } else { v_none() };
    if t236_cmp_result && !py_compare_op("<=", &t235_cmp, &t237_cmp) { t236_cmp_result = false; }
    let t238_cmp = if t236_cmp_result { cell_load(&v_upper, "upper") } else { v_none() };
    if t236_cmp_result && !py_compare_op("<=", &t237_cmp, &t238_cmp) { t236_cmp_result = false; }
    v_bool(t236_cmp_result)
}) {
            py_dict_set(&result, &cell_load(&v_key, "key"), &cell_load(&v_value, "value"));
        }
    }
    result
} };
}
cell_store(&v_numbers, py_call_method_no_kw(&cell_load(&v_self, "self"), "_numeric_dict_values", &[cell_load(&v_target, "target"), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
if py_truthy(&v_bool(!py_truthy(&cell_load(&v_numbers, "numbers")))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 空の辞書の", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), "は求められません"]))]));
}
let t239_iter = py_iterate(&py_call_method_no_kw(&cell_load(&v_numbers, "numbers"), "items", &[]));
loop {
    let Some(t241_item) = py_iter_next(&t239_iter) else { break; };
    let t242_unpack = py_unpack(&t241_item, 2);
    cell_store(&v_key, t242_unpack[0].clone());
    cell_store(&v_value, t242_unpack[1].clone());
    if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_value, "value"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_dict.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のキー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' の値は正の数値で書いてください"]))]));
    }
}
cell_store(&v_ordered_values, py_call_no_kw(&py_builtin("list"), &[py_call_method_no_kw(&cell_load(&v_numbers, "numbers"), "values", &[])]));
if py_truthy(&py_call_no_kw(&py_builtin("all"), &[{ let v_ordered_values = v_ordered_values.clone(); {
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_ordered_values, "ordered_values")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t243_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t243_pull = t243_pull.clone(); let v_ordered_values = v_ordered_values.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t244_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t244_item) = t244_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_value, t244_item);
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
} }])) {
    return py_call_no_kw(&py_builtin("float"), &[py_subscript(&cell_load(&v_ordered_values, "ordered_values"), &v_int(0))]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("geometric_mean_values")))) {
    return py_call_method_no_kw(&py_load_global(&g_get("_evaluator_dict.math"), "math"), "exp", &[py_bin_op("/", &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_dict.math"), "math"), "fsum", &[{ let v_numbers = v_numbers.clone(); {
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_method_no_kw(&cell_load(&v_numbers, "numbers"), "values", &[])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t245_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t245_pull = t245_pull.clone(); let v_numbers = v_numbers.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t246_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t246_item) = t246_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_value, t246_item);
                return Some(py_call_method_no_kw(&py_load_global(&g_get("_evaluator_dict.math"), "math"), "log", &[cell_load(&v_value, "value")]));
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
} }]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_numbers, "numbers")]))]);
}
cell_store(&v_smallest, py_call_no_kw(&py_builtin("min"), &[py_call_method_no_kw(&cell_load(&v_numbers, "numbers"), "values", &[])]));
return py_bin_op("/", &py_bin_op("*", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_numbers, "numbers")]), &cell_load(&v_smallest, "smallest")), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_dict.math"), "math"), "fsum", &[{ let v_numbers = v_numbers.clone(); let v_smallest = v_smallest.clone(); {
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_method_no_kw(&cell_load(&v_numbers, "numbers"), "values", &[])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t247_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t247_pull = t247_pull.clone(); let v_numbers = v_numbers.clone(); let v_smallest = v_smallest.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t248_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t248_item) = t248_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_value, t248_item);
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
} }]));
}))], t1_class_vars.clone());
    g_set("_evaluator_dict._DictMixin", t249_class);
}
