// 📌 生成コード: src/asl/_evaluator_random_distribution.py から gen.py で変換（手編集しない）
#![allow(unused_variables, unused_mut, dead_code, clippy::type_complexity, clippy::never_loop, clippy::needless_return)]
use crate::*;

pub fn asl_init__evaluator_random_distribution() {
    g_set("_evaluator_random_distribution.math", py_module_of("math"));
    g_set("_evaluator_random_distribution.AslRuntimeError", py_load_global(&g_get("_evaluator_common.AslRuntimeError"), "AslRuntimeError"));
    g_set("_evaluator_random_distribution._is_number", py_load_global(&g_get("_evaluator_common._is_number"), "_is_number"));
    let t1_class_vars: std::rc::Rc<std::cell::RefCell<std::collections::HashMap<String, Value>>> = std::rc::Rc::new(std::cell::RefCell::new(std::collections::HashMap::new()));
    let t116_class = py_make_class("_RandomDistributionMixin", vec![], vec![("_random_distribution_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t2_bound = py_bind("_random_distribution_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t2_bound[0].clone());
let v_values = cell(t2_bound[1].clone());
let v_line = cell(t2_bound[2].clone());
let v_self = cell(self_value.clone());
let v__ = cell(v_unbound());
let v_accept = cell(v_unbound());
let v_adjusted = cell(v_unbound());
let v_alpha = cell(v_unbound());
let v_alphas = cell(v_unbound());
let v_amount_mean = cell(v_unbound());
let v_angle = cell(v_unbound());
let v_average = cell(v_unbound());
let v_base = cell(v_unbound());
let v_beta = cell(v_unbound());
let v_candidate = cell(v_unbound());
let v_cdf = cell(v_unbound());
let v_check = cell(v_unbound());
let v_checked = cell(v_unbound());
let v_checked_alphas = cell(v_unbound());
let v_checked_probabilities = cell(v_unbound());
let v_chi_squared = cell(v_unbound());
let v_chosen = cell(v_unbound());
let v_concentration = cell(v_unbound());
let v_cosine = cell(v_unbound());
let v_count = cell(v_unbound());
let v_counts = cell(v_unbound());
let v_degrees = cell(v_unbound());
let v_denominator = cell(v_unbound());
let v_deviation = cell(v_unbound());
let v_digit = cell(v_unbound());
let v_drawn = cell(v_unbound());
let v_draws = cell(v_unbound());
let v_exponent = cell(v_unbound());
let v_factor = cell(v_unbound());
let v_failures = cell(v_unbound());
let v_first = cell(v_unbound());
let v_first_chi = cell(v_unbound());
let v_first_degrees = cell(v_unbound());
let v_first_mean = cell(v_unbound());
let v_first_shape = cell(v_unbound());
let v_flat = cell(v_unbound());
let v_flat_area = cell(v_unbound());
let v_found = cell(v_unbound());
let v_fraction = cell(v_unbound());
let v_generations = cell(v_unbound());
let v_half = cell(v_unbound());
let v_height = cell(v_unbound());
let v_high = cell(v_unbound());
let v_high_cdf = cell(v_unbound());
let v_high_z = cell(v_unbound());
let v_index = cell(v_unbound());
let v_inner = cell(v_unbound());
let v_left_area = cell(v_unbound());
let v_left_mode = cell(v_unbound());
let v_limit = cell(v_unbound());
let v_location = cell(v_unbound());
let v_low = cell(v_unbound());
let v_low_cdf = cell(v_unbound());
let v_low_z = cell(v_unbound());
let v_lower = cell(v_unbound());
let v_magnitude = cell(v_unbound());
let v_maximum = cell(v_unbound());
let v_mean = cell(v_unbound());
let v_mean_angle = cell(v_unbound());
let v_middle = cell(v_unbound());
let v_mode = cell(v_unbound());
let v_offset = cell(v_unbound());
let v_point = cell(v_unbound());
let v_poisson_mean = cell(v_unbound());
let v_population = cell(v_unbound());
let v_position = cell(v_unbound());
let v_positions = cell(v_unbound());
let v_probabilities = cell(v_unbound());
let v_probability = cell(v_unbound());
let v_product = cell(v_unbound());
let v_radius = cell(v_unbound());
let v_rate = cell(v_unbound());
let v_ratio = cell(v_unbound());
let v_remaining = cell(v_unbound());
let v_remaining_successes = cell(v_unbound());
let v_result = cell(v_unbound());
let v_right_mode = cell(v_unbound());
let v_running = cell(v_unbound());
let v_scale = cell(v_unbound());
let v_second = cell(v_unbound());
let v_second_chi = cell(v_unbound());
let v_second_degrees = cell(v_unbound());
let v_second_mean = cell(v_unbound());
let v_second_shape = cell(v_unbound());
let v_shape = cell(v_unbound());
let v_sides = cell(v_unbound());
let v_sign = cell(v_unbound());
let v_size = cell(v_unbound());
let v_skew = cell(v_unbound());
let v_span = cell(v_unbound());
let v_split = cell(v_unbound());
let v_squared = cell(v_unbound());
let v_standard = cell(v_unbound());
let v_steps = cell(v_unbound());
let v_successes = cell(v_unbound());
let v_survival = cell(v_unbound());
let v_target = cell(v_unbound());
let v_term = cell(v_unbound());
let v_theta = cell(v_unbound());
let v_total = cell(v_unbound());
let v_total_drawn = cell(v_unbound());
let v_total_probability = cell(v_unbound());
let v_trials = cell(v_unbound());
let v_unit = cell(v_unbound());
let v_upper = cell(v_unbound());
let v_value = cell(v_unbound());
let v_walk = cell(v_unbound());
let v_width = cell(v_unbound());
let v_zero_probability = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_chance")))) {
    cell_store(&v_probability, py_call_method_no_kw(&cell_load(&v_self, "self"), "_probability", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    return v_bool(py_compare_op("<", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]), &cell_load(&v_probability, "probability")));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_normal")))) {
    cell_store(&v_mean, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("平均")]));
    cell_store(&v_deviation, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("標準偏差")]));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_deviation, "deviation"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_normal の標準偏差は0 以上で書いてください"]))]));
    }
    cell_store(&v_first, py_bin_op("-", &v_float(1.0), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[])));
    cell_store(&v_second, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]));
    cell_store(&v_standard, py_bin_op("*", &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "sqrt", &[py_bin_op("*", &py_unary("-", &v_float(2.0)), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log", &[cell_load(&v_first, "first")]))]), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "cos", &[py_bin_op("*", &py_bin_op("*", &v_float(2.0), &py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "pi")), &cell_load(&v_second, "second"))])));
    cell_store(&v_result, py_bin_op("+", &cell_load(&v_mean, "mean"), &py_bin_op("*", &cell_load(&v_deviation, "deviation"), &cell_load(&v_standard, "standard"))));
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_normal の結果が大きすぎます"]))]));
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_triangular")))) {
    cell_store(&v_low, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("下限")]));
    cell_store(&v_high, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("上限")]));
    cell_store(&v_mode, py_cond(py_truthy(&v_bool(py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_values, "values")]), &v_int(3)))), { let v_self = v_self.clone(); let v_values = v_values.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); move || py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("最頻値")]) }, { let v_low = v_low.clone(); let v_high = v_high.clone(); move || py_bin_op("/", &py_bin_op("+", &cell_load(&v_low, "low"), &cell_load(&v_high, "high")), &v_float(2.0)) }));
    if py_truthy(&py_or(&v_bool(py_compare_op(">", &cell_load(&v_low, "low"), &cell_load(&v_high, "high"))), { let v_mode = v_mode.clone(); let v_low = v_low.clone(); let v_high = v_high.clone(); move || py_or(&v_bool(py_compare_op("<", &cell_load(&v_mode, "mode"), &cell_load(&v_low, "low"))), { let v_mode = v_mode.clone(); let v_high = v_high.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_mode, "mode"), &cell_load(&v_high, "high"))) }) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_triangular は下限 <= 最頻値 <= 上限で書いてください"]))]));
    }
    cell_store(&v_width, py_bin_op("-", &cell_load(&v_high, "high"), &cell_load(&v_low, "low")));
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite", &[cell_load(&v_width, "width")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_triangular の範囲が大きすぎます"]))]));
    }
    cell_store(&v_unit, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_width, "width"), &v_int(0)))) {
        return cell_load(&v_low, "low");
    }
    cell_store(&v_split, py_bin_op("/", &py_bin_op("-", &cell_load(&v_mode, "mode"), &cell_load(&v_low, "low")), &cell_load(&v_width, "width")));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_unit, "unit"), &cell_load(&v_split, "split")))) {
        return py_bin_op("+", &cell_load(&v_low, "low"), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "sqrt", &[py_bin_op("*", &py_bin_op("*", &cell_load(&v_unit, "unit"), &cell_load(&v_width, "width")), &py_bin_op("-", &cell_load(&v_mode, "mode"), &cell_load(&v_low, "low")))]));
    }
    return py_bin_op("-", &cell_load(&v_high, "high"), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "sqrt", &[py_bin_op("*", &py_bin_op("*", &py_bin_op("-", &v_float(1.0), &cell_load(&v_unit, "unit")), &cell_load(&v_width, "width")), &py_bin_op("-", &cell_load(&v_high, "high"), &cell_load(&v_mode, "mode")))]));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_exponential")))) {
    cell_store(&v_mean, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("平均")]));
    if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_mean, "mean"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_exponential の平均は正の数値で書いてください"]))]));
    }
    cell_store(&v_result, py_bin_op("*", &py_unary("-", &cell_load(&v_mean, "mean")), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log", &[py_bin_op("-", &v_float(1.0), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]))])));
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_exponential の結果が大きすぎます"]))]));
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_poisson")))) {
    cell_store(&v_average, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("平均")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_average, "average"), &v_int(0))), { let v_average = v_average.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_average, "average"), &v_int(100))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_poisson の平均は 0 から 100 までで書いてください"]))]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_average, "average"), &v_int(0)))) {
        let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]);
        return v_int(0);
    }
    cell_store(&v_limit, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "exp", &[py_unary("-", &cell_load(&v_average, "average"))]));
    cell_store(&v_count, v_int(0));
    cell_store(&v_product, v_float(1.0));
    while py_truthy(&v_bool(true)) {
        cell_store(&v_product, py_aug_assign("*", &cell_load(&v_product, "product"), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[])));
        if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_product, "product"), &cell_load(&v_limit, "limit")))) {
            return cell_load(&v_count, "count");
        }
        cell_store(&v_count, py_aug_assign("+", &cell_load(&v_count, "count"), &v_int(1)));
    }
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_binomial")))) {
    cell_store(&v_trials, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("回数")]));
    cell_store(&v_probability, py_call_method_no_kw(&cell_load(&v_self, "self"), "_probability", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_trials, "trials"), &v_int(0))), { let v_trials = v_trials.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_trials, "trials"), &v_int(1000000))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_binomial の回数は 0 から 1000000 までで書いてください"]))]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_trials, "trials"), &v_int(0)))) {
        let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]);
        return v_int(0);
    }
    return py_call_no_kw(&py_builtin("sum"), &[{ let v_trials = v_trials.clone(); let v_self = v_self.clone(); let v_probability = v_probability.clone(); {
    let v__ = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_trials, "trials")])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t4_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v__ = v__.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t4_pull = t4_pull.clone(); let v_trials = v_trials.clone(); let v_self = v_self.clone(); let v_probability = v_probability.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t5_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t5_item) = t5_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v__, t5_item);
                if !(py_truthy(&v_bool(py_compare_op("<", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]), &cell_load(&v_probability, "probability"))))) { continue; }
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
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_geometric")))) {
    cell_store(&v_probability, py_call_method_no_kw(&cell_load(&v_self, "self"), "_probability", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_probability, "probability"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_geometric の確率は0 より大きく書いてください"]))]));
    }
    cell_store(&v_unit, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_probability, "probability"), &v_int(1)))) {
        return v_int(1);
    }
    return py_bin_op("+", &py_call_no_kw(&py_builtin("int"), &[py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "floor", &[py_bin_op("/", &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log", &[py_bin_op("-", &v_float(1.0), &cell_load(&v_unit, "unit"))]), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log", &[py_bin_op("-", &v_float(1.0), &cell_load(&v_probability, "probability"))]))])]), &v_int(1));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("roll_dice")))) {
    cell_store(&v_count, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("個数")]));
    cell_store(&v_sides, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("面数")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(0))), { let v_count = v_count.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_count, "count"), &v_int(10000))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": roll_dice の個数は 0 から 10000 までで書いてください"]))]));
    }
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_sides, "sides"), &v_int(1)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": roll_dice の面数は 1 以上で書いてください"]))]));
    }
    return { let v_count = v_count.clone(); let v_self = v_self.clone(); let v_sides = v_sides.clone(); {
    let v__ = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t6_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_count, "count")]));
    loop {
        let Some(t7_item) = py_iter_next(&t6_iter) else { break; };
        cell_store(&v__, t7_item);
        items.push(py_bin_op("+", &v_int(1), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_below", &[cell_load(&v_sides, "sides")])));
    }
    v_list(items)
} };
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_lottery")))) {
    cell_store(&v_count, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("個数")]));
    cell_store(&v_maximum, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("最大値")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_maximum, "maximum"), &v_int(1))), { let v_count = v_count.clone(); let v_maximum = v_maximum.clone(); move || py_or(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(0))), { let v_count = v_count.clone(); let v_maximum = v_maximum.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_count, "count"), &cell_load(&v_maximum, "maximum"))) }) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_lottery は最大値を 1 以上、個数を 0 から最大値までで書いてください"]))]));
    }
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_maximum, "maximum"), &v_int(1000000)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_lottery の最大値は 1000000 までで書いてください"]))]));
    }
    cell_store(&v_positions, py_call_no_kw(&py_builtin("list"), &[py_call_no_kw(&py_builtin("range"), &[v_int(1), py_bin_op("+", &cell_load(&v_maximum, "maximum"), &v_int(1))])]));
    let t8_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_count, "count")]));
    loop {
        let Some(t10_item) = py_iter_next(&t8_iter) else { break; };
        cell_store(&v_index, t10_item);
        cell_store(&v_chosen, py_bin_op("+", &cell_load(&v_index, "index"), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_below", &[py_bin_op("-", &cell_load(&v_maximum, "maximum"), &cell_load(&v_index, "index"))])));
        let t11_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_positions, "positions"), &cell_load(&v_chosen, "chosen")), py_subscript(&cell_load(&v_positions, "positions"), &cell_load(&v_index, "index"))]), 2);
        py_set_item(&cell_load(&v_positions, "positions"), &cell_load(&v_index, "index"), &t11_unpack[0].clone());
        py_set_item(&cell_load(&v_positions, "positions"), &cell_load(&v_chosen, "chosen"), &t11_unpack[1].clone());
    }
    return py_call_no_kw(&py_builtin("sorted"), &[py_subscript(&cell_load(&v_positions, "positions"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_count, "count"), step: v_none() })))]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_lognormal")))) {
    cell_store(&v_mean, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("平均")]));
    cell_store(&v_deviation, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("標準偏差")]));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_deviation, "deviation"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_lognormal の標準偏差は0 以上で書いてください"]))]));
    }
    cell_store(&v_result, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "exp", &[py_bin_op("+", &cell_load(&v_mean, "mean"), &py_bin_op("*", &cell_load(&v_deviation, "deviation"), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_standard_normal", &[])))]));
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_lognormal の結果が大きすぎます"]))]));
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_beta")))) {
    cell_store(&v_alpha, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("α")]));
    cell_store(&v_beta, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("β")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<=", &cell_load(&v_alpha, "alpha"), &v_int(0))), { let v_beta = v_beta.clone(); move || v_bool(py_compare_op("<=", &cell_load(&v_beta, "beta"), &v_int(0))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_beta の α と β は正の数値で書いてください"]))]));
    }
    cell_store(&v_first, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_gamma_shape", &[cell_load(&v_alpha, "alpha")]));
    cell_store(&v_second, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_gamma_shape", &[cell_load(&v_beta, "beta")]));
    cell_store(&v_total, py_bin_op("+", &cell_load(&v_first, "first"), &cell_load(&v_second, "second")));
    if py_truthy(&py_or(&v_bool(py_compare_op("<=", &cell_load(&v_total, "total"), &v_int(0))), { let v_total = v_total.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite", &[cell_load(&v_total, "total")]))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_beta の結果が大きすぎます"]))]));
    }
    return py_bin_op("/", &cell_load(&v_first, "first"), &cell_load(&v_total, "total"));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_gamma")))) {
    cell_store(&v_shape, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("形")]));
    cell_store(&v_scale, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("尺度")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<=", &cell_load(&v_shape, "shape"), &v_int(0))), { let v_scale = v_scale.clone(); move || v_bool(py_compare_op("<", &cell_load(&v_scale, "scale"), &v_int(0))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_gamma の形は正、尺度は 0 以上で書いてください"]))]));
    }
    cell_store(&v_result, py_bin_op("*", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_gamma_shape", &[cell_load(&v_shape, "shape")]), &cell_load(&v_scale, "scale")));
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_gamma の結果が大きすぎます"]))]));
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_weibull")))) {
    cell_store(&v_shape, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("形")]));
    cell_store(&v_scale, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("尺度")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<=", &cell_load(&v_shape, "shape"), &v_int(0))), { let v_scale = v_scale.clone(); move || v_bool(py_compare_op("<", &cell_load(&v_scale, "scale"), &v_int(0))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_weibull の形は正、尺度は 0 以上で書いてください"]))]));
    }
    cell_store(&v_result, py_bin_op("*", &cell_load(&v_scale, "scale"), &py_bin_op("**", &py_unary("-", &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log", &[py_bin_op("-", &v_float(1.0), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]))])), &py_bin_op("/", &v_float(1.0), &cell_load(&v_shape, "shape")))));
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_weibull の結果が大きすぎます"]))]));
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_cauchy")))) {
    cell_store(&v_location, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("位置")]));
    cell_store(&v_scale, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("尺度")]));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_scale, "scale"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_cauchy の尺度は 0 以上で書いてください"]))]));
    }
    cell_store(&v_result, py_bin_op("+", &cell_load(&v_location, "location"), &py_bin_op("*", &cell_load(&v_scale, "scale"), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "tan", &[py_bin_op("*", &py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "pi"), &py_bin_op("-", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]), &v_float(0.5)))]))));
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_cauchy の結果が大きすぎます"]))]));
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_laplace")))) {
    cell_store(&v_location, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("位置")]));
    cell_store(&v_scale, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("尺度")]));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_scale, "scale"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_laplace の尺度は 0 以上で書いてください"]))]));
    }
    cell_store(&v_unit, py_bin_op("-", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]), &v_float(0.5)));
    cell_store(&v_offset, py_cond(py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_unit, "unit"), &v_int(0)))), { let v_scale = v_scale.clone(); let v_unit = v_unit.clone(); move || py_bin_op("*", &cell_load(&v_scale, "scale"), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log1p", &[py_bin_op("*", &v_float(2.0), &cell_load(&v_unit, "unit"))])) }, { let v_scale = v_scale.clone(); let v_unit = v_unit.clone(); move || py_bin_op("*", &py_unary("-", &cell_load(&v_scale, "scale")), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log1p", &[py_bin_op("*", &py_unary("-", &v_float(2.0)), &cell_load(&v_unit, "unit"))])) }));
    cell_store(&v_result, py_bin_op("+", &cell_load(&v_location, "location"), &cell_load(&v_offset, "offset")));
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_laplace の結果が大きすぎます"]))]));
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_negative_binomial")))) {
    cell_store(&v_successes, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("成功回数")]));
    cell_store(&v_probability, py_call_method_no_kw(&cell_load(&v_self, "self"), "_probability", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_successes, "successes"), &v_int(0))), { let v_successes = v_successes.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_successes, "successes"), &v_int(1000000))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_negative_binomial の成功回数は 0 から 1000000 までで書いてください"]))]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_probability, "probability"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_negative_binomial の確率は 0 より大きく書いてください"]))]));
    }
    if py_truthy(&py_or(&v_bool(py_eq(&cell_load(&v_successes, "successes"), &v_int(0))), { let v_probability = v_probability.clone(); move || v_bool(py_eq(&cell_load(&v_probability, "probability"), &v_int(1))) })) {
        let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]);
        return v_int(0);
    }
    cell_store(&v_denominator, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log", &[py_bin_op("-", &v_float(1.0), &cell_load(&v_probability, "probability"))]));
    return py_call_no_kw(&py_builtin("sum"), &[{ let v_successes = v_successes.clone(); let v_self = v_self.clone(); let v_denominator = v_denominator.clone(); {
    let v__ = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_successes, "successes")])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t12_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v__ = v__.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t12_pull = t12_pull.clone(); let v_successes = v_successes.clone(); let v_self = v_self.clone(); let v_denominator = v_denominator.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t13_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t13_item) = t13_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v__, t13_item);
                return Some(py_call_no_kw(&py_builtin("int"), &[py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "floor", &[py_bin_op("/", &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log", &[py_bin_op("-", &v_float(1.0), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]))]), &cell_load(&v_denominator, "denominator"))])]));
            }
        }
        _ => None,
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
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_hypergeometric")))) {
    cell_store(&v_population, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("全体の個数")]));
    cell_store(&v_successes, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("当たりの個数")]));
    cell_store(&v_draws, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("引く個数")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_population, "population"), &v_int(0))), { let v_successes = v_successes.clone(); let v_draws = v_draws.clone(); let v_population = v_population.clone(); move || py_or(&v_bool(py_compare_op("<", &cell_load(&v_successes, "successes"), &v_int(0))), { let v_successes = v_successes.clone(); let v_population = v_population.clone(); let v_draws = v_draws.clone(); move || py_or(&v_bool(py_compare_op(">", &cell_load(&v_successes, "successes"), &cell_load(&v_population, "population"))), { let v_draws = v_draws.clone(); let v_population = v_population.clone(); move || py_or(&v_bool(py_compare_op("<", &cell_load(&v_draws, "draws"), &v_int(0))), { let v_draws = v_draws.clone(); let v_population = v_population.clone(); move || py_or(&v_bool(py_compare_op(">", &cell_load(&v_draws, "draws"), &cell_load(&v_population, "population"))), { let v_draws = v_draws.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_draws, "draws"), &v_int(1000000))) }) }) }) }) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_hypergeometric は全体の個数を 0 以上、当たりと引く個数を 0 から全体の個数まで（引く個数は 1000000 まで）で書いてください"]))]));
    }
    cell_store(&v_remaining, cell_load(&v_population, "population"));
    cell_store(&v_remaining_successes, cell_load(&v_successes, "successes"));
    cell_store(&v_found, v_int(0));
    let t14_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_draws, "draws")]));
    loop {
        let Some(t16_item) = py_iter_next(&t14_iter) else { break; };
        cell_store(&v__, t16_item);
        if py_truthy(&v_bool(py_compare_op("<", &py_bin_op("*", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]), &cell_load(&v_remaining, "remaining")), &cell_load(&v_remaining_successes, "remaining_successes")))) {
            cell_store(&v_found, py_aug_assign("+", &cell_load(&v_found, "found"), &v_int(1)));
            cell_store(&v_remaining_successes, py_aug_assign("-", &cell_load(&v_remaining_successes, "remaining_successes"), &v_int(1)));
        }
        cell_store(&v_remaining, py_aug_assign("-", &cell_load(&v_remaining, "remaining"), &v_int(1)));
    }
    return cell_load(&v_found, "found");
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("random_student_t"), v_str("random_chi_squared")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_degrees, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("自由度")]));
    if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_degrees, "degrees"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の自由度は正の数値で書いてください"]))]));
    }
    cell_store(&v_chi_squared, py_bin_op("*", &v_float(2.0), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_gamma_shape", &[py_bin_op("/", &cell_load(&v_degrees, "degrees"), &v_float(2.0))])));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_chi_squared")))) {
        cell_store(&v_result, cell_load(&v_chi_squared, "chi_squared"));
    } else {
        cell_store(&v_denominator, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "sqrt", &[py_bin_op("/", &cell_load(&v_chi_squared, "chi_squared"), &cell_load(&v_degrees, "degrees"))]));
        if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_denominator, "denominator"), &v_int(0)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
        }
        cell_store(&v_result, py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_standard_normal", &[]), &cell_load(&v_denominator, "denominator")));
    }
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_f_distribution")))) {
    cell_store(&v_first_degrees, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("1 つ目の自由度")]));
    cell_store(&v_second_degrees, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("2 つ目の自由度")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<=", &cell_load(&v_first_degrees, "first_degrees"), &v_int(0))), { let v_second_degrees = v_second_degrees.clone(); move || v_bool(py_compare_op("<=", &cell_load(&v_second_degrees, "second_degrees"), &v_int(0))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の自由度はどちらも正の数値で書いてください"]))]));
    }
    cell_store(&v_first_chi, py_bin_op("*", &v_float(2.0), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_gamma_shape", &[py_bin_op("/", &cell_load(&v_first_degrees, "first_degrees"), &v_float(2.0))])));
    cell_store(&v_second_chi, py_bin_op("*", &v_float(2.0), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_gamma_shape", &[py_bin_op("/", &cell_load(&v_second_degrees, "second_degrees"), &v_float(2.0))])));
    if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_second_chi, "second_chi"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
    }
    cell_store(&v_result, py_bin_op("/", &py_bin_op("/", &cell_load(&v_first_chi, "first_chi"), &cell_load(&v_first_degrees, "first_degrees")), &py_bin_op("/", &cell_load(&v_second_chi, "second_chi"), &cell_load(&v_second_degrees, "second_degrees"))));
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_pareto")))) {
    cell_store(&v_shape, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("形")]));
    cell_store(&v_scale, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("尺度")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<=", &cell_load(&v_shape, "shape"), &v_int(0))), { let v_scale = v_scale.clone(); move || v_bool(py_compare_op("<", &cell_load(&v_scale, "scale"), &v_int(0))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の形は正、尺度は 0 以上で書いてください"]))]));
    }
    cell_store(&v_result, py_bin_op("/", &cell_load(&v_scale, "scale"), &py_bin_op("**", &py_bin_op("-", &v_float(1.0), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[])), &py_bin_op("/", &v_float(1.0), &cell_load(&v_shape, "shape")))));
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_rayleigh")))) {
    cell_store(&v_scale, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("尺度")]));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_scale, "scale"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の尺度は 0 以上で書いてください"]))]));
    }
    cell_store(&v_result, py_bin_op("*", &cell_load(&v_scale, "scale"), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "sqrt", &[py_bin_op("*", &py_unary("-", &v_float(2.0)), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log", &[py_bin_op("-", &v_float(1.0), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]))]))])));
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("random_gumbel"), v_str("random_logistic")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_location, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("位置")]));
    cell_store(&v_scale, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("尺度")]));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_scale, "scale"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の尺度は 0 以上で書いてください"]))]));
    }
    cell_store(&v_unit, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]));
    while py_truthy(&v_bool(py_eq(&cell_load(&v_unit, "unit"), &v_int(0)))) {
        cell_store(&v_unit, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_gumbel")))) {
        cell_store(&v_result, py_bin_op("-", &cell_load(&v_location, "location"), &py_bin_op("*", &cell_load(&v_scale, "scale"), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log", &[py_unary("-", &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log", &[cell_load(&v_unit, "unit")]))]))));
    } else {
        cell_store(&v_result, py_bin_op("+", &cell_load(&v_location, "location"), &py_bin_op("*", &cell_load(&v_scale, "scale"), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log", &[py_bin_op("/", &cell_load(&v_unit, "unit"), &py_bin_op("-", &v_float(1.0), &cell_load(&v_unit, "unit")))]))));
    }
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_beta_prime")))) {
    cell_store(&v_alpha, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("α")]));
    cell_store(&v_beta, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("β")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<=", &cell_load(&v_alpha, "alpha"), &v_int(0))), { let v_beta = v_beta.clone(); move || v_bool(py_compare_op("<=", &cell_load(&v_beta, "beta"), &v_int(0))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の α と β は正の数値で書いてください"]))]));
    }
    cell_store(&v_first, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_gamma_shape", &[cell_load(&v_alpha, "alpha")]));
    cell_store(&v_second, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_gamma_shape", &[cell_load(&v_beta, "beta")]));
    if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_second, "second"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
    }
    cell_store(&v_result, py_bin_op("/", &cell_load(&v_first, "first"), &cell_load(&v_second, "second")));
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_burr")))) {
    cell_store(&v_shape, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("形")]));
    cell_store(&v_exponent, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("指数")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<=", &cell_load(&v_shape, "shape"), &v_int(0))), { let v_exponent = v_exponent.clone(); move || v_bool(py_compare_op("<=", &cell_load(&v_exponent, "exponent"), &v_int(0))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の形と指数は正の数値で書いてください"]))]));
    }
    cell_store(&v_result, py_bin_op("**", &py_bin_op("-", &py_bin_op("**", &py_bin_op("-", &v_float(1.0), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[])), &py_bin_op("/", &py_unary("-", &v_float(1.0)), &cell_load(&v_exponent, "exponent"))), &v_float(1.0)), &py_bin_op("/", &v_float(1.0), &cell_load(&v_shape, "shape"))));
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_frechet")))) {
    cell_store(&v_shape, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("形")]));
    cell_store(&v_scale, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("尺度")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<=", &cell_load(&v_shape, "shape"), &v_int(0))), { let v_scale = v_scale.clone(); move || v_bool(py_compare_op("<", &cell_load(&v_scale, "scale"), &v_int(0))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の形は正、尺度は 0 以上で書いてください"]))]));
    }
    cell_store(&v_unit, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]));
    while py_truthy(&v_bool(py_eq(&cell_load(&v_unit, "unit"), &v_int(0)))) {
        cell_store(&v_unit, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]));
    }
    cell_store(&v_result, py_bin_op("/", &cell_load(&v_scale, "scale"), &py_bin_op("**", &py_unary("-", &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log", &[cell_load(&v_unit, "unit")])), &py_bin_op("/", &v_float(1.0), &cell_load(&v_shape, "shape")))));
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_gompertz")))) {
    cell_store(&v_shape, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("形")]));
    cell_store(&v_scale, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("尺度")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<=", &cell_load(&v_shape, "shape"), &v_int(0))), { let v_scale = v_scale.clone(); move || v_bool(py_compare_op("<=", &cell_load(&v_scale, "scale"), &v_int(0))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の形と尺度は正の数値で書いてください"]))]));
    }
    cell_store(&v_result, py_bin_op("/", &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log1p", &[py_bin_op("*", &py_bin_op("/", &py_unary("-", &cell_load(&v_shape, "shape")), &cell_load(&v_scale, "scale")), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log", &[py_bin_op("-", &v_float(1.0), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]))]))]), &cell_load(&v_shape, "shape")));
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_power")))) {
    cell_store(&v_shape, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("形")]));
    if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_shape, "shape"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の形は正の数値で書いてください"]))]));
    }
    return py_bin_op("**", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]), &py_bin_op("/", &v_float(1.0), &cell_load(&v_shape, "shape")));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_von_mises")))) {
    cell_store(&v_mean_angle, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("平均の角度")]));
    cell_store(&v_concentration, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("集中度")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_concentration, "concentration"), &v_int(0))), { let v_concentration = v_concentration.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_concentration, "concentration"), &v_int(1000000))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の集中度は 0 から 1000000 までで書いてください"]))]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_concentration, "concentration"), &v_int(0)))) {
        cell_store(&v_angle, py_bin_op("+", &cell_load(&v_mean_angle, "mean_angle"), &py_bin_op("*", &py_bin_op("-", &py_bin_op("*", &v_float(2.0), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[])), &v_float(1.0)), &py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "pi"))));
    } else {
        cell_store(&v_adjusted, py_bin_op("+", &v_float(1.0), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "sqrt", &[py_bin_op("+", &v_float(1.0), &py_bin_op("*", &v_float(4.0), &py_bin_op("**", &cell_load(&v_concentration, "concentration"), &v_int(2))))])));
        cell_store(&v_ratio, py_bin_op("/", &py_bin_op("-", &cell_load(&v_adjusted, "adjusted"), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "sqrt", &[py_bin_op("*", &v_float(2.0), &cell_load(&v_adjusted, "adjusted"))])), &py_bin_op("*", &v_float(2.0), &cell_load(&v_concentration, "concentration"))));
        cell_store(&v_radius, py_bin_op("/", &py_bin_op("+", &v_float(1.0), &py_bin_op("**", &cell_load(&v_ratio, "ratio"), &v_int(2))), &py_bin_op("*", &v_float(2.0), &cell_load(&v_ratio, "ratio"))));
        while py_truthy(&v_bool(true)) {
            cell_store(&v_cosine, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "cos", &[py_bin_op("*", &py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "pi"), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]))]));
            cell_store(&v_fraction, py_bin_op("/", &py_bin_op("+", &v_float(1.0), &py_bin_op("*", &cell_load(&v_radius, "radius"), &cell_load(&v_cosine, "cosine"))), &py_bin_op("+", &cell_load(&v_radius, "radius"), &cell_load(&v_cosine, "cosine"))));
            cell_store(&v_check, py_bin_op("*", &cell_load(&v_concentration, "concentration"), &py_bin_op("-", &cell_load(&v_radius, "radius"), &cell_load(&v_fraction, "fraction"))));
            cell_store(&v_unit, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]));
            if py_truthy(&py_or(&v_bool(py_compare_op(">", &py_bin_op("*", &cell_load(&v_check, "check"), &py_bin_op("-", &v_float(2.0), &cell_load(&v_check, "check"))), &cell_load(&v_unit, "unit"))), { let v_unit = v_unit.clone(); let v_check = v_check.clone(); move || py_and(&v_bool(py_compare_op(">", &cell_load(&v_unit, "unit"), &v_int(0))), { let v_check = v_check.clone(); let v_unit = v_unit.clone(); move || v_bool(py_compare_op(">=", &py_bin_op("-", &py_bin_op("+", &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log", &[py_bin_op("/", &cell_load(&v_check, "check"), &cell_load(&v_unit, "unit"))]), &v_float(1.0)), &cell_load(&v_check, "check")), &v_int(0))) }) })) {
                break;
            }
        }
        cell_store(&v_sign, py_cond(py_truthy(&v_bool(py_compare_op("<", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]), &v_float(0.5)))), move || py_unary("-", &v_float(1.0)), move || v_float(1.0)));
        cell_store(&v_angle, py_bin_op("+", &cell_load(&v_mean_angle, "mean_angle"), &py_bin_op("*", &cell_load(&v_sign, "sign"), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "acos", &[py_call_no_kw(&py_builtin("max"), &[py_unary("-", &v_float(1.0)), py_call_no_kw(&py_builtin("min"), &[v_float(1.0), cell_load(&v_fraction, "fraction")])])]))));
    }
    cell_store(&v_result, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "atan2", &[py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "sin", &[cell_load(&v_angle, "angle")]), py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "cos", &[cell_load(&v_angle, "angle")])]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_result, "result"), &py_unary("-", &py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "pi"))))) {
        cell_store(&v_result, py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "pi"));
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_inverse_gaussian")))) {
    cell_store(&v_mean, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("平均")]));
    cell_store(&v_shape, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("形")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<=", &cell_load(&v_mean, "mean"), &v_int(0))), { let v_shape = v_shape.clone(); move || v_bool(py_compare_op("<=", &cell_load(&v_shape, "shape"), &v_int(0))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の平均と形は正の数値で書いてください"]))]));
    }
    cell_store(&v_standard, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_standard_normal", &[]));
    cell_store(&v_squared, py_bin_op("**", &cell_load(&v_standard, "standard"), &v_int(2)));
    cell_store(&v_candidate, py_bin_op("-", &py_bin_op("+", &cell_load(&v_mean, "mean"), &py_bin_op("/", &py_bin_op("*", &py_bin_op("**", &cell_load(&v_mean, "mean"), &v_int(2)), &cell_load(&v_squared, "squared")), &py_bin_op("*", &v_float(2.0), &cell_load(&v_shape, "shape")))), &py_bin_op("*", &py_bin_op("/", &cell_load(&v_mean, "mean"), &py_bin_op("*", &v_float(2.0), &cell_load(&v_shape, "shape"))), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "sqrt", &[py_bin_op("+", &py_bin_op("*", &py_bin_op("*", &py_bin_op("*", &v_float(4.0), &cell_load(&v_mean, "mean")), &cell_load(&v_shape, "shape")), &cell_load(&v_squared, "squared")), &py_bin_op("*", &py_bin_op("**", &cell_load(&v_mean, "mean"), &v_int(2)), &py_bin_op("**", &cell_load(&v_squared, "squared"), &v_int(2))))]))));
    if py_truthy(&py_or(&v_bool(py_compare_op("<=", &cell_load(&v_candidate, "candidate"), &v_int(0))), { let v_candidate = v_candidate.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite", &[cell_load(&v_candidate, "candidate")]))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
    }
    if py_truthy(&v_bool(py_compare_op("<=", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]), &py_bin_op("/", &cell_load(&v_mean, "mean"), &py_bin_op("+", &cell_load(&v_mean, "mean"), &cell_load(&v_candidate, "candidate")))))) {
        return cell_load(&v_candidate, "candidate");
    }
    cell_store(&v_result, py_bin_op("/", &py_bin_op("**", &cell_load(&v_mean, "mean"), &v_int(2)), &cell_load(&v_candidate, "candidate")));
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_bernoulli")))) {
    cell_store(&v_probability, py_call_method_no_kw(&cell_load(&v_self, "self"), "_probability", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    return py_cond(py_truthy(&v_bool(py_compare_op("<", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]), &cell_load(&v_probability, "probability")))), move || v_int(1), move || v_int(0));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_rademacher")))) {
    return py_cond(py_truthy(&v_bool(py_compare_op("<", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]), &v_float(0.5)))), move || py_unary("-", &v_int(1)), move || v_int(1));
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("random_half_normal"), v_str("random_half_cauchy"), v_str("random_maxwell")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_scale, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("尺度")]));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_scale, "scale"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の尺度は 0 以上で書いてください"]))]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_half_normal")))) {
        cell_store(&v_result, py_bin_op("*", &cell_load(&v_scale, "scale"), &py_call_no_kw(&py_builtin("abs"), &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_standard_normal", &[])])));
    } else {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_half_cauchy")))) {
            cell_store(&v_result, py_bin_op("*", &cell_load(&v_scale, "scale"), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "tan", &[py_bin_op("*", &py_bin_op("/", &py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "pi"), &v_float(2.0)), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]))])));
        } else {
            cell_store(&v_result, py_bin_op("*", &cell_load(&v_scale, "scale"), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "sqrt", &[py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "fsum", &[{ let v_self = v_self.clone(); {
    let v__ = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(3)])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t20_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v__ = v__.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t20_pull = t20_pull.clone(); let v_self = v_self.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t21_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t21_item) = t21_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v__, t21_item);
                return Some(py_bin_op("**", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_standard_normal", &[]), &v_int(2)));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }])])));
        }
    }
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_nakagami")))) {
    cell_store(&v_shape, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("形")]));
    cell_store(&v_scale, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("尺度")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<=", &cell_load(&v_shape, "shape"), &v_int(0))), { let v_scale = v_scale.clone(); move || v_bool(py_compare_op("<", &cell_load(&v_scale, "scale"), &v_int(0))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の形は正、尺度は 0 以上で書いてください"]))]));
    }
    cell_store(&v_result, py_bin_op("*", &cell_load(&v_scale, "scale"), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "sqrt", &[py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_gamma_shape", &[cell_load(&v_shape, "shape")]), &cell_load(&v_shape, "shape"))])));
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_rice")))) {
    cell_store(&v_offset, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("ずれ")]));
    cell_store(&v_scale, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("尺度")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_offset, "offset"), &v_int(0))), { let v_scale = v_scale.clone(); move || v_bool(py_compare_op("<", &cell_load(&v_scale, "scale"), &v_int(0))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のずれと尺度は 0 以上で書いてください"]))]));
    }
    cell_store(&v_first, py_bin_op("+", &cell_load(&v_offset, "offset"), &py_bin_op("*", &cell_load(&v_scale, "scale"), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_standard_normal", &[]))));
    cell_store(&v_second, py_bin_op("*", &cell_load(&v_scale, "scale"), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_standard_normal", &[])));
    cell_store(&v_result, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "hypot", &[cell_load(&v_first, "first"), cell_load(&v_second, "second")]));
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_levy")))) {
    cell_store(&v_location, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("位置")]));
    cell_store(&v_scale, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("尺度")]));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_scale, "scale"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の尺度は 0 以上で書いてください"]))]));
    }
    cell_store(&v_standard, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_standard_normal", &[]));
    while py_truthy(&v_bool(py_eq(&cell_load(&v_standard, "standard"), &v_int(0)))) {
        cell_store(&v_standard, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_standard_normal", &[]));
    }
    cell_store(&v_result, py_bin_op("+", &cell_load(&v_location, "location"), &py_bin_op("/", &cell_load(&v_scale, "scale"), &py_bin_op("**", &cell_load(&v_standard, "standard"), &v_int(2)))));
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_log_series")))) {
    cell_store(&v_probability, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("確率")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_probability, "probability"), &v_int(0))), { let v_probability = v_probability.clone(); move || v_bool(py_compare_op(">=", &cell_load(&v_probability, "probability"), &v_int(1))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の確率は 0 以上 1 未満で書いてください"]))]));
    }
    cell_store(&v_unit, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_probability, "probability"), &v_int(0)))) {
        return v_int(1);
    }
    cell_store(&v_factor, py_bin_op("/", &py_unary("-", &v_float(1.0)), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log1p", &[py_unary("-", &cell_load(&v_probability, "probability"))])));
    cell_store(&v_term, py_bin_op("*", &cell_load(&v_factor, "factor"), &cell_load(&v_probability, "probability")));
    cell_store(&v_total, cell_load(&v_term, "term"));
    cell_store(&v_value, v_int(1));
    while py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_unit, "unit"), &cell_load(&v_total, "total")))) {
        cell_store(&v_value, py_aug_assign("+", &cell_load(&v_value, "value"), &v_int(1)));
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_value, "value"), &v_int(10000000)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
        }
        cell_store(&v_term, py_aug_assign("*", &cell_load(&v_term, "term"), &py_bin_op("/", &py_bin_op("*", &cell_load(&v_probability, "probability"), &py_bin_op("-", &cell_load(&v_value, "value"), &v_int(1))), &cell_load(&v_value, "value"))));
        cell_store(&v_total, py_aug_assign("+", &cell_load(&v_total, "total"), &cell_load(&v_term, "term")));
    }
    return cell_load(&v_value, "value");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_zipf")))) {
    cell_store(&v_exponent, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("指数")]));
    if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_exponent, "exponent"), &v_int(1)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の指数は 1 より大きい数値で書いてください"]))]));
    }
    while py_truthy(&v_bool(true)) {
        cell_store(&v_candidate, py_bin_op("**", &py_bin_op("-", &v_float(1.0), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[])), &py_bin_op("/", &py_unary("-", &v_float(1.0)), &py_bin_op("-", &cell_load(&v_exponent, "exponent"), &v_float(1.0)))));
        if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite", &[cell_load(&v_candidate, "candidate")]))), { let v_candidate = v_candidate.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_candidate, "candidate"), &v_int(1000000000000000))) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
        }
        cell_store(&v_value, py_call_no_kw(&py_builtin("int"), &[cell_load(&v_candidate, "candidate")]));
        cell_store(&v_accept, py_bin_op("/", &py_bin_op("-", &v_float(1.0), &py_bin_op("**", &v_float(2.0), &py_bin_op("-", &v_float(1.0), &cell_load(&v_exponent, "exponent")))), &py_bin_op("*", &cell_load(&v_value, "value"), &py_bin_op("-", &v_float(1.0), &py_bin_op("**", &py_bin_op("/", &cell_load(&v_value, "value"), &py_bin_op("+", &cell_load(&v_value, "value"), &v_float(1.0))), &py_bin_op("-", &cell_load(&v_exponent, "exponent"), &v_float(1.0)))))));
        if py_truthy(&v_bool(py_compare_op("<", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]), &cell_load(&v_accept, "accept")))) {
            return cell_load(&v_value, "value");
        }
    }
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_kumaraswamy")))) {
    cell_store(&v_alpha, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("α")]));
    cell_store(&v_beta, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("β")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<=", &cell_load(&v_alpha, "alpha"), &v_int(0))), { let v_beta = v_beta.clone(); move || v_bool(py_compare_op("<=", &cell_load(&v_beta, "beta"), &v_int(0))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の α と β は正の数値で書いてください"]))]));
    }
    return py_bin_op("**", &py_bin_op("-", &v_float(1.0), &py_bin_op("**", &py_bin_op("-", &v_float(1.0), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[])), &py_bin_op("/", &v_float(1.0), &cell_load(&v_beta, "beta")))), &py_bin_op("/", &v_float(1.0), &cell_load(&v_alpha, "alpha")));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_arcsine")))) {
    cell_store(&v_low, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("下限")]));
    cell_store(&v_high, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("上限")]));
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_low, "low"), &cell_load(&v_high, "high")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の下限は上限以下で書いてください"]))]));
    }
    cell_store(&v_width, py_bin_op("-", &cell_load(&v_high, "high"), &cell_load(&v_low, "low")));
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite", &[cell_load(&v_width, "width")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の範囲が大きすぎます"]))]));
    }
    cell_store(&v_unit, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_width, "width"), &v_int(0)))) {
        return cell_load(&v_low, "low");
    }
    return py_bin_op("+", &cell_load(&v_low, "low"), &py_bin_op("*", &cell_load(&v_width, "width"), &py_bin_op("**", &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "sin", &[py_bin_op("*", &py_bin_op("/", &py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "pi"), &v_float(2.0)), &cell_load(&v_unit, "unit"))]), &v_int(2))));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_wigner_semicircle")))) {
    cell_store(&v_radius, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("半径")]));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_radius, "radius"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の半径は 0 以上で書いてください"]))]));
    }
    while py_truthy(&v_bool(true)) {
        cell_store(&v_position, py_bin_op("-", &py_bin_op("*", &v_float(2.0), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[])), &v_float(1.0)));
        cell_store(&v_height, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]));
        if py_truthy(&v_bool(py_compare_op("<=", &py_bin_op("**", &cell_load(&v_height, "height"), &v_int(2)), &py_bin_op("-", &v_float(1.0), &py_bin_op("**", &cell_load(&v_position, "position"), &v_int(2)))))) {
            return py_bin_op("*", &cell_load(&v_radius, "radius"), &cell_load(&v_position, "position"));
        }
    }
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_yule_simon")))) {
    cell_store(&v_shape, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("形")]));
    if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_shape, "shape"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の形は正の数値で書いてください"]))]));
    }
    cell_store(&v_unit, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]));
    cell_store(&v_term, py_bin_op("/", &cell_load(&v_shape, "shape"), &py_bin_op("+", &cell_load(&v_shape, "shape"), &v_float(1.0))));
    cell_store(&v_total, cell_load(&v_term, "term"));
    cell_store(&v_value, v_int(1));
    while py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_unit, "unit"), &cell_load(&v_total, "total")))) {
        cell_store(&v_value, py_aug_assign("+", &cell_load(&v_value, "value"), &v_int(1)));
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_value, "value"), &v_int(10000000)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
        }
        cell_store(&v_term, py_aug_assign("*", &cell_load(&v_term, "term"), &py_bin_op("/", &py_bin_op("-", &cell_load(&v_value, "value"), &v_int(1)), &py_bin_op("+", &cell_load(&v_value, "value"), &cell_load(&v_shape, "shape")))));
        cell_store(&v_total, py_aug_assign("+", &cell_load(&v_total, "total"), &cell_load(&v_term, "term")));
    }
    return cell_load(&v_value, "value");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_borel")))) {
    cell_store(&v_mean, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("平均")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_mean, "mean"), &v_int(0))), { let v_mean = v_mean.clone(); move || v_bool(py_compare_op(">=", &cell_load(&v_mean, "mean"), &v_int(1))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の平均は 0 以上 1 未満で書いてください"]))]));
    }
    cell_store(&v_unit, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_mean, "mean"), &v_int(0)))) {
        return v_int(1);
    }
    cell_store(&v_term, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "exp", &[py_unary("-", &cell_load(&v_mean, "mean"))]));
    cell_store(&v_total, cell_load(&v_term, "term"));
    cell_store(&v_value, v_int(1));
    while py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_unit, "unit"), &cell_load(&v_total, "total")))) {
        cell_store(&v_value, py_aug_assign("+", &cell_load(&v_value, "value"), &v_int(1)));
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_value, "value"), &v_int(10000000)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
        }
        cell_store(&v_term, py_aug_assign("*", &cell_load(&v_term, "term"), &py_cond(py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_value, "value"), &v_int(2)))), { let v_mean = v_mean.clone(); let v_value = v_value.clone(); move || py_bin_op("*", &py_bin_op("*", &cell_load(&v_mean, "mean"), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "exp", &[py_unary("-", &cell_load(&v_mean, "mean"))])), &py_bin_op("**", &py_bin_op("+", &v_float(1.0), &py_bin_op("/", &v_float(1.0), &py_bin_op("-", &cell_load(&v_value, "value"), &v_int(1)))), &py_bin_op("-", &cell_load(&v_value, "value"), &v_int(2)))) }, { let v_mean = v_mean.clone(); move || py_bin_op("*", &cell_load(&v_mean, "mean"), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "exp", &[py_unary("-", &cell_load(&v_mean, "mean"))])) })));
        cell_store(&v_total, py_aug_assign("+", &cell_load(&v_total, "total"), &cell_load(&v_term, "term")));
    }
    return cell_load(&v_value, "value");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_beta_binomial")))) {
    cell_store(&v_trials, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("回数")]));
    cell_store(&v_alpha, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("α")]));
    cell_store(&v_beta, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("β")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_trials, "trials"), &v_int(0))), { let v_trials = v_trials.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_trials, "trials"), &v_int(1000000))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の回数は 0 から 1000000 までで書いてください"]))]));
    }
    if py_truthy(&py_or(&v_bool(py_compare_op("<=", &cell_load(&v_alpha, "alpha"), &v_int(0))), { let v_beta = v_beta.clone(); move || v_bool(py_compare_op("<=", &cell_load(&v_beta, "beta"), &v_int(0))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の α と β は正の数値で書いてください"]))]));
    }
    cell_store(&v_first, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_gamma_shape", &[cell_load(&v_alpha, "alpha")]));
    cell_store(&v_second, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_gamma_shape", &[cell_load(&v_beta, "beta")]));
    if py_truthy(&v_bool(py_compare_op("<=", &py_bin_op("+", &cell_load(&v_first, "first"), &cell_load(&v_second, "second")), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
    }
    cell_store(&v_probability, py_bin_op("/", &cell_load(&v_first, "first"), &py_bin_op("+", &cell_load(&v_first, "first"), &cell_load(&v_second, "second"))));
    return py_call_no_kw(&py_builtin("sum"), &[{ let v_trials = v_trials.clone(); let v_self = v_self.clone(); let v_probability = v_probability.clone(); {
    let v__ = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_trials, "trials")])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t28_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v__ = v__.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t28_pull = t28_pull.clone(); let v_trials = v_trials.clone(); let v_self = v_self.clone(); let v_probability = v_probability.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t29_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t29_item) = t29_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v__, t29_item);
                if !(py_truthy(&v_bool(py_compare_op("<", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]), &cell_load(&v_probability, "probability"))))) { continue; }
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
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_zero_inflated_poisson")))) {
    cell_store(&v_probability, py_call_method_no_kw(&cell_load(&v_self, "self"), "_probability", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    cell_store(&v_average, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("平均")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_average, "average"), &v_int(0))), { let v_average = v_average.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_average, "average"), &v_int(100))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の平均は 0 から 100 までで書いてください"]))]));
    }
    if py_truthy(&v_bool(py_compare_op("<", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]), &cell_load(&v_probability, "probability")))) {
        return v_int(0);
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_average, "average"), &v_int(0)))) {
        let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]);
        return v_int(0);
    }
    cell_store(&v_limit, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "exp", &[py_unary("-", &cell_load(&v_average, "average"))]));
    cell_store(&v_count, v_int(0));
    cell_store(&v_product, v_float(1.0));
    while py_truthy(&v_bool(true)) {
        cell_store(&v_product, py_aug_assign("*", &cell_load(&v_product, "product"), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[])));
        if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_product, "product"), &cell_load(&v_limit, "limit")))) {
            return cell_load(&v_count, "count");
        }
        cell_store(&v_count, py_aug_assign("+", &cell_load(&v_count, "count"), &v_int(1)));
    }
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_truncated_normal")))) {
    cell_store(&v_mean, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("平均")]));
    cell_store(&v_deviation, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("標準偏差")]));
    cell_store(&v_low, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("下限")]));
    cell_store(&v_high, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(3)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("上限")]));
    if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_deviation, "deviation"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の標準偏差は正の数値で書いてください"]))]));
    }
    if py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_low, "low"), &cell_load(&v_high, "high")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の下限は上限より小さい数値で書いてください"]))]));
    }
    cell_store(&v_unit, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]));
    cell_store(&v_low_z, py_bin_op("/", &py_bin_op("-", &cell_load(&v_low, "low"), &cell_load(&v_mean, "mean")), &cell_load(&v_deviation, "deviation")));
    cell_store(&v_high_z, py_bin_op("/", &py_bin_op("-", &cell_load(&v_high, "high"), &cell_load(&v_mean, "mean")), &cell_load(&v_deviation, "deviation")));
    if py_truthy(&v_bool(!py_truthy(&py_and(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite", &[cell_load(&v_low_z, "low_z")]), { let v_high_z = v_high_z.clone(); move || py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite", &[cell_load(&v_high_z, "high_z")]) })))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の範囲が大きすぎます"]))]));
    }
    cell_store(&v_low_cdf, py_bin_op("*", &v_float(0.5), &py_bin_op("+", &v_float(1.0), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "erf", &[py_bin_op("/", &cell_load(&v_low_z, "low_z"), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "sqrt", &[v_float(2.0)]))]))));
    cell_store(&v_high_cdf, py_bin_op("*", &v_float(0.5), &py_bin_op("+", &v_float(1.0), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "erf", &[py_bin_op("/", &cell_load(&v_high_z, "high_z"), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "sqrt", &[v_float(2.0)]))]))));
    if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_high_cdf, "high_cdf"), &cell_load(&v_low_cdf, "low_cdf")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の範囲が平均から遠すぎます"]))]));
    }
    cell_store(&v_target, py_bin_op("+", &cell_load(&v_low_cdf, "low_cdf"), &py_bin_op("*", &cell_load(&v_unit, "unit"), &py_bin_op("-", &cell_load(&v_high_cdf, "high_cdf"), &cell_load(&v_low_cdf, "low_cdf")))));
    cell_store(&v_lower, cell_load(&v_low_z, "low_z"));
    cell_store(&v_upper, cell_load(&v_high_z, "high_z"));
    let t31_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(100)]));
    loop {
        let Some(t33_item) = py_iter_next(&t31_iter) else { break; };
        cell_store(&v__, t33_item);
        cell_store(&v_middle, py_bin_op("/", &py_bin_op("+", &cell_load(&v_lower, "lower"), &cell_load(&v_upper, "upper")), &v_float(2.0)));
        cell_store(&v_cdf, py_bin_op("*", &v_float(0.5), &py_bin_op("+", &v_float(1.0), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "erf", &[py_bin_op("/", &cell_load(&v_middle, "middle"), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "sqrt", &[v_float(2.0)]))]))));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_cdf, "cdf"), &cell_load(&v_target, "target")))) {
            cell_store(&v_lower, cell_load(&v_middle, "middle"));
        } else {
            cell_store(&v_upper, cell_load(&v_middle, "middle"));
        }
    }
    cell_store(&v_result, py_bin_op("+", &cell_load(&v_mean, "mean"), &py_bin_op("/", &py_bin_op("*", &cell_load(&v_deviation, "deviation"), &py_bin_op("+", &cell_load(&v_lower, "lower"), &cell_load(&v_upper, "upper"))), &v_float(2.0))));
    return py_call_no_kw(&py_builtin("max"), &[cell_load(&v_low, "low"), py_call_no_kw(&py_builtin("min"), &[cell_load(&v_high, "high"), cell_load(&v_result, "result")])]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_erlang")))) {
    cell_store(&v_shape, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("形")]));
    cell_store(&v_scale, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("尺度")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_shape, "shape"), &v_int(1))), { let v_shape = v_shape.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_shape, "shape"), &v_int(10000))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の形は 1 から 10000 までの整数で書いてください"]))]));
    }
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_scale, "scale"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の尺度は 0 以上で書いてください"]))]));
    }
    cell_store(&v_result, py_bin_op("*", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_gamma_shape", &[py_call_no_kw(&py_builtin("float"), &[cell_load(&v_shape, "shape")])]), &cell_load(&v_scale, "scale")));
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_inverse_gamma")))) {
    cell_store(&v_shape, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("形")]));
    cell_store(&v_scale, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("尺度")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<=", &cell_load(&v_shape, "shape"), &v_int(0))), { let v_scale = v_scale.clone(); move || v_bool(py_compare_op("<", &cell_load(&v_scale, "scale"), &v_int(0))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の形は正、尺度は 0 以上で書いてください"]))]));
    }
    cell_store(&v_drawn, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_gamma_shape", &[cell_load(&v_shape, "shape")]));
    if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_drawn, "drawn"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
    }
    cell_store(&v_result, py_bin_op("/", &cell_load(&v_scale, "scale"), &cell_load(&v_drawn, "drawn")));
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_lomax")))) {
    cell_store(&v_shape, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("形")]));
    cell_store(&v_scale, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("尺度")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<=", &cell_load(&v_shape, "shape"), &v_int(0))), { let v_scale = v_scale.clone(); move || v_bool(py_compare_op("<", &cell_load(&v_scale, "scale"), &v_int(0))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の形は正、尺度は 0 以上で書いてください"]))]));
    }
    cell_store(&v_result, py_bin_op("*", &cell_load(&v_scale, "scale"), &py_bin_op("-", &py_bin_op("**", &py_bin_op("-", &v_float(1.0), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[])), &py_bin_op("/", &py_unary("-", &v_float(1.0)), &cell_load(&v_shape, "shape"))), &v_float(1.0))));
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_hypsecant")))) {
    cell_store(&v_location, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("位置")]));
    cell_store(&v_scale, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("尺度")]));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_scale, "scale"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の尺度は 0 以上で書いてください"]))]));
    }
    cell_store(&v_unit, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]));
    while py_truthy(&v_bool(py_eq(&cell_load(&v_unit, "unit"), &v_int(0)))) {
        cell_store(&v_unit, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]));
    }
    cell_store(&v_result, py_bin_op("+", &cell_load(&v_location, "location"), &py_bin_op("*", &py_bin_op("*", &cell_load(&v_scale, "scale"), &py_bin_op("/", &v_float(2.0), &py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "pi"))), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log", &[py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "tan", &[py_bin_op("*", &py_bin_op("/", &py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "pi"), &v_float(2.0)), &cell_load(&v_unit, "unit"))])]))));
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_half_logistic")))) {
    cell_store(&v_scale, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("尺度")]));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_scale, "scale"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の尺度は 0 以上で書いてください"]))]));
    }
    cell_store(&v_unit, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]));
    cell_store(&v_result, py_bin_op("*", &cell_load(&v_scale, "scale"), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log", &[py_bin_op("/", &py_bin_op("+", &v_float(1.0), &cell_load(&v_unit, "unit")), &py_bin_op("-", &v_float(1.0), &cell_load(&v_unit, "unit")))])));
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_reciprocal")))) {
    cell_store(&v_low, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("下限")]));
    cell_store(&v_high, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("上限")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<=", &cell_load(&v_low, "low"), &v_int(0))), { let v_low = v_low.clone(); let v_high = v_high.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_low, "low"), &cell_load(&v_high, "high"))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " は 0 より大きい下限から 上限までで書いてください"]))]));
    }
    cell_store(&v_unit, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_low, "low"), &cell_load(&v_high, "high")))) {
        return cell_load(&v_low, "low");
    }
    cell_store(&v_result, py_bin_op("*", &cell_load(&v_low, "low"), &py_bin_op("**", &py_bin_op("/", &cell_load(&v_high, "high"), &cell_load(&v_low, "low")), &cell_load(&v_unit, "unit"))));
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
    }
    return py_call_no_kw(&py_builtin("min"), &[cell_load(&v_high, "high"), py_call_no_kw(&py_builtin("max"), &[cell_load(&v_low, "low"), cell_load(&v_result, "result")])]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_skellam")))) {
    cell_store(&v_first_mean, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("1 つ目の平均")]));
    cell_store(&v_second_mean, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("2 つ目の平均")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_first_mean, "first_mean"), &v_int(0))), { let v_first_mean = v_first_mean.clone(); let v_second_mean = v_second_mean.clone(); move || py_or(&v_bool(py_compare_op(">", &cell_load(&v_first_mean, "first_mean"), &v_int(100))), { let v_second_mean = v_second_mean.clone(); move || py_or(&v_bool(py_compare_op("<", &cell_load(&v_second_mean, "second_mean"), &v_int(0))), { let v_second_mean = v_second_mean.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_second_mean, "second_mean"), &v_int(100))) }) }) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の平均はどちらも 0 から 100 までで書いてください"]))]));
    }
    return py_bin_op("-", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_poisson_count", &[cell_load(&v_first_mean, "first_mean")]), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_poisson_count", &[cell_load(&v_second_mean, "second_mean")]));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_sibuya")))) {
    cell_store(&v_theta, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("θ")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<=", &cell_load(&v_theta, "theta"), &v_int(0))), { let v_theta = v_theta.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_theta, "theta"), &v_int(1))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の θ は 0 より大きく 1 以下で書いてください"]))]));
    }
    cell_store(&v_unit, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]));
    cell_store(&v_term, cell_load(&v_theta, "theta"));
    cell_store(&v_total, cell_load(&v_term, "term"));
    cell_store(&v_value, v_int(1));
    while py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_unit, "unit"), &cell_load(&v_total, "total")))) {
        cell_store(&v_value, py_aug_assign("+", &cell_load(&v_value, "value"), &v_int(1)));
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_value, "value"), &v_int(10000000)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
        }
        cell_store(&v_term, py_aug_assign("*", &cell_load(&v_term, "term"), &py_bin_op("/", &py_bin_op("-", &py_bin_op("-", &cell_load(&v_value, "value"), &v_int(1)), &cell_load(&v_theta, "theta")), &cell_load(&v_value, "value"))));
        cell_store(&v_total, py_aug_assign("+", &cell_load(&v_total, "total"), &cell_load(&v_term, "term")));
    }
    return cell_load(&v_value, "value");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_chi")))) {
    cell_store(&v_degrees, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("自由度")]));
    if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_degrees, "degrees"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の自由度は正の数値で書いてください"]))]));
    }
    cell_store(&v_result, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "sqrt", &[py_bin_op("*", &v_float(2.0), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_gamma_shape", &[py_bin_op("/", &cell_load(&v_degrees, "degrees"), &v_float(2.0))]))]));
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_log_logistic")))) {
    cell_store(&v_shape, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("形")]));
    cell_store(&v_scale, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("尺度")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<=", &cell_load(&v_shape, "shape"), &v_int(0))), { let v_scale = v_scale.clone(); move || v_bool(py_compare_op("<", &cell_load(&v_scale, "scale"), &v_int(0))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の形は正、尺度は 0 以上で書いてください"]))]));
    }
    cell_store(&v_unit, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]));
    while py_truthy(&v_bool(py_eq(&cell_load(&v_unit, "unit"), &v_int(0)))) {
        cell_store(&v_unit, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]));
    }
    cell_store(&v_result, py_bin_op("*", &cell_load(&v_scale, "scale"), &py_bin_op("**", &py_bin_op("/", &cell_load(&v_unit, "unit"), &py_bin_op("-", &v_float(1.0), &cell_load(&v_unit, "unit"))), &py_bin_op("/", &v_float(1.0), &cell_load(&v_shape, "shape")))));
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_birnbaum_saunders")))) {
    cell_store(&v_shape, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("形")]));
    cell_store(&v_scale, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("尺度")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<=", &cell_load(&v_shape, "shape"), &v_int(0))), { let v_scale = v_scale.clone(); move || v_bool(py_compare_op("<", &cell_load(&v_scale, "scale"), &v_int(0))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の形は正、尺度は 0 以上で書いてください"]))]));
    }
    cell_store(&v_half, py_bin_op("/", &py_bin_op("*", &cell_load(&v_shape, "shape"), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_standard_normal", &[])), &v_float(2.0)));
    cell_store(&v_result, py_bin_op("*", &cell_load(&v_scale, "scale"), &py_bin_op("**", &py_bin_op("+", &cell_load(&v_half, "half"), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "sqrt", &[py_bin_op("+", &py_bin_op("**", &cell_load(&v_half, "half"), &v_int(2)), &v_float(1.0))])), &v_int(2))));
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_raised_cosine")))) {
    cell_store(&v_location, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("位置")]));
    cell_store(&v_scale, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("尺度")]));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_scale, "scale"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の尺度は 0 以上で書いてください"]))]));
    }
    cell_store(&v_unit, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_scale, "scale"), &v_int(0)))) {
        return cell_load(&v_location, "location");
    }
    cell_store(&v_lower, py_unary("-", &v_float(1.0)));
    cell_store(&v_upper, v_float(1.0));
    let t37_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(100)]));
    loop {
        let Some(t39_item) = py_iter_next(&t37_iter) else { break; };
        cell_store(&v__, t39_item);
        cell_store(&v_middle, py_bin_op("/", &py_bin_op("+", &cell_load(&v_lower, "lower"), &cell_load(&v_upper, "upper")), &v_float(2.0)));
        cell_store(&v_cdf, py_bin_op("*", &v_float(0.5), &py_bin_op("+", &py_bin_op("+", &v_float(1.0), &cell_load(&v_middle, "middle")), &py_bin_op("/", &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "sin", &[py_bin_op("*", &py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "pi"), &cell_load(&v_middle, "middle"))]), &py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "pi")))));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_cdf, "cdf"), &cell_load(&v_unit, "unit")))) {
            cell_store(&v_lower, cell_load(&v_middle, "middle"));
        } else {
            cell_store(&v_upper, cell_load(&v_middle, "middle"));
        }
    }
    cell_store(&v_result, py_bin_op("+", &cell_load(&v_location, "location"), &py_bin_op("/", &py_bin_op("*", &cell_load(&v_scale, "scale"), &py_bin_op("+", &cell_load(&v_lower, "lower"), &cell_load(&v_upper, "upper"))), &v_float(2.0))));
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
    }
    return py_call_no_kw(&py_builtin("max"), &[py_bin_op("-", &cell_load(&v_location, "location"), &cell_load(&v_scale, "scale")), py_call_no_kw(&py_builtin("min"), &[py_bin_op("+", &cell_load(&v_location, "location"), &cell_load(&v_scale, "scale")), cell_load(&v_result, "result")])]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_continuous_bernoulli")))) {
    cell_store(&v_probability, py_call_method_no_kw(&cell_load(&v_self, "self"), "_probability", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    cell_store(&v_unit, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_probability, "probability"), &v_int(0)))) {
        return v_float(0.0);
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_probability, "probability"), &v_int(1)))) {
        return v_float(1.0);
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_probability, "probability"), &v_float(0.5)))) {
        return cell_load(&v_unit, "unit");
    }
    cell_store(&v_result, py_bin_op("/", &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log", &[py_bin_op("+", &v_float(1.0), &py_bin_op("/", &py_bin_op("*", &cell_load(&v_unit, "unit"), &py_bin_op("-", &py_bin_op("*", &v_float(2.0), &cell_load(&v_probability, "probability")), &v_float(1.0))), &py_bin_op("-", &v_float(1.0), &cell_load(&v_probability, "probability"))))]), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log", &[py_bin_op("/", &cell_load(&v_probability, "probability"), &py_bin_op("-", &v_float(1.0), &cell_load(&v_probability, "probability")))])));
    return py_call_no_kw(&py_builtin("max"), &[v_float(0.0), py_call_no_kw(&py_builtin("min"), &[v_float(1.0), cell_load(&v_result, "result")])]);
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("random_irwin_hall"), v_str("random_bates")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_count, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("個数")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(1))), { let v_count = v_count.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_count, "count"), &v_int(10000))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の個数は 1 から 10000 までの整数で書いてください"]))]));
    }
    cell_store(&v_total, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "fsum", &[{ let v_count = v_count.clone(); let v_self = v_self.clone(); {
    let v__ = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_count, "count")])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t40_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v__ = v__.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t40_pull = t40_pull.clone(); let v_count = v_count.clone(); let v_self = v_self.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t41_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t41_item) = t41_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v__, t41_item);
                return Some(py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]));
            }
        }
        _ => None,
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
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_bates")))) {
        return py_bin_op("/", &cell_load(&v_total, "total"), &cell_load(&v_count, "count"));
    }
    return cell_load(&v_total, "total");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_poisson_binomial")))) {
    cell_store(&v_probabilities, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_list", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_probabilities, "probabilities")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の確率は空でないリストで書いてください"]))]));
    }
    if py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_probabilities, "probabilities")]), &v_int(1000000)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の確率は 1000000 個までで書いてください"]))]));
    }
    cell_store(&v_checked, { let v_probabilities = v_probabilities.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); {
    let v_probability = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t42_iter = py_iterate(&cell_load(&v_probabilities, "probabilities"));
    loop {
        let Some(t43_item) = py_iter_next(&t42_iter) else { break; };
        cell_store(&v_probability, t43_item);
        items.push(py_call_method_no_kw(&cell_load(&v_self, "self"), "_probability", &[cell_load(&v_probability, "probability"), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    }
    v_list(items)
} });
    return py_call_no_kw(&py_builtin("sum"), &[{ let v_checked = v_checked.clone(); let v_self = v_self.clone(); {
    let v_probability = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_checked, "checked")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t44_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_probability = v_probability.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t44_pull = t44_pull.clone(); let v_checked = v_checked.clone(); let v_self = v_self.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t45_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t45_item) = t45_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_probability, t45_item);
                if !(py_truthy(&v_bool(py_compare_op("<", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]), &cell_load(&v_probability, "probability"))))) { continue; }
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
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_exponential_power")))) {
    cell_store(&v_shape, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("形")]));
    cell_store(&v_scale, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("尺度")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<=", &cell_load(&v_shape, "shape"), &v_int(0))), { let v_scale = v_scale.clone(); move || v_bool(py_compare_op("<", &cell_load(&v_scale, "scale"), &v_int(0))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の形は正、尺度は 0 以上で書いてください"]))]));
    }
    cell_store(&v_magnitude, py_bin_op("*", &cell_load(&v_scale, "scale"), &py_bin_op("**", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_gamma_shape", &[py_bin_op("/", &v_float(1.0), &cell_load(&v_shape, "shape"))]), &py_bin_op("/", &v_float(1.0), &cell_load(&v_shape, "shape")))));
    if py_truthy(&v_bool(py_compare_op("<", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]), &v_float(0.5)))) {
        cell_store(&v_magnitude, py_unary("-", &cell_load(&v_magnitude, "magnitude")));
    }
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite", &[cell_load(&v_magnitude, "magnitude")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
    }
    return cell_load(&v_magnitude, "magnitude");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_moyal")))) {
    cell_store(&v_location, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("位置")]));
    cell_store(&v_scale, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("尺度")]));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_scale, "scale"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の尺度は 0 以上で書いてください"]))]));
    }
    cell_store(&v_unit, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]));
    while py_truthy(&v_bool(py_eq(&cell_load(&v_unit, "unit"), &v_int(0)))) {
        cell_store(&v_unit, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]));
    }
    cell_store(&v_result, py_bin_op("-", &cell_load(&v_location, "location"), &py_bin_op("*", &cell_load(&v_scale, "scale"), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log", &[py_bin_op("*", &py_unary("-", &v_float(2.0)), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log", &[cell_load(&v_unit, "unit")]))]))));
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_asymmetric_laplace")))) {
    cell_store(&v_location, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("位置")]));
    cell_store(&v_scale, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("尺度")]));
    cell_store(&v_skew, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("偏り")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_scale, "scale"), &v_int(0))), { let v_skew = v_skew.clone(); move || v_bool(py_compare_op("<=", &cell_load(&v_skew, "skew"), &v_int(0))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の尺度は 0 以上、偏りは正の数値で書いてください"]))]));
    }
    cell_store(&v_first, py_unary("-", &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log", &[py_bin_op("-", &v_float(1.0), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]))])));
    cell_store(&v_second, py_unary("-", &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log", &[py_bin_op("-", &v_float(1.0), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]))])));
    cell_store(&v_result, py_bin_op("+", &cell_load(&v_location, "location"), &py_bin_op("*", &cell_load(&v_scale, "scale"), &py_bin_op("-", &py_bin_op("/", &cell_load(&v_first, "first"), &cell_load(&v_skew, "skew")), &py_bin_op("*", &cell_load(&v_skew, "skew"), &cell_load(&v_second, "second"))))));
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_hermite")))) {
    cell_store(&v_first_mean, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("1 つ目の平均")]));
    cell_store(&v_second_mean, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("2 つ目の平均")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_first_mean, "first_mean"), &v_int(0))), { let v_first_mean = v_first_mean.clone(); let v_second_mean = v_second_mean.clone(); move || py_or(&v_bool(py_compare_op(">", &cell_load(&v_first_mean, "first_mean"), &v_int(100))), { let v_second_mean = v_second_mean.clone(); move || py_or(&v_bool(py_compare_op("<", &cell_load(&v_second_mean, "second_mean"), &v_int(0))), { let v_second_mean = v_second_mean.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_second_mean, "second_mean"), &v_int(100))) }) }) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の平均はどちらも 0 から 100 までで書いてください"]))]));
    }
    return py_bin_op("+", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_poisson_count", &[cell_load(&v_first_mean, "first_mean")]), &py_bin_op("*", &v_int(2), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_poisson_count", &[cell_load(&v_second_mean, "second_mean")])));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_polya_aeppli")))) {
    cell_store(&v_average, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("平均")]));
    cell_store(&v_probability, py_call_method_no_kw(&cell_load(&v_self, "self"), "_probability", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_average, "average"), &v_int(0))), { let v_average = v_average.clone(); let v_probability = v_probability.clone(); move || py_or(&v_bool(py_compare_op(">", &cell_load(&v_average, "average"), &v_int(100))), { let v_probability = v_probability.clone(); move || v_bool(py_eq(&cell_load(&v_probability, "probability"), &v_int(0))) }) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の平均は 0 から 100 まで、確率は 0 より大きく 1 以下で書いてください"]))]));
    }
    cell_store(&v_total, v_int(0));
    let t47_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_poisson_count", &[cell_load(&v_average, "average")])]));
    loop {
        let Some(t49_item) = py_iter_next(&t47_iter) else { break; };
        cell_store(&v__, t49_item);
        cell_store(&v_size, v_int(1));
        while py_truthy(&v_bool(py_compare_op(">=", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]), &cell_load(&v_probability, "probability")))) {
            cell_store(&v_size, py_aug_assign("+", &cell_load(&v_size, "size"), &v_int(1)));
            if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_size, "size"), &v_int(10000000)))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
            }
        }
        cell_store(&v_total, py_aug_assign("+", &cell_load(&v_total, "total"), &cell_load(&v_size, "size")));
    }
    return cell_load(&v_total, "total");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_neyman_type_a")))) {
    cell_store(&v_average, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("平均")]));
    cell_store(&v_inner, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("内側の平均")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_average, "average"), &v_int(0))), { let v_average = v_average.clone(); let v_inner = v_inner.clone(); move || py_or(&v_bool(py_compare_op(">", &cell_load(&v_average, "average"), &v_int(100))), { let v_inner = v_inner.clone(); move || py_or(&v_bool(py_compare_op("<", &cell_load(&v_inner, "inner"), &v_int(0))), { let v_inner = v_inner.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_inner, "inner"), &v_int(100))) }) }) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の平均と内側の平均はどちらも 0 から 100 までで書いてください"]))]));
    }
    return py_call_no_kw(&py_builtin("sum"), &[{ let v_self = v_self.clone(); let v_average = v_average.clone(); let v_inner = v_inner.clone(); {
    let v__ = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_no_kw(&py_builtin("range"), &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_poisson_count", &[cell_load(&v_average, "average")])])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t51_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v__ = v__.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t51_pull = t51_pull.clone(); let v_self = v_self.clone(); let v_average = v_average.clone(); let v_inner = v_inner.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t52_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t52_item) = t52_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v__, t52_item);
                return Some(py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_poisson_count", &[cell_load(&v_inner, "inner")]));
            }
        }
        _ => None,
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
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_discrete_uniform")))) {
    cell_store(&v_low, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("下限")]));
    cell_store(&v_high, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("上限")]));
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_low, "low"), &cell_load(&v_high, "high")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の下限は上限以下で書いてください"]))]));
    }
    if py_truthy(&v_bool(py_compare_op(">=", &py_bin_op("-", &cell_load(&v_high, "high"), &cell_load(&v_low, "low")), &py_bin_op("<<", &v_int(1), &v_int(64))))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の範囲が大きすぎます"]))]));
    }
    return py_bin_op("+", &cell_load(&v_low, "low"), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_below", &[py_bin_op("+", &py_bin_op("-", &cell_load(&v_high, "high"), &cell_load(&v_low, "low")), &v_int(1))]));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_truncated_exponential")))) {
    cell_store(&v_rate, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("率")]));
    cell_store(&v_low, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("下限")]));
    cell_store(&v_high, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("上限")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_rate, "rate"), &v_int(0))), { let v_low = v_low.clone(); let v_high = v_high.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_low, "low"), &cell_load(&v_high, "high"))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の率は 0 以上、下限は上限以下で書いてください"]))]));
    }
    cell_store(&v_unit, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]));
    cell_store(&v_width, py_bin_op("-", &cell_load(&v_high, "high"), &cell_load(&v_low, "low")));
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite", &[cell_load(&v_width, "width")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の範囲が大きすぎます"]))]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_width, "width"), &v_int(0)))) {
        return cell_load(&v_low, "low");
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_rate, "rate"), &v_int(0)))) {
        cell_store(&v_result, py_bin_op("+", &cell_load(&v_low, "low"), &py_bin_op("*", &cell_load(&v_width, "width"), &cell_load(&v_unit, "unit"))));
    } else {
        cell_store(&v_span, py_unary("-", &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "expm1", &[py_bin_op("*", &py_unary("-", &cell_load(&v_rate, "rate")), &cell_load(&v_width, "width"))])));
        cell_store(&v_result, py_bin_op("-", &cell_load(&v_low, "low"), &py_bin_op("/", &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log1p", &[py_bin_op("*", &py_unary("-", &cell_load(&v_unit, "unit")), &cell_load(&v_span, "span"))]), &cell_load(&v_rate, "rate"))));
    }
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
    }
    return py_call_no_kw(&py_builtin("max"), &[cell_load(&v_low, "low"), py_call_no_kw(&py_builtin("min"), &[cell_load(&v_high, "high"), cell_load(&v_result, "result")])]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_lindley")))) {
    cell_store(&v_rate, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("率")]));
    if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_rate, "rate"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の率は正の数値で書いてください"]))]));
    }
    if py_truthy(&v_bool(py_compare_op("<", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]), &py_bin_op("/", &cell_load(&v_rate, "rate"), &py_bin_op("+", &v_float(1.0), &cell_load(&v_rate, "rate")))))) {
        cell_store(&v_result, py_bin_op("/", &py_unary("-", &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log", &[py_bin_op("-", &v_float(1.0), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]))])), &cell_load(&v_rate, "rate")));
    } else {
        cell_store(&v_result, py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_gamma_shape", &[v_float(2.0)]), &cell_load(&v_rate, "rate")));
    }
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_pert")))) {
    cell_store(&v_low, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("下限")]));
    cell_store(&v_mode, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("最頻値")]));
    cell_store(&v_high, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("上限")]));
    if py_truthy(&py_or(&v_bool(py_compare_op(">", &cell_load(&v_low, "low"), &cell_load(&v_mode, "mode"))), { let v_mode = v_mode.clone(); let v_high = v_high.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_mode, "mode"), &cell_load(&v_high, "high"))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " は下限 <= 最頻値 <= 上限で書いてください"]))]));
    }
    cell_store(&v_width, py_bin_op("-", &cell_load(&v_high, "high"), &cell_load(&v_low, "low")));
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite", &[cell_load(&v_width, "width")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の範囲が大きすぎます"]))]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_width, "width"), &v_int(0)))) {
        let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]);
        return cell_load(&v_low, "low");
    }
    cell_store(&v_first_shape, py_bin_op("+", &v_float(1.0), &py_bin_op("/", &py_bin_op("*", &v_float(4.0), &py_bin_op("-", &cell_load(&v_mode, "mode"), &cell_load(&v_low, "low"))), &cell_load(&v_width, "width"))));
    cell_store(&v_second_shape, py_bin_op("+", &v_float(1.0), &py_bin_op("/", &py_bin_op("*", &v_float(4.0), &py_bin_op("-", &cell_load(&v_high, "high"), &cell_load(&v_mode, "mode"))), &cell_load(&v_width, "width"))));
    cell_store(&v_first, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_gamma_shape", &[cell_load(&v_first_shape, "first_shape")]));
    cell_store(&v_second, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_gamma_shape", &[cell_load(&v_second_shape, "second_shape")]));
    cell_store(&v_total, py_bin_op("+", &cell_load(&v_first, "first"), &cell_load(&v_second, "second")));
    if py_truthy(&py_or(&v_bool(py_compare_op("<=", &cell_load(&v_total, "total"), &v_int(0))), { let v_total = v_total.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite", &[cell_load(&v_total, "total")]))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
    }
    cell_store(&v_result, py_bin_op("+", &cell_load(&v_low, "low"), &py_bin_op("/", &py_bin_op("*", &cell_load(&v_width, "width"), &cell_load(&v_first, "first")), &cell_load(&v_total, "total"))));
    return py_call_no_kw(&py_builtin("max"), &[cell_load(&v_low, "low"), py_call_no_kw(&py_builtin("min"), &[cell_load(&v_high, "high"), cell_load(&v_result, "result")])]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_trapezoidal")))) {
    cell_store(&v_low, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("下限")]));
    cell_store(&v_left_mode, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("左の最頻値")]));
    cell_store(&v_right_mode, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("右の最頻値")]));
    cell_store(&v_high, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(3)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("上限")]));
    if py_truthy(&py_or(&v_bool(py_compare_op(">", &cell_load(&v_low, "low"), &cell_load(&v_left_mode, "left_mode"))), { let v_left_mode = v_left_mode.clone(); let v_right_mode = v_right_mode.clone(); let v_high = v_high.clone(); move || py_or(&v_bool(py_compare_op(">", &cell_load(&v_left_mode, "left_mode"), &cell_load(&v_right_mode, "right_mode"))), { let v_right_mode = v_right_mode.clone(); let v_high = v_high.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_right_mode, "right_mode"), &cell_load(&v_high, "high"))) }) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " は下限 <= 左の最頻値 <= 右の最頻値 <= 上限で書いてください"]))]));
    }
    cell_store(&v_width, py_bin_op("-", &cell_load(&v_high, "high"), &cell_load(&v_low, "low")));
    cell_store(&v_flat, py_bin_op("-", &cell_load(&v_right_mode, "right_mode"), &cell_load(&v_left_mode, "left_mode")));
    if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite", &[cell_load(&v_width, "width")]))), { let v_flat = v_flat.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite", &[cell_load(&v_flat, "flat")]))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の範囲が大きすぎます"]))]));
    }
    cell_store(&v_unit, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_width, "width"), &v_int(0)))) {
        return cell_load(&v_low, "low");
    }
    cell_store(&v_height, py_bin_op("/", &v_float(2.0), &py_bin_op("+", &cell_load(&v_width, "width"), &cell_load(&v_flat, "flat"))));
    cell_store(&v_left_area, py_bin_op("/", &py_bin_op("*", &py_bin_op("-", &cell_load(&v_left_mode, "left_mode"), &cell_load(&v_low, "low")), &cell_load(&v_height, "height")), &v_float(2.0)));
    cell_store(&v_flat_area, py_bin_op("*", &cell_load(&v_flat, "flat"), &cell_load(&v_height, "height")));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_unit, "unit"), &cell_load(&v_left_area, "left_area")))) {
        cell_store(&v_result, py_bin_op("+", &cell_load(&v_low, "low"), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "sqrt", &[py_bin_op("/", &py_bin_op("*", &py_bin_op("*", &v_float(2.0), &cell_load(&v_unit, "unit")), &py_bin_op("-", &cell_load(&v_left_mode, "left_mode"), &cell_load(&v_low, "low"))), &cell_load(&v_height, "height"))])));
    } else {
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_unit, "unit"), &py_bin_op("+", &cell_load(&v_left_area, "left_area"), &cell_load(&v_flat_area, "flat_area"))))) {
            cell_store(&v_result, py_bin_op("+", &cell_load(&v_left_mode, "left_mode"), &py_bin_op("/", &py_bin_op("-", &cell_load(&v_unit, "unit"), &cell_load(&v_left_area, "left_area")), &cell_load(&v_height, "height"))));
        } else {
            cell_store(&v_result, py_bin_op("-", &cell_load(&v_high, "high"), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "sqrt", &[py_bin_op("/", &py_bin_op("*", &py_bin_op("*", &v_float(2.0), &py_bin_op("-", &v_float(1.0), &cell_load(&v_unit, "unit"))), &py_bin_op("-", &cell_load(&v_high, "high"), &cell_load(&v_right_mode, "right_mode"))), &cell_load(&v_height, "height"))])));
        }
    }
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
    }
    return py_call_no_kw(&py_builtin("max"), &[cell_load(&v_low, "low"), py_call_no_kw(&py_builtin("min"), &[cell_load(&v_high, "high"), cell_load(&v_result, "result")])]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_benford")))) {
    cell_store(&v_unit, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]));
    cell_store(&v_running, v_float(0.0));
    let t53_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(1), v_int(10)]));
    loop {
        let Some(t55_item) = py_iter_next(&t53_iter) else { break; };
        cell_store(&v_digit, t55_item);
        cell_store(&v_running, py_aug_assign("+", &cell_load(&v_running, "running"), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log10", &[py_bin_op("+", &v_float(1.0), &py_bin_op("/", &v_float(1.0), &cell_load(&v_digit, "digit")))])));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_unit, "unit"), &cell_load(&v_running, "running")))) {
            return cell_load(&v_digit, "digit");
        }
    }
    return v_int(9);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_discrete_weibull")))) {
    cell_store(&v_survival, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("残る割合")]));
    cell_store(&v_shape, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("形")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_survival, "survival"), &v_int(0))), { let v_survival = v_survival.clone(); let v_shape = v_shape.clone(); move || py_or(&v_bool(py_compare_op(">=", &cell_load(&v_survival, "survival"), &v_int(1))), { let v_shape = v_shape.clone(); move || v_bool(py_compare_op("<=", &cell_load(&v_shape, "shape"), &v_int(0))) }) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の残る割合は 0 以上 1 未満、形は正の数値で書いてください"]))]));
    }
    cell_store(&v_unit, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_survival, "survival"), &v_int(0)))) {
        return v_int(0);
    }
    let t57_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_drawn = v_drawn.clone(); let v_unit = v_unit.clone(); let v_survival = v_survival.clone(); let v_shape = v_shape.clone(); move || {
    cell_store(&v_drawn, py_bin_op("**", &py_bin_op("/", &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log", &[py_bin_op("-", &v_float(1.0), &cell_load(&v_unit, "unit"))]), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log", &[cell_load(&v_survival, "survival")])), &py_bin_op("/", &v_float(1.0), &cell_load(&v_shape, "shape"))));
} }));
    match t57_result {
        Ok(()) => {}
        Err(t58_exc) => {
            let t58_exc = match t58_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t59_matched = false;
            if !t59_matched && py_exc_matches(&t58_exc, &py_builtin("OverflowError")) {
                t59_matched = true;
                py_current_exc_push(t58_exc.clone());
                let t60_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
} }));
                py_current_exc_pop();
                if let Err(payload) = t60_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t59_matched {
                py_raise_value(t58_exc);
            }
        }
    }
    if py_truthy(&py_or(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite", &[cell_load(&v_drawn, "drawn")]))), { let v_drawn = v_drawn.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_drawn, "drawn"), &v_int(10000000))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
    }
    return py_call_no_kw(&py_builtin("int"), &[py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "floor", &[cell_load(&v_drawn, "drawn")])]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_discrete_laplace")))) {
    cell_store(&v_probability, py_call_method_no_kw(&cell_load(&v_self, "self"), "_probability", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_probability, "probability"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の確率は 0 より大きく書いてください"]))]));
    }
    cell_store(&v_counts, v_list(vec![]));
    let t61_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(2)]));
    loop {
        let Some(t63_item) = py_iter_next(&t61_iter) else { break; };
        cell_store(&v__, t63_item);
        cell_store(&v_unit, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_probability, "probability"), &v_int(1)))) {
            let _ = py_call_method_no_kw(&cell_load(&v_counts, "counts"), "append", &[v_int(0)]);
        } else {
            cell_store(&v_drawn, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "floor", &[py_bin_op("/", &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log", &[py_bin_op("-", &v_float(1.0), &cell_load(&v_unit, "unit"))]), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log", &[py_bin_op("-", &v_float(1.0), &cell_load(&v_probability, "probability"))]))]));
            if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_drawn, "drawn"), &v_int(10000000)))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
            }
            let _ = py_call_method_no_kw(&cell_load(&v_counts, "counts"), "append", &[py_call_no_kw(&py_builtin("int"), &[cell_load(&v_drawn, "drawn")])]);
        }
    }
    return py_bin_op("-", &py_subscript(&cell_load(&v_counts, "counts"), &v_int(0)), &py_subscript(&cell_load(&v_counts, "counts"), &v_int(1)));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_folded_normal")))) {
    cell_store(&v_mean, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("平均")]));
    cell_store(&v_deviation, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("標準偏差")]));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_deviation, "deviation"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の標準偏差は 0 以上で書いてください"]))]));
    }
    cell_store(&v_result, py_call_no_kw(&py_builtin("abs"), &[py_bin_op("+", &cell_load(&v_mean, "mean"), &py_bin_op("*", &cell_load(&v_deviation, "deviation"), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_standard_normal", &[])))]));
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_truncated_laplace")))) {
    cell_store(&v_location, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("位置")]));
    cell_store(&v_scale, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("尺度")]));
    cell_store(&v_low, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("下限")]));
    cell_store(&v_high, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(3)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("上限")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_scale, "scale"), &v_int(0))), { let v_low = v_low.clone(); let v_high = v_high.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_low, "low"), &cell_load(&v_high, "high"))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の尺度は 0 以上、下限は上限以下で書いてください"]))]));
    }
    cell_store(&v_width, py_bin_op("-", &cell_load(&v_high, "high"), &cell_load(&v_low, "low")));
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite", &[cell_load(&v_width, "width")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の範囲が大きすぎます"]))]));
    }
    cell_store(&v_unit, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_width, "width"), &v_int(0)))) {
        return cell_load(&v_low, "low");
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_scale, "scale"), &v_int(0)))) {
        return py_call_no_kw(&py_builtin("max"), &[cell_load(&v_low, "low"), py_call_no_kw(&py_builtin("min"), &[cell_load(&v_high, "high"), cell_load(&v_location, "location")])]);
    }
    if py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_low, "low"), &cell_load(&v_location, "location")))) {
        cell_store(&v_span, py_unary("-", &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "expm1", &[py_bin_op("/", &py_unary("-", &cell_load(&v_width, "width")), &cell_load(&v_scale, "scale"))])));
        cell_store(&v_result, py_bin_op("-", &cell_load(&v_low, "low"), &py_bin_op("*", &cell_load(&v_scale, "scale"), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log1p", &[py_bin_op("*", &py_unary("-", &cell_load(&v_unit, "unit")), &cell_load(&v_span, "span"))]))));
    } else {
        if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_high, "high"), &cell_load(&v_location, "location")))) {
            cell_store(&v_span, py_unary("-", &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "expm1", &[py_bin_op("/", &py_unary("-", &cell_load(&v_width, "width")), &cell_load(&v_scale, "scale"))])));
            cell_store(&v_result, py_bin_op("+", &cell_load(&v_high, "high"), &py_bin_op("*", &cell_load(&v_scale, "scale"), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log1p", &[py_bin_op("*", &py_unary("-", &cell_load(&v_unit, "unit")), &cell_load(&v_span, "span"))]))));
        } else {
            cell_store(&v_lower, py_bin_op("*", &v_float(0.5), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "exp", &[py_bin_op("/", &py_bin_op("-", &cell_load(&v_low, "low"), &cell_load(&v_location, "location")), &cell_load(&v_scale, "scale"))])));
            cell_store(&v_upper, py_bin_op("-", &v_float(1.0), &py_bin_op("*", &v_float(0.5), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "exp", &[py_bin_op("/", &py_unary("-", &py_bin_op("-", &cell_load(&v_high, "high"), &cell_load(&v_location, "location"))), &cell_load(&v_scale, "scale"))]))));
            cell_store(&v_point, py_bin_op("+", &cell_load(&v_lower, "lower"), &py_bin_op("*", &cell_load(&v_unit, "unit"), &py_bin_op("-", &cell_load(&v_upper, "upper"), &cell_load(&v_lower, "lower")))));
            if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_point, "point"), &v_int(0)))) {
                return cell_load(&v_low, "low");
            }
            if py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_point, "point"), &v_int(1)))) {
                return cell_load(&v_high, "high");
            }
            if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_point, "point"), &v_float(0.5)))) {
                cell_store(&v_result, py_bin_op("+", &cell_load(&v_location, "location"), &py_bin_op("*", &cell_load(&v_scale, "scale"), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log", &[py_bin_op("*", &v_float(2.0), &cell_load(&v_point, "point"))]))));
            } else {
                cell_store(&v_result, py_bin_op("-", &cell_load(&v_location, "location"), &py_bin_op("*", &cell_load(&v_scale, "scale"), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log", &[py_bin_op("*", &v_float(2.0), &py_bin_op("-", &v_float(1.0), &cell_load(&v_point, "point")))]))));
            }
        }
    }
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
    }
    return py_call_no_kw(&py_builtin("max"), &[cell_load(&v_low, "low"), py_call_no_kw(&py_builtin("min"), &[cell_load(&v_high, "high"), cell_load(&v_result, "result")])]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_circular_uniform")))) {
    return py_bin_op("*", &py_bin_op("*", &v_float(2.0), &py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "pi")), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_beta_geometric")))) {
    cell_store(&v_alpha, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("α")]));
    cell_store(&v_beta, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("β")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<=", &cell_load(&v_alpha, "alpha"), &v_int(0))), { let v_beta = v_beta.clone(); move || v_bool(py_compare_op("<=", &cell_load(&v_beta, "beta"), &v_int(0))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の α と β は正の数値で書いてください"]))]));
    }
    cell_store(&v_first, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_gamma_shape", &[cell_load(&v_alpha, "alpha")]));
    cell_store(&v_second, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_gamma_shape", &[cell_load(&v_beta, "beta")]));
    cell_store(&v_total, py_bin_op("+", &cell_load(&v_first, "first"), &cell_load(&v_second, "second")));
    if py_truthy(&py_or(&v_bool(py_compare_op("<=", &cell_load(&v_total, "total"), &v_int(0))), { let v_total = v_total.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite", &[cell_load(&v_total, "total")]))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
    }
    cell_store(&v_probability, py_bin_op("/", &cell_load(&v_first, "first"), &cell_load(&v_total, "total")));
    cell_store(&v_unit, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]));
    if py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_probability, "probability"), &v_int(1)))) {
        return v_int(0);
    }
    if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_probability, "probability"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
    }
    cell_store(&v_drawn, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "floor", &[py_bin_op("/", &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log", &[py_bin_op("-", &v_float(1.0), &cell_load(&v_unit, "unit"))]), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log", &[py_bin_op("-", &v_float(1.0), &cell_load(&v_probability, "probability"))]))]));
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_drawn, "drawn"), &v_int(10000000)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
    }
    return py_call_no_kw(&py_builtin("int"), &[cell_load(&v_drawn, "drawn")]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_exponential_logarithmic")))) {
    cell_store(&v_probability, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("確率")]));
    cell_store(&v_rate, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("率")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_probability, "probability"), &v_int(0))), { let v_probability = v_probability.clone(); let v_rate = v_rate.clone(); move || py_or(&v_bool(py_compare_op(">=", &cell_load(&v_probability, "probability"), &v_int(1))), { let v_rate = v_rate.clone(); move || v_bool(py_compare_op("<=", &cell_load(&v_rate, "rate"), &v_int(0))) }) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の確率は 0 以上 1 未満、率は正の数値で書いてください"]))]));
    }
    cell_store(&v_unit, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_probability, "probability"), &v_int(0)))) {
        cell_store(&v_count, v_int(1));
    } else {
        cell_store(&v_factor, py_bin_op("/", &py_unary("-", &v_float(1.0)), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log1p", &[py_unary("-", &cell_load(&v_probability, "probability"))])));
        cell_store(&v_term, py_bin_op("*", &cell_load(&v_factor, "factor"), &cell_load(&v_probability, "probability")));
        cell_store(&v_running, cell_load(&v_term, "term"));
        cell_store(&v_count, v_int(1));
        while py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_unit, "unit"), &cell_load(&v_running, "running")))) {
            cell_store(&v_count, py_aug_assign("+", &cell_load(&v_count, "count"), &v_int(1)));
            if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_count, "count"), &v_int(1000000)))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
            }
            cell_store(&v_term, py_aug_assign("*", &cell_load(&v_term, "term"), &py_bin_op("/", &py_bin_op("*", &cell_load(&v_probability, "probability"), &py_bin_op("-", &cell_load(&v_count, "count"), &v_int(1))), &cell_load(&v_count, "count"))));
            cell_store(&v_running, py_aug_assign("+", &cell_load(&v_running, "running"), &cell_load(&v_term, "term")));
        }
    }
    cell_store(&v_result, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "fsum", &[{ let v_count = v_count.clone(); let v_self = v_self.clone(); let v_rate = v_rate.clone(); {
    let v__ = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_count, "count")])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t65_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v__ = v__.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t65_pull = t65_pull.clone(); let v_count = v_count.clone(); let v_self = v_self.clone(); let v_rate = v_rate.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t66_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t66_item) = t66_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v__, t66_item);
                return Some(py_bin_op("/", &py_unary("-", &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log", &[py_bin_op("-", &v_float(1.0), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]))])), &cell_load(&v_rate, "rate")));
            }
        }
        _ => None,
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
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_galton_watson")))) {
    cell_store(&v_mean, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("平均")]));
    cell_store(&v_generations, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("世代数")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_mean, "mean"), &v_int(0))), { let v_mean = v_mean.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_mean, "mean"), &v_int(100))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の平均は 0 から 100 までで書いてください"]))]));
    }
    if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_generations, "generations"), &v_int(0))), { let v_generations = v_generations.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_generations, "generations"), &v_int(1000))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の世代数は 0 から 1000 までで書いてください"]))]));
    }
    cell_store(&v_population, v_int(1));
    let t67_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_generations, "generations")]));
    loop {
        let Some(t69_item) = py_iter_next(&t67_iter) else { break; };
        cell_store(&v__, t69_item);
        if py_truthy(&v_bool(py_eq(&cell_load(&v_population, "population"), &v_int(0)))) {
            break;
        }
        cell_store(&v_population, py_call_no_kw(&py_builtin("sum"), &[{ let v_population = v_population.clone(); let v_self = v_self.clone(); let v_mean = v_mean.clone(); {
    let v__ = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_population, "population")])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t70_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v__ = v__.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t70_pull = t70_pull.clone(); let v_population = v_population.clone(); let v_self = v_self.clone(); let v_mean = v_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t71_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t71_item) = t71_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v__, t71_item);
                return Some(py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_poisson_count", &[cell_load(&v_mean, "mean")]));
            }
        }
        _ => None,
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
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_population, "population"), &v_int(100000)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
        }
    }
    return cell_load(&v_population, "population");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_compound_poisson")))) {
    cell_store(&v_average, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("平均")]));
    cell_store(&v_amount_mean, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("金額の平均")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_average, "average"), &v_int(0))), { let v_average = v_average.clone(); let v_amount_mean = v_amount_mean.clone(); move || py_or(&v_bool(py_compare_op(">", &cell_load(&v_average, "average"), &v_int(100))), { let v_amount_mean = v_amount_mean.clone(); move || v_bool(py_compare_op("<=", &cell_load(&v_amount_mean, "amount_mean"), &v_int(0))) }) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の平均は 0 から 100 まで、金額の平均は正の数値で書いてください"]))]));
    }
    cell_store(&v_count, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_poisson_count", &[cell_load(&v_average, "average")]));
    cell_store(&v_result, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "fsum", &[{ let v_count = v_count.clone(); let v_amount_mean = v_amount_mean.clone(); let v_self = v_self.clone(); {
    let v__ = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_count, "count")])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t72_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v__ = v__.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t72_pull = t72_pull.clone(); let v_count = v_count.clone(); let v_amount_mean = v_amount_mean.clone(); let v_self = v_self.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t73_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t73_item) = t73_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v__, t73_item);
                return Some(py_bin_op("*", &py_unary("-", &cell_load(&v_amount_mean, "amount_mean")), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log", &[py_bin_op("-", &v_float(1.0), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]))])));
            }
        }
        _ => None,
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
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_rounded_normal")))) {
    cell_store(&v_mean, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("平均")]));
    cell_store(&v_deviation, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("標準偏差")]));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_deviation, "deviation"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の標準偏差は 0 以上で書いてください"]))]));
    }
    cell_store(&v_drawn, py_bin_op("+", &cell_load(&v_mean, "mean"), &py_bin_op("*", &cell_load(&v_deviation, "deviation"), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_standard_normal", &[]))));
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite", &[cell_load(&v_drawn, "drawn")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
    }
    return py_call_no_kw(&py_builtin("int"), &[py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "floor", &[py_bin_op("+", &cell_load(&v_drawn, "drawn"), &v_float(0.5))])]);
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("random_delaporte"), v_str("random_zero_inflated_negative_binomial")]), &cell_load(&v_name, "name")))) {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_delaporte")))) {
        cell_store(&v_poisson_mean, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("ポアソン平均")]));
        cell_store(&v_successes, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("成功回数")]));
        cell_store(&v_probability, py_call_method_no_kw(&cell_load(&v_self, "self"), "_probability", &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_poisson_mean, "poisson_mean"), &v_int(0))), { let v_poisson_mean = v_poisson_mean.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_poisson_mean, "poisson_mean"), &v_int(100))) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のポアソン平均は 0 から 100 までで書いてください"]))]));
        }
        cell_store(&v_base, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_poisson_count", &[cell_load(&v_poisson_mean, "poisson_mean")]));
    } else {
        cell_store(&v_zero_probability, py_call_method_no_kw(&cell_load(&v_self, "self"), "_probability", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("0 の確率")]));
        cell_store(&v_successes, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("成功回数")]));
        cell_store(&v_probability, py_call_method_no_kw(&cell_load(&v_self, "self"), "_probability", &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        if py_truthy(&v_bool(py_compare_op("<", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]), &cell_load(&v_zero_probability, "zero_probability")))) {
            if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_successes, "successes"), &v_int(0))), { let v_successes = v_successes.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_successes, "successes"), &v_int(100000))) })) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の成功回数は 0 から 100000 までで書いてください"]))]));
            }
            if py_truthy(&v_bool(py_eq(&cell_load(&v_probability, "probability"), &v_int(0)))) {
                py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の確率は 0 より大きく書いてください"]))]));
            }
            return v_int(0);
        }
        cell_store(&v_base, v_int(0));
    }
    if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_successes, "successes"), &v_int(0))), { let v_successes = v_successes.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_successes, "successes"), &v_int(100000))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の成功回数は 0 から 100000 までで書いてください"]))]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_probability, "probability"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の確率は 0 より大きく書いてください"]))]));
    }
    if py_truthy(&py_or(&v_bool(py_eq(&cell_load(&v_successes, "successes"), &v_int(0))), { let v_probability = v_probability.clone(); move || v_bool(py_eq(&cell_load(&v_probability, "probability"), &v_int(1))) })) {
        let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]);
        return cell_load(&v_base, "base");
    }
    cell_store(&v_denominator, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log", &[py_bin_op("-", &v_float(1.0), &cell_load(&v_probability, "probability"))]));
    cell_store(&v_failures, v_int(0));
    let t74_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_successes, "successes")]));
    loop {
        let Some(t76_item) = py_iter_next(&t74_iter) else { break; };
        cell_store(&v__, t76_item);
        cell_store(&v_failures, py_aug_assign("+", &cell_load(&v_failures, "failures"), &py_call_no_kw(&py_builtin("int"), &[py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "floor", &[py_bin_op("/", &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log", &[py_bin_op("-", &v_float(1.0), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]))]), &cell_load(&v_denominator, "denominator"))])])));
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_failures, "failures"), &v_int(10000000)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
        }
    }
    return py_bin_op("+", &cell_load(&v_base, "base"), &cell_load(&v_failures, "failures"));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_multinomial")))) {
    cell_store(&v_trials, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("回数")]));
    cell_store(&v_probabilities, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_list", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_trials, "trials"), &v_int(0))), { let v_trials = v_trials.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_trials, "trials"), &v_int(1000000))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の回数は 0 から 1000000 までで書いてください"]))]));
    }
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_probabilities, "probabilities")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の確率は空でないリストで書いてください"]))]));
    }
    cell_store(&v_checked_probabilities, v_list(vec![]));
    let t77_iter = py_iterate(&cell_load(&v_probabilities, "probabilities"));
    loop {
        let Some(t79_item) = py_iter_next(&t77_iter) else { break; };
        cell_store(&v_probability, t79_item);
        cell_store(&v_value, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[cell_load(&v_probability, "probability"), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("確率")]));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の確率は 0 以上で書いてください"]))]));
        }
        let _ = py_call_method_no_kw(&cell_load(&v_checked_probabilities, "checked_probabilities"), "append", &[cell_load(&v_value, "value")]);
    }
    cell_store(&v_total_probability, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "fsum", &[cell_load(&v_checked_probabilities, "checked_probabilities")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<=", &cell_load(&v_total_probability, "total_probability"), &v_int(0))), { let v_total_probability = v_total_probability.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite", &[cell_load(&v_total_probability, "total_probability")]))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の確率の合計は正の有限の数値で書いてください"]))]));
    }
    cell_store(&v_counts, py_bin_op("*", &v_list(vec![v_int(0)]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_checked_probabilities, "checked_probabilities")])));
    let t80_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_trials, "trials")]));
    loop {
        let Some(t82_item) = py_iter_next(&t80_iter) else { break; };
        cell_store(&v__, t82_item);
        cell_store(&v_point, py_bin_op("*", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]), &cell_load(&v_total_probability, "total_probability")));
        cell_store(&v_running, v_float(0.0));
        let t83_iter = py_iterate(&py_call_no_kw(&py_builtin("enumerate"), &[cell_load(&v_checked_probabilities, "checked_probabilities")]));
        let mut t84_broke = false;
        loop {
            let Some(t85_item) = py_iter_next(&t83_iter) else { break; };
            let t86_unpack = py_unpack(&t85_item, 2);
            cell_store(&v_index, t86_unpack[0].clone());
            cell_store(&v_probability, t86_unpack[1].clone());
            cell_store(&v_running, py_aug_assign("+", &cell_load(&v_running, "running"), &cell_load(&v_probability, "probability")));
            if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_point, "point"), &cell_load(&v_running, "running")))) {
                let t87_obj = cell_load(&v_counts, "counts");
                let t88_idx = cell_load(&v_index, "index");
                py_set_item(&t87_obj, &t88_idx, &py_aug_assign("+", &py_subscript(&t87_obj, &t88_idx), &v_int(1)));
                t84_broke = true;
                break;
            }
        }
        if !t84_broke {
            let t89_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_checked_probabilities, "checked_probabilities")]), &v_int(1)), py_unary("-", &v_int(1)), py_unary("-", &v_int(1))]));
            loop {
                let Some(t91_item) = py_iter_next(&t89_iter) else { break; };
                cell_store(&v_index, t91_item);
                if py_truthy(&v_bool(py_compare_op(">", &py_subscript(&cell_load(&v_checked_probabilities, "checked_probabilities"), &cell_load(&v_index, "index")), &v_int(0)))) {
                    let t92_obj = cell_load(&v_counts, "counts");
                    let t93_idx = cell_load(&v_index, "index");
                    py_set_item(&t92_obj, &t93_idx, &py_aug_assign("+", &py_subscript(&t92_obj, &t93_idx), &v_int(1)));
                    break;
                }
            }
        }
    }
    return cell_load(&v_counts, "counts");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_dirichlet")))) {
    cell_store(&v_alphas, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_list", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_alphas, "alphas")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の α は空でないリストで書いてください"]))]));
    }
    cell_store(&v_checked_alphas, v_list(vec![]));
    let t94_iter = py_iterate(&cell_load(&v_alphas, "alphas"));
    loop {
        let Some(t96_item) = py_iter_next(&t94_iter) else { break; };
        cell_store(&v_alpha, t96_item);
        cell_store(&v_value, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[cell_load(&v_alpha, "alpha"), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("α")]));
        if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_value, "value"), &v_int(0)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の α は正の数値で書いてください"]))]));
        }
        let _ = py_call_method_no_kw(&cell_load(&v_checked_alphas, "checked_alphas"), "append", &[cell_load(&v_value, "value")]);
    }
    cell_store(&v_drawn, { let v_checked_alphas = v_checked_alphas.clone(); let v_self = v_self.clone(); {
    let v_alpha = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t97_iter = py_iterate(&cell_load(&v_checked_alphas, "checked_alphas"));
    loop {
        let Some(t98_item) = py_iter_next(&t97_iter) else { break; };
        cell_store(&v_alpha, t98_item);
        items.push(py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_gamma_shape", &[cell_load(&v_alpha, "alpha")]));
    }
    v_list(items)
} });
    cell_store(&v_total_drawn, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "fsum", &[cell_load(&v_drawn, "drawn")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<=", &cell_load(&v_total_drawn, "total_drawn"), &v_int(0))), { let v_total_drawn = v_total_drawn.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite", &[cell_load(&v_total_drawn, "total_drawn")]))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))]));
    }
    return { let v_drawn = v_drawn.clone(); let v_total_drawn = v_total_drawn.clone(); {
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t99_iter = py_iterate(&cell_load(&v_drawn, "drawn"));
    loop {
        let Some(t100_item) = py_iter_next(&t99_iter) else { break; };
        cell_store(&v_value, t100_item);
        items.push(py_bin_op("/", &cell_load(&v_value, "value"), &cell_load(&v_total_drawn, "total_drawn")));
    }
    v_list(items)
} };
}
cell_store(&v_steps, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("歩数")]));
if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_steps, "steps"), &v_int(0))), { let v_steps = v_steps.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_steps, "steps"), &v_int(1000000))) })) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_walk の歩数は 0 から 1000000 までで書いてください"]))]));
}
cell_store(&v_position, v_int(0));
cell_store(&v_walk, v_list(vec![]));
let t101_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_steps, "steps")]));
loop {
    let Some(t103_item) = py_iter_next(&t101_iter) else { break; };
    cell_store(&v__, t103_item);
    cell_store(&v_position, py_aug_assign("+", &cell_load(&v_position, "position"), &py_cond(py_truthy(&v_bool(py_compare_op("<", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]), &v_float(0.5)))), move || v_int(1), move || py_unary("-", &v_int(1)))));
    let _ = py_call_method_no_kw(&cell_load(&v_walk, "walk"), "append", &[cell_load(&v_position, "position")]);
}
return cell_load(&v_walk, "walk");
})), ("_random_poisson_count", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t104_bound = py_bind("_random_poisson_count", &["average"], vec![], &[], vec![], args, kwargs);
let v_average = cell(t104_bound[0].clone());
let v_self = cell(self_value.clone());
let v_count = cell(v_unbound());
let v_limit = cell(v_unbound());
let v_product = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(py_eq(&cell_load(&v_average, "average"), &v_int(0)))) {
    let _ = py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]);
    return v_int(0);
}
cell_store(&v_limit, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "exp", &[py_unary("-", &cell_load(&v_average, "average"))]));
cell_store(&v_count, v_int(0));
cell_store(&v_product, v_float(1.0));
while py_truthy(&v_bool(true)) {
    cell_store(&v_product, py_aug_assign("*", &cell_load(&v_product, "product"), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[])));
    if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_product, "product"), &cell_load(&v_limit, "limit")))) {
        return cell_load(&v_count, "count");
    }
    cell_store(&v_count, py_aug_assign("+", &cell_load(&v_count, "count"), &v_int(1)));
}
v_none()
})), ("_random_standard_normal", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t106_bound = py_bind("_random_standard_normal", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_first = cell(v_unbound());
let v_second = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_first, py_bin_op("-", &v_float(1.0), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[])));
cell_store(&v_second, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]));
return py_bin_op("*", &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "sqrt", &[py_bin_op("*", &py_unary("-", &v_float(2.0)), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log", &[cell_load(&v_first, "first")]))]), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "cos", &[py_bin_op("*", &py_bin_op("*", &v_float(2.0), &py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "pi")), &cell_load(&v_second, "second"))]));
})), ("_random_gamma_shape", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t107_bound = py_bind("_random_gamma_shape", &["shape"], vec![], &[], vec![], args, kwargs);
let v_shape = cell(t107_bound[0].clone());
let v_self = cell(self_value.clone());
let v_adjusted = cell(v_unbound());
let v_base = cell(v_unbound());
let v_cubed = cell(v_unbound());
let v_factor = cell(v_unbound());
let v_standard = cell(v_unbound());
let v_unit = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_shape, "shape"), &v_int(1)))) {
    return py_bin_op("*", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_gamma_shape", &[py_bin_op("+", &cell_load(&v_shape, "shape"), &v_float(1.0))]), &py_bin_op("**", &py_bin_op("-", &v_float(1.0), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[])), &py_bin_op("/", &v_float(1.0), &cell_load(&v_shape, "shape"))));
}
cell_store(&v_adjusted, py_bin_op("-", &cell_load(&v_shape, "shape"), &py_bin_op("/", &v_float(1.0), &v_float(3.0))));
cell_store(&v_factor, py_bin_op("/", &v_float(1.0), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "sqrt", &[py_bin_op("*", &v_float(9.0), &cell_load(&v_adjusted, "adjusted"))])));
while py_truthy(&v_bool(true)) {
    cell_store(&v_standard, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_standard_normal", &[]));
    cell_store(&v_base, py_bin_op("+", &v_float(1.0), &py_bin_op("*", &cell_load(&v_factor, "factor"), &cell_load(&v_standard, "standard"))));
    if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_base, "base"), &v_int(0)))) {
        continue;
    }
    cell_store(&v_cubed, py_bin_op("**", &cell_load(&v_base, "base"), &v_int(3)));
    cell_store(&v_unit, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_unit, "unit"), &py_bin_op("-", &v_float(1.0), &py_bin_op("*", &v_float(0.0331), &py_bin_op("**", &cell_load(&v_standard, "standard"), &v_int(4))))))) {
        return py_bin_op("*", &cell_load(&v_adjusted, "adjusted"), &cell_load(&v_cubed, "cubed"));
    }
    if py_truthy(&v_bool(py_compare_op("<", &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log", &[py_bin_op("-", &v_float(1.0), &cell_load(&v_unit, "unit"))]), &py_bin_op("+", &py_bin_op("*", &v_float(0.5), &py_bin_op("**", &cell_load(&v_standard, "standard"), &v_int(2))), &py_bin_op("*", &cell_load(&v_adjusted, "adjusted"), &py_bin_op("+", &py_bin_op("-", &v_float(1.0), &cell_load(&v_cubed, "cubed")), &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log", &[cell_load(&v_cubed, "cubed")]))))))) {
        return py_bin_op("*", &cell_load(&v_adjusted, "adjusted"), &cell_load(&v_cubed, "cubed"));
    }
}
v_none()
})), ("_finite_bound", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t109_bound = py_bind("_finite_bound", &["value", "line", "name", "label"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t109_bound[0].clone());
let v_line = cell(t109_bound[1].clone());
let v_name = cell(t109_bound[2].clone());
let v_label = cell(t109_bound[3].clone());
let v_result = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution._is_number"), "_is_number"), &[cell_load(&v_value, "value")])))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の", &py_fstr_value(&cell_load(&v_label, "label"), 0, ""), "は数値で書いてください"]))]));
}
let t111_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_result = v_result.clone(); let v_value = v_value.clone(); move || {
    cell_store(&v_result, py_call_no_kw(&py_builtin("float"), &[cell_load(&v_value, "value")]));
} }));
match t111_result {
    Ok(()) => {}
    Err(t112_exc) => {
        let t112_exc = match t112_exc.downcast::<Value>() {
            Ok(boxed) => *boxed,
            Err(payload) => std::panic::resume_unwind(payload),
        };
        let mut t113_matched = false;
        if !t113_matched && py_exc_matches(&t112_exc, &py_builtin("OverflowError")) {
            t113_matched = true;
            py_current_exc_push(t112_exc.clone());
            let t114_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_name = v_name.clone(); let v_label = v_label.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の", &py_fstr_value(&cell_load(&v_label, "label"), 0, ""), "が大きすぎます"]))]));
} }));
            py_current_exc_pop();
            if let Err(payload) = t114_hresult {
                std::panic::resume_unwind(payload);
            }
        }
        if !t113_matched {
            py_raise_value(t112_exc);
        }
    }
}
if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の", &py_fstr_value(&cell_load(&v_label, "label"), 0, ""), "は有限の数値で書いてください"]))]));
}
return cell_load(&v_result, "result");
})), ("_random_unit", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t115_bound = py_bind("_random_unit", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let _py_depth = PyDepthGuard::enter();
return py_bin_op("*", &py_bin_op(">>", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_next_random", &[]), &v_int(11)), &py_bin_op("/", &v_float(1.0), &py_bin_op("<<", &v_int(1), &v_int(53))));
}))], t1_class_vars.clone());
    g_set("_evaluator_random_distribution._RandomDistributionMixin", t116_class);
}
