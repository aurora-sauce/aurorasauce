// 📌 生成コード: src/asl/_evaluator_statistics_calc.py から gen.py で変換（手編集しない）
#![allow(unused_variables, unused_mut, dead_code)]
use crate::*;

pub fn asl_init__evaluator_statistics_calc() {
    g_set("_evaluator_statistics_calc.math", py_module_of("math"));
    g_set("_evaluator_statistics_calc.AslRuntimeError", py_load_global(&g_get("_evaluator_common.AslRuntimeError"), "AslRuntimeError"));
    g_set("_evaluator_statistics_calc._is_number", py_load_global(&g_get("_evaluator_common._is_number"), "_is_number"));
    let t1_class_vars: std::rc::Rc<std::cell::RefCell<std::collections::HashMap<String, Value>>> = std::rc::Rc::new(std::cell::RefCell::new(std::collections::HashMap::new()));
    let t189_class = py_make_class("_StatisticsCalcMixin", vec![], vec![("_require_numeric_list", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t2_bound = py_bind("_require_numeric_list", &["value", "line", "name"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t2_bound[0].clone());
let v_line = cell(t2_bound[1].clone());
let v_name = cell(t2_bound[2].clone());
let v_self = cell(self_value.clone());
let v_item = cell(v_unbound());
let v_target = cell(v_unbound());
py_run_func({ let v_item = v_item.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_value = v_value.clone(); move || {
    cell_store(&v_target, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_list"), &vec![cell_load(&v_value, "value"), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_target, "target")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 空のリストの", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), "は求められません"]))], &Vec::new()));
    }
    let t3_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t5_item) = py_iter_next(&t3_iter) else { break; };
        cell_store(&v_item, t5_item);
        let t6_code = py_run_loop_body({ let v_item = v_item.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_load_global(&g_get("_evaluator_statistics_calc._is_number"), "_is_number"), &vec![cell_load(&v_item, "item")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは数値だけのリストです"]))], &Vec::new()));
    }
    if py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_item, "item"), py_builtin("float")], &Vec::new()), { let v_item = v_item.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics_calc.math"), "math"), "isfinite"), &vec![cell_load(&v_item, "item")], &Vec::new()))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは有限の数値だけのリストです"]))], &Vec::new()));
    }
} });
        if t6_code == 1 { break; }
    }
    signal_return(cell_load(&v_target, "target"));
} })
})), ("_sum_statistic", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t7_bound = py_bind("_sum_statistic", &["values"], vec![], &[], vec![], args, kwargs);
let v_values = cell(t7_bound[0].clone());
let v_items = cell(v_unbound());
let v_largest = cell(v_unbound());
py_run_func({ let v_items = v_items.clone(); let v_largest = v_largest.clone(); let v_values = v_values.clone(); move || {
    cell_store(&v_items, py_call(&py_builtin("list"), &vec![cell_load(&v_values, "values")], &Vec::new()));
    if py_truthy(&py_call(&py_builtin("all"), &vec![{ let v_items = v_items.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_items, "items")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t8_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t8_pull = t8_pull.clone(); let v_items = v_items.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t9_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t9_item) = t9_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t9_item);
                return Some(py_call(&py_builtin("isinstance"), &vec![cell_load(&v_item, "item"), py_builtin("int")], &Vec::new()));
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
        signal_return(py_call(&py_builtin("sum"), &vec![cell_load(&v_items, "items")], &Vec::new()));
    }
    if py_truthy(&py_call(&py_builtin("any"), &vec![{ let v_items = v_items.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_items, "items")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t10_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t10_pull = t10_pull.clone(); let v_items = v_items.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t11_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t11_item) = t11_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t11_item);
                return Some(py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_item, "item"), py_builtin("float")], &Vec::new()), { let v_item = v_item.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics_calc.math"), "math"), "isfinite"), &vec![cell_load(&v_item, "item")], &Vec::new()))) }));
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
        signal_return(py_call(&py_builtin("sum"), &vec![cell_load(&v_items, "items")], &Vec::new()));
    }
    let t13_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_items = v_items.clone(); move || {
    signal_return(py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics_calc.math"), "math"), "fsum"), &vec![cell_load(&v_items, "items")], &Vec::new()));
} }));
    match t13_result {
        Ok(()) => {}
        Err(t14_exc) => {
            let t14_exc = match t14_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t15_matched = false;
            if !t15_matched && py_exc_matches(&t14_exc, &py_builtin("OverflowError")) {
                t15_matched = true;
                py_current_exc_push(t14_exc.clone());
                let t18_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_items = v_items.clone(); let v_largest = v_largest.clone(); move || {
    if py_truthy(&py_call(&py_builtin("any"), &vec![{ let v_items = v_items.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_items, "items")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t16_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t16_pull = t16_pull.clone(); let v_items = v_items.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t17_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t17_item) = t17_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t17_item);
                return Some(py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_item, "item"), py_builtin("int")], &Vec::new()), { let v_item = v_item.clone(); move || v_bool(py_compare_op(">", &py_call(&py_attr(&cell_load(&v_item, "item"), "bit_length"), &Vec::new(), &Vec::new()), &v_int(1024))) }));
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
        py_reraise();
    }
    cell_store(&v_largest, py_call(&py_builtin("max"), &vec![cell_load(&v_items, "items")], &py_kwargs(vec![(Some("key"), py_builtin("abs"))])));
    signal_return(py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics_calc.math"), "math"), "copysign"), &vec![py_attr(&py_load_global(&g_get("_evaluator_statistics_calc.math"), "math"), "inf"), cell_load(&v_largest, "largest")], &Vec::new()));
} }));
                py_current_exc_pop();
                if let Err(payload) = t18_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t15_matched {
                py_raise_value(t14_exc);
            }
        }
    }
} })
})), ("_finite_statistic", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t19_bound = py_bind("_finite_statistic", &["value", "line"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t19_bound[0].clone());
let v_line = cell(t19_bound[1].clone());
py_run_func({ let v_line = v_line.clone(); let v_value = v_value.clone(); move || {
    if py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("float")], &Vec::new()), { let v_value = v_value.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics_calc.math"), "math"), "isfinite"), &vec![cell_load(&v_value, "value")], &Vec::new()))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
    }
    signal_return(cell_load(&v_value, "value"));
} })
})), ("_average_ranks", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t20_bound = py_bind("_average_ranks", &["target"], vec![], &[], vec![], args, kwargs);
let v_target = cell(t20_bound[0].clone());
let v_end = cell(v_unbound());
let v_item = cell(v_unbound());
let v_ordered = cell(v_unbound());
let v_position = cell(v_unbound());
let v_rank = cell(v_unbound());
let v_result = cell(v_unbound());
let v_start = cell(v_unbound());
py_run_func({ let v_end = v_end.clone(); let v_item = v_item.clone(); let v_ordered = v_ordered.clone(); let v_position = v_position.clone(); let v_rank = v_rank.clone(); let v_result = v_result.clone(); let v_start = v_start.clone(); let v_target = v_target.clone(); move || {
    cell_store(&v_ordered, py_call(&py_builtin("sorted"), &vec![cell_load(&v_target, "target")], &Vec::new()));
    cell_store(&v_result, py_bin_op("*", &v_list(vec![v_int(0)]), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())));
    cell_store(&v_start, v_int(0));
    while py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_start, "start"), &py_call(&py_builtin("len"), &vec![cell_load(&v_ordered, "ordered")], &Vec::new())))) {
        let t22_code = py_run_loop_body({ let v_end = v_end.clone(); let v_start = v_start.clone(); let v_ordered = v_ordered.clone(); let v_rank = v_rank.clone(); let v_position = v_position.clone(); let v_item = v_item.clone(); let v_target = v_target.clone(); let v_result = v_result.clone(); move || {
    cell_store(&v_end, cell_load(&v_start, "start"));
    while py_truthy(&py_and(&v_bool(py_compare_op("<", &py_bin_op("+", &cell_load(&v_end, "end"), &v_int(1)), &py_call(&py_builtin("len"), &vec![cell_load(&v_ordered, "ordered")], &Vec::new()))), { let v_ordered = v_ordered.clone(); let v_end = v_end.clone(); let v_start = v_start.clone(); move || v_bool(py_eq(&py_subscript(&cell_load(&v_ordered, "ordered"), &py_bin_op("+", &cell_load(&v_end, "end"), &v_int(1))), &py_subscript(&cell_load(&v_ordered, "ordered"), &cell_load(&v_start, "start")))) })) {
        let t24_code = py_run_loop_body({ let v_end = v_end.clone(); move || {
    cell_store(&v_end, py_aug_assign("+", &cell_load(&v_end, "end"), &v_int(1)));
} });
        if t24_code == 1 { break; }
    }
    cell_store(&v_rank, py_bin_op("/", &py_bin_op("+", &py_bin_op("+", &py_bin_op("+", &cell_load(&v_start, "start"), &v_int(1)), &cell_load(&v_end, "end")), &v_int(1)), &v_int(2)));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_rank, "rank"), &py_call(&py_builtin("int"), &vec![cell_load(&v_rank, "rank")], &Vec::new())))) {
        cell_store(&v_rank, py_call(&py_builtin("int"), &vec![cell_load(&v_rank, "rank")], &Vec::new()));
    }
    let t25_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_target, "target")], &Vec::new()));
    loop {
        let Some(t27_item) = py_iter_next(&t25_iter) else { break; };
        let t28_unpack = py_unpack(&t27_item, 2);
        cell_store(&v_position, t28_unpack[0].clone());
        cell_store(&v_item, t28_unpack[1].clone());
        let t29_code = py_run_loop_body({ let v_item = v_item.clone(); let v_ordered = v_ordered.clone(); let v_start = v_start.clone(); let v_result = v_result.clone(); let v_position = v_position.clone(); let v_rank = v_rank.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_item, "item"), &py_subscript(&cell_load(&v_ordered, "ordered"), &cell_load(&v_start, "start"))))) {
        py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_position, "position"), &cell_load(&v_rank, "rank"));
    }
} });
        if t29_code == 1 { break; }
    }
    cell_store(&v_start, py_bin_op("+", &cell_load(&v_end, "end"), &v_int(1)));
} });
        if t22_code == 1 { break; }
    }
    signal_return(cell_load(&v_result, "result"));
} })
})), ("_paired_statistics", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t30_bound = py_bind("_paired_statistics", &["name", "target", "other_value", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t30_bound[0].clone());
let v_target = cell(t30_bound[1].clone());
let v_other_value = cell(t30_bound[2].clone());
let v_line = cell(t30_bound[3].clone());
let v_self = cell(self_value.clone());
let v_divisor = cell(v_unbound());
let v_mean = cell(v_unbound());
let v_other = cell(v_unbound());
let v_other_mean = cell(v_unbound());
let v_paired = cell(v_unbound());
let v_result = cell(v_unbound());
let v_spread = cell(v_unbound());
py_run_func({ let v_divisor = v_divisor.clone(); let v_line = v_line.clone(); let v_mean = v_mean.clone(); let v_name = v_name.clone(); let v_other = v_other.clone(); let v_other_mean = v_other_mean.clone(); let v_other_value = v_other_value.clone(); let v_paired = v_paired.clone(); let v_result = v_result.clone(); let v_self = v_self.clone(); let v_spread = v_spread.clone(); let v_target = v_target.clone(); move || {
    cell_store(&v_other, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_numeric_list"), &vec![cell_load(&v_other_value, "other_value"), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("mann_whitney_u"), v_str("cliffs_delta"), v_str("common_language_effect_size")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_group_rank_statistics"), &vec![cell_load(&v_name, "name"), cell_load(&v_target, "target"), cell_load(&v_other, "other"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pooled_standard_deviation"), v_str("cohens_d"), v_str("hedges_g")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &v_int(2))), { let v_other = v_other.clone(); move || v_bool(py_compare_op("<", &py_call(&py_builtin("len"), &vec![cell_load(&v_other, "other")], &Vec::new()), &v_int(2))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のリストにはどちらも 2 個以上の数値が必要です"]))], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_pooled_statistics"), &vec![cell_load(&v_name, "name"), cell_load(&v_target, "target"), cell_load(&v_other, "other"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("glass_delta")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_glass_delta"), &vec![cell_load(&v_target, "target"), cell_load(&v_other, "other"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("kolmogorov_smirnov_statistic"), v_str("wasserstein_distance")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_distribution_distance"), &vec![cell_load(&v_name, "name"), cell_load(&v_target, "target"), cell_load(&v_other, "other"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool((!py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_other, "other")], &Vec::new()))))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の 2 つのリストは同じ長さにしてください"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("dot_product"), v_str("euclidean_distance"), v_str("manhattan_distance"), v_str("cosine_similarity"), v_str("chebyshev_distance")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_vector_statistics"), &vec![cell_load(&v_name, "name"), cell_load(&v_target, "target"), cell_load(&v_other, "other"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&py_and(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("sample_covariance"))), { let v_target = v_target.clone(); move || v_bool(py_compare_op("<", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &v_int(2))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " には 2 個以上の数値が必要です"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("kendall_tau")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_kendall_tau"), &vec![cell_load(&v_target, "target"), cell_load(&v_other, "other"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("gamma_correlation")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_gamma_correlation"), &vec![cell_load(&v_target, "target"), cell_load(&v_other, "other"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("theil_sen_slope")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_theil_sen_slope"), &vec![cell_load(&v_target, "target"), cell_load(&v_other, "other"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("linear_slope"), v_str("linear_intercept"), v_str("r_squared"), v_str("spearman_correlation")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_regression_statistics"), &vec![cell_load(&v_name, "name"), cell_load(&v_target, "target"), cell_load(&v_other, "other"), cell_load(&v_line, "line")], &Vec::new()));
    }
    let t32_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_mean = v_mean.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_other_mean = v_other_mean.clone(); let v_other = v_other.clone(); let v_paired = v_paired.clone(); let v_name = v_name.clone(); let v_divisor = v_divisor.clone(); let v_line = v_line.clone(); let v_spread = v_spread.clone(); move || {
    cell_store(&v_mean, py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![cell_load(&v_target, "target")], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())));
    cell_store(&v_other_mean, py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![cell_load(&v_other, "other")], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_other, "other")], &Vec::new())));
    cell_store(&v_paired, py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_target = v_target.clone(); let v_other = v_other.clone(); let v_mean = v_mean.clone(); let v_other_mean = v_other_mean.clone(); {
    let v_item = cell(v_unbound());
    let v_pair = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("zip"), &vec![cell_load(&v_target, "target"), cell_load(&v_other, "other")], &py_kwargs(vec![(Some("strict"), v_bool(true))]))));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t34_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let v_pair = v_pair.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t34_pull = t34_pull.clone(); let v_target = v_target.clone(); let v_other = v_other.clone(); let v_mean = v_mean.clone(); let v_other_mean = v_other_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t35_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t35_item) = t35_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t36_unpack = py_unpack(&t35_item, 2);
                cell_store(&v_item, t36_unpack[0].clone());
                cell_store(&v_pair, t36_unpack[1].clone());
                return Some(py_bin_op("*", &py_bin_op("-", &cell_load(&v_item, "item"), &cell_load(&v_mean, "mean")), &py_bin_op("-", &cell_load(&v_pair, "pair"), &cell_load(&v_other_mean, "other_mean"))));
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
    if py_truthy(&v_bool((!py_eq(&cell_load(&v_name, "name"), &v_str("correlation"))))) {
        cell_store(&v_divisor, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("sample_covariance")))), { let v_target = v_target.clone(); move || py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &v_int(1)) }, { let v_target = v_target.clone(); move || py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()) }));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_bin_op("/", &cell_load(&v_paired, "paired"), &cell_load(&v_divisor, "divisor")), cell_load(&v_line, "line")], &Vec::new()));
    }
    cell_store(&v_spread, py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics_calc.math"), "math"), "sqrt"), &vec![py_bin_op("*", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_target = v_target.clone(); let v_mean = v_mean.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t37_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t37_pull = t37_pull.clone(); let v_target = v_target.clone(); let v_mean = v_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t38_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t38_item) = t38_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t38_item);
                return Some(py_bin_op("**", &py_bin_op("-", &cell_load(&v_item, "item"), &cell_load(&v_mean, "mean")), &v_int(2)));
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
} }], &Vec::new()), &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_other = v_other.clone(); let v_other_mean = v_other_mean.clone(); {
    let v_pair = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_other, "other")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t39_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_pair = v_pair.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t39_pull = t39_pull.clone(); let v_other = v_other.clone(); let v_other_mean = v_other_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t40_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t40_item) = t40_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_pair, t40_item);
                return Some(py_bin_op("**", &py_bin_op("-", &cell_load(&v_pair, "pair"), &cell_load(&v_other_mean, "other_mean")), &v_int(2)));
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
} }], &Vec::new()))], &Vec::new()));
} }));
    match t32_result {
        Ok(()) => {}
        Err(t33_exc) => {
            let t33_exc = match t33_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t41_matched = false;
            if !t41_matched && py_exc_matches(&t33_exc, &py_builtin("OverflowError")) {
                t41_matched = true;
                py_current_exc_push(t33_exc.clone());
                let t42_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                if let Err(payload) = t42_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t41_matched {
                py_raise_value(t33_exc);
            }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_spread, "spread"), &v_int(0)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 一定の値だけのリストを含むcorrelation は求められません"]))], &Vec::new()));
    }
    cell_store(&v_result, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_bin_op("/", &cell_load(&v_paired, "paired"), &cell_load(&v_spread, "spread")), cell_load(&v_line, "line")], &Vec::new()));
    signal_return(py_call(&py_builtin("max"), &vec![py_unary("-", &v_float(1.0)), py_call(&py_builtin("min"), &vec![v_float(1.0), cell_load(&v_result, "result")], &Vec::new())], &Vec::new()));
} })
})), ("_regression_statistics", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t43_bound = py_bind("_regression_statistics", &["name", "target", "other", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t43_bound[0].clone());
let v_target = cell(t43_bound[1].clone());
let v_other = cell(t43_bound[2].clone());
let v_line = cell(t43_bound[3].clone());
let v_self = cell(self_value.clone());
let v_mean = cell(v_unbound());
let v_other_mean = cell(v_unbound());
let v_paired = cell(v_unbound());
let v_ranked = cell(v_unbound());
let v_ranked_other = cell(v_unbound());
let v_result = cell(v_unbound());
let v_slope = cell(v_unbound());
let v_spread = cell(v_unbound());
let v_total = cell(v_unbound());
py_run_func({ let v_line = v_line.clone(); let v_mean = v_mean.clone(); let v_name = v_name.clone(); let v_other = v_other.clone(); let v_other_mean = v_other_mean.clone(); let v_paired = v_paired.clone(); let v_ranked = v_ranked.clone(); let v_ranked_other = v_ranked_other.clone(); let v_result = v_result.clone(); let v_self = v_self.clone(); let v_slope = v_slope.clone(); let v_spread = v_spread.clone(); let v_target = v_target.clone(); let v_total = v_total.clone(); move || {
    if py_truthy(&v_bool(py_compare_op("<", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &v_int(2)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " には 2 個以上の数値が必要です"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("spearman_correlation")))) {
        if py_truthy(&py_or(&py_call(&py_builtin("all"), &vec![{ let v_target = v_target.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t46_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t46_pull = t46_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t47_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t47_item) = t47_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t47_item);
                return Some(v_bool(py_eq(&cell_load(&v_item, "item"), &py_subscript(&cell_load(&v_target, "target"), &v_int(0)))));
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
} }], &Vec::new()), { let v_other = v_other.clone(); move || py_call(&py_builtin("all"), &vec![{ let v_other = v_other.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_other, "other")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t44_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t44_pull = t44_pull.clone(); let v_other = v_other.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t45_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t45_item) = t45_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t45_item);
                return Some(v_bool(py_eq(&cell_load(&v_item, "item"), &py_subscript(&cell_load(&v_other, "other"), &v_int(0)))));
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
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 一定の値だけのリストを含むspearman_correlation は求められません"]))], &Vec::new()));
        }
        cell_store(&v_ranked, py_call(&py_attr(&cell_load(&v_self, "self"), "_average_ranks"), &vec![cell_load(&v_target, "target")], &Vec::new()));
        cell_store(&v_ranked_other, py_call(&py_attr(&cell_load(&v_self, "self"), "_average_ranks"), &vec![cell_load(&v_other, "other")], &Vec::new()));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_paired_statistics"), &vec![v_str("correlation"), cell_load(&v_ranked, "ranked"), cell_load(&v_ranked_other, "ranked_other"), cell_load(&v_line, "line")], &Vec::new()));
    }
    let t49_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_mean = v_mean.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_other_mean = v_other_mean.clone(); let v_other = v_other.clone(); let v_spread = v_spread.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_paired = v_paired.clone(); let v_slope = v_slope.clone(); let v_total = v_total.clone(); let v_result = v_result.clone(); move || {
    cell_store(&v_mean, py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![cell_load(&v_target, "target")], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())));
    cell_store(&v_other_mean, py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![cell_load(&v_other, "other")], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_other, "other")], &Vec::new())));
    cell_store(&v_spread, py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_target = v_target.clone(); let v_mean = v_mean.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t51_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t51_pull = t51_pull.clone(); let v_target = v_target.clone(); let v_mean = v_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t52_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t52_item) = t52_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t52_item);
                return Some(py_bin_op("**", &py_bin_op("-", &cell_load(&v_item, "item"), &cell_load(&v_mean, "mean")), &v_int(2)));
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
    if py_truthy(&v_bool(py_eq(&cell_load(&v_spread, "spread"), &v_int(0)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 一定の値だけのリストを横軸にした", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), "は求められません"]))], &Vec::new()));
    }
    cell_store(&v_paired, py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_target = v_target.clone(); let v_other = v_other.clone(); let v_mean = v_mean.clone(); let v_other_mean = v_other_mean.clone(); {
    let v_item = cell(v_unbound());
    let v_pair = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("zip"), &vec![cell_load(&v_target, "target"), cell_load(&v_other, "other")], &py_kwargs(vec![(Some("strict"), v_bool(true))]))));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t53_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let v_pair = v_pair.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t53_pull = t53_pull.clone(); let v_target = v_target.clone(); let v_other = v_other.clone(); let v_mean = v_mean.clone(); let v_other_mean = v_other_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t54_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t54_item) = t54_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t55_unpack = py_unpack(&t54_item, 2);
                cell_store(&v_item, t55_unpack[0].clone());
                cell_store(&v_pair, t55_unpack[1].clone());
                return Some(py_bin_op("*", &py_bin_op("-", &cell_load(&v_item, "item"), &cell_load(&v_mean, "mean")), &py_bin_op("-", &cell_load(&v_pair, "pair"), &cell_load(&v_other_mean, "other_mean"))));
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
    cell_store(&v_slope, py_bin_op("/", &cell_load(&v_paired, "paired"), &cell_load(&v_spread, "spread")));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("linear_slope")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![cell_load(&v_slope, "slope"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("linear_intercept")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_bin_op("-", &cell_load(&v_other_mean, "other_mean"), &py_bin_op("*", &cell_load(&v_slope, "slope"), &cell_load(&v_mean, "mean"))), cell_load(&v_line, "line")], &Vec::new()));
    }
    cell_store(&v_total, py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_other = v_other.clone(); let v_other_mean = v_other_mean.clone(); {
    let v_pair = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_other, "other")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t56_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_pair = v_pair.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t56_pull = t56_pull.clone(); let v_other = v_other.clone(); let v_other_mean = v_other_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t57_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t57_item) = t57_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_pair, t57_item);
                return Some(py_bin_op("**", &py_bin_op("-", &cell_load(&v_pair, "pair"), &cell_load(&v_other_mean, "other_mean")), &v_int(2)));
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
    if py_truthy(&v_bool(py_eq(&cell_load(&v_total, "total"), &v_int(0)))) {
        signal_return(v_float(1.0));
    }
    cell_store(&v_result, py_bin_op("/", &py_bin_op("*", &cell_load(&v_paired, "paired"), &cell_load(&v_paired, "paired")), &py_bin_op("*", &cell_load(&v_spread, "spread"), &cell_load(&v_total, "total"))));
    signal_return(py_call(&py_builtin("max"), &vec![v_float(0.0), py_call(&py_builtin("min"), &vec![v_float(1.0), py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![cell_load(&v_result, "result"), cell_load(&v_line, "line")], &Vec::new())], &Vec::new())], &Vec::new()));
} }));
    match t49_result {
        Ok(()) => {}
        Err(t50_exc) => {
            let t50_exc = match t50_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t58_matched = false;
            if !t58_matched && py_exc_matches(&t50_exc, &py_builtin("OverflowError")) {
                t58_matched = true;
                py_current_exc_push(t50_exc.clone());
                let t59_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                if let Err(payload) = t59_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t58_matched {
                py_raise_value(t50_exc);
            }
        }
    }
} })
})), ("_pooled_statistics", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t60_bound = py_bind("_pooled_statistics", &["name", "target", "other", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t60_bound[0].clone());
let v_target = cell(t60_bound[1].clone());
let v_other = cell(t60_bound[2].clone());
let v_line = cell(t60_bound[3].clone());
let v_self = cell(self_value.clone());
let v_effect = cell(v_unbound());
let v_mean = cell(v_unbound());
let v_other_mean = cell(v_unbound());
let v_pooled = cell(v_unbound());
let v_squared = cell(v_unbound());
py_run_func({ let v_effect = v_effect.clone(); let v_line = v_line.clone(); let v_mean = v_mean.clone(); let v_name = v_name.clone(); let v_other = v_other.clone(); let v_other_mean = v_other_mean.clone(); let v_pooled = v_pooled.clone(); let v_self = v_self.clone(); let v_squared = v_squared.clone(); let v_target = v_target.clone(); move || {
    let t62_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_mean = v_mean.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_other_mean = v_other_mean.clone(); let v_other = v_other.clone(); let v_squared = v_squared.clone(); let v_pooled = v_pooled.clone(); let v_name = v_name.clone(); let v_line = v_line.clone(); let v_effect = v_effect.clone(); move || {
    cell_store(&v_mean, py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![cell_load(&v_target, "target")], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())));
    cell_store(&v_other_mean, py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![cell_load(&v_other, "other")], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_other, "other")], &Vec::new())));
    cell_store(&v_squared, py_bin_op("+", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_target = v_target.clone(); let v_mean = v_mean.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t64_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t64_pull = t64_pull.clone(); let v_target = v_target.clone(); let v_mean = v_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t65_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t65_item) = t65_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t65_item);
                return Some(py_bin_op("**", &py_bin_op("-", &cell_load(&v_item, "item"), &cell_load(&v_mean, "mean")), &v_int(2)));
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
} }], &Vec::new()), &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_other = v_other.clone(); let v_other_mean = v_other_mean.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_other, "other")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t66_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t66_pull = t66_pull.clone(); let v_other = v_other.clone(); let v_other_mean = v_other_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t67_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t67_item) = t67_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t67_item);
                return Some(py_bin_op("**", &py_bin_op("-", &cell_load(&v_item, "item"), &cell_load(&v_other_mean, "other_mean")), &v_int(2)));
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
    cell_store(&v_pooled, py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics_calc.math"), "math"), "sqrt"), &vec![py_bin_op("/", &cell_load(&v_squared, "squared"), &py_bin_op("-", &py_bin_op("+", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_other, "other")], &Vec::new())), &v_int(2)))], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pooled_standard_deviation")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![cell_load(&v_pooled, "pooled"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_pooled, "pooled"), &v_int(0)))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_mean, "mean"), &cell_load(&v_other_mean, "other_mean")))) {
            signal_return(v_float(0.0));
        }
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ばらつきの無いリスト同士の", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " は求められません"]))], &Vec::new()));
    }
    cell_store(&v_effect, py_bin_op("/", &py_bin_op("-", &cell_load(&v_mean, "mean"), &cell_load(&v_other_mean, "other_mean")), &cell_load(&v_pooled, "pooled")));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("hedges_g")))) {
        cell_store(&v_effect, py_aug_assign("*", &cell_load(&v_effect, "effect"), &py_bin_op("-", &v_int(1), &py_bin_op("/", &v_int(3), &py_bin_op("-", &py_bin_op("*", &v_int(4), &py_bin_op("+", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_other, "other")], &Vec::new()))), &v_int(9))))));
    }
    signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![cell_load(&v_effect, "effect"), cell_load(&v_line, "line")], &Vec::new()));
} }));
    match t62_result {
        Ok(()) => {}
        Err(t63_exc) => {
            let t63_exc = match t63_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t68_matched = false;
            if !t68_matched && py_exc_matches(&t63_exc, &py_builtin("OverflowError")) {
                t68_matched = true;
                py_current_exc_push(t63_exc.clone());
                let t69_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                if let Err(payload) = t69_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t68_matched {
                py_raise_value(t63_exc);
            }
        }
    }
} })
})), ("_kendall_tau", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t70_bound = py_bind("_kendall_tau", &["target", "other", "line"], vec![], &[], vec![], args, kwargs);
let v_target = cell(t70_bound[0].clone());
let v_other = cell(t70_bound[1].clone());
let v_line = cell(t70_bound[2].clone());
let v_self = cell(self_value.clone());
let v_concordant = cell(v_unbound());
let v_denominator = cell(v_unbound());
let v_discordant = cell(v_unbound());
let v_first = cell(v_unbound());
let v_other_order = cell(v_unbound());
let v_pairs = cell(v_unbound());
let v_result = cell(v_unbound());
let v_second = cell(v_unbound());
let v_target_order = cell(v_unbound());
let v_tied_other = cell(v_unbound());
let v_tied_target = cell(v_unbound());
py_run_func({ let v_concordant = v_concordant.clone(); let v_denominator = v_denominator.clone(); let v_discordant = v_discordant.clone(); let v_first = v_first.clone(); let v_line = v_line.clone(); let v_other = v_other.clone(); let v_other_order = v_other_order.clone(); let v_pairs = v_pairs.clone(); let v_result = v_result.clone(); let v_second = v_second.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_target_order = v_target_order.clone(); let v_tied_other = v_tied_other.clone(); let v_tied_target = v_tied_target.clone(); move || {
    if py_truthy(&v_bool(py_compare_op("<", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &v_int(2)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": kendall_tau には 2 個以上の数値が必要です"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_compare_op(">", &py_bin_op("//", &py_bin_op("*", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &v_int(1))), &v_int(2)), &v_int(1000000)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": kendall_tau の要素数が多すぎます"]))], &Vec::new()));
    }
    cell_store(&v_concordant, v_int(0));
    cell_store(&v_discordant, v_int(0));
    cell_store(&v_tied_target, v_int(0));
    cell_store(&v_tied_other, v_int(0));
    let t71_iter = py_iterate(&py_call(&py_builtin("range"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())], &Vec::new()));
    loop {
        let Some(t73_item) = py_iter_next(&t71_iter) else { break; };
        cell_store(&v_first, t73_item);
        let t74_code = py_run_loop_body({ let v_second = v_second.clone(); let v_first = v_first.clone(); let v_target = v_target.clone(); let v_target_order = v_target_order.clone(); let v_other_order = v_other_order.clone(); let v_other = v_other.clone(); let v_tied_target = v_tied_target.clone(); let v_tied_other = v_tied_other.clone(); let v_concordant = v_concordant.clone(); let v_discordant = v_discordant.clone(); move || {
    let t75_iter = py_iterate(&py_call(&py_builtin("range"), &vec![py_bin_op("+", &cell_load(&v_first, "first"), &v_int(1)), py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())], &Vec::new()));
    loop {
        let Some(t77_item) = py_iter_next(&t75_iter) else { break; };
        cell_store(&v_second, t77_item);
        let t78_code = py_run_loop_body({ let v_target_order = v_target_order.clone(); let v_target = v_target.clone(); let v_first = v_first.clone(); let v_second = v_second.clone(); let v_other_order = v_other_order.clone(); let v_other = v_other.clone(); let v_tied_target = v_tied_target.clone(); let v_tied_other = v_tied_other.clone(); let v_concordant = v_concordant.clone(); let v_discordant = v_discordant.clone(); move || {
    cell_store(&v_target_order, py_bin_op("-", &v_bool(py_compare_op(">", &py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_first, "first")), &py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_second, "second")))), &v_bool(py_compare_op("<", &py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_first, "first")), &py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_second, "second"))))));
    cell_store(&v_other_order, py_bin_op("-", &v_bool(py_compare_op(">", &py_subscript(&cell_load(&v_other, "other"), &cell_load(&v_first, "first")), &py_subscript(&cell_load(&v_other, "other"), &cell_load(&v_second, "second")))), &v_bool(py_compare_op("<", &py_subscript(&cell_load(&v_other, "other"), &cell_load(&v_first, "first")), &py_subscript(&cell_load(&v_other, "other"), &cell_load(&v_second, "second"))))));
    if py_truthy(&py_and(&v_bool(py_eq(&cell_load(&v_target_order, "target_order"), &v_int(0))), { let v_other_order = v_other_order.clone(); move || v_bool(py_eq(&cell_load(&v_other_order, "other_order"), &v_int(0))) })) {
        signal_continue();
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_target_order, "target_order"), &v_int(0)))) {
        cell_store(&v_tied_target, py_aug_assign("+", &cell_load(&v_tied_target, "tied_target"), &v_int(1)));
    } else {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_other_order, "other_order"), &v_int(0)))) {
            cell_store(&v_tied_other, py_aug_assign("+", &cell_load(&v_tied_other, "tied_other"), &v_int(1)));
        } else {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_target_order, "target_order"), &cell_load(&v_other_order, "other_order")))) {
                cell_store(&v_concordant, py_aug_assign("+", &cell_load(&v_concordant, "concordant"), &v_int(1)));
            } else {
                cell_store(&v_discordant, py_aug_assign("+", &cell_load(&v_discordant, "discordant"), &v_int(1)));
            }
        }
    }
} });
        if t78_code == 1 { break; }
    }
} });
        if t74_code == 1 { break; }
    }
    cell_store(&v_pairs, py_bin_op("+", &cell_load(&v_concordant, "concordant"), &cell_load(&v_discordant, "discordant")));
    cell_store(&v_denominator, py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics_calc.math"), "math"), "sqrt"), &vec![py_bin_op("*", &py_bin_op("+", &cell_load(&v_pairs, "pairs"), &cell_load(&v_tied_target, "tied_target")), &py_bin_op("+", &cell_load(&v_pairs, "pairs"), &cell_load(&v_tied_other, "tied_other")))], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_denominator, "denominator"), &v_int(0)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 一定の値だけのリストを含むkendall_tau は求められません"]))], &Vec::new()));
    }
    cell_store(&v_result, py_bin_op("/", &py_bin_op("-", &cell_load(&v_concordant, "concordant"), &cell_load(&v_discordant, "discordant")), &cell_load(&v_denominator, "denominator")));
    signal_return(py_call(&py_builtin("max"), &vec![py_unary("-", &v_float(1.0)), py_call(&py_builtin("min"), &vec![v_float(1.0), cell_load(&v_result, "result")], &Vec::new())], &Vec::new()));
} })
})), ("_distribution_distance", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t79_bound = py_bind("_distribution_distance", &["name", "target", "other", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t79_bound[0].clone());
let v_target = cell(t79_bound[1].clone());
let v_other = cell(t79_bound[2].clone());
let v_line = cell(t79_bound[3].clone());
let v_self = cell(self_value.clone());
let v_difference = cell(v_unbound());
let v_point = cell(v_unbound());
let v_points = cell(v_unbound());
let v_position = cell(v_unbound());
let v_total = cell(v_unbound());
py_run_func({ let v_difference = v_difference.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_other = v_other.clone(); let v_point = v_point.clone(); let v_points = v_points.clone(); let v_position = v_position.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_total = v_total.clone(); move || {
    cell_store(&v_points, py_call(&py_builtin("sorted"), &vec![py_bin_op("|", &py_call(&py_builtin("set"), &vec![cell_load(&v_target, "target")], &Vec::new()), &py_call(&py_builtin("set"), &vec![cell_load(&v_other, "other")], &Vec::new()))], &Vec::new()));
    let t81_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_name = v_name.clone(); let v_points = v_points.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_other = v_other.clone(); let v_total = v_total.clone(); let v_position = v_position.clone(); let v_point = v_point.clone(); let v_difference = v_difference.clone(); let v_line = v_line.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("kolmogorov_smirnov_statistic")))) {
        signal_return(py_call(&py_builtin("max"), &vec![{ let v_points = v_points.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_other = v_other.clone(); {
    let v_point = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_points, "points")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t83_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_point = v_point.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t83_pull = t83_pull.clone(); let v_points = v_points.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_other = v_other.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t84_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t84_item) = t84_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_point, t84_item);
                return Some(py_call(&py_builtin("abs"), &vec![py_bin_op("-", &py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_target = v_target.clone(); let v_point = v_point.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t85_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t85_pull = t85_pull.clone(); let v_target = v_target.clone(); let v_point = v_point.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t86_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t86_item) = t86_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t86_item);
                if !(py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_item, "item"), &cell_load(&v_point, "point"))))) { continue; }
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
} }], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())), &py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_other = v_other.clone(); let v_point = v_point.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_other, "other")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t87_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t87_pull = t87_pull.clone(); let v_other = v_other.clone(); let v_point = v_point.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t88_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t88_item) = t88_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t88_item);
                if !(py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_item, "item"), &cell_load(&v_point, "point"))))) { continue; }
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
} }], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_other, "other")], &Vec::new())))], &Vec::new()));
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
    cell_store(&v_total, v_float(0.0));
    let t89_iter = py_iterate(&py_call(&py_builtin("range"), &vec![py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_points, "points")], &Vec::new()), &v_int(1))], &Vec::new()));
    loop {
        let Some(t91_item) = py_iter_next(&t89_iter) else { break; };
        cell_store(&v_position, t91_item);
        let t92_code = py_run_loop_body({ let v_point = v_point.clone(); let v_points = v_points.clone(); let v_position = v_position.clone(); let v_difference = v_difference.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_other = v_other.clone(); let v_total = v_total.clone(); move || {
    cell_store(&v_point, py_subscript(&cell_load(&v_points, "points"), &cell_load(&v_position, "position")));
    cell_store(&v_difference, py_call(&py_builtin("abs"), &vec![py_bin_op("-", &py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_target = v_target.clone(); let v_point = v_point.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t93_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t93_pull = t93_pull.clone(); let v_target = v_target.clone(); let v_point = v_point.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t94_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t94_item) = t94_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t94_item);
                if !(py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_item, "item"), &cell_load(&v_point, "point"))))) { continue; }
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
} }], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())), &py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_other = v_other.clone(); let v_point = v_point.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_other, "other")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t95_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t95_pull = t95_pull.clone(); let v_other = v_other.clone(); let v_point = v_point.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t96_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t96_item) = t96_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t96_item);
                if !(py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_item, "item"), &cell_load(&v_point, "point"))))) { continue; }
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
} }], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_other, "other")], &Vec::new())))], &Vec::new()));
    cell_store(&v_total, py_aug_assign("+", &cell_load(&v_total, "total"), &py_bin_op("*", &cell_load(&v_difference, "difference"), &py_bin_op("-", &py_subscript(&cell_load(&v_points, "points"), &py_bin_op("+", &cell_load(&v_position, "position"), &v_int(1))), &cell_load(&v_point, "point")))));
} });
        if t92_code == 1 { break; }
    }
    signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![cell_load(&v_total, "total"), cell_load(&v_line, "line")], &Vec::new()));
} }));
    match t81_result {
        Ok(()) => {}
        Err(t82_exc) => {
            let t82_exc = match t82_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t97_matched = false;
            if !t97_matched && py_exc_matches(&t82_exc, &py_builtin("OverflowError")) {
                t97_matched = true;
                py_current_exc_push(t82_exc.clone());
                let t98_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                if let Err(payload) = t98_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t97_matched {
                py_raise_value(t82_exc);
            }
        }
    }
} })
})), ("_group_rank_statistics", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t99_bound = py_bind("_group_rank_statistics", &["name", "target", "other", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t99_bound[0].clone());
let v_target = cell(t99_bound[1].clone());
let v_other = cell(t99_bound[2].clone());
let v_line = cell(t99_bound[3].clone());
let v_self = cell(self_value.clone());
let v_equal = cell(v_unbound());
let v_greater = cell(v_unbound());
let v_item = cell(v_unbound());
let v_less = cell(v_unbound());
let v_pair = cell(v_unbound());
py_run_func({ let v_equal = v_equal.clone(); let v_greater = v_greater.clone(); let v_item = v_item.clone(); let v_less = v_less.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_other = v_other.clone(); let v_pair = v_pair.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); move || {
    if py_truthy(&v_bool(py_compare_op(">", &py_bin_op("*", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_other, "other")], &Vec::new())), &v_int(1000000)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の要素数が多すぎます"]))], &Vec::new()));
    }
    cell_store(&v_greater, v_int(0));
    cell_store(&v_less, v_int(0));
    cell_store(&v_equal, v_int(0));
    let t100_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t102_item) = py_iter_next(&t100_iter) else { break; };
        cell_store(&v_item, t102_item);
        let t103_code = py_run_loop_body({ let v_pair = v_pair.clone(); let v_other = v_other.clone(); let v_item = v_item.clone(); let v_greater = v_greater.clone(); let v_less = v_less.clone(); let v_equal = v_equal.clone(); move || {
    let t104_iter = py_iterate(&cell_load(&v_other, "other"));
    loop {
        let Some(t106_item) = py_iter_next(&t104_iter) else { break; };
        cell_store(&v_pair, t106_item);
        let t107_code = py_run_loop_body({ let v_item = v_item.clone(); let v_pair = v_pair.clone(); let v_greater = v_greater.clone(); let v_less = v_less.clone(); let v_equal = v_equal.clone(); move || {
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_item, "item"), &cell_load(&v_pair, "pair")))) {
        cell_store(&v_greater, py_aug_assign("+", &cell_load(&v_greater, "greater"), &v_int(1)));
    } else {
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_item, "item"), &cell_load(&v_pair, "pair")))) {
            cell_store(&v_less, py_aug_assign("+", &cell_load(&v_less, "less"), &v_int(1)));
        } else {
            cell_store(&v_equal, py_aug_assign("+", &cell_load(&v_equal, "equal"), &v_int(1)));
        }
    }
} });
        if t107_code == 1 { break; }
    }
} });
        if t103_code == 1 { break; }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("mann_whitney_u")))) {
        signal_return(py_bin_op("+", &cell_load(&v_greater, "greater"), &py_bin_op("/", &cell_load(&v_equal, "equal"), &v_int(2))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("common_language_effect_size")))) {
        signal_return(py_bin_op("/", &py_bin_op("+", &cell_load(&v_greater, "greater"), &py_bin_op("/", &cell_load(&v_equal, "equal"), &v_int(2))), &py_bin_op("*", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_other, "other")], &Vec::new()))));
    }
    signal_return(py_bin_op("/", &py_bin_op("-", &cell_load(&v_greater, "greater"), &cell_load(&v_less, "less")), &py_bin_op("*", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_other, "other")], &Vec::new()))));
} })
})), ("_vector_statistics", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t108_bound = py_bind("_vector_statistics", &["name", "target", "other", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t108_bound[0].clone());
let v_target = cell(t108_bound[1].clone());
let v_other = cell(t108_bound[2].clone());
let v_line = cell(t108_bound[3].clone());
let v_self = cell(self_value.clone());
let v_other_length = cell(v_unbound());
let v_result = cell(v_unbound());
let v_target_length = cell(v_unbound());
py_run_func({ let v_line = v_line.clone(); let v_name = v_name.clone(); let v_other = v_other.clone(); let v_other_length = v_other_length.clone(); let v_result = v_result.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_target_length = v_target_length.clone(); move || {
    let t110_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_name = v_name.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_other = v_other.clone(); let v_line = v_line.clone(); let v_target_length = v_target_length.clone(); let v_other_length = v_other_length.clone(); let v_result = v_result.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("dot_product")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_target = v_target.clone(); let v_other = v_other.clone(); {
    let v_item = cell(v_unbound());
    let v_pair = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("zip"), &vec![cell_load(&v_target, "target"), cell_load(&v_other, "other")], &py_kwargs(vec![(Some("strict"), v_bool(true))]))));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t112_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let v_pair = v_pair.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t112_pull = t112_pull.clone(); let v_target = v_target.clone(); let v_other = v_other.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t113_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t113_item) = t113_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t114_unpack = py_unpack(&t113_item, 2);
                cell_store(&v_item, t114_unpack[0].clone());
                cell_store(&v_pair, t114_unpack[1].clone());
                return Some(py_bin_op("*", &cell_load(&v_item, "item"), &cell_load(&v_pair, "pair")));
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
} }], &Vec::new()), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("manhattan_distance")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_target = v_target.clone(); let v_other = v_other.clone(); {
    let v_item = cell(v_unbound());
    let v_pair = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("zip"), &vec![cell_load(&v_target, "target"), cell_load(&v_other, "other")], &py_kwargs(vec![(Some("strict"), v_bool(true))]))));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t115_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let v_pair = v_pair.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t115_pull = t115_pull.clone(); let v_target = v_target.clone(); let v_other = v_other.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t116_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t116_item) = t116_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t117_unpack = py_unpack(&t116_item, 2);
                cell_store(&v_item, t117_unpack[0].clone());
                cell_store(&v_pair, t117_unpack[1].clone());
                return Some(py_call(&py_builtin("abs"), &vec![py_bin_op("-", &cell_load(&v_item, "item"), &cell_load(&v_pair, "pair"))], &Vec::new()));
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
} }], &Vec::new()), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("chebyshev_distance")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_call(&py_builtin("max"), &vec![{ let v_target = v_target.clone(); let v_other = v_other.clone(); {
    let v_item = cell(v_unbound());
    let v_pair = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("zip"), &vec![cell_load(&v_target, "target"), cell_load(&v_other, "other")], &py_kwargs(vec![(Some("strict"), v_bool(true))]))));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t118_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let v_pair = v_pair.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t118_pull = t118_pull.clone(); let v_target = v_target.clone(); let v_other = v_other.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t119_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t119_item) = t119_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t120_unpack = py_unpack(&t119_item, 2);
                cell_store(&v_item, t120_unpack[0].clone());
                cell_store(&v_pair, t120_unpack[1].clone());
                return Some(py_call(&py_builtin("abs"), &vec![py_bin_op("-", &cell_load(&v_item, "item"), &cell_load(&v_pair, "pair"))], &Vec::new()));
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
} }], &Vec::new()), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("euclidean_distance")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics_calc.math"), "math"), "sqrt"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_target = v_target.clone(); let v_other = v_other.clone(); {
    let v_item = cell(v_unbound());
    let v_pair = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("zip"), &vec![cell_load(&v_target, "target"), cell_load(&v_other, "other")], &py_kwargs(vec![(Some("strict"), v_bool(true))]))));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t121_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let v_pair = v_pair.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t121_pull = t121_pull.clone(); let v_target = v_target.clone(); let v_other = v_other.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t122_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t122_item) = t122_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t123_unpack = py_unpack(&t122_item, 2);
                cell_store(&v_item, t123_unpack[0].clone());
                cell_store(&v_pair, t123_unpack[1].clone());
                return Some(py_bin_op("**", &py_bin_op("-", &cell_load(&v_item, "item"), &cell_load(&v_pair, "pair")), &v_int(2)));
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
} }], &Vec::new())], &Vec::new()), cell_load(&v_line, "line")], &Vec::new()));
    }
    cell_store(&v_target_length, py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics_calc.math"), "math"), "sqrt"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_target = v_target.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t124_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t124_pull = t124_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t125_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t125_item) = t125_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t125_item);
                return Some(py_bin_op("*", &cell_load(&v_item, "item"), &cell_load(&v_item, "item")));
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
} }], &Vec::new())], &Vec::new()));
    cell_store(&v_other_length, py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics_calc.math"), "math"), "sqrt"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_other = v_other.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_other, "other")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t126_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t126_pull = t126_pull.clone(); let v_other = v_other.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t127_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t127_item) = t127_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t127_item);
                return Some(py_bin_op("*", &cell_load(&v_item, "item"), &cell_load(&v_item, "item")));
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
} }], &Vec::new())], &Vec::new()));
    if py_truthy(&py_or(&v_bool(py_eq(&cell_load(&v_target_length, "target_length"), &v_int(0))), { let v_other_length = v_other_length.clone(); move || v_bool(py_eq(&cell_load(&v_other_length, "other_length"), &v_int(0))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 全部 0 のリストを含むcosine_similarity は求められません"]))], &Vec::new()));
    }
    cell_store(&v_result, py_bin_op("/", &py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_target = v_target.clone(); let v_other = v_other.clone(); {
    let v_item = cell(v_unbound());
    let v_pair = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("zip"), &vec![cell_load(&v_target, "target"), cell_load(&v_other, "other")], &py_kwargs(vec![(Some("strict"), v_bool(true))]))));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t128_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let v_pair = v_pair.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t128_pull = t128_pull.clone(); let v_target = v_target.clone(); let v_other = v_other.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t129_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t129_item) = t129_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t130_unpack = py_unpack(&t129_item, 2);
                cell_store(&v_item, t130_unpack[0].clone());
                cell_store(&v_pair, t130_unpack[1].clone());
                return Some(py_bin_op("*", &cell_load(&v_item, "item"), &cell_load(&v_pair, "pair")));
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
} }], &Vec::new()), &cell_load(&v_target_length, "target_length")), &cell_load(&v_other_length, "other_length")));
    signal_return(py_call(&py_builtin("max"), &vec![py_unary("-", &v_float(1.0)), py_call(&py_builtin("min"), &vec![v_float(1.0), py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![cell_load(&v_result, "result"), cell_load(&v_line, "line")], &Vec::new())], &Vec::new())], &Vec::new()));
} }));
    match t110_result {
        Ok(()) => {}
        Err(t111_exc) => {
            let t111_exc = match t111_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t131_matched = false;
            if !t131_matched && py_exc_matches(&t111_exc, &py_builtin("OverflowError")) {
                t131_matched = true;
                py_current_exc_push(t111_exc.clone());
                let t132_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                if let Err(payload) = t132_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t131_matched {
                py_raise_value(t111_exc);
            }
        }
    }
} })
})), ("_gamma_correlation", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t133_bound = py_bind("_gamma_correlation", &["target", "other", "line"], vec![], &[], vec![], args, kwargs);
let v_target = cell(t133_bound[0].clone());
let v_other = cell(t133_bound[1].clone());
let v_line = cell(t133_bound[2].clone());
let v_self = cell(self_value.clone());
let v_concordant = cell(v_unbound());
let v_discordant = cell(v_unbound());
let v_first = cell(v_unbound());
let v_other_order = cell(v_unbound());
let v_result = cell(v_unbound());
let v_second = cell(v_unbound());
let v_target_order = cell(v_unbound());
py_run_func({ let v_concordant = v_concordant.clone(); let v_discordant = v_discordant.clone(); let v_first = v_first.clone(); let v_line = v_line.clone(); let v_other = v_other.clone(); let v_other_order = v_other_order.clone(); let v_result = v_result.clone(); let v_second = v_second.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_target_order = v_target_order.clone(); move || {
    if py_truthy(&v_bool(py_compare_op("<", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &v_int(2)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": gamma_correlation には 2 個以上の数値が必要です"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_compare_op(">", &py_bin_op("//", &py_bin_op("*", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &v_int(1))), &v_int(2)), &v_int(1000000)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": gamma_correlation の要素数が多すぎます"]))], &Vec::new()));
    }
    cell_store(&v_concordant, v_int(0));
    cell_store(&v_discordant, v_int(0));
    let t134_iter = py_iterate(&py_call(&py_builtin("range"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())], &Vec::new()));
    loop {
        let Some(t136_item) = py_iter_next(&t134_iter) else { break; };
        cell_store(&v_first, t136_item);
        let t137_code = py_run_loop_body({ let v_second = v_second.clone(); let v_first = v_first.clone(); let v_target = v_target.clone(); let v_target_order = v_target_order.clone(); let v_other_order = v_other_order.clone(); let v_other = v_other.clone(); let v_concordant = v_concordant.clone(); let v_discordant = v_discordant.clone(); move || {
    let t138_iter = py_iterate(&py_call(&py_builtin("range"), &vec![py_bin_op("+", &cell_load(&v_first, "first"), &v_int(1)), py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())], &Vec::new()));
    loop {
        let Some(t140_item) = py_iter_next(&t138_iter) else { break; };
        cell_store(&v_second, t140_item);
        let t141_code = py_run_loop_body({ let v_target_order = v_target_order.clone(); let v_target = v_target.clone(); let v_first = v_first.clone(); let v_second = v_second.clone(); let v_other_order = v_other_order.clone(); let v_other = v_other.clone(); let v_concordant = v_concordant.clone(); let v_discordant = v_discordant.clone(); move || {
    cell_store(&v_target_order, py_bin_op("-", &v_bool(py_compare_op(">", &py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_first, "first")), &py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_second, "second")))), &v_bool(py_compare_op("<", &py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_first, "first")), &py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_second, "second"))))));
    cell_store(&v_other_order, py_bin_op("-", &v_bool(py_compare_op(">", &py_subscript(&cell_load(&v_other, "other"), &cell_load(&v_first, "first")), &py_subscript(&cell_load(&v_other, "other"), &cell_load(&v_second, "second")))), &v_bool(py_compare_op("<", &py_subscript(&cell_load(&v_other, "other"), &cell_load(&v_first, "first")), &py_subscript(&cell_load(&v_other, "other"), &cell_load(&v_second, "second"))))));
    if py_truthy(&py_or(&v_bool(py_eq(&cell_load(&v_target_order, "target_order"), &v_int(0))), { let v_other_order = v_other_order.clone(); move || v_bool(py_eq(&cell_load(&v_other_order, "other_order"), &v_int(0))) })) {
        signal_continue();
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_target_order, "target_order"), &cell_load(&v_other_order, "other_order")))) {
        cell_store(&v_concordant, py_aug_assign("+", &cell_load(&v_concordant, "concordant"), &v_int(1)));
    } else {
        cell_store(&v_discordant, py_aug_assign("+", &cell_load(&v_discordant, "discordant"), &v_int(1)));
    }
} });
        if t141_code == 1 { break; }
    }
} });
        if t137_code == 1 { break; }
    }
    if py_truthy(&v_bool(py_eq(&py_bin_op("+", &cell_load(&v_concordant, "concordant"), &cell_load(&v_discordant, "discordant")), &v_int(0)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 同点でない組の無いリスト同士のgamma_correlation は求められません"]))], &Vec::new()));
    }
    cell_store(&v_result, py_bin_op("/", &py_bin_op("-", &cell_load(&v_concordant, "concordant"), &cell_load(&v_discordant, "discordant")), &py_bin_op("+", &cell_load(&v_concordant, "concordant"), &cell_load(&v_discordant, "discordant"))));
    signal_return(py_call(&py_builtin("max"), &vec![py_unary("-", &v_float(1.0)), py_call(&py_builtin("min"), &vec![v_float(1.0), cell_load(&v_result, "result")], &Vec::new())], &Vec::new()));
} })
})), ("_theil_sen_slope", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t142_bound = py_bind("_theil_sen_slope", &["target", "other", "line"], vec![], &[], vec![], args, kwargs);
let v_target = cell(t142_bound[0].clone());
let v_other = cell(t142_bound[1].clone());
let v_line = cell(t142_bound[2].clone());
let v_self = cell(self_value.clone());
let v_slopes = cell(v_unbound());
py_run_func({ let v_line = v_line.clone(); let v_other = v_other.clone(); let v_self = v_self.clone(); let v_slopes = v_slopes.clone(); let v_target = v_target.clone(); move || {
    if py_truthy(&v_bool(py_compare_op("<", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &v_int(2)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": theil_sen_slope には 2 個以上の数値が必要です"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_compare_op(">", &py_bin_op("//", &py_bin_op("*", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &v_int(1))), &v_int(2)), &v_int(1000000)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": theil_sen_slope の要素数が多すぎます"]))], &Vec::new()));
    }
    let t144_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_slopes = v_slopes.clone(); let v_target = v_target.clone(); let v_other = v_other.clone(); move || {
    cell_store(&v_slopes, py_call(&py_builtin("sorted"), &vec![{ let v_target = v_target.clone(); let v_other = v_other.clone(); {
    let v_first = cell(v_unbound());
    let v_second = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    let it1: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active1: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("range"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())], &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t146_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_first = v_first.clone(); let v_second = v_second.clone(); let it0 = it0.clone(); let it1 = it1.clone(); let inner_active0 = inner_active0.clone(); let inner_active1 = inner_active1.clone(); let t146_pull = t146_pull.clone(); let v_target = v_target.clone(); let v_other = v_other.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                if inner_active0.get() {
                    let t147_value = t146_pull.borrow().as_ref().unwrap().clone()(1);
                    if t147_value.is_some() { return t147_value; }
                    inner_active0.set(false);
                }
                let t148_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t148_item) = t148_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_first, t148_item);
                inner_active0.set(true);
                let t149_value = t146_pull.borrow().as_ref().unwrap().clone()(1);
                if t149_value.is_some() { return t149_value; }
                inner_active0.set(false);
            }
        }
        1 => {
            loop {
                if it1.borrow().is_none() {
                    *it1.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("range"), &vec![py_bin_op("+", &cell_load(&v_first, "first"), &v_int(1)), py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())], &Vec::new())));
                }
                let t150_item = { let iter_value = it1.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t150_item) = t150_item else {
                    *it1.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_second, t150_item);
                if !(py_truthy(&v_bool((!py_eq(&py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_second, "second")), &py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_first, "first"))))))) { continue; }
                return Some(py_bin_op("/", &py_bin_op("-", &py_subscript(&cell_load(&v_other, "other"), &cell_load(&v_second, "second")), &py_subscript(&cell_load(&v_other, "other"), &cell_load(&v_first, "first"))), &py_bin_op("-", &py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_second, "second")), &py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_first, "first")))));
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
    match t144_result {
        Ok(()) => {}
        Err(t145_exc) => {
            let t145_exc = match t145_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t151_matched = false;
            if !t151_matched && py_exc_matches(&t145_exc, &py_builtin("OverflowError")) {
                t151_matched = true;
                py_current_exc_push(t145_exc.clone());
                let t152_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                if let Err(payload) = t152_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t151_matched {
                py_raise_value(t145_exc);
            }
        }
    }
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_slopes, "slopes")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 一定の値だけのリストを横軸にしたtheil_sen_slopeは求められません"]))], &Vec::new()));
    }
    signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_percentile_value"), &vec![cell_load(&v_slopes, "slopes"), v_int(50), cell_load(&v_line, "line")], &Vec::new()), cell_load(&v_line, "line")], &Vec::new()));
} })
})), ("_minkowski_distance", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t153_bound = py_bind("_minkowski_distance", &["target", "other_value", "exponent", "line"], vec![], &[], vec![], args, kwargs);
let v_target = cell(t153_bound[0].clone());
let v_other_value = cell(t153_bound[1].clone());
let v_exponent = cell(t153_bound[2].clone());
let v_line = cell(t153_bound[3].clone());
let v_self = cell(self_value.clone());
let v_differences = cell(v_unbound());
let v_largest = cell(v_unbound());
let v_other = cell(v_unbound());
let v_scaled = cell(v_unbound());
py_run_func({ let v_differences = v_differences.clone(); let v_exponent = v_exponent.clone(); let v_largest = v_largest.clone(); let v_line = v_line.clone(); let v_other = v_other.clone(); let v_other_value = v_other_value.clone(); let v_scaled = v_scaled.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); move || {
    cell_store(&v_other, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_numeric_list"), &vec![cell_load(&v_other_value, "other_value"), cell_load(&v_line, "line"), v_str("minkowski_distance")], &Vec::new()));
    if py_truthy(&v_bool((!py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_other, "other")], &Vec::new()))))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": minkowski_distance の 2 つのリストは同じ長さにしてください"]))], &Vec::new()));
    }
    if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_load_global(&g_get("_evaluator_statistics_calc._is_number"), "_is_number"), &vec![cell_load(&v_exponent, "exponent")], &Vec::new()))), { let v_exponent = v_exponent.clone(); move || py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_exponent, "exponent"), py_builtin("float")], &Vec::new()), { let v_exponent = v_exponent.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics_calc.math"), "math"), "isfinite"), &vec![cell_load(&v_exponent, "exponent")], &Vec::new()))) }) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": minkowski_distance の指数は有限の数値で書いてください"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_exponent, "exponent"), &v_int(1)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": minkowski_distance の指数は 1 以上で書いてください"]))], &Vec::new()));
    }
    let t155_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_differences = v_differences.clone(); let v_target = v_target.clone(); let v_other = v_other.clone(); let v_largest = v_largest.clone(); let v_scaled = v_scaled.clone(); let v_self = v_self.clone(); let v_exponent = v_exponent.clone(); let v_line = v_line.clone(); move || {
    cell_store(&v_differences, { let v_target = v_target.clone(); let v_other = v_other.clone(); {
    let v_item = cell(v_unbound());
    let v_pair = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t157_iter = py_iterate(&py_call(&py_builtin("zip"), &vec![cell_load(&v_target, "target"), cell_load(&v_other, "other")], &py_kwargs(vec![(Some("strict"), v_bool(true))])));
    loop {
        let Some(t158_item) = py_iter_next(&t157_iter) else { break; };
        let t159_unpack = py_unpack(&t158_item, 2);
        cell_store(&v_item, t159_unpack[0].clone());
        cell_store(&v_pair, t159_unpack[1].clone());
        items.push(py_call(&py_builtin("abs"), &vec![py_bin_op("-", &cell_load(&v_item, "item"), &cell_load(&v_pair, "pair"))], &Vec::new()));
    }
    v_list(items)
} });
    cell_store(&v_largest, py_call(&py_builtin("max"), &vec![cell_load(&v_differences, "differences")], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_largest, "largest"), &v_int(0)))) {
        signal_return(v_float(0.0));
    }
    cell_store(&v_scaled, py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_differences = v_differences.clone(); let v_largest = v_largest.clone(); let v_exponent = v_exponent.clone(); {
    let v_difference = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_differences, "differences")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t160_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_difference = v_difference.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t160_pull = t160_pull.clone(); let v_differences = v_differences.clone(); let v_largest = v_largest.clone(); let v_exponent = v_exponent.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t161_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t161_item) = t161_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_difference, t161_item);
                return Some(py_bin_op("**", &py_bin_op("/", &cell_load(&v_difference, "difference"), &cell_load(&v_largest, "largest")), &cell_load(&v_exponent, "exponent")));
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
    signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_bin_op("*", &cell_load(&v_largest, "largest"), &py_bin_op("**", &cell_load(&v_scaled, "scaled"), &py_bin_op("/", &v_int(1), &cell_load(&v_exponent, "exponent")))), cell_load(&v_line, "line")], &Vec::new()));
} }));
    match t155_result {
        Ok(()) => {}
        Err(t156_exc) => {
            let t156_exc = match t156_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t162_matched = false;
            if !t162_matched && py_exc_matches(&t156_exc, &py_builtin("OverflowError")) {
                t162_matched = true;
                py_current_exc_push(t156_exc.clone());
                let t163_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                if let Err(payload) = t163_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t162_matched {
                py_raise_value(t156_exc);
            }
        }
    }
} })
})), ("_glass_delta", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t164_bound = py_bind("_glass_delta", &["target", "other", "line"], vec![], &[], vec![], args, kwargs);
let v_target = cell(t164_bound[0].clone());
let v_other = cell(t164_bound[1].clone());
let v_line = cell(t164_bound[2].clone());
let v_self = cell(self_value.clone());
let v_deviation = cell(v_unbound());
let v_mean = cell(v_unbound());
let v_other_mean = cell(v_unbound());
py_run_func({ let v_deviation = v_deviation.clone(); let v_line = v_line.clone(); let v_mean = v_mean.clone(); let v_other = v_other.clone(); let v_other_mean = v_other_mean.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); move || {
    if py_truthy(&v_bool(py_compare_op("<", &py_call(&py_builtin("len"), &vec![cell_load(&v_other, "other")], &Vec::new()), &v_int(2)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": glass_delta の 2 つ目のリストには 2 個以上の数値が必要です"]))], &Vec::new()));
    }
    let t166_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_mean = v_mean.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_other_mean = v_other_mean.clone(); let v_other = v_other.clone(); let v_deviation = v_deviation.clone(); let v_line = v_line.clone(); move || {
    cell_store(&v_mean, py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![cell_load(&v_target, "target")], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())));
    cell_store(&v_other_mean, py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![cell_load(&v_other, "other")], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_other, "other")], &Vec::new())));
    cell_store(&v_deviation, py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics_calc.math"), "math"), "sqrt"), &vec![py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_other = v_other.clone(); let v_other_mean = v_other_mean.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_other, "other")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t168_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t168_pull = t168_pull.clone(); let v_other = v_other.clone(); let v_other_mean = v_other_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t169_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t169_item) = t169_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t169_item);
                return Some(py_bin_op("**", &py_bin_op("-", &cell_load(&v_item, "item"), &cell_load(&v_other_mean, "other_mean")), &v_int(2)));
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
} }], &Vec::new()), &py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_other, "other")], &Vec::new()), &v_int(1)))], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_deviation, "deviation"), &v_int(0)))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_mean, "mean"), &cell_load(&v_other_mean, "other_mean")))) {
            signal_return(v_float(0.0));
        }
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ばらつきの無い対照群とのglass_delta は求められません"]))], &Vec::new()));
    }
    signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_bin_op("/", &py_bin_op("-", &cell_load(&v_mean, "mean"), &cell_load(&v_other_mean, "other_mean")), &cell_load(&v_deviation, "deviation")), cell_load(&v_line, "line")], &Vec::new()));
} }));
    match t166_result {
        Ok(()) => {}
        Err(t167_exc) => {
            let t167_exc = match t167_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t170_matched = false;
            if !t170_matched && py_exc_matches(&t167_exc, &py_builtin("OverflowError")) {
                t170_matched = true;
                py_current_exc_push(t167_exc.clone());
                let t171_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                if let Err(payload) = t171_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t170_matched {
                py_raise_value(t167_exc);
            }
        }
    }
} })
})), ("_linear_predict", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t172_bound = py_bind("_linear_predict", &["target", "other_value", "value", "line"], vec![], &[], vec![], args, kwargs);
let v_target = cell(t172_bound[0].clone());
let v_other_value = cell(t172_bound[1].clone());
let v_value = cell(t172_bound[2].clone());
let v_line = cell(t172_bound[3].clone());
let v_self = cell(self_value.clone());
let v_mean = cell(v_unbound());
let v_other = cell(v_unbound());
let v_other_mean = cell(v_unbound());
let v_paired = cell(v_unbound());
let v_slope = cell(v_unbound());
let v_spread = cell(v_unbound());
py_run_func({ let v_line = v_line.clone(); let v_mean = v_mean.clone(); let v_other = v_other.clone(); let v_other_mean = v_other_mean.clone(); let v_other_value = v_other_value.clone(); let v_paired = v_paired.clone(); let v_self = v_self.clone(); let v_slope = v_slope.clone(); let v_spread = v_spread.clone(); let v_target = v_target.clone(); let v_value = v_value.clone(); move || {
    cell_store(&v_other, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_numeric_list"), &vec![cell_load(&v_other_value, "other_value"), cell_load(&v_line, "line"), v_str("linear_predict")], &Vec::new()));
    if py_truthy(&v_bool((!py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_other, "other")], &Vec::new()))))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": linear_predict の 2 つのリストは同じ長さにしてください"]))], &Vec::new()));
    }
    if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_load_global(&g_get("_evaluator_statistics_calc._is_number"), "_is_number"), &vec![cell_load(&v_value, "value")], &Vec::new()))), { let v_value = v_value.clone(); move || py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("float")], &Vec::new()), { let v_value = v_value.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics_calc.math"), "math"), "isfinite"), &vec![cell_load(&v_value, "value")], &Vec::new()))) }) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": linear_predict の値は有限の数値で書いてください"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_compare_op("<", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &v_int(2)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": linear_predict には 2 個以上の数値が必要です"]))], &Vec::new()));
    }
    let t174_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_mean = v_mean.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_other_mean = v_other_mean.clone(); let v_other = v_other.clone(); let v_spread = v_spread.clone(); let v_line = v_line.clone(); let v_paired = v_paired.clone(); let v_slope = v_slope.clone(); let v_value = v_value.clone(); move || {
    cell_store(&v_mean, py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![cell_load(&v_target, "target")], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())));
    cell_store(&v_other_mean, py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![cell_load(&v_other, "other")], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_other, "other")], &Vec::new())));
    cell_store(&v_spread, py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_target = v_target.clone(); let v_mean = v_mean.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t176_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t176_pull = t176_pull.clone(); let v_target = v_target.clone(); let v_mean = v_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t177_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t177_item) = t177_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t177_item);
                return Some(py_bin_op("**", &py_bin_op("-", &cell_load(&v_item, "item"), &cell_load(&v_mean, "mean")), &v_int(2)));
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
    if py_truthy(&v_bool(py_eq(&cell_load(&v_spread, "spread"), &v_int(0)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 一定の値だけのリストを横軸にしたlinear_predictは求められません"]))], &Vec::new()));
    }
    cell_store(&v_paired, py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_target = v_target.clone(); let v_other = v_other.clone(); let v_mean = v_mean.clone(); let v_other_mean = v_other_mean.clone(); {
    let v_item = cell(v_unbound());
    let v_pair = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("zip"), &vec![cell_load(&v_target, "target"), cell_load(&v_other, "other")], &py_kwargs(vec![(Some("strict"), v_bool(true))]))));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t178_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let v_pair = v_pair.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t178_pull = t178_pull.clone(); let v_target = v_target.clone(); let v_other = v_other.clone(); let v_mean = v_mean.clone(); let v_other_mean = v_other_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t179_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t179_item) = t179_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t180_unpack = py_unpack(&t179_item, 2);
                cell_store(&v_item, t180_unpack[0].clone());
                cell_store(&v_pair, t180_unpack[1].clone());
                return Some(py_bin_op("*", &py_bin_op("-", &cell_load(&v_item, "item"), &cell_load(&v_mean, "mean")), &py_bin_op("-", &cell_load(&v_pair, "pair"), &cell_load(&v_other_mean, "other_mean"))));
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
    cell_store(&v_slope, py_bin_op("/", &cell_load(&v_paired, "paired"), &cell_load(&v_spread, "spread")));
    signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_bin_op("+", &cell_load(&v_other_mean, "other_mean"), &py_bin_op("*", &cell_load(&v_slope, "slope"), &py_bin_op("-", &cell_load(&v_value, "value"), &cell_load(&v_mean, "mean")))), cell_load(&v_line, "line")], &Vec::new()));
} }));
    match t174_result {
        Ok(()) => {}
        Err(t175_exc) => {
            let t175_exc = match t175_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t181_matched = false;
            if !t181_matched && py_exc_matches(&t175_exc, &py_builtin("OverflowError")) {
                t181_matched = true;
                py_current_exc_push(t175_exc.clone());
                let t182_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                if let Err(payload) = t182_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t181_matched {
                py_raise_value(t175_exc);
            }
        }
    }
} })
})), ("_percentile_value", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t183_bound = py_bind("_percentile_value", &["ordered", "percent", "line"], vec![], &[], vec![], args, kwargs);
let v_ordered = cell(t183_bound[0].clone());
let v_percent = cell(t183_bound[1].clone());
let v_line = cell(t183_bound[2].clone());
let v_fraction = cell(v_unbound());
let v_lower = cell(v_unbound());
let v_position = cell(v_unbound());
let v_result = cell(v_unbound());
py_run_func({ let v_fraction = v_fraction.clone(); let v_line = v_line.clone(); let v_lower = v_lower.clone(); let v_ordered = v_ordered.clone(); let v_percent = v_percent.clone(); let v_position = v_position.clone(); let v_result = v_result.clone(); move || {
    cell_store(&v_position, py_bin_op("/", &py_bin_op("*", &py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_ordered, "ordered")], &Vec::new()), &v_int(1)), &cell_load(&v_percent, "percent")), &v_int(100)));
    cell_store(&v_lower, py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics_calc.math"), "math"), "floor"), &vec![cell_load(&v_position, "position")], &Vec::new()));
    cell_store(&v_fraction, py_bin_op("-", &cell_load(&v_position, "position"), &cell_load(&v_lower, "lower")));
    if py_truthy(&py_or(&v_bool(py_eq(&cell_load(&v_fraction, "fraction"), &v_int(0))), { let v_ordered = v_ordered.clone(); let v_lower = v_lower.clone(); move || v_bool(py_eq(&py_subscript(&cell_load(&v_ordered, "ordered"), &cell_load(&v_lower, "lower")), &py_subscript(&cell_load(&v_ordered, "ordered"), &py_bin_op("+", &cell_load(&v_lower, "lower"), &v_int(1))))) })) {
        signal_return(py_subscript(&cell_load(&v_ordered, "ordered"), &cell_load(&v_lower, "lower")));
    }
    let t185_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_result = v_result.clone(); let v_ordered = v_ordered.clone(); let v_lower = v_lower.clone(); let v_fraction = v_fraction.clone(); move || {
    cell_store(&v_result, py_bin_op("+", &py_subscript(&cell_load(&v_ordered, "ordered"), &cell_load(&v_lower, "lower")), &py_bin_op("*", &cell_load(&v_fraction, "fraction"), &py_bin_op("-", &py_subscript(&cell_load(&v_ordered, "ordered"), &py_bin_op("+", &cell_load(&v_lower, "lower"), &v_int(1))), &py_subscript(&cell_load(&v_ordered, "ordered"), &cell_load(&v_lower, "lower"))))));
} }));
    match t185_result {
        Ok(()) => {}
        Err(t186_exc) => {
            let t186_exc = match t186_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t187_matched = false;
            if !t187_matched && py_exc_matches(&t186_exc, &py_builtin("OverflowError")) {
                t187_matched = true;
                py_current_exc_push(t186_exc.clone());
                let t188_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                if let Err(payload) = t188_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t187_matched {
                py_raise_value(t186_exc);
            }
        }
    }
    if py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_result, "result"), py_builtin("float")], &Vec::new()), { let v_result = v_result.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics_calc.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new()))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
    }
    signal_return(cell_load(&v_result, "result"));
} })
}))], t1_class_vars.clone());
    g_set("_evaluator_statistics_calc._StatisticsCalcMixin", t189_class);
}
