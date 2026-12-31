// 📌 生成コード: src/asl/_evaluator_list_expansion.py から gen.py で変換（手編集しない）
#![allow(unused_variables, unused_mut, dead_code, clippy::type_complexity, clippy::never_loop, clippy::needless_return)]
use crate::*;

pub fn asl_init__evaluator_list_expansion() {
    g_set("_evaluator_list_expansion.math", py_module_of("math"));
    g_set("_evaluator_list_expansion._LIST_RESULT_LIMIT", py_load_global(&g_get("_evaluator_common._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT"));
    g_set("_evaluator_list_expansion.AslRuntimeError", py_load_global(&g_get("_evaluator_common.AslRuntimeError"), "AslRuntimeError"));
    g_set("_evaluator_list_expansion._is_number", py_load_global(&g_get("_evaluator_common._is_number"), "_is_number"));
    let t1_class_vars: std::rc::Rc<std::cell::RefCell<std::collections::HashMap<String, Value>>> = std::rc::Rc::new(std::cell::RefCell::new(std::collections::HashMap::new()));
    let t262_class = py_make_class("_ListExpansionMixin", vec![], vec![("_list_expansion8_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t2_bound = py_bind("_list_expansion8_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t2_bound[0].clone());
let v_values = cell(t2_bound[1].clone());
let v_line = cell(t2_bound[2].clone());
let v_self = cell(self_value.clone());
let v_base = cell(v_unbound());
let v_common = cell(v_unbound());
let v_count = cell(v_unbound());
let v_end = cell(v_unbound());
let v_extra = cell(v_unbound());
let v_groups = cell(v_unbound());
let v_index = cell(v_unbound());
let v_item = cell(v_unbound());
let v_kinds = cell(v_unbound());
let v_other = cell(v_unbound());
let v_other_kinds = cell(v_unbound());
let v_positions = cell(v_unbound());
let v_result = cell(v_unbound());
let v_size = cell(v_unbound());
let v_start = cell(v_unbound());
let v_step = cell(v_unbound());
let v_target = cell(v_unbound());
let v_target_kinds = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_target, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_list", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("remove_last_value"), v_str("replace_first_value"), v_str("replace_last_value")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_positions, { let v_target = v_target.clone(); let v_self = v_self.clone(); let v_values = v_values.clone(); {
    let v_item = cell(v_unbound());
    let v_position = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t3_iter = py_iterate(&py_call_no_kw(&py_builtin("enumerate"), &[cell_load(&v_target, "target")]));
    loop {
        let Some(t4_item) = py_iter_next(&t3_iter) else { break; };
        let t5_unpack = py_unpack(&t4_item, 2);
        cell_store(&v_position, t5_unpack[0].clone());
        cell_store(&v_item, t5_unpack[1].clone());
        if py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_equal", &[cell_load(&v_item, "item"), py_subscript(&cell_load(&v_values, "values"), &v_int(1)), py_call_no_kw(&py_builtin("set"), &[])])) {
            items.push(cell_load(&v_position, "position"));
        }
    }
    v_list(items)
} });
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_positions, "positions")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の値はリストにありません"]))]));
    }
    cell_store(&v_result, py_call_no_kw(&py_builtin("list"), &[cell_load(&v_target, "target")]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("remove_last_value")))) {
        py_del_item(&cell_load(&v_result, "result"), &py_subscript(&cell_load(&v_positions, "positions"), &py_unary("-", &v_int(1))));
    } else {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("replace_first_value")))) {
            py_set_item(&cell_load(&v_result, "result"), &py_subscript(&cell_load(&v_positions, "positions"), &v_int(0)), &py_subscript(&cell_load(&v_values, "values"), &v_int(2)));
        } else {
            py_set_item(&cell_load(&v_result, "result"), &py_subscript(&cell_load(&v_positions, "positions"), &py_unary("-", &v_int(1))), &py_subscript(&cell_load(&v_values, "values"), &v_int(2)));
        }
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("trim_start_value"), v_str("trim_end_value")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_start, v_int(0));
    cell_store(&v_end, py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("trim_start_value")))) {
        while py_truthy(&py_and(&v_bool(py_compare_op("<", &cell_load(&v_start, "start"), &cell_load(&v_end, "end"))), { let v_self = v_self.clone(); let v_target = v_target.clone(); let v_start = v_start.clone(); let v_values = v_values.clone(); move || py_call_method_no_kw(&cell_load(&v_self, "self"), "_equal", &[py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_start, "start")), py_subscript(&cell_load(&v_values, "values"), &v_int(1)), py_call_no_kw(&py_builtin("set"), &[])]) })) {
            cell_store(&v_start, py_aug_assign("+", &cell_load(&v_start, "start"), &v_int(1)));
        }
    } else {
        while py_truthy(&py_and(&v_bool(py_compare_op(">", &cell_load(&v_end, "end"), &cell_load(&v_start, "start"))), { let v_self = v_self.clone(); let v_target = v_target.clone(); let v_end = v_end.clone(); let v_values = v_values.clone(); move || py_call_method_no_kw(&cell_load(&v_self, "self"), "_equal", &[py_subscript(&cell_load(&v_target, "target"), &py_bin_op("-", &cell_load(&v_end, "end"), &v_int(1))), py_subscript(&cell_load(&v_values, "values"), &v_int(1)), py_call_no_kw(&py_builtin("set"), &[])]) })) {
            cell_store(&v_end, py_aug_assign("-", &cell_load(&v_end, "end"), &v_int(1)));
        }
    }
    return py_call_no_kw(&py_builtin("list"), &[py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: cell_load(&v_end, "end"), step: v_none() })))]);
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("group_consecutive"), v_str("run_lengths"), v_str("run_values")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_groups, v_list(vec![]));
    let t8_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t10_item) = py_iter_next(&t8_iter) else { break; };
        cell_store(&v_item, t10_item);
        if py_truthy(&py_and(&cell_load(&v_groups, "groups"), { let v_self = v_self.clone(); let v_groups = v_groups.clone(); let v_item = v_item.clone(); move || py_call_method_no_kw(&cell_load(&v_self, "self"), "_equal", &[py_subscript(&py_subscript(&cell_load(&v_groups, "groups"), &py_unary("-", &v_int(1))), &v_int(0)), cell_load(&v_item, "item"), py_call_no_kw(&py_builtin("set"), &[])]) })) {
            let _ = py_call_method_no_kw(&py_subscript(&cell_load(&v_groups, "groups"), &py_unary("-", &v_int(1))), "append", &[cell_load(&v_item, "item")]);
        } else {
            let _ = py_call_method_no_kw(&cell_load(&v_groups, "groups"), "append", &[v_list(vec![cell_load(&v_item, "item")])]);
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("group_consecutive")))) {
        return cell_load(&v_groups, "groups");
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("run_lengths")))) {
        return { let v_groups = v_groups.clone(); {
    let v_group = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t11_iter = py_iterate(&cell_load(&v_groups, "groups"));
    loop {
        let Some(t12_item) = py_iter_next(&t11_iter) else { break; };
        cell_store(&v_group, t12_item);
        items.push(py_call_no_kw(&py_builtin("len"), &[cell_load(&v_group, "group")]));
    }
    v_list(items)
} };
    }
    return { let v_groups = v_groups.clone(); {
    let v_group = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t13_iter = py_iterate(&cell_load(&v_groups, "groups"));
    loop {
        let Some(t14_item) = py_iter_next(&t13_iter) else { break; };
        cell_store(&v_group, t14_item);
        items.push(py_subscript(&cell_load(&v_group, "group"), &v_int(0)));
    }
    v_list(items)
} };
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("split_into")))) {
    cell_store(&v_count, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("個数")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(1))), { let v_count = v_count.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_count, "count"), &v_int(10000))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": split_into の個数は 1 から 10000 までで書いてください"]))]));
    }
    let t15_unpack = py_unpack(&py_call_no_kw(&py_builtin("divmod"), &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), cell_load(&v_count, "count")]), 2);
    cell_store(&v_base, t15_unpack[0].clone());
    cell_store(&v_extra, t15_unpack[1].clone());
    cell_store(&v_result, v_list(vec![]));
    cell_store(&v_start, v_int(0));
    let t16_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_count, "count")]));
    loop {
        let Some(t18_item) = py_iter_next(&t16_iter) else { break; };
        cell_store(&v_index, t18_item);
        cell_store(&v_size, py_bin_op("+", &cell_load(&v_base, "base"), &py_cond(py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_index, "index"), &cell_load(&v_extra, "extra")))), move || v_int(1), move || v_int(0))));
        let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[py_call_no_kw(&py_builtin("list"), &[py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_start, "start"), &cell_load(&v_size, "size")), step: v_none() })))])]);
        cell_store(&v_start, py_aug_assign("+", &cell_load(&v_start, "start"), &cell_load(&v_size, "size")));
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("windows_with_step")))) {
    cell_store(&v_size, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("大きさ")]));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_size, "size"), &v_int(1)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": windows_with_step の大きさは 1 以上で書いてください"]))]));
    }
    cell_store(&v_step, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("間隔")]));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_step, "step"), &v_int(1)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": windows_with_step の間隔は 1 以上で書いてください"]))]));
    }
    return { let v_target = v_target.clone(); let v_size = v_size.clone(); let v_step = v_step.clone(); {
    let v_start = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t19_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(0), py_bin_op("+", &py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &cell_load(&v_size, "size")), &v_int(1)), cell_load(&v_step, "step")]));
    loop {
        let Some(t20_item) = py_iter_next(&t19_iter) else { break; };
        cell_store(&v_start, t20_item);
        items.push(py_call_no_kw(&py_builtin("list"), &[py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_start, "start"), &cell_load(&v_size, "size")), step: v_none() })))]));
    }
    v_list(items)
} };
}
cell_store(&v_other, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_list", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
cell_store(&v_kinds, { let v_self = v_self.clone(); py_func("kinds", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t21_bound = py_bind("kinds", &["items"], vec![], &[], vec![], args, kwargs);
let v_items = cell(t21_bound[0].clone());
let v_found = cell(v_unbound());
let v_item = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_found, v_list(vec![]));
let t22_iter = py_iterate(&cell_load(&v_items, "items"));
loop {
    let Some(t24_item) = py_iter_next(&t22_iter) else { break; };
    cell_store(&v_item, t24_item);
    if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("any"), &[{ let v_found = v_found.clone(); let v_self = v_self.clone(); let v_item = v_item.clone(); {
    let v_kind = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_found, "found")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t25_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_kind = v_kind.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t25_pull = t25_pull.clone(); let v_found = v_found.clone(); let v_self = v_self.clone(); let v_item = v_item.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t26_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t26_item) = t26_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_kind, t26_item);
                return Some(py_call_method_no_kw(&cell_load(&v_self, "self"), "_equal", &[cell_load(&v_kind, "kind"), cell_load(&v_item, "item"), py_call_no_kw(&py_builtin("set"), &[])]));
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
        let _ = py_call_method_no_kw(&cell_load(&v_found, "found"), "append", &[cell_load(&v_item, "item")]);
    }
}
return cell_load(&v_found, "found");
}) });
cell_store(&v_target_kinds, py_call_no_kw(&cell_load(&v_kinds, "kinds"), &[cell_load(&v_target, "target")]));
cell_store(&v_other_kinds, py_call_no_kw(&cell_load(&v_kinds, "kinds"), &[cell_load(&v_other, "other")]));
cell_store(&v_common, { let v_target_kinds = v_target_kinds.clone(); let v_other_kinds = v_other_kinds.clone(); let v_self = v_self.clone(); {
    let v_kind = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t27_iter = py_iterate(&cell_load(&v_target_kinds, "target_kinds"));
    loop {
        let Some(t28_item) = py_iter_next(&t27_iter) else { break; };
        cell_store(&v_kind, t28_item);
        if py_truthy(&py_call_no_kw(&py_builtin("any"), &[{ let v_other_kinds = v_other_kinds.clone(); let v_self = v_self.clone(); let v_kind = v_kind.clone(); {
    let v_other_kind = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_other_kinds, "other_kinds")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t29_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_other_kind = v_other_kind.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t29_pull = t29_pull.clone(); let v_other_kinds = v_other_kinds.clone(); let v_self = v_self.clone(); let v_kind = v_kind.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t30_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t30_item) = t30_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_other_kind, t30_item);
                return Some(py_call_method_no_kw(&cell_load(&v_self, "self"), "_equal", &[cell_load(&v_kind, "kind"), cell_load(&v_other_kind, "other_kind"), py_call_no_kw(&py_builtin("set"), &[])]));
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
            items.push(cell_load(&v_kind, "kind"));
        }
    }
    v_list(items)
} });
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_common")))) {
    return py_call_no_kw(&py_builtin("len"), &[cell_load(&v_common, "common")]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_subset")))) {
    return v_bool(py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_common, "common")]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target_kinds, "target_kinds")])));
}
return v_bool(!py_truthy(&cell_load(&v_common, "common")));
})), ("_list_expansion9_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t31_bound = py_bind("_list_expansion9_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t31_bound[0].clone());
let v_values = cell(t31_bound[1].clone());
let v_line = cell(t31_bound[2].clone());
let v_self = cell(self_value.clone());
let v_chosen = cell(v_unbound());
let v_counts = cell(v_unbound());
let v_destination = cell(v_unbound());
let v_item = cell(v_unbound());
let v_kind = cell(v_unbound());
let v_kinds = cell(v_unbound());
let v_lengths = cell(v_unbound());
let v_other = cell(v_unbound());
let v_position = cell(v_unbound());
let v_positions = cell(v_unbound());
let v_previous = cell(v_unbound());
let v_raw = cell(v_unbound());
let v_raw_positions = cell(v_unbound());
let v_result = cell(v_unbound());
let v_rows = cell(v_unbound());
let v_size = cell(v_unbound());
let v_source = cell(v_unbound());
let v_target = cell(v_unbound());
let v_wanted = cell(v_unbound());
let v_wanted_count = cell(v_unbound());
let v_width = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_target, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_list", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("take_at_indices"), v_str("drop_at_indices"), v_str("replace_at_indices")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_raw_positions, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_list", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    cell_store(&v_positions, v_list(vec![]));
    let t32_iter = py_iterate(&cell_load(&v_raw_positions, "raw_positions"));
    loop {
        let Some(t34_item) = py_iter_next(&t32_iter) else { break; };
        cell_store(&v_raw, t34_item);
        cell_store(&v_position, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[cell_load(&v_raw, "raw"), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("位置")]));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_position, "position"), &v_int(0))), { let v_position = v_position.clone(); let v_target = v_target.clone(); move || v_bool(py_compare_op(">=", &cell_load(&v_position, "position"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]))) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の位置 ", &py_fstr_value(&cell_load(&v_position, "position"), 0, ""), " は範囲外です（要素は ", &py_fstr_value(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), 0, ""), " 個です）"]))]));
        }
        let _ = py_call_method_no_kw(&cell_load(&v_positions, "positions"), "append", &[cell_load(&v_position, "position")]);
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("take_at_indices")))) {
        return { let v_positions = v_positions.clone(); let v_target = v_target.clone(); {
    let v_position = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t35_iter = py_iterate(&cell_load(&v_positions, "positions"));
    loop {
        let Some(t36_item) = py_iter_next(&t35_iter) else { break; };
        cell_store(&v_position, t36_item);
        items.push(py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_position, "position")));
    }
    v_list(items)
} };
    }
    cell_store(&v_chosen, py_call_no_kw(&py_builtin("set"), &[cell_load(&v_positions, "positions")]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("drop_at_indices")))) {
        return { let v_target = v_target.clone(); let v_chosen = v_chosen.clone(); {
    let v_item = cell(v_unbound());
    let v_position = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t37_iter = py_iterate(&py_call_no_kw(&py_builtin("enumerate"), &[cell_load(&v_target, "target")]));
    loop {
        let Some(t38_item) = py_iter_next(&t37_iter) else { break; };
        let t39_unpack = py_unpack(&t38_item, 2);
        cell_store(&v_position, t39_unpack[0].clone());
        cell_store(&v_item, t39_unpack[1].clone());
        if py_truthy(&v_bool(!py_contains(&cell_load(&v_chosen, "chosen"), &cell_load(&v_position, "position")))) {
            items.push(cell_load(&v_item, "item"));
        }
    }
    v_list(items)
} };
    }
    return { let v_target = v_target.clone(); let v_chosen = v_chosen.clone(); let v_values = v_values.clone(); {
    let v_item = cell(v_unbound());
    let v_position = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t40_iter = py_iterate(&py_call_no_kw(&py_builtin("enumerate"), &[cell_load(&v_target, "target")]));
    loop {
        let Some(t41_item) = py_iter_next(&t40_iter) else { break; };
        let t42_unpack = py_unpack(&t41_item, 2);
        cell_store(&v_position, t42_unpack[0].clone());
        cell_store(&v_item, t42_unpack[1].clone());
        items.push(py_cond(py_truthy(&v_bool(py_contains(&cell_load(&v_chosen, "chosen"), &cell_load(&v_position, "position")))), { let v_values = v_values.clone(); move || py_subscript(&cell_load(&v_values, "values"), &v_int(2)) }, { let v_item = v_item.clone(); move || cell_load(&v_item, "item") }));
    }
    v_list(items)
} };
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("move_element")))) {
    cell_store(&v_source, py_call_method_no_kw(&cell_load(&v_self, "self"), "_list_position", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    cell_store(&v_destination, py_call_method_no_kw(&cell_load(&v_self, "self"), "_list_position", &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    cell_store(&v_result, py_call_no_kw(&py_builtin("list"), &[cell_load(&v_target, "target")]));
    let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "insert", &[cell_load(&v_destination, "destination"), py_call_method_no_kw(&cell_load(&v_result, "result"), "pop", &[cell_load(&v_source, "source")])]);
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("remove_values"), v_str("keep_values")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_wanted, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_list", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    return { let v_target = v_target.clone(); let v_wanted = v_wanted.clone(); let v_self = v_self.clone(); let v_name = v_name.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t43_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t44_item) = py_iter_next(&t43_iter) else { break; };
        cell_store(&v_item, t44_item);
        if py_truthy(&v_bool(py_eq(&py_call_no_kw(&py_builtin("any"), &[{ let v_wanted = v_wanted.clone(); let v_self = v_self.clone(); let v_item = v_item.clone(); {
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_wanted, "wanted")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t45_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t45_pull = t45_pull.clone(); let v_wanted = v_wanted.clone(); let v_self = v_self.clone(); let v_item = v_item.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t46_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t46_item) = t46_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_value, t46_item);
                return Some(py_call_method_no_kw(&cell_load(&v_self, "self"), "_equal", &[cell_load(&v_item, "item"), cell_load(&v_value, "value"), py_call_no_kw(&py_builtin("set"), &[])]));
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
} }]), &v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("keep_values")))))) {
            items.push(cell_load(&v_item, "item"));
        }
    }
    v_list(items)
} };
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("count_runs"), v_str("longest_run_length"), v_str("shortest_run_length")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_lengths, v_list(vec![]));
    cell_store(&v_previous, v_none());
    let t47_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t49_item) = py_iter_next(&t47_iter) else { break; };
        cell_store(&v_item, t49_item);
        if py_truthy(&py_and(&cell_load(&v_lengths, "lengths"), { let v_self = v_self.clone(); let v_previous = v_previous.clone(); let v_item = v_item.clone(); move || py_call_method_no_kw(&cell_load(&v_self, "self"), "_equal", &[cell_load(&v_previous, "previous"), cell_load(&v_item, "item"), py_call_no_kw(&py_builtin("set"), &[])]) })) {
            let t50_obj = cell_load(&v_lengths, "lengths");
            let t51_idx = py_unary("-", &v_int(1));
            py_set_item(&t50_obj, &t51_idx, &py_aug_assign("+", &py_subscript(&t50_obj, &t51_idx), &v_int(1)));
        } else {
            let _ = py_call_method_no_kw(&cell_load(&v_lengths, "lengths"), "append", &[v_int(1)]);
        }
        cell_store(&v_previous, cell_load(&v_item, "item"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_runs")))) {
        return py_call_no_kw(&py_builtin("len"), &[cell_load(&v_lengths, "lengths")]);
    }
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_lengths, "lengths")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 空のリストの", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), "は求められません"]))]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("longest_run_length")))) {
        return py_call_no_kw(&py_builtin("max"), &[cell_load(&v_lengths, "lengths")]);
    }
    return py_call_no_kw(&py_builtin("min"), &[cell_load(&v_lengths, "lengths")]);
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("most_common_values"), v_str("least_common_values")]), &cell_load(&v_name, "name")))) {
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_target, "target")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 空のリストの", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), "は求められません"]))]));
    }
    cell_store(&v_kinds, v_list(vec![]));
    let t52_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t54_item) = py_iter_next(&t52_iter) else { break; };
        cell_store(&v_item, t54_item);
        let t55_iter = py_iterate(&cell_load(&v_kinds, "kinds"));
        let mut t56_broke = false;
        loop {
            let Some(t57_item) = py_iter_next(&t55_iter) else { break; };
            cell_store(&v_kind, t57_item);
            if py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_equal", &[py_subscript(&cell_load(&v_kind, "kind"), &v_int(0)), cell_load(&v_item, "item"), py_call_no_kw(&py_builtin("set"), &[])])) {
                py_set_item(&cell_load(&v_kind, "kind"), &v_int(1), &py_bin_op("+", &py_call_no_kw(&py_builtin("int"), &[py_subscript(&cell_load(&v_kind, "kind"), &v_int(1))]), &v_int(1)));
                t56_broke = true;
                break;
            }
        }
        if !t56_broke {
            let _ = py_call_method_no_kw(&cell_load(&v_kinds, "kinds"), "append", &[v_list(vec![cell_load(&v_item, "item"), v_int(1)])]);
        }
    }
    cell_store(&v_counts, { let v_kinds = v_kinds.clone(); {
    let v_kind = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t58_iter = py_iterate(&cell_load(&v_kinds, "kinds"));
    loop {
        let Some(t59_item) = py_iter_next(&t58_iter) else { break; };
        cell_store(&v_kind, t59_item);
        items.push(py_call_no_kw(&py_builtin("int"), &[py_subscript(&cell_load(&v_kind, "kind"), &v_int(1))]));
    }
    v_list(items)
} });
    cell_store(&v_wanted_count, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("most_common_values")))), { let v_counts = v_counts.clone(); move || py_call_no_kw(&py_builtin("max"), &[cell_load(&v_counts, "counts")]) }, { let v_counts = v_counts.clone(); move || py_call_no_kw(&py_builtin("min"), &[cell_load(&v_counts, "counts")]) }));
    return { let v_kinds = v_kinds.clone(); let v_wanted_count = v_wanted_count.clone(); {
    let v_kind = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t60_iter = py_iterate(&cell_load(&v_kinds, "kinds"));
    loop {
        let Some(t61_item) = py_iter_next(&t60_iter) else { break; };
        cell_store(&v_kind, t61_item);
        if py_truthy(&v_bool(py_eq(&py_call_no_kw(&py_builtin("int"), &[py_subscript(&cell_load(&v_kind, "kind"), &v_int(1))]), &cell_load(&v_wanted_count, "wanted_count")))) {
            items.push(py_subscript(&cell_load(&v_kind, "kind"), &v_int(0)));
        }
    }
    v_list(items)
} };
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("zip_longest_lists")))) {
    cell_store(&v_other, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_list", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    cell_store(&v_size, py_call_no_kw(&py_builtin("max"), &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), py_call_no_kw(&py_builtin("len"), &[cell_load(&v_other, "other")])]));
    return { let v_size = v_size.clone(); let v_target = v_target.clone(); let v_values = v_values.clone(); let v_other = v_other.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t62_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_size, "size")]));
    loop {
        let Some(t63_item) = py_iter_next(&t62_iter) else { break; };
        cell_store(&v_index, t63_item);
        items.push(v_list(vec![py_cond(py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_index, "index"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])))), { let v_target = v_target.clone(); let v_index = v_index.clone(); move || py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_index, "index")) }, { let v_values = v_values.clone(); move || py_subscript(&cell_load(&v_values, "values"), &v_int(2)) }), py_cond(py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_index, "index"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_other, "other")])))), { let v_other = v_other.clone(); let v_index = v_index.clone(); move || py_subscript(&cell_load(&v_other, "other"), &cell_load(&v_index, "index")) }, { let v_values = v_values.clone(); move || py_subscript(&cell_load(&v_values, "values"), &v_int(2)) })]));
    }
    v_list(items)
} };
}
cell_store(&v_rows, { let v_target = v_target.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); {
    let v_row = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t64_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t65_item) = py_iter_next(&t64_iter) else { break; };
        cell_store(&v_row, t65_item);
        items.push(py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_list", &[cell_load(&v_row, "row"), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    }
    v_list(items)
} });
cell_store(&v_width, py_call(&py_builtin("max"), &[{ let v_rows = v_rows.clone(); {
    let v_row = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_rows, "rows")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t66_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_row = v_row.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t66_pull = t66_pull.clone(); let v_rows = v_rows.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t67_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t67_item) = t67_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_row, t67_item);
                return Some(py_call_no_kw(&py_builtin("len"), &[cell_load(&v_row, "row")]));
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
} }], &py_kwargs(vec![(Some("default"), v_int(0))])));
if py_truthy(&v_bool(py_compare_op(">", &py_bin_op("*", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_rows, "rows")]), &cell_load(&v_width, "width")), &py_load_global(&g_get("_evaluator_list_expansion._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT")))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": transpose_padded の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_list_expansion._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT"), 0, ""), " 個までです"]))]));
}
return { let v_width = v_width.clone(); let v_rows = v_rows.clone(); let v_values = v_values.clone(); {
    let v_column = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t68_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_width, "width")]));
    loop {
        let Some(t69_item) = py_iter_next(&t68_iter) else { break; };
        cell_store(&v_column, t69_item);
        items.push({ let v_rows = v_rows.clone(); let v_column = v_column.clone(); let v_values = v_values.clone(); {
    let v_row = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t70_iter = py_iterate(&cell_load(&v_rows, "rows"));
    loop {
        let Some(t71_item) = py_iter_next(&t70_iter) else { break; };
        cell_store(&v_row, t71_item);
        items.push(py_cond(py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_column, "column"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_row, "row")])))), { let v_row = v_row.clone(); let v_column = v_column.clone(); move || py_subscript(&cell_load(&v_row, "row"), &cell_load(&v_column, "column")) }, { let v_values = v_values.clone(); move || py_subscript(&cell_load(&v_values, "values"), &v_int(1)) }));
    }
    v_list(items)
} });
    }
    v_list(items)
} };
})), ("_list_expansion10_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t72_bound = py_bind("_list_expansion10_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t72_bound[0].clone());
let v_values = cell(t72_bound[1].clone());
let v_line = cell(t72_bound[2].clone());
let v_self = cell(self_value.clone());
let v_ascending = cell(v_unbound());
let v_end = cell(v_unbound());
let v_first = cell(v_unbound());
let v_item = cell(v_unbound());
let v_left = cell(v_unbound());
let v_middle = cell(v_unbound());
let v_result = cell(v_unbound());
let v_right = cell(v_unbound());
let v_runs = cell(v_unbound());
let v_second = cell(v_unbound());
let v_start = cell(v_unbound());
let v_target = cell(v_unbound());
let v_value = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_target, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_list", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("swap_elements")))) {
    cell_store(&v_first, py_call_method_no_kw(&cell_load(&v_self, "self"), "_list_position", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    cell_store(&v_second, py_call_method_no_kw(&cell_load(&v_self, "self"), "_list_position", &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    cell_store(&v_result, py_call_no_kw(&py_builtin("list"), &[cell_load(&v_target, "target")]));
    let t73_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_result, "result"), &cell_load(&v_second, "second")), py_subscript(&cell_load(&v_result, "result"), &cell_load(&v_first, "first"))]), 2);
    py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_first, "first"), &t73_unpack[0].clone());
    py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_second, "second"), &t73_unpack[1].clone());
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("reverse_range")))) {
    cell_store(&v_start, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("開始位置")]));
    cell_store(&v_end, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("終了位置")]));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_start, "start"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": reverse_range の開始位置は 0 以上で書いてください"]))]));
    }
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_start, "start"), &cell_load(&v_end, "end")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": reverse_range の開始位置は終了位置以下で書いてください"]))]));
    }
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_end, "end"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": reverse_range の終了位置 ", &py_fstr_value(&cell_load(&v_end, "end"), 0, ""), " は範囲外です（要素は ", &py_fstr_value(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), 0, ""), " 個です）"]))]));
    }
    return py_bin_op("+", &py_bin_op("+", &py_call_no_kw(&py_builtin("list"), &[py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_start, "start"), step: v_none() })))]), &py_call_no_kw(&py_builtin("list"), &[py_call_no_kw(&py_builtin("reversed"), &[py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: cell_load(&v_end, "end"), step: v_none() })))])])), &py_call_no_kw(&py_builtin("list"), &[py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_end, "end"), stop: v_none(), step: v_none() })))]));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("center_elements")))) {
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_target, "target")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 空のリストのcenter_elementsは求められません"]))]));
    }
    cell_store(&v_middle, py_bin_op("//", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &v_int(2)));
    if py_truthy(&py_bin_op("%", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &v_int(2))) {
        return v_list(vec![py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_middle, "middle"))]);
    }
    return v_list(vec![py_subscript(&cell_load(&v_target, "target"), &py_bin_op("-", &cell_load(&v_middle, "middle"), &v_int(1))), py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_middle, "middle"))]);
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("adjacent_sums"), v_str("adjacent_products")]), &cell_load(&v_name, "name")))) {
    let t74_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t76_item) = py_iter_next(&t74_iter) else { break; };
        cell_store(&v_item, t76_item);
        if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion._is_number"), "_is_number"), &[cell_load(&v_item, "item")])))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは数値だけのリストです"]))]));
        }
        if py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_item, "item"), py_builtin("float")]), { let v_item = v_item.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.math"), "math"), "isfinite", &[cell_load(&v_item, "item")]))) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは有限の数値だけのリストです"]))]));
        }
    }
    cell_store(&v_result, v_list(vec![]));
    let t77_iter = py_iterate(&py_call(&py_builtin("zip"), &[cell_load(&v_target, "target"), py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() })))], &py_kwargs(vec![(Some("strict"), v_bool(false))])));
    loop {
        let Some(t79_item) = py_iter_next(&t77_iter) else { break; };
        let t80_unpack = py_unpack(&t79_item, 2);
        cell_store(&v_left, t80_unpack[0].clone());
        cell_store(&v_right, t80_unpack[1].clone());
        let t82_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_value = v_value.clone(); let v_name = v_name.clone(); let v_left = v_left.clone(); let v_right = v_right.clone(); move || {
    cell_store(&v_value, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("adjacent_sums")))), { let v_left = v_left.clone(); let v_right = v_right.clone(); move || py_bin_op("+", &cell_load(&v_left, "left"), &cell_load(&v_right, "right")) }, { let v_left = v_left.clone(); let v_right = v_right.clone(); move || py_bin_op("*", &cell_load(&v_left, "left"), &cell_load(&v_right, "right")) }));
} }));
        match t82_result {
            Ok(()) => {}
            Err(t83_exc) => {
                let t83_exc = match t83_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t84_matched = false;
                if !t84_matched && py_exc_matches(&t83_exc, &py_builtin("OverflowError")) {
                    t84_matched = true;
                    py_current_exc_push(t83_exc.clone());
                    let t85_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t85_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t84_matched {
                    py_raise_value(t83_exc);
                }
            }
        }
        if py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("float")]), { let v_value = v_value.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.math"), "math"), "isfinite", &[cell_load(&v_value, "value")]))) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
        }
        let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[cell_load(&v_value, "value")]);
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_equal_pairs")))) {
    return py_call_no_kw(&py_builtin("sum"), &[{ let v_target = v_target.clone(); let v_self = v_self.clone(); {
    let v_left = cell(v_unbound());
    let v_right = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("zip"), &[cell_load(&v_target, "target"), py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() })))], &py_kwargs(vec![(Some("strict"), v_bool(false))]))));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t86_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_left = v_left.clone(); let v_right = v_right.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t86_pull = t86_pull.clone(); let v_target = v_target.clone(); let v_self = v_self.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t87_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t87_item) = t87_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t88_unpack = py_unpack(&t87_item, 2);
                cell_store(&v_left, t88_unpack[0].clone());
                cell_store(&v_right, t88_unpack[1].clone());
                if !(py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_equal", &[cell_load(&v_left, "left"), cell_load(&v_right, "right"), py_call_no_kw(&py_builtin("set"), &[])]))) { continue; }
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
let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_orderable", &[cell_load(&v_target, "target"), cell_load(&v_line, "line"), cell_load(&v_name, "name")]);
let t89_iter = py_iterate(&cell_load(&v_target, "target"));
loop {
    let Some(t91_item) = py_iter_next(&t89_iter) else { break; };
    cell_store(&v_item, t91_item);
    if py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_item, "item"), py_builtin("float")]), { let v_item = v_item.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.math"), "math"), "isfinite", &[cell_load(&v_item, "item")]))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは有限の数値だけか文字列だけのリストです"]))]));
    }
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_inversions")))) {
    return py_call_no_kw(&py_builtin("sum"), &[{ let v_target = v_target.clone(); {
    let v_index = cell(v_unbound());
    let v_left = cell(v_unbound());
    let v_right = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    let it1: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active1: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_no_kw(&py_builtin("enumerate"), &[cell_load(&v_target, "target")])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t92_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_index = v_index.clone(); let v_left = v_left.clone(); let v_right = v_right.clone(); let it0 = it0.clone(); let it1 = it1.clone(); let inner_active0 = inner_active0.clone(); let inner_active1 = inner_active1.clone(); let t92_pull = t92_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                if inner_active0.get() {
                    let t93_value = t92_pull.borrow().as_ref().unwrap().clone()(1);
                    if t93_value.is_some() { return t93_value; }
                    inner_active0.set(false);
                }
                let t94_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t94_item) = t94_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t95_unpack = py_unpack(&t94_item, 2);
                cell_store(&v_index, t95_unpack[0].clone());
                cell_store(&v_left, t95_unpack[1].clone());
                inner_active0.set(true);
                let t96_value = t92_pull.borrow().as_ref().unwrap().clone()(1);
                if t96_value.is_some() { return t96_value; }
                inner_active0.set(false);
            }
        }
        1 => {
            loop {
                if it1.borrow().is_none() {
                    *it1.borrow_mut() = Some(py_iterate(&py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1)), stop: v_none(), step: v_none() })))));
                }
                let t97_item = { let iter_value = it1.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t97_item) = t97_item else {
                    *it1.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_right, t97_item);
                if !(py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_left, "left"), &cell_load(&v_right, "right"))))) { continue; }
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
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("count_ascending_pairs"), v_str("count_descending_pairs")]), &cell_load(&v_name, "name")))) {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_ascending_pairs")))) {
        return py_call_no_kw(&py_builtin("sum"), &[{ let v_target = v_target.clone(); {
    let v_left = cell(v_unbound());
    let v_right = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("zip"), &[cell_load(&v_target, "target"), py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() })))], &py_kwargs(vec![(Some("strict"), v_bool(false))]))));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t98_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_left = v_left.clone(); let v_right = v_right.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t98_pull = t98_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t99_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t99_item) = t99_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t100_unpack = py_unpack(&t99_item, 2);
                cell_store(&v_left, t100_unpack[0].clone());
                cell_store(&v_right, t100_unpack[1].clone());
                if !(py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_left, "left"), &cell_load(&v_right, "right"))))) { continue; }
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
    return py_call_no_kw(&py_builtin("sum"), &[{ let v_target = v_target.clone(); {
    let v_left = cell(v_unbound());
    let v_right = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("zip"), &[cell_load(&v_target, "target"), py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() })))], &py_kwargs(vec![(Some("strict"), v_bool(false))]))));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t101_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_left = v_left.clone(); let v_right = v_right.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t101_pull = t101_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t102_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t102_item) = t102_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t103_unpack = py_unpack(&t102_item, 2);
                cell_store(&v_left, t103_unpack[0].clone());
                cell_store(&v_right, t103_unpack[1].clone());
                if !(py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_left, "left"), &cell_load(&v_right, "right"))))) { continue; }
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
cell_store(&v_ascending, v_bool(py_contains(&v_tuple(vec![v_str("longest_ascending_run"), v_str("split_ascending_runs")]), &cell_load(&v_name, "name"))));
cell_store(&v_runs, v_list(vec![]));
let t104_iter = py_iterate(&cell_load(&v_target, "target"));
loop {
    let Some(t106_item) = py_iter_next(&t104_iter) else { break; };
    cell_store(&v_item, t106_item);
    if py_truthy(&py_and(&cell_load(&v_runs, "runs"), { let v_ascending = v_ascending.clone(); let v_runs = v_runs.clone(); let v_item = v_item.clone(); move || py_cond(py_truthy(&cell_load(&v_ascending, "ascending")), { let v_runs = v_runs.clone(); let v_item = v_item.clone(); move || v_bool(py_compare_op("<=", &py_subscript(&py_subscript(&cell_load(&v_runs, "runs"), &py_unary("-", &v_int(1))), &py_unary("-", &v_int(1))), &cell_load(&v_item, "item"))) }, { let v_runs = v_runs.clone(); let v_item = v_item.clone(); move || v_bool(py_compare_op(">=", &py_subscript(&py_subscript(&cell_load(&v_runs, "runs"), &py_unary("-", &v_int(1))), &py_unary("-", &v_int(1))), &cell_load(&v_item, "item"))) }) })) {
        let _ = py_call_method_no_kw(&py_subscript(&cell_load(&v_runs, "runs"), &py_unary("-", &v_int(1))), "append", &[cell_load(&v_item, "item")]);
    } else {
        let _ = py_call_method_no_kw(&cell_load(&v_runs, "runs"), "append", &[v_list(vec![cell_load(&v_item, "item")])]);
    }
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("split_ascending_runs"), v_str("split_descending_runs")]), &cell_load(&v_name, "name")))) {
    return cell_load(&v_runs, "runs");
}
if py_truthy(&v_bool(!py_truthy(&cell_load(&v_runs, "runs")))) {
    return v_list(vec![]);
}
return py_call_no_kw(&py_builtin("list"), &[py_call(&py_builtin("max"), &[cell_load(&v_runs, "runs")], &py_kwargs(vec![(Some("key"), py_builtin("len"))]))]);
})), ("_list_expansion11_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t107_bound = py_bind("_list_expansion11_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t107_bound[0].clone());
let v_values = cell(t107_bound[1].clone());
let v_line = cell(t107_bound[2].clone());
let v_self = cell(self_value.clone());
let v_bounds_ok = cell(v_unbound());
let v_end = cell(v_unbound());
let v_high = cell(v_unbound());
let v_index = cell(v_unbound());
let v_item = cell(v_unbound());
let v_left = cell(v_unbound());
let v_low = cell(v_unbound());
let v_middle = cell(v_unbound());
let v_numeric = cell(v_unbound());
let v_result = cell(v_unbound());
let v_right = cell(v_unbound());
let v_segment = cell(v_unbound());
let v_shift = cell(v_unbound());
let v_signs = cell(v_unbound());
let v_start = cell(v_unbound());
let v_target = cell(v_unbound());
let v_value = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_target, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_list", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_half"), v_str("second_half")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_middle, py_bin_op("//", &py_bin_op("+", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &v_int(1)), &v_int(2)));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("first_half")))) {
        return py_call_no_kw(&py_builtin("list"), &[py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_middle, "middle"), step: v_none() })))]);
    }
    return py_call_no_kw(&py_builtin("list"), &[py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_middle, "middle"), stop: v_none(), step: v_none() })))]);
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("even_index_elements"), v_str("odd_index_elements")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_start, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("even_index_elements")))), move || v_int(0), move || v_int(1)));
    return py_call_no_kw(&py_builtin("list"), &[py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: v_none(), step: v_int(2) })))]);
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("adjacent_ratios"), v_str("count_sign_changes")]), &cell_load(&v_name, "name")))) {
    let t108_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t110_item) = py_iter_next(&t108_iter) else { break; };
        cell_store(&v_item, t110_item);
        if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion._is_number"), "_is_number"), &[cell_load(&v_item, "item")])))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは数値だけのリストです"]))]));
        }
        if py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_item, "item"), py_builtin("float")]), { let v_item = v_item.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.math"), "math"), "isfinite", &[cell_load(&v_item, "item")]))) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは有限の数値だけのリストです"]))]));
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_sign_changes")))) {
        cell_store(&v_signs, { let v_target = v_target.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t111_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t112_item) = py_iter_next(&t111_iter) else { break; };
        cell_store(&v_item, t112_item);
        if py_truthy(&v_bool(!py_eq(&cell_load(&v_item, "item"), &v_int(0)))) {
            items.push(py_cond(py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_item, "item"), &v_int(0)))), move || v_int(1), move || py_unary("-", &v_int(1))));
        }
    }
    v_list(items)
} });
        return py_call_no_kw(&py_builtin("sum"), &[{ let v_signs = v_signs.clone(); {
    let v_left = cell(v_unbound());
    let v_right = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("zip"), &[cell_load(&v_signs, "signs"), py_subscript(&cell_load(&v_signs, "signs"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() })))], &py_kwargs(vec![(Some("strict"), v_bool(false))]))));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t113_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_left = v_left.clone(); let v_right = v_right.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t113_pull = t113_pull.clone(); let v_signs = v_signs.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t114_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t114_item) = t114_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t115_unpack = py_unpack(&t114_item, 2);
                cell_store(&v_left, t115_unpack[0].clone());
                cell_store(&v_right, t115_unpack[1].clone());
                if !(py_truthy(&v_bool(!py_eq(&cell_load(&v_left, "left"), &cell_load(&v_right, "right"))))) { continue; }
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
    cell_store(&v_result, v_list(vec![]));
    let t116_iter = py_iterate(&py_call(&py_builtin("zip"), &[cell_load(&v_target, "target"), py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() })))], &py_kwargs(vec![(Some("strict"), v_bool(false))])));
    loop {
        let Some(t118_item) = py_iter_next(&t116_iter) else { break; };
        let t119_unpack = py_unpack(&t118_item, 2);
        cell_store(&v_left, t119_unpack[0].clone());
        cell_store(&v_right, t119_unpack[1].clone());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_left, "left"), &v_int(0)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": adjacent_ratios では0 では割れません"]))]));
        }
        let t121_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_value = v_value.clone(); let v_right = v_right.clone(); let v_left = v_left.clone(); move || {
    cell_store(&v_value, py_bin_op("/", &cell_load(&v_right, "right"), &cell_load(&v_left, "left")));
} }));
        match t121_result {
            Ok(()) => {}
            Err(t122_exc) => {
                let t122_exc = match t122_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t123_matched = false;
                if !t123_matched && py_exc_matches(&t122_exc, &py_builtin("OverflowError")) {
                    t123_matched = true;
                    py_current_exc_push(t122_exc.clone());
                    let t124_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t124_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t123_matched {
                    py_raise_value(t122_exc);
                }
            }
        }
        if py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("float")]), { let v_value = v_value.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.math"), "math"), "isfinite", &[cell_load(&v_value, "value")]))) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
        }
        let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[cell_load(&v_value, "value")]);
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("sort_range"), v_str("rotate_range")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_start, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("開始位置")]));
    cell_store(&v_end, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("終了位置")]));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_start, "start"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の開始位置は 0 以上で書いてください"]))]));
    }
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_start, "start"), &cell_load(&v_end, "end")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の開始位置は終了位置以下で書いてください"]))]));
    }
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_end, "end"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の終了位置 ", &py_fstr_value(&cell_load(&v_end, "end"), 0, ""), " は範囲外です（要素は ", &py_fstr_value(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), 0, ""), " 個です）"]))]));
    }
    cell_store(&v_segment, py_call_no_kw(&py_builtin("list"), &[py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: cell_load(&v_end, "end"), step: v_none() })))]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("sort_range")))) {
        let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_orderable", &[cell_load(&v_segment, "segment"), cell_load(&v_line, "line"), cell_load(&v_name, "name")]);
        let t125_iter = py_iterate(&cell_load(&v_segment, "segment"));
        loop {
            let Some(t127_item) = py_iter_next(&t125_iter) else { break; };
            cell_store(&v_item, t127_item);
            if py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_item, "item"), py_builtin("float")]), { let v_item = v_item.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.math"), "math"), "isfinite", &[cell_load(&v_item, "item")]))) })) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは有限の数値だけか文字列だけのリストです"]))]));
            }
        }
        let _ = py_call_method_no_kw(&cell_load(&v_segment, "segment"), "sort", &[]);
    } else {
        cell_store(&v_shift, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(3)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("ずらす数")]));
        if py_truthy(&cell_load(&v_segment, "segment")) {
            cell_store(&v_shift, py_aug_assign("%", &cell_load(&v_shift, "shift"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_segment, "segment")])));
            cell_store(&v_segment, py_bin_op("+", &py_subscript(&cell_load(&v_segment, "segment"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_shift, "shift"), stop: v_none(), step: v_none() }))), &py_subscript(&cell_load(&v_segment, "segment"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_shift, "shift"), step: v_none() })))));
        }
    }
    return py_bin_op("+", &py_bin_op("+", &py_call_no_kw(&py_builtin("list"), &[py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_start, "start"), step: v_none() })))]), &cell_load(&v_segment, "segment")), &py_call_no_kw(&py_builtin("list"), &[py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_end, "end"), stop: v_none(), step: v_none() })))]));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_between")))) {
    let t128_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), py_subscript(&cell_load(&v_values, "values"), &v_int(2))]), 2);
    cell_store(&v_low, t128_unpack[0].clone());
    cell_store(&v_high, t128_unpack[1].clone());
    let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_orderable", &[cell_load(&v_target, "target"), cell_load(&v_line, "line"), cell_load(&v_name, "name")]);
    cell_store(&v_numeric, py_or(&v_bool(!py_truthy(&cell_load(&v_target, "target"))), { let v_target = v_target.clone(); move || py_call_no_kw(&py_builtin("all"), &[{ let v_target = v_target.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t129_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t129_pull = t129_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t130_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t130_item) = t130_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t130_item);
                return Some(py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion._is_number"), "_is_number"), &[cell_load(&v_item, "item")]));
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
} }]) }));
    if py_truthy(&py_and(&cell_load(&v_numeric, "numeric"), { let v_target = v_target.clone(); move || cell_load(&v_target, "target") })) {
        cell_store(&v_bounds_ok, py_call_no_kw(&py_builtin("all"), &[{ let v_low = v_low.clone(); let v_high = v_high.clone(); {
    let v_bound = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&v_tuple(vec![cell_load(&v_low, "low"), cell_load(&v_high, "high")])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t131_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_bound = v_bound.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t131_pull = t131_pull.clone(); let v_low = v_low.clone(); let v_high = v_high.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t132_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t132_item) = t132_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_bound, t132_item);
                return Some(py_and(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion._is_number"), "_is_number"), &[cell_load(&v_bound, "bound")]), { let v_bound = v_bound.clone(); move || v_bool(!py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_bound, "bound"), py_builtin("float")]), { let v_bound = v_bound.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.math"), "math"), "isfinite", &[cell_load(&v_bound, "bound")]))) }))) }));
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
    } else {
        if py_truthy(&cell_load(&v_target, "target")) {
            cell_store(&v_bounds_ok, py_call_no_kw(&py_builtin("all"), &[{ let v_low = v_low.clone(); let v_high = v_high.clone(); {
    let v_bound = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&v_tuple(vec![cell_load(&v_low, "low"), cell_load(&v_high, "high")])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t133_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_bound = v_bound.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t133_pull = t133_pull.clone(); let v_low = v_low.clone(); let v_high = v_high.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t134_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t134_item) = t134_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_bound, t134_item);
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
        } else {
            cell_store(&v_bounds_ok, py_or(&py_call_no_kw(&py_builtin("all"), &[{ let v_low = v_low.clone(); let v_high = v_high.clone(); {
    let v_bound = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&v_tuple(vec![cell_load(&v_low, "low"), cell_load(&v_high, "high")])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t137_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_bound = v_bound.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t137_pull = t137_pull.clone(); let v_low = v_low.clone(); let v_high = v_high.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t138_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t138_item) = t138_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_bound, t138_item);
                return Some(py_and(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion._is_number"), "_is_number"), &[cell_load(&v_bound, "bound")]), { let v_bound = v_bound.clone(); move || v_bool(!py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_bound, "bound"), py_builtin("float")]), { let v_bound = v_bound.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.math"), "math"), "isfinite", &[cell_load(&v_bound, "bound")]))) }))) }));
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
} }]), { let v_low = v_low.clone(); let v_high = v_high.clone(); move || py_call_no_kw(&py_builtin("all"), &[{ let v_low = v_low.clone(); let v_high = v_high.clone(); {
    let v_bound = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&v_tuple(vec![cell_load(&v_low, "low"), cell_load(&v_high, "high")])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t135_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_bound = v_bound.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t135_pull = t135_pull.clone(); let v_low = v_low.clone(); let v_high = v_high.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t136_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t136_item) = t136_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_bound, t136_item);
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
} }]) }));
        }
    }
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_bounds_ok, "bounds_ok")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": count_between の下限と上限は要素と同じ種類で書いてください"]))]));
    }
    let t139_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t141_item) = py_iter_next(&t139_iter) else { break; };
        cell_store(&v_item, t141_item);
        if py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_item, "item"), py_builtin("float")]), { let v_item = v_item.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.math"), "math"), "isfinite", &[cell_load(&v_item, "item")]))) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": count_between できるのは有限の数値だけか文字列だけのリストです"]))]));
        }
    }
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_low, "low"), &cell_load(&v_high, "high")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": count_between の下限は上限以下で書いてください"]))]));
    }
    return py_call_no_kw(&py_builtin("sum"), &[{ let v_target = v_target.clone(); let v_low = v_low.clone(); let v_high = v_high.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t142_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t142_pull = t142_pull.clone(); let v_target = v_target.clone(); let v_low = v_low.clone(); let v_high = v_high.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t143_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t143_item) = t143_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t143_item);
                if !(py_truthy(&{
    let t144_cmp = cell_load(&v_low, "low");
    let mut t145_cmp_result = true;
    let t146_cmp = if t145_cmp_result { cell_load(&v_item, "item") } else { v_none() };
    if t145_cmp_result && !py_compare_op("<=", &t144_cmp, &t146_cmp) { t145_cmp_result = false; }
    let t147_cmp = if t145_cmp_result { cell_load(&v_high, "high") } else { v_none() };
    if t145_cmp_result && !py_compare_op("<=", &t146_cmp, &t147_cmp) { t145_cmp_result = false; }
    v_bool(t145_cmp_result)
})) { continue; }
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
let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_orderable", &[cell_load(&v_target, "target"), cell_load(&v_line, "line"), cell_load(&v_name, "name")]);
let t148_iter = py_iterate(&cell_load(&v_target, "target"));
loop {
    let Some(t150_item) = py_iter_next(&t148_iter) else { break; };
    cell_store(&v_item, t150_item);
    if py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_item, "item"), py_builtin("float")]), { let v_item = v_item.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.math"), "math"), "isfinite", &[cell_load(&v_item, "item")]))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは有限の数値だけか文字列だけのリストです"]))]));
    }
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("local_maxima"), v_str("local_minima")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_result, v_list(vec![]));
    let t151_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(1), py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &v_int(1))]));
    loop {
        let Some(t153_item) = py_iter_next(&t151_iter) else { break; };
        cell_store(&v_index, t153_item);
        let t154_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_target, "target"), &py_bin_op("-", &cell_load(&v_index, "index"), &v_int(1))), py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_index, "index")), py_subscript(&cell_load(&v_target, "target"), &py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1)))]), 3);
        cell_store(&v_left, t154_unpack[0].clone());
        cell_store(&v_item, t154_unpack[1].clone());
        cell_store(&v_right, t154_unpack[2].clone());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("local_maxima")))) {
            if py_truthy(&py_and(&v_bool(py_compare_op("<", &cell_load(&v_left, "left"), &cell_load(&v_item, "item"))), { let v_right = v_right.clone(); let v_item = v_item.clone(); move || v_bool(py_compare_op("<", &cell_load(&v_right, "right"), &cell_load(&v_item, "item"))) })) {
                let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[cell_load(&v_item, "item")]);
            }
        } else {
            if py_truthy(&py_and(&v_bool(py_compare_op(">", &cell_load(&v_left, "left"), &cell_load(&v_item, "item"))), { let v_right = v_right.clone(); let v_item = v_item.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_right, "right"), &cell_load(&v_item, "item"))) })) {
                let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[cell_load(&v_item, "item")]);
            }
        }
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(!py_truthy(&cell_load(&v_target, "target")))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 空のリストには ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できる要素がありません"]))]));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("remove_min_element")))) {
    cell_store(&v_index, py_call(&py_builtin("min"), &[py_call_no_kw(&py_builtin("range"), &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])])], &py_kwargs(vec![(Some("key"), { let v_target = v_target.clone(); py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t155_bound = py_bind("<lambda>", &["i"], vec![], &[], vec![], args, kwargs);
let v_i = cell(t155_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
return py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_i, "i"));
}) })])));
} else {
    cell_store(&v_index, py_call(&py_builtin("max"), &[py_call_no_kw(&py_builtin("range"), &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])])], &py_kwargs(vec![(Some("key"), { let v_target = v_target.clone(); py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t156_bound = py_bind("<lambda>", &["i"], vec![], &[], vec![], args, kwargs);
let v_i = cell(t156_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
return py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_i, "i"));
}) })])));
}
return py_bin_op("+", &py_call_no_kw(&py_builtin("list"), &[py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_index, "index"), step: v_none() })))]), &py_call_no_kw(&py_builtin("list"), &[py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1)), stop: v_none(), step: v_none() })))]));
})), ("_list_expansion12_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t157_bound = py_bind("_list_expansion12_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t157_bound[0].clone());
let v_values = cell(t157_bound[1].clone());
let v_line = cell(t157_bound[2].clone());
let v_self = cell(self_value.clone());
let v_base = cell(v_unbound());
let v_bounds = cell(v_unbound());
let v_bounds_ok = cell(v_unbound());
let v_count = cell(v_unbound());
let v_end = cell(v_unbound());
let v_extra = cell(v_unbound());
let v_high = cell(v_unbound());
let v_index = cell(v_unbound());
let v_item = cell(v_unbound());
let v_label = cell(v_unbound());
let v_left = cell(v_unbound());
let v_low = cell(v_unbound());
let v_ordered = cell(v_unbound());
let v_ranked = cell(v_unbound());
let v_removed = cell(v_unbound());
let v_result = cell(v_unbound());
let v_right = cell(v_unbound());
let v_segment = cell(v_unbound());
let v_sizes = cell(v_unbound());
let v_start = cell(v_unbound());
let v_starts = cell(v_unbound());
let v_target = cell(v_unbound());
let v_value = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_target, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_list", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_third"), v_str("middle_third"), v_str("last_third")]), &cell_load(&v_name, "name")))) {
    let t158_unpack = py_unpack(&py_call_no_kw(&py_builtin("divmod"), &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), v_int(3)]), 2);
    cell_store(&v_base, t158_unpack[0].clone());
    cell_store(&v_extra, t158_unpack[1].clone());
    cell_store(&v_sizes, { let v_base = v_base.clone(); let v_extra = v_extra.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t159_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(3)]));
    loop {
        let Some(t160_item) = py_iter_next(&t159_iter) else { break; };
        cell_store(&v_index, t160_item);
        items.push(py_bin_op("+", &cell_load(&v_base, "base"), &py_cond(py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_index, "index"), &cell_load(&v_extra, "extra")))), move || v_int(1), move || v_int(0))));
    }
    v_list(items)
} });
    cell_store(&v_starts, v_list(vec![v_int(0), py_subscript(&cell_load(&v_sizes, "sizes"), &v_int(0)), py_bin_op("+", &py_subscript(&cell_load(&v_sizes, "sizes"), &v_int(0)), &py_subscript(&cell_load(&v_sizes, "sizes"), &v_int(1)))]));
    cell_store(&v_index, py_call_method_no_kw(&v_tuple(vec![v_str("first_third"), v_str("middle_third"), v_str("last_third")]), "index", &[cell_load(&v_name, "name")]));
    cell_store(&v_start, py_subscript(&cell_load(&v_starts, "starts"), &cell_load(&v_index, "index")));
    return py_call_no_kw(&py_builtin("list"), &[py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_start, "start"), &py_subscript(&cell_load(&v_sizes, "sizes"), &cell_load(&v_index, "index"))), step: v_none() })))]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("adjacent_absolute_differences")))) {
    let t161_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t163_item) = py_iter_next(&t161_iter) else { break; };
        cell_store(&v_item, t163_item);
        if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion._is_number"), "_is_number"), &[cell_load(&v_item, "item")])))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは数値だけのリストです"]))]));
        }
        if py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_item, "item"), py_builtin("float")]), { let v_item = v_item.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.math"), "math"), "isfinite", &[cell_load(&v_item, "item")]))) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは有限の数値だけのリストです"]))]));
        }
    }
    cell_store(&v_result, v_list(vec![]));
    let t164_iter = py_iterate(&py_call(&py_builtin("zip"), &[cell_load(&v_target, "target"), py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() })))], &py_kwargs(vec![(Some("strict"), v_bool(false))])));
    loop {
        let Some(t166_item) = py_iter_next(&t164_iter) else { break; };
        let t167_unpack = py_unpack(&t166_item, 2);
        cell_store(&v_left, t167_unpack[0].clone());
        cell_store(&v_right, t167_unpack[1].clone());
        let t169_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_value = v_value.clone(); let v_right = v_right.clone(); let v_left = v_left.clone(); move || {
    cell_store(&v_value, py_call_no_kw(&py_builtin("abs"), &[py_bin_op("-", &cell_load(&v_right, "right"), &cell_load(&v_left, "left"))]));
} }));
        match t169_result {
            Ok(()) => {}
            Err(t170_exc) => {
                let t170_exc = match t170_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t171_matched = false;
                if !t171_matched && py_exc_matches(&t170_exc, &py_builtin("OverflowError")) {
                    t171_matched = true;
                    py_current_exc_push(t170_exc.clone());
                    let t172_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t172_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t171_matched {
                    py_raise_value(t170_exc);
                }
            }
        }
        if py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("float")]), { let v_value = v_value.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.math"), "math"), "isfinite", &[cell_load(&v_value, "value")]))) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
        }
        let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[cell_load(&v_value, "value")]);
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("reverse_sort_range")))) {
    cell_store(&v_start, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("開始位置")]));
    cell_store(&v_end, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("終了位置")]));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_start, "start"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の開始位置は 0 以上で書いてください"]))]));
    }
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_start, "start"), &cell_load(&v_end, "end")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の開始位置は終了位置以下で書いてください"]))]));
    }
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_end, "end"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の終了位置 ", &py_fstr_value(&cell_load(&v_end, "end"), 0, ""), " は範囲外です（要素は ", &py_fstr_value(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), 0, ""), " 個です）"]))]));
    }
    cell_store(&v_segment, py_call_no_kw(&py_builtin("list"), &[py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: cell_load(&v_end, "end"), step: v_none() })))]));
    let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_orderable", &[cell_load(&v_segment, "segment"), cell_load(&v_line, "line"), cell_load(&v_name, "name")]);
    let t173_iter = py_iterate(&cell_load(&v_segment, "segment"));
    loop {
        let Some(t175_item) = py_iter_next(&t173_iter) else { break; };
        cell_store(&v_item, t175_item);
        if py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_item, "item"), py_builtin("float")]), { let v_item = v_item.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.math"), "math"), "isfinite", &[cell_load(&v_item, "item")]))) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは有限の数値だけか文字列だけのリストです"]))]));
        }
    }
    let _ = py_call_method(&cell_load(&v_segment, "segment"), "sort", &[], &py_kwargs(vec![(Some("reverse"), v_bool(true))]));
    return py_bin_op("+", &py_bin_op("+", &py_call_no_kw(&py_builtin("list"), &[py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_start, "start"), step: v_none() })))]), &cell_load(&v_segment, "segment")), &py_call_no_kw(&py_builtin("list"), &[py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_end, "end"), stop: v_none(), step: v_none() })))]));
}
let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_orderable", &[cell_load(&v_target, "target"), cell_load(&v_line, "line"), cell_load(&v_name, "name")]);
let t176_iter = py_iterate(&cell_load(&v_target, "target"));
loop {
    let Some(t178_item) = py_iter_next(&t176_iter) else { break; };
    cell_store(&v_item, t178_item);
    if py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_item, "item"), py_builtin("float")]), { let v_item = v_item.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.math"), "math"), "isfinite", &[cell_load(&v_item, "item")]))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは有限の数値だけか文字列だけのリストです"]))]));
    }
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("drop_smallest"), v_str("drop_largest"), v_str("keep_smallest"), v_str("keep_largest")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_count, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("個数")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(0))), { let v_count = v_count.clone(); let v_target = v_target.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_count, "count"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の個数は 0 から ", &py_fstr_value(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), 0, ""), " までで書いてください"]))]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("keep_smallest"), v_str("keep_largest")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_ordered, py_call(&py_builtin("sorted"), &[cell_load(&v_target, "target")], &py_kwargs(vec![(Some("reverse"), v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("keep_largest"))))])));
        return py_call_no_kw(&py_builtin("list"), &[py_subscript(&cell_load(&v_ordered, "ordered"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_count, "count"), step: v_none() })))]);
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("drop_smallest")))) {
        cell_store(&v_ranked, py_call(&py_builtin("sorted"), &[py_call_no_kw(&py_builtin("range"), &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])])], &py_kwargs(vec![(Some("key"), { let v_target = v_target.clone(); py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t179_bound = py_bind("<lambda>", &["index"], vec![], &[], vec![], args, kwargs);
let v_index = cell(t179_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
return v_tuple(vec![py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_index, "index")), cell_load(&v_index, "index")]);
}) })])));
    } else {
        cell_store(&v_ranked, py_call(&py_builtin("sorted"), &[py_call_no_kw(&py_builtin("range"), &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])])], &py_kwargs(vec![(Some("key"), { let v_target = v_target.clone(); py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t180_bound = py_bind("<lambda>", &["index"], vec![], &[], vec![], args, kwargs);
let v_index = cell(t180_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
return v_tuple(vec![py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_index, "index")), py_unary("-", &cell_load(&v_index, "index"))]);
}) }), (Some("reverse"), v_bool(true))])));
    }
    cell_store(&v_removed, py_call_no_kw(&py_builtin("set"), &[py_subscript(&cell_load(&v_ranked, "ranked"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_count, "count"), step: v_none() })))]));
    return { let v_target = v_target.clone(); let v_removed = v_removed.clone(); {
    let v_index = cell(v_unbound());
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t181_iter = py_iterate(&py_call_no_kw(&py_builtin("enumerate"), &[cell_load(&v_target, "target")]));
    loop {
        let Some(t182_item) = py_iter_next(&t181_iter) else { break; };
        let t183_unpack = py_unpack(&t182_item, 2);
        cell_store(&v_index, t183_unpack[0].clone());
        cell_store(&v_item, t183_unpack[1].clone());
        if py_truthy(&v_bool(!py_contains(&cell_load(&v_removed, "removed"), &cell_load(&v_index, "index")))) {
            items.push(cell_load(&v_item, "item"));
        }
    }
    v_list(items)
} };
}
cell_store(&v_bounds, py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))));
if py_truthy(&py_and(&cell_load(&v_target, "target"), { let v_target = v_target.clone(); move || py_call_no_kw(&py_builtin("all"), &[{ let v_target = v_target.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t184_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t184_pull = t184_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t185_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t185_item) = t185_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t185_item);
                return Some(py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion._is_number"), "_is_number"), &[cell_load(&v_item, "item")]));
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
    cell_store(&v_bounds_ok, py_call_no_kw(&py_builtin("all"), &[{ let v_bounds = v_bounds.clone(); {
    let v_bound = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_bounds, "bounds")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t186_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_bound = v_bound.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t186_pull = t186_pull.clone(); let v_bounds = v_bounds.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t187_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t187_item) = t187_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_bound, t187_item);
                return Some(py_and(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion._is_number"), "_is_number"), &[cell_load(&v_bound, "bound")]), { let v_bound = v_bound.clone(); move || v_bool(!py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_bound, "bound"), py_builtin("float")]), { let v_bound = v_bound.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.math"), "math"), "isfinite", &[cell_load(&v_bound, "bound")]))) }))) }));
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
} else {
    if py_truthy(&cell_load(&v_target, "target")) {
        cell_store(&v_bounds_ok, py_call_no_kw(&py_builtin("all"), &[{ let v_bounds = v_bounds.clone(); {
    let v_bound = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_bounds, "bounds")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t188_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_bound = v_bound.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t188_pull = t188_pull.clone(); let v_bounds = v_bounds.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t189_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t189_item) = t189_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_bound, t189_item);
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
    } else {
        cell_store(&v_bounds_ok, py_or(&py_call_no_kw(&py_builtin("all"), &[{ let v_bounds = v_bounds.clone(); {
    let v_bound = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_bounds, "bounds")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t192_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_bound = v_bound.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t192_pull = t192_pull.clone(); let v_bounds = v_bounds.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t193_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t193_item) = t193_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_bound, t193_item);
                return Some(py_and(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion._is_number"), "_is_number"), &[cell_load(&v_bound, "bound")]), { let v_bound = v_bound.clone(); move || v_bool(!py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_bound, "bound"), py_builtin("float")]), { let v_bound = v_bound.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.math"), "math"), "isfinite", &[cell_load(&v_bound, "bound")]))) }))) }));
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
} }]), { let v_bounds = v_bounds.clone(); move || py_call_no_kw(&py_builtin("all"), &[{ let v_bounds = v_bounds.clone(); {
    let v_bound = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_bounds, "bounds")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t190_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_bound = v_bound.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t190_pull = t190_pull.clone(); let v_bounds = v_bounds.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t191_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t191_item) = t191_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_bound, t191_item);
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
} }]) }));
    }
}
if py_truthy(&v_bool(!py_truthy(&cell_load(&v_bounds_ok, "bounds_ok")))) {
    cell_store(&v_label, py_cond(py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("count_above_value"), v_str("count_below_value")]), &cell_load(&v_name, "name")))), move || v_str("境界"), move || v_str("下限と上限")));
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の", &py_fstr_value(&cell_load(&v_label, "label"), 0, ""), "は要素と同じ種類で書いてください"]))]));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_above_value")))) {
    return py_call_no_kw(&py_builtin("sum"), &[{ let v_target = v_target.clone(); let v_bounds = v_bounds.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t194_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t194_pull = t194_pull.clone(); let v_target = v_target.clone(); let v_bounds = v_bounds.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t195_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t195_item) = t195_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t195_item);
                if !(py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_item, "item"), &py_subscript(&cell_load(&v_bounds, "bounds"), &v_int(0)))))) { continue; }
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
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_below_value")))) {
    return py_call_no_kw(&py_builtin("sum"), &[{ let v_target = v_target.clone(); let v_bounds = v_bounds.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t196_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t196_pull = t196_pull.clone(); let v_target = v_target.clone(); let v_bounds = v_bounds.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t197_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t197_item) = t197_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t197_item);
                if !(py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_item, "item"), &py_subscript(&cell_load(&v_bounds, "bounds"), &v_int(0)))))) { continue; }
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
let t198_unpack = py_unpack(&cell_load(&v_bounds, "bounds"), 2);
cell_store(&v_low, t198_unpack[0].clone());
cell_store(&v_high, t198_unpack[1].clone());
if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_low, "low"), &cell_load(&v_high, "high")))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の下限は上限以下で書いてください"]))]));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("indices_between")))) {
    return { let v_target = v_target.clone(); let v_low = v_low.clone(); let v_high = v_high.clone(); {
    let v_index = cell(v_unbound());
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t199_iter = py_iterate(&py_call_no_kw(&py_builtin("enumerate"), &[cell_load(&v_target, "target")]));
    loop {
        let Some(t200_item) = py_iter_next(&t199_iter) else { break; };
        let t201_unpack = py_unpack(&t200_item, 2);
        cell_store(&v_index, t201_unpack[0].clone());
        cell_store(&v_item, t201_unpack[1].clone());
        if py_truthy(&{
    let t202_cmp = cell_load(&v_low, "low");
    let mut t203_cmp_result = true;
    let t204_cmp = if t203_cmp_result { cell_load(&v_item, "item") } else { v_none() };
    if t203_cmp_result && !py_compare_op("<=", &t202_cmp, &t204_cmp) { t203_cmp_result = false; }
    let t205_cmp = if t203_cmp_result { cell_load(&v_high, "high") } else { v_none() };
    if t203_cmp_result && !py_compare_op("<=", &t204_cmp, &t205_cmp) { t203_cmp_result = false; }
    v_bool(t203_cmp_result)
}) {
            items.push(cell_load(&v_index, "index"));
        }
    }
    v_list(items)
} };
}
return { let v_target = v_target.clone(); let v_low = v_low.clone(); let v_high = v_high.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t206_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t207_item) = py_iter_next(&t206_iter) else { break; };
        cell_store(&v_item, t207_item);
        if py_truthy(&{
    let t208_cmp = cell_load(&v_low, "low");
    let mut t209_cmp_result = true;
    let t210_cmp = if t209_cmp_result { cell_load(&v_item, "item") } else { v_none() };
    if t209_cmp_result && !py_compare_op("<=", &t208_cmp, &t210_cmp) { t209_cmp_result = false; }
    let t211_cmp = if t209_cmp_result { cell_load(&v_high, "high") } else { v_none() };
    if t209_cmp_result && !py_compare_op("<=", &t210_cmp, &t211_cmp) { t209_cmp_result = false; }
    v_bool(t209_cmp_result)
}) {
            items.push(cell_load(&v_item, "item"));
        }
    }
    v_list(items)
} };
})), ("_list_expansion13_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t212_bound = py_bind("_list_expansion13_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t212_bound[0].clone());
let v_values = cell(t212_bound[1].clone());
let v_line = cell(t212_bound[2].clone());
let v_self = cell(self_value.clone());
let v_base = cell(v_unbound());
let v_bound = cell(v_unbound());
let v_bound_ok = cell(v_unbound());
let v_extra = cell(v_unbound());
let v_index = cell(v_unbound());
let v_item = cell(v_unbound());
let v_left = cell(v_unbound());
let v_pick = cell(v_unbound());
let v_result = cell(v_unbound());
let v_right = cell(v_unbound());
let v_size = cell(v_unbound());
let v_sizes = cell(v_unbound());
let v_start = cell(v_unbound());
let v_starts = cell(v_unbound());
let v_target = cell(v_unbound());
let v_value = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_target, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_list", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_quarter"), v_str("second_quarter"), v_str("third_quarter"), v_str("fourth_quarter")]), &cell_load(&v_name, "name")))) {
    let t213_unpack = py_unpack(&py_call_no_kw(&py_builtin("divmod"), &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), v_int(4)]), 2);
    cell_store(&v_base, t213_unpack[0].clone());
    cell_store(&v_extra, t213_unpack[1].clone());
    cell_store(&v_sizes, { let v_base = v_base.clone(); let v_extra = v_extra.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t214_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(4)]));
    loop {
        let Some(t215_item) = py_iter_next(&t214_iter) else { break; };
        cell_store(&v_index, t215_item);
        items.push(py_bin_op("+", &cell_load(&v_base, "base"), &py_cond(py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_index, "index"), &cell_load(&v_extra, "extra")))), move || v_int(1), move || v_int(0))));
    }
    v_list(items)
} });
    cell_store(&v_starts, v_list(vec![v_int(0)]));
    let t216_iter = py_iterate(&py_subscript(&cell_load(&v_sizes, "sizes"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_unary("-", &v_int(1)), step: v_none() }))));
    loop {
        let Some(t218_item) = py_iter_next(&t216_iter) else { break; };
        cell_store(&v_size, t218_item);
        let _ = py_call_method_no_kw(&cell_load(&v_starts, "starts"), "append", &[py_bin_op("+", &py_subscript(&cell_load(&v_starts, "starts"), &py_unary("-", &v_int(1))), &cell_load(&v_size, "size"))]);
    }
    cell_store(&v_index, py_call_method_no_kw(&v_tuple(vec![v_str("first_quarter"), v_str("second_quarter"), v_str("third_quarter"), v_str("fourth_quarter")]), "index", &[cell_load(&v_name, "name")]));
    cell_store(&v_start, py_subscript(&cell_load(&v_starts, "starts"), &cell_load(&v_index, "index")));
    return py_call_no_kw(&py_builtin("list"), &[py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_start, "start"), &py_subscript(&cell_load(&v_sizes, "sizes"), &cell_load(&v_index, "index"))), step: v_none() })))]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("adjacent_averages")))) {
    let t219_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t221_item) = py_iter_next(&t219_iter) else { break; };
        cell_store(&v_item, t221_item);
        if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion._is_number"), "_is_number"), &[cell_load(&v_item, "item")])))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは数値だけのリストです"]))]));
        }
        if py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_item, "item"), py_builtin("float")]), { let v_item = v_item.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.math"), "math"), "isfinite", &[cell_load(&v_item, "item")]))) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは有限の数値だけのリストです"]))]));
        }
    }
    cell_store(&v_result, v_list(vec![]));
    let t222_iter = py_iterate(&py_call(&py_builtin("zip"), &[cell_load(&v_target, "target"), py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() })))], &py_kwargs(vec![(Some("strict"), v_bool(false))])));
    loop {
        let Some(t224_item) = py_iter_next(&t222_iter) else { break; };
        let t225_unpack = py_unpack(&t224_item, 2);
        cell_store(&v_left, t225_unpack[0].clone());
        cell_store(&v_right, t225_unpack[1].clone());
        let t227_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_value = v_value.clone(); let v_self = v_self.clone(); let v_left = v_left.clone(); let v_right = v_right.clone(); move || {
    cell_store(&v_value, py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[v_list(vec![cell_load(&v_left, "left"), cell_load(&v_right, "right")])]), &v_int(2)));
} }));
        match t227_result {
            Ok(()) => {}
            Err(t228_exc) => {
                let t228_exc = match t228_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t229_matched = false;
                if !t229_matched && py_exc_matches(&t228_exc, &py_builtin("OverflowError")) {
                    t229_matched = true;
                    py_current_exc_push(t228_exc.clone());
                    let t230_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t230_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t229_matched {
                    py_raise_value(t228_exc);
                }
            }
        }
        if py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("float")]), { let v_value = v_value.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.math"), "math"), "isfinite", &[cell_load(&v_value, "value")]))) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
        }
        let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[cell_load(&v_value, "value")]);
    }
    return cell_load(&v_result, "result");
}
let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_orderable", &[cell_load(&v_target, "target"), cell_load(&v_line, "line"), cell_load(&v_name, "name")]);
let t231_iter = py_iterate(&cell_load(&v_target, "target"));
loop {
    let Some(t233_item) = py_iter_next(&t231_iter) else { break; };
    cell_store(&v_item, t233_item);
    if py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_item, "item"), py_builtin("float")]), { let v_item = v_item.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.math"), "math"), "isfinite", &[cell_load(&v_item, "item")]))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは有限の数値だけか文字列だけのリストです"]))]));
    }
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("adjacent_maxima"), v_str("adjacent_minima")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_pick, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("adjacent_maxima")))), move || py_builtin("max"), move || py_builtin("min")));
    return { let v_target = v_target.clone(); let v_pick = v_pick.clone(); {
    let v_left = cell(v_unbound());
    let v_right = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t234_iter = py_iterate(&py_call(&py_builtin("zip"), &[cell_load(&v_target, "target"), py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() })))], &py_kwargs(vec![(Some("strict"), v_bool(false))])));
    loop {
        let Some(t235_item) = py_iter_next(&t234_iter) else { break; };
        let t236_unpack = py_unpack(&t235_item, 2);
        cell_store(&v_left, t236_unpack[0].clone());
        cell_store(&v_right, t236_unpack[1].clone());
        items.push(py_call_no_kw(&cell_load(&v_pick, "pick"), &[cell_load(&v_left, "left"), cell_load(&v_right, "right")]));
    }
    v_list(items)
} };
}
cell_store(&v_bound, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
if py_truthy(&py_and(&cell_load(&v_target, "target"), { let v_target = v_target.clone(); move || py_call_no_kw(&py_builtin("all"), &[{ let v_target = v_target.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t237_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t237_pull = t237_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t238_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t238_item) = t238_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t238_item);
                return Some(py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion._is_number"), "_is_number"), &[cell_load(&v_item, "item")]));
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
    cell_store(&v_bound_ok, py_and(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion._is_number"), "_is_number"), &[cell_load(&v_bound, "bound")]), { let v_bound = v_bound.clone(); move || v_bool(!py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_bound, "bound"), py_builtin("float")]), { let v_bound = v_bound.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.math"), "math"), "isfinite", &[cell_load(&v_bound, "bound")]))) }))) }));
} else {
    if py_truthy(&cell_load(&v_target, "target")) {
        cell_store(&v_bound_ok, py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_bound, "bound"), py_builtin("str")]));
    } else {
        cell_store(&v_bound_ok, py_or(&py_and(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion._is_number"), "_is_number"), &[cell_load(&v_bound, "bound")]), { let v_bound = v_bound.clone(); move || v_bool(!py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_bound, "bound"), py_builtin("float")]), { let v_bound = v_bound.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.math"), "math"), "isfinite", &[cell_load(&v_bound, "bound")]))) }))) }), { let v_bound = v_bound.clone(); move || py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_bound, "bound"), py_builtin("str")]) }));
    }
}
if py_truthy(&v_bool(!py_truthy(&cell_load(&v_bound_ok, "bound_ok")))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の境界は要素と同じ種類で書いてください"]))]));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_at_least_value")))) {
    return py_call_no_kw(&py_builtin("sum"), &[{ let v_target = v_target.clone(); let v_bound = v_bound.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t239_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t239_pull = t239_pull.clone(); let v_target = v_target.clone(); let v_bound = v_bound.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t240_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t240_item) = t240_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t240_item);
                if !(py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_item, "item"), &cell_load(&v_bound, "bound"))))) { continue; }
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
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_at_most_value")))) {
    return py_call_no_kw(&py_builtin("sum"), &[{ let v_target = v_target.clone(); let v_bound = v_bound.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t241_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t241_pull = t241_pull.clone(); let v_target = v_target.clone(); let v_bound = v_bound.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t242_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t242_item) = t242_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t242_item);
                if !(py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_item, "item"), &cell_load(&v_bound, "bound"))))) { continue; }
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
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("indices_above")))) {
    return { let v_target = v_target.clone(); let v_bound = v_bound.clone(); {
    let v_index = cell(v_unbound());
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t243_iter = py_iterate(&py_call_no_kw(&py_builtin("enumerate"), &[cell_load(&v_target, "target")]));
    loop {
        let Some(t244_item) = py_iter_next(&t243_iter) else { break; };
        let t245_unpack = py_unpack(&t244_item, 2);
        cell_store(&v_index, t245_unpack[0].clone());
        cell_store(&v_item, t245_unpack[1].clone());
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_item, "item"), &cell_load(&v_bound, "bound")))) {
            items.push(cell_load(&v_index, "index"));
        }
    }
    v_list(items)
} };
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("indices_below")))) {
    return { let v_target = v_target.clone(); let v_bound = v_bound.clone(); {
    let v_index = cell(v_unbound());
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t246_iter = py_iterate(&py_call_no_kw(&py_builtin("enumerate"), &[cell_load(&v_target, "target")]));
    loop {
        let Some(t247_item) = py_iter_next(&t246_iter) else { break; };
        let t248_unpack = py_unpack(&t247_item, 2);
        cell_store(&v_index, t248_unpack[0].clone());
        cell_store(&v_item, t248_unpack[1].clone());
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_item, "item"), &cell_load(&v_bound, "bound")))) {
            items.push(cell_load(&v_index, "index"));
        }
    }
    v_list(items)
} };
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("elements_above")))) {
    return { let v_target = v_target.clone(); let v_bound = v_bound.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t249_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t250_item) = py_iter_next(&t249_iter) else { break; };
        cell_store(&v_item, t250_item);
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_item, "item"), &cell_load(&v_bound, "bound")))) {
            items.push(cell_load(&v_item, "item"));
        }
    }
    v_list(items)
} };
}
return { let v_target = v_target.clone(); let v_bound = v_bound.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t251_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t252_item) = py_iter_next(&t251_iter) else { break; };
        cell_store(&v_item, t252_item);
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_item, "item"), &cell_load(&v_bound, "bound")))) {
            items.push(cell_load(&v_item, "item"));
        }
    }
    v_list(items)
} };
})), ("_require_orderable", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t253_bound = py_bind("_require_orderable", &["items", "line", "name"], vec![], &[], vec![], args, kwargs);
let v_items = cell(t253_bound[0].clone());
let v_line = cell(t253_bound[1].clone());
let v_name = cell(t253_bound[2].clone());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(!py_truthy(&py_or(&py_call_no_kw(&py_builtin("all"), &[{ let v_items = v_items.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_items, "items")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t256_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t256_pull = t256_pull.clone(); let v_items = v_items.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t257_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t257_item) = t257_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t257_item);
                return Some(py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion._is_number"), "_is_number"), &[cell_load(&v_item, "item")]));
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
} }]), { let v_items = v_items.clone(); move || py_call_no_kw(&py_builtin("all"), &[{ let v_items = v_items.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_items, "items")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t254_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t254_pull = t254_pull.clone(); let v_items = v_items.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t255_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t255_item) = t255_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t255_item);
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
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは数値だけか文字列だけのリストです"]))]));
}
v_none()
})), ("_range_list_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t258_bound = py_bind("_range_list_builtin", &["values", "line"], vec![], &[], vec![], args, kwargs);
let v_values = cell(t258_bound[0].clone());
let v_line = cell(t258_bound[1].clone());
let v_self = cell(self_value.clone());
let v_count = cell(v_unbound());
let v_end = cell(v_unbound());
let v_start = cell(v_unbound());
let v_step = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_start, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), v_str("range_list"), v_str("開始")]));
cell_store(&v_end, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), v_str("range_list"), v_str("終了")]));
if py_truthy(&v_bool(py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_values, "values")]), &v_int(3)))) {
    cell_store(&v_step, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), v_str("range_list"), v_str("刻み")]));
} else {
    cell_store(&v_step, py_cond(py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_start, "start"), &cell_load(&v_end, "end")))), move || v_int(1), move || py_unary("-", &v_int(1))));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_step, "step"), &v_int(0)))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": range_list の刻みは 0 以外で書いてください"]))]));
}
if py_truthy(&py_or(&py_and(&v_bool(py_compare_op("<", &cell_load(&v_start, "start"), &cell_load(&v_end, "end"))), { let v_step = v_step.clone(); move || v_bool(py_compare_op("<", &cell_load(&v_step, "step"), &v_int(0))) }), { let v_start = v_start.clone(); let v_end = v_end.clone(); let v_step = v_step.clone(); move || py_and(&v_bool(py_compare_op(">", &cell_load(&v_start, "start"), &cell_load(&v_end, "end"))), { let v_step = v_step.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_step, "step"), &v_int(0))) }) })) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": range_list の刻みの向きが開始と終了に合っていません"]))]));
}
cell_store(&v_count, py_bin_op("+", &py_bin_op("//", &py_bin_op("-", &cell_load(&v_end, "end"), &cell_load(&v_start, "start")), &cell_load(&v_step, "step")), &v_int(1)));
if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_count, "count"), &py_load_global(&g_get("_evaluator_list_expansion._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT")))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": range_list の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_list_expansion._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT"), 0, ""), " 個までです"]))]));
}
return { let v_count = v_count.clone(); let v_start = v_start.clone(); let v_step = v_step.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t259_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_count, "count")]));
    loop {
        let Some(t260_item) = py_iter_next(&t259_iter) else { break; };
        cell_store(&v_index, t260_item);
        items.push(py_bin_op("+", &cell_load(&v_start, "start"), &py_bin_op("*", &cell_load(&v_step, "step"), &cell_load(&v_index, "index"))));
    }
    v_list(items)
} };
})), ("_list_position", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t261_bound = py_bind("_list_position", &["value", "length", "line", "name"], vec![], &["allow_end"], vec![v_bool(false)], args, kwargs);
let v_value = cell(t261_bound[0].clone());
let v_length = cell(t261_bound[1].clone());
let v_line = cell(t261_bound[2].clone());
let v_name = cell(t261_bound[3].clone());
let v_allow_end = cell(t261_bound[4].clone());
let v_self = cell(self_value.clone());
let v_limit = cell(v_unbound());
let v_position = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_position, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[cell_load(&v_value, "value"), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("位置")]));
cell_store(&v_limit, py_cond(py_truthy(&cell_load(&v_allow_end, "allow_end")), { let v_length = v_length.clone(); move || cell_load(&v_length, "length") }, { let v_length = v_length.clone(); move || py_bin_op("-", &cell_load(&v_length, "length"), &v_int(1)) }));
if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_position, "position"), &v_int(0))), { let v_position = v_position.clone(); let v_limit = v_limit.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_position, "position"), &cell_load(&v_limit, "limit"))) })) {
    if py_truthy(&py_and(&v_bool(py_eq(&cell_load(&v_length, "length"), &v_int(0))), { let v_allow_end = v_allow_end.clone(); move || v_bool(!py_truthy(&cell_load(&v_allow_end, "allow_end"))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 空のリストには ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できる位置がありません"]))]));
    }
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の位置 ", &py_fstr_value(&cell_load(&v_position, "position"), 0, ""), " は範囲外です（要素は ", &py_fstr_value(&cell_load(&v_length, "length"), 0, ""), " 個です）"]))]));
}
return cell_load(&v_position, "position");
}))], t1_class_vars.clone());
    g_set("_evaluator_list_expansion._ListExpansionMixin", t262_class);
}
