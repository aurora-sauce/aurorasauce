// 📌 生成コード: src/asl/_evaluator_list.py から gen.py で変換（手編集しない）
#![allow(unused_variables, unused_mut, dead_code)]
use crate::*;

pub fn asl_init__evaluator_list() {
    g_set("_evaluator_list.AslRuntimeError", py_load_global(&g_get("_evaluator_common.AslRuntimeError"), "AslRuntimeError"));
    g_set("_evaluator_list._is_number", py_load_global(&g_get("_evaluator_common._is_number"), "_is_number"));
    g_set("_evaluator_list._suggestion", py_load_global(&g_get("suggestions.suggestion"), "suggestion"));
    let t1_class_vars: std::rc::Rc<std::cell::RefCell<std::collections::HashMap<String, Value>>> = std::rc::Rc::new(std::cell::RefCell::new(std::collections::HashMap::new()));
    let t69_class = py_make_class("_ListMixin", vec![], vec![("_sort_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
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
py_run_func({ let v_direction = v_direction.clone(); let v_item = v_item.clone(); let v_key = v_key.clone(); let v_keys = v_keys.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_order = v_order.clone(); let v_self = v_self.clone(); let v_subject = v_subject.clone(); let v_target = v_target.clone(); let v_values = v_values.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("sort")))) {
        cell_store(&v_direction, py_cond(py_truthy(&v_bool(py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_values, "values")], &Vec::new()), &v_int(2)))), { let v_values = v_values.clone(); move || py_subscript(&cell_load(&v_values, "values"), &v_int(1)) }, move || v_str("asc")));
        cell_store(&v_keys, py_call(&py_builtin("list"), &vec![cell_load(&v_target, "target")], &Vec::new()));
        cell_store(&v_subject, v_str("sort できるのは数値だけか文字列だけのリストです"));
    } else {
        cell_store(&v_key, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_key, "key"), py_builtin("str")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": sort_by のキーは文字列で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_direction, py_cond(py_truthy(&v_bool(py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_values, "values")], &Vec::new()), &v_int(3)))), { let v_values = v_values.clone(); move || py_subscript(&cell_load(&v_values, "values"), &v_int(2)) }, move || v_str("asc")));
        cell_store(&v_keys, v_list(vec![]));
        let t3_iter = py_iterate(&cell_load(&v_target, "target"));
        loop {
            let Some(t5_item) = py_iter_next(&t3_iter) else { break; };
            cell_store(&v_item, t5_item);
            let t6_code = py_run_loop_body({ let v_item = v_item.clone(); let v_line = v_line.clone(); let v_key = v_key.clone(); let v_keys = v_keys.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_item, "item"), py_builtin("dict")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": sort_by できるのは辞書だけのリストです"]))], &Vec::new()));
    }
    if py_truthy(&v_bool((!py_contains(&cell_load(&v_item, "item"), &cell_load(&v_key, "key"))))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": キー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' は辞書にありません", &py_fstr_value(&py_call(&py_load_global(&g_get("_evaluator_list._suggestion"), "_suggestion"), &vec![cell_load(&v_key, "key"), cell_load(&v_item, "item")], &Vec::new()), 0, "")]))], &Vec::new()));
    }
    let _ = py_call(&py_attr(&cell_load(&v_keys, "keys"), "append"), &vec![py_subscript(&cell_load(&v_item, "item"), &cell_load(&v_key, "key"))], &Vec::new());
} });
            if t6_code == 1 { break; }
        }
        cell_store(&v_subject, v_str("sort_by できるのは、キーの値が数値だけか文字列だけの辞書のリストです"));
    }
    if py_truthy(&v_bool((!py_contains(&v_tuple(vec![v_str("asc"), v_str("desc")]), &cell_load(&v_direction, "direction"))))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の向きは \"asc\" か \"desc\" で書いてください"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(!py_truthy(&py_or(&py_call(&py_builtin("all"), &vec![{ let v_keys = v_keys.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_keys, "keys")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t9_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t9_pull = t9_pull.clone(); let v_keys = v_keys.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t10_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t10_item) = t10_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t10_item);
                return Some(py_call(&py_load_global(&g_get("_evaluator_list._is_number"), "_is_number"), &vec![cell_load(&v_item, "item")], &Vec::new()));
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
} }], &Vec::new()), { let v_keys = v_keys.clone(); move || py_call(&py_builtin("all"), &vec![{ let v_keys = v_keys.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_keys, "keys")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t7_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t7_pull = t7_pull.clone(); let v_keys = v_keys.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t8_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t8_item) = t8_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t8_item);
                return Some(py_call(&py_builtin("isinstance"), &vec![cell_load(&v_item, "item"), py_builtin("str")], &Vec::new()));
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
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_subject, "subject"), 0, "")]))], &Vec::new()));
    }
    cell_store(&v_order, py_call(&py_builtin("sorted"), &vec![py_call(&py_builtin("range"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())], &Vec::new())], &py_kwargs(vec![(Some("key"), { let v_keys = v_keys.clone(); py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t11_bound = py_bind("<lambda>", &["index"], vec![], &[], vec![], args, kwargs);
let v_index = cell(t11_bound[0].clone());
py_run_func({ let v_index = v_index.clone(); let v_keys = v_keys.clone(); move || {
    signal_return(py_subscript(&cell_load(&v_keys, "keys"), &cell_load(&v_index, "index")));
} })
}) }), (Some("reverse"), v_bool(py_eq(&cell_load(&v_direction, "direction"), &v_str("desc"))))])));
    signal_return({ let v_order = v_order.clone(); let v_target = v_target.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t12_iter = py_iterate(&cell_load(&v_order, "order"));
    loop {
        let Some(t13_item) = py_iter_next(&t12_iter) else { break; };
        cell_store(&v_index, t13_item);
        items.push(py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_index, "index")));
    }
    v_list(items)
} });
} })
})), ("_set_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t14_bound = py_bind("_set_builtin", &["name", "target", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t14_bound[0].clone());
let v_target = cell(t14_bound[1].clone());
let v_values = cell(t14_bound[2].clone());
let v_line = cell(t14_bound[3].clone());
let v_self = cell(self_value.clone());
let v_other = cell(v_unbound());
py_run_func({ let v_line = v_line.clone(); let v_name = v_name.clone(); let v_other = v_other.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_values = v_values.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("unique")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_unique_items"), &vec![cell_load(&v_target, "target")], &Vec::new()));
    }
    cell_store(&v_other, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_list"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("union")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_unique_items"), &vec![v_list(py_arg_list(vec![ArgPart::Star(cell_load(&v_target, "target")), ArgPart::Star(cell_load(&v_other, "other"))]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("intersection")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_unique_items"), &vec![{ let v_target = v_target.clone(); let v_self = v_self.clone(); let v_other = v_other.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t15_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t16_item) = py_iter_next(&t15_iter) else { break; };
        cell_store(&v_item, t16_item);
        if py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_contains_equal"), &vec![cell_load(&v_other, "other"), cell_load(&v_item, "item")], &Vec::new())) {
            items.push(cell_load(&v_item, "item"));
        }
    }
    v_list(items)
} }], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("difference")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_unique_items"), &vec![{ let v_target = v_target.clone(); let v_self = v_self.clone(); let v_other = v_other.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t17_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t18_item) = py_iter_next(&t17_iter) else { break; };
        cell_store(&v_item, t18_item);
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_contains_equal"), &vec![cell_load(&v_other, "other"), cell_load(&v_item, "item")], &Vec::new())))) {
            items.push(cell_load(&v_item, "item"));
        }
    }
    v_list(items)
} }], &Vec::new()));
    }
    signal_return(v_list(py_arg_list(vec![ArgPart::Star(py_call(&py_attr(&cell_load(&v_self, "self"), "_unique_items"), &vec![{ let v_target = v_target.clone(); let v_self = v_self.clone(); let v_other = v_other.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t19_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t20_item) = py_iter_next(&t19_iter) else { break; };
        cell_store(&v_item, t20_item);
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_contains_equal"), &vec![cell_load(&v_other, "other"), cell_load(&v_item, "item")], &Vec::new())))) {
            items.push(cell_load(&v_item, "item"));
        }
    }
    v_list(items)
} }], &Vec::new())), ArgPart::Star(py_call(&py_attr(&cell_load(&v_self, "self"), "_unique_items"), &vec![{ let v_other = v_other.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t21_iter = py_iterate(&cell_load(&v_other, "other"));
    loop {
        let Some(t22_item) = py_iter_next(&t21_iter) else { break; };
        cell_store(&v_item, t22_item);
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_contains_equal"), &vec![cell_load(&v_target, "target"), cell_load(&v_item, "item")], &Vec::new())))) {
            items.push(cell_load(&v_item, "item"));
        }
    }
    v_list(items)
} }], &Vec::new()))])));
} })
})), ("_aggregate_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t23_bound = py_bind("_aggregate_builtin", &["name", "target", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t23_bound[0].clone());
let v_target = cell(t23_bound[1].clone());
let v_values = cell(t23_bound[2].clone());
let v_line = cell(t23_bound[3].clone());
let v_self = cell(self_value.clone());
let v_entries = cell(v_unbound());
let v_entry = cell(v_unbound());
let v_item = cell(v_unbound());
let v_key = cell(v_unbound());
py_run_func({ let v_entries = v_entries.clone(); let v_entry = v_entry.clone(); let v_item = v_item.clone(); let v_key = v_key.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_values = v_values.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("tally")))) {
        cell_store(&v_entries, v_list(vec![]));
        let t24_iter = py_iterate(&cell_load(&v_target, "target"));
        loop {
            let Some(t26_item) = py_iter_next(&t24_iter) else { break; };
            cell_store(&v_item, t26_item);
            let t27_code = py_run_loop_body({ let v_entry = v_entry.clone(); let v_self = v_self.clone(); let v_entries = v_entries.clone(); let v_item = v_item.clone(); move || {
    cell_store(&v_entry, py_call(&py_attr(&cell_load(&v_self, "self"), "_find_entry"), &vec![cell_load(&v_entries, "entries"), v_str("value"), cell_load(&v_item, "item")], &Vec::new()));
    if py_truthy(&v_bool(py_is(&cell_load(&v_entry, "entry"), &v_none()))) {
        let _ = py_call(&py_attr(&cell_load(&v_entries, "entries"), "append"), &vec![py_dict_literal(vec![(Some(v_str("value")), cell_load(&v_item, "item")), (Some(v_str("count")), v_int(1))])], &Vec::new());
    } else {
        let t28_obj = cell_load(&v_entry, "entry");
        let t29_idx = v_str("count");
        py_set_item(&t28_obj, &t29_idx, &py_aug_assign("+", &py_subscript(&t28_obj, &t29_idx), &v_int(1)));
    }
} });
            if t27_code == 1 { break; }
        }
        signal_return(cell_load(&v_entries, "entries"));
    }
    cell_store(&v_key, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_key"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    cell_store(&v_entries, v_list(vec![]));
    let t30_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t32_item) = py_iter_next(&t30_iter) else { break; };
        cell_store(&v_item, t32_item);
        let t33_code = py_run_loop_body({ let v_item = v_item.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_key = v_key.clone(); let v_entry = v_entry.clone(); let v_self = v_self.clone(); let v_entries = v_entries.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_item, "item"), py_builtin("dict")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは辞書だけのリストです"]))], &Vec::new()));
    }
    if py_truthy(&v_bool((!py_contains(&cell_load(&v_item, "item"), &cell_load(&v_key, "key"))))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": キー '", &py_fstr_value(&cell_load(&v_key, "key"), 0, ""), "' は辞書にありません", &py_fstr_value(&py_call(&py_load_global(&g_get("_evaluator_list._suggestion"), "_suggestion"), &vec![cell_load(&v_key, "key"), cell_load(&v_item, "item")], &Vec::new()), 0, "")]))], &Vec::new()));
    }
    cell_store(&v_entry, py_call(&py_attr(&cell_load(&v_self, "self"), "_find_entry"), &vec![cell_load(&v_entries, "entries"), v_str("key"), py_subscript(&cell_load(&v_item, "item"), &cell_load(&v_key, "key"))], &Vec::new()));
    if py_truthy(&v_bool(py_is(&cell_load(&v_entry, "entry"), &v_none()))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("group_by")))) {
            cell_store(&v_entry, py_dict_literal(vec![(Some(v_str("key")), py_subscript(&cell_load(&v_item, "item"), &cell_load(&v_key, "key"))), (Some(v_str("items")), v_list(vec![]))]));
        } else {
            cell_store(&v_entry, py_dict_literal(vec![(Some(v_str("key")), py_subscript(&cell_load(&v_item, "item"), &cell_load(&v_key, "key"))), (Some(v_str("count")), v_int(0))]));
        }
        let _ = py_call(&py_attr(&cell_load(&v_entries, "entries"), "append"), &vec![cell_load(&v_entry, "entry")], &Vec::new());
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("group_by")))) {
        let _ = py_call(&py_attr(&py_subscript(&cell_load(&v_entry, "entry"), &v_str("items")), "append"), &vec![cell_load(&v_item, "item")], &Vec::new());
    } else {
        let t34_obj = cell_load(&v_entry, "entry");
        let t35_idx = v_str("count");
        py_set_item(&t34_obj, &t35_idx, &py_aug_assign("+", &py_subscript(&t34_obj, &t35_idx), &v_int(1)));
    }
} });
        if t33_code == 1 { break; }
    }
    signal_return(cell_load(&v_entries, "entries"));
} })
})), ("_find_entry", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t36_bound = py_bind("_find_entry", &["entries", "field", "wanted"], vec![], &[], vec![], args, kwargs);
let v_entries = cell(t36_bound[0].clone());
let v_field = cell(t36_bound[1].clone());
let v_wanted = cell(t36_bound[2].clone());
let v_self = cell(self_value.clone());
let v_entry = cell(v_unbound());
py_run_func({ let v_entries = v_entries.clone(); let v_entry = v_entry.clone(); let v_field = v_field.clone(); let v_self = v_self.clone(); let v_wanted = v_wanted.clone(); move || {
    let t37_iter = py_iterate(&cell_load(&v_entries, "entries"));
    loop {
        let Some(t39_item) = py_iter_next(&t37_iter) else { break; };
        cell_store(&v_entry, t39_item);
        let t40_code = py_run_loop_body({ let v_self = v_self.clone(); let v_entry = v_entry.clone(); let v_field = v_field.clone(); let v_wanted = v_wanted.clone(); move || {
    if py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_equal"), &vec![py_subscript(&cell_load(&v_entry, "entry"), &cell_load(&v_field, "field")), cell_load(&v_wanted, "wanted"), py_call(&py_builtin("set"), &Vec::new(), &Vec::new())], &Vec::new())) {
        signal_return(cell_load(&v_entry, "entry"));
    }
} });
        if t40_code == 1 { break; }
    }
    signal_return(v_none());
} })
})), ("_unique_items", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t41_bound = py_bind("_unique_items", &["items"], vec![], &[], vec![], args, kwargs);
let v_items = cell(t41_bound[0].clone());
let v_self = cell(self_value.clone());
let v_item = cell(v_unbound());
let v_result = cell(v_unbound());
py_run_func({ let v_item = v_item.clone(); let v_items = v_items.clone(); let v_result = v_result.clone(); let v_self = v_self.clone(); move || {
    cell_store(&v_result, v_list(vec![]));
    let t42_iter = py_iterate(&cell_load(&v_items, "items"));
    loop {
        let Some(t44_item) = py_iter_next(&t42_iter) else { break; };
        cell_store(&v_item, t44_item);
        let t45_code = py_run_loop_body({ let v_self = v_self.clone(); let v_result = v_result.clone(); let v_item = v_item.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_contains_equal"), &vec![cell_load(&v_result, "result"), cell_load(&v_item, "item")], &Vec::new())))) {
        let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![cell_load(&v_item, "item")], &Vec::new());
    }
} });
        if t45_code == 1 { break; }
    }
    signal_return(cell_load(&v_result, "result"));
} })
})), ("_contains_equal", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t46_bound = py_bind("_contains_equal", &["items", "wanted"], vec![], &[], vec![], args, kwargs);
let v_items = cell(t46_bound[0].clone());
let v_wanted = cell(t46_bound[1].clone());
let v_self = cell(self_value.clone());
py_run_func({ let v_items = v_items.clone(); let v_self = v_self.clone(); let v_wanted = v_wanted.clone(); move || {
    signal_return(py_call(&py_builtin("any"), &vec![{ let v_items = v_items.clone(); let v_self = v_self.clone(); let v_wanted = v_wanted.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_items, "items")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t47_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t47_pull = t47_pull.clone(); let v_items = v_items.clone(); let v_self = v_self.clone(); let v_wanted = v_wanted.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t48_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t48_item) = t48_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t48_item);
                return Some(py_call(&py_attr(&cell_load(&v_self, "self"), "_equal"), &vec![cell_load(&v_item, "item"), cell_load(&v_wanted, "wanted"), py_call(&py_builtin("set"), &Vec::new(), &Vec::new())], &Vec::new()));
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
})), ("_list_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t49_bound = py_bind("_list_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t49_bound[0].clone());
let v_values = cell(t49_bound[1].clone());
let v_line = cell(t49_bound[2].clone());
let v_self = cell(self_value.clone());
let v_item = cell(v_unbound());
let v_position = cell(v_unbound());
let v_target = cell(v_unbound());
let v_total = cell(v_unbound());
py_run_func({ let v_item = v_item.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_position = v_position.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_total = v_total.clone(); let v_values = v_values.clone(); move || {
    cell_store(&v_target, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_list"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("reverse")))) {
        signal_return(py_call(&py_builtin("list"), &vec![py_call(&py_builtin("reversed"), &vec![cell_load(&v_target, "target")], &Vec::new())], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("sort"), v_str("sort_by")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_sort_builtin"), &vec![cell_load(&v_name, "name"), cell_load(&v_target, "target"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("unique"), v_str("union"), v_str("intersection"), v_str("difference"), v_str("symmetric_difference")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_set_builtin"), &vec![cell_load(&v_name, "name"), cell_load(&v_target, "target"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("tally"), v_str("group_by"), v_str("count_by")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_aggregate_builtin"), &vec![cell_load(&v_name, "name"), cell_load(&v_target, "target"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("index_of")))) {
        let t50_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_target, "target")], &Vec::new()));
        loop {
            let Some(t52_item) = py_iter_next(&t50_iter) else { break; };
            let t53_unpack = py_unpack(&t52_item, 2);
            cell_store(&v_position, t53_unpack[0].clone());
            cell_store(&v_item, t53_unpack[1].clone());
            let t54_code = py_run_loop_body({ let v_self = v_self.clone(); let v_item = v_item.clone(); let v_values = v_values.clone(); let v_position = v_position.clone(); move || {
    if py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_equal"), &vec![cell_load(&v_item, "item"), py_subscript(&cell_load(&v_values, "values"), &v_int(1)), py_call(&py_builtin("set"), &Vec::new(), &Vec::new())], &Vec::new())) {
        signal_return(cell_load(&v_position, "position"));
    }
} });
            if t54_code == 1 { break; }
        }
        signal_return(py_unary("-", &v_int(1)));
    }
    let t55_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t57_item) = py_iter_next(&t55_iter) else { break; };
        cell_store(&v_item, t57_item);
        let t58_code = py_run_loop_body({ let v_item = v_item.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_load_global(&g_get("_evaluator_list._is_number"), "_is_number"), &vec![cell_load(&v_item, "item")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは数値だけのリストです"]))], &Vec::new()));
    }
} });
        if t58_code == 1 { break; }
    }
    if py_truthy(&py_and(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("average"))), { let v_target = v_target.clone(); move || v_bool(!py_truthy(&cell_load(&v_target, "target"))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 空のリストの平均は求められません"]))], &Vec::new()));
    }
    let t60_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_total = v_total.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); move || {
    cell_store(&v_total, py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![cell_load(&v_target, "target")], &Vec::new()));
} }));
    match t60_result {
        Ok(()) => {}
        Err(t61_exc) => {
            let t61_exc = match t61_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t62_matched = false;
            if !t62_matched && py_exc_matches(&t61_exc, &py_builtin("OverflowError")) {
                t62_matched = true;
                py_current_exc_push(t61_exc.clone());
                let t63_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                if let Err(payload) = t63_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t62_matched {
                py_raise_value(t61_exc);
            }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("sum")))) {
        signal_return(cell_load(&v_total, "total"));
    }
    let t65_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_total = v_total.clone(); let v_target = v_target.clone(); move || {
    signal_return(py_bin_op("/", &cell_load(&v_total, "total"), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())));
} }));
    match t65_result {
        Ok(()) => {}
        Err(t66_exc) => {
            let t66_exc = match t66_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t67_matched = false;
            if !t67_matched && py_exc_matches(&t66_exc, &py_builtin("OverflowError")) {
                t67_matched = true;
                py_current_exc_push(t66_exc.clone());
                let t68_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                if let Err(payload) = t68_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t67_matched {
                py_raise_value(t66_exc);
            }
        }
    }
} })
}))], t1_class_vars.clone());
    g_set("_evaluator_list._ListMixin", t69_class);
}
