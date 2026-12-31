// 📌 生成コード: src/asl/_evaluator_statistics.py から gen.py で変換（手編集しない）
#![allow(unused_variables, unused_mut, dead_code, clippy::type_complexity, clippy::never_loop, clippy::needless_return)]
use crate::*;

pub fn asl_init__evaluator_statistics() {
    g_set("_evaluator_statistics.math", py_module_of("math"));
    g_set("_evaluator_statistics.AslRuntimeError", py_load_global(&g_get("_evaluator_common.AslRuntimeError"), "AslRuntimeError"));
    g_set("_evaluator_statistics._is_number", py_load_global(&g_get("_evaluator_common._is_number"), "_is_number"));
    let t1_class_vars: std::rc::Rc<std::cell::RefCell<std::collections::HashMap<String, Value>>> = std::rc::Rc::new(std::cell::RefCell::new(std::collections::HashMap::new()));
    let t458_class = py_make_class("_StatisticsMixin", vec![], vec![("_statistics_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t2_bound = py_bind("_statistics_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t2_bound[0].clone());
let v_values = cell(t2_bound[1].clone());
let v_line = cell(t2_bound[2].clone());
let v_self = cell(self_value.clone());
let v_accumulated = cell(v_unbound());
let v_alpha = cell(v_unbound());
let v_averages = cell(v_unbound());
let v_below = cell(v_unbound());
let v_bins = cell(v_unbound());
let v_bits = cell(v_unbound());
let v_bottom = cell(v_unbound());
let v_bounds = cell(v_unbound());
let v_center = cell(v_unbound());
let v_competition = cell(v_unbound());
let v_concentration = cell(v_unbound());
let v_count = cell(v_unbound());
let v_counts = cell(v_unbound());
let v_cumulative = cell(v_unbound());
let v_current = cell(v_unbound());
let v_cut = cell(v_unbound());
let v_denominator = cell(v_unbound());
let v_dense = cell(v_unbound());
let v_deviation = cell(v_unbound());
let v_deviations = cell(v_unbound());
let v_differences = cell(v_unbound());
let v_distinct = cell(v_unbound());
let v_divisor = cell(v_unbound());
let v_end = cell(v_unbound());
let v_entropy = cell(v_unbound());
let v_epsilon = cell(v_unbound());
let v_equal = cell(v_unbound());
let v_equivalent = cell(v_unbound());
let v_exponent = cell(v_unbound());
let v_first = cell(v_unbound());
let v_half = cell(v_unbound());
let v_high = cell(v_unbound());
let v_highest = cell(v_unbound());
let v_index = cell(v_unbound());
let v_item = cell(v_unbound());
let v_kept = cell(v_unbound());
let v_lag = cell(v_unbound());
let v_low = cell(v_unbound());
let v_mad = cell(v_unbound());
let v_mean = cell(v_unbound());
let v_medians = cell(v_unbound());
let v_mode = cell(v_unbound());
let v_moment = cell(v_unbound());
let v_ninetieth = cell(v_unbound());
let v_numerator = cell(v_unbound());
let v_order = cell(v_unbound());
let v_ordered = cell(v_unbound());
let v_part = cell(v_unbound());
let v_parts = cell(v_unbound());
let v_percent = cell(v_unbound());
let v_percents = cell(v_unbound());
let v_position = cell(v_unbound());
let v_rank = cell(v_unbound());
let v_ratio = cell(v_unbound());
let v_result = cell(v_unbound());
let v_sample = cell(v_unbound());
let v_scale = cell(v_unbound());
let v_share = cell(v_unbound());
let v_shares = cell(v_unbound());
let v_spread = cell(v_unbound());
let v_squared = cell(v_unbound());
let v_start = cell(v_unbound());
let v_target = cell(v_unbound());
let v_tenth = cell(v_unbound());
let v_third = cell(v_unbound());
let v_total = cell(v_unbound());
let v_total_weight = cell(v_unbound());
let v_value = cell(v_unbound());
let v_variance = cell(v_unbound());
let v_weight = cell(v_unbound());
let v_weighted = cell(v_unbound());
let v_weighted_mean = cell(v_unbound());
let v_weighted_variance = cell(v_unbound());
let v_weights = cell(v_unbound());
let v_width = cell(v_unbound());
let v_window = cell(v_unbound());
let v_winners = cell(v_unbound());
py_run_func({ let v_accumulated = v_accumulated.clone(); let v_alpha = v_alpha.clone(); let v_averages = v_averages.clone(); let v_below = v_below.clone(); let v_bins = v_bins.clone(); let v_bits = v_bits.clone(); let v_bottom = v_bottom.clone(); let v_bounds = v_bounds.clone(); let v_center = v_center.clone(); let v_competition = v_competition.clone(); let v_concentration = v_concentration.clone(); let v_count = v_count.clone(); let v_counts = v_counts.clone(); let v_cumulative = v_cumulative.clone(); let v_current = v_current.clone(); let v_cut = v_cut.clone(); let v_denominator = v_denominator.clone(); let v_dense = v_dense.clone(); let v_deviation = v_deviation.clone(); let v_deviations = v_deviations.clone(); let v_differences = v_differences.clone(); let v_distinct = v_distinct.clone(); let v_divisor = v_divisor.clone(); let v_end = v_end.clone(); let v_entropy = v_entropy.clone(); let v_epsilon = v_epsilon.clone(); let v_equal = v_equal.clone(); let v_equivalent = v_equivalent.clone(); let v_exponent = v_exponent.clone(); let v_first = v_first.clone(); let v_half = v_half.clone(); let v_high = v_high.clone(); let v_highest = v_highest.clone(); let v_index = v_index.clone(); let v_item = v_item.clone(); let v_kept = v_kept.clone(); let v_lag = v_lag.clone(); let v_line = v_line.clone(); let v_low = v_low.clone(); let v_mad = v_mad.clone(); let v_mean = v_mean.clone(); let v_medians = v_medians.clone(); let v_mode = v_mode.clone(); let v_moment = v_moment.clone(); let v_name = v_name.clone(); let v_ninetieth = v_ninetieth.clone(); let v_numerator = v_numerator.clone(); let v_order = v_order.clone(); let v_ordered = v_ordered.clone(); let v_part = v_part.clone(); let v_parts = v_parts.clone(); let v_percent = v_percent.clone(); let v_percents = v_percents.clone(); let v_position = v_position.clone(); let v_rank = v_rank.clone(); let v_ratio = v_ratio.clone(); let v_result = v_result.clone(); let v_sample = v_sample.clone(); let v_scale = v_scale.clone(); let v_self = v_self.clone(); let v_share = v_share.clone(); let v_shares = v_shares.clone(); let v_spread = v_spread.clone(); let v_squared = v_squared.clone(); let v_start = v_start.clone(); let v_target = v_target.clone(); let v_tenth = v_tenth.clone(); let v_third = v_third.clone(); let v_total = v_total.clone(); let v_total_weight = v_total_weight.clone(); let v_value = v_value.clone(); let v_values = v_values.clone(); let v_variance = v_variance.clone(); let v_weight = v_weight.clone(); let v_weighted = v_weighted.clone(); let v_weighted_mean = v_weighted_mean.clone(); let v_weighted_variance = v_weighted_variance.clone(); let v_weights = v_weights.clone(); let v_width = v_width.clone(); let v_window = v_window.clone(); let v_winners = v_winners.clone(); move || {
    cell_store(&v_target, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_numeric_list", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("mode"), v_str("modes")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_counts, py_dict_literal(vec![]));
        let t3_iter = py_iterate(&cell_load(&v_target, "target"));
        loop {
            let Some(t5_item) = py_iter_next(&t3_iter) else { break; };
            cell_store(&v_item, t5_item);
            py_set_item(&cell_load(&v_counts, "counts"), &cell_load(&v_item, "item"), &py_bin_op("+", &py_call_method_no_kw(&cell_load(&v_counts, "counts"), "get", &[cell_load(&v_item, "item"), v_int(0)]), &v_int(1)));
        }
        cell_store(&v_highest, py_call_no_kw(&py_builtin("max"), &[py_call_method_no_kw(&cell_load(&v_counts, "counts"), "values", &[])]));
        cell_store(&v_winners, py_call_no_kw(&py_builtin("sorted"), &[{ let v_counts = v_counts.clone(); let v_highest = v_highest.clone(); {
    let v_count = cell(v_unbound());
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_method_no_kw(&cell_load(&v_counts, "counts"), "items", &[])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t6_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_count = v_count.clone(); let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t6_pull = t6_pull.clone(); let v_counts = v_counts.clone(); let v_highest = v_highest.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t7_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t7_item) = t7_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t8_unpack = py_unpack(&t7_item, 2);
                cell_store(&v_value, t8_unpack[0].clone());
                cell_store(&v_count, t8_unpack[1].clone());
                if !(py_truthy(&v_bool(py_eq(&cell_load(&v_count, "count"), &cell_load(&v_highest, "highest"))))) { continue; }
                return Some(cell_load(&v_value, "value"));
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
        signal_return(py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("mode")))), { let v_winners = v_winners.clone(); move || py_subscript(&cell_load(&v_winners, "winners"), &v_int(0)) }, { let v_winners = v_winners.clone(); move || cell_load(&v_winners, "winners") }));
    }
    cell_store(&v_ordered, py_call_no_kw(&py_builtin("sorted"), &[cell_load(&v_target, "target")]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("minimum")))) {
        signal_return(py_subscript(&cell_load(&v_ordered, "ordered"), &v_int(0)));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("maximum")))) {
        signal_return(py_subscript(&cell_load(&v_ordered, "ordered"), &py_unary("-", &v_int(1))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("median")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_percentile_value", &[cell_load(&v_ordered, "ordered"), v_int(50), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("quartiles")))) {
        signal_return(v_list(vec![py_call_method_no_kw(&cell_load(&v_self, "self"), "_percentile_value", &[cell_load(&v_ordered, "ordered"), v_int(25), cell_load(&v_line, "line")]), py_call_method_no_kw(&cell_load(&v_self, "self"), "_percentile_value", &[cell_load(&v_ordered, "ordered"), v_int(50), cell_load(&v_line, "line")]), py_call_method_no_kw(&cell_load(&v_self, "self"), "_percentile_value", &[cell_load(&v_ordered, "ordered"), v_int(75), cell_load(&v_line, "line")])]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("percentile")))) {
        cell_store(&v_percent, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
        if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics._is_number"), "_is_number"), &[cell_load(&v_percent, "percent")]))), { let v_percent = v_percent.clone(); move || py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_percent, "percent"), py_builtin("float")]), { let v_percent = v_percent.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "isfinite", &[cell_load(&v_percent, "percent")]))) }) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": percentile の百分位は有限の数値で書いてください"]))]));
        }
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_percent, "percent"), &v_int(0))), { let v_percent = v_percent.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_percent, "percent"), &v_int(100))) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": percentile の百分位は 0 から 100 の間で書いてください"]))]));
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_percentile_value", &[cell_load(&v_ordered, "ordered"), cell_load(&v_percent, "percent"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("cumulative_average")))) {
        let t10_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_result = v_result.clone(); let v_total = v_total.clone(); let v_position = v_position.clone(); let v_item = v_item.clone(); let v_target = v_target.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); move || {
    cell_store(&v_result, v_list(vec![]));
    cell_store(&v_total, v_int(0));
    let t12_iter = py_iterate(&py_call(&py_builtin("enumerate"), &[cell_load(&v_target, "target")], &py_kwargs(vec![(Some("start"), v_int(1))])));
    loop {
        let Some(t14_item) = py_iter_next(&t12_iter) else { break; };
        let t15_unpack = py_unpack(&t14_item, 2);
        cell_store(&v_position, t15_unpack[0].clone());
        cell_store(&v_item, t15_unpack[1].clone());
        cell_store(&v_total, py_aug_assign("+", &cell_load(&v_total, "total"), &cell_load(&v_item, "item")));
        let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_bin_op("/", &cell_load(&v_total, "total"), &cell_load(&v_position, "position")), cell_load(&v_line, "line")])]);
    }
    signal_return(cell_load(&v_result, "result"));
} }));
        match t10_result {
            Ok(()) => {}
            Err(t11_exc) => {
                let t11_exc = match t11_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t16_matched = false;
                if !t16_matched && py_exc_matches(&t11_exc, &py_builtin("OverflowError")) {
                    t16_matched = true;
                    py_current_exc_push(t11_exc.clone());
                    let t17_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t17_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t16_matched {
                    py_raise_value(t11_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("cumulative_product"), v_str("cumulative_maximum"), v_str("cumulative_minimum"), v_str("successive_differences"), v_str("relative_frequencies")]), &cell_load(&v_name, "name")))) {
        let t19_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_name = v_name.clone(); let v_target = v_target.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); let v_counts = v_counts.clone(); let v_item = v_item.clone(); let v_result = v_result.clone(); let v_current = v_current.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("successive_differences")))) {
        signal_return({ let v_target = v_target.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); {
    let v_position = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t21_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &v_int(1))]));
    loop {
        let Some(t22_item) = py_iter_next(&t21_iter) else { break; };
        cell_store(&v_position, t22_item);
        items.push(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_bin_op("-", &py_subscript(&cell_load(&v_target, "target"), &py_bin_op("+", &cell_load(&v_position, "position"), &v_int(1))), &py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_position, "position"))), cell_load(&v_line, "line")]));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("relative_frequencies")))) {
        cell_store(&v_counts, py_dict_literal(vec![]));
        let t23_iter = py_iterate(&cell_load(&v_target, "target"));
        loop {
            let Some(t25_item) = py_iter_next(&t23_iter) else { break; };
            cell_store(&v_item, t25_item);
            py_set_item(&cell_load(&v_counts, "counts"), &cell_load(&v_item, "item"), &py_bin_op("+", &py_call_method_no_kw(&cell_load(&v_counts, "counts"), "get", &[cell_load(&v_item, "item"), v_int(0)]), &v_int(1)));
        }
        signal_return({ let v_counts = v_counts.clone(); let v_target = v_target.clone(); {
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t26_iter = py_iterate(&py_call_no_kw(&py_builtin("sorted"), &[cell_load(&v_counts, "counts")]));
    loop {
        let Some(t27_item) = py_iter_next(&t26_iter) else { break; };
        cell_store(&v_value, t27_item);
        items.push(v_list(vec![cell_load(&v_value, "value"), py_bin_op("/", &py_subscript(&cell_load(&v_counts, "counts"), &cell_load(&v_value, "value")), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]))]));
    }
    v_list(items)
} });
    }
    cell_store(&v_result, v_list(vec![]));
    cell_store(&v_current, py_subscript(&cell_load(&v_target, "target"), &v_int(0)));
    let t28_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t30_item) = py_iter_next(&t28_iter) else { break; };
        cell_store(&v_item, t30_item);
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("cumulative_product")))) {
            if py_truthy(&cell_load(&v_result, "result")) {
                cell_store(&v_current, py_bin_op("*", &cell_load(&v_current, "current"), &cell_load(&v_item, "item")));
            }
        } else {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("cumulative_maximum")))) {
                cell_store(&v_current, py_call_no_kw(&py_builtin("max"), &[cell_load(&v_current, "current"), cell_load(&v_item, "item")]));
            } else {
                cell_store(&v_current, py_call_no_kw(&py_builtin("min"), &[cell_load(&v_current, "current"), cell_load(&v_item, "item")]));
            }
        }
        let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[cell_load(&v_current, "current"), cell_load(&v_line, "line")])]);
    }
    signal_return(cell_load(&v_result, "result"));
} }));
        match t19_result {
            Ok(()) => {}
            Err(t20_exc) => {
                let t20_exc = match t20_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t31_matched = false;
                if !t31_matched && py_exc_matches(&t20_exc, &py_builtin("OverflowError")) {
                    t31_matched = true;
                    py_current_exc_push(t20_exc.clone());
                    let t32_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t32_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t31_matched {
                    py_raise_value(t20_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("five_number_summary"), v_str("quartile_deviation"), v_str("bowley_skewness")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_first, py_call_method_no_kw(&cell_load(&v_self, "self"), "_percentile_value", &[cell_load(&v_ordered, "ordered"), v_int(25), cell_load(&v_line, "line")]));
        cell_store(&v_center, py_call_method_no_kw(&cell_load(&v_self, "self"), "_percentile_value", &[cell_load(&v_ordered, "ordered"), v_int(50), cell_load(&v_line, "line")]));
        cell_store(&v_third, py_call_method_no_kw(&cell_load(&v_self, "self"), "_percentile_value", &[cell_load(&v_ordered, "ordered"), v_int(75), cell_load(&v_line, "line")]));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("five_number_summary")))) {
            signal_return(v_list(vec![py_subscript(&cell_load(&v_ordered, "ordered"), &v_int(0)), cell_load(&v_first, "first"), cell_load(&v_center, "center"), cell_load(&v_third, "third"), py_subscript(&cell_load(&v_ordered, "ordered"), &py_unary("-", &v_int(1)))]));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("quartile_deviation")))) {
            signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_bin_op("/", &py_bin_op("-", &cell_load(&v_third, "third"), &cell_load(&v_first, "first")), &v_int(2)), cell_load(&v_line, "line")]));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_third, "third"), &cell_load(&v_first, "first")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 四分位範囲が 0 のリストのbowley_skewness は求められません"]))]));
        }
        cell_store(&v_result, py_bin_op("/", &py_bin_op("-", &py_bin_op("+", &cell_load(&v_third, "third"), &cell_load(&v_first, "first")), &py_bin_op("*", &v_int(2), &cell_load(&v_center, "center"))), &py_bin_op("-", &cell_load(&v_third, "third"), &cell_load(&v_first, "first"))));
        signal_return(py_call_no_kw(&py_builtin("max"), &[py_unary("-", &v_float(1.0)), py_call_no_kw(&py_builtin("min"), &[v_float(1.0), py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[cell_load(&v_result, "result"), cell_load(&v_line, "line")])])]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("median_skewness")))) {
        let t34_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_mean = v_mean.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_squared = v_squared.clone(); let v_line = v_line.clone(); let v_center = v_center.clone(); let v_ordered = v_ordered.clone(); move || {
    cell_store(&v_mean, py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[cell_load(&v_target, "target")]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])));
    cell_store(&v_squared, py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_target = v_target.clone(); let v_mean = v_mean.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t36_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t36_pull = t36_pull.clone(); let v_target = v_target.clone(); let v_mean = v_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t37_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t37_item) = t37_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t37_item);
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
} }]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_squared, "squared"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 一定の値だけのリストのmedian_skewness は求められません"]))]));
    }
    cell_store(&v_center, py_call_method_no_kw(&cell_load(&v_self, "self"), "_percentile_value", &[cell_load(&v_ordered, "ordered"), v_int(50), cell_load(&v_line, "line")]));
    signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_bin_op("/", &py_bin_op("*", &v_int(3), &py_bin_op("-", &cell_load(&v_mean, "mean"), &cell_load(&v_center, "center"))), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "sqrt", &[cell_load(&v_squared, "squared")])), cell_load(&v_line, "line")]));
} }));
        match t34_result {
            Ok(()) => {}
            Err(t35_exc) => {
                let t35_exc = match t35_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t38_matched = false;
                if !t38_matched && py_exc_matches(&t35_exc, &py_builtin("OverflowError")) {
                    t38_matched = true;
                    py_current_exc_push(t35_exc.clone());
                    let t39_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t39_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t38_matched {
                    py_raise_value(t35_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("herfindahl_index"), v_str("simpson_diversity"), v_str("top_share"), v_str("bottom_share")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&py_call_no_kw(&py_builtin("any"), &[{ let v_target = v_target.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t40_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t40_pull = t40_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t41_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t41_item) = t41_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t41_item);
                return Some(v_bool(py_compare_op("<", &cell_load(&v_item, "item"), &v_int(0))));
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
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは0 以上の数値だけのリストです"]))]));
        }
        let t43_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_total = v_total.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_count = v_count.clone(); let v_values = v_values.clone(); let v_part = v_part.clone(); let v_ordered = v_ordered.clone(); let v_concentration = v_concentration.clone(); move || {
    cell_store(&v_total, py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[cell_load(&v_target, "target")]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_total, "total"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の合計は正の数値にしてください"]))]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("top_share"), v_str("bottom_share")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_count, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("個数")]));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(1))), { let v_count = v_count.clone(); let v_target = v_target.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_count, "count"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]))) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の個数は 1 以上で要素数以下にしてください"]))]));
        }
        cell_store(&v_part, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("top_share")))), { let v_ordered = v_ordered.clone(); let v_count = v_count.clone(); move || py_subscript(&cell_load(&v_ordered, "ordered"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_unary("-", &cell_load(&v_count, "count")), stop: v_none(), step: v_none() }))) }, { let v_ordered = v_ordered.clone(); let v_count = v_count.clone(); move || py_subscript(&cell_load(&v_ordered, "ordered"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_count, "count"), step: v_none() }))) }));
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[cell_load(&v_part, "part")]), &cell_load(&v_total, "total")), cell_load(&v_line, "line")]));
    }
    cell_store(&v_concentration, py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_target = v_target.clone(); let v_total = v_total.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t45_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t45_pull = t45_pull.clone(); let v_target = v_target.clone(); let v_total = v_total.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t46_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t46_item) = t46_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t46_item);
                return Some(py_bin_op("**", &py_bin_op("/", &cell_load(&v_item, "item"), &cell_load(&v_total, "total")), &v_int(2)));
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
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("herfindahl_index")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[cell_load(&v_concentration, "concentration"), cell_load(&v_line, "line")]));
    }
    signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_bin_op("-", &v_int(1), &cell_load(&v_concentration, "concentration")), cell_load(&v_line, "line")]));
} }));
        match t43_result {
            Ok(()) => {}
            Err(t44_exc) => {
                let t44_exc = match t44_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t47_matched = false;
                if !t47_matched && py_exc_matches(&t44_exc, &py_builtin("OverflowError")) {
                    t47_matched = true;
                    py_current_exc_push(t44_exc.clone());
                    let t48_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t48_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t47_matched {
                    py_raise_value(t44_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("minkowski_distance")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_minkowski_distance", &[cell_load(&v_target, "target"), py_subscript(&cell_load(&v_values, "values"), &v_int(1)), py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("linear_predict")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_linear_predict", &[cell_load(&v_target, "target"), py_subscript(&cell_load(&v_values, "values"), &v_int(1)), py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("covariance"), v_str("sample_covariance"), v_str("correlation"), v_str("linear_slope"), v_str("linear_intercept"), v_str("r_squared"), v_str("spearman_correlation"), v_str("kendall_tau"), v_str("mann_whitney_u"), v_str("cliffs_delta"), v_str("pooled_standard_deviation"), v_str("cohens_d"), v_str("hedges_g"), v_str("dot_product"), v_str("euclidean_distance"), v_str("manhattan_distance"), v_str("cosine_similarity"), v_str("glass_delta"), v_str("chebyshev_distance"), v_str("theil_sen_slope"), v_str("gamma_correlation"), v_str("kolmogorov_smirnov_statistic"), v_str("wasserstein_distance"), v_str("common_language_effect_size")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_paired_statistics", &[cell_load(&v_name, "name"), cell_load(&v_target, "target"), py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("value_range")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_bin_op("-", &py_subscript(&cell_load(&v_ordered, "ordered"), &py_unary("-", &v_int(1))), &py_subscript(&cell_load(&v_ordered, "ordered"), &v_int(0))), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("interquartile_range")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_bin_op("-", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_percentile_value", &[cell_load(&v_ordered, "ordered"), v_int(75), cell_load(&v_line, "line")]), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_percentile_value", &[cell_load(&v_ordered, "ordered"), v_int(25), cell_load(&v_line, "line")])), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("deciles")))) {
        signal_return({ let v_self = v_self.clone(); let v_ordered = v_ordered.clone(); let v_line = v_line.clone(); {
    let v_percent = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t49_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(10), v_int(100), v_int(10)]));
    loop {
        let Some(t50_item) = py_iter_next(&t49_iter) else { break; };
        cell_store(&v_percent, t50_item);
        items.push(py_call_method_no_kw(&cell_load(&v_self, "self"), "_percentile_value", &[cell_load(&v_ordered, "ordered"), cell_load(&v_percent, "percent"), cell_load(&v_line, "line")]));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("quintiles")))) {
        signal_return({ let v_self = v_self.clone(); let v_ordered = v_ordered.clone(); let v_line = v_line.clone(); {
    let v_percent = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t51_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(20), v_int(100), v_int(20)]));
    loop {
        let Some(t52_item) = py_iter_next(&t51_iter) else { break; };
        cell_store(&v_percent, t52_item);
        items.push(py_call_method_no_kw(&cell_load(&v_self, "self"), "_percentile_value", &[cell_load(&v_ordered, "ordered"), cell_load(&v_percent, "percent"), cell_load(&v_line, "line")]));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("midrange")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_bin_op("/", &py_bin_op("+", &py_subscript(&cell_load(&v_ordered, "ordered"), &v_int(0)), &py_subscript(&cell_load(&v_ordered, "ordered"), &py_unary("-", &v_int(1)))), &v_int(2)), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("midhinge"), v_str("trimean"), v_str("iqr_outliers")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_first, py_call_method_no_kw(&cell_load(&v_self, "self"), "_percentile_value", &[cell_load(&v_ordered, "ordered"), v_int(25), cell_load(&v_line, "line")]));
        cell_store(&v_third, py_call_method_no_kw(&cell_load(&v_self, "self"), "_percentile_value", &[cell_load(&v_ordered, "ordered"), v_int(75), cell_load(&v_line, "line")]));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("midhinge")))) {
            signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_bin_op("/", &py_bin_op("+", &cell_load(&v_first, "first"), &cell_load(&v_third, "third")), &v_int(2)), cell_load(&v_line, "line")]));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("trimean")))) {
            cell_store(&v_center, py_call_method_no_kw(&cell_load(&v_self, "self"), "_percentile_value", &[cell_load(&v_ordered, "ordered"), v_int(50), cell_load(&v_line, "line")]));
            signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_bin_op("/", &py_bin_op("+", &py_bin_op("+", &cell_load(&v_first, "first"), &py_bin_op("*", &v_int(2), &cell_load(&v_center, "center"))), &cell_load(&v_third, "third")), &v_int(4)), cell_load(&v_line, "line")]));
        }
        cell_store(&v_spread, py_bin_op("-", &cell_load(&v_third, "third"), &cell_load(&v_first, "first")));
        signal_return({ let v_target = v_target.clone(); let v_first = v_first.clone(); let v_spread = v_spread.clone(); let v_third = v_third.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t53_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t54_item) = py_iter_next(&t53_iter) else { break; };
        cell_store(&v_item, t54_item);
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_item, "item"), &py_bin_op("-", &cell_load(&v_first, "first"), &py_bin_op("*", &v_float(1.5), &cell_load(&v_spread, "spread"))))), { let v_item = v_item.clone(); let v_third = v_third.clone(); let v_spread = v_spread.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_item, "item"), &py_bin_op("+", &cell_load(&v_third, "third"), &py_bin_op("*", &v_float(1.5), &cell_load(&v_spread, "spread"))))) })) {
            items.push(cell_load(&v_item, "item"));
        }
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("ranks"), v_str("dense_ranks"), v_str("competition_ranks")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("ranks")))) {
            signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_average_ranks", &[cell_load(&v_target, "target")]));
        }
        cell_store(&v_distinct, py_call_no_kw(&py_builtin("sorted"), &[py_call_no_kw(&py_builtin("set"), &[cell_load(&v_target, "target")])]));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("dense_ranks")))) {
            cell_store(&v_dense, { let v_distinct = v_distinct.clone(); {
    let v_position = cell(v_unbound());
    let v_value = cell(v_unbound());
    let result = v_dict();
    let t55_iter = py_iterate(&py_call_no_kw(&py_builtin("enumerate"), &[cell_load(&v_distinct, "distinct")]));
    loop {
        let Some(t56_item) = py_iter_next(&t55_iter) else { break; };
        let t57_unpack = py_unpack(&t56_item, 2);
        cell_store(&v_position, t57_unpack[0].clone());
        cell_store(&v_value, t57_unpack[1].clone());
        py_dict_set(&result, &cell_load(&v_value, "value"), &py_bin_op("+", &cell_load(&v_position, "position"), &v_int(1)));
    }
    result
} });
            signal_return({ let v_target = v_target.clone(); let v_dense = v_dense.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t58_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t59_item) = py_iter_next(&t58_iter) else { break; };
        cell_store(&v_item, t59_item);
        items.push(py_subscript(&cell_load(&v_dense, "dense"), &cell_load(&v_item, "item")));
    }
    v_list(items)
} });
        }
        cell_store(&v_competition, { let v_distinct = v_distinct.clone(); let v_target = v_target.clone(); {
    let v_value = cell(v_unbound());
    let result = v_dict();
    let t60_iter = py_iterate(&cell_load(&v_distinct, "distinct"));
    loop {
        let Some(t61_item) = py_iter_next(&t60_iter) else { break; };
        cell_store(&v_value, t61_item);
        py_dict_set(&result, &cell_load(&v_value, "value"), &py_bin_op("+", &v_int(1), &py_call_no_kw(&py_builtin("sum"), &[{ let v_target = v_target.clone(); let v_value = v_value.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t62_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t62_pull = t62_pull.clone(); let v_target = v_target.clone(); let v_value = v_value.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t63_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t63_item) = t63_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t63_item);
                if !(py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_item, "item"), &cell_load(&v_value, "value"))))) { continue; }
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
} });
        signal_return({ let v_target = v_target.clone(); let v_competition = v_competition.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t64_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t65_item) = py_iter_next(&t64_iter) else { break; };
        cell_store(&v_item, t65_item);
        items.push(py_subscript(&cell_load(&v_competition, "competition"), &cell_load(&v_item, "item")));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("percentile_rank")))) {
        cell_store(&v_value, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
        if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics._is_number"), "_is_number"), &[cell_load(&v_value, "value")]))), { let v_value = v_value.clone(); move || py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("float")]), { let v_value = v_value.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "isfinite", &[cell_load(&v_value, "value")]))) }) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": percentile_rank の値は有限の数値で書いてください"]))]));
        }
        cell_store(&v_below, py_call_no_kw(&py_builtin("sum"), &[{ let v_target = v_target.clone(); let v_value = v_value.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t66_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t66_pull = t66_pull.clone(); let v_target = v_target.clone(); let v_value = v_value.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t67_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t67_item) = t67_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t67_item);
                if !(py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_item, "item"), &cell_load(&v_value, "value"))))) { continue; }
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
} }]));
        cell_store(&v_equal, py_call_no_kw(&py_builtin("sum"), &[{ let v_target = v_target.clone(); let v_value = v_value.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t68_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t68_pull = t68_pull.clone(); let v_target = v_target.clone(); let v_value = v_value.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t69_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t69_item) = t69_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t69_item);
                if !(py_truthy(&v_bool(py_eq(&cell_load(&v_item, "item"), &cell_load(&v_value, "value"))))) { continue; }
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
} }]));
        signal_return(py_bin_op("*", &py_bin_op("/", &py_bin_op("+", &cell_load(&v_below, "below"), &py_bin_op("/", &cell_load(&v_equal, "equal"), &v_int(2))), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])), &v_int(100)));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("skewness"), v_str("excess_kurtosis"), v_str("z_scores")]), &cell_load(&v_name, "name")))) {
        let t71_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_mean = v_mean.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_squared = v_squared.clone(); move || {
    cell_store(&v_mean, py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[cell_load(&v_target, "target")]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])));
    cell_store(&v_squared, py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_target = v_target.clone(); let v_mean = v_mean.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t73_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t73_pull = t73_pull.clone(); let v_target = v_target.clone(); let v_mean = v_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t74_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t74_item) = t74_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t74_item);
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
} }]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])));
} }));
        match t71_result {
            Ok(()) => {}
            Err(t72_exc) => {
                let t72_exc = match t72_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t75_matched = false;
                if !t75_matched && py_exc_matches(&t72_exc, &py_builtin("OverflowError")) {
                    t75_matched = true;
                    py_current_exc_push(t72_exc.clone());
                    let t76_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t76_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t75_matched {
                    py_raise_value(t72_exc);
                }
            }
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("z_scores")))) {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_squared, "squared"), &v_int(0)))) {
                signal_return(py_bin_op("*", &v_list(vec![v_float(0.0)]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])));
            }
            cell_store(&v_deviation, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "sqrt", &[cell_load(&v_squared, "squared")]));
            signal_return({ let v_target = v_target.clone(); let v_self = v_self.clone(); let v_mean = v_mean.clone(); let v_deviation = v_deviation.clone(); let v_line = v_line.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t77_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t78_item) = py_iter_next(&t77_iter) else { break; };
        cell_store(&v_item, t78_item);
        items.push(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_bin_op("/", &py_bin_op("-", &cell_load(&v_item, "item"), &cell_load(&v_mean, "mean")), &cell_load(&v_deviation, "deviation")), cell_load(&v_line, "line")]));
    }
    v_list(items)
} });
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_squared, "squared"), &v_int(0)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 一定の値だけのリストの", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), "は求められません"]))]));
        }
        let t80_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_name = v_name.clone(); let v_moment = v_moment.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_mean = v_mean.clone(); let v_squared = v_squared.clone(); let v_line = v_line.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("skewness")))) {
        cell_store(&v_moment, py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_target = v_target.clone(); let v_mean = v_mean.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t82_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t82_pull = t82_pull.clone(); let v_target = v_target.clone(); let v_mean = v_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t83_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t83_item) = t83_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t83_item);
                return Some(py_bin_op("**", &py_bin_op("-", &cell_load(&v_item, "item"), &cell_load(&v_mean, "mean")), &v_int(3)));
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
} }]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])));
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_bin_op("/", &cell_load(&v_moment, "moment"), &py_bin_op("**", &cell_load(&v_squared, "squared"), &v_float(1.5))), cell_load(&v_line, "line")]));
    }
    cell_store(&v_moment, py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_target = v_target.clone(); let v_mean = v_mean.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t84_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t84_pull = t84_pull.clone(); let v_target = v_target.clone(); let v_mean = v_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t85_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t85_item) = t85_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t85_item);
                return Some(py_bin_op("**", &py_bin_op("-", &cell_load(&v_item, "item"), &cell_load(&v_mean, "mean")), &v_int(4)));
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
} }]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])));
    signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_bin_op("-", &py_bin_op("/", &cell_load(&v_moment, "moment"), &py_bin_op("**", &cell_load(&v_squared, "squared"), &v_int(2))), &v_int(3)), cell_load(&v_line, "line")]));
} }));
        match t80_result {
            Ok(()) => {}
            Err(t81_exc) => {
                let t81_exc = match t81_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t86_matched = false;
                if !t86_matched && py_exc_matches(&t81_exc, &py_builtin("OverflowError")) {
                    t86_matched = true;
                    py_current_exc_push(t81_exc.clone());
                    let t87_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t87_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t86_matched {
                    py_raise_value(t81_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("rolling_sum"), v_str("rolling_minimum"), v_str("rolling_maximum"), v_str("rolling_median")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_window, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("窓の大きさ")]));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_window, "window"), &v_int(1))), { let v_window = v_window.clone(); let v_target = v_target.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_window, "window"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]))) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の窓の大きさは 1 以上で要素数以下にしてください"]))]));
        }
        let t89_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_result = v_result.clone(); let v_start = v_start.clone(); let v_target = v_target.clone(); let v_window = v_window.clone(); let v_part = v_part.clone(); let v_name = v_name.clone(); let v_value = v_value.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); move || {
    cell_store(&v_result, v_list(vec![]));
    let t91_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[py_bin_op("+", &py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &cell_load(&v_window, "window")), &v_int(1))]));
    loop {
        let Some(t93_item) = py_iter_next(&t91_iter) else { break; };
        cell_store(&v_start, t93_item);
        cell_store(&v_part, py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_start, "start"), &cell_load(&v_window, "window")), step: v_none() }))));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("rolling_sum")))) {
            cell_store(&v_value, py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[cell_load(&v_part, "part")]));
        } else {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("rolling_minimum")))) {
                cell_store(&v_value, py_call_no_kw(&py_builtin("min"), &[cell_load(&v_part, "part")]));
            } else {
                if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("rolling_maximum")))) {
                    cell_store(&v_value, py_call_no_kw(&py_builtin("max"), &[cell_load(&v_part, "part")]));
                } else {
                    cell_store(&v_value, py_call_method_no_kw(&cell_load(&v_self, "self"), "_percentile_value", &[py_call_no_kw(&py_builtin("sorted"), &[cell_load(&v_part, "part")]), v_int(50), cell_load(&v_line, "line")]));
                }
            }
        }
        let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[cell_load(&v_value, "value"), cell_load(&v_line, "line")])]);
    }
    signal_return(cell_load(&v_result, "result"));
} }));
        match t89_result {
            Ok(()) => {}
            Err(t90_exc) => {
                let t90_exc = match t90_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t94_matched = false;
                if !t94_matched && py_exc_matches(&t90_exc, &py_builtin("OverflowError")) {
                    t94_matched = true;
                    py_current_exc_push(t90_exc.clone());
                    let t95_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t95_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t94_matched {
                    py_raise_value(t90_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("quantiles")))) {
        cell_store(&v_parts, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("分ける数")]));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_parts, "parts"), &v_int(2))), { let v_parts = v_parts.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_parts, "parts"), &v_int(10000))) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": quantiles の分ける数は 2 から 10000 までの整数で書いてください"]))]));
        }
        signal_return({ let v_parts = v_parts.clone(); let v_self = v_self.clone(); let v_ordered = v_ordered.clone(); let v_line = v_line.clone(); {
    let v_position = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t96_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(1), cell_load(&v_parts, "parts")]));
    loop {
        let Some(t97_item) = py_iter_next(&t96_iter) else { break; };
        cell_store(&v_position, t97_item);
        items.push(py_call_method_no_kw(&cell_load(&v_self, "self"), "_percentile_value", &[cell_load(&v_ordered, "ordered"), py_bin_op("/", &py_bin_op("*", &v_int(100), &cell_load(&v_position, "position")), &cell_load(&v_parts, "parts")), cell_load(&v_line, "line")]));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("min_max_normalize")))) {
        cell_store(&v_low, py_subscript(&cell_load(&v_ordered, "ordered"), &v_int(0)));
        cell_store(&v_spread, py_bin_op("-", &py_subscript(&cell_load(&v_ordered, "ordered"), &py_unary("-", &v_int(1))), &cell_load(&v_low, "low")));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_spread, "spread"), &v_int(0)))) {
            signal_return(py_bin_op("*", &v_list(vec![v_float(0.0)]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])));
        }
        let t99_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_target = v_target.clone(); let v_self = v_self.clone(); let v_low = v_low.clone(); let v_spread = v_spread.clone(); let v_line = v_line.clone(); move || {
    signal_return({ let v_target = v_target.clone(); let v_self = v_self.clone(); let v_low = v_low.clone(); let v_spread = v_spread.clone(); let v_line = v_line.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t101_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t102_item) = py_iter_next(&t101_iter) else { break; };
        cell_store(&v_item, t102_item);
        items.push(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_bin_op("/", &py_bin_op("-", &cell_load(&v_item, "item"), &cell_load(&v_low, "low")), &cell_load(&v_spread, "spread")), cell_load(&v_line, "line")]));
    }
    v_list(items)
} });
} }));
        match t99_result {
            Ok(()) => {}
            Err(t100_exc) => {
                let t100_exc = match t100_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t103_matched = false;
                if !t103_matched && py_exc_matches(&t100_exc, &py_builtin("OverflowError")) {
                    t103_matched = true;
                    py_current_exc_push(t100_exc.clone());
                    let t104_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t104_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t103_matched {
                    py_raise_value(t100_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("robust_z_scores")))) {
        cell_store(&v_center, py_call_method_no_kw(&cell_load(&v_self, "self"), "_percentile_value", &[cell_load(&v_ordered, "ordered"), v_int(50), cell_load(&v_line, "line")]));
        cell_store(&v_deviations, py_call_no_kw(&py_builtin("sorted"), &[{ let v_target = v_target.clone(); let v_center = v_center.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t105_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t105_pull = t105_pull.clone(); let v_target = v_target.clone(); let v_center = v_center.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t106_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t106_item) = t106_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t106_item);
                return Some(py_call_no_kw(&py_builtin("abs"), &[py_bin_op("-", &cell_load(&v_item, "item"), &cell_load(&v_center, "center"))]));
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
        cell_store(&v_scale, py_bin_op("*", &v_float(1.4826), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_percentile_value", &[cell_load(&v_deviations, "deviations"), v_int(50), cell_load(&v_line, "line")])));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_scale, "scale"), &v_int(0)))) {
            if py_truthy(&py_call_no_kw(&py_builtin("all"), &[{ let v_target = v_target.clone(); let v_center = v_center.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t107_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t107_pull = t107_pull.clone(); let v_target = v_target.clone(); let v_center = v_center.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t108_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t108_item) = t108_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t108_item);
                return Some(v_bool(py_eq(&cell_load(&v_item, "item"), &cell_load(&v_center, "center"))));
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
                signal_return(py_bin_op("*", &v_list(vec![v_float(0.0)]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])));
            }
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 中央絶対偏差が 0 のリストのrobust_z_scores は求められません"]))]));
        }
        let t110_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_target = v_target.clone(); let v_self = v_self.clone(); let v_center = v_center.clone(); let v_scale = v_scale.clone(); let v_line = v_line.clone(); move || {
    signal_return({ let v_target = v_target.clone(); let v_self = v_self.clone(); let v_center = v_center.clone(); let v_scale = v_scale.clone(); let v_line = v_line.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t112_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t113_item) = py_iter_next(&t112_iter) else { break; };
        cell_store(&v_item, t113_item);
        items.push(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_bin_op("/", &py_bin_op("-", &cell_load(&v_item, "item"), &cell_load(&v_center, "center")), &cell_load(&v_scale, "scale")), cell_load(&v_line, "line")]));
    }
    v_list(items)
} });
} }));
        match t110_result {
            Ok(()) => {}
            Err(t111_exc) => {
                let t111_exc = match t111_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t114_matched = false;
                if !t114_matched && py_exc_matches(&t111_exc, &py_builtin("OverflowError")) {
                    t114_matched = true;
                    py_current_exc_push(t111_exc.clone());
                    let t115_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t115_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t114_matched {
                    py_raise_value(t111_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("quartile_coefficient_of_dispersion")))) {
        if py_truthy(&py_call_no_kw(&py_builtin("any"), &[{ let v_target = v_target.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t116_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t116_pull = t116_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t117_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t117_item) = t117_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t117_item);
                return Some(v_bool(py_compare_op("<", &cell_load(&v_item, "item"), &v_int(0))));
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
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは0 以上の数値だけのリストです"]))]));
        }
        cell_store(&v_first, py_call_method_no_kw(&cell_load(&v_self, "self"), "_percentile_value", &[cell_load(&v_ordered, "ordered"), v_int(25), cell_load(&v_line, "line")]));
        cell_store(&v_third, py_call_method_no_kw(&cell_load(&v_self, "self"), "_percentile_value", &[cell_load(&v_ordered, "ordered"), v_int(75), cell_load(&v_line, "line")]));
        if py_truthy(&v_bool(py_eq(&py_bin_op("+", &cell_load(&v_first, "first"), &cell_load(&v_third, "third")), &v_int(0)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 第 1・第 3 四分位数がどちらも 0 のリストのquartile_coefficient_of_dispersion は求められません"]))]));
        }
        cell_store(&v_result, py_bin_op("/", &py_bin_op("-", &cell_load(&v_third, "third"), &cell_load(&v_first, "first")), &py_bin_op("+", &cell_load(&v_third, "third"), &cell_load(&v_first, "first"))));
        signal_return(py_call_no_kw(&py_builtin("max"), &[v_float(0.0), py_call_no_kw(&py_builtin("min"), &[v_float(1.0), py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[cell_load(&v_result, "result"), cell_load(&v_line, "line")])])]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("mean_difference")))) {
        if py_truthy(&v_bool(py_compare_op(">", &py_bin_op("//", &py_bin_op("*", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &v_int(1))), &v_int(2)), &v_int(1000000)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": mean_difference の要素数が多すぎます"]))]));
        }
        let t119_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_total = v_total.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_line = v_line.clone(); move || {
    cell_store(&v_total, py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_target = v_target.clone(); {
    let v_first = cell(v_unbound());
    let v_second = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    let it1: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active1: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_no_kw(&py_builtin("range"), &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t121_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_first = v_first.clone(); let v_second = v_second.clone(); let it0 = it0.clone(); let it1 = it1.clone(); let inner_active0 = inner_active0.clone(); let inner_active1 = inner_active1.clone(); let t121_pull = t121_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                if inner_active0.get() {
                    let t122_value = t121_pull.borrow().as_ref().unwrap().clone()(1);
                    if t122_value.is_some() { return t122_value; }
                    inner_active0.set(false);
                }
                let t123_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t123_item) = t123_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_first, t123_item);
                inner_active0.set(true);
                let t124_value = t121_pull.borrow().as_ref().unwrap().clone()(1);
                if t124_value.is_some() { return t124_value; }
                inner_active0.set(false);
            }
        }
        1 => {
            loop {
                if it1.borrow().is_none() {
                    *it1.borrow_mut() = Some(py_iterate(&py_call_no_kw(&py_builtin("range"), &[py_bin_op("+", &cell_load(&v_first, "first"), &v_int(1)), py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])])));
                }
                let t125_item = { let iter_value = it1.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t125_item) = t125_item else {
                    *it1.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_second, t125_item);
                return Some(py_call_no_kw(&py_builtin("abs"), &[py_bin_op("-", &py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_first, "first")), &py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_second, "second")))]));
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
    signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_bin_op("/", &py_bin_op("*", &v_int(2), &cell_load(&v_total, "total")), &py_bin_op("**", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &v_int(2))), cell_load(&v_line, "line")]));
} }));
        match t119_result {
            Ok(()) => {}
            Err(t120_exc) => {
                let t120_exc = match t120_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t126_matched = false;
                if !t126_matched && py_exc_matches(&t120_exc, &py_builtin("OverflowError")) {
                    t126_matched = true;
                    py_current_exc_push(t120_exc.clone());
                    let t127_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t127_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t126_matched {
                    py_raise_value(t120_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("power_mean")))) {
        cell_store(&v_exponent, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
        if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics._is_number"), "_is_number"), &[cell_load(&v_exponent, "exponent")]))), { let v_exponent = v_exponent.clone(); move || py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_exponent, "exponent"), py_builtin("float")]), { let v_exponent = v_exponent.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "isfinite", &[cell_load(&v_exponent, "exponent")]))) }) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": power_mean の指数は有限の数値で書いてください"]))]));
        }
        if py_truthy(&py_call_no_kw(&py_builtin("any"), &[{ let v_target = v_target.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t128_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t128_pull = t128_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t129_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t129_item) = t129_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t129_item);
                return Some(v_bool(py_compare_op("<", &cell_load(&v_item, "item"), &v_int(0))));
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
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": power_mean できるのは0 以上の数値だけのリストです"]))]));
        }
        if py_truthy(&py_and(&v_bool(py_compare_op("<=", &cell_load(&v_exponent, "exponent"), &v_int(0))), { let v_target = v_target.clone(); move || py_call_no_kw(&py_builtin("any"), &[{ let v_target = v_target.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t130_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t130_pull = t130_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t131_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t131_item) = t131_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t131_item);
                return Some(v_bool(py_eq(&cell_load(&v_item, "item"), &v_int(0))));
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
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 指数が 0 以下の power_mean には 0 を含められません"]))]));
        }
        let t133_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_exponent = v_exponent.clone(); let v_result = v_result.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_line = v_line.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_exponent, "exponent"), &v_int(0)))) {
        cell_store(&v_result, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "exp", &[py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_target = v_target.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t135_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t135_pull = t135_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t136_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t136_item) = t136_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t136_item);
                return Some(py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "log", &[cell_load(&v_item, "item")]));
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
} }]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]))]));
    } else {
        cell_store(&v_result, py_bin_op("**", &py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_target = v_target.clone(); let v_exponent = v_exponent.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t137_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t137_pull = t137_pull.clone(); let v_target = v_target.clone(); let v_exponent = v_exponent.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t138_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t138_item) = t138_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t138_item);
                return Some(py_bin_op("**", &cell_load(&v_item, "item"), &cell_load(&v_exponent, "exponent")));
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
} }]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])), &py_bin_op("/", &v_int(1), &cell_load(&v_exponent, "exponent"))));
    }
    signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[cell_load(&v_result, "result"), cell_load(&v_line, "line")]));
} }));
        match t133_result {
            Ok(()) => {}
            Err(t134_exc) => {
                let t134_exc = match t134_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t139_matched = false;
                if !t139_matched && py_exc_matches(&t134_exc, &py_builtin("OverflowError")) {
                    t139_matched = true;
                    py_current_exc_push(t134_exc.clone());
                    let t140_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t140_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t139_matched {
                    py_raise_value(t134_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("contraharmonic_mean")))) {
        if py_truthy(&py_call_no_kw(&py_builtin("any"), &[{ let v_target = v_target.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t141_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t141_pull = t141_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t142_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t142_item) = t142_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t142_item);
                return Some(v_bool(py_compare_op("<", &cell_load(&v_item, "item"), &v_int(0))));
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
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": contraharmonic_mean できるのは 0 以上の数値だけのリストです"]))]));
        }
        let t144_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_total = v_total.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_line = v_line.clone(); move || {
    cell_store(&v_total, py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[cell_load(&v_target, "target")]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_total, "total"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": contraharmonic_mean の合計は正の数値にしてください"]))]));
    }
    signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_target = v_target.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t146_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t146_pull = t146_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t147_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t147_item) = t147_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t147_item);
                return Some(py_bin_op("**", &cell_load(&v_item, "item"), &v_int(2)));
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
} }]), &cell_load(&v_total, "total")), cell_load(&v_line, "line")]));
} }));
        match t144_result {
            Ok(()) => {}
            Err(t145_exc) => {
                let t145_exc = match t145_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t148_matched = false;
                if !t148_matched && py_exc_matches(&t145_exc, &py_builtin("OverflowError")) {
                    t148_matched = true;
                    py_current_exc_push(t145_exc.clone());
                    let t149_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t149_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t148_matched {
                    py_raise_value(t145_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("interquartile_mean"), v_str("olympic_mean")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&py_and(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("olympic_mean"))), { let v_target = v_target.clone(); move || v_bool(py_compare_op("<", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &v_int(3))) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": olympic_mean には 3 個以上の数値が必要です"]))]));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("olympic_mean")))) {
            cell_store(&v_kept, py_subscript(&cell_load(&v_ordered, "ordered"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: py_unary("-", &v_int(1)), step: v_none() }))));
        } else {
            cell_store(&v_cut, py_bin_op("//", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_ordered, "ordered")]), &v_int(4)));
            cell_store(&v_kept, py_cond(py_truthy(&cell_load(&v_cut, "cut")), { let v_ordered = v_ordered.clone(); let v_cut = v_cut.clone(); move || py_subscript(&cell_load(&v_ordered, "ordered"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_cut, "cut"), stop: py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_ordered, "ordered")]), &cell_load(&v_cut, "cut")), step: v_none() }))) }, { let v_ordered = v_ordered.clone(); move || cell_load(&v_ordered, "ordered") }));
        }
        let t151_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_self = v_self.clone(); let v_kept = v_kept.clone(); let v_line = v_line.clone(); move || {
    signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[cell_load(&v_kept, "kept")]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_kept, "kept")])), cell_load(&v_line, "line")]));
} }));
        match t151_result {
            Ok(()) => {}
            Err(t152_exc) => {
                let t152_exc = match t152_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t153_matched = false;
                if !t153_matched && py_exc_matches(&t152_exc, &py_builtin("OverflowError")) {
                    t153_matched = true;
                    py_current_exc_push(t152_exc.clone());
                    let t154_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t154_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t153_matched {
                    py_raise_value(t152_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("octiles")))) {
        signal_return({ let v_self = v_self.clone(); let v_ordered = v_ordered.clone(); let v_line = v_line.clone(); {
    let v_percent = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t155_iter = py_iterate(&v_tuple(vec![v_float(12.5), v_int(25), v_float(37.5), v_int(50), v_float(62.5), v_int(75), v_float(87.5)]));
    loop {
        let Some(t156_item) = py_iter_next(&t155_iter) else { break; };
        cell_store(&v_percent, t156_item);
        items.push(py_call_method_no_kw(&cell_load(&v_self, "self"), "_percentile_value", &[cell_load(&v_ordered, "ordered"), cell_load(&v_percent, "percent"), cell_load(&v_line, "line")]));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("interdecile_range"), v_str("kelly_skewness"), v_str("moors_kurtosis")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_tenth, py_call_method_no_kw(&cell_load(&v_self, "self"), "_percentile_value", &[cell_load(&v_ordered, "ordered"), v_int(10), cell_load(&v_line, "line")]));
        cell_store(&v_ninetieth, py_call_method_no_kw(&cell_load(&v_self, "self"), "_percentile_value", &[cell_load(&v_ordered, "ordered"), v_int(90), cell_load(&v_line, "line")]));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("interdecile_range")))) {
            signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_bin_op("-", &cell_load(&v_ninetieth, "ninetieth"), &cell_load(&v_tenth, "tenth")), cell_load(&v_line, "line")]));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("kelly_skewness")))) {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_ninetieth, "ninetieth"), &cell_load(&v_tenth, "tenth")))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 第 1・第 9 十分位数が同じリストの kelly_skewness は求められません"]))]));
            }
            cell_store(&v_center, py_call_method_no_kw(&cell_load(&v_self, "self"), "_percentile_value", &[cell_load(&v_ordered, "ordered"), v_int(50), cell_load(&v_line, "line")]));
            cell_store(&v_result, py_bin_op("/", &py_bin_op("-", &py_bin_op("+", &cell_load(&v_ninetieth, "ninetieth"), &cell_load(&v_tenth, "tenth")), &py_bin_op("*", &v_int(2), &cell_load(&v_center, "center"))), &py_bin_op("-", &cell_load(&v_ninetieth, "ninetieth"), &cell_load(&v_tenth, "tenth"))));
            signal_return(py_call_no_kw(&py_builtin("max"), &[py_unary("-", &v_float(1.0)), py_call_no_kw(&py_builtin("min"), &[v_float(1.0), py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[cell_load(&v_result, "result"), cell_load(&v_line, "line")])])]));
        }
        cell_store(&v_first, py_call_method_no_kw(&cell_load(&v_self, "self"), "_percentile_value", &[cell_load(&v_ordered, "ordered"), v_int(25), cell_load(&v_line, "line")]));
        cell_store(&v_third, py_call_method_no_kw(&cell_load(&v_self, "self"), "_percentile_value", &[cell_load(&v_ordered, "ordered"), v_int(75), cell_load(&v_line, "line")]));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_third, "third"), &cell_load(&v_first, "first")))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 四分位範囲が 0 のリストのmoors_kurtosis は求められません"]))]));
        }
        cell_store(&v_result, py_bin_op("/", &py_bin_op("+", &py_bin_op("-", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_percentile_value", &[cell_load(&v_ordered, "ordered"), v_float(87.5), cell_load(&v_line, "line")]), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_percentile_value", &[cell_load(&v_ordered, "ordered"), v_float(62.5), cell_load(&v_line, "line")])), &py_bin_op("-", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_percentile_value", &[cell_load(&v_ordered, "ordered"), v_float(37.5), cell_load(&v_line, "line")]), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_percentile_value", &[cell_load(&v_ordered, "ordered"), v_float(12.5), cell_load(&v_line, "line")]))), &py_bin_op("-", &cell_load(&v_third, "third"), &cell_load(&v_first, "first"))));
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[cell_load(&v_result, "result"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("cumulative_frequencies")))) {
        cell_store(&v_counts, py_dict_literal(vec![]));
        let t157_iter = py_iterate(&cell_load(&v_target, "target"));
        loop {
            let Some(t159_item) = py_iter_next(&t157_iter) else { break; };
            cell_store(&v_item, t159_item);
            py_set_item(&cell_load(&v_counts, "counts"), &cell_load(&v_item, "item"), &py_bin_op("+", &py_call_method_no_kw(&cell_load(&v_counts, "counts"), "get", &[cell_load(&v_item, "item"), v_int(0)]), &v_int(1)));
        }
        cell_store(&v_result, v_list(vec![]));
        cell_store(&v_cumulative, v_int(0));
        let t160_iter = py_iterate(&py_call_no_kw(&py_builtin("sorted"), &[cell_load(&v_counts, "counts")]));
        loop {
            let Some(t162_item) = py_iter_next(&t160_iter) else { break; };
            cell_store(&v_value, t162_item);
            cell_store(&v_cumulative, py_aug_assign("+", &cell_load(&v_cumulative, "cumulative"), &py_subscript(&cell_load(&v_counts, "counts"), &cell_load(&v_value, "value"))));
            let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[v_list(vec![cell_load(&v_value, "value"), py_bin_op("/", &cell_load(&v_cumulative, "cumulative"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]))])]);
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("lorenz_curve")))) {
        if py_truthy(&py_call_no_kw(&py_builtin("any"), &[{ let v_target = v_target.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t163_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t163_pull = t163_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t164_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t164_item) = t164_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t164_item);
                return Some(v_bool(py_compare_op("<", &cell_load(&v_item, "item"), &v_int(0))));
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
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": lorenz_curve できるのは0 以上の数値だけのリストです"]))]));
        }
        let t166_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_total = v_total.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_line = v_line.clone(); let v_result = v_result.clone(); let v_cumulative = v_cumulative.clone(); let v_position = v_position.clone(); let v_item = v_item.clone(); let v_ordered = v_ordered.clone(); move || {
    cell_store(&v_total, py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[cell_load(&v_target, "target")]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_total, "total"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": lorenz_curve の合計は正の数値にしてください"]))]));
    }
    cell_store(&v_result, v_list(vec![v_list(vec![v_float(0.0), v_float(0.0)])]));
    cell_store(&v_cumulative, v_int(0));
    let t168_iter = py_iterate(&py_call(&py_builtin("enumerate"), &[cell_load(&v_ordered, "ordered")], &py_kwargs(vec![(Some("start"), v_int(1))])));
    loop {
        let Some(t170_item) = py_iter_next(&t168_iter) else { break; };
        let t171_unpack = py_unpack(&t170_item, 2);
        cell_store(&v_position, t171_unpack[0].clone());
        cell_store(&v_item, t171_unpack[1].clone());
        cell_store(&v_cumulative, py_aug_assign("+", &cell_load(&v_cumulative, "cumulative"), &cell_load(&v_item, "item")));
        let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[v_list(vec![py_bin_op("/", &cell_load(&v_position, "position"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])), py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_bin_op("/", &cell_load(&v_cumulative, "cumulative"), &cell_load(&v_total, "total")), cell_load(&v_line, "line")])])]);
    }
    signal_return(cell_load(&v_result, "result"));
} }));
        match t166_result {
            Ok(()) => {}
            Err(t167_exc) => {
                let t167_exc = match t167_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t172_matched = false;
                if !t172_matched && py_exc_matches(&t167_exc, &py_builtin("OverflowError")) {
                    t172_matched = true;
                    py_current_exc_push(t167_exc.clone());
                    let t173_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t173_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t172_matched {
                    py_raise_value(t167_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("frequency_table"), v_str("mode_count")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_counts, py_dict_literal(vec![]));
        let t174_iter = py_iterate(&cell_load(&v_target, "target"));
        loop {
            let Some(t176_item) = py_iter_next(&t174_iter) else { break; };
            cell_store(&v_item, t176_item);
            py_set_item(&cell_load(&v_counts, "counts"), &cell_load(&v_item, "item"), &py_bin_op("+", &py_call_method_no_kw(&cell_load(&v_counts, "counts"), "get", &[cell_load(&v_item, "item"), v_int(0)]), &v_int(1)));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("mode_count")))) {
            signal_return(py_call_no_kw(&py_builtin("max"), &[py_call_method_no_kw(&cell_load(&v_counts, "counts"), "values", &[])]));
        }
        signal_return({ let v_counts = v_counts.clone(); {
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t177_iter = py_iterate(&py_call_no_kw(&py_builtin("sorted"), &[cell_load(&v_counts, "counts")]));
    loop {
        let Some(t178_item) = py_iter_next(&t177_iter) else { break; };
        cell_store(&v_value, t178_item);
        items.push(v_list(vec![cell_load(&v_value, "value"), py_subscript(&cell_load(&v_counts, "counts"), &cell_load(&v_value, "value"))]));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("percentage_below"), v_str("percentage_above"), v_str("percentage_between")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_bounds, v_list(vec![]));
        let t179_iter = py_iterate(&py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))));
        loop {
            let Some(t181_item) = py_iter_next(&t179_iter) else { break; };
            cell_store(&v_value, t181_item);
            if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics._is_number"), "_is_number"), &[cell_load(&v_value, "value")]))), { let v_value = v_value.clone(); move || py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("float")]), { let v_value = v_value.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "isfinite", &[cell_load(&v_value, "value")]))) }) })) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の境界は有限の数値で書いてください"]))]));
            }
            let _ = py_call_method_no_kw(&cell_load(&v_bounds, "bounds"), "append", &[cell_load(&v_value, "value")]);
        }
        if py_truthy(&py_and(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("percentage_between"))), { let v_bounds = v_bounds.clone(); move || v_bool(py_compare_op(">", &py_subscript(&cell_load(&v_bounds, "bounds"), &v_int(0)), &py_subscript(&cell_load(&v_bounds, "bounds"), &v_int(1)))) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": percentage_between の下限は上限以下にしてください"]))]));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("percentage_below")))) {
            cell_store(&v_count, py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_target = v_target.clone(); let v_bounds = v_bounds.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t182_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t182_pull = t182_pull.clone(); let v_target = v_target.clone(); let v_bounds = v_bounds.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t183_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t183_item) = t183_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t183_item);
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
} }]));
        } else {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("percentage_above")))) {
                cell_store(&v_count, py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_target = v_target.clone(); let v_bounds = v_bounds.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t184_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t184_pull = t184_pull.clone(); let v_target = v_target.clone(); let v_bounds = v_bounds.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t185_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t185_item) = t185_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t185_item);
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
} }]));
            } else {
                cell_store(&v_count, py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_target = v_target.clone(); let v_bounds = v_bounds.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t186_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t186_pull = t186_pull.clone(); let v_target = v_target.clone(); let v_bounds = v_bounds.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t187_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t187_item) = t187_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t187_item);
                if !(py_truthy(&{
    let t188_cmp = py_subscript(&cell_load(&v_bounds, "bounds"), &v_int(0));
    let mut t189_cmp_result = true;
    let t190_cmp = if t189_cmp_result { cell_load(&v_item, "item") } else { v_none() };
    if t189_cmp_result && !py_compare_op("<=", &t188_cmp, &t190_cmp) { t189_cmp_result = false; }
    let t191_cmp = if t189_cmp_result { py_subscript(&cell_load(&v_bounds, "bounds"), &v_int(1)) } else { v_none() };
    if t189_cmp_result && !py_compare_op("<=", &t190_cmp, &t191_cmp) { t189_cmp_result = false; }
    v_bool(t189_cmp_result)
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
} }]));
            }
        }
        signal_return(py_bin_op("*", &py_bin_op("/", &cell_load(&v_count, "count"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])), &v_int(100)));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("trimmed_values"), v_str("winsorized_values")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_percent, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
        if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics._is_number"), "_is_number"), &[cell_load(&v_percent, "percent")]))), { let v_percent = v_percent.clone(); move || py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_percent, "percent"), py_builtin("float")]), { let v_percent = v_percent.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "isfinite", &[cell_load(&v_percent, "percent")]))) }) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の割合は有限の数値で書いてください"]))]));
        }
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_percent, "percent"), &v_int(0))), { let v_percent = v_percent.clone(); move || v_bool(py_compare_op(">=", &cell_load(&v_percent, "percent"), &v_int(50))) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の割合は 0 以上 50 未満で書いてください"]))]));
        }
        cell_store(&v_cut, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "floor", &[py_bin_op("/", &py_bin_op("*", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_ordered, "ordered")]), &cell_load(&v_percent, "percent")), &v_int(100))]));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("trimmed_values")))) {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_cut, "cut"), &v_int(0)))) {
                signal_return(py_call_no_kw(&py_builtin("list"), &[cell_load(&v_ordered, "ordered")]));
            }
            signal_return(py_subscript(&cell_load(&v_ordered, "ordered"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_cut, "cut"), stop: py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_ordered, "ordered")]), &cell_load(&v_cut, "cut")), step: v_none() }))));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_cut, "cut"), &v_int(0)))) {
            signal_return(py_call_no_kw(&py_builtin("list"), &[cell_load(&v_target, "target")]));
        }
        cell_store(&v_low, py_subscript(&cell_load(&v_ordered, "ordered"), &cell_load(&v_cut, "cut")));
        cell_store(&v_high, py_subscript(&cell_load(&v_ordered, "ordered"), &py_bin_op("-", &py_unary("-", &cell_load(&v_cut, "cut")), &v_int(1))));
        signal_return({ let v_target = v_target.clone(); let v_low = v_low.clone(); let v_high = v_high.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t192_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t193_item) = py_iter_next(&t192_iter) else { break; };
        cell_store(&v_item, t193_item);
        items.push(py_call_no_kw(&py_builtin("min"), &[py_call_no_kw(&py_builtin("max"), &[cell_load(&v_item, "item"), cell_load(&v_low, "low")]), cell_load(&v_high, "high")]));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("rolling_variance"), v_str("rolling_standard_deviation"), v_str("rolling_range")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_window, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("窓の大きさ")]));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_window, "window"), &v_int(1))), { let v_window = v_window.clone(); let v_target = v_target.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_window, "window"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]))) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の窓の大きさは 1 以上で要素数以下にしてください"]))]));
        }
        let t195_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_result = v_result.clone(); let v_start = v_start.clone(); let v_target = v_target.clone(); let v_window = v_window.clone(); let v_part = v_part.clone(); let v_name = v_name.clone(); let v_value = v_value.clone(); let v_mean = v_mean.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); move || {
    cell_store(&v_result, v_list(vec![]));
    let t197_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[py_bin_op("+", &py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &cell_load(&v_window, "window")), &v_int(1))]));
    loop {
        let Some(t199_item) = py_iter_next(&t197_iter) else { break; };
        cell_store(&v_start, t199_item);
        cell_store(&v_part, py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_start, "start"), &cell_load(&v_window, "window")), step: v_none() }))));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("rolling_range")))) {
            cell_store(&v_value, py_bin_op("-", &py_call_no_kw(&py_builtin("max"), &[cell_load(&v_part, "part")]), &py_call_no_kw(&py_builtin("min"), &[cell_load(&v_part, "part")])));
        } else {
            cell_store(&v_mean, py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[cell_load(&v_part, "part")]), &cell_load(&v_window, "window")));
            cell_store(&v_value, py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_part = v_part.clone(); let v_mean = v_mean.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_part, "part")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t200_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t200_pull = t200_pull.clone(); let v_part = v_part.clone(); let v_mean = v_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t201_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t201_item) = t201_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t201_item);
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
} }]), &cell_load(&v_window, "window")));
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("rolling_standard_deviation")))) {
                cell_store(&v_value, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "sqrt", &[cell_load(&v_value, "value")]));
            }
        }
        let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[cell_load(&v_value, "value"), cell_load(&v_line, "line")])]);
    }
    signal_return(cell_load(&v_result, "result"));
} }));
        match t195_result {
            Ok(()) => {}
            Err(t196_exc) => {
                let t196_exc = match t196_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t202_matched = false;
                if !t202_matched && py_exc_matches(&t196_exc, &py_builtin("OverflowError")) {
                    t202_matched = true;
                    py_current_exc_push(t196_exc.clone());
                    let t203_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t203_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t202_matched {
                    py_raise_value(t196_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("cumulative_variance"), v_str("cumulative_standard_deviation")]), &cell_load(&v_name, "name")))) {
        let t205_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_result = v_result.clone(); let v_end = v_end.clone(); let v_target = v_target.clone(); let v_part = v_part.clone(); let v_mean = v_mean.clone(); let v_self = v_self.clone(); let v_value = v_value.clone(); let v_name = v_name.clone(); let v_line = v_line.clone(); move || {
    cell_store(&v_result, v_list(vec![]));
    let t207_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(1), py_bin_op("+", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &v_int(1))]));
    loop {
        let Some(t209_item) = py_iter_next(&t207_iter) else { break; };
        cell_store(&v_end, t209_item);
        cell_store(&v_part, py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_end, "end"), step: v_none() }))));
        cell_store(&v_mean, py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[cell_load(&v_part, "part")]), &cell_load(&v_end, "end")));
        cell_store(&v_value, py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_part = v_part.clone(); let v_mean = v_mean.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_part, "part")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t210_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t210_pull = t210_pull.clone(); let v_part = v_part.clone(); let v_mean = v_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t211_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t211_item) = t211_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t211_item);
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
} }]), &cell_load(&v_end, "end")));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("cumulative_standard_deviation")))) {
            cell_store(&v_value, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "sqrt", &[cell_load(&v_value, "value")]));
        }
        let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[cell_load(&v_value, "value"), cell_load(&v_line, "line")])]);
    }
    signal_return(cell_load(&v_result, "result"));
} }));
        match t205_result {
            Ok(()) => {}
            Err(t206_exc) => {
                let t206_exc = match t206_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t212_matched = false;
                if !t212_matched && py_exc_matches(&t206_exc, &py_builtin("OverflowError")) {
                    t212_matched = true;
                    py_current_exc_push(t206_exc.clone());
                    let t213_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t213_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t212_matched {
                    py_raise_value(t206_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("hoover_index")))) {
        if py_truthy(&py_call_no_kw(&py_builtin("any"), &[{ let v_target = v_target.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t214_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t214_pull = t214_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t215_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t215_item) = t215_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t215_item);
                return Some(v_bool(py_compare_op("<", &cell_load(&v_item, "item"), &v_int(0))));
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
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": hoover_index できるのは0 以上の数値だけのリストです"]))]));
        }
        let t217_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_total = v_total.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_line = v_line.clone(); let v_result = v_result.clone(); move || {
    cell_store(&v_total, py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[cell_load(&v_target, "target")]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_total, "total"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": hoover_index の合計は正の数値にしてください"]))]));
    }
    cell_store(&v_result, py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_target = v_target.clone(); let v_total = v_total.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t219_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t219_pull = t219_pull.clone(); let v_target = v_target.clone(); let v_total = v_total.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t220_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t220_item) = t220_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t220_item);
                return Some(py_call_no_kw(&py_builtin("abs"), &[py_bin_op("-", &py_bin_op("/", &cell_load(&v_item, "item"), &cell_load(&v_total, "total")), &py_bin_op("/", &v_int(1), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])))]));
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
} }]), &v_int(2)));
    signal_return(py_call_no_kw(&py_builtin("max"), &[v_float(0.0), py_call_no_kw(&py_builtin("min"), &[v_float(1.0), py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[cell_load(&v_result, "result"), cell_load(&v_line, "line")])])]));
} }));
        match t217_result {
            Ok(()) => {}
            Err(t218_exc) => {
                let t218_exc = match t218_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t221_matched = false;
                if !t221_matched && py_exc_matches(&t218_exc, &py_builtin("OverflowError")) {
                    t221_matched = true;
                    py_current_exc_push(t218_exc.clone());
                    let t222_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t222_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t221_matched {
                    py_raise_value(t218_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("atkinson_index"), v_str("theil_index"), v_str("palma_ratio"), v_str("index_of_dispersion")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&py_call_no_kw(&py_builtin("any"), &[{ let v_target = v_target.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t223_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t223_pull = t223_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t224_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t224_item) = t224_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t224_item);
                return Some(v_bool(py_compare_op("<", &cell_load(&v_item, "item"), &v_int(0))));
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
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは0 以上の数値だけのリストです"]))]));
        }
        let t226_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_total = v_total.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_mean = v_mean.clone(); let v_variance = v_variance.clone(); let v_result = v_result.clone(); let v_ordered = v_ordered.clone(); let v_bottom = v_bottom.clone(); let v_share = v_share.clone(); let v_epsilon = v_epsilon.clone(); let v_values = v_values.clone(); let v_equivalent = v_equivalent.clone(); move || {
    cell_store(&v_total, py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[cell_load(&v_target, "target")]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_total, "total"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の合計は正の数値にしてください"]))]));
    }
    cell_store(&v_mean, py_bin_op("/", &cell_load(&v_total, "total"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("index_of_dispersion")))) {
        cell_store(&v_variance, py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_target = v_target.clone(); let v_mean = v_mean.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t228_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t228_pull = t228_pull.clone(); let v_target = v_target.clone(); let v_mean = v_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t229_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t229_item) = t229_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t229_item);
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
} }]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])));
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_bin_op("/", &cell_load(&v_variance, "variance"), &cell_load(&v_mean, "mean")), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("theil_index")))) {
        cell_store(&v_result, py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_target = v_target.clone(); let v_mean = v_mean.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t230_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t230_pull = t230_pull.clone(); let v_target = v_target.clone(); let v_mean = v_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t231_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t231_item) = t231_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t231_item);
                if !(py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_item, "item"), &v_int(0))))) { continue; }
                return Some(py_bin_op("*", &py_bin_op("/", &cell_load(&v_item, "item"), &cell_load(&v_mean, "mean")), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "log", &[py_bin_op("/", &cell_load(&v_item, "item"), &cell_load(&v_mean, "mean"))])));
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
} }]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])));
        signal_return(py_call_no_kw(&py_builtin("max"), &[v_float(0.0), py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[cell_load(&v_result, "result"), cell_load(&v_line, "line")])]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("palma_ratio")))) {
        cell_store(&v_share, { let v_ordered = v_ordered.clone(); let v_target = v_target.clone(); let v_total = v_total.clone(); py_func("share", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t232_bound = py_bind("share", &["fraction", "from_top"], vec![], &[], vec![], args, kwargs);
let v_fraction = cell(t232_bound[0].clone());
let v_from_top = cell(t232_bound[1].clone());
let v_item = cell(v_unbound());
let v_part = cell(v_unbound());
let v_remaining = cell(v_unbound());
let v_taken = cell(v_unbound());
let v_values = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_values, py_cond(py_truthy(&cell_load(&v_from_top, "from_top")), { let v_ordered = v_ordered.clone(); move || py_call_no_kw(&py_builtin("reversed"), &[cell_load(&v_ordered, "ordered")]) }, { let v_ordered = v_ordered.clone(); move || cell_load(&v_ordered, "ordered") }));
cell_store(&v_remaining, py_bin_op("*", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &cell_load(&v_fraction, "fraction")));
cell_store(&v_part, v_float(0.0));
let t233_iter = py_iterate(&cell_load(&v_values, "values"));
loop {
    let Some(t235_item) = py_iter_next(&t233_iter) else { break; };
    cell_store(&v_item, t235_item);
    cell_store(&v_taken, py_call_no_kw(&py_builtin("min"), &[v_float(1.0), cell_load(&v_remaining, "remaining")]));
    cell_store(&v_part, py_aug_assign("+", &cell_load(&v_part, "part"), &py_bin_op("*", &cell_load(&v_item, "item"), &cell_load(&v_taken, "taken"))));
    cell_store(&v_remaining, py_aug_assign("-", &cell_load(&v_remaining, "remaining"), &cell_load(&v_taken, "taken")));
    if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_remaining, "remaining"), &v_int(0)))) {
        break;
    }
}
return py_bin_op("/", &cell_load(&v_part, "part"), &cell_load(&v_total, "total"));
}) });
        cell_store(&v_bottom, py_call_no_kw(&cell_load(&v_share, "share"), &[v_float(0.4), v_bool(false)]));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_bottom, "bottom"), &v_int(0)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 下位 40% の合計が 0 のリストの palma_ratio は求められません"]))]));
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_bin_op("/", &py_call_no_kw(&cell_load(&v_share, "share"), &[v_float(0.1), v_bool(true)]), &cell_load(&v_bottom, "bottom")), cell_load(&v_line, "line")]));
    }
    cell_store(&v_epsilon, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
    if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics._is_number"), "_is_number"), &[cell_load(&v_epsilon, "epsilon")]))), { let v_epsilon = v_epsilon.clone(); move || py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_epsilon, "epsilon"), py_builtin("float")]), { let v_epsilon = v_epsilon.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "isfinite", &[cell_load(&v_epsilon, "epsilon")]))) }) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": atkinson_index の不平等回避度は有限の数値で書いてください"]))]));
    }
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_epsilon, "epsilon"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": atkinson_index の不平等回避度は 0 以上で書いてください"]))]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_epsilon, "epsilon"), &v_int(0)))) {
        signal_return(v_float(0.0));
    }
    if py_truthy(&py_and(&v_bool(py_compare_op(">=", &cell_load(&v_epsilon, "epsilon"), &v_int(1))), { let v_target = v_target.clone(); move || py_call_no_kw(&py_builtin("any"), &[{ let v_target = v_target.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t236_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t236_pull = t236_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t237_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t237_item) = t237_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t237_item);
                return Some(v_bool(py_eq(&cell_load(&v_item, "item"), &v_int(0))));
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
        signal_return(v_float(1.0));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_epsilon, "epsilon"), &v_int(1)))) {
        cell_store(&v_equivalent, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "exp", &[py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_target = v_target.clone(); let v_mean = v_mean.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t238_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t238_pull = t238_pull.clone(); let v_target = v_target.clone(); let v_mean = v_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t239_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t239_item) = t239_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t239_item);
                return Some(py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "log", &[py_bin_op("/", &cell_load(&v_item, "item"), &cell_load(&v_mean, "mean"))]));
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
} }]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]))]));
    } else {
        cell_store(&v_equivalent, py_bin_op("**", &py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_target = v_target.clone(); let v_mean = v_mean.clone(); let v_epsilon = v_epsilon.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t240_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t240_pull = t240_pull.clone(); let v_target = v_target.clone(); let v_mean = v_mean.clone(); let v_epsilon = v_epsilon.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t241_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t241_item) = t241_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t241_item);
                return Some(py_bin_op("**", &py_bin_op("/", &cell_load(&v_item, "item"), &cell_load(&v_mean, "mean")), &py_bin_op("-", &v_int(1), &cell_load(&v_epsilon, "epsilon"))));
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
} }]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])), &py_bin_op("/", &v_int(1), &py_bin_op("-", &v_int(1), &cell_load(&v_epsilon, "epsilon")))));
    }
    signal_return(py_call_no_kw(&py_builtin("max"), &[v_float(0.0), py_call_no_kw(&py_builtin("min"), &[v_float(1.0), py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_bin_op("-", &v_int(1), &cell_load(&v_equivalent, "equivalent")), cell_load(&v_line, "line")])])]));
} }));
        match t226_result {
            Ok(()) => {}
            Err(t227_exc) => {
                let t227_exc = match t227_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t242_matched = false;
                if !t242_matched && py_exc_matches(&t227_exc, &py_builtin("OverflowError")) {
                    t242_matched = true;
                    py_current_exc_push(t227_exc.clone());
                    let t243_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t243_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t242_matched {
                    py_raise_value(t227_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("percentile_ratio")))) {
        cell_store(&v_percents, v_list(vec![]));
        let t244_iter = py_iterate(&py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))));
        loop {
            let Some(t246_item) = py_iter_next(&t244_iter) else { break; };
            cell_store(&v_value, t246_item);
            if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics._is_number"), "_is_number"), &[cell_load(&v_value, "value")]))), { let v_value = v_value.clone(); move || py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("float")]), { let v_value = v_value.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "isfinite", &[cell_load(&v_value, "value")]))) }) })) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": percentile_ratio の百分位は有限の数値で書いてください"]))]));
            }
            if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0))), { let v_value = v_value.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_value, "value"), &v_int(100))) })) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": percentile_ratio の百分位は 0 から 100 の間で書いてください"]))]));
            }
            let _ = py_call_method_no_kw(&cell_load(&v_percents, "percents"), "append", &[cell_load(&v_value, "value")]);
        }
        if py_truthy(&v_bool(py_compare_op("<", &py_subscript(&cell_load(&v_percents, "percents"), &v_int(0)), &py_subscript(&cell_load(&v_percents, "percents"), &v_int(1))))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": percentile_ratio の高い側の百分位は低い側以上にしてください"]))]));
        }
        cell_store(&v_denominator, py_call_method_no_kw(&cell_load(&v_self, "self"), "_percentile_value", &[cell_load(&v_ordered, "ordered"), py_subscript(&cell_load(&v_percents, "percents"), &v_int(1)), cell_load(&v_line, "line")]));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_denominator, "denominator"), &v_int(0)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 低い側の百分位数が 0 のリストの percentile_ratio は求められません"]))]));
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_percentile_value", &[cell_load(&v_ordered, "ordered"), py_subscript(&cell_load(&v_percents, "percents"), &v_int(0)), cell_load(&v_line, "line")]), &cell_load(&v_denominator, "denominator")), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("relative_mean_deviation"), v_str("pearson_mode_skewness")]), &cell_load(&v_name, "name")))) {
        let t248_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_mean = v_mean.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_name = v_name.clone(); let v_line = v_line.clone(); let v_variance = v_variance.clone(); let v_counts = v_counts.clone(); let v_item = v_item.clone(); let v_highest = v_highest.clone(); let v_mode = v_mode.clone(); move || {
    cell_store(&v_mean, py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[cell_load(&v_target, "target")]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("relative_mean_deviation")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_mean, "mean"), &v_int(0)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 平均が 0 のリストのrelative_mean_deviation は求められません"]))]));
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_bin_op("/", &py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_target = v_target.clone(); let v_mean = v_mean.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t250_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t250_pull = t250_pull.clone(); let v_target = v_target.clone(); let v_mean = v_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t251_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t251_item) = t251_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t251_item);
                return Some(py_call_no_kw(&py_builtin("abs"), &[py_bin_op("-", &cell_load(&v_item, "item"), &cell_load(&v_mean, "mean"))]));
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
} }]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])), &py_call_no_kw(&py_builtin("abs"), &[cell_load(&v_mean, "mean")])), cell_load(&v_line, "line")]));
    }
    cell_store(&v_variance, py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_target = v_target.clone(); let v_mean = v_mean.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t252_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t252_pull = t252_pull.clone(); let v_target = v_target.clone(); let v_mean = v_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t253_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t253_item) = t253_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t253_item);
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
} }]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_variance, "variance"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 一定の値だけのリストのpearson_mode_skewness は求められません"]))]));
    }
    cell_store(&v_counts, py_dict_literal(vec![]));
    let t254_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t256_item) = py_iter_next(&t254_iter) else { break; };
        cell_store(&v_item, t256_item);
        py_set_item(&cell_load(&v_counts, "counts"), &cell_load(&v_item, "item"), &py_bin_op("+", &py_call_method_no_kw(&cell_load(&v_counts, "counts"), "get", &[cell_load(&v_item, "item"), v_int(0)]), &v_int(1)));
    }
    cell_store(&v_highest, py_call_no_kw(&py_builtin("max"), &[py_call_method_no_kw(&cell_load(&v_counts, "counts"), "values", &[])]));
    cell_store(&v_mode, py_call_no_kw(&py_builtin("min"), &[{ let v_counts = v_counts.clone(); let v_highest = v_highest.clone(); {
    let v_count = cell(v_unbound());
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_method_no_kw(&cell_load(&v_counts, "counts"), "items", &[])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t257_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_count = v_count.clone(); let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t257_pull = t257_pull.clone(); let v_counts = v_counts.clone(); let v_highest = v_highest.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t258_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t258_item) = t258_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t259_unpack = py_unpack(&t258_item, 2);
                cell_store(&v_value, t259_unpack[0].clone());
                cell_store(&v_count, t259_unpack[1].clone());
                if !(py_truthy(&v_bool(py_eq(&cell_load(&v_count, "count"), &cell_load(&v_highest, "highest"))))) { continue; }
                return Some(cell_load(&v_value, "value"));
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
    signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_bin_op("/", &py_bin_op("-", &cell_load(&v_mean, "mean"), &cell_load(&v_mode, "mode")), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "sqrt", &[cell_load(&v_variance, "variance")])), cell_load(&v_line, "line")]));
} }));
        match t248_result {
            Ok(()) => {}
            Err(t249_exc) => {
                let t249_exc = match t249_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t260_matched = false;
                if !t260_matched && py_exc_matches(&t249_exc, &py_builtin("OverflowError")) {
                    t260_matched = true;
                    py_current_exc_push(t249_exc.clone());
                    let t261_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t261_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t260_matched {
                    py_raise_value(t249_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("hodges_lehmann_estimator")))) {
        if py_truthy(&v_bool(py_compare_op(">", &py_bin_op("//", &py_bin_op("*", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &py_bin_op("+", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &v_int(1))), &v_int(2)), &v_int(1000000)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": hodges_lehmann_estimator の要素数が多すぎます"]))]));
        }
        let t263_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_averages = v_averages.clone(); let v_target = v_target.clone(); move || {
    cell_store(&v_averages, py_call_no_kw(&py_builtin("sorted"), &[{ let v_target = v_target.clone(); {
    let v_first = cell(v_unbound());
    let v_second = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    let it1: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active1: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_no_kw(&py_builtin("range"), &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t265_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_first = v_first.clone(); let v_second = v_second.clone(); let it0 = it0.clone(); let it1 = it1.clone(); let inner_active0 = inner_active0.clone(); let inner_active1 = inner_active1.clone(); let t265_pull = t265_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                if inner_active0.get() {
                    let t266_value = t265_pull.borrow().as_ref().unwrap().clone()(1);
                    if t266_value.is_some() { return t266_value; }
                    inner_active0.set(false);
                }
                let t267_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t267_item) = t267_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_first, t267_item);
                inner_active0.set(true);
                let t268_value = t265_pull.borrow().as_ref().unwrap().clone()(1);
                if t268_value.is_some() { return t268_value; }
                inner_active0.set(false);
            }
        }
        1 => {
            loop {
                if it1.borrow().is_none() {
                    *it1.borrow_mut() = Some(py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_first, "first"), py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])])));
                }
                let t269_item = { let iter_value = it1.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t269_item) = t269_item else {
                    *it1.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_second, t269_item);
                return Some(py_bin_op("/", &py_bin_op("+", &py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_first, "first")), &py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_second, "second"))), &v_int(2)));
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
        match t263_result {
            Ok(()) => {}
            Err(t264_exc) => {
                let t264_exc = match t264_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t270_matched = false;
                if !t270_matched && py_exc_matches(&t264_exc, &py_builtin("OverflowError")) {
                    t270_matched = true;
                    py_current_exc_push(t264_exc.clone());
                    let t271_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t271_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t270_matched {
                    py_raise_value(t264_exc);
                }
            }
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_percentile_value", &[cell_load(&v_averages, "averages"), v_int(50), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("shorth_mean")))) {
        cell_store(&v_width, py_bin_op("+", &py_bin_op("//", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_ordered, "ordered")]), &v_int(2)), &v_int(1)));
        cell_store(&v_start, py_call(&py_builtin("min"), &[py_call_no_kw(&py_builtin("range"), &[py_bin_op("+", &py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_ordered, "ordered")]), &cell_load(&v_width, "width")), &v_int(1))])], &py_kwargs(vec![(Some("key"), { let v_ordered = v_ordered.clone(); let v_width = v_width.clone(); py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t272_bound = py_bind("<lambda>", &["position"], vec![], &[], vec![], args, kwargs);
let v_position = cell(t272_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
return py_bin_op("-", &py_subscript(&cell_load(&v_ordered, "ordered"), &py_bin_op("-", &py_bin_op("+", &cell_load(&v_position, "position"), &cell_load(&v_width, "width")), &v_int(1))), &py_subscript(&cell_load(&v_ordered, "ordered"), &cell_load(&v_position, "position")));
}) })])));
        cell_store(&v_part, py_subscript(&cell_load(&v_ordered, "ordered"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_start, "start"), &cell_load(&v_width, "width")), step: v_none() }))));
        let t274_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_self = v_self.clone(); let v_part = v_part.clone(); let v_width = v_width.clone(); let v_line = v_line.clone(); move || {
    signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[cell_load(&v_part, "part")]), &cell_load(&v_width, "width")), cell_load(&v_line, "line")]));
} }));
        match t274_result {
            Ok(()) => {}
            Err(t275_exc) => {
                let t275_exc = match t275_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t276_matched = false;
                if !t276_matched && py_exc_matches(&t275_exc, &py_builtin("OverflowError")) {
                    t276_matched = true;
                    py_current_exc_push(t275_exc.clone());
                    let t277_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t277_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t276_matched {
                    py_raise_value(t275_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("autocorrelation"), v_str("durbin_watson_statistic")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(py_compare_op("<", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &v_int(2)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " には 2 個以上の数値が必要です"]))]));
        }
        cell_store(&v_lag, v_int(1));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("autocorrelation")))) {
            cell_store(&v_lag, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("ずらす数")]));
            if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_lag, "lag"), &v_int(1))), { let v_lag = v_lag.clone(); let v_target = v_target.clone(); move || v_bool(py_compare_op(">=", &cell_load(&v_lag, "lag"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]))) })) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": autocorrelation のずらす数は 1 以上で要素数未満にしてください"]))]));
            }
        }
        let t279_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_mean = v_mean.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_squared = v_squared.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_result = v_result.clone(); let v_lag = v_lag.clone(); move || {
    cell_store(&v_mean, py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[cell_load(&v_target, "target")]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])));
    cell_store(&v_squared, py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_target = v_target.clone(); let v_mean = v_mean.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t281_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t281_pull = t281_pull.clone(); let v_target = v_target.clone(); let v_mean = v_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t282_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t282_item) = t282_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t282_item);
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
    if py_truthy(&v_bool(py_eq(&cell_load(&v_squared, "squared"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 一定の値だけのリストの", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " は求められません"]))]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("autocorrelation")))) {
        cell_store(&v_result, py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_lag = v_lag.clone(); let v_target = v_target.clone(); let v_mean = v_mean.clone(); {
    let v_position = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_lag, "lag"), py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t283_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_position = v_position.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t283_pull = t283_pull.clone(); let v_lag = v_lag.clone(); let v_target = v_target.clone(); let v_mean = v_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t284_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t284_item) = t284_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_position, t284_item);
                return Some(py_bin_op("*", &py_bin_op("-", &py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_position, "position")), &cell_load(&v_mean, "mean")), &py_bin_op("-", &py_subscript(&cell_load(&v_target, "target"), &py_bin_op("-", &cell_load(&v_position, "position"), &cell_load(&v_lag, "lag"))), &cell_load(&v_mean, "mean"))));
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
} }]), &cell_load(&v_squared, "squared")));
        signal_return(py_call_no_kw(&py_builtin("max"), &[py_unary("-", &v_float(1.0)), py_call_no_kw(&py_builtin("min"), &[v_float(1.0), py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[cell_load(&v_result, "result"), cell_load(&v_line, "line")])])]));
    }
    cell_store(&v_result, py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_target = v_target.clone(); {
    let v_position = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(1), py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t285_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_position = v_position.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t285_pull = t285_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t286_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t286_item) = t286_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_position, t286_item);
                return Some(py_bin_op("**", &py_bin_op("-", &py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_position, "position")), &py_subscript(&cell_load(&v_target, "target"), &py_bin_op("-", &cell_load(&v_position, "position"), &v_int(1)))), &v_int(2)));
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
} }]), &cell_load(&v_squared, "squared")));
    signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[cell_load(&v_result, "result"), cell_load(&v_line, "line")]));
} }));
        match t279_result {
            Ok(()) => {}
            Err(t280_exc) => {
                let t280_exc = match t280_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t287_matched = false;
                if !t287_matched && py_exc_matches(&t280_exc, &py_builtin("OverflowError")) {
                    t287_matched = true;
                    py_current_exc_push(t280_exc.clone());
                    let t288_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t288_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t287_matched {
                    py_raise_value(t280_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("weighted_moving_average")))) {
        cell_store(&v_window, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("窓の大きさ")]));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_window, "window"), &v_int(1))), { let v_window = v_window.clone(); let v_target = v_target.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_window, "window"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]))) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": weighted_moving_average の窓の大きさは 1 以上で要素数以下にしてください"]))]));
        }
        let t290_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_denominator = v_denominator.clone(); let v_window = v_window.clone(); let v_target = v_target.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); move || {
    cell_store(&v_denominator, py_bin_op("/", &py_bin_op("*", &cell_load(&v_window, "window"), &py_bin_op("+", &cell_load(&v_window, "window"), &v_int(1))), &v_int(2)));
    signal_return({ let v_target = v_target.clone(); let v_window = v_window.clone(); let v_self = v_self.clone(); let v_denominator = v_denominator.clone(); let v_line = v_line.clone(); {
    let v_start = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t292_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[py_bin_op("+", &py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &cell_load(&v_window, "window")), &v_int(1))]));
    loop {
        let Some(t293_item) = py_iter_next(&t292_iter) else { break; };
        cell_store(&v_start, t293_item);
        items.push(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_window = v_window.clone(); let v_target = v_target.clone(); let v_start = v_start.clone(); {
    let v_offset = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_window, "window")])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t294_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_offset = v_offset.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t294_pull = t294_pull.clone(); let v_window = v_window.clone(); let v_target = v_target.clone(); let v_start = v_start.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t295_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t295_item) = t295_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_offset, t295_item);
                return Some(py_bin_op("*", &py_bin_op("+", &cell_load(&v_offset, "offset"), &v_int(1)), &py_subscript(&cell_load(&v_target, "target"), &py_bin_op("+", &cell_load(&v_start, "start"), &cell_load(&v_offset, "offset")))));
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
} }]), &cell_load(&v_denominator, "denominator")), cell_load(&v_line, "line")]));
    }
    v_list(items)
} });
} }));
        match t290_result {
            Ok(()) => {}
            Err(t291_exc) => {
                let t291_exc = match t291_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t296_matched = false;
                if !t296_matched && py_exc_matches(&t291_exc, &py_builtin("OverflowError")) {
                    t296_matched = true;
                    py_current_exc_push(t291_exc.clone());
                    let t297_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t297_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t296_matched {
                    py_raise_value(t291_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("interpercentile_range"), v_str("decile_ratio"), v_str("quartile_ratio"), v_str("coefficient_of_quartile_variation"), v_str("coefficient_of_range_variation")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("interpercentile_range")))) {
            cell_store(&v_percents, v_list(vec![]));
            let t298_iter = py_iterate(&py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))));
            loop {
                let Some(t300_item) = py_iter_next(&t298_iter) else { break; };
                cell_store(&v_value, t300_item);
                if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics._is_number"), "_is_number"), &[cell_load(&v_value, "value")]))), { let v_value = v_value.clone(); move || py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("float")]), { let v_value = v_value.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "isfinite", &[cell_load(&v_value, "value")]))) }) })) {
                    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": interpercentile_range の百分位は有限の数値で書いてください"]))]));
                }
                if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0))), { let v_value = v_value.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_value, "value"), &v_int(100))) })) {
                    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": interpercentile_range の百分位は 0 から 100 の間で書いてください"]))]));
                }
                let _ = py_call_method_no_kw(&cell_load(&v_percents, "percents"), "append", &[cell_load(&v_value, "value")]);
            }
            if py_truthy(&v_bool(py_compare_op("<", &py_subscript(&cell_load(&v_percents, "percents"), &v_int(0)), &py_subscript(&cell_load(&v_percents, "percents"), &v_int(1))))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": interpercentile_range の高い側の百分位は低い側以上にしてください"]))]));
            }
            cell_store(&v_high, py_call_method_no_kw(&cell_load(&v_self, "self"), "_percentile_value", &[cell_load(&v_ordered, "ordered"), py_subscript(&cell_load(&v_percents, "percents"), &v_int(0)), cell_load(&v_line, "line")]));
            cell_store(&v_low, py_call_method_no_kw(&cell_load(&v_self, "self"), "_percentile_value", &[cell_load(&v_ordered, "ordered"), py_subscript(&cell_load(&v_percents, "percents"), &v_int(1)), cell_load(&v_line, "line")]));
            signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_bin_op("-", &cell_load(&v_high, "high"), &cell_load(&v_low, "low")), cell_load(&v_line, "line")]));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("decile_ratio")))) {
            cell_store(&v_high, py_call_method_no_kw(&cell_load(&v_self, "self"), "_percentile_value", &[cell_load(&v_ordered, "ordered"), v_int(90), cell_load(&v_line, "line")]));
            cell_store(&v_low, py_call_method_no_kw(&cell_load(&v_self, "self"), "_percentile_value", &[cell_load(&v_ordered, "ordered"), v_int(10), cell_load(&v_line, "line")]));
            if py_truthy(&v_bool(py_eq(&cell_load(&v_low, "low"), &v_int(0)))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 10 百分位数が 0 のリストの decile_ratio は求められません"]))]));
            }
            signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_bin_op("/", &cell_load(&v_high, "high"), &cell_load(&v_low, "low")), cell_load(&v_line, "line")]));
        }
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("quartile_ratio"), v_str("coefficient_of_quartile_variation")]), &cell_load(&v_name, "name")))) {
            cell_store(&v_first, py_call_method_no_kw(&cell_load(&v_self, "self"), "_percentile_value", &[cell_load(&v_ordered, "ordered"), v_int(25), cell_load(&v_line, "line")]));
            cell_store(&v_third, py_call_method_no_kw(&cell_load(&v_self, "self"), "_percentile_value", &[cell_load(&v_ordered, "ordered"), v_int(75), cell_load(&v_line, "line")]));
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("quartile_ratio")))) {
                if py_truthy(&v_bool(py_eq(&cell_load(&v_first, "first"), &v_int(0)))) {
                    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 第 1 四分位数が 0 のリストの quartile_ratio は求められません"]))]));
                }
                signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_bin_op("/", &cell_load(&v_third, "third"), &cell_load(&v_first, "first")), cell_load(&v_line, "line")]));
            }
            if py_truthy(&v_bool(py_eq(&py_bin_op("+", &cell_load(&v_third, "third"), &cell_load(&v_first, "first")), &v_int(0)))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 第 1 四分位数と第 3 四分位数の合計が 0 のリストのcoefficient_of_quartile_variation は求められません"]))]));
            }
            signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_bin_op("/", &py_bin_op("-", &cell_load(&v_third, "third"), &cell_load(&v_first, "first")), &py_bin_op("+", &cell_load(&v_third, "third"), &cell_load(&v_first, "first"))), cell_load(&v_line, "line")]));
        }
        if py_truthy(&v_bool(py_eq(&py_bin_op("+", &py_subscript(&cell_load(&v_ordered, "ordered"), &py_unary("-", &v_int(1))), &py_subscript(&cell_load(&v_ordered, "ordered"), &v_int(0))), &v_int(0)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 最大値と最小値の合計が 0 のリストの coefficient_of_range_variation は求められません"]))]));
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_bin_op("/", &py_bin_op("-", &py_subscript(&cell_load(&v_ordered, "ordered"), &py_unary("-", &v_int(1))), &py_subscript(&cell_load(&v_ordered, "ordered"), &v_int(0))), &py_bin_op("+", &py_subscript(&cell_load(&v_ordered, "ordered"), &py_unary("-", &v_int(1))), &py_subscript(&cell_load(&v_ordered, "ordered"), &v_int(0)))), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("trimmed_variance"), v_str("winsorized_variance"), v_str("trimmed_standard_deviation"), v_str("winsorized_standard_deviation"), v_str("trimmed_sample_variance"), v_str("trimmed_sample_standard_deviation"), v_str("winsorized_sample_variance"), v_str("winsorized_sample_standard_deviation")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_percent, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
        if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics._is_number"), "_is_number"), &[cell_load(&v_percent, "percent")]))), { let v_percent = v_percent.clone(); move || py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_percent, "percent"), py_builtin("float")]), { let v_percent = v_percent.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "isfinite", &[cell_load(&v_percent, "percent")]))) }) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の割合は有限の数値で書いてください"]))]));
        }
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_percent, "percent"), &v_int(0))), { let v_percent = v_percent.clone(); move || v_bool(py_compare_op(">=", &cell_load(&v_percent, "percent"), &v_int(50))) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の割合は 0 以上 50 未満で書いてください"]))]));
        }
        cell_store(&v_cut, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "floor", &[py_bin_op("/", &py_bin_op("*", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_ordered, "ordered")]), &cell_load(&v_percent, "percent")), &v_int(100))]));
        if py_truthy(&py_call_method_no_kw(&cell_load(&v_name, "name"), "startswith", &[v_str("winsorized_")])) {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_cut, "cut"), &v_int(0)))) {
                cell_store(&v_part, py_call_no_kw(&py_builtin("list"), &[cell_load(&v_target, "target")]));
            } else {
                cell_store(&v_low, py_subscript(&cell_load(&v_ordered, "ordered"), &cell_load(&v_cut, "cut")));
                cell_store(&v_high, py_subscript(&cell_load(&v_ordered, "ordered"), &py_bin_op("-", &py_unary("-", &cell_load(&v_cut, "cut")), &v_int(1))));
                cell_store(&v_part, { let v_target = v_target.clone(); let v_low = v_low.clone(); let v_high = v_high.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t301_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t302_item) = py_iter_next(&t301_iter) else { break; };
        cell_store(&v_item, t302_item);
        items.push(py_call_no_kw(&py_builtin("min"), &[py_call_no_kw(&py_builtin("max"), &[cell_load(&v_item, "item"), cell_load(&v_low, "low")]), cell_load(&v_high, "high")]));
    }
    v_list(items)
} });
            }
        } else {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_cut, "cut"), &v_int(0)))) {
                cell_store(&v_part, py_call_no_kw(&py_builtin("list"), &[cell_load(&v_ordered, "ordered")]));
            } else {
                cell_store(&v_part, py_subscript(&cell_load(&v_ordered, "ordered"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_cut, "cut"), stop: py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_ordered, "ordered")]), &cell_load(&v_cut, "cut")), step: v_none() }))));
            }
        }
        cell_store(&v_sample, v_bool(py_contains(&cell_load(&v_name, "name"), &v_str("_sample_"))));
        if py_truthy(&py_and(&cell_load(&v_sample, "sample"), { let v_part = v_part.clone(); move || v_bool(py_compare_op("<", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_part, "part")]), &v_int(2))) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " には両端を除いた後に 2 個以上の数値が必要です"]))]));
        }
        let t304_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_mean = v_mean.clone(); let v_self = v_self.clone(); let v_part = v_part.clone(); let v_divisor = v_divisor.clone(); let v_sample = v_sample.clone(); let v_variance = v_variance.clone(); let v_name = v_name.clone(); let v_line = v_line.clone(); move || {
    cell_store(&v_mean, py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[cell_load(&v_part, "part")]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_part, "part")])));
    cell_store(&v_divisor, py_cond(py_truthy(&cell_load(&v_sample, "sample")), { let v_part = v_part.clone(); move || py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_part, "part")]), &v_int(1)) }, { let v_part = v_part.clone(); move || py_call_no_kw(&py_builtin("len"), &[cell_load(&v_part, "part")]) }));
    cell_store(&v_variance, py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_part = v_part.clone(); let v_mean = v_mean.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_part, "part")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t306_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t306_pull = t306_pull.clone(); let v_part = v_part.clone(); let v_mean = v_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t307_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t307_item) = t307_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t307_item);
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
} }]), &cell_load(&v_divisor, "divisor")));
    if py_truthy(&py_call_method_no_kw(&cell_load(&v_name, "name"), "endswith", &[v_str("standard_deviation")])) {
        cell_store(&v_variance, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "sqrt", &[cell_load(&v_variance, "variance")]));
    }
    signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[cell_load(&v_variance, "variance"), cell_load(&v_line, "line")]));
} }));
        match t304_result {
            Ok(()) => {}
            Err(t305_exc) => {
                let t305_exc = match t305_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t308_matched = false;
                if !t308_matched && py_exc_matches(&t305_exc, &py_builtin("OverflowError")) {
                    t308_matched = true;
                    py_current_exc_push(t305_exc.clone());
                    let t309_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t309_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t308_matched {
                    py_raise_value(t305_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("qn_scale_estimator"), v_str("sn_scale_estimator")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(py_compare_op("<", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &v_int(2)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " には 2 個以上の数値が必要です"]))]));
        }
        if py_truthy(&v_bool(py_compare_op(">", &py_bin_op("//", &py_bin_op("*", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &v_int(1))), &v_int(2)), &v_int(1000000)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の要素数が多すぎます"]))]));
        }
        let t311_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_name = v_name.clone(); let v_differences = v_differences.clone(); let v_target = v_target.clone(); let v_half = v_half.clone(); let v_rank = v_rank.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); let v_medians = v_medians.clone(); let v_item = v_item.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("qn_scale_estimator")))) {
        cell_store(&v_differences, py_call_no_kw(&py_builtin("sorted"), &[{ let v_target = v_target.clone(); {
    let v_first = cell(v_unbound());
    let v_second = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    let it1: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active1: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_no_kw(&py_builtin("range"), &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t313_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_first = v_first.clone(); let v_second = v_second.clone(); let it0 = it0.clone(); let it1 = it1.clone(); let inner_active0 = inner_active0.clone(); let inner_active1 = inner_active1.clone(); let t313_pull = t313_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                if inner_active0.get() {
                    let t314_value = t313_pull.borrow().as_ref().unwrap().clone()(1);
                    if t314_value.is_some() { return t314_value; }
                    inner_active0.set(false);
                }
                let t315_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t315_item) = t315_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_first, t315_item);
                inner_active0.set(true);
                let t316_value = t313_pull.borrow().as_ref().unwrap().clone()(1);
                if t316_value.is_some() { return t316_value; }
                inner_active0.set(false);
            }
        }
        1 => {
            loop {
                if it1.borrow().is_none() {
                    *it1.borrow_mut() = Some(py_iterate(&py_call_no_kw(&py_builtin("range"), &[py_bin_op("+", &cell_load(&v_first, "first"), &v_int(1)), py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])])));
                }
                let t317_item = { let iter_value = it1.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t317_item) = t317_item else {
                    *it1.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_second, t317_item);
                return Some(py_call_no_kw(&py_builtin("abs"), &[py_bin_op("-", &py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_first, "first")), &py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_second, "second")))]));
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
        cell_store(&v_half, py_bin_op("+", &py_bin_op("//", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &v_int(2)), &v_int(1)));
        cell_store(&v_rank, py_bin_op("//", &py_bin_op("*", &cell_load(&v_half, "half"), &py_bin_op("-", &cell_load(&v_half, "half"), &v_int(1))), &v_int(2)));
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_bin_op("*", &v_float(2.2219), &py_subscript(&cell_load(&v_differences, "differences"), &py_bin_op("-", &cell_load(&v_rank, "rank"), &v_int(1)))), cell_load(&v_line, "line")]));
    }
    cell_store(&v_medians, v_list(vec![]));
    let t318_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t320_item) = py_iter_next(&t318_iter) else { break; };
        cell_store(&v_item, t320_item);
        cell_store(&v_differences, py_call_no_kw(&py_builtin("sorted"), &[{ let v_target = v_target.clone(); let v_item = v_item.clone(); {
    let v_other = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t321_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_other = v_other.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t321_pull = t321_pull.clone(); let v_target = v_target.clone(); let v_item = v_item.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t322_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t322_item) = t322_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_other, t322_item);
                return Some(py_call_no_kw(&py_builtin("abs"), &[py_bin_op("-", &cell_load(&v_item, "item"), &cell_load(&v_other, "other"))]));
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
        let _ = py_call_method_no_kw(&cell_load(&v_medians, "medians"), "append", &[py_subscript(&cell_load(&v_differences, "differences"), &py_bin_op("//", &py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_differences, "differences")]), &v_int(1)), &v_int(2)))]);
    }
    let _ = py_call_method_no_kw(&cell_load(&v_medians, "medians"), "sort", &[]);
    signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_bin_op("*", &v_float(1.1926), &py_subscript(&cell_load(&v_medians, "medians"), &py_bin_op("//", &py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_medians, "medians")]), &v_int(1)), &v_int(2)))), cell_load(&v_line, "line")]));
} }));
        match t311_result {
            Ok(()) => {}
            Err(t312_exc) => {
                let t312_exc = match t312_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t323_matched = false;
                if !t323_matched && py_exc_matches(&t312_exc, &py_builtin("OverflowError")) {
                    t323_matched = true;
                    py_current_exc_push(t312_exc.clone());
                    let t324_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t324_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t323_matched {
                    py_raise_value(t312_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("normalized_entropy"), v_str("renyi_entropy"), v_str("effective_number_of_species")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&py_call_no_kw(&py_builtin("any"), &[{ let v_target = v_target.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t325_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t325_pull = t325_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t326_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t326_item) = t326_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t326_item);
                return Some(v_bool(py_compare_op("<", &cell_load(&v_item, "item"), &v_int(0))));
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
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは0 以上の数値だけのリストです"]))]));
        }
        cell_store(&v_order, v_none());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("renyi_entropy")))) {
            cell_store(&v_order, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
            if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics._is_number"), "_is_number"), &[cell_load(&v_order, "order")]))), { let v_order = v_order.clone(); move || py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_order, "order"), py_builtin("float")]), { let v_order = v_order.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "isfinite", &[cell_load(&v_order, "order")]))) }) })) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": renyi_entropy の次数は有限の数値で書いてください"]))]));
            }
            if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_order, "order"), &v_int(0))), { let v_order = v_order.clone(); move || v_bool(py_eq(&cell_load(&v_order, "order"), &v_int(1))) })) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": renyi_entropy の次数は 0 以上で 1 以外にしてください"]))]));
            }
        }
        let t328_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_total = v_total.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_shares = v_shares.clone(); let v_order = v_order.clone(); let v_entropy = v_entropy.clone(); let v_bits = v_bits.clone(); move || {
    cell_store(&v_total, py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[cell_load(&v_target, "target")]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_total, "total"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の合計は正の数値にしてください"]))]));
    }
    cell_store(&v_shares, { let v_target = v_target.clone(); let v_total = v_total.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t330_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t331_item) = py_iter_next(&t330_iter) else { break; };
        cell_store(&v_item, t331_item);
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_item, "item"), &v_int(0)))) {
            items.push(py_bin_op("/", &cell_load(&v_item, "item"), &cell_load(&v_total, "total")));
        }
    }
    v_list(items)
} });
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("renyi_entropy")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_order, "order"), &v_int(0)))) {
            signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "log2", &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_shares, "shares")])]), cell_load(&v_line, "line")]));
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_bin_op("+", &py_bin_op("/", &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "log2", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_shares = v_shares.clone(); let v_order = v_order.clone(); {
    let v_share = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_shares, "shares")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t332_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_share = v_share.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t332_pull = t332_pull.clone(); let v_shares = v_shares.clone(); let v_order = v_order.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t333_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t333_item) = t333_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_share, t333_item);
                return Some(py_bin_op("**", &cell_load(&v_share, "share"), &cell_load(&v_order, "order")));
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
} }])]), &py_bin_op("-", &v_int(1), &cell_load(&v_order, "order"))), &v_float(0.0)), cell_load(&v_line, "line")]));
    }
    cell_store(&v_entropy, py_unary("-", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_shares = v_shares.clone(); {
    let v_share = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_shares, "shares")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t334_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_share = v_share.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t334_pull = t334_pull.clone(); let v_shares = v_shares.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t335_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t335_item) = t335_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_share, t335_item);
                return Some(py_bin_op("*", &cell_load(&v_share, "share"), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "log", &[cell_load(&v_share, "share")])));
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
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("effective_number_of_species")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "exp", &[cell_load(&v_entropy, "entropy")]), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &v_int(1)))) {
        signal_return(v_float(0.0));
    }
    cell_store(&v_bits, py_unary("-", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_shares = v_shares.clone(); {
    let v_share = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_shares, "shares")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t336_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_share = v_share.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t336_pull = t336_pull.clone(); let v_shares = v_shares.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t337_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t337_item) = t337_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_share, t337_item);
                return Some(py_bin_op("*", &cell_load(&v_share, "share"), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "log2", &[cell_load(&v_share, "share")])));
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
    signal_return(py_call_no_kw(&py_builtin("max"), &[v_float(0.0), py_call_no_kw(&py_builtin("min"), &[v_float(1.0), py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_bin_op("+", &py_bin_op("/", &cell_load(&v_bits, "bits"), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "log2", &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])])), &v_float(0.0)), cell_load(&v_line, "line")])])]));
} }));
        match t328_result {
            Ok(()) => {}
            Err(t329_exc) => {
                let t329_exc = match t329_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t338_matched = false;
                if !t338_matched && py_exc_matches(&t329_exc, &py_builtin("OverflowError")) {
                    t338_matched = true;
                    py_current_exc_push(t329_exc.clone());
                    let t339_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t339_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t338_matched {
                    py_raise_value(t329_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("normalized_median_absolute_deviation"), v_str("shamos_scale_estimator"), v_str("biweight_location"), v_str("biweight_midvariance")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_center, py_call_method_no_kw(&cell_load(&v_self, "self"), "_percentile_value", &[cell_load(&v_ordered, "ordered"), v_int(50), cell_load(&v_line, "line")]));
        cell_store(&v_deviations, py_call_no_kw(&py_builtin("sorted"), &[{ let v_target = v_target.clone(); let v_center = v_center.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t340_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t340_pull = t340_pull.clone(); let v_target = v_target.clone(); let v_center = v_center.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t341_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t341_item) = t341_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t341_item);
                return Some(py_call_no_kw(&py_builtin("abs"), &[py_bin_op("-", &cell_load(&v_item, "item"), &cell_load(&v_center, "center"))]));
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
        cell_store(&v_mad, py_call_method_no_kw(&cell_load(&v_self, "self"), "_percentile_value", &[cell_load(&v_deviations, "deviations"), v_int(50), cell_load(&v_line, "line")]));
        let t343_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_name = v_name.clone(); let v_self = v_self.clone(); let v_mad = v_mad.clone(); let v_line = v_line.clone(); let v_target = v_target.clone(); let v_differences = v_differences.clone(); let v_center = v_center.clone(); let v_weighted = v_weighted.clone(); let v_weights = v_weights.clone(); let v_item = v_item.clone(); let v_ratio = v_ratio.clone(); let v_weight = v_weight.clone(); let v_numerator = v_numerator.clone(); let v_denominator = v_denominator.clone(); let v_bottom = v_bottom.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("normalized_median_absolute_deviation")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_bin_op("*", &v_float(1.4826), &cell_load(&v_mad, "mad")), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("shamos_scale_estimator")))) {
        if py_truthy(&v_bool(py_compare_op("<", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &v_int(2)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " には 2 個以上の数値が必要です"]))]));
        }
        if py_truthy(&v_bool(py_compare_op(">", &py_bin_op("//", &py_bin_op("*", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &v_int(1))), &v_int(2)), &v_int(1000000)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の要素数が多すぎます"]))]));
        }
        cell_store(&v_differences, py_call_no_kw(&py_builtin("sorted"), &[{ let v_target = v_target.clone(); {
    let v_first = cell(v_unbound());
    let v_second = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    let it1: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active1: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_no_kw(&py_builtin("range"), &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t345_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_first = v_first.clone(); let v_second = v_second.clone(); let it0 = it0.clone(); let it1 = it1.clone(); let inner_active0 = inner_active0.clone(); let inner_active1 = inner_active1.clone(); let t345_pull = t345_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                if inner_active0.get() {
                    let t346_value = t345_pull.borrow().as_ref().unwrap().clone()(1);
                    if t346_value.is_some() { return t346_value; }
                    inner_active0.set(false);
                }
                let t347_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t347_item) = t347_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_first, t347_item);
                inner_active0.set(true);
                let t348_value = t345_pull.borrow().as_ref().unwrap().clone()(1);
                if t348_value.is_some() { return t348_value; }
                inner_active0.set(false);
            }
        }
        1 => {
            loop {
                if it1.borrow().is_none() {
                    *it1.borrow_mut() = Some(py_iterate(&py_call_no_kw(&py_builtin("range"), &[py_bin_op("+", &cell_load(&v_first, "first"), &v_int(1)), py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])])));
                }
                let t349_item = { let iter_value = it1.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t349_item) = t349_item else {
                    *it1.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_second, t349_item);
                return Some(py_call_no_kw(&py_builtin("abs"), &[py_bin_op("-", &py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_first, "first")), &py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_second, "second")))]));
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
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_bin_op("*", &v_float(1.048358), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_percentile_value", &[cell_load(&v_differences, "differences"), v_int(50), cell_load(&v_line, "line")])), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_mad, "mad"), &v_int(0)))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("biweight_location")))) {
            signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_call_no_kw(&py_builtin("float"), &[cell_load(&v_center, "center")]), cell_load(&v_line, "line")]));
        }
        signal_return(v_float(0.0));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("biweight_location")))) {
        cell_store(&v_weighted, v_list(vec![]));
        cell_store(&v_weights, v_list(vec![]));
        let t350_iter = py_iterate(&cell_load(&v_target, "target"));
        loop {
            let Some(t352_item) = py_iter_next(&t350_iter) else { break; };
            cell_store(&v_item, t352_item);
            cell_store(&v_ratio, py_bin_op("/", &py_bin_op("-", &cell_load(&v_item, "item"), &cell_load(&v_center, "center")), &py_bin_op("*", &v_int(6), &cell_load(&v_mad, "mad"))));
            if py_truthy(&v_bool(py_compare_op("<", &py_call_no_kw(&py_builtin("abs"), &[cell_load(&v_ratio, "ratio")]), &v_int(1)))) {
                cell_store(&v_weight, py_bin_op("**", &py_bin_op("-", &v_int(1), &py_bin_op("**", &cell_load(&v_ratio, "ratio"), &v_int(2))), &v_int(2)));
                let _ = py_call_method_no_kw(&cell_load(&v_weighted, "weighted"), "append", &[py_bin_op("*", &py_bin_op("-", &cell_load(&v_item, "item"), &cell_load(&v_center, "center")), &cell_load(&v_weight, "weight"))]);
                let _ = py_call_method_no_kw(&cell_load(&v_weights, "weights"), "append", &[cell_load(&v_weight, "weight")]);
            }
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_bin_op("+", &cell_load(&v_center, "center"), &py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[cell_load(&v_weighted, "weighted")]), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[cell_load(&v_weights, "weights")]))), cell_load(&v_line, "line")]));
    }
    cell_store(&v_numerator, v_list(vec![]));
    cell_store(&v_denominator, v_list(vec![]));
    let t353_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t355_item) = py_iter_next(&t353_iter) else { break; };
        cell_store(&v_item, t355_item);
        cell_store(&v_ratio, py_bin_op("/", &py_bin_op("-", &cell_load(&v_item, "item"), &cell_load(&v_center, "center")), &py_bin_op("*", &v_int(9), &cell_load(&v_mad, "mad"))));
        if py_truthy(&v_bool(py_compare_op("<", &py_call_no_kw(&py_builtin("abs"), &[cell_load(&v_ratio, "ratio")]), &v_int(1)))) {
            let _ = py_call_method_no_kw(&cell_load(&v_numerator, "numerator"), "append", &[py_bin_op("*", &py_bin_op("**", &py_bin_op("-", &cell_load(&v_item, "item"), &cell_load(&v_center, "center")), &v_int(2)), &py_bin_op("**", &py_bin_op("-", &v_int(1), &py_bin_op("**", &cell_load(&v_ratio, "ratio"), &v_int(2))), &v_int(4)))]);
            let _ = py_call_method_no_kw(&cell_load(&v_denominator, "denominator"), "append", &[py_bin_op("*", &py_bin_op("-", &v_int(1), &py_bin_op("**", &cell_load(&v_ratio, "ratio"), &v_int(2))), &py_bin_op("-", &v_int(1), &py_bin_op("*", &v_int(5), &py_bin_op("**", &cell_load(&v_ratio, "ratio"), &v_int(2)))))]);
        }
    }
    cell_store(&v_bottom, py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[cell_load(&v_denominator, "denominator")]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_bottom, "bottom"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " は求められません"]))]));
    }
    signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_bin_op("/", &py_bin_op("*", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[cell_load(&v_numerator, "numerator")])), &py_bin_op("**", &cell_load(&v_bottom, "bottom"), &v_int(2))), cell_load(&v_line, "line")]));
} }));
        match t343_result {
            Ok(()) => {}
            Err(t344_exc) => {
                let t344_exc = match t344_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t356_matched = false;
                if !t356_matched && py_exc_matches(&t344_exc, &py_builtin("OverflowError")) {
                    t356_matched = true;
                    py_current_exc_push(t344_exc.clone());
                    let t357_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t357_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t356_matched {
                    py_raise_value(t344_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("tsallis_entropy"), v_str("hill_number"), v_str("inverse_simpson_index"), v_str("berger_parker_index")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&py_call_no_kw(&py_builtin("any"), &[{ let v_target = v_target.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t358_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t358_pull = t358_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t359_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t359_item) = t359_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t359_item);
                return Some(v_bool(py_compare_op("<", &cell_load(&v_item, "item"), &v_int(0))));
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
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは0 以上の数値だけのリストです"]))]));
        }
        cell_store(&v_order, v_none());
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("tsallis_entropy"), v_str("hill_number")]), &cell_load(&v_name, "name")))) {
            cell_store(&v_order, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
            if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics._is_number"), "_is_number"), &[cell_load(&v_order, "order")]))), { let v_order = v_order.clone(); move || py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_order, "order"), py_builtin("float")]), { let v_order = v_order.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "isfinite", &[cell_load(&v_order, "order")]))) }) })) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の次数は有限の数値で書いてください"]))]));
            }
            if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_order, "order"), &v_int(0))), { let v_name = v_name.clone(); let v_order = v_order.clone(); move || py_and(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("tsallis_entropy"))), { let v_order = v_order.clone(); move || v_bool(py_eq(&cell_load(&v_order, "order"), &v_int(1))) }) })) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[py_bin_op("+", &v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の次数は "])), &py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("tsallis_entropy")))), move || v_str("0 以上で 1 以外にしてください"), move || v_str("0 以上で書いてください")))]));
            }
        }
        let t361_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_total = v_total.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_shares = v_shares.clone(); let v_order = v_order.clone(); let v_entropy = v_entropy.clone(); move || {
    cell_store(&v_total, py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[cell_load(&v_target, "target")]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_total, "total"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の合計は正の数値にしてください"]))]));
    }
    cell_store(&v_shares, { let v_target = v_target.clone(); let v_total = v_total.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t363_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t364_item) = py_iter_next(&t363_iter) else { break; };
        cell_store(&v_item, t364_item);
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_item, "item"), &v_int(0)))) {
            items.push(py_bin_op("/", &cell_load(&v_item, "item"), &cell_load(&v_total, "total")));
        }
    }
    v_list(items)
} });
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("berger_parker_index")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_call_no_kw(&py_builtin("max"), &[cell_load(&v_shares, "shares")]), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("inverse_simpson_index")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_bin_op("/", &v_int(1), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_shares = v_shares.clone(); {
    let v_share = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_shares, "shares")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t365_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_share = v_share.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t365_pull = t365_pull.clone(); let v_shares = v_shares.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t366_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t366_item) = t366_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_share, t366_item);
                return Some(py_bin_op("**", &cell_load(&v_share, "share"), &v_int(2)));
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
} }])), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("hill_number")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_order, "order"), &v_int(0)))) {
            signal_return(py_call_no_kw(&py_builtin("float"), &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_shares, "shares")])]));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_order, "order"), &v_int(1)))) {
            cell_store(&v_entropy, py_unary("-", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_shares = v_shares.clone(); {
    let v_share = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_shares, "shares")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t367_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_share = v_share.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t367_pull = t367_pull.clone(); let v_shares = v_shares.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t368_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t368_item) = t368_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_share, t368_item);
                return Some(py_bin_op("*", &cell_load(&v_share, "share"), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "log", &[cell_load(&v_share, "share")])));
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
            signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "exp", &[cell_load(&v_entropy, "entropy")]), cell_load(&v_line, "line")]));
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_bin_op("**", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_shares = v_shares.clone(); let v_order = v_order.clone(); {
    let v_share = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_shares, "shares")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t369_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_share = v_share.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t369_pull = t369_pull.clone(); let v_shares = v_shares.clone(); let v_order = v_order.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t370_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t370_item) = t370_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_share, t370_item);
                return Some(py_bin_op("**", &cell_load(&v_share, "share"), &cell_load(&v_order, "order")));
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
} }]), &py_bin_op("/", &v_int(1), &py_bin_op("-", &v_int(1), &cell_load(&v_order, "order")))), cell_load(&v_line, "line")]));
    }
    signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_bin_op("+", &py_bin_op("/", &py_bin_op("-", &v_int(1), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_shares = v_shares.clone(); let v_order = v_order.clone(); {
    let v_share = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_shares, "shares")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t371_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_share = v_share.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t371_pull = t371_pull.clone(); let v_shares = v_shares.clone(); let v_order = v_order.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t372_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t372_item) = t372_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_share, t372_item);
                return Some(py_bin_op("**", &cell_load(&v_share, "share"), &cell_load(&v_order, "order")));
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
} }])), &py_bin_op("*", &py_bin_op("-", &cell_load(&v_order, "order"), &v_int(1)), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "log", &[v_int(2)]))), &v_float(0.0)), cell_load(&v_line, "line")]));
} }));
        match t361_result {
            Ok(()) => {}
            Err(t362_exc) => {
                let t362_exc = match t362_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t373_matched = false;
                if !t373_matched && py_exc_matches(&t362_exc, &py_builtin("OverflowError")) {
                    t373_matched = true;
                    py_current_exc_push(t362_exc.clone());
                    let t374_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t374_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t373_matched {
                    py_raise_value(t362_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("cumulative_median")))) {
        signal_return({ let v_target = v_target.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); {
    let v_end = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t375_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(1), py_bin_op("+", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &v_int(1))]));
    loop {
        let Some(t376_item) = py_iter_next(&t375_iter) else { break; };
        cell_store(&v_end, t376_item);
        items.push(py_call_method_no_kw(&cell_load(&v_self, "self"), "_percentile_value", &[py_call_no_kw(&py_builtin("sorted"), &[py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_end, "end"), step: v_none() })))]), v_int(50), cell_load(&v_line, "line")]));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("moving_average")))) {
        cell_store(&v_window, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("窓の大きさ")]));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_window, "window"), &v_int(1))), { let v_window = v_window.clone(); let v_target = v_target.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_window, "window"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]))) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": moving_average の窓の大きさは 1 以上で要素数以下にしてください"]))]));
        }
        let t378_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_target = v_target.clone(); let v_window = v_window.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); move || {
    signal_return({ let v_target = v_target.clone(); let v_window = v_window.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); {
    let v_start = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t380_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[py_bin_op("+", &py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &cell_load(&v_window, "window")), &v_int(1))]));
    loop {
        let Some(t381_item) = py_iter_next(&t380_iter) else { break; };
        cell_store(&v_start, t381_item);
        items.push(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_start, "start"), &cell_load(&v_window, "window")), step: v_none() })))]), &cell_load(&v_window, "window")), cell_load(&v_line, "line")]));
    }
    v_list(items)
} });
} }));
        match t378_result {
            Ok(()) => {}
            Err(t379_exc) => {
                let t379_exc = match t379_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t382_matched = false;
                if !t382_matched && py_exc_matches(&t379_exc, &py_builtin("OverflowError")) {
                    t382_matched = true;
                    py_current_exc_push(t379_exc.clone());
                    let t383_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t383_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t382_matched {
                    py_raise_value(t379_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("exponential_moving_average")))) {
        cell_store(&v_alpha, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
        if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics._is_number"), "_is_number"), &[cell_load(&v_alpha, "alpha")]))), { let v_alpha = v_alpha.clone(); move || py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_alpha, "alpha"), py_builtin("float")]), { let v_alpha = v_alpha.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "isfinite", &[cell_load(&v_alpha, "alpha")]))) }) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": exponential_moving_average の重みは有限の数値で書いてください"]))]));
        }
        if py_truthy(&py_or(&v_bool(py_compare_op("<=", &cell_load(&v_alpha, "alpha"), &v_int(0))), { let v_alpha = v_alpha.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_alpha, "alpha"), &v_int(1))) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": exponential_moving_average の重みは 0 より大きく 1 以下で書いてください"]))]));
        }
        let t385_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_result = v_result.clone(); let v_target = v_target.clone(); let v_item = v_item.clone(); let v_self = v_self.clone(); let v_alpha = v_alpha.clone(); let v_line = v_line.clone(); move || {
    cell_store(&v_result, v_list(vec![py_call_no_kw(&py_builtin("float"), &[py_subscript(&cell_load(&v_target, "target"), &v_int(0))])]));
    let t387_iter = py_iterate(&py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))));
    loop {
        let Some(t389_item) = py_iter_next(&t387_iter) else { break; };
        cell_store(&v_item, t389_item);
        let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_bin_op("+", &py_bin_op("*", &cell_load(&v_alpha, "alpha"), &cell_load(&v_item, "item")), &py_bin_op("*", &py_bin_op("-", &v_int(1), &cell_load(&v_alpha, "alpha")), &py_subscript(&cell_load(&v_result, "result"), &py_unary("-", &v_int(1))))), cell_load(&v_line, "line")])]);
    }
    signal_return(cell_load(&v_result, "result"));
} }));
        match t385_result {
            Ok(()) => {}
            Err(t386_exc) => {
                let t386_exc = match t386_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t390_matched = false;
                if !t390_matched && py_exc_matches(&t386_exc, &py_builtin("OverflowError")) {
                    t390_matched = true;
                    py_current_exc_push(t386_exc.clone());
                    let t391_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t391_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t390_matched {
                    py_raise_value(t386_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("gini_coefficient"), v_str("shannon_entropy")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&py_call_no_kw(&py_builtin("any"), &[{ let v_target = v_target.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t392_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t392_pull = t392_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t393_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t393_item) = t393_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t393_item);
                return Some(v_bool(py_compare_op("<", &cell_load(&v_item, "item"), &v_int(0))));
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
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは0 以上の数値だけのリストです"]))]));
        }
        let t395_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_total = v_total.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_name = v_name.clone(); let v_weighted = v_weighted.clone(); let v_ordered = v_ordered.clone(); let v_result = v_result.clone(); let v_line = v_line.clone(); move || {
    cell_store(&v_total, py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[cell_load(&v_target, "target")]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("gini_coefficient")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_total, "total"), &v_int(0)))) {
            signal_return(v_float(0.0));
        }
        cell_store(&v_weighted, py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_ordered = v_ordered.clone(); {
    let v_item = cell(v_unbound());
    let v_position = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_no_kw(&py_builtin("enumerate"), &[cell_load(&v_ordered, "ordered")])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t397_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let v_position = v_position.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t397_pull = t397_pull.clone(); let v_ordered = v_ordered.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t398_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t398_item) = t398_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t399_unpack = py_unpack(&t398_item, 2);
                cell_store(&v_position, t399_unpack[0].clone());
                cell_store(&v_item, t399_unpack[1].clone());
                return Some(py_bin_op("*", &py_bin_op("+", &cell_load(&v_position, "position"), &v_int(1)), &cell_load(&v_item, "item")));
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
        cell_store(&v_result, py_bin_op("-", &py_bin_op("/", &py_bin_op("*", &v_int(2), &cell_load(&v_weighted, "weighted")), &py_bin_op("*", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &cell_load(&v_total, "total"))), &py_bin_op("/", &py_bin_op("+", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &v_int(1)), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]))));
        signal_return(py_call_no_kw(&py_builtin("max"), &[v_float(0.0), py_call_no_kw(&py_builtin("min"), &[v_float(1.0), py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[cell_load(&v_result, "result"), cell_load(&v_line, "line")])])]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_total, "total"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": shannon_entropy の合計は正の数値にしてください"]))]));
    }
    signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_bin_op("+", &py_unary("-", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_target = v_target.clone(); let v_total = v_total.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t400_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t400_pull = t400_pull.clone(); let v_target = v_target.clone(); let v_total = v_total.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t401_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t401_item) = t401_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t401_item);
                if !(py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_item, "item"), &v_int(0))))) { continue; }
                return Some(py_bin_op("*", &py_bin_op("/", &cell_load(&v_item, "item"), &cell_load(&v_total, "total")), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "log2", &[py_bin_op("/", &cell_load(&v_item, "item"), &cell_load(&v_total, "total"))])));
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
} }])), &v_float(0.0)), cell_load(&v_line, "line")]));
} }));
        match t395_result {
            Ok(()) => {}
            Err(t396_exc) => {
                let t396_exc = match t396_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t402_matched = false;
                if !t402_matched && py_exc_matches(&t396_exc, &py_builtin("OverflowError")) {
                    t402_matched = true;
                    py_current_exc_push(t396_exc.clone());
                    let t403_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t403_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t402_matched {
                    py_raise_value(t396_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("standard_error")))) {
        if py_truthy(&v_bool(py_compare_op("<", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &v_int(2)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": standard_error には 2 個以上の数値が必要です"]))]));
        }
        let t405_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_mean = v_mean.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_squared = v_squared.clone(); let v_line = v_line.clone(); move || {
    cell_store(&v_mean, py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[cell_load(&v_target, "target")]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])));
    cell_store(&v_squared, py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_target = v_target.clone(); let v_mean = v_mean.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t407_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t407_pull = t407_pull.clone(); let v_target = v_target.clone(); let v_mean = v_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t408_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t408_item) = t408_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t408_item);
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
    signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "sqrt", &[py_bin_op("/", &py_bin_op("/", &cell_load(&v_squared, "squared"), &py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &v_int(1))), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]))]), cell_load(&v_line, "line")]));
} }));
        match t405_result {
            Ok(()) => {}
            Err(t406_exc) => {
                let t406_exc = match t406_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t409_matched = false;
                if !t409_matched && py_exc_matches(&t406_exc, &py_builtin("OverflowError")) {
                    t409_matched = true;
                    py_current_exc_push(t406_exc.clone());
                    let t410_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t410_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t409_matched {
                    py_raise_value(t406_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("winsorized_mean")))) {
        cell_store(&v_percent, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
        if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics._is_number"), "_is_number"), &[cell_load(&v_percent, "percent")]))), { let v_percent = v_percent.clone(); move || py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_percent, "percent"), py_builtin("float")]), { let v_percent = v_percent.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "isfinite", &[cell_load(&v_percent, "percent")]))) }) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": winsorized_mean の割合は有限の数値で書いてください"]))]));
        }
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_percent, "percent"), &v_int(0))), { let v_percent = v_percent.clone(); move || v_bool(py_compare_op(">=", &cell_load(&v_percent, "percent"), &v_int(50))) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": winsorized_mean の割合は 0 以上 50 未満で書いてください"]))]));
        }
        cell_store(&v_cut, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "floor", &[py_bin_op("/", &py_bin_op("*", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_ordered, "ordered")]), &cell_load(&v_percent, "percent")), &v_int(100))]));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_cut, "cut"), &v_int(0)))) {
            cell_store(&v_kept, cell_load(&v_ordered, "ordered"));
        } else {
            cell_store(&v_kept, py_bin_op("+", &py_bin_op("+", &py_bin_op("*", &v_list(vec![py_subscript(&cell_load(&v_ordered, "ordered"), &cell_load(&v_cut, "cut"))]), &cell_load(&v_cut, "cut")), &py_subscript(&cell_load(&v_ordered, "ordered"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_cut, "cut"), stop: py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_ordered, "ordered")]), &cell_load(&v_cut, "cut")), step: v_none() })))), &py_bin_op("*", &v_list(vec![py_subscript(&cell_load(&v_ordered, "ordered"), &py_bin_op("-", &py_unary("-", &cell_load(&v_cut, "cut")), &v_int(1)))]), &cell_load(&v_cut, "cut"))));
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[cell_load(&v_kept, "kept")]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_kept, "kept")])), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("weighted_mean"), v_str("weighted_variance"), v_str("weighted_standard_deviation"), v_str("weighted_median")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_weights, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_numeric_list", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        if py_truthy(&v_bool(!py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_weights, "weights")]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の値と重みは同じ長さにしてください"]))]));
        }
        if py_truthy(&py_call_no_kw(&py_builtin("any"), &[{ let v_weights = v_weights.clone(); {
    let v_weight = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_weights, "weights")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t411_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_weight = v_weight.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t411_pull = t411_pull.clone(); let v_weights = v_weights.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t412_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t412_item) = t412_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_weight, t412_item);
                return Some(v_bool(py_compare_op("<", &cell_load(&v_weight, "weight"), &v_int(0))));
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
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の重みは0 以上の数値で書いてください"]))]));
        }
        cell_store(&v_total_weight, py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[cell_load(&v_weights, "weights")]));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_total_weight, "total_weight"), &v_int(0)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の重みの合計は正の数値にしてください"]))]));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("weighted_median")))) {
            cell_store(&v_accumulated, v_int(0));
            let t413_iter = py_iterate(&py_call_no_kw(&py_builtin("sorted"), &[py_call(&py_builtin("zip"), &[cell_load(&v_target, "target"), cell_load(&v_weights, "weights")], &py_kwargs(vec![(Some("strict"), v_bool(true))]))]));
            loop {
                let Some(t415_item) = py_iter_next(&t413_iter) else { break; };
                let t416_unpack = py_unpack(&t415_item, 2);
                cell_store(&v_item, t416_unpack[0].clone());
                cell_store(&v_weight, t416_unpack[1].clone());
                cell_store(&v_accumulated, py_aug_assign("+", &cell_load(&v_accumulated, "accumulated"), &cell_load(&v_weight, "weight")));
                if py_truthy(&v_bool(py_compare_op(">=", &py_bin_op("*", &cell_load(&v_accumulated, "accumulated"), &v_int(2)), &cell_load(&v_total_weight, "total_weight")))) {
                    signal_return(cell_load(&v_item, "item"));
                }
            }
            py_raise_obj(&py_call_no_kw(&py_builtin("AssertionError"), &[v_str("到達しない")]));
        }
        let t418_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_weighted_mean = v_weighted_mean.clone(); let v_target = v_target.clone(); let v_weights = v_weights.clone(); let v_total_weight = v_total_weight.clone(); let v_name = v_name.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); let v_weighted_variance = v_weighted_variance.clone(); move || {
    cell_store(&v_weighted_mean, py_bin_op("/", &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "fsum", &[{ let v_target = v_target.clone(); let v_weights = v_weights.clone(); {
    let v_item = cell(v_unbound());
    let v_weight = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("zip"), &[cell_load(&v_target, "target"), cell_load(&v_weights, "weights")], &py_kwargs(vec![(Some("strict"), v_bool(true))]))));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t420_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let v_weight = v_weight.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t420_pull = t420_pull.clone(); let v_target = v_target.clone(); let v_weights = v_weights.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t421_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t421_item) = t421_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t422_unpack = py_unpack(&t421_item, 2);
                cell_store(&v_item, t422_unpack[0].clone());
                cell_store(&v_weight, t422_unpack[1].clone());
                return Some(py_bin_op("*", &cell_load(&v_item, "item"), &cell_load(&v_weight, "weight")));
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
} }]), &cell_load(&v_total_weight, "total_weight")));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("weighted_mean")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[cell_load(&v_weighted_mean, "weighted_mean"), cell_load(&v_line, "line")]));
    }
    cell_store(&v_weighted_variance, py_bin_op("/", &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "fsum", &[{ let v_target = v_target.clone(); let v_weights = v_weights.clone(); let v_weighted_mean = v_weighted_mean.clone(); {
    let v_item = cell(v_unbound());
    let v_weight = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("zip"), &[cell_load(&v_target, "target"), cell_load(&v_weights, "weights")], &py_kwargs(vec![(Some("strict"), v_bool(true))]))));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t423_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let v_weight = v_weight.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t423_pull = t423_pull.clone(); let v_target = v_target.clone(); let v_weights = v_weights.clone(); let v_weighted_mean = v_weighted_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t424_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t424_item) = t424_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t425_unpack = py_unpack(&t424_item, 2);
                cell_store(&v_item, t425_unpack[0].clone());
                cell_store(&v_weight, t425_unpack[1].clone());
                return Some(py_bin_op("*", &cell_load(&v_weight, "weight"), &py_bin_op("**", &py_bin_op("-", &cell_load(&v_item, "item"), &cell_load(&v_weighted_mean, "weighted_mean")), &v_int(2))));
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
} }]), &cell_load(&v_total_weight, "total_weight")));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("weighted_variance")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[cell_load(&v_weighted_variance, "weighted_variance"), cell_load(&v_line, "line")]));
    }
    signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "sqrt", &[cell_load(&v_weighted_variance, "weighted_variance")]), cell_load(&v_line, "line")]));
} }));
        match t418_result {
            Ok(()) => {}
            Err(t419_exc) => {
                let t419_exc = match t419_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t426_matched = false;
                if !t426_matched && py_exc_matches(&t419_exc, &py_builtin("OverflowError")) {
                    t426_matched = true;
                    py_current_exc_push(t419_exc.clone());
                    let t427_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t427_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t426_matched {
                    py_raise_value(t419_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("histogram_counts")))) {
        cell_store(&v_bins, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
        if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics._is_number"), "_is_number"), &[cell_load(&v_bins, "bins")]))), { let v_bins = v_bins.clone(); move || py_or(&v_bool(!py_eq(&py_call_no_kw(&py_builtin("int"), &[cell_load(&v_bins, "bins")]), &cell_load(&v_bins, "bins"))), { let v_bins = v_bins.clone(); move || py_or(&v_bool(py_compare_op("<", &cell_load(&v_bins, "bins"), &v_int(1))), { let v_bins = v_bins.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_bins, "bins"), &v_int(10000))) }) }) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": histogram_counts の区間数は 1 から 10000 までの整数で書いてください"]))]));
        }
        cell_store(&v_counts, py_bin_op("*", &v_list(vec![v_int(0)]), &py_call_no_kw(&py_builtin("int"), &[cell_load(&v_bins, "bins")])));
        cell_store(&v_low, py_subscript(&cell_load(&v_ordered, "ordered"), &v_int(0)));
        cell_store(&v_width, py_bin_op("/", &py_bin_op("-", &py_subscript(&cell_load(&v_ordered, "ordered"), &py_unary("-", &v_int(1))), &cell_load(&v_low, "low")), &py_call_no_kw(&py_builtin("int"), &[cell_load(&v_bins, "bins")])));
        let t428_iter = py_iterate(&cell_load(&v_target, "target"));
        loop {
            let Some(t430_item) = py_iter_next(&t428_iter) else { break; };
            cell_store(&v_item, t430_item);
            if py_truthy(&v_bool(py_eq(&cell_load(&v_width, "width"), &v_int(0)))) {
                let t431_obj = cell_load(&v_counts, "counts");
                let t432_idx = v_int(0);
                py_set_item(&t431_obj, &t432_idx, &py_aug_assign("+", &py_subscript(&t431_obj, &t432_idx), &v_int(1)));
            } else {
                cell_store(&v_index, py_call_no_kw(&py_builtin("min"), &[py_call_no_kw(&py_builtin("int"), &[py_bin_op("/", &py_bin_op("-", &cell_load(&v_item, "item"), &cell_load(&v_low, "low")), &cell_load(&v_width, "width"))]), py_bin_op("-", &py_call_no_kw(&py_builtin("int"), &[cell_load(&v_bins, "bins")]), &v_int(1))]));
                let t433_obj = cell_load(&v_counts, "counts");
                let t434_idx = cell_load(&v_index, "index");
                py_set_item(&t433_obj, &t434_idx, &py_aug_assign("+", &py_subscript(&t433_obj, &t434_idx), &v_int(1)));
            }
        }
        signal_return(cell_load(&v_counts, "counts"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("trimmed_mean")))) {
        cell_store(&v_percent, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
        if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics._is_number"), "_is_number"), &[cell_load(&v_percent, "percent")]))), { let v_percent = v_percent.clone(); move || py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_percent, "percent"), py_builtin("float")]), { let v_percent = v_percent.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "isfinite", &[cell_load(&v_percent, "percent")]))) }) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": trimmed_mean の割合は有限の数値で書いてください"]))]));
        }
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_percent, "percent"), &v_int(0))), { let v_percent = v_percent.clone(); move || v_bool(py_compare_op(">=", &cell_load(&v_percent, "percent"), &v_int(50))) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": trimmed_mean の割合は 0 以上 50 未満で書いてください"]))]));
        }
        cell_store(&v_cut, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "floor", &[py_bin_op("/", &py_bin_op("*", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_ordered, "ordered")]), &cell_load(&v_percent, "percent")), &v_int(100))]));
        cell_store(&v_kept, py_subscript(&cell_load(&v_ordered, "ordered"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_cut, "cut"), stop: py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_ordered, "ordered")]), &cell_load(&v_cut, "cut")), step: v_none() }))));
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[cell_load(&v_kept, "kept")]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_kept, "kept")])), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("geometric_mean"), v_str("harmonic_mean")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&py_call_no_kw(&py_builtin("any"), &[{ let v_target = v_target.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t435_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t435_pull = t435_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t436_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t436_item) = t436_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t436_item);
                return Some(v_bool(py_compare_op("<=", &cell_load(&v_item, "item"), &v_int(0))));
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
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは正の数値だけのリストです"]))]));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("geometric_mean")))) {
            if py_truthy(&py_call_no_kw(&py_builtin("all"), &[{ let v_target = v_target.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t437_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t437_pull = t437_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t438_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t438_item) = t438_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t438_item);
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
} }])) {
                signal_return(py_call_no_kw(&py_builtin("float"), &[py_subscript(&cell_load(&v_target, "target"), &v_int(0))]));
            }
            signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "exp", &[py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_target = v_target.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t439_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t439_pull = t439_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t440_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t440_item) = t440_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t440_item);
                return Some(py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "log", &[cell_load(&v_item, "item")]));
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
} }]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]))]), cell_load(&v_line, "line")]));
        }
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_bin_op("/", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_target = v_target.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t441_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t441_pull = t441_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t442_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t442_item) = t442_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t442_item);
                return Some(py_bin_op("/", &v_int(1), &cell_load(&v_item, "item")));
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
} }])), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("root_mean_square")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "sqrt", &[py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_target = v_target.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t443_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t443_pull = t443_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t444_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t444_item) = t444_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t444_item);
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
} }]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]))]), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("median_absolute_deviation")))) {
        cell_store(&v_center, py_call_method_no_kw(&cell_load(&v_self, "self"), "_percentile_value", &[cell_load(&v_ordered, "ordered"), v_int(50), cell_load(&v_line, "line")]));
        cell_store(&v_deviations, py_call_no_kw(&py_builtin("sorted"), &[{ let v_target = v_target.clone(); let v_center = v_center.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t445_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t445_pull = t445_pull.clone(); let v_target = v_target.clone(); let v_center = v_center.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t446_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t446_item) = t446_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t446_item);
                return Some(py_call_no_kw(&py_builtin("abs"), &[py_bin_op("-", &cell_load(&v_item, "item"), &cell_load(&v_center, "center"))]));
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
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_percentile_value", &[cell_load(&v_deviations, "deviations"), v_int(50), cell_load(&v_line, "line")]), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("mean_absolute_deviation"), v_str("coefficient_of_variation")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_mean, py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[cell_load(&v_target, "target")]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("mean_absolute_deviation")))) {
            signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_target = v_target.clone(); let v_mean = v_mean.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t447_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t447_pull = t447_pull.clone(); let v_target = v_target.clone(); let v_mean = v_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t448_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t448_item) = t448_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t448_item);
                return Some(py_call_no_kw(&py_builtin("abs"), &[py_bin_op("-", &cell_load(&v_item, "item"), &cell_load(&v_mean, "mean"))]));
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
} }]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])), cell_load(&v_line, "line")]));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_mean, "mean"), &v_int(0)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 平均が 0 のリストのcoefficient_of_variation は求められません"]))]));
        }
        cell_store(&v_deviation, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "sqrt", &[py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_target = v_target.clone(); let v_mean = v_mean.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t449_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t449_pull = t449_pull.clone(); let v_target = v_target.clone(); let v_mean = v_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t450_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t450_item) = t450_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t450_item);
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
} }]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]))]));
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_statistic", &[py_bin_op("/", &cell_load(&v_deviation, "deviation"), &py_call_no_kw(&py_builtin("abs"), &[cell_load(&v_mean, "mean")])), cell_load(&v_line, "line")]));
    }
    cell_store(&v_sample, py_call_method_no_kw(&cell_load(&v_name, "name"), "startswith", &[v_str("sample_")]));
    if py_truthy(&py_and(&cell_load(&v_sample, "sample"), { let v_target = v_target.clone(); move || v_bool(py_compare_op("<", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &v_int(2))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " には 2 個以上の数値が必要です"]))]));
    }
    let t452_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_mean = v_mean.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_squared = v_squared.clone(); let v_divisor = v_divisor.clone(); let v_sample = v_sample.clone(); let v_variance = v_variance.clone(); move || {
    cell_store(&v_mean, py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[cell_load(&v_target, "target")]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")])));
    cell_store(&v_squared, py_call_method_no_kw(&cell_load(&v_self, "self"), "_sum_statistic", &[{ let v_target = v_target.clone(); let v_mean = v_mean.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t454_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t454_pull = t454_pull.clone(); let v_target = v_target.clone(); let v_mean = v_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t455_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t455_item) = t455_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t455_item);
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
    cell_store(&v_divisor, py_cond(py_truthy(&cell_load(&v_sample, "sample")), { let v_target = v_target.clone(); move || py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]), &v_int(1)) }, { let v_target = v_target.clone(); move || py_call_no_kw(&py_builtin("len"), &[cell_load(&v_target, "target")]) }));
    cell_store(&v_variance, py_bin_op("/", &cell_load(&v_squared, "squared"), &cell_load(&v_divisor, "divisor")));
} }));
    match t452_result {
        Ok(()) => {}
        Err(t453_exc) => {
            let t453_exc = match t453_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t456_matched = false;
            if !t456_matched && py_exc_matches(&t453_exc, &py_builtin("OverflowError")) {
                t456_matched = true;
                py_current_exc_push(t453_exc.clone());
                let t457_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
} }));
                py_current_exc_pop();
                if let Err(payload) = t457_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t456_matched {
                py_raise_value(t453_exc);
            }
        }
    }
    if py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_variance, "variance"), py_builtin("float")]), { let v_variance = v_variance.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "isfinite", &[cell_load(&v_variance, "variance")]))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
    }
    if py_truthy(&py_call_method_no_kw(&cell_load(&v_name, "name"), "endswith", &[v_str("variance")])) {
        signal_return(cell_load(&v_variance, "variance"));
    }
    signal_return(py_call_method_no_kw(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "sqrt", &[cell_load(&v_variance, "variance")]));
} })
}))], t1_class_vars.clone());
    g_set("_evaluator_statistics._StatisticsMixin", t458_class);
}
