// 📌 生成コード: src/asl/_evaluator_list_expansion.py から gen.py で変換（手編集しない）
#![allow(unused_variables, unused_mut, dead_code)]
use crate::*;

pub fn asl_init__evaluator_list_expansion() {
    g_set("_evaluator_list_expansion.math", py_module_of("math"));
    g_set("_evaluator_list_expansion._LIST_RESULT_LIMIT", py_load_global(&g_get("_evaluator_common._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT"));
    g_set("_evaluator_list_expansion.AslRuntimeError", py_load_global(&g_get("_evaluator_common.AslRuntimeError"), "AslRuntimeError"));
    g_set("_evaluator_list_expansion._is_number", py_load_global(&g_get("_evaluator_common._is_number"), "_is_number"));
    let t1_class_vars: std::rc::Rc<std::cell::RefCell<std::collections::HashMap<String, Value>>> = std::rc::Rc::new(std::cell::RefCell::new(std::collections::HashMap::new()));
    let t289_class = py_make_class("_ListExpansionMixin", vec![], vec![("_list_expansion8_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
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
py_run_func({ let v_base = v_base.clone(); let v_common = v_common.clone(); let v_count = v_count.clone(); let v_end = v_end.clone(); let v_extra = v_extra.clone(); let v_groups = v_groups.clone(); let v_index = v_index.clone(); let v_item = v_item.clone(); let v_kinds = v_kinds.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_other = v_other.clone(); let v_other_kinds = v_other_kinds.clone(); let v_positions = v_positions.clone(); let v_result = v_result.clone(); let v_self = v_self.clone(); let v_size = v_size.clone(); let v_start = v_start.clone(); let v_step = v_step.clone(); let v_target = v_target.clone(); let v_target_kinds = v_target_kinds.clone(); let v_values = v_values.clone(); move || {
    cell_store(&v_target, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_list"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("remove_last_value"), v_str("replace_first_value"), v_str("replace_last_value")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_positions, { let v_target = v_target.clone(); let v_self = v_self.clone(); let v_values = v_values.clone(); {
    let v_item = cell(v_unbound());
    let v_position = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t3_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_target, "target")], &Vec::new()));
    loop {
        let Some(t4_item) = py_iter_next(&t3_iter) else { break; };
        let t5_unpack = py_unpack(&t4_item, 2);
        cell_store(&v_position, t5_unpack[0].clone());
        cell_store(&v_item, t5_unpack[1].clone());
        if py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_equal"), &vec![cell_load(&v_item, "item"), py_subscript(&cell_load(&v_values, "values"), &v_int(1)), py_call(&py_builtin("set"), &Vec::new(), &Vec::new())], &Vec::new())) {
            items.push(cell_load(&v_position, "position"));
        }
    }
    v_list(items)
} });
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_positions, "positions")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の値はリストにありません"]))], &Vec::new()));
        }
        cell_store(&v_result, py_call(&py_builtin("list"), &vec![cell_load(&v_target, "target")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("remove_last_value")))) {
            py_del_item(&cell_load(&v_result, "result"), &py_subscript(&cell_load(&v_positions, "positions"), &py_unary("-", &v_int(1))));
        } else {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("replace_first_value")))) {
                py_set_item(&cell_load(&v_result, "result"), &py_subscript(&cell_load(&v_positions, "positions"), &v_int(0)), &py_subscript(&cell_load(&v_values, "values"), &v_int(2)));
            } else {
                py_set_item(&cell_load(&v_result, "result"), &py_subscript(&cell_load(&v_positions, "positions"), &py_unary("-", &v_int(1))), &py_subscript(&cell_load(&v_values, "values"), &v_int(2)));
            }
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("trim_start_value"), v_str("trim_end_value")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_start, v_int(0));
        cell_store(&v_end, py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("trim_start_value")))) {
            while py_truthy(&py_and(&v_bool(py_compare_op("<", &cell_load(&v_start, "start"), &cell_load(&v_end, "end"))), { let v_self = v_self.clone(); let v_target = v_target.clone(); let v_start = v_start.clone(); let v_values = v_values.clone(); move || py_call(&py_attr(&cell_load(&v_self, "self"), "_equal"), &vec![py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_start, "start")), py_subscript(&cell_load(&v_values, "values"), &v_int(1)), py_call(&py_builtin("set"), &Vec::new(), &Vec::new())], &Vec::new()) })) {
                let t7_code = py_run_loop_body({ let v_start = v_start.clone(); move || {
    cell_store(&v_start, py_aug_assign("+", &cell_load(&v_start, "start"), &v_int(1)));
} });
                if t7_code == 1 { break; }
            }
        } else {
            while py_truthy(&py_and(&v_bool(py_compare_op(">", &cell_load(&v_end, "end"), &cell_load(&v_start, "start"))), { let v_self = v_self.clone(); let v_target = v_target.clone(); let v_end = v_end.clone(); let v_values = v_values.clone(); move || py_call(&py_attr(&cell_load(&v_self, "self"), "_equal"), &vec![py_subscript(&cell_load(&v_target, "target"), &py_bin_op("-", &cell_load(&v_end, "end"), &v_int(1))), py_subscript(&cell_load(&v_values, "values"), &v_int(1)), py_call(&py_builtin("set"), &Vec::new(), &Vec::new())], &Vec::new()) })) {
                let t9_code = py_run_loop_body({ let v_end = v_end.clone(); move || {
    cell_store(&v_end, py_aug_assign("-", &cell_load(&v_end, "end"), &v_int(1)));
} });
                if t9_code == 1 { break; }
            }
        }
        signal_return(py_call(&py_builtin("list"), &vec![py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: cell_load(&v_end, "end"), step: v_none() })))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("group_consecutive"), v_str("run_lengths"), v_str("run_values")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_groups, v_list(vec![]));
        let t10_iter = py_iterate(&cell_load(&v_target, "target"));
        loop {
            let Some(t12_item) = py_iter_next(&t10_iter) else { break; };
            cell_store(&v_item, t12_item);
            let t13_code = py_run_loop_body({ let v_groups = v_groups.clone(); let v_self = v_self.clone(); let v_item = v_item.clone(); move || {
    if py_truthy(&py_and(&cell_load(&v_groups, "groups"), { let v_self = v_self.clone(); let v_groups = v_groups.clone(); let v_item = v_item.clone(); move || py_call(&py_attr(&cell_load(&v_self, "self"), "_equal"), &vec![py_subscript(&py_subscript(&cell_load(&v_groups, "groups"), &py_unary("-", &v_int(1))), &v_int(0)), cell_load(&v_item, "item"), py_call(&py_builtin("set"), &Vec::new(), &Vec::new())], &Vec::new()) })) {
        let _ = py_call(&py_attr(&py_subscript(&cell_load(&v_groups, "groups"), &py_unary("-", &v_int(1))), "append"), &vec![cell_load(&v_item, "item")], &Vec::new());
    } else {
        let _ = py_call(&py_attr(&cell_load(&v_groups, "groups"), "append"), &vec![v_list(vec![cell_load(&v_item, "item")])], &Vec::new());
    }
} });
            if t13_code == 1 { break; }
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("group_consecutive")))) {
            signal_return(cell_load(&v_groups, "groups"));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("run_lengths")))) {
            signal_return({ let v_groups = v_groups.clone(); {
    let v_group = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t14_iter = py_iterate(&cell_load(&v_groups, "groups"));
    loop {
        let Some(t15_item) = py_iter_next(&t14_iter) else { break; };
        cell_store(&v_group, t15_item);
        items.push(py_call(&py_builtin("len"), &vec![cell_load(&v_group, "group")], &Vec::new()));
    }
    v_list(items)
} });
        }
        signal_return({ let v_groups = v_groups.clone(); {
    let v_group = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t16_iter = py_iterate(&cell_load(&v_groups, "groups"));
    loop {
        let Some(t17_item) = py_iter_next(&t16_iter) else { break; };
        cell_store(&v_group, t17_item);
        items.push(py_subscript(&cell_load(&v_group, "group"), &v_int(0)));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("split_into")))) {
        cell_store(&v_count, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("個数")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(1))), { let v_count = v_count.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_count, "count"), &v_int(10000))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": split_into の個数は 1 から 10000 までで書いてください"]))], &Vec::new()));
        }
        let t18_unpack = py_unpack(&py_call(&py_builtin("divmod"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), cell_load(&v_count, "count")], &Vec::new()), 2);
        cell_store(&v_base, t18_unpack[0].clone());
        cell_store(&v_extra, t18_unpack[1].clone());
        cell_store(&v_result, v_list(vec![]));
        cell_store(&v_start, v_int(0));
        let t19_iter = py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_count, "count")], &Vec::new()));
        loop {
            let Some(t21_item) = py_iter_next(&t19_iter) else { break; };
            cell_store(&v_index, t21_item);
            let t22_code = py_run_loop_body({ let v_size = v_size.clone(); let v_base = v_base.clone(); let v_index = v_index.clone(); let v_extra = v_extra.clone(); let v_result = v_result.clone(); let v_target = v_target.clone(); let v_start = v_start.clone(); move || {
    cell_store(&v_size, py_bin_op("+", &cell_load(&v_base, "base"), &py_cond(py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_index, "index"), &cell_load(&v_extra, "extra")))), move || v_int(1), move || v_int(0))));
    let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![py_call(&py_builtin("list"), &vec![py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_start, "start"), &cell_load(&v_size, "size")), step: v_none() })))], &Vec::new())], &Vec::new());
    cell_store(&v_start, py_aug_assign("+", &cell_load(&v_start, "start"), &cell_load(&v_size, "size")));
} });
            if t22_code == 1 { break; }
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("windows_with_step")))) {
        cell_store(&v_size, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("大きさ")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_size, "size"), &v_int(1)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": windows_with_step の大きさは 1 以上で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_step, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("間隔")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_step, "step"), &v_int(1)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": windows_with_step の間隔は 1 以上で書いてください"]))], &Vec::new()));
        }
        signal_return({ let v_target = v_target.clone(); let v_size = v_size.clone(); let v_step = v_step.clone(); {
    let v_start = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t23_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(0), py_bin_op("+", &py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &cell_load(&v_size, "size")), &v_int(1)), cell_load(&v_step, "step")], &Vec::new()));
    loop {
        let Some(t24_item) = py_iter_next(&t23_iter) else { break; };
        cell_store(&v_start, t24_item);
        items.push(py_call(&py_builtin("list"), &vec![py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_start, "start"), &cell_load(&v_size, "size")), step: v_none() })))], &Vec::new()));
    }
    v_list(items)
} });
    }
    cell_store(&v_other, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_list"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    cell_store(&v_kinds, { let v_self = v_self.clone(); py_func("kinds", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t25_bound = py_bind("kinds", &["items"], vec![], &[], vec![], args, kwargs);
let v_items = cell(t25_bound[0].clone());
let v_found = cell(v_unbound());
let v_item = cell(v_unbound());
py_run_func({ let v_found = v_found.clone(); let v_item = v_item.clone(); let v_items = v_items.clone(); let v_self = v_self.clone(); move || {
    cell_store(&v_found, v_list(vec![]));
    let t26_iter = py_iterate(&cell_load(&v_items, "items"));
    loop {
        let Some(t28_item) = py_iter_next(&t26_iter) else { break; };
        cell_store(&v_item, t28_item);
        let t29_code = py_run_loop_body({ let v_found = v_found.clone(); let v_self = v_self.clone(); let v_item = v_item.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("any"), &vec![{ let v_found = v_found.clone(); let v_self = v_self.clone(); let v_item = v_item.clone(); {
    let v_kind = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_found, "found")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t30_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_kind = v_kind.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t30_pull = t30_pull.clone(); let v_found = v_found.clone(); let v_self = v_self.clone(); let v_item = v_item.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t31_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t31_item) = t31_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_kind, t31_item);
                return Some(py_call(&py_attr(&cell_load(&v_self, "self"), "_equal"), &vec![cell_load(&v_kind, "kind"), cell_load(&v_item, "item"), py_call(&py_builtin("set"), &Vec::new(), &Vec::new())], &Vec::new()));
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
        let _ = py_call(&py_attr(&cell_load(&v_found, "found"), "append"), &vec![cell_load(&v_item, "item")], &Vec::new());
    }
} });
        if t29_code == 1 { break; }
    }
    signal_return(cell_load(&v_found, "found"));
} })
}) });
    cell_store(&v_target_kinds, py_call(&cell_load(&v_kinds, "kinds"), &vec![cell_load(&v_target, "target")], &Vec::new()));
    cell_store(&v_other_kinds, py_call(&cell_load(&v_kinds, "kinds"), &vec![cell_load(&v_other, "other")], &Vec::new()));
    cell_store(&v_common, { let v_target_kinds = v_target_kinds.clone(); let v_other_kinds = v_other_kinds.clone(); let v_self = v_self.clone(); {
    let v_kind = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t32_iter = py_iterate(&cell_load(&v_target_kinds, "target_kinds"));
    loop {
        let Some(t33_item) = py_iter_next(&t32_iter) else { break; };
        cell_store(&v_kind, t33_item);
        if py_truthy(&py_call(&py_builtin("any"), &vec![{ let v_other_kinds = v_other_kinds.clone(); let v_self = v_self.clone(); let v_kind = v_kind.clone(); {
    let v_other_kind = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_other_kinds, "other_kinds")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t34_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_other_kind = v_other_kind.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t34_pull = t34_pull.clone(); let v_other_kinds = v_other_kinds.clone(); let v_self = v_self.clone(); let v_kind = v_kind.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t35_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t35_item) = t35_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_other_kind, t35_item);
                return Some(py_call(&py_attr(&cell_load(&v_self, "self"), "_equal"), &vec![cell_load(&v_kind, "kind"), cell_load(&v_other_kind, "other_kind"), py_call(&py_builtin("set"), &Vec::new(), &Vec::new())], &Vec::new()));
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
            items.push(cell_load(&v_kind, "kind"));
        }
    }
    v_list(items)
} });
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_common")))) {
        signal_return(py_call(&py_builtin("len"), &vec![cell_load(&v_common, "common")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_subset")))) {
        signal_return(v_bool(py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_common, "common")], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_target_kinds, "target_kinds")], &Vec::new()))));
    }
    signal_return(v_bool(!py_truthy(&cell_load(&v_common, "common"))));
} })
})), ("_list_expansion9_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t36_bound = py_bind("_list_expansion9_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t36_bound[0].clone());
let v_values = cell(t36_bound[1].clone());
let v_line = cell(t36_bound[2].clone());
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
py_run_func({ let v_chosen = v_chosen.clone(); let v_counts = v_counts.clone(); let v_destination = v_destination.clone(); let v_item = v_item.clone(); let v_kind = v_kind.clone(); let v_kinds = v_kinds.clone(); let v_lengths = v_lengths.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_other = v_other.clone(); let v_position = v_position.clone(); let v_positions = v_positions.clone(); let v_previous = v_previous.clone(); let v_raw = v_raw.clone(); let v_raw_positions = v_raw_positions.clone(); let v_result = v_result.clone(); let v_rows = v_rows.clone(); let v_self = v_self.clone(); let v_size = v_size.clone(); let v_source = v_source.clone(); let v_target = v_target.clone(); let v_values = v_values.clone(); let v_wanted = v_wanted.clone(); let v_wanted_count = v_wanted_count.clone(); let v_width = v_width.clone(); move || {
    cell_store(&v_target, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_list"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("take_at_indices"), v_str("drop_at_indices"), v_str("replace_at_indices")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_raw_positions, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_list"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_positions, v_list(vec![]));
        let t37_iter = py_iterate(&cell_load(&v_raw_positions, "raw_positions"));
        loop {
            let Some(t39_item) = py_iter_next(&t37_iter) else { break; };
            cell_store(&v_raw, t39_item);
            let t40_code = py_run_loop_body({ let v_position = v_position.clone(); let v_self = v_self.clone(); let v_raw = v_raw.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_target = v_target.clone(); let v_positions = v_positions.clone(); move || {
    cell_store(&v_position, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![cell_load(&v_raw, "raw"), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("位置")], &Vec::new()));
    if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_position, "position"), &v_int(0))), { let v_position = v_position.clone(); let v_target = v_target.clone(); move || v_bool(py_compare_op(">=", &cell_load(&v_position, "position"), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の位置 ", &py_fstr_value(&cell_load(&v_position, "position"), 0, ""), " は範囲外です（要素は ", &py_fstr_value(&py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), 0, ""), " 個です）"]))], &Vec::new()));
    }
    let _ = py_call(&py_attr(&cell_load(&v_positions, "positions"), "append"), &vec![cell_load(&v_position, "position")], &Vec::new());
} });
            if t40_code == 1 { break; }
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("take_at_indices")))) {
            signal_return({ let v_positions = v_positions.clone(); let v_target = v_target.clone(); {
    let v_position = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t41_iter = py_iterate(&cell_load(&v_positions, "positions"));
    loop {
        let Some(t42_item) = py_iter_next(&t41_iter) else { break; };
        cell_store(&v_position, t42_item);
        items.push(py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_position, "position")));
    }
    v_list(items)
} });
        }
        cell_store(&v_chosen, py_call(&py_builtin("set"), &vec![cell_load(&v_positions, "positions")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("drop_at_indices")))) {
            signal_return({ let v_target = v_target.clone(); let v_chosen = v_chosen.clone(); {
    let v_item = cell(v_unbound());
    let v_position = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t43_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_target, "target")], &Vec::new()));
    loop {
        let Some(t44_item) = py_iter_next(&t43_iter) else { break; };
        let t45_unpack = py_unpack(&t44_item, 2);
        cell_store(&v_position, t45_unpack[0].clone());
        cell_store(&v_item, t45_unpack[1].clone());
        if py_truthy(&v_bool((!py_contains(&cell_load(&v_chosen, "chosen"), &cell_load(&v_position, "position"))))) {
            items.push(cell_load(&v_item, "item"));
        }
    }
    v_list(items)
} });
        }
        signal_return({ let v_target = v_target.clone(); let v_chosen = v_chosen.clone(); let v_values = v_values.clone(); {
    let v_item = cell(v_unbound());
    let v_position = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t46_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_target, "target")], &Vec::new()));
    loop {
        let Some(t47_item) = py_iter_next(&t46_iter) else { break; };
        let t48_unpack = py_unpack(&t47_item, 2);
        cell_store(&v_position, t48_unpack[0].clone());
        cell_store(&v_item, t48_unpack[1].clone());
        items.push(py_cond(py_truthy(&v_bool(py_contains(&cell_load(&v_chosen, "chosen"), &cell_load(&v_position, "position")))), { let v_values = v_values.clone(); move || py_subscript(&cell_load(&v_values, "values"), &v_int(2)) }, { let v_item = v_item.clone(); move || cell_load(&v_item, "item") }));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("move_element")))) {
        cell_store(&v_source, py_call(&py_attr(&cell_load(&v_self, "self"), "_list_position"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_destination, py_call(&py_attr(&cell_load(&v_self, "self"), "_list_position"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_result, py_call(&py_builtin("list"), &vec![cell_load(&v_target, "target")], &Vec::new()));
        let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "insert"), &vec![cell_load(&v_destination, "destination"), py_call(&py_attr(&cell_load(&v_result, "result"), "pop"), &vec![cell_load(&v_source, "source")], &Vec::new())], &Vec::new());
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("remove_values"), v_str("keep_values")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_wanted, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_list"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        signal_return({ let v_target = v_target.clone(); let v_wanted = v_wanted.clone(); let v_self = v_self.clone(); let v_name = v_name.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t49_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t50_item) = py_iter_next(&t49_iter) else { break; };
        cell_store(&v_item, t50_item);
        if py_truthy(&v_bool(py_eq(&py_call(&py_builtin("any"), &vec![{ let v_wanted = v_wanted.clone(); let v_self = v_self.clone(); let v_item = v_item.clone(); {
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_wanted, "wanted")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t51_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t51_pull = t51_pull.clone(); let v_wanted = v_wanted.clone(); let v_self = v_self.clone(); let v_item = v_item.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t52_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t52_item) = t52_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_value, t52_item);
                return Some(py_call(&py_attr(&cell_load(&v_self, "self"), "_equal"), &vec![cell_load(&v_item, "item"), cell_load(&v_value, "value"), py_call(&py_builtin("set"), &Vec::new(), &Vec::new())], &Vec::new()));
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
} }], &Vec::new()), &v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("keep_values")))))) {
            items.push(cell_load(&v_item, "item"));
        }
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("count_runs"), v_str("longest_run_length"), v_str("shortest_run_length")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_lengths, v_list(vec![]));
        cell_store(&v_previous, v_none());
        let t53_iter = py_iterate(&cell_load(&v_target, "target"));
        loop {
            let Some(t55_item) = py_iter_next(&t53_iter) else { break; };
            cell_store(&v_item, t55_item);
            let t56_code = py_run_loop_body({ let v_lengths = v_lengths.clone(); let v_self = v_self.clone(); let v_previous = v_previous.clone(); let v_item = v_item.clone(); move || {
    if py_truthy(&py_and(&cell_load(&v_lengths, "lengths"), { let v_self = v_self.clone(); let v_previous = v_previous.clone(); let v_item = v_item.clone(); move || py_call(&py_attr(&cell_load(&v_self, "self"), "_equal"), &vec![cell_load(&v_previous, "previous"), cell_load(&v_item, "item"), py_call(&py_builtin("set"), &Vec::new(), &Vec::new())], &Vec::new()) })) {
        let t57_obj = cell_load(&v_lengths, "lengths");
        let t58_idx = py_unary("-", &v_int(1));
        py_set_item(&t57_obj, &t58_idx, &py_aug_assign("+", &py_subscript(&t57_obj, &t58_idx), &v_int(1)));
    } else {
        let _ = py_call(&py_attr(&cell_load(&v_lengths, "lengths"), "append"), &vec![v_int(1)], &Vec::new());
    }
    cell_store(&v_previous, cell_load(&v_item, "item"));
} });
            if t56_code == 1 { break; }
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_runs")))) {
            signal_return(py_call(&py_builtin("len"), &vec![cell_load(&v_lengths, "lengths")], &Vec::new()));
        }
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_lengths, "lengths")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 空のリストの", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), "は求められません"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("longest_run_length")))) {
            signal_return(py_call(&py_builtin("max"), &vec![cell_load(&v_lengths, "lengths")], &Vec::new()));
        }
        signal_return(py_call(&py_builtin("min"), &vec![cell_load(&v_lengths, "lengths")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("most_common_values"), v_str("least_common_values")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_target, "target")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 空のリストの", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), "は求められません"]))], &Vec::new()));
        }
        cell_store(&v_kinds, v_list(vec![]));
        let t59_iter = py_iterate(&cell_load(&v_target, "target"));
        loop {
            let Some(t61_item) = py_iter_next(&t59_iter) else { break; };
            cell_store(&v_item, t61_item);
            let t62_code = py_run_loop_body({ let v_kind = v_kind.clone(); let v_kinds = v_kinds.clone(); let v_self = v_self.clone(); let v_item = v_item.clone(); move || {
    let t63_iter = py_iterate(&cell_load(&v_kinds, "kinds"));
    let mut t64_broke = false;
    loop {
        let Some(t65_item) = py_iter_next(&t63_iter) else { break; };
        cell_store(&v_kind, t65_item);
        let t66_code = py_run_loop_body({ let v_self = v_self.clone(); let v_kind = v_kind.clone(); let v_item = v_item.clone(); move || {
    if py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_equal"), &vec![py_subscript(&cell_load(&v_kind, "kind"), &v_int(0)), cell_load(&v_item, "item"), py_call(&py_builtin("set"), &Vec::new(), &Vec::new())], &Vec::new())) {
        py_set_item(&cell_load(&v_kind, "kind"), &v_int(1), &py_bin_op("+", &py_call(&py_builtin("int"), &vec![py_subscript(&cell_load(&v_kind, "kind"), &v_int(1))], &Vec::new()), &v_int(1)));
        signal_break();
    }
} });
        if t66_code == 1 { t64_broke = true; break; }
    }
    if !t64_broke {
        let _ = py_call(&py_attr(&cell_load(&v_kinds, "kinds"), "append"), &vec![v_list(vec![cell_load(&v_item, "item"), v_int(1)])], &Vec::new());
    }
} });
            if t62_code == 1 { break; }
        }
        cell_store(&v_counts, { let v_kinds = v_kinds.clone(); {
    let v_kind = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t67_iter = py_iterate(&cell_load(&v_kinds, "kinds"));
    loop {
        let Some(t68_item) = py_iter_next(&t67_iter) else { break; };
        cell_store(&v_kind, t68_item);
        items.push(py_call(&py_builtin("int"), &vec![py_subscript(&cell_load(&v_kind, "kind"), &v_int(1))], &Vec::new()));
    }
    v_list(items)
} });
        cell_store(&v_wanted_count, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("most_common_values")))), { let v_counts = v_counts.clone(); move || py_call(&py_builtin("max"), &vec![cell_load(&v_counts, "counts")], &Vec::new()) }, { let v_counts = v_counts.clone(); move || py_call(&py_builtin("min"), &vec![cell_load(&v_counts, "counts")], &Vec::new()) }));
        signal_return({ let v_kinds = v_kinds.clone(); let v_wanted_count = v_wanted_count.clone(); {
    let v_kind = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t69_iter = py_iterate(&cell_load(&v_kinds, "kinds"));
    loop {
        let Some(t70_item) = py_iter_next(&t69_iter) else { break; };
        cell_store(&v_kind, t70_item);
        if py_truthy(&v_bool(py_eq(&py_call(&py_builtin("int"), &vec![py_subscript(&cell_load(&v_kind, "kind"), &v_int(1))], &Vec::new()), &cell_load(&v_wanted_count, "wanted_count")))) {
            items.push(py_subscript(&cell_load(&v_kind, "kind"), &v_int(0)));
        }
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("zip_longest_lists")))) {
        cell_store(&v_other, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_list"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_size, py_call(&py_builtin("max"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), py_call(&py_builtin("len"), &vec![cell_load(&v_other, "other")], &Vec::new())], &Vec::new()));
        signal_return({ let v_size = v_size.clone(); let v_target = v_target.clone(); let v_values = v_values.clone(); let v_other = v_other.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t71_iter = py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_size, "size")], &Vec::new()));
    loop {
        let Some(t72_item) = py_iter_next(&t71_iter) else { break; };
        cell_store(&v_index, t72_item);
        items.push(v_list(vec![py_cond(py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_index, "index"), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())))), { let v_target = v_target.clone(); let v_index = v_index.clone(); move || py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_index, "index")) }, { let v_values = v_values.clone(); move || py_subscript(&cell_load(&v_values, "values"), &v_int(2)) }), py_cond(py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_index, "index"), &py_call(&py_builtin("len"), &vec![cell_load(&v_other, "other")], &Vec::new())))), { let v_other = v_other.clone(); let v_index = v_index.clone(); move || py_subscript(&cell_load(&v_other, "other"), &cell_load(&v_index, "index")) }, { let v_values = v_values.clone(); move || py_subscript(&cell_load(&v_values, "values"), &v_int(2)) })]));
    }
    v_list(items)
} });
    }
    cell_store(&v_rows, { let v_target = v_target.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); {
    let v_row = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t73_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t74_item) = py_iter_next(&t73_iter) else { break; };
        cell_store(&v_row, t74_item);
        items.push(py_call(&py_attr(&cell_load(&v_self, "self"), "_require_list"), &vec![cell_load(&v_row, "row"), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    }
    v_list(items)
} });
    cell_store(&v_width, py_call(&py_builtin("max"), &vec![{ let v_rows = v_rows.clone(); {
    let v_row = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_rows, "rows")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t75_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_row = v_row.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t75_pull = t75_pull.clone(); let v_rows = v_rows.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t76_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t76_item) = t76_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_row, t76_item);
                return Some(py_call(&py_builtin("len"), &vec![cell_load(&v_row, "row")], &Vec::new()));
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
    if py_truthy(&v_bool(py_compare_op(">", &py_bin_op("*", &py_call(&py_builtin("len"), &vec![cell_load(&v_rows, "rows")], &Vec::new()), &cell_load(&v_width, "width")), &py_load_global(&g_get("_evaluator_list_expansion._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": transpose_padded の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_list_expansion._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT"), 0, ""), " 個までです"]))], &Vec::new()));
    }
    signal_return({ let v_width = v_width.clone(); let v_rows = v_rows.clone(); let v_values = v_values.clone(); {
    let v_column = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t77_iter = py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_width, "width")], &Vec::new()));
    loop {
        let Some(t78_item) = py_iter_next(&t77_iter) else { break; };
        cell_store(&v_column, t78_item);
        items.push({ let v_rows = v_rows.clone(); let v_column = v_column.clone(); let v_values = v_values.clone(); {
    let v_row = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t79_iter = py_iterate(&cell_load(&v_rows, "rows"));
    loop {
        let Some(t80_item) = py_iter_next(&t79_iter) else { break; };
        cell_store(&v_row, t80_item);
        items.push(py_cond(py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_column, "column"), &py_call(&py_builtin("len"), &vec![cell_load(&v_row, "row")], &Vec::new())))), { let v_row = v_row.clone(); let v_column = v_column.clone(); move || py_subscript(&cell_load(&v_row, "row"), &cell_load(&v_column, "column")) }, { let v_values = v_values.clone(); move || py_subscript(&cell_load(&v_values, "values"), &v_int(1)) }));
    }
    v_list(items)
} });
    }
    v_list(items)
} });
} })
})), ("_list_expansion10_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t81_bound = py_bind("_list_expansion10_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t81_bound[0].clone());
let v_values = cell(t81_bound[1].clone());
let v_line = cell(t81_bound[2].clone());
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
py_run_func({ let v_ascending = v_ascending.clone(); let v_end = v_end.clone(); let v_first = v_first.clone(); let v_item = v_item.clone(); let v_left = v_left.clone(); let v_line = v_line.clone(); let v_middle = v_middle.clone(); let v_name = v_name.clone(); let v_result = v_result.clone(); let v_right = v_right.clone(); let v_runs = v_runs.clone(); let v_second = v_second.clone(); let v_self = v_self.clone(); let v_start = v_start.clone(); let v_target = v_target.clone(); let v_value = v_value.clone(); let v_values = v_values.clone(); move || {
    cell_store(&v_target, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_list"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("swap_elements")))) {
        cell_store(&v_first, py_call(&py_attr(&cell_load(&v_self, "self"), "_list_position"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_second, py_call(&py_attr(&cell_load(&v_self, "self"), "_list_position"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_result, py_call(&py_builtin("list"), &vec![cell_load(&v_target, "target")], &Vec::new()));
        let t82_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_result, "result"), &cell_load(&v_second, "second")), py_subscript(&cell_load(&v_result, "result"), &cell_load(&v_first, "first"))]), 2);
        py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_first, "first"), &t82_unpack[0].clone());
        py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_second, "second"), &t82_unpack[1].clone());
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("reverse_range")))) {
        cell_store(&v_start, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("開始位置")], &Vec::new()));
        cell_store(&v_end, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("終了位置")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_start, "start"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": reverse_range の開始位置は 0 以上で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_start, "start"), &cell_load(&v_end, "end")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": reverse_range の開始位置は終了位置以下で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_end, "end"), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": reverse_range の終了位置 ", &py_fstr_value(&cell_load(&v_end, "end"), 0, ""), " は範囲外です（要素は ", &py_fstr_value(&py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), 0, ""), " 個です）"]))], &Vec::new()));
        }
        signal_return(py_bin_op("+", &py_bin_op("+", &py_call(&py_builtin("list"), &vec![py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_start, "start"), step: v_none() })))], &Vec::new()), &py_call(&py_builtin("list"), &vec![py_call(&py_builtin("reversed"), &vec![py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: cell_load(&v_end, "end"), step: v_none() })))], &Vec::new())], &Vec::new())), &py_call(&py_builtin("list"), &vec![py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_end, "end"), stop: v_none(), step: v_none() })))], &Vec::new())));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("center_elements")))) {
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_target, "target")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 空のリストのcenter_elementsは求められません"]))], &Vec::new()));
        }
        cell_store(&v_middle, py_bin_op("//", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &v_int(2)));
        if py_truthy(&py_bin_op("%", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &v_int(2))) {
            signal_return(v_list(vec![py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_middle, "middle"))]));
        }
        signal_return(v_list(vec![py_subscript(&cell_load(&v_target, "target"), &py_bin_op("-", &cell_load(&v_middle, "middle"), &v_int(1))), py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_middle, "middle"))]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("adjacent_sums"), v_str("adjacent_products")]), &cell_load(&v_name, "name")))) {
        let t83_iter = py_iterate(&cell_load(&v_target, "target"));
        loop {
            let Some(t85_item) = py_iter_next(&t83_iter) else { break; };
            cell_store(&v_item, t85_item);
            let t86_code = py_run_loop_body({ let v_item = v_item.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_load_global(&g_get("_evaluator_list_expansion._is_number"), "_is_number"), &vec![cell_load(&v_item, "item")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは数値だけのリストです"]))], &Vec::new()));
    }
    if py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_item, "item"), py_builtin("float")], &Vec::new()), { let v_item = v_item.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_list_expansion.math"), "math"), "isfinite"), &vec![cell_load(&v_item, "item")], &Vec::new()))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは有限の数値だけのリストです"]))], &Vec::new()));
    }
} });
            if t86_code == 1 { break; }
        }
        cell_store(&v_result, v_list(vec![]));
        let t87_iter = py_iterate(&py_call(&py_builtin("zip"), &vec![cell_load(&v_target, "target"), py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() })))], &py_kwargs(vec![(Some("strict"), v_bool(false))])));
        loop {
            let Some(t89_item) = py_iter_next(&t87_iter) else { break; };
            let t90_unpack = py_unpack(&t89_item, 2);
            cell_store(&v_left, t90_unpack[0].clone());
            cell_store(&v_right, t90_unpack[1].clone());
            let t91_code = py_run_loop_body({ let v_value = v_value.clone(); let v_name = v_name.clone(); let v_left = v_left.clone(); let v_right = v_right.clone(); let v_line = v_line.clone(); let v_result = v_result.clone(); move || {
    let t93_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_value = v_value.clone(); let v_name = v_name.clone(); let v_left = v_left.clone(); let v_right = v_right.clone(); move || {
    cell_store(&v_value, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("adjacent_sums")))), { let v_left = v_left.clone(); let v_right = v_right.clone(); move || py_bin_op("+", &cell_load(&v_left, "left"), &cell_load(&v_right, "right")) }, { let v_left = v_left.clone(); let v_right = v_right.clone(); move || py_bin_op("*", &cell_load(&v_left, "left"), &cell_load(&v_right, "right")) }));
} }));
    match t93_result {
        Ok(()) => {}
        Err(t94_exc) => {
            let t94_exc = match t94_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t95_matched = false;
            if !t95_matched && py_exc_matches(&t94_exc, &py_builtin("OverflowError")) {
                t95_matched = true;
                py_current_exc_push(t94_exc.clone());
                let t96_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                if let Err(payload) = t96_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t95_matched {
                py_raise_value(t94_exc);
            }
        }
    }
    if py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("float")], &Vec::new()), { let v_value = v_value.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_list_expansion.math"), "math"), "isfinite"), &vec![cell_load(&v_value, "value")], &Vec::new()))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
    }
    let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![cell_load(&v_value, "value")], &Vec::new());
} });
            if t91_code == 1 { break; }
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_equal_pairs")))) {
        signal_return(py_call(&py_builtin("sum"), &vec![{ let v_target = v_target.clone(); let v_self = v_self.clone(); {
    let v_left = cell(v_unbound());
    let v_right = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("zip"), &vec![cell_load(&v_target, "target"), py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() })))], &py_kwargs(vec![(Some("strict"), v_bool(false))]))));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t97_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_left = v_left.clone(); let v_right = v_right.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t97_pull = t97_pull.clone(); let v_target = v_target.clone(); let v_self = v_self.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t98_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t98_item) = t98_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t99_unpack = py_unpack(&t98_item, 2);
                cell_store(&v_left, t99_unpack[0].clone());
                cell_store(&v_right, t99_unpack[1].clone());
                if !(py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_equal"), &vec![cell_load(&v_left, "left"), cell_load(&v_right, "right"), py_call(&py_builtin("set"), &Vec::new(), &Vec::new())], &Vec::new()))) { continue; }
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
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_require_orderable"), &vec![cell_load(&v_target, "target"), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new());
    let t100_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t102_item) = py_iter_next(&t100_iter) else { break; };
        cell_store(&v_item, t102_item);
        let t103_code = py_run_loop_body({ let v_item = v_item.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    if py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_item, "item"), py_builtin("float")], &Vec::new()), { let v_item = v_item.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_list_expansion.math"), "math"), "isfinite"), &vec![cell_load(&v_item, "item")], &Vec::new()))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは有限の数値だけか文字列だけのリストです"]))], &Vec::new()));
    }
} });
        if t103_code == 1 { break; }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_inversions")))) {
        signal_return(py_call(&py_builtin("sum"), &vec![{ let v_target = v_target.clone(); {
    let v_index = cell(v_unbound());
    let v_left = cell(v_unbound());
    let v_right = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    let it1: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active1: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_target, "target")], &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t104_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_index = v_index.clone(); let v_left = v_left.clone(); let v_right = v_right.clone(); let it0 = it0.clone(); let it1 = it1.clone(); let inner_active0 = inner_active0.clone(); let inner_active1 = inner_active1.clone(); let t104_pull = t104_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                if inner_active0.get() {
                    let t105_value = t104_pull.borrow().as_ref().unwrap().clone()(1);
                    if t105_value.is_some() { return t105_value; }
                    inner_active0.set(false);
                }
                let t106_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t106_item) = t106_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t107_unpack = py_unpack(&t106_item, 2);
                cell_store(&v_index, t107_unpack[0].clone());
                cell_store(&v_left, t107_unpack[1].clone());
                inner_active0.set(true);
                let t108_value = t104_pull.borrow().as_ref().unwrap().clone()(1);
                if t108_value.is_some() { return t108_value; }
                inner_active0.set(false);
            }
        }
        1 => {
            loop {
                if it1.borrow().is_none() {
                    *it1.borrow_mut() = Some(py_iterate(&py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1)), stop: v_none(), step: v_none() })))));
                }
                let t109_item = { let iter_value = it1.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t109_item) = t109_item else {
                    *it1.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_right, t109_item);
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
} }], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("count_ascending_pairs"), v_str("count_descending_pairs")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_ascending_pairs")))) {
            signal_return(py_call(&py_builtin("sum"), &vec![{ let v_target = v_target.clone(); {
    let v_left = cell(v_unbound());
    let v_right = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("zip"), &vec![cell_load(&v_target, "target"), py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() })))], &py_kwargs(vec![(Some("strict"), v_bool(false))]))));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t110_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_left = v_left.clone(); let v_right = v_right.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t110_pull = t110_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t111_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t111_item) = t111_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t112_unpack = py_unpack(&t111_item, 2);
                cell_store(&v_left, t112_unpack[0].clone());
                cell_store(&v_right, t112_unpack[1].clone());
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
} }], &Vec::new()));
        }
        signal_return(py_call(&py_builtin("sum"), &vec![{ let v_target = v_target.clone(); {
    let v_left = cell(v_unbound());
    let v_right = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("zip"), &vec![cell_load(&v_target, "target"), py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() })))], &py_kwargs(vec![(Some("strict"), v_bool(false))]))));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t113_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_left = v_left.clone(); let v_right = v_right.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t113_pull = t113_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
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
} }], &Vec::new()));
    }
    cell_store(&v_ascending, v_bool(py_contains(&v_tuple(vec![v_str("longest_ascending_run"), v_str("split_ascending_runs")]), &cell_load(&v_name, "name"))));
    cell_store(&v_runs, v_list(vec![]));
    let t116_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t118_item) = py_iter_next(&t116_iter) else { break; };
        cell_store(&v_item, t118_item);
        let t119_code = py_run_loop_body({ let v_runs = v_runs.clone(); let v_ascending = v_ascending.clone(); let v_item = v_item.clone(); move || {
    if py_truthy(&py_and(&cell_load(&v_runs, "runs"), { let v_ascending = v_ascending.clone(); let v_runs = v_runs.clone(); let v_item = v_item.clone(); move || py_cond(py_truthy(&cell_load(&v_ascending, "ascending")), { let v_runs = v_runs.clone(); let v_item = v_item.clone(); move || v_bool(py_compare_op("<=", &py_subscript(&py_subscript(&cell_load(&v_runs, "runs"), &py_unary("-", &v_int(1))), &py_unary("-", &v_int(1))), &cell_load(&v_item, "item"))) }, { let v_runs = v_runs.clone(); let v_item = v_item.clone(); move || v_bool(py_compare_op(">=", &py_subscript(&py_subscript(&cell_load(&v_runs, "runs"), &py_unary("-", &v_int(1))), &py_unary("-", &v_int(1))), &cell_load(&v_item, "item"))) }) })) {
        let _ = py_call(&py_attr(&py_subscript(&cell_load(&v_runs, "runs"), &py_unary("-", &v_int(1))), "append"), &vec![cell_load(&v_item, "item")], &Vec::new());
    } else {
        let _ = py_call(&py_attr(&cell_load(&v_runs, "runs"), "append"), &vec![v_list(vec![cell_load(&v_item, "item")])], &Vec::new());
    }
} });
        if t119_code == 1 { break; }
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("split_ascending_runs"), v_str("split_descending_runs")]), &cell_load(&v_name, "name")))) {
        signal_return(cell_load(&v_runs, "runs"));
    }
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_runs, "runs")))) {
        signal_return(v_list(vec![]));
    }
    signal_return(py_call(&py_builtin("list"), &vec![py_call(&py_builtin("max"), &vec![cell_load(&v_runs, "runs")], &py_kwargs(vec![(Some("key"), py_builtin("len"))]))], &Vec::new()));
} })
})), ("_list_expansion11_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t120_bound = py_bind("_list_expansion11_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t120_bound[0].clone());
let v_values = cell(t120_bound[1].clone());
let v_line = cell(t120_bound[2].clone());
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
py_run_func({ let v_bounds_ok = v_bounds_ok.clone(); let v_end = v_end.clone(); let v_high = v_high.clone(); let v_index = v_index.clone(); let v_item = v_item.clone(); let v_left = v_left.clone(); let v_line = v_line.clone(); let v_low = v_low.clone(); let v_middle = v_middle.clone(); let v_name = v_name.clone(); let v_numeric = v_numeric.clone(); let v_result = v_result.clone(); let v_right = v_right.clone(); let v_segment = v_segment.clone(); let v_self = v_self.clone(); let v_shift = v_shift.clone(); let v_signs = v_signs.clone(); let v_start = v_start.clone(); let v_target = v_target.clone(); let v_value = v_value.clone(); let v_values = v_values.clone(); move || {
    cell_store(&v_target, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_list"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_half"), v_str("second_half")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_middle, py_bin_op("//", &py_bin_op("+", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &v_int(1)), &v_int(2)));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("first_half")))) {
            signal_return(py_call(&py_builtin("list"), &vec![py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_middle, "middle"), step: v_none() })))], &Vec::new()));
        }
        signal_return(py_call(&py_builtin("list"), &vec![py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_middle, "middle"), stop: v_none(), step: v_none() })))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("even_index_elements"), v_str("odd_index_elements")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_start, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("even_index_elements")))), move || v_int(0), move || v_int(1)));
        signal_return(py_call(&py_builtin("list"), &vec![py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: v_none(), step: v_int(2) })))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("adjacent_ratios"), v_str("count_sign_changes")]), &cell_load(&v_name, "name")))) {
        let t121_iter = py_iterate(&cell_load(&v_target, "target"));
        loop {
            let Some(t123_item) = py_iter_next(&t121_iter) else { break; };
            cell_store(&v_item, t123_item);
            let t124_code = py_run_loop_body({ let v_item = v_item.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_load_global(&g_get("_evaluator_list_expansion._is_number"), "_is_number"), &vec![cell_load(&v_item, "item")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは数値だけのリストです"]))], &Vec::new()));
    }
    if py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_item, "item"), py_builtin("float")], &Vec::new()), { let v_item = v_item.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_list_expansion.math"), "math"), "isfinite"), &vec![cell_load(&v_item, "item")], &Vec::new()))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは有限の数値だけのリストです"]))], &Vec::new()));
    }
} });
            if t124_code == 1 { break; }
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_sign_changes")))) {
            cell_store(&v_signs, { let v_target = v_target.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t125_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t126_item) = py_iter_next(&t125_iter) else { break; };
        cell_store(&v_item, t126_item);
        if py_truthy(&v_bool((!py_eq(&cell_load(&v_item, "item"), &v_int(0))))) {
            items.push(py_cond(py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_item, "item"), &v_int(0)))), move || v_int(1), move || py_unary("-", &v_int(1))));
        }
    }
    v_list(items)
} });
            signal_return(py_call(&py_builtin("sum"), &vec![{ let v_signs = v_signs.clone(); {
    let v_left = cell(v_unbound());
    let v_right = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("zip"), &vec![cell_load(&v_signs, "signs"), py_subscript(&cell_load(&v_signs, "signs"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() })))], &py_kwargs(vec![(Some("strict"), v_bool(false))]))));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t127_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_left = v_left.clone(); let v_right = v_right.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t127_pull = t127_pull.clone(); let v_signs = v_signs.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t128_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t128_item) = t128_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t129_unpack = py_unpack(&t128_item, 2);
                cell_store(&v_left, t129_unpack[0].clone());
                cell_store(&v_right, t129_unpack[1].clone());
                if !(py_truthy(&v_bool((!py_eq(&cell_load(&v_left, "left"), &cell_load(&v_right, "right")))))) { continue; }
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
        cell_store(&v_result, v_list(vec![]));
        let t130_iter = py_iterate(&py_call(&py_builtin("zip"), &vec![cell_load(&v_target, "target"), py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() })))], &py_kwargs(vec![(Some("strict"), v_bool(false))])));
        loop {
            let Some(t132_item) = py_iter_next(&t130_iter) else { break; };
            let t133_unpack = py_unpack(&t132_item, 2);
            cell_store(&v_left, t133_unpack[0].clone());
            cell_store(&v_right, t133_unpack[1].clone());
            let t134_code = py_run_loop_body({ let v_left = v_left.clone(); let v_line = v_line.clone(); let v_value = v_value.clone(); let v_right = v_right.clone(); let v_result = v_result.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_left, "left"), &v_int(0)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": adjacent_ratios では0 では割れません"]))], &Vec::new()));
    }
    let t136_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_value = v_value.clone(); let v_right = v_right.clone(); let v_left = v_left.clone(); move || {
    cell_store(&v_value, py_bin_op("/", &cell_load(&v_right, "right"), &cell_load(&v_left, "left")));
} }));
    match t136_result {
        Ok(()) => {}
        Err(t137_exc) => {
            let t137_exc = match t137_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t138_matched = false;
            if !t138_matched && py_exc_matches(&t137_exc, &py_builtin("OverflowError")) {
                t138_matched = true;
                py_current_exc_push(t137_exc.clone());
                let t139_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                if let Err(payload) = t139_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t138_matched {
                py_raise_value(t137_exc);
            }
        }
    }
    if py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("float")], &Vec::new()), { let v_value = v_value.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_list_expansion.math"), "math"), "isfinite"), &vec![cell_load(&v_value, "value")], &Vec::new()))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
    }
    let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![cell_load(&v_value, "value")], &Vec::new());
} });
            if t134_code == 1 { break; }
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("sort_range"), v_str("rotate_range")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_start, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("開始位置")], &Vec::new()));
        cell_store(&v_end, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("終了位置")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_start, "start"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の開始位置は 0 以上で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_start, "start"), &cell_load(&v_end, "end")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の開始位置は終了位置以下で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_end, "end"), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の終了位置 ", &py_fstr_value(&cell_load(&v_end, "end"), 0, ""), " は範囲外です（要素は ", &py_fstr_value(&py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), 0, ""), " 個です）"]))], &Vec::new()));
        }
        cell_store(&v_segment, py_call(&py_builtin("list"), &vec![py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: cell_load(&v_end, "end"), step: v_none() })))], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("sort_range")))) {
            let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_require_orderable"), &vec![cell_load(&v_segment, "segment"), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new());
            let t140_iter = py_iterate(&cell_load(&v_segment, "segment"));
            loop {
                let Some(t142_item) = py_iter_next(&t140_iter) else { break; };
                cell_store(&v_item, t142_item);
                let t143_code = py_run_loop_body({ let v_item = v_item.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    if py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_item, "item"), py_builtin("float")], &Vec::new()), { let v_item = v_item.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_list_expansion.math"), "math"), "isfinite"), &vec![cell_load(&v_item, "item")], &Vec::new()))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは有限の数値だけか文字列だけのリストです"]))], &Vec::new()));
    }
} });
                if t143_code == 1 { break; }
            }
            let _ = py_call(&py_attr(&cell_load(&v_segment, "segment"), "sort"), &Vec::new(), &Vec::new());
        } else {
            cell_store(&v_shift, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(3)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("ずらす数")], &Vec::new()));
            if py_truthy(&cell_load(&v_segment, "segment")) {
                cell_store(&v_shift, py_aug_assign("%", &cell_load(&v_shift, "shift"), &py_call(&py_builtin("len"), &vec![cell_load(&v_segment, "segment")], &Vec::new())));
                cell_store(&v_segment, py_bin_op("+", &py_subscript(&cell_load(&v_segment, "segment"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_shift, "shift"), stop: v_none(), step: v_none() }))), &py_subscript(&cell_load(&v_segment, "segment"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_shift, "shift"), step: v_none() })))));
            }
        }
        signal_return(py_bin_op("+", &py_bin_op("+", &py_call(&py_builtin("list"), &vec![py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_start, "start"), step: v_none() })))], &Vec::new()), &cell_load(&v_segment, "segment")), &py_call(&py_builtin("list"), &vec![py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_end, "end"), stop: v_none(), step: v_none() })))], &Vec::new())));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_between")))) {
        let t144_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), py_subscript(&cell_load(&v_values, "values"), &v_int(2))]), 2);
        cell_store(&v_low, t144_unpack[0].clone());
        cell_store(&v_high, t144_unpack[1].clone());
        let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_require_orderable"), &vec![cell_load(&v_target, "target"), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new());
        cell_store(&v_numeric, py_or(&v_bool(!py_truthy(&cell_load(&v_target, "target"))), { let v_target = v_target.clone(); move || py_call(&py_builtin("all"), &vec![{ let v_target = v_target.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t145_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t145_pull = t145_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t146_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t146_item) = t146_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t146_item);
                return Some(py_call(&py_load_global(&g_get("_evaluator_list_expansion._is_number"), "_is_number"), &vec![cell_load(&v_item, "item")], &Vec::new()));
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
} }], &Vec::new()) }));
        if py_truthy(&py_and(&cell_load(&v_numeric, "numeric"), { let v_target = v_target.clone(); move || cell_load(&v_target, "target") })) {
            cell_store(&v_bounds_ok, py_call(&py_builtin("all"), &vec![{ let v_low = v_low.clone(); let v_high = v_high.clone(); {
    let v_bound = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&v_tuple(vec![cell_load(&v_low, "low"), cell_load(&v_high, "high")])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t147_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_bound = v_bound.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t147_pull = t147_pull.clone(); let v_low = v_low.clone(); let v_high = v_high.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t148_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t148_item) = t148_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_bound, t148_item);
                return Some(py_and(&py_call(&py_load_global(&g_get("_evaluator_list_expansion._is_number"), "_is_number"), &vec![cell_load(&v_bound, "bound")], &Vec::new()), { let v_bound = v_bound.clone(); move || v_bool(!py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_bound, "bound"), py_builtin("float")], &Vec::new()), { let v_bound = v_bound.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_list_expansion.math"), "math"), "isfinite"), &vec![cell_load(&v_bound, "bound")], &Vec::new()))) }))) }));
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
        } else {
            if py_truthy(&cell_load(&v_target, "target")) {
                cell_store(&v_bounds_ok, py_call(&py_builtin("all"), &vec![{ let v_low = v_low.clone(); let v_high = v_high.clone(); {
    let v_bound = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&v_tuple(vec![cell_load(&v_low, "low"), cell_load(&v_high, "high")])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t149_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_bound = v_bound.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t149_pull = t149_pull.clone(); let v_low = v_low.clone(); let v_high = v_high.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t150_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t150_item) = t150_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_bound, t150_item);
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
            } else {
                cell_store(&v_bounds_ok, py_or(&py_call(&py_builtin("all"), &vec![{ let v_low = v_low.clone(); let v_high = v_high.clone(); {
    let v_bound = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&v_tuple(vec![cell_load(&v_low, "low"), cell_load(&v_high, "high")])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t153_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_bound = v_bound.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t153_pull = t153_pull.clone(); let v_low = v_low.clone(); let v_high = v_high.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t154_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t154_item) = t154_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_bound, t154_item);
                return Some(py_and(&py_call(&py_load_global(&g_get("_evaluator_list_expansion._is_number"), "_is_number"), &vec![cell_load(&v_bound, "bound")], &Vec::new()), { let v_bound = v_bound.clone(); move || v_bool(!py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_bound, "bound"), py_builtin("float")], &Vec::new()), { let v_bound = v_bound.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_list_expansion.math"), "math"), "isfinite"), &vec![cell_load(&v_bound, "bound")], &Vec::new()))) }))) }));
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
} }], &Vec::new()), { let v_low = v_low.clone(); let v_high = v_high.clone(); move || py_call(&py_builtin("all"), &vec![{ let v_low = v_low.clone(); let v_high = v_high.clone(); {
    let v_bound = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&v_tuple(vec![cell_load(&v_low, "low"), cell_load(&v_high, "high")])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t151_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_bound = v_bound.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t151_pull = t151_pull.clone(); let v_low = v_low.clone(); let v_high = v_high.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t152_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t152_item) = t152_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_bound, t152_item);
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
} }], &Vec::new()) }));
            }
        }
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_bounds_ok, "bounds_ok")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": count_between の下限と上限は要素と同じ種類で書いてください"]))], &Vec::new()));
        }
        let t155_iter = py_iterate(&cell_load(&v_target, "target"));
        loop {
            let Some(t157_item) = py_iter_next(&t155_iter) else { break; };
            cell_store(&v_item, t157_item);
            let t158_code = py_run_loop_body({ let v_item = v_item.clone(); let v_line = v_line.clone(); move || {
    if py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_item, "item"), py_builtin("float")], &Vec::new()), { let v_item = v_item.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_list_expansion.math"), "math"), "isfinite"), &vec![cell_load(&v_item, "item")], &Vec::new()))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": count_between できるのは有限の数値だけか文字列だけのリストです"]))], &Vec::new()));
    }
} });
            if t158_code == 1 { break; }
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_low, "low"), &cell_load(&v_high, "high")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": count_between の下限は上限以下で書いてください"]))], &Vec::new()));
        }
        signal_return(py_call(&py_builtin("sum"), &vec![{ let v_target = v_target.clone(); let v_low = v_low.clone(); let v_high = v_high.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t159_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t159_pull = t159_pull.clone(); let v_target = v_target.clone(); let v_low = v_low.clone(); let v_high = v_high.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t160_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t160_item) = t160_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t160_item);
                if !(py_truthy(&{
    let t161_cmp = cell_load(&v_low, "low");
    let mut t162_cmp_result = true;
    let t163_cmp = if t162_cmp_result { cell_load(&v_item, "item") } else { v_none() };
    if t162_cmp_result && !py_compare_op("<=", &t161_cmp, &t163_cmp) { t162_cmp_result = false; }
    let t164_cmp = if t162_cmp_result { cell_load(&v_high, "high") } else { v_none() };
    if t162_cmp_result && !py_compare_op("<=", &t163_cmp, &t164_cmp) { t162_cmp_result = false; }
    v_bool(t162_cmp_result)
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
} }], &Vec::new()));
    }
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_require_orderable"), &vec![cell_load(&v_target, "target"), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new());
    let t165_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t167_item) = py_iter_next(&t165_iter) else { break; };
        cell_store(&v_item, t167_item);
        let t168_code = py_run_loop_body({ let v_item = v_item.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    if py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_item, "item"), py_builtin("float")], &Vec::new()), { let v_item = v_item.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_list_expansion.math"), "math"), "isfinite"), &vec![cell_load(&v_item, "item")], &Vec::new()))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは有限の数値だけか文字列だけのリストです"]))], &Vec::new()));
    }
} });
        if t168_code == 1 { break; }
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("local_maxima"), v_str("local_minima")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_result, v_list(vec![]));
        let t169_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(1), py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &v_int(1))], &Vec::new()));
        loop {
            let Some(t171_item) = py_iter_next(&t169_iter) else { break; };
            cell_store(&v_index, t171_item);
            let t172_code = py_run_loop_body({ let v_left = v_left.clone(); let v_item = v_item.clone(); let v_right = v_right.clone(); let v_target = v_target.clone(); let v_index = v_index.clone(); let v_name = v_name.clone(); let v_result = v_result.clone(); move || {
    let t173_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_target, "target"), &py_bin_op("-", &cell_load(&v_index, "index"), &v_int(1))), py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_index, "index")), py_subscript(&cell_load(&v_target, "target"), &py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1)))]), 3);
    cell_store(&v_left, t173_unpack[0].clone());
    cell_store(&v_item, t173_unpack[1].clone());
    cell_store(&v_right, t173_unpack[2].clone());
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("local_maxima")))) {
        if py_truthy(&py_and(&v_bool(py_compare_op("<", &cell_load(&v_left, "left"), &cell_load(&v_item, "item"))), { let v_right = v_right.clone(); let v_item = v_item.clone(); move || v_bool(py_compare_op("<", &cell_load(&v_right, "right"), &cell_load(&v_item, "item"))) })) {
            let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![cell_load(&v_item, "item")], &Vec::new());
        }
    } else {
        if py_truthy(&py_and(&v_bool(py_compare_op(">", &cell_load(&v_left, "left"), &cell_load(&v_item, "item"))), { let v_right = v_right.clone(); let v_item = v_item.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_right, "right"), &cell_load(&v_item, "item"))) })) {
            let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![cell_load(&v_item, "item")], &Vec::new());
        }
    }
} });
            if t172_code == 1 { break; }
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_target, "target")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 空のリストには ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できる要素がありません"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("remove_min_element")))) {
        cell_store(&v_index, py_call(&py_builtin("min"), &vec![py_call(&py_builtin("range"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())], &Vec::new())], &py_kwargs(vec![(Some("key"), { let v_target = v_target.clone(); py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t174_bound = py_bind("<lambda>", &["i"], vec![], &[], vec![], args, kwargs);
let v_i = cell(t174_bound[0].clone());
py_run_func({ let v_i = v_i.clone(); let v_target = v_target.clone(); move || {
    signal_return(py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_i, "i")));
} })
}) })])));
    } else {
        cell_store(&v_index, py_call(&py_builtin("max"), &vec![py_call(&py_builtin("range"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())], &Vec::new())], &py_kwargs(vec![(Some("key"), { let v_target = v_target.clone(); py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t175_bound = py_bind("<lambda>", &["i"], vec![], &[], vec![], args, kwargs);
let v_i = cell(t175_bound[0].clone());
py_run_func({ let v_i = v_i.clone(); let v_target = v_target.clone(); move || {
    signal_return(py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_i, "i")));
} })
}) })])));
    }
    signal_return(py_bin_op("+", &py_call(&py_builtin("list"), &vec![py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_index, "index"), step: v_none() })))], &Vec::new()), &py_call(&py_builtin("list"), &vec![py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1)), stop: v_none(), step: v_none() })))], &Vec::new())));
} })
})), ("_list_expansion12_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t176_bound = py_bind("_list_expansion12_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t176_bound[0].clone());
let v_values = cell(t176_bound[1].clone());
let v_line = cell(t176_bound[2].clone());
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
py_run_func({ let v_base = v_base.clone(); let v_bounds = v_bounds.clone(); let v_bounds_ok = v_bounds_ok.clone(); let v_count = v_count.clone(); let v_end = v_end.clone(); let v_extra = v_extra.clone(); let v_high = v_high.clone(); let v_index = v_index.clone(); let v_item = v_item.clone(); let v_label = v_label.clone(); let v_left = v_left.clone(); let v_line = v_line.clone(); let v_low = v_low.clone(); let v_name = v_name.clone(); let v_ordered = v_ordered.clone(); let v_ranked = v_ranked.clone(); let v_removed = v_removed.clone(); let v_result = v_result.clone(); let v_right = v_right.clone(); let v_segment = v_segment.clone(); let v_self = v_self.clone(); let v_sizes = v_sizes.clone(); let v_start = v_start.clone(); let v_starts = v_starts.clone(); let v_target = v_target.clone(); let v_value = v_value.clone(); let v_values = v_values.clone(); move || {
    cell_store(&v_target, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_list"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_third"), v_str("middle_third"), v_str("last_third")]), &cell_load(&v_name, "name")))) {
        let t177_unpack = py_unpack(&py_call(&py_builtin("divmod"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), v_int(3)], &Vec::new()), 2);
        cell_store(&v_base, t177_unpack[0].clone());
        cell_store(&v_extra, t177_unpack[1].clone());
        cell_store(&v_sizes, { let v_base = v_base.clone(); let v_extra = v_extra.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t178_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(3)], &Vec::new()));
    loop {
        let Some(t179_item) = py_iter_next(&t178_iter) else { break; };
        cell_store(&v_index, t179_item);
        items.push(py_bin_op("+", &cell_load(&v_base, "base"), &py_cond(py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_index, "index"), &cell_load(&v_extra, "extra")))), move || v_int(1), move || v_int(0))));
    }
    v_list(items)
} });
        cell_store(&v_starts, v_list(vec![v_int(0), py_subscript(&cell_load(&v_sizes, "sizes"), &v_int(0)), py_bin_op("+", &py_subscript(&cell_load(&v_sizes, "sizes"), &v_int(0)), &py_subscript(&cell_load(&v_sizes, "sizes"), &v_int(1)))]));
        cell_store(&v_index, py_call(&py_attr(&v_tuple(vec![v_str("first_third"), v_str("middle_third"), v_str("last_third")]), "index"), &vec![cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_start, py_subscript(&cell_load(&v_starts, "starts"), &cell_load(&v_index, "index")));
        signal_return(py_call(&py_builtin("list"), &vec![py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_start, "start"), &py_subscript(&cell_load(&v_sizes, "sizes"), &cell_load(&v_index, "index"))), step: v_none() })))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("adjacent_absolute_differences")))) {
        let t180_iter = py_iterate(&cell_load(&v_target, "target"));
        loop {
            let Some(t182_item) = py_iter_next(&t180_iter) else { break; };
            cell_store(&v_item, t182_item);
            let t183_code = py_run_loop_body({ let v_item = v_item.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_load_global(&g_get("_evaluator_list_expansion._is_number"), "_is_number"), &vec![cell_load(&v_item, "item")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは数値だけのリストです"]))], &Vec::new()));
    }
    if py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_item, "item"), py_builtin("float")], &Vec::new()), { let v_item = v_item.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_list_expansion.math"), "math"), "isfinite"), &vec![cell_load(&v_item, "item")], &Vec::new()))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは有限の数値だけのリストです"]))], &Vec::new()));
    }
} });
            if t183_code == 1 { break; }
        }
        cell_store(&v_result, v_list(vec![]));
        let t184_iter = py_iterate(&py_call(&py_builtin("zip"), &vec![cell_load(&v_target, "target"), py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() })))], &py_kwargs(vec![(Some("strict"), v_bool(false))])));
        loop {
            let Some(t186_item) = py_iter_next(&t184_iter) else { break; };
            let t187_unpack = py_unpack(&t186_item, 2);
            cell_store(&v_left, t187_unpack[0].clone());
            cell_store(&v_right, t187_unpack[1].clone());
            let t188_code = py_run_loop_body({ let v_value = v_value.clone(); let v_right = v_right.clone(); let v_left = v_left.clone(); let v_line = v_line.clone(); let v_result = v_result.clone(); move || {
    let t190_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_value = v_value.clone(); let v_right = v_right.clone(); let v_left = v_left.clone(); move || {
    cell_store(&v_value, py_call(&py_builtin("abs"), &vec![py_bin_op("-", &cell_load(&v_right, "right"), &cell_load(&v_left, "left"))], &Vec::new()));
} }));
    match t190_result {
        Ok(()) => {}
        Err(t191_exc) => {
            let t191_exc = match t191_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t192_matched = false;
            if !t192_matched && py_exc_matches(&t191_exc, &py_builtin("OverflowError")) {
                t192_matched = true;
                py_current_exc_push(t191_exc.clone());
                let t193_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                if let Err(payload) = t193_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t192_matched {
                py_raise_value(t191_exc);
            }
        }
    }
    if py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("float")], &Vec::new()), { let v_value = v_value.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_list_expansion.math"), "math"), "isfinite"), &vec![cell_load(&v_value, "value")], &Vec::new()))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
    }
    let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![cell_load(&v_value, "value")], &Vec::new());
} });
            if t188_code == 1 { break; }
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("reverse_sort_range")))) {
        cell_store(&v_start, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("開始位置")], &Vec::new()));
        cell_store(&v_end, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("終了位置")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_start, "start"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の開始位置は 0 以上で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_start, "start"), &cell_load(&v_end, "end")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の開始位置は終了位置以下で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_end, "end"), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の終了位置 ", &py_fstr_value(&cell_load(&v_end, "end"), 0, ""), " は範囲外です（要素は ", &py_fstr_value(&py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), 0, ""), " 個です）"]))], &Vec::new()));
        }
        cell_store(&v_segment, py_call(&py_builtin("list"), &vec![py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: cell_load(&v_end, "end"), step: v_none() })))], &Vec::new()));
        let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_require_orderable"), &vec![cell_load(&v_segment, "segment"), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new());
        let t194_iter = py_iterate(&cell_load(&v_segment, "segment"));
        loop {
            let Some(t196_item) = py_iter_next(&t194_iter) else { break; };
            cell_store(&v_item, t196_item);
            let t197_code = py_run_loop_body({ let v_item = v_item.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    if py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_item, "item"), py_builtin("float")], &Vec::new()), { let v_item = v_item.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_list_expansion.math"), "math"), "isfinite"), &vec![cell_load(&v_item, "item")], &Vec::new()))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは有限の数値だけか文字列だけのリストです"]))], &Vec::new()));
    }
} });
            if t197_code == 1 { break; }
        }
        let _ = py_call(&py_attr(&cell_load(&v_segment, "segment"), "sort"), &Vec::new(), &py_kwargs(vec![(Some("reverse"), v_bool(true))]));
        signal_return(py_bin_op("+", &py_bin_op("+", &py_call(&py_builtin("list"), &vec![py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_start, "start"), step: v_none() })))], &Vec::new()), &cell_load(&v_segment, "segment")), &py_call(&py_builtin("list"), &vec![py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_end, "end"), stop: v_none(), step: v_none() })))], &Vec::new())));
    }
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_require_orderable"), &vec![cell_load(&v_target, "target"), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new());
    let t198_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t200_item) = py_iter_next(&t198_iter) else { break; };
        cell_store(&v_item, t200_item);
        let t201_code = py_run_loop_body({ let v_item = v_item.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    if py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_item, "item"), py_builtin("float")], &Vec::new()), { let v_item = v_item.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_list_expansion.math"), "math"), "isfinite"), &vec![cell_load(&v_item, "item")], &Vec::new()))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは有限の数値だけか文字列だけのリストです"]))], &Vec::new()));
    }
} });
        if t201_code == 1 { break; }
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("drop_smallest"), v_str("drop_largest"), v_str("keep_smallest"), v_str("keep_largest")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_count, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("個数")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(0))), { let v_count = v_count.clone(); let v_target = v_target.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_count, "count"), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の個数は 0 から ", &py_fstr_value(&py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), 0, ""), " までで書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("keep_smallest"), v_str("keep_largest")]), &cell_load(&v_name, "name")))) {
            cell_store(&v_ordered, py_call(&py_builtin("sorted"), &vec![cell_load(&v_target, "target")], &py_kwargs(vec![(Some("reverse"), v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("keep_largest"))))])));
            signal_return(py_call(&py_builtin("list"), &vec![py_subscript(&cell_load(&v_ordered, "ordered"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_count, "count"), step: v_none() })))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("drop_smallest")))) {
            cell_store(&v_ranked, py_call(&py_builtin("sorted"), &vec![py_call(&py_builtin("range"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())], &Vec::new())], &py_kwargs(vec![(Some("key"), { let v_target = v_target.clone(); py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t202_bound = py_bind("<lambda>", &["index"], vec![], &[], vec![], args, kwargs);
let v_index = cell(t202_bound[0].clone());
py_run_func({ let v_index = v_index.clone(); let v_target = v_target.clone(); move || {
    signal_return(v_tuple(vec![py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_index, "index")), cell_load(&v_index, "index")]));
} })
}) })])));
        } else {
            cell_store(&v_ranked, py_call(&py_builtin("sorted"), &vec![py_call(&py_builtin("range"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())], &Vec::new())], &py_kwargs(vec![(Some("key"), { let v_target = v_target.clone(); py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t203_bound = py_bind("<lambda>", &["index"], vec![], &[], vec![], args, kwargs);
let v_index = cell(t203_bound[0].clone());
py_run_func({ let v_index = v_index.clone(); let v_target = v_target.clone(); move || {
    signal_return(v_tuple(vec![py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_index, "index")), py_unary("-", &cell_load(&v_index, "index"))]));
} })
}) }), (Some("reverse"), v_bool(true))])));
        }
        cell_store(&v_removed, py_call(&py_builtin("set"), &vec![py_subscript(&cell_load(&v_ranked, "ranked"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_count, "count"), step: v_none() })))], &Vec::new()));
        signal_return({ let v_target = v_target.clone(); let v_removed = v_removed.clone(); {
    let v_index = cell(v_unbound());
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t204_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_target, "target")], &Vec::new()));
    loop {
        let Some(t205_item) = py_iter_next(&t204_iter) else { break; };
        let t206_unpack = py_unpack(&t205_item, 2);
        cell_store(&v_index, t206_unpack[0].clone());
        cell_store(&v_item, t206_unpack[1].clone());
        if py_truthy(&v_bool((!py_contains(&cell_load(&v_removed, "removed"), &cell_load(&v_index, "index"))))) {
            items.push(cell_load(&v_item, "item"));
        }
    }
    v_list(items)
} });
    }
    cell_store(&v_bounds, py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))));
    if py_truthy(&py_and(&cell_load(&v_target, "target"), { let v_target = v_target.clone(); move || py_call(&py_builtin("all"), &vec![{ let v_target = v_target.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t207_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t207_pull = t207_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t208_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t208_item) = t208_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t208_item);
                return Some(py_call(&py_load_global(&g_get("_evaluator_list_expansion._is_number"), "_is_number"), &vec![cell_load(&v_item, "item")], &Vec::new()));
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
        cell_store(&v_bounds_ok, py_call(&py_builtin("all"), &vec![{ let v_bounds = v_bounds.clone(); {
    let v_bound = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_bounds, "bounds")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t209_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_bound = v_bound.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t209_pull = t209_pull.clone(); let v_bounds = v_bounds.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t210_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t210_item) = t210_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_bound, t210_item);
                return Some(py_and(&py_call(&py_load_global(&g_get("_evaluator_list_expansion._is_number"), "_is_number"), &vec![cell_load(&v_bound, "bound")], &Vec::new()), { let v_bound = v_bound.clone(); move || v_bool(!py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_bound, "bound"), py_builtin("float")], &Vec::new()), { let v_bound = v_bound.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_list_expansion.math"), "math"), "isfinite"), &vec![cell_load(&v_bound, "bound")], &Vec::new()))) }))) }));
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
    } else {
        if py_truthy(&cell_load(&v_target, "target")) {
            cell_store(&v_bounds_ok, py_call(&py_builtin("all"), &vec![{ let v_bounds = v_bounds.clone(); {
    let v_bound = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_bounds, "bounds")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t211_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_bound = v_bound.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t211_pull = t211_pull.clone(); let v_bounds = v_bounds.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t212_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t212_item) = t212_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_bound, t212_item);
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
        } else {
            cell_store(&v_bounds_ok, py_or(&py_call(&py_builtin("all"), &vec![{ let v_bounds = v_bounds.clone(); {
    let v_bound = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_bounds, "bounds")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t215_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_bound = v_bound.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t215_pull = t215_pull.clone(); let v_bounds = v_bounds.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t216_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t216_item) = t216_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_bound, t216_item);
                return Some(py_and(&py_call(&py_load_global(&g_get("_evaluator_list_expansion._is_number"), "_is_number"), &vec![cell_load(&v_bound, "bound")], &Vec::new()), { let v_bound = v_bound.clone(); move || v_bool(!py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_bound, "bound"), py_builtin("float")], &Vec::new()), { let v_bound = v_bound.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_list_expansion.math"), "math"), "isfinite"), &vec![cell_load(&v_bound, "bound")], &Vec::new()))) }))) }));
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
} }], &Vec::new()), { let v_bounds = v_bounds.clone(); move || py_call(&py_builtin("all"), &vec![{ let v_bounds = v_bounds.clone(); {
    let v_bound = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_bounds, "bounds")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t213_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_bound = v_bound.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t213_pull = t213_pull.clone(); let v_bounds = v_bounds.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t214_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t214_item) = t214_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_bound, t214_item);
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
} }], &Vec::new()) }));
        }
    }
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_bounds_ok, "bounds_ok")))) {
        cell_store(&v_label, py_cond(py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("count_above_value"), v_str("count_below_value")]), &cell_load(&v_name, "name")))), move || v_str("境界"), move || v_str("下限と上限")));
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の", &py_fstr_value(&cell_load(&v_label, "label"), 0, ""), "は要素と同じ種類で書いてください"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_above_value")))) {
        signal_return(py_call(&py_builtin("sum"), &vec![{ let v_target = v_target.clone(); let v_bounds = v_bounds.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t217_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t217_pull = t217_pull.clone(); let v_target = v_target.clone(); let v_bounds = v_bounds.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t218_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t218_item) = t218_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t218_item);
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
} }], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_below_value")))) {
        signal_return(py_call(&py_builtin("sum"), &vec![{ let v_target = v_target.clone(); let v_bounds = v_bounds.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t219_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t219_pull = t219_pull.clone(); let v_target = v_target.clone(); let v_bounds = v_bounds.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t220_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t220_item) = t220_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t220_item);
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
} }], &Vec::new()));
    }
    let t221_unpack = py_unpack(&cell_load(&v_bounds, "bounds"), 2);
    cell_store(&v_low, t221_unpack[0].clone());
    cell_store(&v_high, t221_unpack[1].clone());
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_low, "low"), &cell_load(&v_high, "high")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の下限は上限以下で書いてください"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("indices_between")))) {
        signal_return({ let v_target = v_target.clone(); let v_low = v_low.clone(); let v_high = v_high.clone(); {
    let v_index = cell(v_unbound());
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t222_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_target, "target")], &Vec::new()));
    loop {
        let Some(t223_item) = py_iter_next(&t222_iter) else { break; };
        let t224_unpack = py_unpack(&t223_item, 2);
        cell_store(&v_index, t224_unpack[0].clone());
        cell_store(&v_item, t224_unpack[1].clone());
        if py_truthy(&{
    let t225_cmp = cell_load(&v_low, "low");
    let mut t226_cmp_result = true;
    let t227_cmp = if t226_cmp_result { cell_load(&v_item, "item") } else { v_none() };
    if t226_cmp_result && !py_compare_op("<=", &t225_cmp, &t227_cmp) { t226_cmp_result = false; }
    let t228_cmp = if t226_cmp_result { cell_load(&v_high, "high") } else { v_none() };
    if t226_cmp_result && !py_compare_op("<=", &t227_cmp, &t228_cmp) { t226_cmp_result = false; }
    v_bool(t226_cmp_result)
}) {
            items.push(cell_load(&v_index, "index"));
        }
    }
    v_list(items)
} });
    }
    signal_return({ let v_target = v_target.clone(); let v_low = v_low.clone(); let v_high = v_high.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t229_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t230_item) = py_iter_next(&t229_iter) else { break; };
        cell_store(&v_item, t230_item);
        if py_truthy(&{
    let t231_cmp = cell_load(&v_low, "low");
    let mut t232_cmp_result = true;
    let t233_cmp = if t232_cmp_result { cell_load(&v_item, "item") } else { v_none() };
    if t232_cmp_result && !py_compare_op("<=", &t231_cmp, &t233_cmp) { t232_cmp_result = false; }
    let t234_cmp = if t232_cmp_result { cell_load(&v_high, "high") } else { v_none() };
    if t232_cmp_result && !py_compare_op("<=", &t233_cmp, &t234_cmp) { t232_cmp_result = false; }
    v_bool(t232_cmp_result)
}) {
            items.push(cell_load(&v_item, "item"));
        }
    }
    v_list(items)
} });
} })
})), ("_list_expansion13_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t235_bound = py_bind("_list_expansion13_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t235_bound[0].clone());
let v_values = cell(t235_bound[1].clone());
let v_line = cell(t235_bound[2].clone());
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
py_run_func({ let v_base = v_base.clone(); let v_bound = v_bound.clone(); let v_bound_ok = v_bound_ok.clone(); let v_extra = v_extra.clone(); let v_index = v_index.clone(); let v_item = v_item.clone(); let v_left = v_left.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_pick = v_pick.clone(); let v_result = v_result.clone(); let v_right = v_right.clone(); let v_self = v_self.clone(); let v_size = v_size.clone(); let v_sizes = v_sizes.clone(); let v_start = v_start.clone(); let v_starts = v_starts.clone(); let v_target = v_target.clone(); let v_value = v_value.clone(); let v_values = v_values.clone(); move || {
    cell_store(&v_target, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_list"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("first_quarter"), v_str("second_quarter"), v_str("third_quarter"), v_str("fourth_quarter")]), &cell_load(&v_name, "name")))) {
        let t236_unpack = py_unpack(&py_call(&py_builtin("divmod"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), v_int(4)], &Vec::new()), 2);
        cell_store(&v_base, t236_unpack[0].clone());
        cell_store(&v_extra, t236_unpack[1].clone());
        cell_store(&v_sizes, { let v_base = v_base.clone(); let v_extra = v_extra.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t237_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(4)], &Vec::new()));
    loop {
        let Some(t238_item) = py_iter_next(&t237_iter) else { break; };
        cell_store(&v_index, t238_item);
        items.push(py_bin_op("+", &cell_load(&v_base, "base"), &py_cond(py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_index, "index"), &cell_load(&v_extra, "extra")))), move || v_int(1), move || v_int(0))));
    }
    v_list(items)
} });
        cell_store(&v_starts, v_list(vec![v_int(0)]));
        let t239_iter = py_iterate(&py_subscript(&cell_load(&v_sizes, "sizes"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: py_unary("-", &v_int(1)), step: v_none() }))));
        loop {
            let Some(t241_item) = py_iter_next(&t239_iter) else { break; };
            cell_store(&v_size, t241_item);
            let t242_code = py_run_loop_body({ let v_starts = v_starts.clone(); let v_size = v_size.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_starts, "starts"), "append"), &vec![py_bin_op("+", &py_subscript(&cell_load(&v_starts, "starts"), &py_unary("-", &v_int(1))), &cell_load(&v_size, "size"))], &Vec::new());
} });
            if t242_code == 1 { break; }
        }
        cell_store(&v_index, py_call(&py_attr(&v_tuple(vec![v_str("first_quarter"), v_str("second_quarter"), v_str("third_quarter"), v_str("fourth_quarter")]), "index"), &vec![cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_start, py_subscript(&cell_load(&v_starts, "starts"), &cell_load(&v_index, "index")));
        signal_return(py_call(&py_builtin("list"), &vec![py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_start, "start"), &py_subscript(&cell_load(&v_sizes, "sizes"), &cell_load(&v_index, "index"))), step: v_none() })))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("adjacent_averages")))) {
        let t243_iter = py_iterate(&cell_load(&v_target, "target"));
        loop {
            let Some(t245_item) = py_iter_next(&t243_iter) else { break; };
            cell_store(&v_item, t245_item);
            let t246_code = py_run_loop_body({ let v_item = v_item.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_load_global(&g_get("_evaluator_list_expansion._is_number"), "_is_number"), &vec![cell_load(&v_item, "item")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは数値だけのリストです"]))], &Vec::new()));
    }
    if py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_item, "item"), py_builtin("float")], &Vec::new()), { let v_item = v_item.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_list_expansion.math"), "math"), "isfinite"), &vec![cell_load(&v_item, "item")], &Vec::new()))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは有限の数値だけのリストです"]))], &Vec::new()));
    }
} });
            if t246_code == 1 { break; }
        }
        cell_store(&v_result, v_list(vec![]));
        let t247_iter = py_iterate(&py_call(&py_builtin("zip"), &vec![cell_load(&v_target, "target"), py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() })))], &py_kwargs(vec![(Some("strict"), v_bool(false))])));
        loop {
            let Some(t249_item) = py_iter_next(&t247_iter) else { break; };
            let t250_unpack = py_unpack(&t249_item, 2);
            cell_store(&v_left, t250_unpack[0].clone());
            cell_store(&v_right, t250_unpack[1].clone());
            let t251_code = py_run_loop_body({ let v_value = v_value.clone(); let v_self = v_self.clone(); let v_left = v_left.clone(); let v_right = v_right.clone(); let v_line = v_line.clone(); let v_result = v_result.clone(); move || {
    let t253_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_value = v_value.clone(); let v_self = v_self.clone(); let v_left = v_left.clone(); let v_right = v_right.clone(); move || {
    cell_store(&v_value, py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![v_list(vec![cell_load(&v_left, "left"), cell_load(&v_right, "right")])], &Vec::new()), &v_int(2)));
} }));
    match t253_result {
        Ok(()) => {}
        Err(t254_exc) => {
            let t254_exc = match t254_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t255_matched = false;
            if !t255_matched && py_exc_matches(&t254_exc, &py_builtin("OverflowError")) {
                t255_matched = true;
                py_current_exc_push(t254_exc.clone());
                let t256_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                if let Err(payload) = t256_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t255_matched {
                py_raise_value(t254_exc);
            }
        }
    }
    if py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("float")], &Vec::new()), { let v_value = v_value.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_list_expansion.math"), "math"), "isfinite"), &vec![cell_load(&v_value, "value")], &Vec::new()))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
    }
    let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![cell_load(&v_value, "value")], &Vec::new());
} });
            if t251_code == 1 { break; }
        }
        signal_return(cell_load(&v_result, "result"));
    }
    let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_require_orderable"), &vec![cell_load(&v_target, "target"), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new());
    let t257_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t259_item) = py_iter_next(&t257_iter) else { break; };
        cell_store(&v_item, t259_item);
        let t260_code = py_run_loop_body({ let v_item = v_item.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    if py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_item, "item"), py_builtin("float")], &Vec::new()), { let v_item = v_item.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_list_expansion.math"), "math"), "isfinite"), &vec![cell_load(&v_item, "item")], &Vec::new()))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは有限の数値だけか文字列だけのリストです"]))], &Vec::new()));
    }
} });
        if t260_code == 1 { break; }
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("adjacent_maxima"), v_str("adjacent_minima")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_pick, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("adjacent_maxima")))), move || py_builtin("max"), move || py_builtin("min")));
        signal_return({ let v_target = v_target.clone(); let v_pick = v_pick.clone(); {
    let v_left = cell(v_unbound());
    let v_right = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t261_iter = py_iterate(&py_call(&py_builtin("zip"), &vec![cell_load(&v_target, "target"), py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() })))], &py_kwargs(vec![(Some("strict"), v_bool(false))])));
    loop {
        let Some(t262_item) = py_iter_next(&t261_iter) else { break; };
        let t263_unpack = py_unpack(&t262_item, 2);
        cell_store(&v_left, t263_unpack[0].clone());
        cell_store(&v_right, t263_unpack[1].clone());
        items.push(py_call(&cell_load(&v_pick, "pick"), &vec![cell_load(&v_left, "left"), cell_load(&v_right, "right")], &Vec::new()));
    }
    v_list(items)
} });
    }
    cell_store(&v_bound, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
    if py_truthy(&py_and(&cell_load(&v_target, "target"), { let v_target = v_target.clone(); move || py_call(&py_builtin("all"), &vec![{ let v_target = v_target.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t264_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t264_pull = t264_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t265_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t265_item) = t265_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t265_item);
                return Some(py_call(&py_load_global(&g_get("_evaluator_list_expansion._is_number"), "_is_number"), &vec![cell_load(&v_item, "item")], &Vec::new()));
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
        cell_store(&v_bound_ok, py_and(&py_call(&py_load_global(&g_get("_evaluator_list_expansion._is_number"), "_is_number"), &vec![cell_load(&v_bound, "bound")], &Vec::new()), { let v_bound = v_bound.clone(); move || v_bool(!py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_bound, "bound"), py_builtin("float")], &Vec::new()), { let v_bound = v_bound.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_list_expansion.math"), "math"), "isfinite"), &vec![cell_load(&v_bound, "bound")], &Vec::new()))) }))) }));
    } else {
        if py_truthy(&cell_load(&v_target, "target")) {
            cell_store(&v_bound_ok, py_call(&py_builtin("isinstance"), &vec![cell_load(&v_bound, "bound"), py_builtin("str")], &Vec::new()));
        } else {
            cell_store(&v_bound_ok, py_or(&py_and(&py_call(&py_load_global(&g_get("_evaluator_list_expansion._is_number"), "_is_number"), &vec![cell_load(&v_bound, "bound")], &Vec::new()), { let v_bound = v_bound.clone(); move || v_bool(!py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_bound, "bound"), py_builtin("float")], &Vec::new()), { let v_bound = v_bound.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_list_expansion.math"), "math"), "isfinite"), &vec![cell_load(&v_bound, "bound")], &Vec::new()))) }))) }), { let v_bound = v_bound.clone(); move || py_call(&py_builtin("isinstance"), &vec![cell_load(&v_bound, "bound"), py_builtin("str")], &Vec::new()) }));
        }
    }
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_bound_ok, "bound_ok")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の境界は要素と同じ種類で書いてください"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_at_least_value")))) {
        signal_return(py_call(&py_builtin("sum"), &vec![{ let v_target = v_target.clone(); let v_bound = v_bound.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t266_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t266_pull = t266_pull.clone(); let v_target = v_target.clone(); let v_bound = v_bound.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t267_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t267_item) = t267_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t267_item);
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
} }], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("count_at_most_value")))) {
        signal_return(py_call(&py_builtin("sum"), &vec![{ let v_target = v_target.clone(); let v_bound = v_bound.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t268_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t268_pull = t268_pull.clone(); let v_target = v_target.clone(); let v_bound = v_bound.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t269_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t269_item) = t269_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t269_item);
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
} }], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("indices_above")))) {
        signal_return({ let v_target = v_target.clone(); let v_bound = v_bound.clone(); {
    let v_index = cell(v_unbound());
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t270_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_target, "target")], &Vec::new()));
    loop {
        let Some(t271_item) = py_iter_next(&t270_iter) else { break; };
        let t272_unpack = py_unpack(&t271_item, 2);
        cell_store(&v_index, t272_unpack[0].clone());
        cell_store(&v_item, t272_unpack[1].clone());
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_item, "item"), &cell_load(&v_bound, "bound")))) {
            items.push(cell_load(&v_index, "index"));
        }
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("indices_below")))) {
        signal_return({ let v_target = v_target.clone(); let v_bound = v_bound.clone(); {
    let v_index = cell(v_unbound());
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t273_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_target, "target")], &Vec::new()));
    loop {
        let Some(t274_item) = py_iter_next(&t273_iter) else { break; };
        let t275_unpack = py_unpack(&t274_item, 2);
        cell_store(&v_index, t275_unpack[0].clone());
        cell_store(&v_item, t275_unpack[1].clone());
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_item, "item"), &cell_load(&v_bound, "bound")))) {
            items.push(cell_load(&v_index, "index"));
        }
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("elements_above")))) {
        signal_return({ let v_target = v_target.clone(); let v_bound = v_bound.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t276_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t277_item) = py_iter_next(&t276_iter) else { break; };
        cell_store(&v_item, t277_item);
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_item, "item"), &cell_load(&v_bound, "bound")))) {
            items.push(cell_load(&v_item, "item"));
        }
    }
    v_list(items)
} });
    }
    signal_return({ let v_target = v_target.clone(); let v_bound = v_bound.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t278_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t279_item) = py_iter_next(&t278_iter) else { break; };
        cell_store(&v_item, t279_item);
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_item, "item"), &cell_load(&v_bound, "bound")))) {
            items.push(cell_load(&v_item, "item"));
        }
    }
    v_list(items)
} });
} })
})), ("_require_orderable", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t280_bound = py_bind("_require_orderable", &["items", "line", "name"], vec![], &[], vec![], args, kwargs);
let v_items = cell(t280_bound[0].clone());
let v_line = cell(t280_bound[1].clone());
let v_name = cell(t280_bound[2].clone());
py_run_func({ let v_items = v_items.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_or(&py_call(&py_builtin("all"), &vec![{ let v_items = v_items.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_items, "items")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t283_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t283_pull = t283_pull.clone(); let v_items = v_items.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t284_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t284_item) = t284_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t284_item);
                return Some(py_call(&py_load_global(&g_get("_evaluator_list_expansion._is_number"), "_is_number"), &vec![cell_load(&v_item, "item")], &Vec::new()));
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
} }], &Vec::new()), { let v_items = v_items.clone(); move || py_call(&py_builtin("all"), &vec![{ let v_items = v_items.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_items, "items")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t281_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t281_pull = t281_pull.clone(); let v_items = v_items.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t282_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t282_item) = t282_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t282_item);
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
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは数値だけか文字列だけのリストです"]))], &Vec::new()));
    }
} })
})), ("_range_list_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t285_bound = py_bind("_range_list_builtin", &["values", "line"], vec![], &[], vec![], args, kwargs);
let v_values = cell(t285_bound[0].clone());
let v_line = cell(t285_bound[1].clone());
let v_self = cell(self_value.clone());
let v_count = cell(v_unbound());
let v_end = cell(v_unbound());
let v_start = cell(v_unbound());
let v_step = cell(v_unbound());
py_run_func({ let v_count = v_count.clone(); let v_end = v_end.clone(); let v_line = v_line.clone(); let v_self = v_self.clone(); let v_start = v_start.clone(); let v_step = v_step.clone(); let v_values = v_values.clone(); move || {
    cell_store(&v_start, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), v_str("range_list"), v_str("開始")], &Vec::new()));
    cell_store(&v_end, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), v_str("range_list"), v_str("終了")], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_values, "values")], &Vec::new()), &v_int(3)))) {
        cell_store(&v_step, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), v_str("range_list"), v_str("刻み")], &Vec::new()));
    } else {
        cell_store(&v_step, py_cond(py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_start, "start"), &cell_load(&v_end, "end")))), move || v_int(1), move || py_unary("-", &v_int(1))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_step, "step"), &v_int(0)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": range_list の刻みは 0 以外で書いてください"]))], &Vec::new()));
    }
    if py_truthy(&py_or(&py_and(&v_bool(py_compare_op("<", &cell_load(&v_start, "start"), &cell_load(&v_end, "end"))), { let v_step = v_step.clone(); move || v_bool(py_compare_op("<", &cell_load(&v_step, "step"), &v_int(0))) }), { let v_start = v_start.clone(); let v_end = v_end.clone(); let v_step = v_step.clone(); move || py_and(&v_bool(py_compare_op(">", &cell_load(&v_start, "start"), &cell_load(&v_end, "end"))), { let v_step = v_step.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_step, "step"), &v_int(0))) }) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": range_list の刻みの向きが開始と終了に合っていません"]))], &Vec::new()));
    }
    cell_store(&v_count, py_bin_op("+", &py_bin_op("//", &py_bin_op("-", &cell_load(&v_end, "end"), &cell_load(&v_start, "start")), &cell_load(&v_step, "step")), &v_int(1)));
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_count, "count"), &py_load_global(&g_get("_evaluator_list_expansion._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": range_list の結果は ", &py_fstr_value(&py_load_global(&g_get("_evaluator_list_expansion._LIST_RESULT_LIMIT"), "_LIST_RESULT_LIMIT"), 0, ""), " 個までです"]))], &Vec::new()));
    }
    signal_return({ let v_count = v_count.clone(); let v_start = v_start.clone(); let v_step = v_step.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t286_iter = py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_count, "count")], &Vec::new()));
    loop {
        let Some(t287_item) = py_iter_next(&t286_iter) else { break; };
        cell_store(&v_index, t287_item);
        items.push(py_bin_op("+", &cell_load(&v_start, "start"), &py_bin_op("*", &cell_load(&v_step, "step"), &cell_load(&v_index, "index"))));
    }
    v_list(items)
} });
} })
})), ("_list_position", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t288_bound = py_bind("_list_position", &["value", "length", "line", "name"], vec![], &["allow_end"], vec![v_bool(false)], args, kwargs);
let v_value = cell(t288_bound[0].clone());
let v_length = cell(t288_bound[1].clone());
let v_line = cell(t288_bound[2].clone());
let v_name = cell(t288_bound[3].clone());
let v_allow_end = cell(t288_bound[4].clone());
let v_self = cell(self_value.clone());
let v_limit = cell(v_unbound());
let v_position = cell(v_unbound());
py_run_func({ let v_allow_end = v_allow_end.clone(); let v_length = v_length.clone(); let v_limit = v_limit.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_position = v_position.clone(); let v_self = v_self.clone(); let v_value = v_value.clone(); move || {
    cell_store(&v_position, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![cell_load(&v_value, "value"), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("位置")], &Vec::new()));
    cell_store(&v_limit, py_cond(py_truthy(&cell_load(&v_allow_end, "allow_end")), { let v_length = v_length.clone(); move || cell_load(&v_length, "length") }, { let v_length = v_length.clone(); move || py_bin_op("-", &cell_load(&v_length, "length"), &v_int(1)) }));
    if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_position, "position"), &v_int(0))), { let v_position = v_position.clone(); let v_limit = v_limit.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_position, "position"), &cell_load(&v_limit, "limit"))) })) {
        if py_truthy(&py_and(&v_bool(py_eq(&cell_load(&v_length, "length"), &v_int(0))), { let v_allow_end = v_allow_end.clone(); move || v_bool(!py_truthy(&cell_load(&v_allow_end, "allow_end"))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 空のリストには ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できる位置がありません"]))], &Vec::new()));
        }
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_list_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の位置 ", &py_fstr_value(&cell_load(&v_position, "position"), 0, ""), " は範囲外です（要素は ", &py_fstr_value(&cell_load(&v_length, "length"), 0, ""), " 個です）"]))], &Vec::new()));
    }
    signal_return(cell_load(&v_position, "position"));
} })
}))], t1_class_vars.clone());
    g_set("_evaluator_list_expansion._ListExpansionMixin", t289_class);
}
