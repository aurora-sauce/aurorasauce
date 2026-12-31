// 📌 生成コード: src/asl/_evaluator_list.py から gen.py で変換（手編集しない）
#![allow(unused_variables, unused_mut, dead_code, clippy::type_complexity, clippy::never_loop, clippy::needless_return)]
use crate::*;

pub fn asl_init__evaluator_list() {
    g_set("_evaluator_list.AslRuntimeError", py_load_global(&g_get("_evaluator_common.AslRuntimeError"), "AslRuntimeError"));
    g_set("_evaluator_list._is_number", py_load_global(&g_get("_evaluator_common._is_number"), "_is_number"));
    g_set("_evaluator_list._suggestion", py_load_global(&g_get("suggestions.suggestion"), "suggestion"));
    let t1_class_vars: std::rc::Rc<std::cell::RefCell<std::collections::HashMap<String, Value>>> = std::rc::Rc::new(std::cell::RefCell::new(std::collections::HashMap::new()));
    let t62_class = py_make_class("_ListMixin", vec![], vec![("_sort_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t2_bound = py_bind("_sort_builtin", &["name", "target", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t2_bound[0].clone());
let v_target = cell(t2_bound[1].clone());
let v_values = cell(t2_bound[2].clone());
let v_line = cell(t2_bound[3].clone());
let v_self = cell(self_value.clone());
let v_direction = cell(v_unbound());
let v_item = cell(v_unbound());
let v_key = cell(v_unbound());
let v_keys = cell(v_unbound());
let v_order = cell(v_unbound());
let v_subject = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("sort")))) {
    cell_store(&v_direction, py_cond(py_truthy(&v_bool(py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_values, "values")]), &v_int(2)))), { let v_values = v_values.clone(); move || py_subscript(&cell_load(&v_values, "values"), &v_int(1)) }, move || v_str("asc")));
    cell_store(&v_keys, py_call_no_kw(&py_builtin("list"), &[cell_load(&v_target, "target")]));
    cell_store(&v_subject, v_str("sort できるのは数値だけか文字列だけのリストです"));
} else {
    cell_store(&v_key, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
    if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_key, "key"), py_builtin("str")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": sort_by のキーは文字列で書いてください"]))]));
    }
    cell_store(&v_direction, py_cond(py_truthy(&v_bool(py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_values, "values")]), &v_int(3)))), { let v_values = v_values.clone(); move || py_subscript(&cell_load(&v_values, "values"), &v_int(2)) }, move || v_str("asc")));
    cell_store(&v_keys, v_list(vec![]));
    let t3_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t5_item) = py_iter_next(&t3_iter) else { break; };
        cell_store(&v_item, t5_item);
        if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_item, "item"), py_builtin("dict")])))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": sort_by できるのは辞書だけのリストです"]))]));
        }
        if py_truthy(&v_bool(!py_contains(&cell_load(&v_item, "item"), &cell_load(&v_key, "key")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": キー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' は辞書にありません", &py_fstr_value(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list._suggestion"), "_suggestion"), &[cell_load(&v_key, "key"), cell_load(&v_item, "item")]), 0, "")]))]));
        }
        let _ = py_call_method_no_kw(&cell_load(&v_keys, "keys"), "append", &[py_subscript(&cell_load(&v_item, "item"), &cell_load(&v_key, "key"))]);
    }
    cell_store(&v_subject, v_str("sort_by できるのは、キーの値が数値だけか文字列だけの辞書のリストです"));
}
if py_truthy(&v_bool(!py_contains(&v_tuple(vec![v_str("asc"), v_str("desc")]), &cell_load(&v_direction, "direction")))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の向きは \"asc\" か \"desc\" で書いてください"]))]));
}
if py_truthy(&v_bool(!py_truthy(&py_or(&py_call_no_kw(&py_builtin("all"), &[{ let v_keys = v_keys.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_keys, "keys")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t8_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t8_pull = t8_pull.clone(); let v_keys = v_keys.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t9_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t9_item) = t9_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t9_item);
                return Some(py_call_no_kw(&py_load_global(&g_get("_evaluator_list._is_number"), "_is_number"), &[cell_load(&v_item, "item")]));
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
} }]), { let v_keys = v_keys.clone(); move || py_call_no_kw(&py_builtin("all"), &[{ let v_keys = v_keys.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_keys, "keys")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t6_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t6_pull = t6_pull.clone(); let v_keys = v_keys.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t7_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t7_item) = t7_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t7_item);
                return Some(py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_item, "item"), py_builtin("str")]));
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
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_subject, "subject"), 0, "")]))]));
}
cell_store(&v_order, py_call(&py_builtin("sorted"), &[py_call_no_kw(&py_builtin("range"), &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])])], &py_kwargs(vec![(Some("key"), { let v_keys = v_keys.clone(); py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t10_bound = py_bind("<lambda>", &["index"], vec![], &[], vec![], args, kwargs);
let v_index = cell(t10_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
return py_subscript(&cell_load(&v_keys, "keys"), &cell_load(&v_index, "index"));
}) }), (Some("reverse"), v_bool(py_eq(&cell_load(&v_direction, "direction"), &v_str("desc"))))])));
return { let v_order = v_order.clone(); let v_target = v_target.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t11_iter = py_iterate(&cell_load(&v_order, "order"));
    loop {
        let Some(t12_item) = py_iter_next(&t11_iter) else { break; };
        cell_store(&v_index, t12_item);
        items.push(py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_index, "index")));
    }
    v_list(items)
} };
})), ("_set_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t13_bound = py_bind("_set_builtin", &["name", "target", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t13_bound[0].clone());
let v_target = cell(t13_bound[1].clone());
let v_values = cell(t13_bound[2].clone());
let v_line = cell(t13_bound[3].clone());
let v_self = cell(self_value.clone());
let v_other = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("unique")))) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_unique_items", &[cell_load(&v_target, "target")]);
}
cell_store(&v_other, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_list", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("union")))) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_unique_items", &[v_list(py_arg_list(vec![ArgPart::Star(cell_load(&v_target, "target")), ArgPart::Star(cell_load(&v_other, "other"))]))]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("intersection")))) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_unique_items", &[{ let v_target = v_target.clone(); let v_self = v_self.clone(); let v_other = v_other.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t14_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t15_item) = py_iter_next(&t14_iter) else { break; };
        cell_store(&v_item, t15_item);
        if py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_contains_equal", &[cell_load(&v_other, "other"), cell_load(&v_item, "item")])) {
            items.push(cell_load(&v_item, "item"));
        }
    }
    v_list(items)
} }]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("difference")))) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_unique_items", &[{ let v_target = v_target.clone(); let v_self = v_self.clone(); let v_other = v_other.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t16_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t17_item) = py_iter_next(&t16_iter) else { break; };
        cell_store(&v_item, t17_item);
        if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_contains_equal", &[cell_load(&v_other, "other"), cell_load(&v_item, "item")])))) {
            items.push(cell_load(&v_item, "item"));
        }
    }
    v_list(items)
} }]);
}
return v_list(py_arg_list(vec![ArgPart::Star(py_call_method_no_kw(&cell_load(&v_self, "self"), "_unique_items", &[{ let v_target = v_target.clone(); let v_self = v_self.clone(); let v_other = v_other.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t18_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t19_item) = py_iter_next(&t18_iter) else { break; };
        cell_store(&v_item, t19_item);
        if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_contains_equal", &[cell_load(&v_other, "other"), cell_load(&v_item, "item")])))) {
            items.push(cell_load(&v_item, "item"));
        }
    }
    v_list(items)
} }])), ArgPart::Star(py_call_method_no_kw(&cell_load(&v_self, "self"), "_unique_items", &[{ let v_other = v_other.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t20_iter = py_iterate(&cell_load(&v_other, "other"));
    loop {
        let Some(t21_item) = py_iter_next(&t20_iter) else { break; };
        cell_store(&v_item, t21_item);
        if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_contains_equal", &[cell_load(&v_target, "target"), cell_load(&v_item, "item")])))) {
            items.push(cell_load(&v_item, "item"));
        }
    }
    v_list(items)
} }]))]));
})), ("_aggregate_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t22_bound = py_bind("_aggregate_builtin", &["name", "target", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t22_bound[0].clone());
let v_target = cell(t22_bound[1].clone());
let v_values = cell(t22_bound[2].clone());
let v_line = cell(t22_bound[3].clone());
let v_self = cell(self_value.clone());
let v_entries = cell(v_unbound());
let v_entry = cell(v_unbound());
let v_item = cell(v_unbound());
let v_key = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("tally")))) {
    cell_store(&v_entries, v_list(vec![]));
    let t23_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t25_item) = py_iter_next(&t23_iter) else { break; };
        cell_store(&v_item, t25_item);
        cell_store(&v_entry, py_call_method_no_kw(&cell_load(&v_self, "self"), "_find_entry", &[cell_load(&v_entries, "entries"), v_str("value"), cell_load(&v_item, "item")]));
        if py_truthy(&v_bool(py_is(&cell_load(&v_entry, "entry"), &v_none()))) {
            let _ = py_call_method_no_kw(&cell_load(&v_entries, "entries"), "append", &[py_dict_literal(vec![(Some(v_str("value")), cell_load(&v_item, "item")), (Some(v_str("count")), v_int(1))])]);
        } else {
            let t26_obj = cell_load(&v_entry, "entry");
            let t27_idx = v_str("count");
            py_set_item(&t26_obj, &t27_idx, &py_aug_assign("+", &py_subscript(&t26_obj, &t27_idx), &v_int(1)));
        }
    }
    return cell_load(&v_entries, "entries");
}
cell_store(&v_key, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_key", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
cell_store(&v_entries, v_list(vec![]));
let t28_iter = py_iterate(&cell_load(&v_target, "target"));
loop {
    let Some(t30_item) = py_iter_next(&t28_iter) else { break; };
    cell_store(&v_item, t30_item);
    if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_item, "item"), py_builtin("dict")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは辞書だけのリストです"]))]));
    }
    if py_truthy(&v_bool(!py_contains(&cell_load(&v_item, "item"), &cell_load(&v_key, "key")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": キー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' は辞書にありません", &py_fstr_value(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list._suggestion"), "_suggestion"), &[cell_load(&v_key, "key"), cell_load(&v_item, "item")]), 0, "")]))]));
    }
    cell_store(&v_entry, py_call_method_no_kw(&cell_load(&v_self, "self"), "_find_entry", &[cell_load(&v_entries, "entries"), v_str("key"), py_subscript(&cell_load(&v_item, "item"), &cell_load(&v_key, "key"))]));
    if py_truthy(&v_bool(py_is(&cell_load(&v_entry, "entry"), &v_none()))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("group_by")))) {
            cell_store(&v_entry, py_dict_literal(vec![(Some(v_str("key")), py_subscript(&cell_load(&v_item, "item"), &cell_load(&v_key, "key"))), (Some(v_str("items")), v_list(vec![]))]));
        } else {
            cell_store(&v_entry, py_dict_literal(vec![(Some(v_str("key")), py_subscript(&cell_load(&v_item, "item"), &cell_load(&v_key, "key"))), (Some(v_str("count")), v_int(0))]));
        }
        let _ = py_call_method_no_kw(&cell_load(&v_entries, "entries"), "append", &[cell_load(&v_entry, "entry")]);
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("group_by")))) {
        let _ = py_call_method_no_kw(&py_subscript(&cell_load(&v_entry, "entry"), &v_str("items")), "append", &[cell_load(&v_item, "item")]);
    } else {
        let t31_obj = cell_load(&v_entry, "entry");
        let t32_idx = v_str("count");
        py_set_item(&t31_obj, &t32_idx, &py_aug_assign("+", &py_subscript(&t31_obj, &t32_idx), &v_int(1)));
    }
}
return cell_load(&v_entries, "entries");
})), ("_find_entry", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t33_bound = py_bind("_find_entry", &["entries", "field", "wanted"], vec![], &[], vec![], args, kwargs);
let v_entries = cell(t33_bound[0].clone());
let v_field = cell(t33_bound[1].clone());
let v_wanted = cell(t33_bound[2].clone());
let v_self = cell(self_value.clone());
let v_entry = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
let t34_iter = py_iterate(&cell_load(&v_entries, "entries"));
loop {
    let Some(t36_item) = py_iter_next(&t34_iter) else { break; };
    cell_store(&v_entry, t36_item);
    if py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_equal", &[py_subscript(&cell_load(&v_entry, "entry"), &cell_load(&v_field, "field")), cell_load(&v_wanted, "wanted"), py_call_no_kw(&py_builtin("set"), &[])])) {
        return cell_load(&v_entry, "entry");
    }
}
return v_none();
})), ("_unique_items", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t37_bound = py_bind("_unique_items", &["items"], vec![], &[], vec![], args, kwargs);
let v_items = cell(t37_bound[0].clone());
let v_self = cell(self_value.clone());
let v_item = cell(v_unbound());
let v_result = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_result, v_list(vec![]));
let t38_iter = py_iterate(&cell_load(&v_items, "items"));
loop {
    let Some(t40_item) = py_iter_next(&t38_iter) else { break; };
    cell_store(&v_item, t40_item);
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_contains_equal", &[cell_load(&v_result, "result"), cell_load(&v_item, "item")])))) {
        let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[cell_load(&v_item, "item")]);
    }
}
return cell_load(&v_result, "result");
})), ("_contains_equal", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t41_bound = py_bind("_contains_equal", &["items", "wanted"], vec![], &[], vec![], args, kwargs);
let v_items = cell(t41_bound[0].clone());
let v_wanted = cell(t41_bound[1].clone());
let v_self = cell(self_value.clone());
let _py_depth = PyDepthGuard::enter();
return py_call_no_kw(&py_builtin("any"), &[{ let v_items = v_items.clone(); let v_self = v_self.clone(); let v_wanted = v_wanted.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_items, "items")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t42_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t42_pull = t42_pull.clone(); let v_items = v_items.clone(); let v_self = v_self.clone(); let v_wanted = v_wanted.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t43_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t43_item) = t43_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t43_item);
                return Some(py_call_method_no_kw(&cell_load(&v_self, "self"), "_equal", &[cell_load(&v_item, "item"), cell_load(&v_wanted, "wanted"), py_call_no_kw(&py_builtin("set"), &[])]));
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
})), ("_list_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t44_bound = py_bind("_list_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t44_bound[0].clone());
let v_values = cell(t44_bound[1].clone());
let v_line = cell(t44_bound[2].clone());
let v_self = cell(self_value.clone());
let v_item = cell(v_unbound());
let v_position = cell(v_unbound());
let v_target = cell(v_unbound());
let v_total = cell(v_unbound());
py_run_func({ let v_item = v_item.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_position = v_position.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_total = v_total.clone(); let v_values = v_values.clone(); move || {
    cell_store(&v_target, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_list", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("reverse")))) {
        signal_return(py_call_no_kw(&py_builtin("list"), &[py_call_no_kw(&py_builtin("reversed"), &[cell_load(&v_target, "target")])]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("sort"), v_str("sort_by")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_sort_builtin", &[cell_load(&v_name, "name"), cell_load(&v_target, "target"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("unique"), v_str("union"), v_str("intersection"), v_str("difference"), v_str("symmetric_difference")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_set_builtin", &[cell_load(&v_name, "name"), cell_load(&v_target, "target"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("tally"), v_str("group_by"), v_str("count_by")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_aggregate_builtin", &[cell_load(&v_name, "name"), cell_load(&v_target, "target"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("index_of")))) {
        let t45_iter = py_iterate(&py_call_no_kw(&py_builtin("enumerate"), &[cell_load(&v_target, "target")]));
        loop {
            let Some(t47_item) = py_iter_next(&t45_iter) else { break; };
            let t48_unpack = py_unpack(&t47_item, 2);
            cell_store(&v_position, t48_unpack[0].clone());
            cell_store(&v_item, t48_unpack[1].clone());
            if py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_equal", &[cell_load(&v_item, "item"), py_subscript(&cell_load(&v_values, "values"), &v_int(1)), py_call_no_kw(&py_builtin("set"), &[])])) {
                signal_return(cell_load(&v_position, "position"));
            }
        }
        signal_return(py_unary("-", &v_int(1)));
    }
    let t49_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t51_item) = py_iter_next(&t49_iter) else { break; };
        cell_store(&v_item, t51_item);
        if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list._is_number"), "_is_number"), &[cell_load(&v_item, "item")])))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは数値だけのリストです"]))]));
        }
    }
    if py_truthy(&py_and(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("average"))), { let v_target = v_target.clone(); move || v_bool(!py_truthy(&cell_load(&v_target, "target"))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 空のリストの平均は求められません"]))]));
    }
    let t53_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_total = v_total.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); move || {
    cell_store(&v_total, py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[cell_load(&v_target, "target")]));
} }));
    match t53_result {
        Ok(()) => {}
        Err(t54_exc) => {
            let t54_exc = match t54_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t55_matched = false;
            if !t55_matched && py_exc_matches(&t54_exc, &py_builtin("OverflowError")) {
                t55_matched = true;
                py_current_exc_push(t54_exc.clone());
                let t56_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
} }));
                py_current_exc_pop();
                if let Err(payload) = t56_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t55_matched {
                py_raise_value(t54_exc);
            }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("sum")))) {
        signal_return(cell_load(&v_total, "total"));
    }
    let t58_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_total = v_total.clone(); let v_target = v_target.clone(); move || {
    signal_return(py_bin_op("/", &cell_load(&v_total, "total"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])));
} }));
    match t58_result {
        Ok(()) => {}
        Err(t59_exc) => {
            let t59_exc = match t59_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t60_matched = false;
            if !t60_matched && py_exc_matches(&t59_exc, &py_builtin("OverflowError")) {
                t60_matched = true;
                py_current_exc_push(t59_exc.clone());
                let t61_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
} }));
                py_current_exc_pop();
                if let Err(payload) = t61_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t60_matched {
                py_raise_value(t59_exc);
            }
        }
    }
} })
}))], t1_class_vars.clone());
    g_set("_evaluator_list._ListMixin", t62_class);
}
