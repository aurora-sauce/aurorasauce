// 📌 生成コード: src/asl/_evaluator_statistics_calc.py から gen.py で変換（手編集しない）
#![allow(unused_variables, unused_mut, dead_code, clippy::type_complexity, clippy::never_loop, clippy::needless_return)]
use crate::*;

pub fn asl_init__evaluator_statistics_calc() {
    g_set("_evaluator_statistics_calc.math", py_module_of("math"));
    g_set("_evaluator_statistics_calc.AslRuntimeError", py_load_global(&g_get("_evaluator_common.AslRuntimeError"), "AslRuntimeError"));
    g_set("_evaluator_statistics_calc._is_number", py_load_global(&g_get("_evaluator_common._is_number"), "_is_number"));
    let t1_class_vars: std::rc::Rc<std::cell::RefCell<std::collections::HashMap<String, Value>>> = std::rc::Rc::new(std::cell::RefCell::new(std::collections::HashMap::new()));
    let t178_class = py_make_class("_StatisticsCalcMixin", vec![], vec![("_require_numeric_list", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t2_bound = py_bind("_require_numeric_list", &["value", "line", "name"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t2_bound[0].clone());
let v_line = cell(t2_bound[1].clone());
let v_name = cell(t2_bound[2].clone());
let v_self = cell(self_value.clone());
let v_item = cell(v_unbound());
let v_target = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_target, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_list", &[cell_load(&v_value, "value"), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
if py_truthy(&v_bool(!py_truthy(&cell_load(&v_target, "target")))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 空のリストの", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), "は求められません"]))]));
}
let t3_iter = py_iterate(&cell_load(&v_target, "target"));
loop {
    let Some(t5_item) = py_iter_next(&t3_iter) else { break; };
    cell_store(&v_item, t5_item);
    if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc._is_number"), "_is_number"), &[cell_load(&v_item, "item")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは数値だけのリストです"]))]));
    }
    if py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_item, "item"), py_builtin("float")]), { let v_item = v_item.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc.math"), "math"), "isfinite", &[cell_load(&v_item, "item")]))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは有限の数値だけのリストです"]))]));
    }
}
return cell_load(&v_target, "target");
})), ("_sum_statistic", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t6_bound = py_bind("_sum_statistic", &["values"], vec![], &[], vec![], args, kwargs);
let v_values = cell(t6_bound[0].clone());
let v_items = cell(v_unbound());
let v_largest = cell(v_unbound());
py_run_func({ let v_items = v_items.clone(); let v_largest = v_largest.clone(); let v_values = v_values.clone(); move || {
    cell_store(&v_items, py_call_no_kw(&py_builtin("list"), &[cell_load(&v_values, "values")]));
    if py_truthy(&py_call_no_kw(&py_builtin("all"), &[{ let v_items = v_items.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_items, "items")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t7_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t7_pull = t7_pull.clone(); let v_items = v_items.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t8_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t8_item) = t8_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t8_item);
                return Some(py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_item, "item"), py_builtin("int")]));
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
        signal_return(py_call_no_kw(&py_builtin("sum"), &[cell_load(&v_items, "items")]));
    }
    if py_truthy(&py_call_no_kw(&py_builtin("any"), &[{ let v_items = v_items.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_items, "items")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t9_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t9_pull = t9_pull.clone(); let v_items = v_items.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t10_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t10_item) = t10_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t10_item);
                return Some(py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_item, "item"), py_builtin("float")]), { let v_item = v_item.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc.math"), "math"), "isfinite", &[cell_load(&v_item, "item")]))) }));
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
        signal_return(py_call_no_kw(&py_builtin("sum"), &[cell_load(&v_items, "items")]));
    }
    let t12_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_items = v_items.clone(); move || {
    signal_return(py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc.math"), "math"), "fsum", &[cell_load(&v_items, "items")]));
} }));
    match t12_result {
        Ok(()) => {}
        Err(t13_exc) => {
            let t13_exc = match t13_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t14_matched = false;
            if !t14_matched && py_exc_matches(&t13_exc, &py_builtin("OverflowError")) {
                t14_matched = true;
                py_current_exc_push(t13_exc.clone());
                let t17_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_items = v_items.clone(); let v_largest = v_largest.clone(); move || {
    if py_truthy(&py_call_no_kw(&py_builtin("any"), &[{ let v_items = v_items.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_items, "items")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t15_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t15_pull = t15_pull.clone(); let v_items = v_items.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t16_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t16_item) = t16_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t16_item);
                return Some(py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_item, "item"), py_builtin("int")]), { let v_item = v_item.clone(); move || v_bool(py_compare_op(">", &py_call_method_no_kw(&cell_load(&v_item, "item"), "bit_length", &[]), &v_int(1024))) }));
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
        py_reraise();
    }
    cell_store(&v_largest, py_call(&py_builtin("max"), &[cell_load(&v_items, "items")], &py_kwargs(vec![(Some("key"), py_builtin("abs"))])));
    signal_return(py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc.math"), "math"), "copysign", &[py_attr(&py_load_global(&g_get("_evaluator_statistics_calc.math"), "math"), "inf"), cell_load(&v_largest, "largest")]));
} }));
                py_current_exc_pop();
                if let Err(payload) = t17_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t14_matched {
                py_raise_value(t13_exc);
            }
        }
    }
} })
})), ("_finite_statistic", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t18_bound = py_bind("_finite_statistic", &["value", "line"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t18_bound[0].clone());
let v_line = cell(t18_bound[1].clone());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("float")]), { let v_value = v_value.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc.math"), "math"), "isfinite", &[cell_load(&v_value, "value")]))) })) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
}
return cell_load(&v_value, "value");
})), ("_average_ranks", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t19_bound = py_bind("_average_ranks", &["target"], vec![], &[], vec![], args, kwargs);
let v_target = cell(t19_bound[0].clone());
let v_end = cell(v_unbound());
let v_item = cell(v_unbound());
let v_ordered = cell(v_unbound());
let v_position = cell(v_unbound());
let v_rank = cell(v_unbound());
let v_result = cell(v_unbound());
let v_start = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_ordered, py_call_no_kw(&py_builtin("sorted"), &[cell_load(&v_target, "target")]));
cell_store(&v_result, py_bin_op("*", &v_list(vec![v_int(0)]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])));
cell_store(&v_start, v_int(0));
while py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_start, "start"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_ordered, "ordered")])))) {
    cell_store(&v_end, cell_load(&v_start, "start"));
    while py_truthy(&py_and(&v_bool(py_compare_op("<", &py_bin_op("+", &cell_load(&v_end, "end"), &v_int(1)), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_ordered, "ordered")]))), { let v_ordered = v_ordered.clone(); let v_end = v_end.clone(); let v_start = v_start.clone(); move || v_bool(py_eq(&py_subscript(&cell_load(&v_ordered, "ordered"), &py_bin_op("+", &cell_load(&v_end, "end"), &v_int(1))), &py_subscript(&cell_load(&v_ordered, "ordered"), &cell_load(&v_start, "start")))) })) {
        cell_store(&v_end, py_aug_assign("+", &cell_load(&v_end, "end"), &v_int(1)));
    }
    cell_store(&v_rank, py_bin_op("/", &py_bin_op("+", &py_bin_op("+", &py_bin_op("+", &cell_load(&v_start, "start"), &v_int(1)), &cell_load(&v_end, "end")), &v_int(1)), &v_int(2)));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_rank, "rank"), &py_call_no_kw(&py_builtin("int"), &[cell_load(&v_rank, "rank")])))) {
        cell_store(&v_rank, py_call_no_kw(&py_builtin("int"), &[cell_load(&v_rank, "rank")]));
    }
    let t22_iter = py_iterate(&py_call_no_kw(&py_builtin("enumerate"), &[cell_load(&v_target, "target")]));
    loop {
        let Some(t24_item) = py_iter_next(&t22_iter) else { break; };
        let t25_unpack = py_unpack(&t24_item, 2);
        cell_store(&v_position, t25_unpack[0].clone());
        cell_store(&v_item, t25_unpack[1].clone());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_item, "item"), &py_subscript(&cell_load(&v_ordered, "ordered"), &cell_load(&v_start, "start"))))) {
            py_set_item(&cell_load(&v_result, "result"), &cell_load(&v_position, "position"), &cell_load(&v_rank, "rank"));
        }
    }
    cell_store(&v_start, py_bin_op("+", &cell_load(&v_end, "end"), &v_int(1)));
}
return cell_load(&v_result, "result");
})), ("_paired_statistics", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t26_bound = py_bind("_paired_statistics", &["name", "target", "other_value", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t26_bound[0].clone());
let v_target = cell(t26_bound[1].clone());
let v_other_value = cell(t26_bound[2].clone());
let v_line = cell(t26_bound[3].clone());
let v_self = cell(self_value.clone());
let v_divisor = cell(v_unbound());
let v_mean = cell(v_unbound());
let v_other = cell(v_unbound());
let v_other_mean = cell(v_unbound());
let v_paired = cell(v_unbound());
let v_result = cell(v_unbound());
let v_spread = cell(v_unbound());
py_run_func({ let v_divisor = v_divisor.clone(); let v_line = v_line.clone(); let v_mean = v_mean.clone(); let v_name = v_name.clone(); let v_other = v_other.clone(); let v_other_mean = v_other_mean.clone(); let v_other_value = v_other_value.clone(); let v_paired = v_paired.clone(); let v_result = v_result.clone(); let v_self = v_self.clone(); let v_spread = v_spread.clone(); let v_target = v_target.clone(); move || {
    cell_store(&v_other, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_numeric_list", &[cell_load(&v_other_value, "other_value"), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("mann_whitney_u"), v_str("cliffs_delta"), v_str("common_language_effect_size")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_group_rank_statistics", &[cell_load(&v_name, "name"), cell_load(&v_target, "target"), cell_load(&v_other, "other"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pooled_standard_deviation"), v_str("cohens_d"), v_str("hedges_g")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &v_int(2))), { let v_other = v_other.clone(); move || v_bool(py_compare_op("<", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_other, "other")]), &v_int(2))) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のリストにはどちらも 2 個以上の数値が必要です"]))]));
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_pooled_statistics", &[cell_load(&v_name, "name"), cell_load(&v_target, "target"), cell_load(&v_other, "other"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("glass_delta")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_glass_delta", &[cell_load(&v_target, "target"), cell_load(&v_other, "other"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("kolmogorov_smirnov_statistic"), v_str("wasserstein_distance")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_distribution_distance", &[cell_load(&v_name, "name"), cell_load(&v_target, "target"), cell_load(&v_other, "other"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(!py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_other, "other")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の 2 つのリストは同じ長さにしてください"]))]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("dot_product"), v_str("euclidean_distance"), v_str("manhattan_distance"), v_str("cosine_similarity"), v_str("chebyshev_distance")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_vector_statistics", &[cell_load(&v_name, "name"), cell_load(&v_target, "target"), cell_load(&v_other, "other"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&py_and(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("sample_covariance"))), { let v_target = v_target.clone(); move || v_bool(py_compare_op("<", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &v_int(2))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " には 2 個以上の数値が必要です"]))]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("kendall_tau")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_kendall_tau", &[cell_load(&v_target, "target"), cell_load(&v_other, "other"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("gamma_correlation")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_gamma_correlation", &[cell_load(&v_target, "target"), cell_load(&v_other, "other"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("theil_sen_slope")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_theil_sen_slope", &[cell_load(&v_target, "target"), cell_load(&v_other, "other"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("linear_slope"), v_str("linear_intercept"), v_str("r_squared"), v_str("spearman_correlation")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_regression_statistics", &[cell_load(&v_name, "name"), cell_load(&v_target, "target"), cell_load(&v_other, "other"), cell_load(&v_line, "line")]));
    }
    let t28_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_mean = v_mean.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_other_mean = v_other_mean.clone(); let v_other = v_other.clone(); let v_paired = v_paired.clone(); let v_name = v_name.clone(); let v_divisor = v_divisor.clone(); let v_line = v_line.clone(); let v_spread = v_spread.clone(); move || {
    cell_store(&v_mean, py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[cell_load(&v_target, "target")]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])));
    cell_store(&v_other_mean, py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[cell_load(&v_other, "other")]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_other, "other")])));
    cell_store(&v_paired, py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_target = v_target.clone(); let v_other = v_other.clone(); let v_mean = v_mean.clone(); let v_other_mean = v_other_mean.clone(); {
    let v_item = cell(v_unbound());
    let v_pair = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("zip"), &[cell_load(&v_target, "target"), cell_load(&v_other, "other")], &py_kwargs(vec![(Some("strict"), v_bool(true))]))));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t30_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let v_pair = v_pair.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t30_pull = t30_pull.clone(); let v_target = v_target.clone(); let v_other = v_other.clone(); let v_mean = v_mean.clone(); let v_other_mean = v_other_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t31_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t31_item) = t31_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t32_unpack = py_unpack(&t31_item, 2);
                cell_store(&v_item, t32_unpack[0].clone());
                cell_store(&v_pair, t32_unpack[1].clone());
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
} }]));
    if py_truthy(&v_bool(!py_eq(&cell_load(&v_name, "name"), &v_str("correlation")))) {
        cell_store(&v_divisor, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("sample_covariance")))), { let v_target = v_target.clone(); move || py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &v_int(1)) }, { let v_target = v_target.clone(); move || py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]) }));
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_bin_op("/", &cell_load(&v_paired, "paired"), &cell_load(&v_divisor, "divisor")), cell_load(&v_line, "line")]));
    }
    cell_store(&v_spread, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc.math"), "math"), "sqrt", &[py_bin_op("*", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_target = v_target.clone(); let v_mean = v_mean.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t33_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t33_pull = t33_pull.clone(); let v_target = v_target.clone(); let v_mean = v_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t34_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t34_item) = t34_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t34_item);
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
} }]), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_other = v_other.clone(); let v_other_mean = v_other_mean.clone(); {
    let v_pair = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_other, "other")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t35_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_pair = v_pair.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t35_pull = t35_pull.clone(); let v_other = v_other.clone(); let v_other_mean = v_other_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t36_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t36_item) = t36_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_pair, t36_item);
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
} }]))]));
} }));
    match t28_result {
        Ok(()) => {}
        Err(t29_exc) => {
            let t29_exc = match t29_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t37_matched = false;
            if !t37_matched && py_exc_matches(&t29_exc, &py_builtin("OverflowError")) {
                t37_matched = true;
                py_current_exc_push(t29_exc.clone());
                let t38_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
} }));
                py_current_exc_pop();
                if let Err(payload) = t38_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t37_matched {
                py_raise_value(t29_exc);
            }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_spread, "spread"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 一定の値だけのリストを含むcorrelation は求められません"]))]));
    }
    cell_store(&v_result, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_bin_op("/", &cell_load(&v_paired, "paired"), &cell_load(&v_spread, "spread")), cell_load(&v_line, "line")]));
    signal_return(py_call_no_kw(&py_builtin("max"), &[py_unary("-", &v_float(1.0)), py_call_no_kw(&py_builtin("min"), &[v_float(1.0), cell_load(&v_result, "result")])]));
} })
})), ("_regression_statistics", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t39_bound = py_bind("_regression_statistics", &["name", "target", "other", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t39_bound[0].clone());
let v_target = cell(t39_bound[1].clone());
let v_other = cell(t39_bound[2].clone());
let v_line = cell(t39_bound[3].clone());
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
    if py_truthy(&v_bool(py_compare_op("<", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &v_int(2)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " には 2 個以上の数値が必要です"]))]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("spearman_correlation")))) {
        if py_truthy(&py_or(&py_call_no_kw(&py_builtin("all"), &[{ let v_target = v_target.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t42_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t42_pull = t42_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t43_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t43_item) = t43_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t43_item);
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
} }]), { let v_other = v_other.clone(); move || py_call_no_kw(&py_builtin("all"), &[{ let v_other = v_other.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_other, "other")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t40_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t40_pull = t40_pull.clone(); let v_other = v_other.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t41_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t41_item) = t41_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t41_item);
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
} }]) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 一定の値だけのリストを含むspearman_correlation は求められません"]))]));
        }
        cell_store(&v_ranked, py_call_method_no_kw(&cell_load(&v_self, "self"), "_average_ranks", &[cell_load(&v_target, "target")]));
        cell_store(&v_ranked_other, py_call_method_no_kw(&cell_load(&v_self, "self"), "_average_ranks", &[cell_load(&v_other, "other")]));
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_paired_statistics", &[v_str("correlation"), cell_load(&v_ranked, "ranked"), cell_load(&v_ranked_other, "ranked_other"), cell_load(&v_line, "line")]));
    }
    let t45_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_mean = v_mean.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_other_mean = v_other_mean.clone(); let v_other = v_other.clone(); let v_spread = v_spread.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_paired = v_paired.clone(); let v_slope = v_slope.clone(); let v_total = v_total.clone(); let v_result = v_result.clone(); move || {
    cell_store(&v_mean, py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[cell_load(&v_target, "target")]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])));
    cell_store(&v_other_mean, py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[cell_load(&v_other, "other")]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_other, "other")])));
    cell_store(&v_spread, py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_target = v_target.clone(); let v_mean = v_mean.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t47_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t47_pull = t47_pull.clone(); let v_target = v_target.clone(); let v_mean = v_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t48_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t48_item) = t48_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t48_item);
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
} }]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_spread, "spread"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 一定の値だけのリストを横軸にした", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), "は求められません"]))]));
    }
    cell_store(&v_paired, py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_target = v_target.clone(); let v_other = v_other.clone(); let v_mean = v_mean.clone(); let v_other_mean = v_other_mean.clone(); {
    let v_item = cell(v_unbound());
    let v_pair = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("zip"), &[cell_load(&v_target, "target"), cell_load(&v_other, "other")], &py_kwargs(vec![(Some("strict"), v_bool(true))]))));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t49_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let v_pair = v_pair.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t49_pull = t49_pull.clone(); let v_target = v_target.clone(); let v_other = v_other.clone(); let v_mean = v_mean.clone(); let v_other_mean = v_other_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t50_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t50_item) = t50_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t51_unpack = py_unpack(&t50_item, 2);
                cell_store(&v_item, t51_unpack[0].clone());
                cell_store(&v_pair, t51_unpack[1].clone());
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
} }]));
    cell_store(&v_slope, py_bin_op("/", &cell_load(&v_paired, "paired"), &cell_load(&v_spread, "spread")));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("linear_slope")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[cell_load(&v_slope, "slope"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("linear_intercept")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_bin_op("-", &cell_load(&v_other_mean, "other_mean"), &py_bin_op("*", &cell_load(&v_slope, "slope"), &cell_load(&v_mean, "mean"))), cell_load(&v_line, "line")]));
    }
    cell_store(&v_total, py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_other = v_other.clone(); let v_other_mean = v_other_mean.clone(); {
    let v_pair = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_other, "other")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t52_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_pair = v_pair.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t52_pull = t52_pull.clone(); let v_other = v_other.clone(); let v_other_mean = v_other_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t53_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t53_item) = t53_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_pair, t53_item);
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
} }]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_total, "total"), &v_int(0)))) {
        signal_return(v_float(1.0));
    }
    cell_store(&v_result, py_bin_op("/", &py_bin_op("*", &cell_load(&v_paired, "paired"), &cell_load(&v_paired, "paired")), &py_bin_op("*", &cell_load(&v_spread, "spread"), &cell_load(&v_total, "total"))));
    signal_return(py_call_no_kw(&py_builtin("max"), &[v_float(0.0), py_call_no_kw(&py_builtin("min"), &[v_float(1.0), py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[cell_load(&v_result, "result"), cell_load(&v_line, "line")])])]));
} }));
    match t45_result {
        Ok(()) => {}
        Err(t46_exc) => {
            let t46_exc = match t46_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t54_matched = false;
            if !t54_matched && py_exc_matches(&t46_exc, &py_builtin("OverflowError")) {
                t54_matched = true;
                py_current_exc_push(t46_exc.clone());
                let t55_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
} }));
                py_current_exc_pop();
                if let Err(payload) = t55_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t54_matched {
                py_raise_value(t46_exc);
            }
        }
    }
} })
})), ("_pooled_statistics", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t56_bound = py_bind("_pooled_statistics", &["name", "target", "other", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t56_bound[0].clone());
let v_target = cell(t56_bound[1].clone());
let v_other = cell(t56_bound[2].clone());
let v_line = cell(t56_bound[3].clone());
let v_self = cell(self_value.clone());
let v_effect = cell(v_unbound());
let v_mean = cell(v_unbound());
let v_other_mean = cell(v_unbound());
let v_pooled = cell(v_unbound());
let v_squared = cell(v_unbound());
py_run_func({ let v_effect = v_effect.clone(); let v_line = v_line.clone(); let v_mean = v_mean.clone(); let v_name = v_name.clone(); let v_other = v_other.clone(); let v_other_mean = v_other_mean.clone(); let v_pooled = v_pooled.clone(); let v_self = v_self.clone(); let v_squared = v_squared.clone(); let v_target = v_target.clone(); move || {
    let t58_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_mean = v_mean.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_other_mean = v_other_mean.clone(); let v_other = v_other.clone(); let v_squared = v_squared.clone(); let v_pooled = v_pooled.clone(); let v_name = v_name.clone(); let v_line = v_line.clone(); let v_effect = v_effect.clone(); move || {
    cell_store(&v_mean, py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[cell_load(&v_target, "target")]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])));
    cell_store(&v_other_mean, py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[cell_load(&v_other, "other")]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_other, "other")])));
    cell_store(&v_squared, py_bin_op("+", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_target = v_target.clone(); let v_mean = v_mean.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t60_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t60_pull = t60_pull.clone(); let v_target = v_target.clone(); let v_mean = v_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t61_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t61_item) = t61_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t61_item);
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
} }]), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_other = v_other.clone(); let v_other_mean = v_other_mean.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_other, "other")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t62_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t62_pull = t62_pull.clone(); let v_other = v_other.clone(); let v_other_mean = v_other_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t63_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t63_item) = t63_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t63_item);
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
} }])));
    cell_store(&v_pooled, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc.math"), "math"), "sqrt", &[py_bin_op("/", &cell_load(&v_squared, "squared"), &py_bin_op("-", &py_bin_op("+", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_other, "other")])), &v_int(2)))]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pooled_standard_deviation")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[cell_load(&v_pooled, "pooled"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_pooled, "pooled"), &v_int(0)))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_mean, "mean"), &cell_load(&v_other_mean, "other_mean")))) {
            signal_return(v_float(0.0));
        }
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ばらつきの無いリスト同士の", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " は求められません"]))]));
    }
    cell_store(&v_effect, py_bin_op("/", &py_bin_op("-", &cell_load(&v_mean, "mean"), &cell_load(&v_other_mean, "other_mean")), &cell_load(&v_pooled, "pooled")));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("hedges_g")))) {
        cell_store(&v_effect, py_aug_assign("*", &cell_load(&v_effect, "effect"), &py_bin_op("-", &v_int(1), &py_bin_op("/", &v_int(3), &py_bin_op("-", &py_bin_op("*", &v_int(4), &py_bin_op("+", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_other, "other")]))), &v_int(9))))));
    }
    signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[cell_load(&v_effect, "effect"), cell_load(&v_line, "line")]));
} }));
    match t58_result {
        Ok(()) => {}
        Err(t59_exc) => {
            let t59_exc = match t59_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t64_matched = false;
            if !t64_matched && py_exc_matches(&t59_exc, &py_builtin("OverflowError")) {
                t64_matched = true;
                py_current_exc_push(t59_exc.clone());
                let t65_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
} }));
                py_current_exc_pop();
                if let Err(payload) = t65_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t64_matched {
                py_raise_value(t59_exc);
            }
        }
    }
} })
})), ("_kendall_tau", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t66_bound = py_bind("_kendall_tau", &["target", "other", "line"], vec![], &[], vec![], args, kwargs);
let v_target = cell(t66_bound[0].clone());
let v_other = cell(t66_bound[1].clone());
let v_line = cell(t66_bound[2].clone());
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
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(py_compare_op("<", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &v_int(2)))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": kendall_tau には 2 個以上の数値が必要です"]))]));
}
if py_truthy(&v_bool(py_compare_op(">", &py_bin_op("//", &py_bin_op("*", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &v_int(1))), &v_int(2)), &v_int(1000000)))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": kendall_tau の要素数が多すぎます"]))]));
}
cell_store(&v_concordant, v_int(0));
cell_store(&v_discordant, v_int(0));
cell_store(&v_tied_target, v_int(0));
cell_store(&v_tied_other, v_int(0));
let t67_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])]));
loop {
    let Some(t69_item) = py_iter_next(&t67_iter) else { break; };
    cell_store(&v_first, t69_item);
    let t70_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[py_bin_op("+", &cell_load(&v_first, "first"), &v_int(1)), py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])]));
    loop {
        let Some(t72_item) = py_iter_next(&t70_iter) else { break; };
        cell_store(&v_second, t72_item);
        cell_store(&v_target_order, py_bin_op("-", &v_bool(py_compare_op(">", &py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_first, "first")), &py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_second, "second")))), &v_bool(py_compare_op("<", &py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_first, "first")), &py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_second, "second"))))));
        cell_store(&v_other_order, py_bin_op("-", &v_bool(py_compare_op(">", &py_subscript(&cell_load(&v_other, "other"), &cell_load(&v_first, "first")), &py_subscript(&cell_load(&v_other, "other"), &cell_load(&v_second, "second")))), &v_bool(py_compare_op("<", &py_subscript(&cell_load(&v_other, "other"), &cell_load(&v_first, "first")), &py_subscript(&cell_load(&v_other, "other"), &cell_load(&v_second, "second"))))));
        if py_truthy(&py_and(&v_bool(py_eq(&cell_load(&v_target_order, "target_order"), &v_int(0))), { let v_other_order = v_other_order.clone(); move || v_bool(py_eq(&cell_load(&v_other_order, "other_order"), &v_int(0))) })) {
            continue;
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
    }
}
cell_store(&v_pairs, py_bin_op("+", &cell_load(&v_concordant, "concordant"), &cell_load(&v_discordant, "discordant")));
cell_store(&v_denominator, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc.math"), "math"), "sqrt", &[py_bin_op("*", &py_bin_op("+", &cell_load(&v_pairs, "pairs"), &cell_load(&v_tied_target, "tied_target")), &py_bin_op("+", &cell_load(&v_pairs, "pairs"), &cell_load(&v_tied_other, "tied_other")))]));
if py_truthy(&v_bool(py_eq(&cell_load(&v_denominator, "denominator"), &v_int(0)))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 一定の値だけのリストを含むkendall_tau は求められません"]))]));
}
cell_store(&v_result, py_bin_op("/", &py_bin_op("-", &cell_load(&v_concordant, "concordant"), &cell_load(&v_discordant, "discordant")), &cell_load(&v_denominator, "denominator")));
return py_call_no_kw(&py_builtin("max"), &[py_unary("-", &v_float(1.0)), py_call_no_kw(&py_builtin("min"), &[v_float(1.0), cell_load(&v_result, "result")])]);
})), ("_distribution_distance", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t73_bound = py_bind("_distribution_distance", &["name", "target", "other", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t73_bound[0].clone());
let v_target = cell(t73_bound[1].clone());
let v_other = cell(t73_bound[2].clone());
let v_line = cell(t73_bound[3].clone());
let v_self = cell(self_value.clone());
let v_difference = cell(v_unbound());
let v_point = cell(v_unbound());
let v_points = cell(v_unbound());
let v_position = cell(v_unbound());
let v_total = cell(v_unbound());
py_run_func({ let v_difference = v_difference.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_other = v_other.clone(); let v_point = v_point.clone(); let v_points = v_points.clone(); let v_position = v_position.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_total = v_total.clone(); move || {
    cell_store(&v_points, py_call_no_kw(&py_builtin("sorted"), &[py_bin_op("|", &py_call_no_kw(&py_builtin("set"), &[cell_load(&v_target, "target")]), &py_call_no_kw(&py_builtin("set"), &[cell_load(&v_other, "other")]))]));
    let t75_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_name = v_name.clone(); let v_points = v_points.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_other = v_other.clone(); let v_total = v_total.clone(); let v_position = v_position.clone(); let v_point = v_point.clone(); let v_difference = v_difference.clone(); let v_line = v_line.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("kolmogorov_smirnov_statistic")))) {
        signal_return(py_call_no_kw(&py_builtin("max"), &[{ let v_points = v_points.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_other = v_other.clone(); {
    let v_point = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_points, "points")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t77_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_point = v_point.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t77_pull = t77_pull.clone(); let v_points = v_points.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_other = v_other.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t78_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t78_item) = t78_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_point, t78_item);
                return Some(py_call_no_kw(&py_builtin("abs"), &[py_bin_op("-", &py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_target = v_target.clone(); let v_point = v_point.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t79_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t79_pull = t79_pull.clone(); let v_target = v_target.clone(); let v_point = v_point.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t80_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t80_item) = t80_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t80_item);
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
} }]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])), &py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_other = v_other.clone(); let v_point = v_point.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_other, "other")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t81_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t81_pull = t81_pull.clone(); let v_other = v_other.clone(); let v_point = v_point.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t82_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t82_item) = t82_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t82_item);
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
} }]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_other, "other")])))]));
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
    }
    cell_store(&v_total, v_float(0.0));
    let t83_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_points, "points")]), &v_int(1))]));
    loop {
        let Some(t85_item) = py_iter_next(&t83_iter) else { break; };
        cell_store(&v_position, t85_item);
        cell_store(&v_point, py_subscript(&cell_load(&v_points, "points"), &cell_load(&v_position, "position")));
        cell_store(&v_difference, py_call_no_kw(&py_builtin("abs"), &[py_bin_op("-", &py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_target = v_target.clone(); let v_point = v_point.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t86_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t86_pull = t86_pull.clone(); let v_target = v_target.clone(); let v_point = v_point.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t87_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t87_item) = t87_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t87_item);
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
} }]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])), &py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_other = v_other.clone(); let v_point = v_point.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_other, "other")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t88_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t88_pull = t88_pull.clone(); let v_other = v_other.clone(); let v_point = v_point.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t89_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t89_item) = t89_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t89_item);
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
} }]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_other, "other")])))]));
        cell_store(&v_total, py_aug_assign("+", &cell_load(&v_total, "total"), &py_bin_op("*", &cell_load(&v_difference, "difference"), &py_bin_op("-", &py_subscript(&cell_load(&v_points, "points"), &py_bin_op("+", &cell_load(&v_position, "position"), &v_int(1))), &cell_load(&v_point, "point")))));
    }
    signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[cell_load(&v_total, "total"), cell_load(&v_line, "line")]));
} }));
    match t75_result {
        Ok(()) => {}
        Err(t76_exc) => {
            let t76_exc = match t76_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t90_matched = false;
            if !t90_matched && py_exc_matches(&t76_exc, &py_builtin("OverflowError")) {
                t90_matched = true;
                py_current_exc_push(t76_exc.clone());
                let t91_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
} }));
                py_current_exc_pop();
                if let Err(payload) = t91_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t90_matched {
                py_raise_value(t76_exc);
            }
        }
    }
} })
})), ("_group_rank_statistics", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t92_bound = py_bind("_group_rank_statistics", &["name", "target", "other", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t92_bound[0].clone());
let v_target = cell(t92_bound[1].clone());
let v_other = cell(t92_bound[2].clone());
let v_line = cell(t92_bound[3].clone());
let v_self = cell(self_value.clone());
let v_equal = cell(v_unbound());
let v_greater = cell(v_unbound());
let v_item = cell(v_unbound());
let v_less = cell(v_unbound());
let v_pair = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(py_compare_op(">", &py_bin_op("*", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_other, "other")])), &v_int(1000000)))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の要素数が多すぎます"]))]));
}
cell_store(&v_greater, v_int(0));
cell_store(&v_less, v_int(0));
cell_store(&v_equal, v_int(0));
let t93_iter = py_iterate(&cell_load(&v_target, "target"));
loop {
    let Some(t95_item) = py_iter_next(&t93_iter) else { break; };
    cell_store(&v_item, t95_item);
    let t96_iter = py_iterate(&cell_load(&v_other, "other"));
    loop {
        let Some(t98_item) = py_iter_next(&t96_iter) else { break; };
        cell_store(&v_pair, t98_item);
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_item, "item"), &cell_load(&v_pair, "pair")))) {
            cell_store(&v_greater, py_aug_assign("+", &cell_load(&v_greater, "greater"), &v_int(1)));
        } else {
            if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_item, "item"), &cell_load(&v_pair, "pair")))) {
                cell_store(&v_less, py_aug_assign("+", &cell_load(&v_less, "less"), &v_int(1)));
            } else {
                cell_store(&v_equal, py_aug_assign("+", &cell_load(&v_equal, "equal"), &v_int(1)));
            }
        }
    }
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("mann_whitney_u")))) {
    return py_bin_op("+", &cell_load(&v_greater, "greater"), &py_bin_op("/", &cell_load(&v_equal, "equal"), &v_int(2)));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("common_language_effect_size")))) {
    return py_bin_op("/", &py_bin_op("+", &cell_load(&v_greater, "greater"), &py_bin_op("/", &cell_load(&v_equal, "equal"), &v_int(2))), &py_bin_op("*", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_other, "other")])));
}
return py_bin_op("/", &py_bin_op("-", &cell_load(&v_greater, "greater"), &cell_load(&v_less, "less")), &py_bin_op("*", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_other, "other")])));
})), ("_vector_statistics", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t99_bound = py_bind("_vector_statistics", &["name", "target", "other", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t99_bound[0].clone());
let v_target = cell(t99_bound[1].clone());
let v_other = cell(t99_bound[2].clone());
let v_line = cell(t99_bound[3].clone());
let v_self = cell(self_value.clone());
let v_other_length = cell(v_unbound());
let v_result = cell(v_unbound());
let v_target_length = cell(v_unbound());
py_run_func({ let v_line = v_line.clone(); let v_name = v_name.clone(); let v_other = v_other.clone(); let v_other_length = v_other_length.clone(); let v_result = v_result.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_target_length = v_target_length.clone(); move || {
    let t101_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_name = v_name.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_other = v_other.clone(); let v_line = v_line.clone(); let v_target_length = v_target_length.clone(); let v_other_length = v_other_length.clone(); let v_result = v_result.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("dot_product")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_target = v_target.clone(); let v_other = v_other.clone(); {
    let v_item = cell(v_unbound());
    let v_pair = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("zip"), &[cell_load(&v_target, "target"), cell_load(&v_other, "other")], &py_kwargs(vec![(Some("strict"), v_bool(true))]))));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t103_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let v_pair = v_pair.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t103_pull = t103_pull.clone(); let v_target = v_target.clone(); let v_other = v_other.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t104_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t104_item) = t104_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t105_unpack = py_unpack(&t104_item, 2);
                cell_store(&v_item, t105_unpack[0].clone());
                cell_store(&v_pair, t105_unpack[1].clone());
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
} }]), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("manhattan_distance")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_target = v_target.clone(); let v_other = v_other.clone(); {
    let v_item = cell(v_unbound());
    let v_pair = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("zip"), &[cell_load(&v_target, "target"), cell_load(&v_other, "other")], &py_kwargs(vec![(Some("strict"), v_bool(true))]))));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t106_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let v_pair = v_pair.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t106_pull = t106_pull.clone(); let v_target = v_target.clone(); let v_other = v_other.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t107_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t107_item) = t107_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t108_unpack = py_unpack(&t107_item, 2);
                cell_store(&v_item, t108_unpack[0].clone());
                cell_store(&v_pair, t108_unpack[1].clone());
                return Some(py_call_no_kw(&py_builtin("abs"), &[py_bin_op("-", &cell_load(&v_item, "item"), &cell_load(&v_pair, "pair"))]));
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
} }]), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("chebyshev_distance")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_call_no_kw(&py_builtin("max"), &[{ let v_target = v_target.clone(); let v_other = v_other.clone(); {
    let v_item = cell(v_unbound());
    let v_pair = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("zip"), &[cell_load(&v_target, "target"), cell_load(&v_other, "other")], &py_kwargs(vec![(Some("strict"), v_bool(true))]))));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t109_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let v_pair = v_pair.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t109_pull = t109_pull.clone(); let v_target = v_target.clone(); let v_other = v_other.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t110_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t110_item) = t110_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t111_unpack = py_unpack(&t110_item, 2);
                cell_store(&v_item, t111_unpack[0].clone());
                cell_store(&v_pair, t111_unpack[1].clone());
                return Some(py_call_no_kw(&py_builtin("abs"), &[py_bin_op("-", &cell_load(&v_item, "item"), &cell_load(&v_pair, "pair"))]));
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
} }]), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("euclidean_distance")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc.math"), "math"), "sqrt", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_target = v_target.clone(); let v_other = v_other.clone(); {
    let v_item = cell(v_unbound());
    let v_pair = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("zip"), &[cell_load(&v_target, "target"), cell_load(&v_other, "other")], &py_kwargs(vec![(Some("strict"), v_bool(true))]))));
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
} }])]), cell_load(&v_line, "line")]));
    }
    cell_store(&v_target_length, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc.math"), "math"), "sqrt", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_target = v_target.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t115_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t115_pull = t115_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t116_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t116_item) = t116_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t116_item);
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
} }])]));
    cell_store(&v_other_length, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc.math"), "math"), "sqrt", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_other = v_other.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_other, "other")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t117_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t117_pull = t117_pull.clone(); let v_other = v_other.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t118_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t118_item) = t118_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t118_item);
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
} }])]));
    if py_truthy(&py_or(&v_bool(py_eq(&cell_load(&v_target_length, "target_length"), &v_int(0))), { let v_other_length = v_other_length.clone(); move || v_bool(py_eq(&cell_load(&v_other_length, "other_length"), &v_int(0))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 全部 0 のリストを含むcosine_similarity は求められません"]))]));
    }
    cell_store(&v_result, py_bin_op("/", &py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_target = v_target.clone(); let v_other = v_other.clone(); {
    let v_item = cell(v_unbound());
    let v_pair = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("zip"), &[cell_load(&v_target, "target"), cell_load(&v_other, "other")], &py_kwargs(vec![(Some("strict"), v_bool(true))]))));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t119_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let v_pair = v_pair.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t119_pull = t119_pull.clone(); let v_target = v_target.clone(); let v_other = v_other.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t120_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t120_item) = t120_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t121_unpack = py_unpack(&t120_item, 2);
                cell_store(&v_item, t121_unpack[0].clone());
                cell_store(&v_pair, t121_unpack[1].clone());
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
} }]), &cell_load(&v_target_length, "target_length")), &cell_load(&v_other_length, "other_length")));
    signal_return(py_call_no_kw(&py_builtin("max"), &[py_unary("-", &v_float(1.0)), py_call_no_kw(&py_builtin("min"), &[v_float(1.0), py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[cell_load(&v_result, "result"), cell_load(&v_line, "line")])])]));
} }));
    match t101_result {
        Ok(()) => {}
        Err(t102_exc) => {
            let t102_exc = match t102_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t122_matched = false;
            if !t122_matched && py_exc_matches(&t102_exc, &py_builtin("OverflowError")) {
                t122_matched = true;
                py_current_exc_push(t102_exc.clone());
                let t123_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
} }));
                py_current_exc_pop();
                if let Err(payload) = t123_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t122_matched {
                py_raise_value(t102_exc);
            }
        }
    }
} })
})), ("_gamma_correlation", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t124_bound = py_bind("_gamma_correlation", &["target", "other", "line"], vec![], &[], vec![], args, kwargs);
let v_target = cell(t124_bound[0].clone());
let v_other = cell(t124_bound[1].clone());
let v_line = cell(t124_bound[2].clone());
let v_self = cell(self_value.clone());
let v_concordant = cell(v_unbound());
let v_discordant = cell(v_unbound());
let v_first = cell(v_unbound());
let v_other_order = cell(v_unbound());
let v_result = cell(v_unbound());
let v_second = cell(v_unbound());
let v_target_order = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(py_compare_op("<", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &v_int(2)))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": gamma_correlation には 2 個以上の数値が必要です"]))]));
}
if py_truthy(&v_bool(py_compare_op(">", &py_bin_op("//", &py_bin_op("*", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &v_int(1))), &v_int(2)), &v_int(1000000)))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": gamma_correlation の要素数が多すぎます"]))]));
}
cell_store(&v_concordant, v_int(0));
cell_store(&v_discordant, v_int(0));
let t125_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])]));
loop {
    let Some(t127_item) = py_iter_next(&t125_iter) else { break; };
    cell_store(&v_first, t127_item);
    let t128_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[py_bin_op("+", &cell_load(&v_first, "first"), &v_int(1)), py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])]));
    loop {
        let Some(t130_item) = py_iter_next(&t128_iter) else { break; };
        cell_store(&v_second, t130_item);
        cell_store(&v_target_order, py_bin_op("-", &v_bool(py_compare_op(">", &py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_first, "first")), &py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_second, "second")))), &v_bool(py_compare_op("<", &py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_first, "first")), &py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_second, "second"))))));
        cell_store(&v_other_order, py_bin_op("-", &v_bool(py_compare_op(">", &py_subscript(&cell_load(&v_other, "other"), &cell_load(&v_first, "first")), &py_subscript(&cell_load(&v_other, "other"), &cell_load(&v_second, "second")))), &v_bool(py_compare_op("<", &py_subscript(&cell_load(&v_other, "other"), &cell_load(&v_first, "first")), &py_subscript(&cell_load(&v_other, "other"), &cell_load(&v_second, "second"))))));
        if py_truthy(&py_or(&v_bool(py_eq(&cell_load(&v_target_order, "target_order"), &v_int(0))), { let v_other_order = v_other_order.clone(); move || v_bool(py_eq(&cell_load(&v_other_order, "other_order"), &v_int(0))) })) {
            continue;
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_target_order, "target_order"), &cell_load(&v_other_order, "other_order")))) {
            cell_store(&v_concordant, py_aug_assign("+", &cell_load(&v_concordant, "concordant"), &v_int(1)));
        } else {
            cell_store(&v_discordant, py_aug_assign("+", &cell_load(&v_discordant, "discordant"), &v_int(1)));
        }
    }
}
if py_truthy(&v_bool(py_eq(&py_bin_op("+", &cell_load(&v_concordant, "concordant"), &cell_load(&v_discordant, "discordant")), &v_int(0)))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 同点でない組の無いリスト同士のgamma_correlation は求められません"]))]));
}
cell_store(&v_result, py_bin_op("/", &py_bin_op("-", &cell_load(&v_concordant, "concordant"), &cell_load(&v_discordant, "discordant")), &py_bin_op("+", &cell_load(&v_concordant, "concordant"), &cell_load(&v_discordant, "discordant"))));
return py_call_no_kw(&py_builtin("max"), &[py_unary("-", &v_float(1.0)), py_call_no_kw(&py_builtin("min"), &[v_float(1.0), cell_load(&v_result, "result")])]);
})), ("_theil_sen_slope", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t131_bound = py_bind("_theil_sen_slope", &["target", "other", "line"], vec![], &[], vec![], args, kwargs);
let v_target = cell(t131_bound[0].clone());
let v_other = cell(t131_bound[1].clone());
let v_line = cell(t131_bound[2].clone());
let v_self = cell(self_value.clone());
let v_slopes = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(py_compare_op("<", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &v_int(2)))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": theil_sen_slope には 2 個以上の数値が必要です"]))]));
}
if py_truthy(&v_bool(py_compare_op(">", &py_bin_op("//", &py_bin_op("*", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &v_int(1))), &v_int(2)), &v_int(1000000)))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": theil_sen_slope の要素数が多すぎます"]))]));
}
let t133_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_slopes = v_slopes.clone(); let v_target = v_target.clone(); let v_other = v_other.clone(); move || {
    cell_store(&v_slopes, py_call_no_kw(&py_builtin("sorted"), &[{ let v_target = v_target.clone(); let v_other = v_other.clone(); {
    let v_first = cell(v_unbound());
    let v_second = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    let it1: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active1: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_no_kw(&py_builtin("range"), &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t135_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_first = v_first.clone(); let v_second = v_second.clone(); let it0 = it0.clone(); let it1 = it1.clone(); let inner_active0 = inner_active0.clone(); let inner_active1 = inner_active1.clone(); let t135_pull = t135_pull.clone(); let v_target = v_target.clone(); let v_other = v_other.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                if inner_active0.get() {
                    let t136_value = t135_pull.borrow().as_ref().unwrap().clone()(1);
                    if t136_value.is_some() { return t136_value; }
                    inner_active0.set(false);
                }
                let t137_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t137_item) = t137_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_first, t137_item);
                inner_active0.set(true);
                let t138_value = t135_pull.borrow().as_ref().unwrap().clone()(1);
                if t138_value.is_some() { return t138_value; }
                inner_active0.set(false);
            }
        }
        1 => {
            loop {
                if it1.borrow().is_none() {
                    *it1.borrow_mut() = Some(py_iterate(&py_call_no_kw(&py_builtin("range"), &[py_bin_op("+", &cell_load(&v_first, "first"), &v_int(1)), py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])])));
                }
                let t139_item = { let iter_value = it1.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t139_item) = t139_item else {
                    *it1.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_second, t139_item);
                if !(py_truthy(&v_bool(!py_eq(&py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_second, "second")), &py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_first, "first")))))) { continue; }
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
} }]));
} }));
match t133_result {
    Ok(()) => {}
    Err(t134_exc) => {
        let t134_exc = match t134_exc.downcast::<Value>() {
            Ok(boxed) => *boxed,
            Err(payload) => std::panic::resume_unwind(payload),
        };
        let mut t140_matched = false;
        if !t140_matched && py_exc_matches(&t134_exc, &py_builtin("OverflowError")) {
            t140_matched = true;
            py_current_exc_push(t134_exc.clone());
            let t141_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
} }));
            py_current_exc_pop();
            if let Err(payload) = t141_hresult {
                std::panic::resume_unwind(payload);
            }
        }
        if !t140_matched {
            py_raise_value(t134_exc);
        }
    }
}
if py_truthy(&v_bool(!py_truthy(&cell_load(&v_slopes, "slopes")))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 一定の値だけのリストを横軸にしたtheil_sen_slopeは求められません"]))]));
}
return py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_percentile_value", &[cell_load(&v_slopes, "slopes"), v_int(50), cell_load(&v_line, "line")]), cell_load(&v_line, "line")]);
})), ("_minkowski_distance", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t142_bound = py_bind("_minkowski_distance", &["target", "other_value", "exponent", "line"], vec![], &[], vec![], args, kwargs);
let v_target = cell(t142_bound[0].clone());
let v_other_value = cell(t142_bound[1].clone());
let v_exponent = cell(t142_bound[2].clone());
let v_line = cell(t142_bound[3].clone());
let v_self = cell(self_value.clone());
let v_differences = cell(v_unbound());
let v_largest = cell(v_unbound());
let v_other = cell(v_unbound());
let v_scaled = cell(v_unbound());
py_run_func({ let v_differences = v_differences.clone(); let v_exponent = v_exponent.clone(); let v_largest = v_largest.clone(); let v_line = v_line.clone(); let v_other = v_other.clone(); let v_other_value = v_other_value.clone(); let v_scaled = v_scaled.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); move || {
    cell_store(&v_other, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_numeric_list", &[cell_load(&v_other_value, "other_value"), cell_load(&v_line, "line"), v_str("minkowski_distance")]));
    if py_truthy(&v_bool(!py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_other, "other")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": minkowski_distance の 2 つのリストは同じ長さにしてください"]))]));
    }
    if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc._is_number"), "_is_number"), &[cell_load(&v_exponent, "exponent")]))), { let v_exponent = v_exponent.clone(); move || py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_exponent, "exponent"), py_builtin("float")]), { let v_exponent = v_exponent.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc.math"), "math"), "isfinite", &[cell_load(&v_exponent, "exponent")]))) }) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": minkowski_distance の指数は有限の数値で書いてください"]))]));
    }
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_exponent, "exponent"), &v_int(1)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": minkowski_distance の指数は 1 以上で書いてください"]))]));
    }
    let t144_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_differences = v_differences.clone(); let v_target = v_target.clone(); let v_other = v_other.clone(); let v_largest = v_largest.clone(); let v_scaled = v_scaled.clone(); let v_self = v_self.clone(); let v_exponent = v_exponent.clone(); let v_line = v_line.clone(); move || {
    cell_store(&v_differences, { let v_target = v_target.clone(); let v_other = v_other.clone(); {
    let v_item = cell(v_unbound());
    let v_pair = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t146_iter = py_iterate(&py_call(&py_builtin("zip"), &[cell_load(&v_target, "target"), cell_load(&v_other, "other")], &py_kwargs(vec![(Some("strict"), v_bool(true))])));
    loop {
        let Some(t147_item) = py_iter_next(&t146_iter) else { break; };
        let t148_unpack = py_unpack(&t147_item, 2);
        cell_store(&v_item, t148_unpack[0].clone());
        cell_store(&v_pair, t148_unpack[1].clone());
        items.push(py_call_no_kw(&py_builtin("abs"), &[py_bin_op("-", &cell_load(&v_item, "item"), &cell_load(&v_pair, "pair"))]));
    }
    v_list(items)
} });
    cell_store(&v_largest, py_call_no_kw(&py_builtin("max"), &[cell_load(&v_differences, "differences")]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_largest, "largest"), &v_int(0)))) {
        signal_return(v_float(0.0));
    }
    cell_store(&v_scaled, py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_differences = v_differences.clone(); let v_largest = v_largest.clone(); let v_exponent = v_exponent.clone(); {
    let v_difference = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_differences, "differences")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t149_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_difference = v_difference.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t149_pull = t149_pull.clone(); let v_differences = v_differences.clone(); let v_largest = v_largest.clone(); let v_exponent = v_exponent.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t150_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t150_item) = t150_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_difference, t150_item);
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
} }]));
    signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_bin_op("*", &cell_load(&v_largest, "largest"), &py_bin_op("**", &cell_load(&v_scaled, "scaled"), &py_bin_op("/", &v_int(1), &cell_load(&v_exponent, "exponent")))), cell_load(&v_line, "line")]));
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
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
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
} })
})), ("_glass_delta", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t153_bound = py_bind("_glass_delta", &["target", "other", "line"], vec![], &[], vec![], args, kwargs);
let v_target = cell(t153_bound[0].clone());
let v_other = cell(t153_bound[1].clone());
let v_line = cell(t153_bound[2].clone());
let v_self = cell(self_value.clone());
let v_deviation = cell(v_unbound());
let v_mean = cell(v_unbound());
let v_other_mean = cell(v_unbound());
py_run_func({ let v_deviation = v_deviation.clone(); let v_line = v_line.clone(); let v_mean = v_mean.clone(); let v_other = v_other.clone(); let v_other_mean = v_other_mean.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); move || {
    if py_truthy(&v_bool(py_compare_op("<", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_other, "other")]), &v_int(2)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": glass_delta の 2 つ目のリストには 2 個以上の数値が必要です"]))]));
    }
    let t155_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_mean = v_mean.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_other_mean = v_other_mean.clone(); let v_other = v_other.clone(); let v_deviation = v_deviation.clone(); let v_line = v_line.clone(); move || {
    cell_store(&v_mean, py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[cell_load(&v_target, "target")]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])));
    cell_store(&v_other_mean, py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[cell_load(&v_other, "other")]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_other, "other")])));
    cell_store(&v_deviation, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc.math"), "math"), "sqrt", &[py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_other = v_other.clone(); let v_other_mean = v_other_mean.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_other, "other")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t157_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t157_pull = t157_pull.clone(); let v_other = v_other.clone(); let v_other_mean = v_other_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t158_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t158_item) = t158_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t158_item);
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
} }]), &py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_other, "other")]), &v_int(1)))]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_deviation, "deviation"), &v_int(0)))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_mean, "mean"), &cell_load(&v_other_mean, "other_mean")))) {
            signal_return(v_float(0.0));
        }
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ばらつきの無い対照群とのglass_delta は求められません"]))]));
    }
    signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_bin_op("/", &py_bin_op("-", &cell_load(&v_mean, "mean"), &cell_load(&v_other_mean, "other_mean")), &cell_load(&v_deviation, "deviation")), cell_load(&v_line, "line")]));
} }));
    match t155_result {
        Ok(()) => {}
        Err(t156_exc) => {
            let t156_exc = match t156_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t159_matched = false;
            if !t159_matched && py_exc_matches(&t156_exc, &py_builtin("OverflowError")) {
                t159_matched = true;
                py_current_exc_push(t156_exc.clone());
                let t160_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
} }));
                py_current_exc_pop();
                if let Err(payload) = t160_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t159_matched {
                py_raise_value(t156_exc);
            }
        }
    }
} })
})), ("_linear_predict", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t161_bound = py_bind("_linear_predict", &["target", "other_value", "value", "line"], vec![], &[], vec![], args, kwargs);
let v_target = cell(t161_bound[0].clone());
let v_other_value = cell(t161_bound[1].clone());
let v_value = cell(t161_bound[2].clone());
let v_line = cell(t161_bound[3].clone());
let v_self = cell(self_value.clone());
let v_mean = cell(v_unbound());
let v_other = cell(v_unbound());
let v_other_mean = cell(v_unbound());
let v_paired = cell(v_unbound());
let v_slope = cell(v_unbound());
let v_spread = cell(v_unbound());
py_run_func({ let v_line = v_line.clone(); let v_mean = v_mean.clone(); let v_other = v_other.clone(); let v_other_mean = v_other_mean.clone(); let v_other_value = v_other_value.clone(); let v_paired = v_paired.clone(); let v_self = v_self.clone(); let v_slope = v_slope.clone(); let v_spread = v_spread.clone(); let v_target = v_target.clone(); let v_value = v_value.clone(); move || {
    cell_store(&v_other, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_numeric_list", &[cell_load(&v_other_value, "other_value"), cell_load(&v_line, "line"), v_str("linear_predict")]));
    if py_truthy(&v_bool(!py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_other, "other")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": linear_predict の 2 つのリストは同じ長さにしてください"]))]));
    }
    if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc._is_number"), "_is_number"), &[cell_load(&v_value, "value")]))), { let v_value = v_value.clone(); move || py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("float")]), { let v_value = v_value.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc.math"), "math"), "isfinite", &[cell_load(&v_value, "value")]))) }) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": linear_predict の値は有限の数値で書いてください"]))]));
    }
    if py_truthy(&v_bool(py_compare_op("<", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &v_int(2)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": linear_predict には 2 個以上の数値が必要です"]))]));
    }
    let t163_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_mean = v_mean.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_other_mean = v_other_mean.clone(); let v_other = v_other.clone(); let v_spread = v_spread.clone(); let v_line = v_line.clone(); let v_paired = v_paired.clone(); let v_slope = v_slope.clone(); let v_value = v_value.clone(); move || {
    cell_store(&v_mean, py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[cell_load(&v_target, "target")]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])));
    cell_store(&v_other_mean, py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[cell_load(&v_other, "other")]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_other, "other")])));
    cell_store(&v_spread, py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_target = v_target.clone(); let v_mean = v_mean.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t165_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t165_pull = t165_pull.clone(); let v_target = v_target.clone(); let v_mean = v_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t166_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t166_item) = t166_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t166_item);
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
} }]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_spread, "spread"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 一定の値だけのリストを横軸にしたlinear_predictは求められません"]))]));
    }
    cell_store(&v_paired, py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_target = v_target.clone(); let v_other = v_other.clone(); let v_mean = v_mean.clone(); let v_other_mean = v_other_mean.clone(); {
    let v_item = cell(v_unbound());
    let v_pair = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("zip"), &[cell_load(&v_target, "target"), cell_load(&v_other, "other")], &py_kwargs(vec![(Some("strict"), v_bool(true))]))));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t167_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let v_pair = v_pair.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t167_pull = t167_pull.clone(); let v_target = v_target.clone(); let v_other = v_other.clone(); let v_mean = v_mean.clone(); let v_other_mean = v_other_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t168_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t168_item) = t168_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t169_unpack = py_unpack(&t168_item, 2);
                cell_store(&v_item, t169_unpack[0].clone());
                cell_store(&v_pair, t169_unpack[1].clone());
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
} }]));
    cell_store(&v_slope, py_bin_op("/", &cell_load(&v_paired, "paired"), &cell_load(&v_spread, "spread")));
    signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_bin_op("+", &cell_load(&v_other_mean, "other_mean"), &py_bin_op("*", &cell_load(&v_slope, "slope"), &py_bin_op("-", &cell_load(&v_value, "value"), &cell_load(&v_mean, "mean")))), cell_load(&v_line, "line")]));
} }));
    match t163_result {
        Ok(()) => {}
        Err(t164_exc) => {
            let t164_exc = match t164_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t170_matched = false;
            if !t170_matched && py_exc_matches(&t164_exc, &py_builtin("OverflowError")) {
                t170_matched = true;
                py_current_exc_push(t164_exc.clone());
                let t171_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
} }));
                py_current_exc_pop();
                if let Err(payload) = t171_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t170_matched {
                py_raise_value(t164_exc);
            }
        }
    }
} })
})), ("_percentile_value", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t172_bound = py_bind("_percentile_value", &["ordered", "percent", "line"], vec![], &[], vec![], args, kwargs);
let v_ordered = cell(t172_bound[0].clone());
let v_percent = cell(t172_bound[1].clone());
let v_line = cell(t172_bound[2].clone());
let v_fraction = cell(v_unbound());
let v_lower = cell(v_unbound());
let v_position = cell(v_unbound());
let v_result = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_position, py_bin_op("/", &py_bin_op("*", &py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_ordered, "ordered")]), &v_int(1)), &cell_load(&v_percent, "percent")), &v_int(100)));
cell_store(&v_lower, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc.math"), "math"), "floor", &[cell_load(&v_position, "position")]));
cell_store(&v_fraction, py_bin_op("-", &cell_load(&v_position, "position"), &cell_load(&v_lower, "lower")));
if py_truthy(&py_or(&v_bool(py_eq(&cell_load(&v_fraction, "fraction"), &v_int(0))), { let v_ordered = v_ordered.clone(); let v_lower = v_lower.clone(); move || v_bool(py_eq(&py_subscript(&cell_load(&v_ordered, "ordered"), &cell_load(&v_lower, "lower")), &py_subscript(&cell_load(&v_ordered, "ordered"), &py_bin_op("+", &cell_load(&v_lower, "lower"), &v_int(1))))) })) {
    return py_subscript(&cell_load(&v_ordered, "ordered"), &cell_load(&v_lower, "lower"));
}
let t174_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_result = v_result.clone(); let v_ordered = v_ordered.clone(); let v_lower = v_lower.clone(); let v_fraction = v_fraction.clone(); move || {
    cell_store(&v_result, py_bin_op("+", &py_subscript(&cell_load(&v_ordered, "ordered"), &cell_load(&v_lower, "lower")), &py_bin_op("*", &cell_load(&v_fraction, "fraction"), &py_bin_op("-", &py_subscript(&cell_load(&v_ordered, "ordered"), &py_bin_op("+", &cell_load(&v_lower, "lower"), &v_int(1))), &py_subscript(&cell_load(&v_ordered, "ordered"), &cell_load(&v_lower, "lower"))))));
} }));
match t174_result {
    Ok(()) => {}
    Err(t175_exc) => {
        let t175_exc = match t175_exc.downcast::<Value>() {
            Ok(boxed) => *boxed,
            Err(payload) => std::panic::resume_unwind(payload),
        };
        let mut t176_matched = false;
        if !t176_matched && py_exc_matches(&t175_exc, &py_builtin("OverflowError")) {
            t176_matched = true;
            py_current_exc_push(t175_exc.clone());
            let t177_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
} }));
            py_current_exc_pop();
            if let Err(payload) = t177_hresult {
                std::panic::resume_unwind(payload);
            }
        }
        if !t176_matched {
            py_raise_value(t175_exc);
        }
    }
}
if py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_result, "result"), py_builtin("float")]), { let v_result = v_result.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc.math"), "math"), "isfinite", &[cell_load(&v_result, "result")]))) })) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics_calc.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
}
return cell_load(&v_result, "result");
}))], t1_class_vars.clone());
    g_set("_evaluator_statistics_calc._StatisticsCalcMixin", t178_class);
}
