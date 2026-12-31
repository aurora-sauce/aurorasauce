// 📌 生成コード: src/asl/_evaluator_statistics.py から gen.py で変換（手編集しない）
#![allow(unused_variables, unused_mut, dead_code)]
use crate::*;

pub fn asl_init__evaluator_statistics() {
    g_set("_evaluator_statistics.math", py_module_of("math"));
    g_set("_evaluator_statistics.AslRuntimeError", py_load_global(&g_get("_evaluator_common.AslRuntimeError"), "AslRuntimeError"));
    g_set("_evaluator_statistics._is_number", py_load_global(&g_get("_evaluator_common._is_number"), "_is_number"));
    let t1_class_vars: std::rc::Rc<std::cell::RefCell<std::collections::HashMap<String, Value>>> = std::rc::Rc::new(std::cell::RefCell::new(std::collections::HashMap::new()));
    let t480_class = py_make_class("_StatisticsMixin", vec![], vec![("_statistics_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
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
    cell_store(&v_target, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_numeric_list"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("mode"), v_str("modes")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_counts, py_dict_literal(vec![]));
        let t3_iter = py_iterate(&cell_load(&v_target, "target"));
        loop {
            let Some(t5_item) = py_iter_next(&t3_iter) else { break; };
            cell_store(&v_item, t5_item);
            let t6_code = py_run_loop_body({ let v_counts = v_counts.clone(); let v_item = v_item.clone(); move || {
    py_set_item(&cell_load(&v_counts, "counts"), &cell_load(&v_item, "item"), &py_bin_op("+", &py_call(&py_attr(&cell_load(&v_counts, "counts"), "get"), &vec![cell_load(&v_item, "item"), v_int(0)], &Vec::new()), &v_int(1)));
} });
            if t6_code == 1 { break; }
        }
        cell_store(&v_highest, py_call(&py_builtin("max"), &vec![py_call(&py_attr(&cell_load(&v_counts, "counts"), "values"), &Vec::new(), &Vec::new())], &Vec::new()));
        cell_store(&v_winners, py_call(&py_builtin("sorted"), &vec![{ let v_counts = v_counts.clone(); let v_highest = v_highest.clone(); {
    let v_count = cell(v_unbound());
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_attr(&cell_load(&v_counts, "counts"), "items"), &Vec::new(), &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t7_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_count = v_count.clone(); let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t7_pull = t7_pull.clone(); let v_counts = v_counts.clone(); let v_highest = v_highest.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t8_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t8_item) = t8_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t9_unpack = py_unpack(&t8_item, 2);
                cell_store(&v_value, t9_unpack[0].clone());
                cell_store(&v_count, t9_unpack[1].clone());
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
} }], &Vec::new()));
        signal_return(py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("mode")))), { let v_winners = v_winners.clone(); move || py_subscript(&cell_load(&v_winners, "winners"), &v_int(0)) }, { let v_winners = v_winners.clone(); move || cell_load(&v_winners, "winners") }));
    }
    cell_store(&v_ordered, py_call(&py_builtin("sorted"), &vec![cell_load(&v_target, "target")], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("minimum")))) {
        signal_return(py_subscript(&cell_load(&v_ordered, "ordered"), &v_int(0)));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("maximum")))) {
        signal_return(py_subscript(&cell_load(&v_ordered, "ordered"), &py_unary("-", &v_int(1))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("median")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_percentile_value"), &vec![cell_load(&v_ordered, "ordered"), v_int(50), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("quartiles")))) {
        signal_return(v_list(vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_percentile_value"), &vec![cell_load(&v_ordered, "ordered"), v_int(25), cell_load(&v_line, "line")], &Vec::new()), py_call(&py_attr(&cell_load(&v_self, "self"), "_percentile_value"), &vec![cell_load(&v_ordered, "ordered"), v_int(50), cell_load(&v_line, "line")], &Vec::new()), py_call(&py_attr(&cell_load(&v_self, "self"), "_percentile_value"), &vec![cell_load(&v_ordered, "ordered"), v_int(75), cell_load(&v_line, "line")], &Vec::new())]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("percentile")))) {
        cell_store(&v_percent, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
        if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_load_global(&g_get("_evaluator_statistics._is_number"), "_is_number"), &vec![cell_load(&v_percent, "percent")], &Vec::new()))), { let v_percent = v_percent.clone(); move || py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_percent, "percent"), py_builtin("float")], &Vec::new()), { let v_percent = v_percent.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "isfinite"), &vec![cell_load(&v_percent, "percent")], &Vec::new()))) }) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": percentile の百分位は有限の数値で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_percent, "percent"), &v_int(0))), { let v_percent = v_percent.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_percent, "percent"), &v_int(100))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": percentile の百分位は 0 から 100 の間で書いてください"]))], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_percentile_value"), &vec![cell_load(&v_ordered, "ordered"), cell_load(&v_percent, "percent"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("cumulative_average")))) {
        let t11_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_result = v_result.clone(); let v_total = v_total.clone(); let v_position = v_position.clone(); let v_item = v_item.clone(); let v_target = v_target.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); move || {
    cell_store(&v_result, v_list(vec![]));
    cell_store(&v_total, v_int(0));
    let t13_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_target, "target")], &py_kwargs(vec![(Some("start"), v_int(1))])));
    loop {
        let Some(t15_item) = py_iter_next(&t13_iter) else { break; };
        let t16_unpack = py_unpack(&t15_item, 2);
        cell_store(&v_position, t16_unpack[0].clone());
        cell_store(&v_item, t16_unpack[1].clone());
        let t17_code = py_run_loop_body({ let v_total = v_total.clone(); let v_item = v_item.clone(); let v_result = v_result.clone(); let v_self = v_self.clone(); let v_position = v_position.clone(); let v_line = v_line.clone(); move || {
    cell_store(&v_total, py_aug_assign("+", &cell_load(&v_total, "total"), &cell_load(&v_item, "item")));
    let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_bin_op("/", &cell_load(&v_total, "total"), &cell_load(&v_position, "position")), cell_load(&v_line, "line")], &Vec::new())], &Vec::new());
} });
        if t17_code == 1 { break; }
    }
    signal_return(cell_load(&v_result, "result"));
} }));
        match t11_result {
            Ok(()) => {}
            Err(t12_exc) => {
                let t12_exc = match t12_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t18_matched = false;
                if !t18_matched && py_exc_matches(&t12_exc, &py_builtin("OverflowError")) {
                    t18_matched = true;
                    py_current_exc_push(t12_exc.clone());
                    let t19_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t19_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t18_matched {
                    py_raise_value(t12_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("cumulative_product"), v_str("cumulative_maximum"), v_str("cumulative_minimum"), v_str("successive_differences"), v_str("relative_frequencies")]), &cell_load(&v_name, "name")))) {
        let t21_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_name = v_name.clone(); let v_target = v_target.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); let v_counts = v_counts.clone(); let v_item = v_item.clone(); let v_result = v_result.clone(); let v_current = v_current.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("successive_differences")))) {
        signal_return({ let v_target = v_target.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); {
    let v_position = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t23_iter = py_iterate(&py_call(&py_builtin("range"), &vec![py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &v_int(1))], &Vec::new()));
    loop {
        let Some(t24_item) = py_iter_next(&t23_iter) else { break; };
        cell_store(&v_position, t24_item);
        items.push(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_bin_op("-", &py_subscript(&cell_load(&v_target, "target"), &py_bin_op("+", &cell_load(&v_position, "position"), &v_int(1))), &py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_position, "position"))), cell_load(&v_line, "line")], &Vec::new()));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("relative_frequencies")))) {
        cell_store(&v_counts, py_dict_literal(vec![]));
        let t25_iter = py_iterate(&cell_load(&v_target, "target"));
        loop {
            let Some(t27_item) = py_iter_next(&t25_iter) else { break; };
            cell_store(&v_item, t27_item);
            let t28_code = py_run_loop_body({ let v_counts = v_counts.clone(); let v_item = v_item.clone(); move || {
    py_set_item(&cell_load(&v_counts, "counts"), &cell_load(&v_item, "item"), &py_bin_op("+", &py_call(&py_attr(&cell_load(&v_counts, "counts"), "get"), &vec![cell_load(&v_item, "item"), v_int(0)], &Vec::new()), &v_int(1)));
} });
            if t28_code == 1 { break; }
        }
        signal_return({ let v_counts = v_counts.clone(); let v_target = v_target.clone(); {
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t29_iter = py_iterate(&py_call(&py_builtin("sorted"), &vec![cell_load(&v_counts, "counts")], &Vec::new()));
    loop {
        let Some(t30_item) = py_iter_next(&t29_iter) else { break; };
        cell_store(&v_value, t30_item);
        items.push(v_list(vec![cell_load(&v_value, "value"), py_bin_op("/", &py_subscript(&cell_load(&v_counts, "counts"), &cell_load(&v_value, "value")), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()))]));
    }
    v_list(items)
} });
    }
    cell_store(&v_result, v_list(vec![]));
    cell_store(&v_current, py_subscript(&cell_load(&v_target, "target"), &v_int(0)));
    let t31_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t33_item) = py_iter_next(&t31_iter) else { break; };
        cell_store(&v_item, t33_item);
        let t34_code = py_run_loop_body({ let v_name = v_name.clone(); let v_result = v_result.clone(); let v_current = v_current.clone(); let v_item = v_item.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("cumulative_product")))) {
        if py_truthy(&cell_load(&v_result, "result")) {
            cell_store(&v_current, py_bin_op("*", &cell_load(&v_current, "current"), &cell_load(&v_item, "item")));
        }
    } else {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("cumulative_maximum")))) {
            cell_store(&v_current, py_call(&py_builtin("max"), &vec![cell_load(&v_current, "current"), cell_load(&v_item, "item")], &Vec::new()));
        } else {
            cell_store(&v_current, py_call(&py_builtin("min"), &vec![cell_load(&v_current, "current"), cell_load(&v_item, "item")], &Vec::new()));
        }
    }
    let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![cell_load(&v_current, "current"), cell_load(&v_line, "line")], &Vec::new())], &Vec::new());
} });
        if t34_code == 1 { break; }
    }
    signal_return(cell_load(&v_result, "result"));
} }));
        match t21_result {
            Ok(()) => {}
            Err(t22_exc) => {
                let t22_exc = match t22_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t35_matched = false;
                if !t35_matched && py_exc_matches(&t22_exc, &py_builtin("OverflowError")) {
                    t35_matched = true;
                    py_current_exc_push(t22_exc.clone());
                    let t36_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t36_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t35_matched {
                    py_raise_value(t22_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("five_number_summary"), v_str("quartile_deviation"), v_str("bowley_skewness")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_first, py_call(&py_attr(&cell_load(&v_self, "self"), "_percentile_value"), &vec![cell_load(&v_ordered, "ordered"), v_int(25), cell_load(&v_line, "line")], &Vec::new()));
        cell_store(&v_center, py_call(&py_attr(&cell_load(&v_self, "self"), "_percentile_value"), &vec![cell_load(&v_ordered, "ordered"), v_int(50), cell_load(&v_line, "line")], &Vec::new()));
        cell_store(&v_third, py_call(&py_attr(&cell_load(&v_self, "self"), "_percentile_value"), &vec![cell_load(&v_ordered, "ordered"), v_int(75), cell_load(&v_line, "line")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("five_number_summary")))) {
            signal_return(v_list(vec![py_subscript(&cell_load(&v_ordered, "ordered"), &v_int(0)), cell_load(&v_first, "first"), cell_load(&v_center, "center"), cell_load(&v_third, "third"), py_subscript(&cell_load(&v_ordered, "ordered"), &py_unary("-", &v_int(1)))]));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("quartile_deviation")))) {
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_bin_op("/", &py_bin_op("-", &cell_load(&v_third, "third"), &cell_load(&v_first, "first")), &v_int(2)), cell_load(&v_line, "line")], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_third, "third"), &cell_load(&v_first, "first")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 四分位範囲が 0 のリストのbowley_skewness は求められません"]))], &Vec::new()));
        }
        cell_store(&v_result, py_bin_op("/", &py_bin_op("-", &py_bin_op("+", &cell_load(&v_third, "third"), &cell_load(&v_first, "first")), &py_bin_op("*", &v_int(2), &cell_load(&v_center, "center"))), &py_bin_op("-", &cell_load(&v_third, "third"), &cell_load(&v_first, "first"))));
        signal_return(py_call(&py_builtin("max"), &vec![py_unary("-", &v_float(1.0)), py_call(&py_builtin("min"), &vec![v_float(1.0), py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![cell_load(&v_result, "result"), cell_load(&v_line, "line")], &Vec::new())], &Vec::new())], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("median_skewness")))) {
        let t38_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_mean = v_mean.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_squared = v_squared.clone(); let v_line = v_line.clone(); let v_center = v_center.clone(); let v_ordered = v_ordered.clone(); move || {
    cell_store(&v_mean, py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![cell_load(&v_target, "target")], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())));
    cell_store(&v_squared, py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_target = v_target.clone(); let v_mean = v_mean.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t40_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t40_pull = t40_pull.clone(); let v_target = v_target.clone(); let v_mean = v_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t41_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t41_item) = t41_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t41_item);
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
} }], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_squared, "squared"), &v_int(0)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 一定の値だけのリストのmedian_skewness は求められません"]))], &Vec::new()));
    }
    cell_store(&v_center, py_call(&py_attr(&cell_load(&v_self, "self"), "_percentile_value"), &vec![cell_load(&v_ordered, "ordered"), v_int(50), cell_load(&v_line, "line")], &Vec::new()));
    signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_bin_op("/", &py_bin_op("*", &v_int(3), &py_bin_op("-", &cell_load(&v_mean, "mean"), &cell_load(&v_center, "center"))), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "sqrt"), &vec![cell_load(&v_squared, "squared")], &Vec::new())), cell_load(&v_line, "line")], &Vec::new()));
} }));
        match t38_result {
            Ok(()) => {}
            Err(t39_exc) => {
                let t39_exc = match t39_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t42_matched = false;
                if !t42_matched && py_exc_matches(&t39_exc, &py_builtin("OverflowError")) {
                    t42_matched = true;
                    py_current_exc_push(t39_exc.clone());
                    let t43_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t43_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t42_matched {
                    py_raise_value(t39_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("herfindahl_index"), v_str("simpson_diversity"), v_str("top_share"), v_str("bottom_share")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&py_call(&py_builtin("any"), &vec![{ let v_target = v_target.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t44_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t44_pull = t44_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t45_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t45_item) = t45_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t45_item);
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
} }], &Vec::new())) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは0 以上の数値だけのリストです"]))], &Vec::new()));
        }
        let t47_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_total = v_total.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_count = v_count.clone(); let v_values = v_values.clone(); let v_part = v_part.clone(); let v_ordered = v_ordered.clone(); let v_concentration = v_concentration.clone(); move || {
    cell_store(&v_total, py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![cell_load(&v_target, "target")], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_total, "total"), &v_int(0)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の合計は正の数値にしてください"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("top_share"), v_str("bottom_share")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_count, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("個数")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(1))), { let v_count = v_count.clone(); let v_target = v_target.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_count, "count"), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の個数は 1 以上で要素数以下にしてください"]))], &Vec::new()));
        }
        cell_store(&v_part, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("top_share")))), { let v_ordered = v_ordered.clone(); let v_count = v_count.clone(); move || py_subscript(&cell_load(&v_ordered, "ordered"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_unary("-", &cell_load(&v_count, "count")), stop: v_none(), step: v_none() }))) }, { let v_ordered = v_ordered.clone(); let v_count = v_count.clone(); move || py_subscript(&cell_load(&v_ordered, "ordered"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_count, "count"), step: v_none() }))) }));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![cell_load(&v_part, "part")], &Vec::new()), &cell_load(&v_total, "total")), cell_load(&v_line, "line")], &Vec::new()));
    }
    cell_store(&v_concentration, py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_target = v_target.clone(); let v_total = v_total.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t49_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t49_pull = t49_pull.clone(); let v_target = v_target.clone(); let v_total = v_total.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t50_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t50_item) = t50_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t50_item);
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
} }], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("herfindahl_index")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![cell_load(&v_concentration, "concentration"), cell_load(&v_line, "line")], &Vec::new()));
    }
    signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_bin_op("-", &v_int(1), &cell_load(&v_concentration, "concentration")), cell_load(&v_line, "line")], &Vec::new()));
} }));
        match t47_result {
            Ok(()) => {}
            Err(t48_exc) => {
                let t48_exc = match t48_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t51_matched = false;
                if !t51_matched && py_exc_matches(&t48_exc, &py_builtin("OverflowError")) {
                    t51_matched = true;
                    py_current_exc_push(t48_exc.clone());
                    let t52_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t52_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t51_matched {
                    py_raise_value(t48_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("minkowski_distance")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_minkowski_distance"), &vec![cell_load(&v_target, "target"), py_subscript(&cell_load(&v_values, "values"), &v_int(1)), py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("linear_predict")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_linear_predict"), &vec![cell_load(&v_target, "target"), py_subscript(&cell_load(&v_values, "values"), &v_int(1)), py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("covariance"), v_str("sample_covariance"), v_str("correlation"), v_str("linear_slope"), v_str("linear_intercept"), v_str("r_squared"), v_str("spearman_correlation"), v_str("kendall_tau"), v_str("mann_whitney_u"), v_str("cliffs_delta"), v_str("pooled_standard_deviation"), v_str("cohens_d"), v_str("hedges_g"), v_str("dot_product"), v_str("euclidean_distance"), v_str("manhattan_distance"), v_str("cosine_similarity"), v_str("glass_delta"), v_str("chebyshev_distance"), v_str("theil_sen_slope"), v_str("gamma_correlation"), v_str("kolmogorov_smirnov_statistic"), v_str("wasserstein_distance"), v_str("common_language_effect_size")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_paired_statistics"), &vec![cell_load(&v_name, "name"), cell_load(&v_target, "target"), py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("value_range")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_bin_op("-", &py_subscript(&cell_load(&v_ordered, "ordered"), &py_unary("-", &v_int(1))), &py_subscript(&cell_load(&v_ordered, "ordered"), &v_int(0))), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("interquartile_range")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_bin_op("-", &py_call(&py_attr(&cell_load(&v_self, "self"), "_percentile_value"), &vec![cell_load(&v_ordered, "ordered"), v_int(75), cell_load(&v_line, "line")], &Vec::new()), &py_call(&py_attr(&cell_load(&v_self, "self"), "_percentile_value"), &vec![cell_load(&v_ordered, "ordered"), v_int(25), cell_load(&v_line, "line")], &Vec::new())), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("deciles")))) {
        signal_return({ let v_self = v_self.clone(); let v_ordered = v_ordered.clone(); let v_line = v_line.clone(); {
    let v_percent = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t53_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(10), v_int(100), v_int(10)], &Vec::new()));
    loop {
        let Some(t54_item) = py_iter_next(&t53_iter) else { break; };
        cell_store(&v_percent, t54_item);
        items.push(py_call(&py_attr(&cell_load(&v_self, "self"), "_percentile_value"), &vec![cell_load(&v_ordered, "ordered"), cell_load(&v_percent, "percent"), cell_load(&v_line, "line")], &Vec::new()));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("quintiles")))) {
        signal_return({ let v_self = v_self.clone(); let v_ordered = v_ordered.clone(); let v_line = v_line.clone(); {
    let v_percent = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t55_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(20), v_int(100), v_int(20)], &Vec::new()));
    loop {
        let Some(t56_item) = py_iter_next(&t55_iter) else { break; };
        cell_store(&v_percent, t56_item);
        items.push(py_call(&py_attr(&cell_load(&v_self, "self"), "_percentile_value"), &vec![cell_load(&v_ordered, "ordered"), cell_load(&v_percent, "percent"), cell_load(&v_line, "line")], &Vec::new()));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("midrange")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_bin_op("/", &py_bin_op("+", &py_subscript(&cell_load(&v_ordered, "ordered"), &v_int(0)), &py_subscript(&cell_load(&v_ordered, "ordered"), &py_unary("-", &v_int(1)))), &v_int(2)), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("midhinge"), v_str("trimean"), v_str("iqr_outliers")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_first, py_call(&py_attr(&cell_load(&v_self, "self"), "_percentile_value"), &vec![cell_load(&v_ordered, "ordered"), v_int(25), cell_load(&v_line, "line")], &Vec::new()));
        cell_store(&v_third, py_call(&py_attr(&cell_load(&v_self, "self"), "_percentile_value"), &vec![cell_load(&v_ordered, "ordered"), v_int(75), cell_load(&v_line, "line")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("midhinge")))) {
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_bin_op("/", &py_bin_op("+", &cell_load(&v_first, "first"), &cell_load(&v_third, "third")), &v_int(2)), cell_load(&v_line, "line")], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("trimean")))) {
            cell_store(&v_center, py_call(&py_attr(&cell_load(&v_self, "self"), "_percentile_value"), &vec![cell_load(&v_ordered, "ordered"), v_int(50), cell_load(&v_line, "line")], &Vec::new()));
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_bin_op("/", &py_bin_op("+", &py_bin_op("+", &cell_load(&v_first, "first"), &py_bin_op("*", &v_int(2), &cell_load(&v_center, "center"))), &cell_load(&v_third, "third")), &v_int(4)), cell_load(&v_line, "line")], &Vec::new()));
        }
        cell_store(&v_spread, py_bin_op("-", &cell_load(&v_third, "third"), &cell_load(&v_first, "first")));
        signal_return({ let v_target = v_target.clone(); let v_first = v_first.clone(); let v_spread = v_spread.clone(); let v_third = v_third.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t57_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t58_item) = py_iter_next(&t57_iter) else { break; };
        cell_store(&v_item, t58_item);
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_item, "item"), &py_bin_op("-", &cell_load(&v_first, "first"), &py_bin_op("*", &v_float(1.5), &cell_load(&v_spread, "spread"))))), { let v_item = v_item.clone(); let v_third = v_third.clone(); let v_spread = v_spread.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_item, "item"), &py_bin_op("+", &cell_load(&v_third, "third"), &py_bin_op("*", &v_float(1.5), &cell_load(&v_spread, "spread"))))) })) {
            items.push(cell_load(&v_item, "item"));
        }
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("ranks"), v_str("dense_ranks"), v_str("competition_ranks")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("ranks")))) {
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_average_ranks"), &vec![cell_load(&v_target, "target")], &Vec::new()));
        }
        cell_store(&v_distinct, py_call(&py_builtin("sorted"), &vec![py_call(&py_builtin("set"), &vec![cell_load(&v_target, "target")], &Vec::new())], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("dense_ranks")))) {
            cell_store(&v_dense, { let v_distinct = v_distinct.clone(); {
    let v_position = cell(v_unbound());
    let v_value = cell(v_unbound());
    let result = v_dict();
    let t59_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_distinct, "distinct")], &Vec::new()));
    loop {
        let Some(t60_item) = py_iter_next(&t59_iter) else { break; };
        let t61_unpack = py_unpack(&t60_item, 2);
        cell_store(&v_position, t61_unpack[0].clone());
        cell_store(&v_value, t61_unpack[1].clone());
        py_dict_set(&result, &cell_load(&v_value, "value"), &py_bin_op("+", &cell_load(&v_position, "position"), &v_int(1)));
    }
    result
} });
            signal_return({ let v_target = v_target.clone(); let v_dense = v_dense.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t62_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t63_item) = py_iter_next(&t62_iter) else { break; };
        cell_store(&v_item, t63_item);
        items.push(py_subscript(&cell_load(&v_dense, "dense"), &cell_load(&v_item, "item")));
    }
    v_list(items)
} });
        }
        cell_store(&v_competition, { let v_distinct = v_distinct.clone(); let v_target = v_target.clone(); {
    let v_value = cell(v_unbound());
    let result = v_dict();
    let t64_iter = py_iterate(&cell_load(&v_distinct, "distinct"));
    loop {
        let Some(t65_item) = py_iter_next(&t64_iter) else { break; };
        cell_store(&v_value, t65_item);
        py_dict_set(&result, &cell_load(&v_value, "value"), &py_bin_op("+", &v_int(1), &py_call(&py_builtin("sum"), &vec![{ let v_target = v_target.clone(); let v_value = v_value.clone(); {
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
} }], &Vec::new())));
    }
    result
} });
        signal_return({ let v_target = v_target.clone(); let v_competition = v_competition.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t68_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t69_item) = py_iter_next(&t68_iter) else { break; };
        cell_store(&v_item, t69_item);
        items.push(py_subscript(&cell_load(&v_competition, "competition"), &cell_load(&v_item, "item")));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("percentile_rank")))) {
        cell_store(&v_value, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
        if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_load_global(&g_get("_evaluator_statistics._is_number"), "_is_number"), &vec![cell_load(&v_value, "value")], &Vec::new()))), { let v_value = v_value.clone(); move || py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("float")], &Vec::new()), { let v_value = v_value.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "isfinite"), &vec![cell_load(&v_value, "value")], &Vec::new()))) }) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": percentile_rank の値は有限の数値で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_below, py_call(&py_builtin("sum"), &vec![{ let v_target = v_target.clone(); let v_value = v_value.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t70_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t70_pull = t70_pull.clone(); let v_target = v_target.clone(); let v_value = v_value.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t71_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t71_item) = t71_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t71_item);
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
} }], &Vec::new()));
        cell_store(&v_equal, py_call(&py_builtin("sum"), &vec![{ let v_target = v_target.clone(); let v_value = v_value.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t72_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t72_pull = t72_pull.clone(); let v_target = v_target.clone(); let v_value = v_value.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t73_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t73_item) = t73_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t73_item);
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
} }], &Vec::new()));
        signal_return(py_bin_op("*", &py_bin_op("/", &py_bin_op("+", &cell_load(&v_below, "below"), &py_bin_op("/", &cell_load(&v_equal, "equal"), &v_int(2))), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())), &v_int(100)));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("skewness"), v_str("excess_kurtosis"), v_str("z_scores")]), &cell_load(&v_name, "name")))) {
        let t75_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_mean = v_mean.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_squared = v_squared.clone(); move || {
    cell_store(&v_mean, py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![cell_load(&v_target, "target")], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())));
    cell_store(&v_squared, py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_target = v_target.clone(); let v_mean = v_mean.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t77_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t77_pull = t77_pull.clone(); let v_target = v_target.clone(); let v_mean = v_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t78_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t78_item) = t78_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t78_item);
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
} }], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())));
} }));
        match t75_result {
            Ok(()) => {}
            Err(t76_exc) => {
                let t76_exc = match t76_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t79_matched = false;
                if !t79_matched && py_exc_matches(&t76_exc, &py_builtin("OverflowError")) {
                    t79_matched = true;
                    py_current_exc_push(t76_exc.clone());
                    let t80_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t80_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t79_matched {
                    py_raise_value(t76_exc);
                }
            }
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("z_scores")))) {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_squared, "squared"), &v_int(0)))) {
                signal_return(py_bin_op("*", &v_list(vec![v_float(0.0)]), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())));
            }
            cell_store(&v_deviation, py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "sqrt"), &vec![cell_load(&v_squared, "squared")], &Vec::new()));
            signal_return({ let v_target = v_target.clone(); let v_self = v_self.clone(); let v_mean = v_mean.clone(); let v_deviation = v_deviation.clone(); let v_line = v_line.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t81_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t82_item) = py_iter_next(&t81_iter) else { break; };
        cell_store(&v_item, t82_item);
        items.push(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_bin_op("/", &py_bin_op("-", &cell_load(&v_item, "item"), &cell_load(&v_mean, "mean")), &cell_load(&v_deviation, "deviation")), cell_load(&v_line, "line")], &Vec::new()));
    }
    v_list(items)
} });
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_squared, "squared"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 一定の値だけのリストの", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), "は求められません"]))], &Vec::new()));
        }
        let t84_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_name = v_name.clone(); let v_moment = v_moment.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_mean = v_mean.clone(); let v_squared = v_squared.clone(); let v_line = v_line.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("skewness")))) {
        cell_store(&v_moment, py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_target = v_target.clone(); let v_mean = v_mean.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t86_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t86_pull = t86_pull.clone(); let v_target = v_target.clone(); let v_mean = v_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t87_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t87_item) = t87_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t87_item);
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
} }], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_bin_op("/", &cell_load(&v_moment, "moment"), &py_bin_op("**", &cell_load(&v_squared, "squared"), &v_float(1.5))), cell_load(&v_line, "line")], &Vec::new()));
    }
    cell_store(&v_moment, py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_target = v_target.clone(); let v_mean = v_mean.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t88_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t88_pull = t88_pull.clone(); let v_target = v_target.clone(); let v_mean = v_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t89_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t89_item) = t89_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t89_item);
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
} }], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())));
    signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_bin_op("-", &py_bin_op("/", &cell_load(&v_moment, "moment"), &py_bin_op("**", &cell_load(&v_squared, "squared"), &v_int(2))), &v_int(3)), cell_load(&v_line, "line")], &Vec::new()));
} }));
        match t84_result {
            Ok(()) => {}
            Err(t85_exc) => {
                let t85_exc = match t85_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t90_matched = false;
                if !t90_matched && py_exc_matches(&t85_exc, &py_builtin("OverflowError")) {
                    t90_matched = true;
                    py_current_exc_push(t85_exc.clone());
                    let t91_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t91_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t90_matched {
                    py_raise_value(t85_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("rolling_sum"), v_str("rolling_minimum"), v_str("rolling_maximum"), v_str("rolling_median")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_window, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("窓の大きさ")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_window, "window"), &v_int(1))), { let v_window = v_window.clone(); let v_target = v_target.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_window, "window"), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の窓の大きさは 1 以上で要素数以下にしてください"]))], &Vec::new()));
        }
        let t93_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_result = v_result.clone(); let v_start = v_start.clone(); let v_target = v_target.clone(); let v_window = v_window.clone(); let v_part = v_part.clone(); let v_name = v_name.clone(); let v_value = v_value.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); move || {
    cell_store(&v_result, v_list(vec![]));
    let t95_iter = py_iterate(&py_call(&py_builtin("range"), &vec![py_bin_op("+", &py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &cell_load(&v_window, "window")), &v_int(1))], &Vec::new()));
    loop {
        let Some(t97_item) = py_iter_next(&t95_iter) else { break; };
        cell_store(&v_start, t97_item);
        let t98_code = py_run_loop_body({ let v_part = v_part.clone(); let v_target = v_target.clone(); let v_start = v_start.clone(); let v_window = v_window.clone(); let v_name = v_name.clone(); let v_value = v_value.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); let v_result = v_result.clone(); move || {
    cell_store(&v_part, py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_start, "start"), &cell_load(&v_window, "window")), step: v_none() }))));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("rolling_sum")))) {
        cell_store(&v_value, py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![cell_load(&v_part, "part")], &Vec::new()));
    } else {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("rolling_minimum")))) {
            cell_store(&v_value, py_call(&py_builtin("min"), &vec![cell_load(&v_part, "part")], &Vec::new()));
        } else {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("rolling_maximum")))) {
                cell_store(&v_value, py_call(&py_builtin("max"), &vec![cell_load(&v_part, "part")], &Vec::new()));
            } else {
                cell_store(&v_value, py_call(&py_attr(&cell_load(&v_self, "self"), "_percentile_value"), &vec![py_call(&py_builtin("sorted"), &vec![cell_load(&v_part, "part")], &Vec::new()), v_int(50), cell_load(&v_line, "line")], &Vec::new()));
            }
        }
    }
    let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![cell_load(&v_value, "value"), cell_load(&v_line, "line")], &Vec::new())], &Vec::new());
} });
        if t98_code == 1 { break; }
    }
    signal_return(cell_load(&v_result, "result"));
} }));
        match t93_result {
            Ok(()) => {}
            Err(t94_exc) => {
                let t94_exc = match t94_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t99_matched = false;
                if !t99_matched && py_exc_matches(&t94_exc, &py_builtin("OverflowError")) {
                    t99_matched = true;
                    py_current_exc_push(t94_exc.clone());
                    let t100_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t100_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t99_matched {
                    py_raise_value(t94_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("quantiles")))) {
        cell_store(&v_parts, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("分ける数")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_parts, "parts"), &v_int(2))), { let v_parts = v_parts.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_parts, "parts"), &v_int(10000))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": quantiles の分ける数は 2 から 10000 までの整数で書いてください"]))], &Vec::new()));
        }
        signal_return({ let v_parts = v_parts.clone(); let v_self = v_self.clone(); let v_ordered = v_ordered.clone(); let v_line = v_line.clone(); {
    let v_position = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t101_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(1), cell_load(&v_parts, "parts")], &Vec::new()));
    loop {
        let Some(t102_item) = py_iter_next(&t101_iter) else { break; };
        cell_store(&v_position, t102_item);
        items.push(py_call(&py_attr(&cell_load(&v_self, "self"), "_percentile_value"), &vec![cell_load(&v_ordered, "ordered"), py_bin_op("/", &py_bin_op("*", &v_int(100), &cell_load(&v_position, "position")), &cell_load(&v_parts, "parts")), cell_load(&v_line, "line")], &Vec::new()));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("min_max_normalize")))) {
        cell_store(&v_low, py_subscript(&cell_load(&v_ordered, "ordered"), &v_int(0)));
        cell_store(&v_spread, py_bin_op("-", &py_subscript(&cell_load(&v_ordered, "ordered"), &py_unary("-", &v_int(1))), &cell_load(&v_low, "low")));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_spread, "spread"), &v_int(0)))) {
            signal_return(py_bin_op("*", &v_list(vec![v_float(0.0)]), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())));
        }
        let t104_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_target = v_target.clone(); let v_self = v_self.clone(); let v_low = v_low.clone(); let v_spread = v_spread.clone(); let v_line = v_line.clone(); move || {
    signal_return({ let v_target = v_target.clone(); let v_self = v_self.clone(); let v_low = v_low.clone(); let v_spread = v_spread.clone(); let v_line = v_line.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t106_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t107_item) = py_iter_next(&t106_iter) else { break; };
        cell_store(&v_item, t107_item);
        items.push(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_bin_op("/", &py_bin_op("-", &cell_load(&v_item, "item"), &cell_load(&v_low, "low")), &cell_load(&v_spread, "spread")), cell_load(&v_line, "line")], &Vec::new()));
    }
    v_list(items)
} });
} }));
        match t104_result {
            Ok(()) => {}
            Err(t105_exc) => {
                let t105_exc = match t105_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t108_matched = false;
                if !t108_matched && py_exc_matches(&t105_exc, &py_builtin("OverflowError")) {
                    t108_matched = true;
                    py_current_exc_push(t105_exc.clone());
                    let t109_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t109_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t108_matched {
                    py_raise_value(t105_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("robust_z_scores")))) {
        cell_store(&v_center, py_call(&py_attr(&cell_load(&v_self, "self"), "_percentile_value"), &vec![cell_load(&v_ordered, "ordered"), v_int(50), cell_load(&v_line, "line")], &Vec::new()));
        cell_store(&v_deviations, py_call(&py_builtin("sorted"), &vec![{ let v_target = v_target.clone(); let v_center = v_center.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t110_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t110_pull = t110_pull.clone(); let v_target = v_target.clone(); let v_center = v_center.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t111_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t111_item) = t111_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t111_item);
                return Some(py_call(&py_builtin("abs"), &vec![py_bin_op("-", &cell_load(&v_item, "item"), &cell_load(&v_center, "center"))], &Vec::new()));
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
        cell_store(&v_scale, py_bin_op("*", &v_float(1.4826), &py_call(&py_attr(&cell_load(&v_self, "self"), "_percentile_value"), &vec![cell_load(&v_deviations, "deviations"), v_int(50), cell_load(&v_line, "line")], &Vec::new())));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_scale, "scale"), &v_int(0)))) {
            if py_truthy(&py_call(&py_builtin("all"), &vec![{ let v_target = v_target.clone(); let v_center = v_center.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t112_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t112_pull = t112_pull.clone(); let v_target = v_target.clone(); let v_center = v_center.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t113_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t113_item) = t113_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t113_item);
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
} }], &Vec::new())) {
                signal_return(py_bin_op("*", &v_list(vec![v_float(0.0)]), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())));
            }
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 中央絶対偏差が 0 のリストのrobust_z_scores は求められません"]))], &Vec::new()));
        }
        let t115_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_target = v_target.clone(); let v_self = v_self.clone(); let v_center = v_center.clone(); let v_scale = v_scale.clone(); let v_line = v_line.clone(); move || {
    signal_return({ let v_target = v_target.clone(); let v_self = v_self.clone(); let v_center = v_center.clone(); let v_scale = v_scale.clone(); let v_line = v_line.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t117_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t118_item) = py_iter_next(&t117_iter) else { break; };
        cell_store(&v_item, t118_item);
        items.push(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_bin_op("/", &py_bin_op("-", &cell_load(&v_item, "item"), &cell_load(&v_center, "center")), &cell_load(&v_scale, "scale")), cell_load(&v_line, "line")], &Vec::new()));
    }
    v_list(items)
} });
} }));
        match t115_result {
            Ok(()) => {}
            Err(t116_exc) => {
                let t116_exc = match t116_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t119_matched = false;
                if !t119_matched && py_exc_matches(&t116_exc, &py_builtin("OverflowError")) {
                    t119_matched = true;
                    py_current_exc_push(t116_exc.clone());
                    let t120_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t120_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t119_matched {
                    py_raise_value(t116_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("quartile_coefficient_of_dispersion")))) {
        if py_truthy(&py_call(&py_builtin("any"), &vec![{ let v_target = v_target.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t121_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t121_pull = t121_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t122_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t122_item) = t122_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t122_item);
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
} }], &Vec::new())) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは0 以上の数値だけのリストです"]))], &Vec::new()));
        }
        cell_store(&v_first, py_call(&py_attr(&cell_load(&v_self, "self"), "_percentile_value"), &vec![cell_load(&v_ordered, "ordered"), v_int(25), cell_load(&v_line, "line")], &Vec::new()));
        cell_store(&v_third, py_call(&py_attr(&cell_load(&v_self, "self"), "_percentile_value"), &vec![cell_load(&v_ordered, "ordered"), v_int(75), cell_load(&v_line, "line")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&py_bin_op("+", &cell_load(&v_first, "first"), &cell_load(&v_third, "third")), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 第 1・第 3 四分位数がどちらも 0 のリストのquartile_coefficient_of_dispersion は求められません"]))], &Vec::new()));
        }
        cell_store(&v_result, py_bin_op("/", &py_bin_op("-", &cell_load(&v_third, "third"), &cell_load(&v_first, "first")), &py_bin_op("+", &cell_load(&v_third, "third"), &cell_load(&v_first, "first"))));
        signal_return(py_call(&py_builtin("max"), &vec![v_float(0.0), py_call(&py_builtin("min"), &vec![v_float(1.0), py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![cell_load(&v_result, "result"), cell_load(&v_line, "line")], &Vec::new())], &Vec::new())], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("mean_difference")))) {
        if py_truthy(&v_bool(py_compare_op(">", &py_bin_op("//", &py_bin_op("*", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &v_int(1))), &v_int(2)), &v_int(1000000)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": mean_difference の要素数が多すぎます"]))], &Vec::new()));
        }
        let t124_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_total = v_total.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_line = v_line.clone(); move || {
    cell_store(&v_total, py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_target = v_target.clone(); {
    let v_first = cell(v_unbound());
    let v_second = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    let it1: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active1: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("range"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())], &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t126_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_first = v_first.clone(); let v_second = v_second.clone(); let it0 = it0.clone(); let it1 = it1.clone(); let inner_active0 = inner_active0.clone(); let inner_active1 = inner_active1.clone(); let t126_pull = t126_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                if inner_active0.get() {
                    let t127_value = t126_pull.borrow().as_ref().unwrap().clone()(1);
                    if t127_value.is_some() { return t127_value; }
                    inner_active0.set(false);
                }
                let t128_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t128_item) = t128_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_first, t128_item);
                inner_active0.set(true);
                let t129_value = t126_pull.borrow().as_ref().unwrap().clone()(1);
                if t129_value.is_some() { return t129_value; }
                inner_active0.set(false);
            }
        }
        1 => {
            loop {
                if it1.borrow().is_none() {
                    *it1.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("range"), &vec![py_bin_op("+", &cell_load(&v_first, "first"), &v_int(1)), py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())], &Vec::new())));
                }
                let t130_item = { let iter_value = it1.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t130_item) = t130_item else {
                    *it1.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_second, t130_item);
                return Some(py_call(&py_builtin("abs"), &vec![py_bin_op("-", &py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_first, "first")), &py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_second, "second")))], &Vec::new()));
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
    signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_bin_op("/", &py_bin_op("*", &v_int(2), &cell_load(&v_total, "total")), &py_bin_op("**", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &v_int(2))), cell_load(&v_line, "line")], &Vec::new()));
} }));
        match t124_result {
            Ok(()) => {}
            Err(t125_exc) => {
                let t125_exc = match t125_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t131_matched = false;
                if !t131_matched && py_exc_matches(&t125_exc, &py_builtin("OverflowError")) {
                    t131_matched = true;
                    py_current_exc_push(t125_exc.clone());
                    let t132_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t132_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t131_matched {
                    py_raise_value(t125_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("power_mean")))) {
        cell_store(&v_exponent, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
        if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_load_global(&g_get("_evaluator_statistics._is_number"), "_is_number"), &vec![cell_load(&v_exponent, "exponent")], &Vec::new()))), { let v_exponent = v_exponent.clone(); move || py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_exponent, "exponent"), py_builtin("float")], &Vec::new()), { let v_exponent = v_exponent.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "isfinite"), &vec![cell_load(&v_exponent, "exponent")], &Vec::new()))) }) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": power_mean の指数は有限の数値で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&py_call(&py_builtin("any"), &vec![{ let v_target = v_target.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t133_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t133_pull = t133_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t134_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t134_item) = t134_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t134_item);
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
} }], &Vec::new())) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": power_mean できるのは0 以上の数値だけのリストです"]))], &Vec::new()));
        }
        if py_truthy(&py_and(&v_bool(py_compare_op("<=", &cell_load(&v_exponent, "exponent"), &v_int(0))), { let v_target = v_target.clone(); move || py_call(&py_builtin("any"), &vec![{ let v_target = v_target.clone(); {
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
} }], &Vec::new()) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 指数が 0 以下の power_mean には 0 を含められません"]))], &Vec::new()));
        }
        let t138_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_exponent = v_exponent.clone(); let v_result = v_result.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_line = v_line.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_exponent, "exponent"), &v_int(0)))) {
        cell_store(&v_result, py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "exp"), &vec![py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_target = v_target.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t140_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t140_pull = t140_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t141_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t141_item) = t141_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t141_item);
                return Some(py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "log"), &vec![cell_load(&v_item, "item")], &Vec::new()));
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
} }], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()))], &Vec::new()));
    } else {
        cell_store(&v_result, py_bin_op("**", &py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_target = v_target.clone(); let v_exponent = v_exponent.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t142_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t142_pull = t142_pull.clone(); let v_target = v_target.clone(); let v_exponent = v_exponent.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t143_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t143_item) = t143_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t143_item);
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
} }], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())), &py_bin_op("/", &v_int(1), &cell_load(&v_exponent, "exponent"))));
    }
    signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![cell_load(&v_result, "result"), cell_load(&v_line, "line")], &Vec::new()));
} }));
        match t138_result {
            Ok(()) => {}
            Err(t139_exc) => {
                let t139_exc = match t139_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t144_matched = false;
                if !t144_matched && py_exc_matches(&t139_exc, &py_builtin("OverflowError")) {
                    t144_matched = true;
                    py_current_exc_push(t139_exc.clone());
                    let t145_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t145_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t144_matched {
                    py_raise_value(t139_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("contraharmonic_mean")))) {
        if py_truthy(&py_call(&py_builtin("any"), &vec![{ let v_target = v_target.clone(); {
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
} }], &Vec::new())) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": contraharmonic_mean できるのは 0 以上の数値だけのリストです"]))], &Vec::new()));
        }
        let t149_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_total = v_total.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_line = v_line.clone(); move || {
    cell_store(&v_total, py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![cell_load(&v_target, "target")], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_total, "total"), &v_int(0)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": contraharmonic_mean の合計は正の数値にしてください"]))], &Vec::new()));
    }
    signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_target = v_target.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t151_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t151_pull = t151_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t152_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t152_item) = t152_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t152_item);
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
} }], &Vec::new()), &cell_load(&v_total, "total")), cell_load(&v_line, "line")], &Vec::new()));
} }));
        match t149_result {
            Ok(()) => {}
            Err(t150_exc) => {
                let t150_exc = match t150_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t153_matched = false;
                if !t153_matched && py_exc_matches(&t150_exc, &py_builtin("OverflowError")) {
                    t153_matched = true;
                    py_current_exc_push(t150_exc.clone());
                    let t154_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t154_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t153_matched {
                    py_raise_value(t150_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("interquartile_mean"), v_str("olympic_mean")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&py_and(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("olympic_mean"))), { let v_target = v_target.clone(); move || v_bool(py_compare_op("<", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &v_int(3))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": olympic_mean には 3 個以上の数値が必要です"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("olympic_mean")))) {
            cell_store(&v_kept, py_subscript(&cell_load(&v_ordered, "ordered"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: py_unary("-", &v_int(1)), step: v_none() }))));
        } else {
            cell_store(&v_cut, py_bin_op("//", &py_call(&py_builtin("len"), &vec![cell_load(&v_ordered, "ordered")], &Vec::new()), &v_int(4)));
            cell_store(&v_kept, py_cond(py_truthy(&cell_load(&v_cut, "cut")), { let v_ordered = v_ordered.clone(); let v_cut = v_cut.clone(); move || py_subscript(&cell_load(&v_ordered, "ordered"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_cut, "cut"), stop: py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_ordered, "ordered")], &Vec::new()), &cell_load(&v_cut, "cut")), step: v_none() }))) }, { let v_ordered = v_ordered.clone(); move || cell_load(&v_ordered, "ordered") }));
        }
        let t156_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_self = v_self.clone(); let v_kept = v_kept.clone(); let v_line = v_line.clone(); move || {
    signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![cell_load(&v_kept, "kept")], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_kept, "kept")], &Vec::new())), cell_load(&v_line, "line")], &Vec::new()));
} }));
        match t156_result {
            Ok(()) => {}
            Err(t157_exc) => {
                let t157_exc = match t157_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t158_matched = false;
                if !t158_matched && py_exc_matches(&t157_exc, &py_builtin("OverflowError")) {
                    t158_matched = true;
                    py_current_exc_push(t157_exc.clone());
                    let t159_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t159_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t158_matched {
                    py_raise_value(t157_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("octiles")))) {
        signal_return({ let v_self = v_self.clone(); let v_ordered = v_ordered.clone(); let v_line = v_line.clone(); {
    let v_percent = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t160_iter = py_iterate(&v_tuple(vec![v_float(12.5), v_int(25), v_float(37.5), v_int(50), v_float(62.5), v_int(75), v_float(87.5)]));
    loop {
        let Some(t161_item) = py_iter_next(&t160_iter) else { break; };
        cell_store(&v_percent, t161_item);
        items.push(py_call(&py_attr(&cell_load(&v_self, "self"), "_percentile_value"), &vec![cell_load(&v_ordered, "ordered"), cell_load(&v_percent, "percent"), cell_load(&v_line, "line")], &Vec::new()));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("interdecile_range"), v_str("kelly_skewness"), v_str("moors_kurtosis")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_tenth, py_call(&py_attr(&cell_load(&v_self, "self"), "_percentile_value"), &vec![cell_load(&v_ordered, "ordered"), v_int(10), cell_load(&v_line, "line")], &Vec::new()));
        cell_store(&v_ninetieth, py_call(&py_attr(&cell_load(&v_self, "self"), "_percentile_value"), &vec![cell_load(&v_ordered, "ordered"), v_int(90), cell_load(&v_line, "line")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("interdecile_range")))) {
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_bin_op("-", &cell_load(&v_ninetieth, "ninetieth"), &cell_load(&v_tenth, "tenth")), cell_load(&v_line, "line")], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("kelly_skewness")))) {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_ninetieth, "ninetieth"), &cell_load(&v_tenth, "tenth")))) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 第 1・第 9 十分位数が同じリストの kelly_skewness は求められません"]))], &Vec::new()));
            }
            cell_store(&v_center, py_call(&py_attr(&cell_load(&v_self, "self"), "_percentile_value"), &vec![cell_load(&v_ordered, "ordered"), v_int(50), cell_load(&v_line, "line")], &Vec::new()));
            cell_store(&v_result, py_bin_op("/", &py_bin_op("-", &py_bin_op("+", &cell_load(&v_ninetieth, "ninetieth"), &cell_load(&v_tenth, "tenth")), &py_bin_op("*", &v_int(2), &cell_load(&v_center, "center"))), &py_bin_op("-", &cell_load(&v_ninetieth, "ninetieth"), &cell_load(&v_tenth, "tenth"))));
            signal_return(py_call(&py_builtin("max"), &vec![py_unary("-", &v_float(1.0)), py_call(&py_builtin("min"), &vec![v_float(1.0), py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![cell_load(&v_result, "result"), cell_load(&v_line, "line")], &Vec::new())], &Vec::new())], &Vec::new()));
        }
        cell_store(&v_first, py_call(&py_attr(&cell_load(&v_self, "self"), "_percentile_value"), &vec![cell_load(&v_ordered, "ordered"), v_int(25), cell_load(&v_line, "line")], &Vec::new()));
        cell_store(&v_third, py_call(&py_attr(&cell_load(&v_self, "self"), "_percentile_value"), &vec![cell_load(&v_ordered, "ordered"), v_int(75), cell_load(&v_line, "line")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_third, "third"), &cell_load(&v_first, "first")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 四分位範囲が 0 のリストのmoors_kurtosis は求められません"]))], &Vec::new()));
        }
        cell_store(&v_result, py_bin_op("/", &py_bin_op("+", &py_bin_op("-", &py_call(&py_attr(&cell_load(&v_self, "self"), "_percentile_value"), &vec![cell_load(&v_ordered, "ordered"), v_float(87.5), cell_load(&v_line, "line")], &Vec::new()), &py_call(&py_attr(&cell_load(&v_self, "self"), "_percentile_value"), &vec![cell_load(&v_ordered, "ordered"), v_float(62.5), cell_load(&v_line, "line")], &Vec::new())), &py_bin_op("-", &py_call(&py_attr(&cell_load(&v_self, "self"), "_percentile_value"), &vec![cell_load(&v_ordered, "ordered"), v_float(37.5), cell_load(&v_line, "line")], &Vec::new()), &py_call(&py_attr(&cell_load(&v_self, "self"), "_percentile_value"), &vec![cell_load(&v_ordered, "ordered"), v_float(12.5), cell_load(&v_line, "line")], &Vec::new()))), &py_bin_op("-", &cell_load(&v_third, "third"), &cell_load(&v_first, "first"))));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![cell_load(&v_result, "result"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("cumulative_frequencies")))) {
        cell_store(&v_counts, py_dict_literal(vec![]));
        let t162_iter = py_iterate(&cell_load(&v_target, "target"));
        loop {
            let Some(t164_item) = py_iter_next(&t162_iter) else { break; };
            cell_store(&v_item, t164_item);
            let t165_code = py_run_loop_body({ let v_counts = v_counts.clone(); let v_item = v_item.clone(); move || {
    py_set_item(&cell_load(&v_counts, "counts"), &cell_load(&v_item, "item"), &py_bin_op("+", &py_call(&py_attr(&cell_load(&v_counts, "counts"), "get"), &vec![cell_load(&v_item, "item"), v_int(0)], &Vec::new()), &v_int(1)));
} });
            if t165_code == 1 { break; }
        }
        cell_store(&v_result, v_list(vec![]));
        cell_store(&v_cumulative, v_int(0));
        let t166_iter = py_iterate(&py_call(&py_builtin("sorted"), &vec![cell_load(&v_counts, "counts")], &Vec::new()));
        loop {
            let Some(t168_item) = py_iter_next(&t166_iter) else { break; };
            cell_store(&v_value, t168_item);
            let t169_code = py_run_loop_body({ let v_cumulative = v_cumulative.clone(); let v_counts = v_counts.clone(); let v_value = v_value.clone(); let v_result = v_result.clone(); let v_target = v_target.clone(); move || {
    cell_store(&v_cumulative, py_aug_assign("+", &cell_load(&v_cumulative, "cumulative"), &py_subscript(&cell_load(&v_counts, "counts"), &cell_load(&v_value, "value"))));
    let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![v_list(vec![cell_load(&v_value, "value"), py_bin_op("/", &cell_load(&v_cumulative, "cumulative"), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()))])], &Vec::new());
} });
            if t169_code == 1 { break; }
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("lorenz_curve")))) {
        if py_truthy(&py_call(&py_builtin("any"), &vec![{ let v_target = v_target.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t170_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t170_pull = t170_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t171_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t171_item) = t171_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t171_item);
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
} }], &Vec::new())) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": lorenz_curve できるのは0 以上の数値だけのリストです"]))], &Vec::new()));
        }
        let t173_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_total = v_total.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_line = v_line.clone(); let v_result = v_result.clone(); let v_cumulative = v_cumulative.clone(); let v_position = v_position.clone(); let v_item = v_item.clone(); let v_ordered = v_ordered.clone(); move || {
    cell_store(&v_total, py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![cell_load(&v_target, "target")], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_total, "total"), &v_int(0)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": lorenz_curve の合計は正の数値にしてください"]))], &Vec::new()));
    }
    cell_store(&v_result, v_list(vec![v_list(vec![v_float(0.0), v_float(0.0)])]));
    cell_store(&v_cumulative, v_int(0));
    let t175_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_ordered, "ordered")], &py_kwargs(vec![(Some("start"), v_int(1))])));
    loop {
        let Some(t177_item) = py_iter_next(&t175_iter) else { break; };
        let t178_unpack = py_unpack(&t177_item, 2);
        cell_store(&v_position, t178_unpack[0].clone());
        cell_store(&v_item, t178_unpack[1].clone());
        let t179_code = py_run_loop_body({ let v_cumulative = v_cumulative.clone(); let v_item = v_item.clone(); let v_result = v_result.clone(); let v_position = v_position.clone(); let v_target = v_target.clone(); let v_self = v_self.clone(); let v_total = v_total.clone(); let v_line = v_line.clone(); move || {
    cell_store(&v_cumulative, py_aug_assign("+", &cell_load(&v_cumulative, "cumulative"), &cell_load(&v_item, "item")));
    let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![v_list(vec![py_bin_op("/", &cell_load(&v_position, "position"), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())), py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_bin_op("/", &cell_load(&v_cumulative, "cumulative"), &cell_load(&v_total, "total")), cell_load(&v_line, "line")], &Vec::new())])], &Vec::new());
} });
        if t179_code == 1 { break; }
    }
    signal_return(cell_load(&v_result, "result"));
} }));
        match t173_result {
            Ok(()) => {}
            Err(t174_exc) => {
                let t174_exc = match t174_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t180_matched = false;
                if !t180_matched && py_exc_matches(&t174_exc, &py_builtin("OverflowError")) {
                    t180_matched = true;
                    py_current_exc_push(t174_exc.clone());
                    let t181_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t181_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t180_matched {
                    py_raise_value(t174_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("frequency_table"), v_str("mode_count")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_counts, py_dict_literal(vec![]));
        let t182_iter = py_iterate(&cell_load(&v_target, "target"));
        loop {
            let Some(t184_item) = py_iter_next(&t182_iter) else { break; };
            cell_store(&v_item, t184_item);
            let t185_code = py_run_loop_body({ let v_counts = v_counts.clone(); let v_item = v_item.clone(); move || {
    py_set_item(&cell_load(&v_counts, "counts"), &cell_load(&v_item, "item"), &py_bin_op("+", &py_call(&py_attr(&cell_load(&v_counts, "counts"), "get"), &vec![cell_load(&v_item, "item"), v_int(0)], &Vec::new()), &v_int(1)));
} });
            if t185_code == 1 { break; }
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("mode_count")))) {
            signal_return(py_call(&py_builtin("max"), &vec![py_call(&py_attr(&cell_load(&v_counts, "counts"), "values"), &Vec::new(), &Vec::new())], &Vec::new()));
        }
        signal_return({ let v_counts = v_counts.clone(); {
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t186_iter = py_iterate(&py_call(&py_builtin("sorted"), &vec![cell_load(&v_counts, "counts")], &Vec::new()));
    loop {
        let Some(t187_item) = py_iter_next(&t186_iter) else { break; };
        cell_store(&v_value, t187_item);
        items.push(v_list(vec![cell_load(&v_value, "value"), py_subscript(&cell_load(&v_counts, "counts"), &cell_load(&v_value, "value"))]));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("percentage_below"), v_str("percentage_above"), v_str("percentage_between")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_bounds, v_list(vec![]));
        let t188_iter = py_iterate(&py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))));
        loop {
            let Some(t190_item) = py_iter_next(&t188_iter) else { break; };
            cell_store(&v_value, t190_item);
            let t191_code = py_run_loop_body({ let v_value = v_value.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_bounds = v_bounds.clone(); move || {
    if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_load_global(&g_get("_evaluator_statistics._is_number"), "_is_number"), &vec![cell_load(&v_value, "value")], &Vec::new()))), { let v_value = v_value.clone(); move || py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("float")], &Vec::new()), { let v_value = v_value.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "isfinite"), &vec![cell_load(&v_value, "value")], &Vec::new()))) }) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の境界は有限の数値で書いてください"]))], &Vec::new()));
    }
    let _ = py_call(&py_attr(&cell_load(&v_bounds, "bounds"), "append"), &vec![cell_load(&v_value, "value")], &Vec::new());
} });
            if t191_code == 1 { break; }
        }
        if py_truthy(&py_and(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("percentage_between"))), { let v_bounds = v_bounds.clone(); move || v_bool(py_compare_op(">", &py_subscript(&cell_load(&v_bounds, "bounds"), &v_int(0)), &py_subscript(&cell_load(&v_bounds, "bounds"), &v_int(1)))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": percentage_between の下限は上限以下にしてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("percentage_below")))) {
            cell_store(&v_count, py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_target = v_target.clone(); let v_bounds = v_bounds.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t192_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t192_pull = t192_pull.clone(); let v_target = v_target.clone(); let v_bounds = v_bounds.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t193_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t193_item) = t193_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t193_item);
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
        } else {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("percentage_above")))) {
                cell_store(&v_count, py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_target = v_target.clone(); let v_bounds = v_bounds.clone(); {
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
} }], &Vec::new()));
            } else {
                cell_store(&v_count, py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_target = v_target.clone(); let v_bounds = v_bounds.clone(); {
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
                if !(py_truthy(&{
    let t198_cmp = py_subscript(&cell_load(&v_bounds, "bounds"), &v_int(0));
    let mut t199_cmp_result = true;
    let t200_cmp = if t199_cmp_result { cell_load(&v_item, "item") } else { v_none() };
    if t199_cmp_result && !py_compare_op("<=", &t198_cmp, &t200_cmp) { t199_cmp_result = false; }
    let t201_cmp = if t199_cmp_result { py_subscript(&cell_load(&v_bounds, "bounds"), &v_int(1)) } else { v_none() };
    if t199_cmp_result && !py_compare_op("<=", &t200_cmp, &t201_cmp) { t199_cmp_result = false; }
    v_bool(t199_cmp_result)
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
        }
        signal_return(py_bin_op("*", &py_bin_op("/", &cell_load(&v_count, "count"), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())), &v_int(100)));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("trimmed_values"), v_str("winsorized_values")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_percent, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
        if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_load_global(&g_get("_evaluator_statistics._is_number"), "_is_number"), &vec![cell_load(&v_percent, "percent")], &Vec::new()))), { let v_percent = v_percent.clone(); move || py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_percent, "percent"), py_builtin("float")], &Vec::new()), { let v_percent = v_percent.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "isfinite"), &vec![cell_load(&v_percent, "percent")], &Vec::new()))) }) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の割合は有限の数値で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_percent, "percent"), &v_int(0))), { let v_percent = v_percent.clone(); move || v_bool(py_compare_op(">=", &cell_load(&v_percent, "percent"), &v_int(50))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の割合は 0 以上 50 未満で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_cut, py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "floor"), &vec![py_bin_op("/", &py_bin_op("*", &py_call(&py_builtin("len"), &vec![cell_load(&v_ordered, "ordered")], &Vec::new()), &cell_load(&v_percent, "percent")), &v_int(100))], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("trimmed_values")))) {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_cut, "cut"), &v_int(0)))) {
                signal_return(py_call(&py_builtin("list"), &vec![cell_load(&v_ordered, "ordered")], &Vec::new()));
            }
            signal_return(py_subscript(&cell_load(&v_ordered, "ordered"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_cut, "cut"), stop: py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_ordered, "ordered")], &Vec::new()), &cell_load(&v_cut, "cut")), step: v_none() }))));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_cut, "cut"), &v_int(0)))) {
            signal_return(py_call(&py_builtin("list"), &vec![cell_load(&v_target, "target")], &Vec::new()));
        }
        cell_store(&v_low, py_subscript(&cell_load(&v_ordered, "ordered"), &cell_load(&v_cut, "cut")));
        cell_store(&v_high, py_subscript(&cell_load(&v_ordered, "ordered"), &py_bin_op("-", &py_unary("-", &cell_load(&v_cut, "cut")), &v_int(1))));
        signal_return({ let v_target = v_target.clone(); let v_low = v_low.clone(); let v_high = v_high.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t202_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t203_item) = py_iter_next(&t202_iter) else { break; };
        cell_store(&v_item, t203_item);
        items.push(py_call(&py_builtin("min"), &vec![py_call(&py_builtin("max"), &vec![cell_load(&v_item, "item"), cell_load(&v_low, "low")], &Vec::new()), cell_load(&v_high, "high")], &Vec::new()));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("rolling_variance"), v_str("rolling_standard_deviation"), v_str("rolling_range")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_window, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("窓の大きさ")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_window, "window"), &v_int(1))), { let v_window = v_window.clone(); let v_target = v_target.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_window, "window"), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の窓の大きさは 1 以上で要素数以下にしてください"]))], &Vec::new()));
        }
        let t205_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_result = v_result.clone(); let v_start = v_start.clone(); let v_target = v_target.clone(); let v_window = v_window.clone(); let v_part = v_part.clone(); let v_name = v_name.clone(); let v_value = v_value.clone(); let v_mean = v_mean.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); move || {
    cell_store(&v_result, v_list(vec![]));
    let t207_iter = py_iterate(&py_call(&py_builtin("range"), &vec![py_bin_op("+", &py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &cell_load(&v_window, "window")), &v_int(1))], &Vec::new()));
    loop {
        let Some(t209_item) = py_iter_next(&t207_iter) else { break; };
        cell_store(&v_start, t209_item);
        let t210_code = py_run_loop_body({ let v_part = v_part.clone(); let v_target = v_target.clone(); let v_start = v_start.clone(); let v_window = v_window.clone(); let v_name = v_name.clone(); let v_value = v_value.clone(); let v_mean = v_mean.clone(); let v_self = v_self.clone(); let v_result = v_result.clone(); let v_line = v_line.clone(); move || {
    cell_store(&v_part, py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_start, "start"), &cell_load(&v_window, "window")), step: v_none() }))));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("rolling_range")))) {
        cell_store(&v_value, py_bin_op("-", &py_call(&py_builtin("max"), &vec![cell_load(&v_part, "part")], &Vec::new()), &py_call(&py_builtin("min"), &vec![cell_load(&v_part, "part")], &Vec::new())));
    } else {
        cell_store(&v_mean, py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![cell_load(&v_part, "part")], &Vec::new()), &cell_load(&v_window, "window")));
        cell_store(&v_value, py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_part = v_part.clone(); let v_mean = v_mean.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_part, "part")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t211_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t211_pull = t211_pull.clone(); let v_part = v_part.clone(); let v_mean = v_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t212_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t212_item) = t212_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t212_item);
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
} }], &Vec::new()), &cell_load(&v_window, "window")));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("rolling_standard_deviation")))) {
            cell_store(&v_value, py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "sqrt"), &vec![cell_load(&v_value, "value")], &Vec::new()));
        }
    }
    let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![cell_load(&v_value, "value"), cell_load(&v_line, "line")], &Vec::new())], &Vec::new());
} });
        if t210_code == 1 { break; }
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
                let mut t213_matched = false;
                if !t213_matched && py_exc_matches(&t206_exc, &py_builtin("OverflowError")) {
                    t213_matched = true;
                    py_current_exc_push(t206_exc.clone());
                    let t214_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t214_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t213_matched {
                    py_raise_value(t206_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("cumulative_variance"), v_str("cumulative_standard_deviation")]), &cell_load(&v_name, "name")))) {
        let t216_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_result = v_result.clone(); let v_end = v_end.clone(); let v_target = v_target.clone(); let v_part = v_part.clone(); let v_mean = v_mean.clone(); let v_self = v_self.clone(); let v_value = v_value.clone(); let v_name = v_name.clone(); let v_line = v_line.clone(); move || {
    cell_store(&v_result, v_list(vec![]));
    let t218_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(1), py_bin_op("+", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &v_int(1))], &Vec::new()));
    loop {
        let Some(t220_item) = py_iter_next(&t218_iter) else { break; };
        cell_store(&v_end, t220_item);
        let t221_code = py_run_loop_body({ let v_part = v_part.clone(); let v_target = v_target.clone(); let v_end = v_end.clone(); let v_mean = v_mean.clone(); let v_self = v_self.clone(); let v_value = v_value.clone(); let v_name = v_name.clone(); let v_result = v_result.clone(); let v_line = v_line.clone(); move || {
    cell_store(&v_part, py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_end, "end"), step: v_none() }))));
    cell_store(&v_mean, py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![cell_load(&v_part, "part")], &Vec::new()), &cell_load(&v_end, "end")));
    cell_store(&v_value, py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_part = v_part.clone(); let v_mean = v_mean.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_part, "part")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t222_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t222_pull = t222_pull.clone(); let v_part = v_part.clone(); let v_mean = v_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t223_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t223_item) = t223_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t223_item);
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
} }], &Vec::new()), &cell_load(&v_end, "end")));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("cumulative_standard_deviation")))) {
        cell_store(&v_value, py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "sqrt"), &vec![cell_load(&v_value, "value")], &Vec::new()));
    }
    let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![cell_load(&v_value, "value"), cell_load(&v_line, "line")], &Vec::new())], &Vec::new());
} });
        if t221_code == 1 { break; }
    }
    signal_return(cell_load(&v_result, "result"));
} }));
        match t216_result {
            Ok(()) => {}
            Err(t217_exc) => {
                let t217_exc = match t217_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t224_matched = false;
                if !t224_matched && py_exc_matches(&t217_exc, &py_builtin("OverflowError")) {
                    t224_matched = true;
                    py_current_exc_push(t217_exc.clone());
                    let t225_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t225_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t224_matched {
                    py_raise_value(t217_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("hoover_index")))) {
        if py_truthy(&py_call(&py_builtin("any"), &vec![{ let v_target = v_target.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t226_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t226_pull = t226_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t227_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t227_item) = t227_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t227_item);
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
} }], &Vec::new())) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": hoover_index できるのは0 以上の数値だけのリストです"]))], &Vec::new()));
        }
        let t229_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_total = v_total.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_line = v_line.clone(); let v_result = v_result.clone(); move || {
    cell_store(&v_total, py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![cell_load(&v_target, "target")], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_total, "total"), &v_int(0)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": hoover_index の合計は正の数値にしてください"]))], &Vec::new()));
    }
    cell_store(&v_result, py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_target = v_target.clone(); let v_total = v_total.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t231_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t231_pull = t231_pull.clone(); let v_target = v_target.clone(); let v_total = v_total.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t232_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t232_item) = t232_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t232_item);
                return Some(py_call(&py_builtin("abs"), &vec![py_bin_op("-", &py_bin_op("/", &cell_load(&v_item, "item"), &cell_load(&v_total, "total")), &py_bin_op("/", &v_int(1), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())))], &Vec::new()));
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
} }], &Vec::new()), &v_int(2)));
    signal_return(py_call(&py_builtin("max"), &vec![v_float(0.0), py_call(&py_builtin("min"), &vec![v_float(1.0), py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![cell_load(&v_result, "result"), cell_load(&v_line, "line")], &Vec::new())], &Vec::new())], &Vec::new()));
} }));
        match t229_result {
            Ok(()) => {}
            Err(t230_exc) => {
                let t230_exc = match t230_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t233_matched = false;
                if !t233_matched && py_exc_matches(&t230_exc, &py_builtin("OverflowError")) {
                    t233_matched = true;
                    py_current_exc_push(t230_exc.clone());
                    let t234_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t234_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t233_matched {
                    py_raise_value(t230_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("atkinson_index"), v_str("theil_index"), v_str("palma_ratio"), v_str("index_of_dispersion")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&py_call(&py_builtin("any"), &vec![{ let v_target = v_target.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t235_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t235_pull = t235_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t236_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t236_item) = t236_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t236_item);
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
} }], &Vec::new())) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは0 以上の数値だけのリストです"]))], &Vec::new()));
        }
        let t238_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_total = v_total.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_mean = v_mean.clone(); let v_variance = v_variance.clone(); let v_result = v_result.clone(); let v_ordered = v_ordered.clone(); let v_bottom = v_bottom.clone(); let v_share = v_share.clone(); let v_epsilon = v_epsilon.clone(); let v_values = v_values.clone(); let v_equivalent = v_equivalent.clone(); move || {
    cell_store(&v_total, py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![cell_load(&v_target, "target")], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_total, "total"), &v_int(0)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の合計は正の数値にしてください"]))], &Vec::new()));
    }
    cell_store(&v_mean, py_bin_op("/", &cell_load(&v_total, "total"), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("index_of_dispersion")))) {
        cell_store(&v_variance, py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_target = v_target.clone(); let v_mean = v_mean.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t240_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t240_pull = t240_pull.clone(); let v_target = v_target.clone(); let v_mean = v_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t241_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t241_item) = t241_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t241_item);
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
} }], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_bin_op("/", &cell_load(&v_variance, "variance"), &cell_load(&v_mean, "mean")), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("theil_index")))) {
        cell_store(&v_result, py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_target = v_target.clone(); let v_mean = v_mean.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t242_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t242_pull = t242_pull.clone(); let v_target = v_target.clone(); let v_mean = v_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t243_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t243_item) = t243_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t243_item);
                if !(py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_item, "item"), &v_int(0))))) { continue; }
                return Some(py_bin_op("*", &py_bin_op("/", &cell_load(&v_item, "item"), &cell_load(&v_mean, "mean")), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "log"), &vec![py_bin_op("/", &cell_load(&v_item, "item"), &cell_load(&v_mean, "mean"))], &Vec::new())));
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
} }], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())));
        signal_return(py_call(&py_builtin("max"), &vec![v_float(0.0), py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![cell_load(&v_result, "result"), cell_load(&v_line, "line")], &Vec::new())], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("palma_ratio")))) {
        cell_store(&v_share, { let v_ordered = v_ordered.clone(); let v_target = v_target.clone(); let v_total = v_total.clone(); py_func("share", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t244_bound = py_bind("share", &["fraction", "from_top"], vec![], &[], vec![], args, kwargs);
let v_fraction = cell(t244_bound[0].clone());
let v_from_top = cell(t244_bound[1].clone());
let v_item = cell(v_unbound());
let v_part = cell(v_unbound());
let v_remaining = cell(v_unbound());
let v_taken = cell(v_unbound());
let v_values = cell(v_unbound());
py_run_func({ let v_fraction = v_fraction.clone(); let v_from_top = v_from_top.clone(); let v_item = v_item.clone(); let v_part = v_part.clone(); let v_remaining = v_remaining.clone(); let v_taken = v_taken.clone(); let v_values = v_values.clone(); let v_ordered = v_ordered.clone(); let v_target = v_target.clone(); let v_total = v_total.clone(); move || {
    cell_store(&v_values, py_cond(py_truthy(&cell_load(&v_from_top, "from_top")), { let v_ordered = v_ordered.clone(); move || py_call(&py_builtin("reversed"), &vec![cell_load(&v_ordered, "ordered")], &Vec::new()) }, { let v_ordered = v_ordered.clone(); move || cell_load(&v_ordered, "ordered") }));
    cell_store(&v_remaining, py_bin_op("*", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &cell_load(&v_fraction, "fraction")));
    cell_store(&v_part, v_float(0.0));
    let t245_iter = py_iterate(&cell_load(&v_values, "values"));
    loop {
        let Some(t247_item) = py_iter_next(&t245_iter) else { break; };
        cell_store(&v_item, t247_item);
        let t248_code = py_run_loop_body({ let v_taken = v_taken.clone(); let v_remaining = v_remaining.clone(); let v_part = v_part.clone(); let v_item = v_item.clone(); move || {
    cell_store(&v_taken, py_call(&py_builtin("min"), &vec![v_float(1.0), cell_load(&v_remaining, "remaining")], &Vec::new()));
    cell_store(&v_part, py_aug_assign("+", &cell_load(&v_part, "part"), &py_bin_op("*", &cell_load(&v_item, "item"), &cell_load(&v_taken, "taken"))));
    cell_store(&v_remaining, py_aug_assign("-", &cell_load(&v_remaining, "remaining"), &cell_load(&v_taken, "taken")));
    if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_remaining, "remaining"), &v_int(0)))) {
        signal_break();
    }
} });
        if t248_code == 1 { break; }
    }
    signal_return(py_bin_op("/", &cell_load(&v_part, "part"), &cell_load(&v_total, "total")));
} })
}) });
        cell_store(&v_bottom, py_call(&cell_load(&v_share, "share"), &vec![v_float(0.4), v_bool(false)], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_bottom, "bottom"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 下位 40% の合計が 0 のリストの palma_ratio は求められません"]))], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_bin_op("/", &py_call(&cell_load(&v_share, "share"), &vec![v_float(0.1), v_bool(true)], &Vec::new()), &cell_load(&v_bottom, "bottom")), cell_load(&v_line, "line")], &Vec::new()));
    }
    cell_store(&v_epsilon, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
    if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_load_global(&g_get("_evaluator_statistics._is_number"), "_is_number"), &vec![cell_load(&v_epsilon, "epsilon")], &Vec::new()))), { let v_epsilon = v_epsilon.clone(); move || py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_epsilon, "epsilon"), py_builtin("float")], &Vec::new()), { let v_epsilon = v_epsilon.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "isfinite"), &vec![cell_load(&v_epsilon, "epsilon")], &Vec::new()))) }) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": atkinson_index の不平等回避度は有限の数値で書いてください"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_epsilon, "epsilon"), &v_int(0)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": atkinson_index の不平等回避度は 0 以上で書いてください"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_epsilon, "epsilon"), &v_int(0)))) {
        signal_return(v_float(0.0));
    }
    if py_truthy(&py_and(&v_bool(py_compare_op(">=", &cell_load(&v_epsilon, "epsilon"), &v_int(1))), { let v_target = v_target.clone(); move || py_call(&py_builtin("any"), &vec![{ let v_target = v_target.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t249_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t249_pull = t249_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t250_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t250_item) = t250_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t250_item);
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
} }], &Vec::new()) })) {
        signal_return(v_float(1.0));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_epsilon, "epsilon"), &v_int(1)))) {
        cell_store(&v_equivalent, py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "exp"), &vec![py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_target = v_target.clone(); let v_mean = v_mean.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t251_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t251_pull = t251_pull.clone(); let v_target = v_target.clone(); let v_mean = v_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t252_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t252_item) = t252_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t252_item);
                return Some(py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "log"), &vec![py_bin_op("/", &cell_load(&v_item, "item"), &cell_load(&v_mean, "mean"))], &Vec::new()));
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
} }], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()))], &Vec::new()));
    } else {
        cell_store(&v_equivalent, py_bin_op("**", &py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_target = v_target.clone(); let v_mean = v_mean.clone(); let v_epsilon = v_epsilon.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t253_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t253_pull = t253_pull.clone(); let v_target = v_target.clone(); let v_mean = v_mean.clone(); let v_epsilon = v_epsilon.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t254_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t254_item) = t254_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t254_item);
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
} }], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())), &py_bin_op("/", &v_int(1), &py_bin_op("-", &v_int(1), &cell_load(&v_epsilon, "epsilon")))));
    }
    signal_return(py_call(&py_builtin("max"), &vec![v_float(0.0), py_call(&py_builtin("min"), &vec![v_float(1.0), py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_bin_op("-", &v_int(1), &cell_load(&v_equivalent, "equivalent")), cell_load(&v_line, "line")], &Vec::new())], &Vec::new())], &Vec::new()));
} }));
        match t238_result {
            Ok(()) => {}
            Err(t239_exc) => {
                let t239_exc = match t239_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t255_matched = false;
                if !t255_matched && py_exc_matches(&t239_exc, &py_builtin("OverflowError")) {
                    t255_matched = true;
                    py_current_exc_push(t239_exc.clone());
                    let t256_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t256_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t255_matched {
                    py_raise_value(t239_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("percentile_ratio")))) {
        cell_store(&v_percents, v_list(vec![]));
        let t257_iter = py_iterate(&py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))));
        loop {
            let Some(t259_item) = py_iter_next(&t257_iter) else { break; };
            cell_store(&v_value, t259_item);
            let t260_code = py_run_loop_body({ let v_value = v_value.clone(); let v_line = v_line.clone(); let v_percents = v_percents.clone(); move || {
    if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_load_global(&g_get("_evaluator_statistics._is_number"), "_is_number"), &vec![cell_load(&v_value, "value")], &Vec::new()))), { let v_value = v_value.clone(); move || py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("float")], &Vec::new()), { let v_value = v_value.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "isfinite"), &vec![cell_load(&v_value, "value")], &Vec::new()))) }) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": percentile_ratio の百分位は有限の数値で書いてください"]))], &Vec::new()));
    }
    if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0))), { let v_value = v_value.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_value, "value"), &v_int(100))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": percentile_ratio の百分位は 0 から 100 の間で書いてください"]))], &Vec::new()));
    }
    let _ = py_call(&py_attr(&cell_load(&v_percents, "percents"), "append"), &vec![cell_load(&v_value, "value")], &Vec::new());
} });
            if t260_code == 1 { break; }
        }
        if py_truthy(&v_bool(py_compare_op("<", &py_subscript(&cell_load(&v_percents, "percents"), &v_int(0)), &py_subscript(&cell_load(&v_percents, "percents"), &v_int(1))))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": percentile_ratio の高い側の百分位は低い側以上にしてください"]))], &Vec::new()));
        }
        cell_store(&v_denominator, py_call(&py_attr(&cell_load(&v_self, "self"), "_percentile_value"), &vec![cell_load(&v_ordered, "ordered"), py_subscript(&cell_load(&v_percents, "percents"), &v_int(1)), cell_load(&v_line, "line")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_denominator, "denominator"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 低い側の百分位数が 0 のリストの percentile_ratio は求められません"]))], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_percentile_value"), &vec![cell_load(&v_ordered, "ordered"), py_subscript(&cell_load(&v_percents, "percents"), &v_int(0)), cell_load(&v_line, "line")], &Vec::new()), &cell_load(&v_denominator, "denominator")), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("relative_mean_deviation"), v_str("pearson_mode_skewness")]), &cell_load(&v_name, "name")))) {
        let t262_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_mean = v_mean.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_name = v_name.clone(); let v_line = v_line.clone(); let v_variance = v_variance.clone(); let v_counts = v_counts.clone(); let v_item = v_item.clone(); let v_highest = v_highest.clone(); let v_mode = v_mode.clone(); move || {
    cell_store(&v_mean, py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![cell_load(&v_target, "target")], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("relative_mean_deviation")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_mean, "mean"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 平均が 0 のリストのrelative_mean_deviation は求められません"]))], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_bin_op("/", &py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_target = v_target.clone(); let v_mean = v_mean.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t264_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t264_pull = t264_pull.clone(); let v_target = v_target.clone(); let v_mean = v_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t265_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t265_item) = t265_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t265_item);
                return Some(py_call(&py_builtin("abs"), &vec![py_bin_op("-", &cell_load(&v_item, "item"), &cell_load(&v_mean, "mean"))], &Vec::new()));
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
} }], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())), &py_call(&py_builtin("abs"), &vec![cell_load(&v_mean, "mean")], &Vec::new())), cell_load(&v_line, "line")], &Vec::new()));
    }
    cell_store(&v_variance, py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_target = v_target.clone(); let v_mean = v_mean.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t266_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t266_pull = t266_pull.clone(); let v_target = v_target.clone(); let v_mean = v_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t267_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t267_item) = t267_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t267_item);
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
} }], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_variance, "variance"), &v_int(0)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 一定の値だけのリストのpearson_mode_skewness は求められません"]))], &Vec::new()));
    }
    cell_store(&v_counts, py_dict_literal(vec![]));
    let t268_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t270_item) = py_iter_next(&t268_iter) else { break; };
        cell_store(&v_item, t270_item);
        let t271_code = py_run_loop_body({ let v_counts = v_counts.clone(); let v_item = v_item.clone(); move || {
    py_set_item(&cell_load(&v_counts, "counts"), &cell_load(&v_item, "item"), &py_bin_op("+", &py_call(&py_attr(&cell_load(&v_counts, "counts"), "get"), &vec![cell_load(&v_item, "item"), v_int(0)], &Vec::new()), &v_int(1)));
} });
        if t271_code == 1 { break; }
    }
    cell_store(&v_highest, py_call(&py_builtin("max"), &vec![py_call(&py_attr(&cell_load(&v_counts, "counts"), "values"), &Vec::new(), &Vec::new())], &Vec::new()));
    cell_store(&v_mode, py_call(&py_builtin("min"), &vec![{ let v_counts = v_counts.clone(); let v_highest = v_highest.clone(); {
    let v_count = cell(v_unbound());
    let v_value = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_attr(&cell_load(&v_counts, "counts"), "items"), &Vec::new(), &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t272_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_count = v_count.clone(); let v_value = v_value.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t272_pull = t272_pull.clone(); let v_counts = v_counts.clone(); let v_highest = v_highest.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t273_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t273_item) = t273_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t274_unpack = py_unpack(&t273_item, 2);
                cell_store(&v_value, t274_unpack[0].clone());
                cell_store(&v_count, t274_unpack[1].clone());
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
} }], &Vec::new()));
    signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_bin_op("/", &py_bin_op("-", &cell_load(&v_mean, "mean"), &cell_load(&v_mode, "mode")), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "sqrt"), &vec![cell_load(&v_variance, "variance")], &Vec::new())), cell_load(&v_line, "line")], &Vec::new()));
} }));
        match t262_result {
            Ok(()) => {}
            Err(t263_exc) => {
                let t263_exc = match t263_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t275_matched = false;
                if !t275_matched && py_exc_matches(&t263_exc, &py_builtin("OverflowError")) {
                    t275_matched = true;
                    py_current_exc_push(t263_exc.clone());
                    let t276_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t276_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t275_matched {
                    py_raise_value(t263_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("hodges_lehmann_estimator")))) {
        if py_truthy(&v_bool(py_compare_op(">", &py_bin_op("//", &py_bin_op("*", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &py_bin_op("+", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &v_int(1))), &v_int(2)), &v_int(1000000)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": hodges_lehmann_estimator の要素数が多すぎます"]))], &Vec::new()));
        }
        let t278_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_averages = v_averages.clone(); let v_target = v_target.clone(); move || {
    cell_store(&v_averages, py_call(&py_builtin("sorted"), &vec![{ let v_target = v_target.clone(); {
    let v_first = cell(v_unbound());
    let v_second = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    let it1: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active1: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("range"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())], &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t280_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_first = v_first.clone(); let v_second = v_second.clone(); let it0 = it0.clone(); let it1 = it1.clone(); let inner_active0 = inner_active0.clone(); let inner_active1 = inner_active1.clone(); let t280_pull = t280_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                if inner_active0.get() {
                    let t281_value = t280_pull.borrow().as_ref().unwrap().clone()(1);
                    if t281_value.is_some() { return t281_value; }
                    inner_active0.set(false);
                }
                let t282_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t282_item) = t282_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_first, t282_item);
                inner_active0.set(true);
                let t283_value = t280_pull.borrow().as_ref().unwrap().clone()(1);
                if t283_value.is_some() { return t283_value; }
                inner_active0.set(false);
            }
        }
        1 => {
            loop {
                if it1.borrow().is_none() {
                    *it1.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_first, "first"), py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())], &Vec::new())));
                }
                let t284_item = { let iter_value = it1.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t284_item) = t284_item else {
                    *it1.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_second, t284_item);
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
} }], &Vec::new()));
} }));
        match t278_result {
            Ok(()) => {}
            Err(t279_exc) => {
                let t279_exc = match t279_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t285_matched = false;
                if !t285_matched && py_exc_matches(&t279_exc, &py_builtin("OverflowError")) {
                    t285_matched = true;
                    py_current_exc_push(t279_exc.clone());
                    let t286_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t286_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t285_matched {
                    py_raise_value(t279_exc);
                }
            }
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_percentile_value"), &vec![cell_load(&v_averages, "averages"), v_int(50), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("shorth_mean")))) {
        cell_store(&v_width, py_bin_op("+", &py_bin_op("//", &py_call(&py_builtin("len"), &vec![cell_load(&v_ordered, "ordered")], &Vec::new()), &v_int(2)), &v_int(1)));
        cell_store(&v_start, py_call(&py_builtin("min"), &vec![py_call(&py_builtin("range"), &vec![py_bin_op("+", &py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_ordered, "ordered")], &Vec::new()), &cell_load(&v_width, "width")), &v_int(1))], &Vec::new())], &py_kwargs(vec![(Some("key"), { let v_ordered = v_ordered.clone(); let v_width = v_width.clone(); py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t287_bound = py_bind("<lambda>", &["position"], vec![], &[], vec![], args, kwargs);
let v_position = cell(t287_bound[0].clone());
py_run_func({ let v_position = v_position.clone(); let v_ordered = v_ordered.clone(); let v_width = v_width.clone(); move || {
    signal_return(py_bin_op("-", &py_subscript(&cell_load(&v_ordered, "ordered"), &py_bin_op("-", &py_bin_op("+", &cell_load(&v_position, "position"), &cell_load(&v_width, "width")), &v_int(1))), &py_subscript(&cell_load(&v_ordered, "ordered"), &cell_load(&v_position, "position"))));
} })
}) })])));
        cell_store(&v_part, py_subscript(&cell_load(&v_ordered, "ordered"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_start, "start"), &cell_load(&v_width, "width")), step: v_none() }))));
        let t289_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_self = v_self.clone(); let v_part = v_part.clone(); let v_width = v_width.clone(); let v_line = v_line.clone(); move || {
    signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![cell_load(&v_part, "part")], &Vec::new()), &cell_load(&v_width, "width")), cell_load(&v_line, "line")], &Vec::new()));
} }));
        match t289_result {
            Ok(()) => {}
            Err(t290_exc) => {
                let t290_exc = match t290_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t291_matched = false;
                if !t291_matched && py_exc_matches(&t290_exc, &py_builtin("OverflowError")) {
                    t291_matched = true;
                    py_current_exc_push(t290_exc.clone());
                    let t292_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t292_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t291_matched {
                    py_raise_value(t290_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("autocorrelation"), v_str("durbin_watson_statistic")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(py_compare_op("<", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &v_int(2)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " には 2 個以上の数値が必要です"]))], &Vec::new()));
        }
        cell_store(&v_lag, v_int(1));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("autocorrelation")))) {
            cell_store(&v_lag, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("ずらす数")], &Vec::new()));
            if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_lag, "lag"), &v_int(1))), { let v_lag = v_lag.clone(); let v_target = v_target.clone(); move || v_bool(py_compare_op(">=", &cell_load(&v_lag, "lag"), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()))) })) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": autocorrelation のずらす数は 1 以上で要素数未満にしてください"]))], &Vec::new()));
            }
        }
        let t294_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_mean = v_mean.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_squared = v_squared.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_result = v_result.clone(); let v_lag = v_lag.clone(); move || {
    cell_store(&v_mean, py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![cell_load(&v_target, "target")], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())));
    cell_store(&v_squared, py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_target = v_target.clone(); let v_mean = v_mean.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t296_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t296_pull = t296_pull.clone(); let v_target = v_target.clone(); let v_mean = v_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t297_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t297_item) = t297_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t297_item);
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
    if py_truthy(&v_bool(py_eq(&cell_load(&v_squared, "squared"), &v_int(0)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 一定の値だけのリストの", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " は求められません"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("autocorrelation")))) {
        cell_store(&v_result, py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_lag = v_lag.clone(); let v_target = v_target.clone(); let v_mean = v_mean.clone(); {
    let v_position = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_lag, "lag"), py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())], &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t298_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_position = v_position.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t298_pull = t298_pull.clone(); let v_lag = v_lag.clone(); let v_target = v_target.clone(); let v_mean = v_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t299_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t299_item) = t299_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_position, t299_item);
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
} }], &Vec::new()), &cell_load(&v_squared, "squared")));
        signal_return(py_call(&py_builtin("max"), &vec![py_unary("-", &v_float(1.0)), py_call(&py_builtin("min"), &vec![v_float(1.0), py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![cell_load(&v_result, "result"), cell_load(&v_line, "line")], &Vec::new())], &Vec::new())], &Vec::new()));
    }
    cell_store(&v_result, py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_target = v_target.clone(); {
    let v_position = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("range"), &vec![v_int(1), py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())], &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t300_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_position = v_position.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t300_pull = t300_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t301_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t301_item) = t301_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_position, t301_item);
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
} }], &Vec::new()), &cell_load(&v_squared, "squared")));
    signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![cell_load(&v_result, "result"), cell_load(&v_line, "line")], &Vec::new()));
} }));
        match t294_result {
            Ok(()) => {}
            Err(t295_exc) => {
                let t295_exc = match t295_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t302_matched = false;
                if !t302_matched && py_exc_matches(&t295_exc, &py_builtin("OverflowError")) {
                    t302_matched = true;
                    py_current_exc_push(t295_exc.clone());
                    let t303_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t303_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t302_matched {
                    py_raise_value(t295_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("weighted_moving_average")))) {
        cell_store(&v_window, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("窓の大きさ")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_window, "window"), &v_int(1))), { let v_window = v_window.clone(); let v_target = v_target.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_window, "window"), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": weighted_moving_average の窓の大きさは 1 以上で要素数以下にしてください"]))], &Vec::new()));
        }
        let t305_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_denominator = v_denominator.clone(); let v_window = v_window.clone(); let v_target = v_target.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); move || {
    cell_store(&v_denominator, py_bin_op("/", &py_bin_op("*", &cell_load(&v_window, "window"), &py_bin_op("+", &cell_load(&v_window, "window"), &v_int(1))), &v_int(2)));
    signal_return({ let v_target = v_target.clone(); let v_window = v_window.clone(); let v_self = v_self.clone(); let v_denominator = v_denominator.clone(); let v_line = v_line.clone(); {
    let v_start = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t307_iter = py_iterate(&py_call(&py_builtin("range"), &vec![py_bin_op("+", &py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &cell_load(&v_window, "window")), &v_int(1))], &Vec::new()));
    loop {
        let Some(t308_item) = py_iter_next(&t307_iter) else { break; };
        cell_store(&v_start, t308_item);
        items.push(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_window = v_window.clone(); let v_target = v_target.clone(); let v_start = v_start.clone(); {
    let v_offset = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_window, "window")], &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t309_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_offset = v_offset.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t309_pull = t309_pull.clone(); let v_window = v_window.clone(); let v_target = v_target.clone(); let v_start = v_start.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t310_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t310_item) = t310_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_offset, t310_item);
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
} }], &Vec::new()), &cell_load(&v_denominator, "denominator")), cell_load(&v_line, "line")], &Vec::new()));
    }
    v_list(items)
} });
} }));
        match t305_result {
            Ok(()) => {}
            Err(t306_exc) => {
                let t306_exc = match t306_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t311_matched = false;
                if !t311_matched && py_exc_matches(&t306_exc, &py_builtin("OverflowError")) {
                    t311_matched = true;
                    py_current_exc_push(t306_exc.clone());
                    let t312_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t312_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t311_matched {
                    py_raise_value(t306_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("interpercentile_range"), v_str("decile_ratio"), v_str("quartile_ratio"), v_str("coefficient_of_quartile_variation"), v_str("coefficient_of_range_variation")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("interpercentile_range")))) {
            cell_store(&v_percents, v_list(vec![]));
            let t313_iter = py_iterate(&py_subscript(&cell_load(&v_values, "values"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))));
            loop {
                let Some(t315_item) = py_iter_next(&t313_iter) else { break; };
                cell_store(&v_value, t315_item);
                let t316_code = py_run_loop_body({ let v_value = v_value.clone(); let v_line = v_line.clone(); let v_percents = v_percents.clone(); move || {
    if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_load_global(&g_get("_evaluator_statistics._is_number"), "_is_number"), &vec![cell_load(&v_value, "value")], &Vec::new()))), { let v_value = v_value.clone(); move || py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("float")], &Vec::new()), { let v_value = v_value.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "isfinite"), &vec![cell_load(&v_value, "value")], &Vec::new()))) }) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": interpercentile_range の百分位は有限の数値で書いてください"]))], &Vec::new()));
    }
    if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0))), { let v_value = v_value.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_value, "value"), &v_int(100))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": interpercentile_range の百分位は 0 から 100 の間で書いてください"]))], &Vec::new()));
    }
    let _ = py_call(&py_attr(&cell_load(&v_percents, "percents"), "append"), &vec![cell_load(&v_value, "value")], &Vec::new());
} });
                if t316_code == 1 { break; }
            }
            if py_truthy(&v_bool(py_compare_op("<", &py_subscript(&cell_load(&v_percents, "percents"), &v_int(0)), &py_subscript(&cell_load(&v_percents, "percents"), &v_int(1))))) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": interpercentile_range の高い側の百分位は低い側以上にしてください"]))], &Vec::new()));
            }
            cell_store(&v_high, py_call(&py_attr(&cell_load(&v_self, "self"), "_percentile_value"), &vec![cell_load(&v_ordered, "ordered"), py_subscript(&cell_load(&v_percents, "percents"), &v_int(0)), cell_load(&v_line, "line")], &Vec::new()));
            cell_store(&v_low, py_call(&py_attr(&cell_load(&v_self, "self"), "_percentile_value"), &vec![cell_load(&v_ordered, "ordered"), py_subscript(&cell_load(&v_percents, "percents"), &v_int(1)), cell_load(&v_line, "line")], &Vec::new()));
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_bin_op("-", &cell_load(&v_high, "high"), &cell_load(&v_low, "low")), cell_load(&v_line, "line")], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("decile_ratio")))) {
            cell_store(&v_high, py_call(&py_attr(&cell_load(&v_self, "self"), "_percentile_value"), &vec![cell_load(&v_ordered, "ordered"), v_int(90), cell_load(&v_line, "line")], &Vec::new()));
            cell_store(&v_low, py_call(&py_attr(&cell_load(&v_self, "self"), "_percentile_value"), &vec![cell_load(&v_ordered, "ordered"), v_int(10), cell_load(&v_line, "line")], &Vec::new()));
            if py_truthy(&v_bool(py_eq(&cell_load(&v_low, "low"), &v_int(0)))) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 10 百分位数が 0 のリストの decile_ratio は求められません"]))], &Vec::new()));
            }
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_bin_op("/", &cell_load(&v_high, "high"), &cell_load(&v_low, "low")), cell_load(&v_line, "line")], &Vec::new()));
        }
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("quartile_ratio"), v_str("coefficient_of_quartile_variation")]), &cell_load(&v_name, "name")))) {
            cell_store(&v_first, py_call(&py_attr(&cell_load(&v_self, "self"), "_percentile_value"), &vec![cell_load(&v_ordered, "ordered"), v_int(25), cell_load(&v_line, "line")], &Vec::new()));
            cell_store(&v_third, py_call(&py_attr(&cell_load(&v_self, "self"), "_percentile_value"), &vec![cell_load(&v_ordered, "ordered"), v_int(75), cell_load(&v_line, "line")], &Vec::new()));
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("quartile_ratio")))) {
                if py_truthy(&v_bool(py_eq(&cell_load(&v_first, "first"), &v_int(0)))) {
                    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 第 1 四分位数が 0 のリストの quartile_ratio は求められません"]))], &Vec::new()));
                }
                signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_bin_op("/", &cell_load(&v_third, "third"), &cell_load(&v_first, "first")), cell_load(&v_line, "line")], &Vec::new()));
            }
            if py_truthy(&v_bool(py_eq(&py_bin_op("+", &cell_load(&v_third, "third"), &cell_load(&v_first, "first")), &v_int(0)))) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 第 1 四分位数と第 3 四分位数の合計が 0 のリストのcoefficient_of_quartile_variation は求められません"]))], &Vec::new()));
            }
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_bin_op("/", &py_bin_op("-", &cell_load(&v_third, "third"), &cell_load(&v_first, "first")), &py_bin_op("+", &cell_load(&v_third, "third"), &cell_load(&v_first, "first"))), cell_load(&v_line, "line")], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&py_bin_op("+", &py_subscript(&cell_load(&v_ordered, "ordered"), &py_unary("-", &v_int(1))), &py_subscript(&cell_load(&v_ordered, "ordered"), &v_int(0))), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 最大値と最小値の合計が 0 のリストの coefficient_of_range_variation は求められません"]))], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_bin_op("/", &py_bin_op("-", &py_subscript(&cell_load(&v_ordered, "ordered"), &py_unary("-", &v_int(1))), &py_subscript(&cell_load(&v_ordered, "ordered"), &v_int(0))), &py_bin_op("+", &py_subscript(&cell_load(&v_ordered, "ordered"), &py_unary("-", &v_int(1))), &py_subscript(&cell_load(&v_ordered, "ordered"), &v_int(0)))), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("trimmed_variance"), v_str("winsorized_variance"), v_str("trimmed_standard_deviation"), v_str("winsorized_standard_deviation"), v_str("trimmed_sample_variance"), v_str("trimmed_sample_standard_deviation"), v_str("winsorized_sample_variance"), v_str("winsorized_sample_standard_deviation")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_percent, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
        if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_load_global(&g_get("_evaluator_statistics._is_number"), "_is_number"), &vec![cell_load(&v_percent, "percent")], &Vec::new()))), { let v_percent = v_percent.clone(); move || py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_percent, "percent"), py_builtin("float")], &Vec::new()), { let v_percent = v_percent.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "isfinite"), &vec![cell_load(&v_percent, "percent")], &Vec::new()))) }) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の割合は有限の数値で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_percent, "percent"), &v_int(0))), { let v_percent = v_percent.clone(); move || v_bool(py_compare_op(">=", &cell_load(&v_percent, "percent"), &v_int(50))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の割合は 0 以上 50 未満で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_cut, py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "floor"), &vec![py_bin_op("/", &py_bin_op("*", &py_call(&py_builtin("len"), &vec![cell_load(&v_ordered, "ordered")], &Vec::new()), &cell_load(&v_percent, "percent")), &v_int(100))], &Vec::new()));
        if py_truthy(&py_call(&py_attr(&cell_load(&v_name, "name"), "startswith"), &vec![v_str("winsorized_")], &Vec::new())) {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_cut, "cut"), &v_int(0)))) {
                cell_store(&v_part, py_call(&py_builtin("list"), &vec![cell_load(&v_target, "target")], &Vec::new()));
            } else {
                cell_store(&v_low, py_subscript(&cell_load(&v_ordered, "ordered"), &cell_load(&v_cut, "cut")));
                cell_store(&v_high, py_subscript(&cell_load(&v_ordered, "ordered"), &py_bin_op("-", &py_unary("-", &cell_load(&v_cut, "cut")), &v_int(1))));
                cell_store(&v_part, { let v_target = v_target.clone(); let v_low = v_low.clone(); let v_high = v_high.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t317_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t318_item) = py_iter_next(&t317_iter) else { break; };
        cell_store(&v_item, t318_item);
        items.push(py_call(&py_builtin("min"), &vec![py_call(&py_builtin("max"), &vec![cell_load(&v_item, "item"), cell_load(&v_low, "low")], &Vec::new()), cell_load(&v_high, "high")], &Vec::new()));
    }
    v_list(items)
} });
            }
        } else {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_cut, "cut"), &v_int(0)))) {
                cell_store(&v_part, py_call(&py_builtin("list"), &vec![cell_load(&v_ordered, "ordered")], &Vec::new()));
            } else {
                cell_store(&v_part, py_subscript(&cell_load(&v_ordered, "ordered"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_cut, "cut"), stop: py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_ordered, "ordered")], &Vec::new()), &cell_load(&v_cut, "cut")), step: v_none() }))));
            }
        }
        cell_store(&v_sample, v_bool(py_contains(&cell_load(&v_name, "name"), &v_str("_sample_"))));
        if py_truthy(&py_and(&cell_load(&v_sample, "sample"), { let v_part = v_part.clone(); move || v_bool(py_compare_op("<", &py_call(&py_builtin("len"), &vec![cell_load(&v_part, "part")], &Vec::new()), &v_int(2))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " には両端を除いた後に 2 個以上の数値が必要です"]))], &Vec::new()));
        }
        let t320_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_mean = v_mean.clone(); let v_self = v_self.clone(); let v_part = v_part.clone(); let v_divisor = v_divisor.clone(); let v_sample = v_sample.clone(); let v_variance = v_variance.clone(); let v_name = v_name.clone(); let v_line = v_line.clone(); move || {
    cell_store(&v_mean, py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![cell_load(&v_part, "part")], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_part, "part")], &Vec::new())));
    cell_store(&v_divisor, py_cond(py_truthy(&cell_load(&v_sample, "sample")), { let v_part = v_part.clone(); move || py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_part, "part")], &Vec::new()), &v_int(1)) }, { let v_part = v_part.clone(); move || py_call(&py_builtin("len"), &vec![cell_load(&v_part, "part")], &Vec::new()) }));
    cell_store(&v_variance, py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_part = v_part.clone(); let v_mean = v_mean.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_part, "part")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t322_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t322_pull = t322_pull.clone(); let v_part = v_part.clone(); let v_mean = v_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t323_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t323_item) = t323_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t323_item);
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
} }], &Vec::new()), &cell_load(&v_divisor, "divisor")));
    if py_truthy(&py_call(&py_attr(&cell_load(&v_name, "name"), "endswith"), &vec![v_str("standard_deviation")], &Vec::new())) {
        cell_store(&v_variance, py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "sqrt"), &vec![cell_load(&v_variance, "variance")], &Vec::new()));
    }
    signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![cell_load(&v_variance, "variance"), cell_load(&v_line, "line")], &Vec::new()));
} }));
        match t320_result {
            Ok(()) => {}
            Err(t321_exc) => {
                let t321_exc = match t321_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t324_matched = false;
                if !t324_matched && py_exc_matches(&t321_exc, &py_builtin("OverflowError")) {
                    t324_matched = true;
                    py_current_exc_push(t321_exc.clone());
                    let t325_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t325_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t324_matched {
                    py_raise_value(t321_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("qn_scale_estimator"), v_str("sn_scale_estimator")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(py_compare_op("<", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &v_int(2)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " には 2 個以上の数値が必要です"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_compare_op(">", &py_bin_op("//", &py_bin_op("*", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &v_int(1))), &v_int(2)), &v_int(1000000)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の要素数が多すぎます"]))], &Vec::new()));
        }
        let t327_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_name = v_name.clone(); let v_differences = v_differences.clone(); let v_target = v_target.clone(); let v_half = v_half.clone(); let v_rank = v_rank.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); let v_medians = v_medians.clone(); let v_item = v_item.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("qn_scale_estimator")))) {
        cell_store(&v_differences, py_call(&py_builtin("sorted"), &vec![{ let v_target = v_target.clone(); {
    let v_first = cell(v_unbound());
    let v_second = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    let it1: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active1: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("range"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())], &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t329_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_first = v_first.clone(); let v_second = v_second.clone(); let it0 = it0.clone(); let it1 = it1.clone(); let inner_active0 = inner_active0.clone(); let inner_active1 = inner_active1.clone(); let t329_pull = t329_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                if inner_active0.get() {
                    let t330_value = t329_pull.borrow().as_ref().unwrap().clone()(1);
                    if t330_value.is_some() { return t330_value; }
                    inner_active0.set(false);
                }
                let t331_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t331_item) = t331_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_first, t331_item);
                inner_active0.set(true);
                let t332_value = t329_pull.borrow().as_ref().unwrap().clone()(1);
                if t332_value.is_some() { return t332_value; }
                inner_active0.set(false);
            }
        }
        1 => {
            loop {
                if it1.borrow().is_none() {
                    *it1.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("range"), &vec![py_bin_op("+", &cell_load(&v_first, "first"), &v_int(1)), py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())], &Vec::new())));
                }
                let t333_item = { let iter_value = it1.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t333_item) = t333_item else {
                    *it1.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_second, t333_item);
                return Some(py_call(&py_builtin("abs"), &vec![py_bin_op("-", &py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_first, "first")), &py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_second, "second")))], &Vec::new()));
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
        cell_store(&v_half, py_bin_op("+", &py_bin_op("//", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &v_int(2)), &v_int(1)));
        cell_store(&v_rank, py_bin_op("//", &py_bin_op("*", &cell_load(&v_half, "half"), &py_bin_op("-", &cell_load(&v_half, "half"), &v_int(1))), &v_int(2)));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_bin_op("*", &v_float(2.2219), &py_subscript(&cell_load(&v_differences, "differences"), &py_bin_op("-", &cell_load(&v_rank, "rank"), &v_int(1)))), cell_load(&v_line, "line")], &Vec::new()));
    }
    cell_store(&v_medians, v_list(vec![]));
    let t334_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t336_item) = py_iter_next(&t334_iter) else { break; };
        cell_store(&v_item, t336_item);
        let t337_code = py_run_loop_body({ let v_differences = v_differences.clone(); let v_target = v_target.clone(); let v_item = v_item.clone(); let v_medians = v_medians.clone(); move || {
    cell_store(&v_differences, py_call(&py_builtin("sorted"), &vec![{ let v_target = v_target.clone(); let v_item = v_item.clone(); {
    let v_other = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t338_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_other = v_other.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t338_pull = t338_pull.clone(); let v_target = v_target.clone(); let v_item = v_item.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t339_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t339_item) = t339_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_other, t339_item);
                return Some(py_call(&py_builtin("abs"), &vec![py_bin_op("-", &cell_load(&v_item, "item"), &cell_load(&v_other, "other"))], &Vec::new()));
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
    let _ = py_call(&py_attr(&cell_load(&v_medians, "medians"), "append"), &vec![py_subscript(&cell_load(&v_differences, "differences"), &py_bin_op("//", &py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_differences, "differences")], &Vec::new()), &v_int(1)), &v_int(2)))], &Vec::new());
} });
        if t337_code == 1 { break; }
    }
    let _ = py_call(&py_attr(&cell_load(&v_medians, "medians"), "sort"), &Vec::new(), &Vec::new());
    signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_bin_op("*", &v_float(1.1926), &py_subscript(&cell_load(&v_medians, "medians"), &py_bin_op("//", &py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_medians, "medians")], &Vec::new()), &v_int(1)), &v_int(2)))), cell_load(&v_line, "line")], &Vec::new()));
} }));
        match t327_result {
            Ok(()) => {}
            Err(t328_exc) => {
                let t328_exc = match t328_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t340_matched = false;
                if !t340_matched && py_exc_matches(&t328_exc, &py_builtin("OverflowError")) {
                    t340_matched = true;
                    py_current_exc_push(t328_exc.clone());
                    let t341_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t341_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t340_matched {
                    py_raise_value(t328_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("normalized_entropy"), v_str("renyi_entropy"), v_str("effective_number_of_species")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&py_call(&py_builtin("any"), &vec![{ let v_target = v_target.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t342_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t342_pull = t342_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t343_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t343_item) = t343_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t343_item);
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
} }], &Vec::new())) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは0 以上の数値だけのリストです"]))], &Vec::new()));
        }
        cell_store(&v_order, v_none());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("renyi_entropy")))) {
            cell_store(&v_order, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
            if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_load_global(&g_get("_evaluator_statistics._is_number"), "_is_number"), &vec![cell_load(&v_order, "order")], &Vec::new()))), { let v_order = v_order.clone(); move || py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_order, "order"), py_builtin("float")], &Vec::new()), { let v_order = v_order.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "isfinite"), &vec![cell_load(&v_order, "order")], &Vec::new()))) }) })) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": renyi_entropy の次数は有限の数値で書いてください"]))], &Vec::new()));
            }
            if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_order, "order"), &v_int(0))), { let v_order = v_order.clone(); move || v_bool(py_eq(&cell_load(&v_order, "order"), &v_int(1))) })) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": renyi_entropy の次数は 0 以上で 1 以外にしてください"]))], &Vec::new()));
            }
        }
        let t345_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_total = v_total.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_shares = v_shares.clone(); let v_order = v_order.clone(); let v_entropy = v_entropy.clone(); let v_bits = v_bits.clone(); move || {
    cell_store(&v_total, py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![cell_load(&v_target, "target")], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_total, "total"), &v_int(0)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の合計は正の数値にしてください"]))], &Vec::new()));
    }
    cell_store(&v_shares, { let v_target = v_target.clone(); let v_total = v_total.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t347_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t348_item) = py_iter_next(&t347_iter) else { break; };
        cell_store(&v_item, t348_item);
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_item, "item"), &v_int(0)))) {
            items.push(py_bin_op("/", &cell_load(&v_item, "item"), &cell_load(&v_total, "total")));
        }
    }
    v_list(items)
} });
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("renyi_entropy")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_order, "order"), &v_int(0)))) {
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "log2"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_shares, "shares")], &Vec::new())], &Vec::new()), cell_load(&v_line, "line")], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_bin_op("+", &py_bin_op("/", &py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "log2"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_shares = v_shares.clone(); let v_order = v_order.clone(); {
    let v_share = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_shares, "shares")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t349_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_share = v_share.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t349_pull = t349_pull.clone(); let v_shares = v_shares.clone(); let v_order = v_order.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t350_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t350_item) = t350_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_share, t350_item);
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
} }], &Vec::new())], &Vec::new()), &py_bin_op("-", &v_int(1), &cell_load(&v_order, "order"))), &v_float(0.0)), cell_load(&v_line, "line")], &Vec::new()));
    }
    cell_store(&v_entropy, py_unary("-", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_shares = v_shares.clone(); {
    let v_share = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_shares, "shares")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t351_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_share = v_share.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t351_pull = t351_pull.clone(); let v_shares = v_shares.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t352_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t352_item) = t352_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_share, t352_item);
                return Some(py_bin_op("*", &cell_load(&v_share, "share"), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "log"), &vec![cell_load(&v_share, "share")], &Vec::new())));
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
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("effective_number_of_species")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "exp"), &vec![cell_load(&v_entropy, "entropy")], &Vec::new()), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &v_int(1)))) {
        signal_return(v_float(0.0));
    }
    cell_store(&v_bits, py_unary("-", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_shares = v_shares.clone(); {
    let v_share = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_shares, "shares")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t353_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_share = v_share.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t353_pull = t353_pull.clone(); let v_shares = v_shares.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t354_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t354_item) = t354_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_share, t354_item);
                return Some(py_bin_op("*", &cell_load(&v_share, "share"), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "log2"), &vec![cell_load(&v_share, "share")], &Vec::new())));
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
    signal_return(py_call(&py_builtin("max"), &vec![v_float(0.0), py_call(&py_builtin("min"), &vec![v_float(1.0), py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_bin_op("+", &py_bin_op("/", &cell_load(&v_bits, "bits"), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "log2"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())], &Vec::new())), &v_float(0.0)), cell_load(&v_line, "line")], &Vec::new())], &Vec::new())], &Vec::new()));
} }));
        match t345_result {
            Ok(()) => {}
            Err(t346_exc) => {
                let t346_exc = match t346_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t355_matched = false;
                if !t355_matched && py_exc_matches(&t346_exc, &py_builtin("OverflowError")) {
                    t355_matched = true;
                    py_current_exc_push(t346_exc.clone());
                    let t356_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t356_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t355_matched {
                    py_raise_value(t346_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("normalized_median_absolute_deviation"), v_str("shamos_scale_estimator"), v_str("biweight_location"), v_str("biweight_midvariance")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_center, py_call(&py_attr(&cell_load(&v_self, "self"), "_percentile_value"), &vec![cell_load(&v_ordered, "ordered"), v_int(50), cell_load(&v_line, "line")], &Vec::new()));
        cell_store(&v_deviations, py_call(&py_builtin("sorted"), &vec![{ let v_target = v_target.clone(); let v_center = v_center.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t357_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t357_pull = t357_pull.clone(); let v_target = v_target.clone(); let v_center = v_center.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t358_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t358_item) = t358_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t358_item);
                return Some(py_call(&py_builtin("abs"), &vec![py_bin_op("-", &cell_load(&v_item, "item"), &cell_load(&v_center, "center"))], &Vec::new()));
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
        cell_store(&v_mad, py_call(&py_attr(&cell_load(&v_self, "self"), "_percentile_value"), &vec![cell_load(&v_deviations, "deviations"), v_int(50), cell_load(&v_line, "line")], &Vec::new()));
        let t360_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_name = v_name.clone(); let v_self = v_self.clone(); let v_mad = v_mad.clone(); let v_line = v_line.clone(); let v_target = v_target.clone(); let v_differences = v_differences.clone(); let v_center = v_center.clone(); let v_weighted = v_weighted.clone(); let v_weights = v_weights.clone(); let v_item = v_item.clone(); let v_ratio = v_ratio.clone(); let v_weight = v_weight.clone(); let v_numerator = v_numerator.clone(); let v_denominator = v_denominator.clone(); let v_bottom = v_bottom.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("normalized_median_absolute_deviation")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_bin_op("*", &v_float(1.4826), &cell_load(&v_mad, "mad")), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("shamos_scale_estimator")))) {
        if py_truthy(&v_bool(py_compare_op("<", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &v_int(2)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " には 2 個以上の数値が必要です"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_compare_op(">", &py_bin_op("//", &py_bin_op("*", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &v_int(1))), &v_int(2)), &v_int(1000000)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の要素数が多すぎます"]))], &Vec::new()));
        }
        cell_store(&v_differences, py_call(&py_builtin("sorted"), &vec![{ let v_target = v_target.clone(); {
    let v_first = cell(v_unbound());
    let v_second = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    let it1: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active1: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("range"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())], &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t362_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_first = v_first.clone(); let v_second = v_second.clone(); let it0 = it0.clone(); let it1 = it1.clone(); let inner_active0 = inner_active0.clone(); let inner_active1 = inner_active1.clone(); let t362_pull = t362_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                if inner_active0.get() {
                    let t363_value = t362_pull.borrow().as_ref().unwrap().clone()(1);
                    if t363_value.is_some() { return t363_value; }
                    inner_active0.set(false);
                }
                let t364_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t364_item) = t364_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_first, t364_item);
                inner_active0.set(true);
                let t365_value = t362_pull.borrow().as_ref().unwrap().clone()(1);
                if t365_value.is_some() { return t365_value; }
                inner_active0.set(false);
            }
        }
        1 => {
            loop {
                if it1.borrow().is_none() {
                    *it1.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("range"), &vec![py_bin_op("+", &cell_load(&v_first, "first"), &v_int(1)), py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())], &Vec::new())));
                }
                let t366_item = { let iter_value = it1.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t366_item) = t366_item else {
                    *it1.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_second, t366_item);
                return Some(py_call(&py_builtin("abs"), &vec![py_bin_op("-", &py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_first, "first")), &py_subscript(&cell_load(&v_target, "target"), &cell_load(&v_second, "second")))], &Vec::new()));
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
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_bin_op("*", &v_float(1.048358), &py_call(&py_attr(&cell_load(&v_self, "self"), "_percentile_value"), &vec![cell_load(&v_differences, "differences"), v_int(50), cell_load(&v_line, "line")], &Vec::new())), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_mad, "mad"), &v_int(0)))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("biweight_location")))) {
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_call(&py_builtin("float"), &vec![cell_load(&v_center, "center")], &Vec::new()), cell_load(&v_line, "line")], &Vec::new()));
        }
        signal_return(v_float(0.0));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("biweight_location")))) {
        cell_store(&v_weighted, v_list(vec![]));
        cell_store(&v_weights, v_list(vec![]));
        let t367_iter = py_iterate(&cell_load(&v_target, "target"));
        loop {
            let Some(t369_item) = py_iter_next(&t367_iter) else { break; };
            cell_store(&v_item, t369_item);
            let t370_code = py_run_loop_body({ let v_ratio = v_ratio.clone(); let v_item = v_item.clone(); let v_center = v_center.clone(); let v_mad = v_mad.clone(); let v_weight = v_weight.clone(); let v_weighted = v_weighted.clone(); let v_weights = v_weights.clone(); move || {
    cell_store(&v_ratio, py_bin_op("/", &py_bin_op("-", &cell_load(&v_item, "item"), &cell_load(&v_center, "center")), &py_bin_op("*", &v_int(6), &cell_load(&v_mad, "mad"))));
    if py_truthy(&v_bool(py_compare_op("<", &py_call(&py_builtin("abs"), &vec![cell_load(&v_ratio, "ratio")], &Vec::new()), &v_int(1)))) {
        cell_store(&v_weight, py_bin_op("**", &py_bin_op("-", &v_int(1), &py_bin_op("**", &cell_load(&v_ratio, "ratio"), &v_int(2))), &v_int(2)));
        let _ = py_call(&py_attr(&cell_load(&v_weighted, "weighted"), "append"), &vec![py_bin_op("*", &py_bin_op("-", &cell_load(&v_item, "item"), &cell_load(&v_center, "center")), &cell_load(&v_weight, "weight"))], &Vec::new());
        let _ = py_call(&py_attr(&cell_load(&v_weights, "weights"), "append"), &vec![cell_load(&v_weight, "weight")], &Vec::new());
    }
} });
            if t370_code == 1 { break; }
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_bin_op("+", &cell_load(&v_center, "center"), &py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![cell_load(&v_weighted, "weighted")], &Vec::new()), &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![cell_load(&v_weights, "weights")], &Vec::new()))), cell_load(&v_line, "line")], &Vec::new()));
    }
    cell_store(&v_numerator, v_list(vec![]));
    cell_store(&v_denominator, v_list(vec![]));
    let t371_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t373_item) = py_iter_next(&t371_iter) else { break; };
        cell_store(&v_item, t373_item);
        let t374_code = py_run_loop_body({ let v_ratio = v_ratio.clone(); let v_item = v_item.clone(); let v_center = v_center.clone(); let v_mad = v_mad.clone(); let v_numerator = v_numerator.clone(); let v_denominator = v_denominator.clone(); move || {
    cell_store(&v_ratio, py_bin_op("/", &py_bin_op("-", &cell_load(&v_item, "item"), &cell_load(&v_center, "center")), &py_bin_op("*", &v_int(9), &cell_load(&v_mad, "mad"))));
    if py_truthy(&v_bool(py_compare_op("<", &py_call(&py_builtin("abs"), &vec![cell_load(&v_ratio, "ratio")], &Vec::new()), &v_int(1)))) {
        let _ = py_call(&py_attr(&cell_load(&v_numerator, "numerator"), "append"), &vec![py_bin_op("*", &py_bin_op("**", &py_bin_op("-", &cell_load(&v_item, "item"), &cell_load(&v_center, "center")), &v_int(2)), &py_bin_op("**", &py_bin_op("-", &v_int(1), &py_bin_op("**", &cell_load(&v_ratio, "ratio"), &v_int(2))), &v_int(4)))], &Vec::new());
        let _ = py_call(&py_attr(&cell_load(&v_denominator, "denominator"), "append"), &vec![py_bin_op("*", &py_bin_op("-", &v_int(1), &py_bin_op("**", &cell_load(&v_ratio, "ratio"), &v_int(2))), &py_bin_op("-", &v_int(1), &py_bin_op("*", &v_int(5), &py_bin_op("**", &cell_load(&v_ratio, "ratio"), &v_int(2)))))], &Vec::new());
    }
} });
        if t374_code == 1 { break; }
    }
    cell_store(&v_bottom, py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![cell_load(&v_denominator, "denominator")], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_bottom, "bottom"), &v_int(0)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " は求められません"]))], &Vec::new()));
    }
    signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_bin_op("/", &py_bin_op("*", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![cell_load(&v_numerator, "numerator")], &Vec::new())), &py_bin_op("**", &cell_load(&v_bottom, "bottom"), &v_int(2))), cell_load(&v_line, "line")], &Vec::new()));
} }));
        match t360_result {
            Ok(()) => {}
            Err(t361_exc) => {
                let t361_exc = match t361_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t375_matched = false;
                if !t375_matched && py_exc_matches(&t361_exc, &py_builtin("OverflowError")) {
                    t375_matched = true;
                    py_current_exc_push(t361_exc.clone());
                    let t376_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t376_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t375_matched {
                    py_raise_value(t361_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("tsallis_entropy"), v_str("hill_number"), v_str("inverse_simpson_index"), v_str("berger_parker_index")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&py_call(&py_builtin("any"), &vec![{ let v_target = v_target.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t377_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t377_pull = t377_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t378_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t378_item) = t378_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t378_item);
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
} }], &Vec::new())) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは0 以上の数値だけのリストです"]))], &Vec::new()));
        }
        cell_store(&v_order, v_none());
        if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("tsallis_entropy"), v_str("hill_number")]), &cell_load(&v_name, "name")))) {
            cell_store(&v_order, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
            if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_load_global(&g_get("_evaluator_statistics._is_number"), "_is_number"), &vec![cell_load(&v_order, "order")], &Vec::new()))), { let v_order = v_order.clone(); move || py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_order, "order"), py_builtin("float")], &Vec::new()), { let v_order = v_order.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "isfinite"), &vec![cell_load(&v_order, "order")], &Vec::new()))) }) })) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の次数は有限の数値で書いてください"]))], &Vec::new()));
            }
            if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_order, "order"), &v_int(0))), { let v_name = v_name.clone(); let v_order = v_order.clone(); move || py_and(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("tsallis_entropy"))), { let v_order = v_order.clone(); move || v_bool(py_eq(&cell_load(&v_order, "order"), &v_int(1))) }) })) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![py_bin_op("+", &v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の次数は "])), &py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("tsallis_entropy")))), move || v_str("0 以上で 1 以外にしてください"), move || v_str("0 以上で書いてください")))], &Vec::new()));
            }
        }
        let t380_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_total = v_total.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_shares = v_shares.clone(); let v_order = v_order.clone(); let v_entropy = v_entropy.clone(); move || {
    cell_store(&v_total, py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![cell_load(&v_target, "target")], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_total, "total"), &v_int(0)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の合計は正の数値にしてください"]))], &Vec::new()));
    }
    cell_store(&v_shares, { let v_target = v_target.clone(); let v_total = v_total.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t382_iter = py_iterate(&cell_load(&v_target, "target"));
    loop {
        let Some(t383_item) = py_iter_next(&t382_iter) else { break; };
        cell_store(&v_item, t383_item);
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_item, "item"), &v_int(0)))) {
            items.push(py_bin_op("/", &cell_load(&v_item, "item"), &cell_load(&v_total, "total")));
        }
    }
    v_list(items)
} });
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("berger_parker_index")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_call(&py_builtin("max"), &vec![cell_load(&v_shares, "shares")], &Vec::new()), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("inverse_simpson_index")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_bin_op("/", &v_int(1), &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_shares = v_shares.clone(); {
    let v_share = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_shares, "shares")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t384_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_share = v_share.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t384_pull = t384_pull.clone(); let v_shares = v_shares.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t385_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t385_item) = t385_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_share, t385_item);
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
} }], &Vec::new())), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("hill_number")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_order, "order"), &v_int(0)))) {
            signal_return(py_call(&py_builtin("float"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_shares, "shares")], &Vec::new())], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_order, "order"), &v_int(1)))) {
            cell_store(&v_entropy, py_unary("-", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_shares = v_shares.clone(); {
    let v_share = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_shares, "shares")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t386_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_share = v_share.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t386_pull = t386_pull.clone(); let v_shares = v_shares.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t387_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t387_item) = t387_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_share, t387_item);
                return Some(py_bin_op("*", &cell_load(&v_share, "share"), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "log"), &vec![cell_load(&v_share, "share")], &Vec::new())));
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
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "exp"), &vec![cell_load(&v_entropy, "entropy")], &Vec::new()), cell_load(&v_line, "line")], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_bin_op("**", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_shares = v_shares.clone(); let v_order = v_order.clone(); {
    let v_share = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_shares, "shares")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t388_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_share = v_share.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t388_pull = t388_pull.clone(); let v_shares = v_shares.clone(); let v_order = v_order.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t389_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t389_item) = t389_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_share, t389_item);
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
} }], &Vec::new()), &py_bin_op("/", &v_int(1), &py_bin_op("-", &v_int(1), &cell_load(&v_order, "order")))), cell_load(&v_line, "line")], &Vec::new()));
    }
    signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_bin_op("+", &py_bin_op("/", &py_bin_op("-", &v_int(1), &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_shares = v_shares.clone(); let v_order = v_order.clone(); {
    let v_share = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_shares, "shares")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t390_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_share = v_share.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t390_pull = t390_pull.clone(); let v_shares = v_shares.clone(); let v_order = v_order.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t391_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t391_item) = t391_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_share, t391_item);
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
} }], &Vec::new())), &py_bin_op("*", &py_bin_op("-", &cell_load(&v_order, "order"), &v_int(1)), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "log"), &vec![v_int(2)], &Vec::new()))), &v_float(0.0)), cell_load(&v_line, "line")], &Vec::new()));
} }));
        match t380_result {
            Ok(()) => {}
            Err(t381_exc) => {
                let t381_exc = match t381_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t392_matched = false;
                if !t392_matched && py_exc_matches(&t381_exc, &py_builtin("OverflowError")) {
                    t392_matched = true;
                    py_current_exc_push(t381_exc.clone());
                    let t393_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t393_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t392_matched {
                    py_raise_value(t381_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("cumulative_median")))) {
        signal_return({ let v_target = v_target.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); {
    let v_end = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t394_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(1), py_bin_op("+", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &v_int(1))], &Vec::new()));
    loop {
        let Some(t395_item) = py_iter_next(&t394_iter) else { break; };
        cell_store(&v_end, t395_item);
        items.push(py_call(&py_attr(&cell_load(&v_self, "self"), "_percentile_value"), &vec![py_call(&py_builtin("sorted"), &vec![py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_end, "end"), step: v_none() })))], &Vec::new()), v_int(50), cell_load(&v_line, "line")], &Vec::new()));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("moving_average")))) {
        cell_store(&v_window, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("窓の大きさ")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_window, "window"), &v_int(1))), { let v_window = v_window.clone(); let v_target = v_target.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_window, "window"), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": moving_average の窓の大きさは 1 以上で要素数以下にしてください"]))], &Vec::new()));
        }
        let t397_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_target = v_target.clone(); let v_window = v_window.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); move || {
    signal_return({ let v_target = v_target.clone(); let v_window = v_window.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); {
    let v_start = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t399_iter = py_iterate(&py_call(&py_builtin("range"), &vec![py_bin_op("+", &py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &cell_load(&v_window, "window")), &v_int(1))], &Vec::new()));
    loop {
        let Some(t400_item) = py_iter_next(&t399_iter) else { break; };
        cell_store(&v_start, t400_item);
        items.push(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_start, "start"), &cell_load(&v_window, "window")), step: v_none() })))], &Vec::new()), &cell_load(&v_window, "window")), cell_load(&v_line, "line")], &Vec::new()));
    }
    v_list(items)
} });
} }));
        match t397_result {
            Ok(()) => {}
            Err(t398_exc) => {
                let t398_exc = match t398_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t401_matched = false;
                if !t401_matched && py_exc_matches(&t398_exc, &py_builtin("OverflowError")) {
                    t401_matched = true;
                    py_current_exc_push(t398_exc.clone());
                    let t402_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t402_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t401_matched {
                    py_raise_value(t398_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("exponential_moving_average")))) {
        cell_store(&v_alpha, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
        if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_load_global(&g_get("_evaluator_statistics._is_number"), "_is_number"), &vec![cell_load(&v_alpha, "alpha")], &Vec::new()))), { let v_alpha = v_alpha.clone(); move || py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_alpha, "alpha"), py_builtin("float")], &Vec::new()), { let v_alpha = v_alpha.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "isfinite"), &vec![cell_load(&v_alpha, "alpha")], &Vec::new()))) }) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": exponential_moving_average の重みは有限の数値で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&py_or(&v_bool(py_compare_op("<=", &cell_load(&v_alpha, "alpha"), &v_int(0))), { let v_alpha = v_alpha.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_alpha, "alpha"), &v_int(1))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": exponential_moving_average の重みは 0 より大きく 1 以下で書いてください"]))], &Vec::new()));
        }
        let t404_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_result = v_result.clone(); let v_target = v_target.clone(); let v_item = v_item.clone(); let v_self = v_self.clone(); let v_alpha = v_alpha.clone(); let v_line = v_line.clone(); move || {
    cell_store(&v_result, v_list(vec![py_call(&py_builtin("float"), &vec![py_subscript(&cell_load(&v_target, "target"), &v_int(0))], &Vec::new())]));
    let t406_iter = py_iterate(&py_subscript(&cell_load(&v_target, "target"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))));
    loop {
        let Some(t408_item) = py_iter_next(&t406_iter) else { break; };
        cell_store(&v_item, t408_item);
        let t409_code = py_run_loop_body({ let v_result = v_result.clone(); let v_self = v_self.clone(); let v_alpha = v_alpha.clone(); let v_item = v_item.clone(); let v_line = v_line.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_bin_op("+", &py_bin_op("*", &cell_load(&v_alpha, "alpha"), &cell_load(&v_item, "item")), &py_bin_op("*", &py_bin_op("-", &v_int(1), &cell_load(&v_alpha, "alpha")), &py_subscript(&cell_load(&v_result, "result"), &py_unary("-", &v_int(1))))), cell_load(&v_line, "line")], &Vec::new())], &Vec::new());
} });
        if t409_code == 1 { break; }
    }
    signal_return(cell_load(&v_result, "result"));
} }));
        match t404_result {
            Ok(()) => {}
            Err(t405_exc) => {
                let t405_exc = match t405_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t410_matched = false;
                if !t410_matched && py_exc_matches(&t405_exc, &py_builtin("OverflowError")) {
                    t410_matched = true;
                    py_current_exc_push(t405_exc.clone());
                    let t411_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t411_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t410_matched {
                    py_raise_value(t405_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("gini_coefficient"), v_str("shannon_entropy")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&py_call(&py_builtin("any"), &vec![{ let v_target = v_target.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t412_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t412_pull = t412_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t413_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t413_item) = t413_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t413_item);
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
} }], &Vec::new())) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは0 以上の数値だけのリストです"]))], &Vec::new()));
        }
        let t415_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_total = v_total.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_name = v_name.clone(); let v_weighted = v_weighted.clone(); let v_ordered = v_ordered.clone(); let v_result = v_result.clone(); let v_line = v_line.clone(); move || {
    cell_store(&v_total, py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![cell_load(&v_target, "target")], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("gini_coefficient")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_total, "total"), &v_int(0)))) {
            signal_return(v_float(0.0));
        }
        cell_store(&v_weighted, py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_ordered = v_ordered.clone(); {
    let v_item = cell(v_unbound());
    let v_position = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_ordered, "ordered")], &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t417_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let v_position = v_position.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t417_pull = t417_pull.clone(); let v_ordered = v_ordered.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t418_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t418_item) = t418_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t419_unpack = py_unpack(&t418_item, 2);
                cell_store(&v_position, t419_unpack[0].clone());
                cell_store(&v_item, t419_unpack[1].clone());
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
} }], &Vec::new()));
        cell_store(&v_result, py_bin_op("-", &py_bin_op("/", &py_bin_op("*", &v_int(2), &cell_load(&v_weighted, "weighted")), &py_bin_op("*", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &cell_load(&v_total, "total"))), &py_bin_op("/", &py_bin_op("+", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &v_int(1)), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()))));
        signal_return(py_call(&py_builtin("max"), &vec![v_float(0.0), py_call(&py_builtin("min"), &vec![v_float(1.0), py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![cell_load(&v_result, "result"), cell_load(&v_line, "line")], &Vec::new())], &Vec::new())], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_total, "total"), &v_int(0)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": shannon_entropy の合計は正の数値にしてください"]))], &Vec::new()));
    }
    signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_bin_op("+", &py_unary("-", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_target = v_target.clone(); let v_total = v_total.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t420_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t420_pull = t420_pull.clone(); let v_target = v_target.clone(); let v_total = v_total.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t421_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t421_item) = t421_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t421_item);
                if !(py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_item, "item"), &v_int(0))))) { continue; }
                return Some(py_bin_op("*", &py_bin_op("/", &cell_load(&v_item, "item"), &cell_load(&v_total, "total")), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "log2"), &vec![py_bin_op("/", &cell_load(&v_item, "item"), &cell_load(&v_total, "total"))], &Vec::new())));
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
} }], &Vec::new())), &v_float(0.0)), cell_load(&v_line, "line")], &Vec::new()));
} }));
        match t415_result {
            Ok(()) => {}
            Err(t416_exc) => {
                let t416_exc = match t416_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t422_matched = false;
                if !t422_matched && py_exc_matches(&t416_exc, &py_builtin("OverflowError")) {
                    t422_matched = true;
                    py_current_exc_push(t416_exc.clone());
                    let t423_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t423_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t422_matched {
                    py_raise_value(t416_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("standard_error")))) {
        if py_truthy(&v_bool(py_compare_op("<", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &v_int(2)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": standard_error には 2 個以上の数値が必要です"]))], &Vec::new()));
        }
        let t425_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_mean = v_mean.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_squared = v_squared.clone(); let v_line = v_line.clone(); move || {
    cell_store(&v_mean, py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![cell_load(&v_target, "target")], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())));
    cell_store(&v_squared, py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_target = v_target.clone(); let v_mean = v_mean.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t427_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t427_pull = t427_pull.clone(); let v_target = v_target.clone(); let v_mean = v_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t428_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t428_item) = t428_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t428_item);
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
    signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "sqrt"), &vec![py_bin_op("/", &py_bin_op("/", &cell_load(&v_squared, "squared"), &py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &v_int(1))), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()))], &Vec::new()), cell_load(&v_line, "line")], &Vec::new()));
} }));
        match t425_result {
            Ok(()) => {}
            Err(t426_exc) => {
                let t426_exc = match t426_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t429_matched = false;
                if !t429_matched && py_exc_matches(&t426_exc, &py_builtin("OverflowError")) {
                    t429_matched = true;
                    py_current_exc_push(t426_exc.clone());
                    let t430_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t430_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t429_matched {
                    py_raise_value(t426_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("winsorized_mean")))) {
        cell_store(&v_percent, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
        if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_load_global(&g_get("_evaluator_statistics._is_number"), "_is_number"), &vec![cell_load(&v_percent, "percent")], &Vec::new()))), { let v_percent = v_percent.clone(); move || py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_percent, "percent"), py_builtin("float")], &Vec::new()), { let v_percent = v_percent.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "isfinite"), &vec![cell_load(&v_percent, "percent")], &Vec::new()))) }) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": winsorized_mean の割合は有限の数値で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_percent, "percent"), &v_int(0))), { let v_percent = v_percent.clone(); move || v_bool(py_compare_op(">=", &cell_load(&v_percent, "percent"), &v_int(50))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": winsorized_mean の割合は 0 以上 50 未満で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_cut, py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "floor"), &vec![py_bin_op("/", &py_bin_op("*", &py_call(&py_builtin("len"), &vec![cell_load(&v_ordered, "ordered")], &Vec::new()), &cell_load(&v_percent, "percent")), &v_int(100))], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_cut, "cut"), &v_int(0)))) {
            cell_store(&v_kept, cell_load(&v_ordered, "ordered"));
        } else {
            cell_store(&v_kept, py_bin_op("+", &py_bin_op("+", &py_bin_op("*", &v_list(vec![py_subscript(&cell_load(&v_ordered, "ordered"), &cell_load(&v_cut, "cut"))]), &cell_load(&v_cut, "cut")), &py_subscript(&cell_load(&v_ordered, "ordered"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_cut, "cut"), stop: py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_ordered, "ordered")], &Vec::new()), &cell_load(&v_cut, "cut")), step: v_none() })))), &py_bin_op("*", &v_list(vec![py_subscript(&cell_load(&v_ordered, "ordered"), &py_bin_op("-", &py_unary("-", &cell_load(&v_cut, "cut")), &v_int(1)))]), &cell_load(&v_cut, "cut"))));
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![cell_load(&v_kept, "kept")], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_kept, "kept")], &Vec::new())), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("weighted_mean"), v_str("weighted_variance"), v_str("weighted_standard_deviation"), v_str("weighted_median")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_weights, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_numeric_list"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool((!py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_weights, "weights")], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()))))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の値と重みは同じ長さにしてください"]))], &Vec::new()));
        }
        if py_truthy(&py_call(&py_builtin("any"), &vec![{ let v_weights = v_weights.clone(); {
    let v_weight = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_weights, "weights")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t431_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_weight = v_weight.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t431_pull = t431_pull.clone(); let v_weights = v_weights.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t432_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t432_item) = t432_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_weight, t432_item);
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
} }], &Vec::new())) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の重みは0 以上の数値で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_total_weight, py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![cell_load(&v_weights, "weights")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_total_weight, "total_weight"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の重みの合計は正の数値にしてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("weighted_median")))) {
            cell_store(&v_accumulated, v_int(0));
            let t433_iter = py_iterate(&py_call(&py_builtin("sorted"), &vec![py_call(&py_builtin("zip"), &vec![cell_load(&v_target, "target"), cell_load(&v_weights, "weights")], &py_kwargs(vec![(Some("strict"), v_bool(true))]))], &Vec::new()));
            loop {
                let Some(t435_item) = py_iter_next(&t433_iter) else { break; };
                let t436_unpack = py_unpack(&t435_item, 2);
                cell_store(&v_item, t436_unpack[0].clone());
                cell_store(&v_weight, t436_unpack[1].clone());
                let t437_code = py_run_loop_body({ let v_accumulated = v_accumulated.clone(); let v_weight = v_weight.clone(); let v_total_weight = v_total_weight.clone(); let v_item = v_item.clone(); move || {
    cell_store(&v_accumulated, py_aug_assign("+", &cell_load(&v_accumulated, "accumulated"), &cell_load(&v_weight, "weight")));
    if py_truthy(&v_bool(py_compare_op(">=", &py_bin_op("*", &cell_load(&v_accumulated, "accumulated"), &v_int(2)), &cell_load(&v_total_weight, "total_weight")))) {
        signal_return(cell_load(&v_item, "item"));
    }
} });
                if t437_code == 1 { break; }
            }
            py_raise_obj(&py_call(&py_builtin("AssertionError"), &vec![v_str("到達しない")], &Vec::new()));
        }
        let t439_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_weighted_mean = v_weighted_mean.clone(); let v_target = v_target.clone(); let v_weights = v_weights.clone(); let v_total_weight = v_total_weight.clone(); let v_name = v_name.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); let v_weighted_variance = v_weighted_variance.clone(); move || {
    cell_store(&v_weighted_mean, py_bin_op("/", &py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "fsum"), &vec![{ let v_target = v_target.clone(); let v_weights = v_weights.clone(); {
    let v_item = cell(v_unbound());
    let v_weight = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("zip"), &vec![cell_load(&v_target, "target"), cell_load(&v_weights, "weights")], &py_kwargs(vec![(Some("strict"), v_bool(true))]))));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t441_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let v_weight = v_weight.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t441_pull = t441_pull.clone(); let v_target = v_target.clone(); let v_weights = v_weights.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t442_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t442_item) = t442_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t443_unpack = py_unpack(&t442_item, 2);
                cell_store(&v_item, t443_unpack[0].clone());
                cell_store(&v_weight, t443_unpack[1].clone());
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
} }], &Vec::new()), &cell_load(&v_total_weight, "total_weight")));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("weighted_mean")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![cell_load(&v_weighted_mean, "weighted_mean"), cell_load(&v_line, "line")], &Vec::new()));
    }
    cell_store(&v_weighted_variance, py_bin_op("/", &py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "fsum"), &vec![{ let v_target = v_target.clone(); let v_weights = v_weights.clone(); let v_weighted_mean = v_weighted_mean.clone(); {
    let v_item = cell(v_unbound());
    let v_weight = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("zip"), &vec![cell_load(&v_target, "target"), cell_load(&v_weights, "weights")], &py_kwargs(vec![(Some("strict"), v_bool(true))]))));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t444_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let v_weight = v_weight.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t444_pull = t444_pull.clone(); let v_target = v_target.clone(); let v_weights = v_weights.clone(); let v_weighted_mean = v_weighted_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t445_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t445_item) = t445_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                let t446_unpack = py_unpack(&t445_item, 2);
                cell_store(&v_item, t446_unpack[0].clone());
                cell_store(&v_weight, t446_unpack[1].clone());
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
} }], &Vec::new()), &cell_load(&v_total_weight, "total_weight")));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("weighted_variance")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![cell_load(&v_weighted_variance, "weighted_variance"), cell_load(&v_line, "line")], &Vec::new()));
    }
    signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "sqrt"), &vec![cell_load(&v_weighted_variance, "weighted_variance")], &Vec::new()), cell_load(&v_line, "line")], &Vec::new()));
} }));
        match t439_result {
            Ok(()) => {}
            Err(t440_exc) => {
                let t440_exc = match t440_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t447_matched = false;
                if !t447_matched && py_exc_matches(&t440_exc, &py_builtin("OverflowError")) {
                    t447_matched = true;
                    py_current_exc_push(t440_exc.clone());
                    let t448_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t448_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t447_matched {
                    py_raise_value(t440_exc);
                }
            }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("histogram_counts")))) {
        cell_store(&v_bins, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
        if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_load_global(&g_get("_evaluator_statistics._is_number"), "_is_number"), &vec![cell_load(&v_bins, "bins")], &Vec::new()))), { let v_bins = v_bins.clone(); move || py_or(&v_bool((!py_eq(&py_call(&py_builtin("int"), &vec![cell_load(&v_bins, "bins")], &Vec::new()), &cell_load(&v_bins, "bins")))), { let v_bins = v_bins.clone(); move || py_or(&v_bool(py_compare_op("<", &cell_load(&v_bins, "bins"), &v_int(1))), { let v_bins = v_bins.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_bins, "bins"), &v_int(10000))) }) }) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": histogram_counts の区間数は 1 から 10000 までの整数で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_counts, py_bin_op("*", &v_list(vec![v_int(0)]), &py_call(&py_builtin("int"), &vec![cell_load(&v_bins, "bins")], &Vec::new())));
        cell_store(&v_low, py_subscript(&cell_load(&v_ordered, "ordered"), &v_int(0)));
        cell_store(&v_width, py_bin_op("/", &py_bin_op("-", &py_subscript(&cell_load(&v_ordered, "ordered"), &py_unary("-", &v_int(1))), &cell_load(&v_low, "low")), &py_call(&py_builtin("int"), &vec![cell_load(&v_bins, "bins")], &Vec::new())));
        let t449_iter = py_iterate(&cell_load(&v_target, "target"));
        loop {
            let Some(t451_item) = py_iter_next(&t449_iter) else { break; };
            cell_store(&v_item, t451_item);
            let t452_code = py_run_loop_body({ let v_width = v_width.clone(); let v_counts = v_counts.clone(); let v_index = v_index.clone(); let v_item = v_item.clone(); let v_low = v_low.clone(); let v_bins = v_bins.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_width, "width"), &v_int(0)))) {
        let t453_obj = cell_load(&v_counts, "counts");
        let t454_idx = v_int(0);
        py_set_item(&t453_obj, &t454_idx, &py_aug_assign("+", &py_subscript(&t453_obj, &t454_idx), &v_int(1)));
    } else {
        cell_store(&v_index, py_call(&py_builtin("min"), &vec![py_call(&py_builtin("int"), &vec![py_bin_op("/", &py_bin_op("-", &cell_load(&v_item, "item"), &cell_load(&v_low, "low")), &cell_load(&v_width, "width"))], &Vec::new()), py_bin_op("-", &py_call(&py_builtin("int"), &vec![cell_load(&v_bins, "bins")], &Vec::new()), &v_int(1))], &Vec::new()));
        let t455_obj = cell_load(&v_counts, "counts");
        let t456_idx = cell_load(&v_index, "index");
        py_set_item(&t455_obj, &t456_idx, &py_aug_assign("+", &py_subscript(&t455_obj, &t456_idx), &v_int(1)));
    }
} });
            if t452_code == 1 { break; }
        }
        signal_return(cell_load(&v_counts, "counts"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("trimmed_mean")))) {
        cell_store(&v_percent, py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
        if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_load_global(&g_get("_evaluator_statistics._is_number"), "_is_number"), &vec![cell_load(&v_percent, "percent")], &Vec::new()))), { let v_percent = v_percent.clone(); move || py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_percent, "percent"), py_builtin("float")], &Vec::new()), { let v_percent = v_percent.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "isfinite"), &vec![cell_load(&v_percent, "percent")], &Vec::new()))) }) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": trimmed_mean の割合は有限の数値で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_percent, "percent"), &v_int(0))), { let v_percent = v_percent.clone(); move || v_bool(py_compare_op(">=", &cell_load(&v_percent, "percent"), &v_int(50))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": trimmed_mean の割合は 0 以上 50 未満で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_cut, py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "floor"), &vec![py_bin_op("/", &py_bin_op("*", &py_call(&py_builtin("len"), &vec![cell_load(&v_ordered, "ordered")], &Vec::new()), &cell_load(&v_percent, "percent")), &v_int(100))], &Vec::new()));
        cell_store(&v_kept, py_subscript(&cell_load(&v_ordered, "ordered"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_cut, "cut"), stop: py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_ordered, "ordered")], &Vec::new()), &cell_load(&v_cut, "cut")), step: v_none() }))));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![cell_load(&v_kept, "kept")], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_kept, "kept")], &Vec::new())), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("geometric_mean"), v_str("harmonic_mean")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&py_call(&py_builtin("any"), &vec![{ let v_target = v_target.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t457_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t457_pull = t457_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t458_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t458_item) = t458_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t458_item);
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
} }], &Vec::new())) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " できるのは正の数値だけのリストです"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("geometric_mean")))) {
            if py_truthy(&py_call(&py_builtin("all"), &vec![{ let v_target = v_target.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t459_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t459_pull = t459_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t460_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t460_item) = t460_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t460_item);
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
} }], &Vec::new())) {
                signal_return(py_call(&py_builtin("float"), &vec![py_subscript(&cell_load(&v_target, "target"), &v_int(0))], &Vec::new()));
            }
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "exp"), &vec![py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_target = v_target.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t461_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t461_pull = t461_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t462_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t462_item) = t462_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t462_item);
                return Some(py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "log"), &vec![cell_load(&v_item, "item")], &Vec::new()));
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
} }], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()))], &Vec::new()), cell_load(&v_line, "line")], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_bin_op("/", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_target = v_target.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t463_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t463_pull = t463_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t464_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t464_item) = t464_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t464_item);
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
} }], &Vec::new())), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("root_mean_square")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "sqrt"), &vec![py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_target = v_target.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t465_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t465_pull = t465_pull.clone(); let v_target = v_target.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t466_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t466_item) = t466_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t466_item);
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
} }], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()))], &Vec::new()), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("median_absolute_deviation")))) {
        cell_store(&v_center, py_call(&py_attr(&cell_load(&v_self, "self"), "_percentile_value"), &vec![cell_load(&v_ordered, "ordered"), v_int(50), cell_load(&v_line, "line")], &Vec::new()));
        cell_store(&v_deviations, py_call(&py_builtin("sorted"), &vec![{ let v_target = v_target.clone(); let v_center = v_center.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t467_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t467_pull = t467_pull.clone(); let v_target = v_target.clone(); let v_center = v_center.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t468_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t468_item) = t468_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t468_item);
                return Some(py_call(&py_builtin("abs"), &vec![py_bin_op("-", &cell_load(&v_item, "item"), &cell_load(&v_center, "center"))], &Vec::new()));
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
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_percentile_value"), &vec![cell_load(&v_deviations, "deviations"), v_int(50), cell_load(&v_line, "line")], &Vec::new()), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("mean_absolute_deviation"), v_str("coefficient_of_variation")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_mean, py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![cell_load(&v_target, "target")], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("mean_absolute_deviation")))) {
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_target = v_target.clone(); let v_mean = v_mean.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t469_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t469_pull = t469_pull.clone(); let v_target = v_target.clone(); let v_mean = v_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t470_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t470_item) = t470_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t470_item);
                return Some(py_call(&py_builtin("abs"), &vec![py_bin_op("-", &cell_load(&v_item, "item"), &cell_load(&v_mean, "mean"))], &Vec::new()));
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
} }], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())), cell_load(&v_line, "line")], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_mean, "mean"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 平均が 0 のリストのcoefficient_of_variation は求められません"]))], &Vec::new()));
        }
        cell_store(&v_deviation, py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "sqrt"), &vec![py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_target = v_target.clone(); let v_mean = v_mean.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t471_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t471_pull = t471_pull.clone(); let v_target = v_target.clone(); let v_mean = v_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t472_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t472_item) = t472_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t472_item);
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
} }], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()))], &Vec::new()));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_statistic"), &vec![py_bin_op("/", &cell_load(&v_deviation, "deviation"), &py_call(&py_builtin("abs"), &vec![cell_load(&v_mean, "mean")], &Vec::new())), cell_load(&v_line, "line")], &Vec::new()));
    }
    cell_store(&v_sample, py_call(&py_attr(&cell_load(&v_name, "name"), "startswith"), &vec![v_str("sample_")], &Vec::new()));
    if py_truthy(&py_and(&cell_load(&v_sample, "sample"), { let v_target = v_target.clone(); move || v_bool(py_compare_op("<", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &v_int(2))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " には 2 個以上の数値が必要です"]))], &Vec::new()));
    }
    let t474_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_mean = v_mean.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_squared = v_squared.clone(); let v_divisor = v_divisor.clone(); let v_sample = v_sample.clone(); let v_variance = v_variance.clone(); move || {
    cell_store(&v_mean, py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![cell_load(&v_target, "target")], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new())));
    cell_store(&v_squared, py_call(&py_attr(&cell_load(&v_self, "self"), "_sum_statistic"), &vec![{ let v_target = v_target.clone(); let v_mean = v_mean.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_target, "target")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t476_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t476_pull = t476_pull.clone(); let v_target = v_target.clone(); let v_mean = v_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t477_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t477_item) = t477_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t477_item);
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
    cell_store(&v_divisor, py_cond(py_truthy(&cell_load(&v_sample, "sample")), { let v_target = v_target.clone(); move || py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()), &v_int(1)) }, { let v_target = v_target.clone(); move || py_call(&py_builtin("len"), &vec![cell_load(&v_target, "target")], &Vec::new()) }));
    cell_store(&v_variance, py_bin_op("/", &cell_load(&v_squared, "squared"), &cell_load(&v_divisor, "divisor")));
} }));
    match t474_result {
        Ok(()) => {}
        Err(t475_exc) => {
            let t475_exc = match t475_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t478_matched = false;
            if !t478_matched && py_exc_matches(&t475_exc, &py_builtin("OverflowError")) {
                t478_matched = true;
                py_current_exc_push(t475_exc.clone());
                let t479_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                if let Err(payload) = t479_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t478_matched {
                py_raise_value(t475_exc);
            }
        }
    }
    if py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_variance, "variance"), py_builtin("float")], &Vec::new()), { let v_variance = v_variance.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "isfinite"), &vec![cell_load(&v_variance, "variance")], &Vec::new()))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_statistics.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
    }
    if py_truthy(&py_call(&py_attr(&cell_load(&v_name, "name"), "endswith"), &vec![v_str("variance")], &Vec::new())) {
        signal_return(cell_load(&v_variance, "variance"));
    }
    signal_return(py_call(&py_attr(&py_load_global(&g_get("_evaluator_statistics.math"), "math"), "sqrt"), &vec![cell_load(&v_variance, "variance")], &Vec::new()));
} })
}))], t1_class_vars.clone());
    g_set("_evaluator_statistics._StatisticsMixin", t480_class);
}
