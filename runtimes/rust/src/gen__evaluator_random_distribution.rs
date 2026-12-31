// 📌 生成コード: src/asl/_evaluator_random_distribution.py から gen.py で変換（手編集しない）
#![allow(unused_variables, unused_mut, dead_code)]
use crate::*;

pub fn asl_init__evaluator_random_distribution() {
    g_set("_evaluator_random_distribution.math", py_module_of("math"));
    g_set("_evaluator_random_distribution.AslRuntimeError", py_load_global(&g_get("_evaluator_common.AslRuntimeError"), "AslRuntimeError"));
    g_set("_evaluator_random_distribution._is_number", py_load_global(&g_get("_evaluator_common._is_number"), "_is_number"));
    let t1_class_vars: std::rc::Rc<std::cell::RefCell<std::collections::HashMap<String, Value>>> = std::rc::Rc::new(std::cell::RefCell::new(std::collections::HashMap::new()));
    let t150_class = py_make_class("_RandomDistributionMixin", vec![], vec![("_random_distribution_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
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
py_run_func({ let v__ = v__.clone(); let v_accept = v_accept.clone(); let v_adjusted = v_adjusted.clone(); let v_alpha = v_alpha.clone(); let v_alphas = v_alphas.clone(); let v_amount_mean = v_amount_mean.clone(); let v_angle = v_angle.clone(); let v_average = v_average.clone(); let v_base = v_base.clone(); let v_beta = v_beta.clone(); let v_candidate = v_candidate.clone(); let v_cdf = v_cdf.clone(); let v_check = v_check.clone(); let v_checked = v_checked.clone(); let v_checked_alphas = v_checked_alphas.clone(); let v_checked_probabilities = v_checked_probabilities.clone(); let v_chi_squared = v_chi_squared.clone(); let v_chosen = v_chosen.clone(); let v_concentration = v_concentration.clone(); let v_cosine = v_cosine.clone(); let v_count = v_count.clone(); let v_counts = v_counts.clone(); let v_degrees = v_degrees.clone(); let v_denominator = v_denominator.clone(); let v_deviation = v_deviation.clone(); let v_digit = v_digit.clone(); let v_drawn = v_drawn.clone(); let v_draws = v_draws.clone(); let v_exponent = v_exponent.clone(); let v_factor = v_factor.clone(); let v_failures = v_failures.clone(); let v_first = v_first.clone(); let v_first_chi = v_first_chi.clone(); let v_first_degrees = v_first_degrees.clone(); let v_first_mean = v_first_mean.clone(); let v_first_shape = v_first_shape.clone(); let v_flat = v_flat.clone(); let v_flat_area = v_flat_area.clone(); let v_found = v_found.clone(); let v_fraction = v_fraction.clone(); let v_generations = v_generations.clone(); let v_half = v_half.clone(); let v_height = v_height.clone(); let v_high = v_high.clone(); let v_high_cdf = v_high_cdf.clone(); let v_high_z = v_high_z.clone(); let v_index = v_index.clone(); let v_inner = v_inner.clone(); let v_left_area = v_left_area.clone(); let v_left_mode = v_left_mode.clone(); let v_limit = v_limit.clone(); let v_line = v_line.clone(); let v_location = v_location.clone(); let v_low = v_low.clone(); let v_low_cdf = v_low_cdf.clone(); let v_low_z = v_low_z.clone(); let v_lower = v_lower.clone(); let v_magnitude = v_magnitude.clone(); let v_maximum = v_maximum.clone(); let v_mean = v_mean.clone(); let v_mean_angle = v_mean_angle.clone(); let v_middle = v_middle.clone(); let v_mode = v_mode.clone(); let v_name = v_name.clone(); let v_offset = v_offset.clone(); let v_point = v_point.clone(); let v_poisson_mean = v_poisson_mean.clone(); let v_population = v_population.clone(); let v_position = v_position.clone(); let v_positions = v_positions.clone(); let v_probabilities = v_probabilities.clone(); let v_probability = v_probability.clone(); let v_product = v_product.clone(); let v_radius = v_radius.clone(); let v_rate = v_rate.clone(); let v_ratio = v_ratio.clone(); let v_remaining = v_remaining.clone(); let v_remaining_successes = v_remaining_successes.clone(); let v_result = v_result.clone(); let v_right_mode = v_right_mode.clone(); let v_running = v_running.clone(); let v_scale = v_scale.clone(); let v_second = v_second.clone(); let v_second_chi = v_second_chi.clone(); let v_second_degrees = v_second_degrees.clone(); let v_second_mean = v_second_mean.clone(); let v_second_shape = v_second_shape.clone(); let v_self = v_self.clone(); let v_shape = v_shape.clone(); let v_sides = v_sides.clone(); let v_sign = v_sign.clone(); let v_size = v_size.clone(); let v_skew = v_skew.clone(); let v_span = v_span.clone(); let v_split = v_split.clone(); let v_squared = v_squared.clone(); let v_standard = v_standard.clone(); let v_steps = v_steps.clone(); let v_successes = v_successes.clone(); let v_survival = v_survival.clone(); let v_target = v_target.clone(); let v_term = v_term.clone(); let v_theta = v_theta.clone(); let v_total = v_total.clone(); let v_total_drawn = v_total_drawn.clone(); let v_total_probability = v_total_probability.clone(); let v_trials = v_trials.clone(); let v_unit = v_unit.clone(); let v_upper = v_upper.clone(); let v_value = v_value.clone(); let v_values = v_values.clone(); let v_walk = v_walk.clone(); let v_width = v_width.clone(); let v_zero_probability = v_zero_probability.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_chance")))) {
        cell_store(&v_probability, py_call(&py_attr(&cell_load(&v_self, "self"), "_probability"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        signal_return(v_bool(py_compare_op("<", &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()), &cell_load(&v_probability, "probability"))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_normal")))) {
        cell_store(&v_mean, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("平均")], &Vec::new()));
        cell_store(&v_deviation, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("標準偏差")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_deviation, "deviation"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_normal の標準偏差は0 以上で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_first, py_bin_op("-", &v_float(1.0), &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new())));
        cell_store(&v_second, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()));
        cell_store(&v_standard, py_bin_op("*", &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "sqrt"), &vec![py_bin_op("*", &py_unary("-", &v_float(2.0)), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log"), &vec![cell_load(&v_first, "first")], &Vec::new()))], &Vec::new()), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "cos"), &vec![py_bin_op("*", &py_bin_op("*", &v_float(2.0), &py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "pi")), &cell_load(&v_second, "second"))], &Vec::new())));
        cell_store(&v_result, py_bin_op("+", &cell_load(&v_mean, "mean"), &py_bin_op("*", &cell_load(&v_deviation, "deviation"), &cell_load(&v_standard, "standard"))));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_normal の結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_triangular")))) {
        cell_store(&v_low, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("下限")], &Vec::new()));
        cell_store(&v_high, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("上限")], &Vec::new()));
        cell_store(&v_mode, py_cond(py_truthy(&v_bool(py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_values, "values")], &Vec::new()), &v_int(3)))), { let v_self = v_self.clone(); let v_values = v_values.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); move || py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("最頻値")], &Vec::new()) }, { let v_low = v_low.clone(); let v_high = v_high.clone(); move || py_bin_op("/", &py_bin_op("+", &cell_load(&v_low, "low"), &cell_load(&v_high, "high")), &v_float(2.0)) }));
        if py_truthy(&py_or(&v_bool(py_compare_op(">", &cell_load(&v_low, "low"), &cell_load(&v_high, "high"))), { let v_mode = v_mode.clone(); let v_low = v_low.clone(); let v_high = v_high.clone(); move || py_or(&v_bool(py_compare_op("<", &cell_load(&v_mode, "mode"), &cell_load(&v_low, "low"))), { let v_mode = v_mode.clone(); let v_high = v_high.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_mode, "mode"), &cell_load(&v_high, "high"))) }) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_triangular は下限 <= 最頻値 <= 上限で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_width, py_bin_op("-", &cell_load(&v_high, "high"), &cell_load(&v_low, "low")));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite"), &vec![cell_load(&v_width, "width")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_triangular の範囲が大きすぎます"]))], &Vec::new()));
        }
        cell_store(&v_unit, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_width, "width"), &v_int(0)))) {
            signal_return(cell_load(&v_low, "low"));
        }
        cell_store(&v_split, py_bin_op("/", &py_bin_op("-", &cell_load(&v_mode, "mode"), &cell_load(&v_low, "low")), &cell_load(&v_width, "width")));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_unit, "unit"), &cell_load(&v_split, "split")))) {
            signal_return(py_bin_op("+", &cell_load(&v_low, "low"), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "sqrt"), &vec![py_bin_op("*", &py_bin_op("*", &cell_load(&v_unit, "unit"), &cell_load(&v_width, "width")), &py_bin_op("-", &cell_load(&v_mode, "mode"), &cell_load(&v_low, "low")))], &Vec::new())));
        }
        signal_return(py_bin_op("-", &cell_load(&v_high, "high"), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "sqrt"), &vec![py_bin_op("*", &py_bin_op("*", &py_bin_op("-", &v_float(1.0), &cell_load(&v_unit, "unit")), &cell_load(&v_width, "width")), &py_bin_op("-", &cell_load(&v_high, "high"), &cell_load(&v_mode, "mode")))], &Vec::new())));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_exponential")))) {
        cell_store(&v_mean, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("平均")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_mean, "mean"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_exponential の平均は正の数値で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_result, py_bin_op("*", &py_unary("-", &cell_load(&v_mean, "mean")), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log"), &vec![py_bin_op("-", &v_float(1.0), &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()))], &Vec::new())));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_exponential の結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_poisson")))) {
        cell_store(&v_average, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("平均")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_average, "average"), &v_int(0))), { let v_average = v_average.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_average, "average"), &v_int(100))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_poisson の平均は 0 から 100 までで書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_average, "average"), &v_int(0)))) {
            let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new());
            signal_return(v_int(0));
        }
        cell_store(&v_limit, py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "exp"), &vec![py_unary("-", &cell_load(&v_average, "average"))], &Vec::new()));
        cell_store(&v_count, v_int(0));
        cell_store(&v_product, v_float(1.0));
        while py_truthy(&v_bool(true)) {
            let t4_code = py_run_loop_body({ let v_product = v_product.clone(); let v_self = v_self.clone(); let v_limit = v_limit.clone(); let v_count = v_count.clone(); move || {
    cell_store(&v_product, py_aug_assign("*", &cell_load(&v_product, "product"), &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new())));
    if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_product, "product"), &cell_load(&v_limit, "limit")))) {
        signal_return(cell_load(&v_count, "count"));
    }
    cell_store(&v_count, py_aug_assign("+", &cell_load(&v_count, "count"), &v_int(1)));
} });
            if t4_code == 1 { break; }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_binomial")))) {
        cell_store(&v_trials, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("回数")], &Vec::new()));
        cell_store(&v_probability, py_call(&py_attr(&cell_load(&v_self, "self"), "_probability"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_trials, "trials"), &v_int(0))), { let v_trials = v_trials.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_trials, "trials"), &v_int(1000000))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_binomial の回数は 0 から 1000000 までで書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_trials, "trials"), &v_int(0)))) {
            let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new());
            signal_return(v_int(0));
        }
        signal_return(py_call(&py_builtin("sum"), &vec![{ let v_trials = v_trials.clone(); let v_self = v_self.clone(); let v_probability = v_probability.clone(); {
    let v__ = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_trials, "trials")], &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t5_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v__ = v__.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t5_pull = t5_pull.clone(); let v_trials = v_trials.clone(); let v_self = v_self.clone(); let v_probability = v_probability.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t6_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t6_item) = t6_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v__, t6_item);
                if !(py_truthy(&v_bool(py_compare_op("<", &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()), &cell_load(&v_probability, "probability"))))) { continue; }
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
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_geometric")))) {
        cell_store(&v_probability, py_call(&py_attr(&cell_load(&v_self, "self"), "_probability"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_probability, "probability"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_geometric の確率は0 より大きく書いてください"]))], &Vec::new()));
        }
        cell_store(&v_unit, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_probability, "probability"), &v_int(1)))) {
            signal_return(v_int(1));
        }
        signal_return(py_bin_op("+", &py_call(&py_builtin("int"), &vec![py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "floor"), &vec![py_bin_op("/", &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log"), &vec![py_bin_op("-", &v_float(1.0), &cell_load(&v_unit, "unit"))], &Vec::new()), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log"), &vec![py_bin_op("-", &v_float(1.0), &cell_load(&v_probability, "probability"))], &Vec::new()))], &Vec::new())], &Vec::new()), &v_int(1)));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("roll_dice")))) {
        cell_store(&v_count, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("個数")], &Vec::new()));
        cell_store(&v_sides, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("面数")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(0))), { let v_count = v_count.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_count, "count"), &v_int(10000))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": roll_dice の個数は 0 から 10000 までで書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_sides, "sides"), &v_int(1)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": roll_dice の面数は 1 以上で書いてください"]))], &Vec::new()));
        }
        signal_return({ let v_count = v_count.clone(); let v_self = v_self.clone(); let v_sides = v_sides.clone(); {
    let v__ = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t7_iter = py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_count, "count")], &Vec::new()));
    loop {
        let Some(t8_item) = py_iter_next(&t7_iter) else { break; };
        cell_store(&v__, t8_item);
        items.push(py_bin_op("+", &v_int(1), &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_below"), &vec![cell_load(&v_sides, "sides")], &Vec::new())));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_lottery")))) {
        cell_store(&v_count, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("個数")], &Vec::new()));
        cell_store(&v_maximum, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("最大値")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_maximum, "maximum"), &v_int(1))), { let v_count = v_count.clone(); let v_maximum = v_maximum.clone(); move || py_or(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(0))), { let v_count = v_count.clone(); let v_maximum = v_maximum.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_count, "count"), &cell_load(&v_maximum, "maximum"))) }) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_lottery は最大値を 1 以上、個数を 0 から最大値までで書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_maximum, "maximum"), &v_int(1000000)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_lottery の最大値は 1000000 までで書いてください"]))], &Vec::new()));
        }
        cell_store(&v_positions, py_call(&py_builtin("list"), &vec![py_call(&py_builtin("range"), &vec![v_int(1), py_bin_op("+", &cell_load(&v_maximum, "maximum"), &v_int(1))], &Vec::new())], &Vec::new()));
        let t9_iter = py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_count, "count")], &Vec::new()));
        loop {
            let Some(t11_item) = py_iter_next(&t9_iter) else { break; };
            cell_store(&v_index, t11_item);
            let t12_code = py_run_loop_body({ let v_chosen = v_chosen.clone(); let v_index = v_index.clone(); let v_self = v_self.clone(); let v_maximum = v_maximum.clone(); let v_positions = v_positions.clone(); move || {
    cell_store(&v_chosen, py_bin_op("+", &cell_load(&v_index, "index"), &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_below"), &vec![py_bin_op("-", &cell_load(&v_maximum, "maximum"), &cell_load(&v_index, "index"))], &Vec::new())));
    let t13_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_positions, "positions"), &cell_load(&v_chosen, "chosen")), py_subscript(&cell_load(&v_positions, "positions"), &cell_load(&v_index, "index"))]), 2);
    py_set_item(&cell_load(&v_positions, "positions"), &cell_load(&v_index, "index"), &t13_unpack[0].clone());
    py_set_item(&cell_load(&v_positions, "positions"), &cell_load(&v_chosen, "chosen"), &t13_unpack[1].clone());
} });
            if t12_code == 1 { break; }
        }
        signal_return(py_call(&py_builtin("sorted"), &vec![py_subscript(&cell_load(&v_positions, "positions"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_count, "count"), step: v_none() })))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_lognormal")))) {
        cell_store(&v_mean, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("平均")], &Vec::new()));
        cell_store(&v_deviation, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("標準偏差")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_deviation, "deviation"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_lognormal の標準偏差は0 以上で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_result, py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "exp"), &vec![py_bin_op("+", &cell_load(&v_mean, "mean"), &py_bin_op("*", &cell_load(&v_deviation, "deviation"), &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_standard_normal"), &Vec::new(), &Vec::new())))], &Vec::new()));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_lognormal の結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_beta")))) {
        cell_store(&v_alpha, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("α")], &Vec::new()));
        cell_store(&v_beta, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("β")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<=", &cell_load(&v_alpha, "alpha"), &v_int(0))), { let v_beta = v_beta.clone(); move || v_bool(py_compare_op("<=", &cell_load(&v_beta, "beta"), &v_int(0))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_beta の α と β は正の数値で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_first, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_gamma_shape"), &vec![cell_load(&v_alpha, "alpha")], &Vec::new()));
        cell_store(&v_second, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_gamma_shape"), &vec![cell_load(&v_beta, "beta")], &Vec::new()));
        cell_store(&v_total, py_bin_op("+", &cell_load(&v_first, "first"), &cell_load(&v_second, "second")));
        if py_truthy(&py_or(&v_bool(py_compare_op("<=", &cell_load(&v_total, "total"), &v_int(0))), { let v_total = v_total.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite"), &vec![cell_load(&v_total, "total")], &Vec::new()))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_beta の結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(py_bin_op("/", &cell_load(&v_first, "first"), &cell_load(&v_total, "total")));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_gamma")))) {
        cell_store(&v_shape, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("形")], &Vec::new()));
        cell_store(&v_scale, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("尺度")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<=", &cell_load(&v_shape, "shape"), &v_int(0))), { let v_scale = v_scale.clone(); move || v_bool(py_compare_op("<", &cell_load(&v_scale, "scale"), &v_int(0))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_gamma の形は正、尺度は 0 以上で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_result, py_bin_op("*", &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_gamma_shape"), &vec![cell_load(&v_shape, "shape")], &Vec::new()), &cell_load(&v_scale, "scale")));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_gamma の結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_weibull")))) {
        cell_store(&v_shape, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("形")], &Vec::new()));
        cell_store(&v_scale, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("尺度")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<=", &cell_load(&v_shape, "shape"), &v_int(0))), { let v_scale = v_scale.clone(); move || v_bool(py_compare_op("<", &cell_load(&v_scale, "scale"), &v_int(0))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_weibull の形は正、尺度は 0 以上で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_result, py_bin_op("*", &cell_load(&v_scale, "scale"), &py_bin_op("**", &py_unary("-", &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log"), &vec![py_bin_op("-", &v_float(1.0), &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()))], &Vec::new())), &py_bin_op("/", &v_float(1.0), &cell_load(&v_shape, "shape")))));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_weibull の結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_cauchy")))) {
        cell_store(&v_location, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("位置")], &Vec::new()));
        cell_store(&v_scale, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("尺度")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_scale, "scale"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_cauchy の尺度は 0 以上で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_result, py_bin_op("+", &cell_load(&v_location, "location"), &py_bin_op("*", &cell_load(&v_scale, "scale"), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "tan"), &vec![py_bin_op("*", &py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "pi"), &py_bin_op("-", &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()), &v_float(0.5)))], &Vec::new()))));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_cauchy の結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_laplace")))) {
        cell_store(&v_location, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("位置")], &Vec::new()));
        cell_store(&v_scale, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("尺度")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_scale, "scale"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_laplace の尺度は 0 以上で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_unit, py_bin_op("-", &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()), &v_float(0.5)));
        cell_store(&v_offset, py_cond(py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_unit, "unit"), &v_int(0)))), { let v_scale = v_scale.clone(); let v_unit = v_unit.clone(); move || py_bin_op("*", &cell_load(&v_scale, "scale"), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log1p"), &vec![py_bin_op("*", &v_float(2.0), &cell_load(&v_unit, "unit"))], &Vec::new())) }, { let v_scale = v_scale.clone(); let v_unit = v_unit.clone(); move || py_bin_op("*", &py_unary("-", &cell_load(&v_scale, "scale")), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log1p"), &vec![py_bin_op("*", &py_unary("-", &v_float(2.0)), &cell_load(&v_unit, "unit"))], &Vec::new())) }));
        cell_store(&v_result, py_bin_op("+", &cell_load(&v_location, "location"), &cell_load(&v_offset, "offset")));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_laplace の結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_negative_binomial")))) {
        cell_store(&v_successes, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("成功回数")], &Vec::new()));
        cell_store(&v_probability, py_call(&py_attr(&cell_load(&v_self, "self"), "_probability"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_successes, "successes"), &v_int(0))), { let v_successes = v_successes.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_successes, "successes"), &v_int(1000000))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_negative_binomial の成功回数は 0 から 1000000 までで書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_probability, "probability"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_negative_binomial の確率は 0 より大きく書いてください"]))], &Vec::new()));
        }
        if py_truthy(&py_or(&v_bool(py_eq(&cell_load(&v_successes, "successes"), &v_int(0))), { let v_probability = v_probability.clone(); move || v_bool(py_eq(&cell_load(&v_probability, "probability"), &v_int(1))) })) {
            let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new());
            signal_return(v_int(0));
        }
        cell_store(&v_denominator, py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log"), &vec![py_bin_op("-", &v_float(1.0), &cell_load(&v_probability, "probability"))], &Vec::new()));
        signal_return(py_call(&py_builtin("sum"), &vec![{ let v_successes = v_successes.clone(); let v_self = v_self.clone(); let v_denominator = v_denominator.clone(); {
    let v__ = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_successes, "successes")], &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t14_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v__ = v__.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t14_pull = t14_pull.clone(); let v_successes = v_successes.clone(); let v_self = v_self.clone(); let v_denominator = v_denominator.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t15_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t15_item) = t15_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v__, t15_item);
                return Some(py_call(&py_builtin("int"), &vec![py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "floor"), &vec![py_bin_op("/", &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log"), &vec![py_bin_op("-", &v_float(1.0), &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()))], &Vec::new()), &cell_load(&v_denominator, "denominator"))], &Vec::new())], &Vec::new()));
            }
        }
        _ => None,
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
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_hypergeometric")))) {
        cell_store(&v_population, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("全体の個数")], &Vec::new()));
        cell_store(&v_successes, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("当たりの個数")], &Vec::new()));
        cell_store(&v_draws, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("引く個数")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_population, "population"), &v_int(0))), { let v_successes = v_successes.clone(); let v_draws = v_draws.clone(); let v_population = v_population.clone(); move || py_or(&v_bool(py_compare_op("<", &cell_load(&v_successes, "successes"), &v_int(0))), { let v_successes = v_successes.clone(); let v_population = v_population.clone(); let v_draws = v_draws.clone(); move || py_or(&v_bool(py_compare_op(">", &cell_load(&v_successes, "successes"), &cell_load(&v_population, "population"))), { let v_draws = v_draws.clone(); let v_population = v_population.clone(); move || py_or(&v_bool(py_compare_op("<", &cell_load(&v_draws, "draws"), &v_int(0))), { let v_draws = v_draws.clone(); let v_population = v_population.clone(); move || py_or(&v_bool(py_compare_op(">", &cell_load(&v_draws, "draws"), &cell_load(&v_population, "population"))), { let v_draws = v_draws.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_draws, "draws"), &v_int(1000000))) }) }) }) }) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_hypergeometric は全体の個数を 0 以上、当たりと引く個数を 0 から全体の個数まで（引く個数は 1000000 まで）で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_remaining, cell_load(&v_population, "population"));
        cell_store(&v_remaining_successes, cell_load(&v_successes, "successes"));
        cell_store(&v_found, v_int(0));
        let t16_iter = py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_draws, "draws")], &Vec::new()));
        loop {
            let Some(t18_item) = py_iter_next(&t16_iter) else { break; };
            cell_store(&v__, t18_item);
            let t19_code = py_run_loop_body({ let v_self = v_self.clone(); let v_remaining = v_remaining.clone(); let v_remaining_successes = v_remaining_successes.clone(); let v_found = v_found.clone(); move || {
    if py_truthy(&v_bool(py_compare_op("<", &py_bin_op("*", &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()), &cell_load(&v_remaining, "remaining")), &cell_load(&v_remaining_successes, "remaining_successes")))) {
        cell_store(&v_found, py_aug_assign("+", &cell_load(&v_found, "found"), &v_int(1)));
        cell_store(&v_remaining_successes, py_aug_assign("-", &cell_load(&v_remaining_successes, "remaining_successes"), &v_int(1)));
    }
    cell_store(&v_remaining, py_aug_assign("-", &cell_load(&v_remaining, "remaining"), &v_int(1)));
} });
            if t19_code == 1 { break; }
        }
        signal_return(cell_load(&v_found, "found"));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("random_student_t"), v_str("random_chi_squared")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_degrees, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("自由度")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_degrees, "degrees"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の自由度は正の数値で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_chi_squared, py_bin_op("*", &v_float(2.0), &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_gamma_shape"), &vec![py_bin_op("/", &cell_load(&v_degrees, "degrees"), &v_float(2.0))], &Vec::new())));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_chi_squared")))) {
            cell_store(&v_result, cell_load(&v_chi_squared, "chi_squared"));
        } else {
            cell_store(&v_denominator, py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "sqrt"), &vec![py_bin_op("/", &cell_load(&v_chi_squared, "chi_squared"), &cell_load(&v_degrees, "degrees"))], &Vec::new()));
            if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_denominator, "denominator"), &v_int(0)))) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
            }
            cell_store(&v_result, py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_standard_normal"), &Vec::new(), &Vec::new()), &cell_load(&v_denominator, "denominator")));
        }
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_f_distribution")))) {
        cell_store(&v_first_degrees, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("1 つ目の自由度")], &Vec::new()));
        cell_store(&v_second_degrees, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("2 つ目の自由度")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<=", &cell_load(&v_first_degrees, "first_degrees"), &v_int(0))), { let v_second_degrees = v_second_degrees.clone(); move || v_bool(py_compare_op("<=", &cell_load(&v_second_degrees, "second_degrees"), &v_int(0))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の自由度はどちらも正の数値で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_first_chi, py_bin_op("*", &v_float(2.0), &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_gamma_shape"), &vec![py_bin_op("/", &cell_load(&v_first_degrees, "first_degrees"), &v_float(2.0))], &Vec::new())));
        cell_store(&v_second_chi, py_bin_op("*", &v_float(2.0), &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_gamma_shape"), &vec![py_bin_op("/", &cell_load(&v_second_degrees, "second_degrees"), &v_float(2.0))], &Vec::new())));
        if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_second_chi, "second_chi"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
        }
        cell_store(&v_result, py_bin_op("/", &py_bin_op("/", &cell_load(&v_first_chi, "first_chi"), &cell_load(&v_first_degrees, "first_degrees")), &py_bin_op("/", &cell_load(&v_second_chi, "second_chi"), &cell_load(&v_second_degrees, "second_degrees"))));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_pareto")))) {
        cell_store(&v_shape, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("形")], &Vec::new()));
        cell_store(&v_scale, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("尺度")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<=", &cell_load(&v_shape, "shape"), &v_int(0))), { let v_scale = v_scale.clone(); move || v_bool(py_compare_op("<", &cell_load(&v_scale, "scale"), &v_int(0))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の形は正、尺度は 0 以上で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_result, py_bin_op("/", &cell_load(&v_scale, "scale"), &py_bin_op("**", &py_bin_op("-", &v_float(1.0), &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new())), &py_bin_op("/", &v_float(1.0), &cell_load(&v_shape, "shape")))));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_rayleigh")))) {
        cell_store(&v_scale, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("尺度")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_scale, "scale"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の尺度は 0 以上で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_result, py_bin_op("*", &cell_load(&v_scale, "scale"), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "sqrt"), &vec![py_bin_op("*", &py_unary("-", &v_float(2.0)), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log"), &vec![py_bin_op("-", &v_float(1.0), &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()))], &Vec::new()))], &Vec::new())));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("random_gumbel"), v_str("random_logistic")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_location, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("位置")], &Vec::new()));
        cell_store(&v_scale, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("尺度")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_scale, "scale"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の尺度は 0 以上で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_unit, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()));
        while py_truthy(&v_bool(py_eq(&cell_load(&v_unit, "unit"), &v_int(0)))) {
            let t21_code = py_run_loop_body({ let v_unit = v_unit.clone(); let v_self = v_self.clone(); move || {
    cell_store(&v_unit, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()));
} });
            if t21_code == 1 { break; }
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_gumbel")))) {
            cell_store(&v_result, py_bin_op("-", &cell_load(&v_location, "location"), &py_bin_op("*", &cell_load(&v_scale, "scale"), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log"), &vec![py_unary("-", &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log"), &vec![cell_load(&v_unit, "unit")], &Vec::new()))], &Vec::new()))));
        } else {
            cell_store(&v_result, py_bin_op("+", &cell_load(&v_location, "location"), &py_bin_op("*", &cell_load(&v_scale, "scale"), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log"), &vec![py_bin_op("/", &cell_load(&v_unit, "unit"), &py_bin_op("-", &v_float(1.0), &cell_load(&v_unit, "unit")))], &Vec::new()))));
        }
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_beta_prime")))) {
        cell_store(&v_alpha, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("α")], &Vec::new()));
        cell_store(&v_beta, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("β")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<=", &cell_load(&v_alpha, "alpha"), &v_int(0))), { let v_beta = v_beta.clone(); move || v_bool(py_compare_op("<=", &cell_load(&v_beta, "beta"), &v_int(0))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の α と β は正の数値で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_first, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_gamma_shape"), &vec![cell_load(&v_alpha, "alpha")], &Vec::new()));
        cell_store(&v_second, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_gamma_shape"), &vec![cell_load(&v_beta, "beta")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_second, "second"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
        }
        cell_store(&v_result, py_bin_op("/", &cell_load(&v_first, "first"), &cell_load(&v_second, "second")));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_burr")))) {
        cell_store(&v_shape, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("形")], &Vec::new()));
        cell_store(&v_exponent, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("指数")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<=", &cell_load(&v_shape, "shape"), &v_int(0))), { let v_exponent = v_exponent.clone(); move || v_bool(py_compare_op("<=", &cell_load(&v_exponent, "exponent"), &v_int(0))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の形と指数は正の数値で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_result, py_bin_op("**", &py_bin_op("-", &py_bin_op("**", &py_bin_op("-", &v_float(1.0), &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new())), &py_bin_op("/", &py_unary("-", &v_float(1.0)), &cell_load(&v_exponent, "exponent"))), &v_float(1.0)), &py_bin_op("/", &v_float(1.0), &cell_load(&v_shape, "shape"))));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_frechet")))) {
        cell_store(&v_shape, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("形")], &Vec::new()));
        cell_store(&v_scale, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("尺度")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<=", &cell_load(&v_shape, "shape"), &v_int(0))), { let v_scale = v_scale.clone(); move || v_bool(py_compare_op("<", &cell_load(&v_scale, "scale"), &v_int(0))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の形は正、尺度は 0 以上で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_unit, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()));
        while py_truthy(&v_bool(py_eq(&cell_load(&v_unit, "unit"), &v_int(0)))) {
            let t23_code = py_run_loop_body({ let v_unit = v_unit.clone(); let v_self = v_self.clone(); move || {
    cell_store(&v_unit, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()));
} });
            if t23_code == 1 { break; }
        }
        cell_store(&v_result, py_bin_op("/", &cell_load(&v_scale, "scale"), &py_bin_op("**", &py_unary("-", &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log"), &vec![cell_load(&v_unit, "unit")], &Vec::new())), &py_bin_op("/", &v_float(1.0), &cell_load(&v_shape, "shape")))));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_gompertz")))) {
        cell_store(&v_shape, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("形")], &Vec::new()));
        cell_store(&v_scale, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("尺度")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<=", &cell_load(&v_shape, "shape"), &v_int(0))), { let v_scale = v_scale.clone(); move || v_bool(py_compare_op("<=", &cell_load(&v_scale, "scale"), &v_int(0))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の形と尺度は正の数値で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_result, py_bin_op("/", &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log1p"), &vec![py_bin_op("*", &py_bin_op("/", &py_unary("-", &cell_load(&v_shape, "shape")), &cell_load(&v_scale, "scale")), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log"), &vec![py_bin_op("-", &v_float(1.0), &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()))], &Vec::new()))], &Vec::new()), &cell_load(&v_shape, "shape")));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_power")))) {
        cell_store(&v_shape, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("形")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_shape, "shape"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の形は正の数値で書いてください"]))], &Vec::new()));
        }
        signal_return(py_bin_op("**", &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()), &py_bin_op("/", &v_float(1.0), &cell_load(&v_shape, "shape"))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_von_mises")))) {
        cell_store(&v_mean_angle, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("平均の角度")], &Vec::new()));
        cell_store(&v_concentration, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("集中度")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_concentration, "concentration"), &v_int(0))), { let v_concentration = v_concentration.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_concentration, "concentration"), &v_int(1000000))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の集中度は 0 から 1000000 までで書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_concentration, "concentration"), &v_int(0)))) {
            cell_store(&v_angle, py_bin_op("+", &cell_load(&v_mean_angle, "mean_angle"), &py_bin_op("*", &py_bin_op("-", &py_bin_op("*", &v_float(2.0), &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new())), &v_float(1.0)), &py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "pi"))));
        } else {
            cell_store(&v_adjusted, py_bin_op("+", &v_float(1.0), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "sqrt"), &vec![py_bin_op("+", &v_float(1.0), &py_bin_op("*", &v_float(4.0), &py_bin_op("**", &cell_load(&v_concentration, "concentration"), &v_int(2))))], &Vec::new())));
            cell_store(&v_ratio, py_bin_op("/", &py_bin_op("-", &cell_load(&v_adjusted, "adjusted"), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "sqrt"), &vec![py_bin_op("*", &v_float(2.0), &cell_load(&v_adjusted, "adjusted"))], &Vec::new())), &py_bin_op("*", &v_float(2.0), &cell_load(&v_concentration, "concentration"))));
            cell_store(&v_radius, py_bin_op("/", &py_bin_op("+", &v_float(1.0), &py_bin_op("**", &cell_load(&v_ratio, "ratio"), &v_int(2))), &py_bin_op("*", &v_float(2.0), &cell_load(&v_ratio, "ratio"))));
            while py_truthy(&v_bool(true)) {
                let t25_code = py_run_loop_body({ let v_cosine = v_cosine.clone(); let v_self = v_self.clone(); let v_fraction = v_fraction.clone(); let v_radius = v_radius.clone(); let v_check = v_check.clone(); let v_concentration = v_concentration.clone(); let v_unit = v_unit.clone(); move || {
    cell_store(&v_cosine, py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "cos"), &vec![py_bin_op("*", &py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "pi"), &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()))], &Vec::new()));
    cell_store(&v_fraction, py_bin_op("/", &py_bin_op("+", &v_float(1.0), &py_bin_op("*", &cell_load(&v_radius, "radius"), &cell_load(&v_cosine, "cosine"))), &py_bin_op("+", &cell_load(&v_radius, "radius"), &cell_load(&v_cosine, "cosine"))));
    cell_store(&v_check, py_bin_op("*", &cell_load(&v_concentration, "concentration"), &py_bin_op("-", &cell_load(&v_radius, "radius"), &cell_load(&v_fraction, "fraction"))));
    cell_store(&v_unit, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()));
    if py_truthy(&py_or(&v_bool(py_compare_op(">", &py_bin_op("*", &cell_load(&v_check, "check"), &py_bin_op("-", &v_float(2.0), &cell_load(&v_check, "check"))), &cell_load(&v_unit, "unit"))), { let v_unit = v_unit.clone(); let v_check = v_check.clone(); move || py_and(&v_bool(py_compare_op(">", &cell_load(&v_unit, "unit"), &v_int(0))), { let v_check = v_check.clone(); let v_unit = v_unit.clone(); move || v_bool(py_compare_op(">=", &py_bin_op("-", &py_bin_op("+", &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log"), &vec![py_bin_op("/", &cell_load(&v_check, "check"), &cell_load(&v_unit, "unit"))], &Vec::new()), &v_float(1.0)), &cell_load(&v_check, "check")), &v_int(0))) }) })) {
        signal_break();
    }
} });
                if t25_code == 1 { break; }
            }
            cell_store(&v_sign, py_cond(py_truthy(&v_bool(py_compare_op("<", &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()), &v_float(0.5)))), move || py_unary("-", &v_float(1.0)), move || v_float(1.0)));
            cell_store(&v_angle, py_bin_op("+", &cell_load(&v_mean_angle, "mean_angle"), &py_bin_op("*", &cell_load(&v_sign, "sign"), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "acos"), &vec![py_call(&py_builtin("max"), &vec![py_unary("-", &v_float(1.0)), py_call(&py_builtin("min"), &vec![v_float(1.0), cell_load(&v_fraction, "fraction")], &Vec::new())], &Vec::new())], &Vec::new()))));
        }
        cell_store(&v_result, py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "atan2"), &vec![py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "sin"), &vec![cell_load(&v_angle, "angle")], &Vec::new()), py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "cos"), &vec![cell_load(&v_angle, "angle")], &Vec::new())], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_result, "result"), &py_unary("-", &py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "pi"))))) {
            cell_store(&v_result, py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "pi"));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_inverse_gaussian")))) {
        cell_store(&v_mean, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("平均")], &Vec::new()));
        cell_store(&v_shape, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("形")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<=", &cell_load(&v_mean, "mean"), &v_int(0))), { let v_shape = v_shape.clone(); move || v_bool(py_compare_op("<=", &cell_load(&v_shape, "shape"), &v_int(0))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の平均と形は正の数値で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_standard, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_standard_normal"), &Vec::new(), &Vec::new()));
        cell_store(&v_squared, py_bin_op("**", &cell_load(&v_standard, "standard"), &v_int(2)));
        cell_store(&v_candidate, py_bin_op("-", &py_bin_op("+", &cell_load(&v_mean, "mean"), &py_bin_op("/", &py_bin_op("*", &py_bin_op("**", &cell_load(&v_mean, "mean"), &v_int(2)), &cell_load(&v_squared, "squared")), &py_bin_op("*", &v_float(2.0), &cell_load(&v_shape, "shape")))), &py_bin_op("*", &py_bin_op("/", &cell_load(&v_mean, "mean"), &py_bin_op("*", &v_float(2.0), &cell_load(&v_shape, "shape"))), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "sqrt"), &vec![py_bin_op("+", &py_bin_op("*", &py_bin_op("*", &py_bin_op("*", &v_float(4.0), &cell_load(&v_mean, "mean")), &cell_load(&v_shape, "shape")), &cell_load(&v_squared, "squared")), &py_bin_op("*", &py_bin_op("**", &cell_load(&v_mean, "mean"), &v_int(2)), &py_bin_op("**", &cell_load(&v_squared, "squared"), &v_int(2))))], &Vec::new()))));
        if py_truthy(&py_or(&v_bool(py_compare_op("<=", &cell_load(&v_candidate, "candidate"), &v_int(0))), { let v_candidate = v_candidate.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite"), &vec![cell_load(&v_candidate, "candidate")], &Vec::new()))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_compare_op("<=", &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()), &py_bin_op("/", &cell_load(&v_mean, "mean"), &py_bin_op("+", &cell_load(&v_mean, "mean"), &cell_load(&v_candidate, "candidate")))))) {
            signal_return(cell_load(&v_candidate, "candidate"));
        }
        cell_store(&v_result, py_bin_op("/", &py_bin_op("**", &cell_load(&v_mean, "mean"), &v_int(2)), &cell_load(&v_candidate, "candidate")));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_bernoulli")))) {
        cell_store(&v_probability, py_call(&py_attr(&cell_load(&v_self, "self"), "_probability"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        signal_return(py_cond(py_truthy(&v_bool(py_compare_op("<", &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()), &cell_load(&v_probability, "probability")))), move || v_int(1), move || v_int(0)));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_rademacher")))) {
        signal_return(py_cond(py_truthy(&v_bool(py_compare_op("<", &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()), &v_float(0.5)))), move || py_unary("-", &v_int(1)), move || v_int(1)));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("random_half_normal"), v_str("random_half_cauchy"), v_str("random_maxwell")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_scale, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("尺度")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_scale, "scale"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の尺度は 0 以上で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_half_normal")))) {
            cell_store(&v_result, py_bin_op("*", &cell_load(&v_scale, "scale"), &py_call(&py_builtin("abs"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_random_standard_normal"), &Vec::new(), &Vec::new())], &Vec::new())));
        } else {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_half_cauchy")))) {
                cell_store(&v_result, py_bin_op("*", &cell_load(&v_scale, "scale"), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "tan"), &vec![py_bin_op("*", &py_bin_op("/", &py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "pi"), &v_float(2.0)), &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()))], &Vec::new())));
            } else {
                cell_store(&v_result, py_bin_op("*", &cell_load(&v_scale, "scale"), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "sqrt"), &vec![py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "fsum"), &vec![{ let v_self = v_self.clone(); {
    let v__ = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("range"), &vec![v_int(3)], &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t26_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v__ = v__.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t26_pull = t26_pull.clone(); let v_self = v_self.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t27_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t27_item) = t27_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v__, t27_item);
                return Some(py_bin_op("**", &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_standard_normal"), &Vec::new(), &Vec::new()), &v_int(2)));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }], &Vec::new())], &Vec::new())));
            }
        }
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_nakagami")))) {
        cell_store(&v_shape, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("形")], &Vec::new()));
        cell_store(&v_scale, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("尺度")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<=", &cell_load(&v_shape, "shape"), &v_int(0))), { let v_scale = v_scale.clone(); move || v_bool(py_compare_op("<", &cell_load(&v_scale, "scale"), &v_int(0))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の形は正、尺度は 0 以上で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_result, py_bin_op("*", &cell_load(&v_scale, "scale"), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "sqrt"), &vec![py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_gamma_shape"), &vec![cell_load(&v_shape, "shape")], &Vec::new()), &cell_load(&v_shape, "shape"))], &Vec::new())));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_rice")))) {
        cell_store(&v_offset, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("ずれ")], &Vec::new()));
        cell_store(&v_scale, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("尺度")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_offset, "offset"), &v_int(0))), { let v_scale = v_scale.clone(); move || v_bool(py_compare_op("<", &cell_load(&v_scale, "scale"), &v_int(0))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のずれと尺度は 0 以上で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_first, py_bin_op("+", &cell_load(&v_offset, "offset"), &py_bin_op("*", &cell_load(&v_scale, "scale"), &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_standard_normal"), &Vec::new(), &Vec::new()))));
        cell_store(&v_second, py_bin_op("*", &cell_load(&v_scale, "scale"), &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_standard_normal"), &Vec::new(), &Vec::new())));
        cell_store(&v_result, py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "hypot"), &vec![cell_load(&v_first, "first"), cell_load(&v_second, "second")], &Vec::new()));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_levy")))) {
        cell_store(&v_location, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("位置")], &Vec::new()));
        cell_store(&v_scale, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("尺度")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_scale, "scale"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の尺度は 0 以上で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_standard, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_standard_normal"), &Vec::new(), &Vec::new()));
        while py_truthy(&v_bool(py_eq(&cell_load(&v_standard, "standard"), &v_int(0)))) {
            let t29_code = py_run_loop_body({ let v_standard = v_standard.clone(); let v_self = v_self.clone(); move || {
    cell_store(&v_standard, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_standard_normal"), &Vec::new(), &Vec::new()));
} });
            if t29_code == 1 { break; }
        }
        cell_store(&v_result, py_bin_op("+", &cell_load(&v_location, "location"), &py_bin_op("/", &cell_load(&v_scale, "scale"), &py_bin_op("**", &cell_load(&v_standard, "standard"), &v_int(2)))));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_log_series")))) {
        cell_store(&v_probability, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("確率")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_probability, "probability"), &v_int(0))), { let v_probability = v_probability.clone(); move || v_bool(py_compare_op(">=", &cell_load(&v_probability, "probability"), &v_int(1))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の確率は 0 以上 1 未満で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_unit, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_probability, "probability"), &v_int(0)))) {
            signal_return(v_int(1));
        }
        cell_store(&v_factor, py_bin_op("/", &py_unary("-", &v_float(1.0)), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log1p"), &vec![py_unary("-", &cell_load(&v_probability, "probability"))], &Vec::new())));
        cell_store(&v_term, py_bin_op("*", &cell_load(&v_factor, "factor"), &cell_load(&v_probability, "probability")));
        cell_store(&v_total, cell_load(&v_term, "term"));
        cell_store(&v_value, v_int(1));
        while py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_unit, "unit"), &cell_load(&v_total, "total")))) {
            let t31_code = py_run_loop_body({ let v_value = v_value.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_term = v_term.clone(); let v_probability = v_probability.clone(); let v_total = v_total.clone(); move || {
    cell_store(&v_value, py_aug_assign("+", &cell_load(&v_value, "value"), &v_int(1)));
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_value, "value"), &v_int(10000000)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
    }
    cell_store(&v_term, py_aug_assign("*", &cell_load(&v_term, "term"), &py_bin_op("/", &py_bin_op("*", &cell_load(&v_probability, "probability"), &py_bin_op("-", &cell_load(&v_value, "value"), &v_int(1))), &cell_load(&v_value, "value"))));
    cell_store(&v_total, py_aug_assign("+", &cell_load(&v_total, "total"), &cell_load(&v_term, "term")));
} });
            if t31_code == 1 { break; }
        }
        signal_return(cell_load(&v_value, "value"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_zipf")))) {
        cell_store(&v_exponent, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("指数")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_exponent, "exponent"), &v_int(1)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の指数は 1 より大きい数値で書いてください"]))], &Vec::new()));
        }
        while py_truthy(&v_bool(true)) {
            let t33_code = py_run_loop_body({ let v_candidate = v_candidate.clone(); let v_self = v_self.clone(); let v_exponent = v_exponent.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_value = v_value.clone(); let v_accept = v_accept.clone(); move || {
    cell_store(&v_candidate, py_bin_op("**", &py_bin_op("-", &v_float(1.0), &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new())), &py_bin_op("/", &py_unary("-", &v_float(1.0)), &py_bin_op("-", &cell_load(&v_exponent, "exponent"), &v_float(1.0)))));
    if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite"), &vec![cell_load(&v_candidate, "candidate")], &Vec::new()))), { let v_candidate = v_candidate.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_candidate, "candidate"), &v_int(1000000000000000))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
    }
    cell_store(&v_value, py_call(&py_builtin("int"), &vec![cell_load(&v_candidate, "candidate")], &Vec::new()));
    cell_store(&v_accept, py_bin_op("/", &py_bin_op("-", &v_float(1.0), &py_bin_op("**", &v_float(2.0), &py_bin_op("-", &v_float(1.0), &cell_load(&v_exponent, "exponent")))), &py_bin_op("*", &cell_load(&v_value, "value"), &py_bin_op("-", &v_float(1.0), &py_bin_op("**", &py_bin_op("/", &cell_load(&v_value, "value"), &py_bin_op("+", &cell_load(&v_value, "value"), &v_float(1.0))), &py_bin_op("-", &cell_load(&v_exponent, "exponent"), &v_float(1.0)))))));
    if py_truthy(&v_bool(py_compare_op("<", &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()), &cell_load(&v_accept, "accept")))) {
        signal_return(cell_load(&v_value, "value"));
    }
} });
            if t33_code == 1 { break; }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_kumaraswamy")))) {
        cell_store(&v_alpha, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("α")], &Vec::new()));
        cell_store(&v_beta, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("β")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<=", &cell_load(&v_alpha, "alpha"), &v_int(0))), { let v_beta = v_beta.clone(); move || v_bool(py_compare_op("<=", &cell_load(&v_beta, "beta"), &v_int(0))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の α と β は正の数値で書いてください"]))], &Vec::new()));
        }
        signal_return(py_bin_op("**", &py_bin_op("-", &v_float(1.0), &py_bin_op("**", &py_bin_op("-", &v_float(1.0), &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new())), &py_bin_op("/", &v_float(1.0), &cell_load(&v_beta, "beta")))), &py_bin_op("/", &v_float(1.0), &cell_load(&v_alpha, "alpha"))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_arcsine")))) {
        cell_store(&v_low, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("下限")], &Vec::new()));
        cell_store(&v_high, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("上限")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_low, "low"), &cell_load(&v_high, "high")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の下限は上限以下で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_width, py_bin_op("-", &cell_load(&v_high, "high"), &cell_load(&v_low, "low")));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite"), &vec![cell_load(&v_width, "width")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の範囲が大きすぎます"]))], &Vec::new()));
        }
        cell_store(&v_unit, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_width, "width"), &v_int(0)))) {
            signal_return(cell_load(&v_low, "low"));
        }
        signal_return(py_bin_op("+", &cell_load(&v_low, "low"), &py_bin_op("*", &cell_load(&v_width, "width"), &py_bin_op("**", &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "sin"), &vec![py_bin_op("*", &py_bin_op("/", &py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "pi"), &v_float(2.0)), &cell_load(&v_unit, "unit"))], &Vec::new()), &v_int(2)))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_wigner_semicircle")))) {
        cell_store(&v_radius, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("半径")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_radius, "radius"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の半径は 0 以上で書いてください"]))], &Vec::new()));
        }
        while py_truthy(&v_bool(true)) {
            let t35_code = py_run_loop_body({ let v_position = v_position.clone(); let v_self = v_self.clone(); let v_height = v_height.clone(); let v_radius = v_radius.clone(); move || {
    cell_store(&v_position, py_bin_op("-", &py_bin_op("*", &v_float(2.0), &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new())), &v_float(1.0)));
    cell_store(&v_height, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()));
    if py_truthy(&v_bool(py_compare_op("<=", &py_bin_op("**", &cell_load(&v_height, "height"), &v_int(2)), &py_bin_op("-", &v_float(1.0), &py_bin_op("**", &cell_load(&v_position, "position"), &v_int(2)))))) {
        signal_return(py_bin_op("*", &cell_load(&v_radius, "radius"), &cell_load(&v_position, "position")));
    }
} });
            if t35_code == 1 { break; }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_yule_simon")))) {
        cell_store(&v_shape, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("形")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_shape, "shape"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の形は正の数値で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_unit, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()));
        cell_store(&v_term, py_bin_op("/", &cell_load(&v_shape, "shape"), &py_bin_op("+", &cell_load(&v_shape, "shape"), &v_float(1.0))));
        cell_store(&v_total, cell_load(&v_term, "term"));
        cell_store(&v_value, v_int(1));
        while py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_unit, "unit"), &cell_load(&v_total, "total")))) {
            let t37_code = py_run_loop_body({ let v_value = v_value.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_term = v_term.clone(); let v_shape = v_shape.clone(); let v_total = v_total.clone(); move || {
    cell_store(&v_value, py_aug_assign("+", &cell_load(&v_value, "value"), &v_int(1)));
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_value, "value"), &v_int(10000000)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
    }
    cell_store(&v_term, py_aug_assign("*", &cell_load(&v_term, "term"), &py_bin_op("/", &py_bin_op("-", &cell_load(&v_value, "value"), &v_int(1)), &py_bin_op("+", &cell_load(&v_value, "value"), &cell_load(&v_shape, "shape")))));
    cell_store(&v_total, py_aug_assign("+", &cell_load(&v_total, "total"), &cell_load(&v_term, "term")));
} });
            if t37_code == 1 { break; }
        }
        signal_return(cell_load(&v_value, "value"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_borel")))) {
        cell_store(&v_mean, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("平均")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_mean, "mean"), &v_int(0))), { let v_mean = v_mean.clone(); move || v_bool(py_compare_op(">=", &cell_load(&v_mean, "mean"), &v_int(1))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の平均は 0 以上 1 未満で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_unit, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_mean, "mean"), &v_int(0)))) {
            signal_return(v_int(1));
        }
        cell_store(&v_term, py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "exp"), &vec![py_unary("-", &cell_load(&v_mean, "mean"))], &Vec::new()));
        cell_store(&v_total, cell_load(&v_term, "term"));
        cell_store(&v_value, v_int(1));
        while py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_unit, "unit"), &cell_load(&v_total, "total")))) {
            let t39_code = py_run_loop_body({ let v_value = v_value.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_term = v_term.clone(); let v_mean = v_mean.clone(); let v_total = v_total.clone(); move || {
    cell_store(&v_value, py_aug_assign("+", &cell_load(&v_value, "value"), &v_int(1)));
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_value, "value"), &v_int(10000000)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
    }
    cell_store(&v_term, py_aug_assign("*", &cell_load(&v_term, "term"), &py_cond(py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_value, "value"), &v_int(2)))), { let v_mean = v_mean.clone(); let v_value = v_value.clone(); move || py_bin_op("*", &py_bin_op("*", &cell_load(&v_mean, "mean"), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "exp"), &vec![py_unary("-", &cell_load(&v_mean, "mean"))], &Vec::new())), &py_bin_op("**", &py_bin_op("+", &v_float(1.0), &py_bin_op("/", &v_float(1.0), &py_bin_op("-", &cell_load(&v_value, "value"), &v_int(1)))), &py_bin_op("-", &cell_load(&v_value, "value"), &v_int(2)))) }, { let v_mean = v_mean.clone(); move || py_bin_op("*", &cell_load(&v_mean, "mean"), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "exp"), &vec![py_unary("-", &cell_load(&v_mean, "mean"))], &Vec::new())) })));
    cell_store(&v_total, py_aug_assign("+", &cell_load(&v_total, "total"), &cell_load(&v_term, "term")));
} });
            if t39_code == 1 { break; }
        }
        signal_return(cell_load(&v_value, "value"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_beta_binomial")))) {
        cell_store(&v_trials, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("回数")], &Vec::new()));
        cell_store(&v_alpha, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("α")], &Vec::new()));
        cell_store(&v_beta, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("β")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_trials, "trials"), &v_int(0))), { let v_trials = v_trials.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_trials, "trials"), &v_int(1000000))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の回数は 0 から 1000000 までで書いてください"]))], &Vec::new()));
        }
        if py_truthy(&py_or(&v_bool(py_compare_op("<=", &cell_load(&v_alpha, "alpha"), &v_int(0))), { let v_beta = v_beta.clone(); move || v_bool(py_compare_op("<=", &cell_load(&v_beta, "beta"), &v_int(0))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の α と β は正の数値で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_first, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_gamma_shape"), &vec![cell_load(&v_alpha, "alpha")], &Vec::new()));
        cell_store(&v_second, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_gamma_shape"), &vec![cell_load(&v_beta, "beta")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<=", &py_bin_op("+", &cell_load(&v_first, "first"), &cell_load(&v_second, "second")), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
        }
        cell_store(&v_probability, py_bin_op("/", &cell_load(&v_first, "first"), &py_bin_op("+", &cell_load(&v_first, "first"), &cell_load(&v_second, "second"))));
        signal_return(py_call(&py_builtin("sum"), &vec![{ let v_trials = v_trials.clone(); let v_self = v_self.clone(); let v_probability = v_probability.clone(); {
    let v__ = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_trials, "trials")], &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t40_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v__ = v__.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t40_pull = t40_pull.clone(); let v_trials = v_trials.clone(); let v_self = v_self.clone(); let v_probability = v_probability.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t41_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t41_item) = t41_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v__, t41_item);
                if !(py_truthy(&v_bool(py_compare_op("<", &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()), &cell_load(&v_probability, "probability"))))) { continue; }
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
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_zero_inflated_poisson")))) {
        cell_store(&v_probability, py_call(&py_attr(&cell_load(&v_self, "self"), "_probability"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_average, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("平均")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_average, "average"), &v_int(0))), { let v_average = v_average.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_average, "average"), &v_int(100))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の平均は 0 から 100 までで書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_compare_op("<", &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()), &cell_load(&v_probability, "probability")))) {
            signal_return(v_int(0));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_average, "average"), &v_int(0)))) {
            let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new());
            signal_return(v_int(0));
        }
        cell_store(&v_limit, py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "exp"), &vec![py_unary("-", &cell_load(&v_average, "average"))], &Vec::new()));
        cell_store(&v_count, v_int(0));
        cell_store(&v_product, v_float(1.0));
        while py_truthy(&v_bool(true)) {
            let t43_code = py_run_loop_body({ let v_product = v_product.clone(); let v_self = v_self.clone(); let v_limit = v_limit.clone(); let v_count = v_count.clone(); move || {
    cell_store(&v_product, py_aug_assign("*", &cell_load(&v_product, "product"), &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new())));
    if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_product, "product"), &cell_load(&v_limit, "limit")))) {
        signal_return(cell_load(&v_count, "count"));
    }
    cell_store(&v_count, py_aug_assign("+", &cell_load(&v_count, "count"), &v_int(1)));
} });
            if t43_code == 1 { break; }
        }
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_truncated_normal")))) {
        cell_store(&v_mean, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("平均")], &Vec::new()));
        cell_store(&v_deviation, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("標準偏差")], &Vec::new()));
        cell_store(&v_low, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("下限")], &Vec::new()));
        cell_store(&v_high, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(3)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("上限")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_deviation, "deviation"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の標準偏差は正の数値で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_low, "low"), &cell_load(&v_high, "high")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の下限は上限より小さい数値で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_unit, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()));
        cell_store(&v_low_z, py_bin_op("/", &py_bin_op("-", &cell_load(&v_low, "low"), &cell_load(&v_mean, "mean")), &cell_load(&v_deviation, "deviation")));
        cell_store(&v_high_z, py_bin_op("/", &py_bin_op("-", &cell_load(&v_high, "high"), &cell_load(&v_mean, "mean")), &cell_load(&v_deviation, "deviation")));
        if py_truthy(&v_bool(!py_truthy(&py_and(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite"), &vec![cell_load(&v_low_z, "low_z")], &Vec::new()), { let v_high_z = v_high_z.clone(); move || py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite"), &vec![cell_load(&v_high_z, "high_z")], &Vec::new()) })))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の範囲が大きすぎます"]))], &Vec::new()));
        }
        cell_store(&v_low_cdf, py_bin_op("*", &v_float(0.5), &py_bin_op("+", &v_float(1.0), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "erf"), &vec![py_bin_op("/", &cell_load(&v_low_z, "low_z"), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "sqrt"), &vec![v_float(2.0)], &Vec::new()))], &Vec::new()))));
        cell_store(&v_high_cdf, py_bin_op("*", &v_float(0.5), &py_bin_op("+", &v_float(1.0), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "erf"), &vec![py_bin_op("/", &cell_load(&v_high_z, "high_z"), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "sqrt"), &vec![v_float(2.0)], &Vec::new()))], &Vec::new()))));
        if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_high_cdf, "high_cdf"), &cell_load(&v_low_cdf, "low_cdf")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の範囲が平均から遠すぎます"]))], &Vec::new()));
        }
        cell_store(&v_target, py_bin_op("+", &cell_load(&v_low_cdf, "low_cdf"), &py_bin_op("*", &cell_load(&v_unit, "unit"), &py_bin_op("-", &cell_load(&v_high_cdf, "high_cdf"), &cell_load(&v_low_cdf, "low_cdf")))));
        cell_store(&v_lower, cell_load(&v_low_z, "low_z"));
        cell_store(&v_upper, cell_load(&v_high_z, "high_z"));
        let t44_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(100)], &Vec::new()));
        loop {
            let Some(t46_item) = py_iter_next(&t44_iter) else { break; };
            cell_store(&v__, t46_item);
            let t47_code = py_run_loop_body({ let v_middle = v_middle.clone(); let v_lower = v_lower.clone(); let v_upper = v_upper.clone(); let v_cdf = v_cdf.clone(); let v_target = v_target.clone(); move || {
    cell_store(&v_middle, py_bin_op("/", &py_bin_op("+", &cell_load(&v_lower, "lower"), &cell_load(&v_upper, "upper")), &v_float(2.0)));
    cell_store(&v_cdf, py_bin_op("*", &v_float(0.5), &py_bin_op("+", &v_float(1.0), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "erf"), &vec![py_bin_op("/", &cell_load(&v_middle, "middle"), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "sqrt"), &vec![v_float(2.0)], &Vec::new()))], &Vec::new()))));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_cdf, "cdf"), &cell_load(&v_target, "target")))) {
        cell_store(&v_lower, cell_load(&v_middle, "middle"));
    } else {
        cell_store(&v_upper, cell_load(&v_middle, "middle"));
    }
} });
            if t47_code == 1 { break; }
        }
        cell_store(&v_result, py_bin_op("+", &cell_load(&v_mean, "mean"), &py_bin_op("/", &py_bin_op("*", &cell_load(&v_deviation, "deviation"), &py_bin_op("+", &cell_load(&v_lower, "lower"), &cell_load(&v_upper, "upper"))), &v_float(2.0))));
        signal_return(py_call(&py_builtin("max"), &vec![cell_load(&v_low, "low"), py_call(&py_builtin("min"), &vec![cell_load(&v_high, "high"), cell_load(&v_result, "result")], &Vec::new())], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_erlang")))) {
        cell_store(&v_shape, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("形")], &Vec::new()));
        cell_store(&v_scale, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("尺度")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_shape, "shape"), &v_int(1))), { let v_shape = v_shape.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_shape, "shape"), &v_int(10000))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の形は 1 から 10000 までの整数で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_scale, "scale"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の尺度は 0 以上で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_result, py_bin_op("*", &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_gamma_shape"), &vec![py_call(&py_builtin("float"), &vec![cell_load(&v_shape, "shape")], &Vec::new())], &Vec::new()), &cell_load(&v_scale, "scale")));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_inverse_gamma")))) {
        cell_store(&v_shape, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("形")], &Vec::new()));
        cell_store(&v_scale, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("尺度")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<=", &cell_load(&v_shape, "shape"), &v_int(0))), { let v_scale = v_scale.clone(); move || v_bool(py_compare_op("<", &cell_load(&v_scale, "scale"), &v_int(0))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の形は正、尺度は 0 以上で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_drawn, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_gamma_shape"), &vec![cell_load(&v_shape, "shape")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_drawn, "drawn"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
        }
        cell_store(&v_result, py_bin_op("/", &cell_load(&v_scale, "scale"), &cell_load(&v_drawn, "drawn")));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_lomax")))) {
        cell_store(&v_shape, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("形")], &Vec::new()));
        cell_store(&v_scale, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("尺度")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<=", &cell_load(&v_shape, "shape"), &v_int(0))), { let v_scale = v_scale.clone(); move || v_bool(py_compare_op("<", &cell_load(&v_scale, "scale"), &v_int(0))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の形は正、尺度は 0 以上で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_result, py_bin_op("*", &cell_load(&v_scale, "scale"), &py_bin_op("-", &py_bin_op("**", &py_bin_op("-", &v_float(1.0), &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new())), &py_bin_op("/", &py_unary("-", &v_float(1.0)), &cell_load(&v_shape, "shape"))), &v_float(1.0))));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_hypsecant")))) {
        cell_store(&v_location, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("位置")], &Vec::new()));
        cell_store(&v_scale, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("尺度")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_scale, "scale"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の尺度は 0 以上で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_unit, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()));
        while py_truthy(&v_bool(py_eq(&cell_load(&v_unit, "unit"), &v_int(0)))) {
            let t49_code = py_run_loop_body({ let v_unit = v_unit.clone(); let v_self = v_self.clone(); move || {
    cell_store(&v_unit, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()));
} });
            if t49_code == 1 { break; }
        }
        cell_store(&v_result, py_bin_op("+", &cell_load(&v_location, "location"), &py_bin_op("*", &py_bin_op("*", &cell_load(&v_scale, "scale"), &py_bin_op("/", &v_float(2.0), &py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "pi"))), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log"), &vec![py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "tan"), &vec![py_bin_op("*", &py_bin_op("/", &py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "pi"), &v_float(2.0)), &cell_load(&v_unit, "unit"))], &Vec::new())], &Vec::new()))));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_half_logistic")))) {
        cell_store(&v_scale, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("尺度")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_scale, "scale"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の尺度は 0 以上で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_unit, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()));
        cell_store(&v_result, py_bin_op("*", &cell_load(&v_scale, "scale"), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log"), &vec![py_bin_op("/", &py_bin_op("+", &v_float(1.0), &cell_load(&v_unit, "unit")), &py_bin_op("-", &v_float(1.0), &cell_load(&v_unit, "unit")))], &Vec::new())));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_reciprocal")))) {
        cell_store(&v_low, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("下限")], &Vec::new()));
        cell_store(&v_high, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("上限")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<=", &cell_load(&v_low, "low"), &v_int(0))), { let v_low = v_low.clone(); let v_high = v_high.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_low, "low"), &cell_load(&v_high, "high"))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " は 0 より大きい下限から 上限までで書いてください"]))], &Vec::new()));
        }
        cell_store(&v_unit, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_low, "low"), &cell_load(&v_high, "high")))) {
            signal_return(cell_load(&v_low, "low"));
        }
        cell_store(&v_result, py_bin_op("*", &cell_load(&v_low, "low"), &py_bin_op("**", &py_bin_op("/", &cell_load(&v_high, "high"), &cell_load(&v_low, "low")), &cell_load(&v_unit, "unit"))));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(py_call(&py_builtin("min"), &vec![cell_load(&v_high, "high"), py_call(&py_builtin("max"), &vec![cell_load(&v_low, "low"), cell_load(&v_result, "result")], &Vec::new())], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_skellam")))) {
        cell_store(&v_first_mean, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("1 つ目の平均")], &Vec::new()));
        cell_store(&v_second_mean, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("2 つ目の平均")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_first_mean, "first_mean"), &v_int(0))), { let v_first_mean = v_first_mean.clone(); let v_second_mean = v_second_mean.clone(); move || py_or(&v_bool(py_compare_op(">", &cell_load(&v_first_mean, "first_mean"), &v_int(100))), { let v_second_mean = v_second_mean.clone(); move || py_or(&v_bool(py_compare_op("<", &cell_load(&v_second_mean, "second_mean"), &v_int(0))), { let v_second_mean = v_second_mean.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_second_mean, "second_mean"), &v_int(100))) }) }) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の平均はどちらも 0 から 100 までで書いてください"]))], &Vec::new()));
        }
        signal_return(py_bin_op("-", &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_poisson_count"), &vec![cell_load(&v_first_mean, "first_mean")], &Vec::new()), &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_poisson_count"), &vec![cell_load(&v_second_mean, "second_mean")], &Vec::new())));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_sibuya")))) {
        cell_store(&v_theta, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("θ")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<=", &cell_load(&v_theta, "theta"), &v_int(0))), { let v_theta = v_theta.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_theta, "theta"), &v_int(1))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の θ は 0 より大きく 1 以下で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_unit, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()));
        cell_store(&v_term, cell_load(&v_theta, "theta"));
        cell_store(&v_total, cell_load(&v_term, "term"));
        cell_store(&v_value, v_int(1));
        while py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_unit, "unit"), &cell_load(&v_total, "total")))) {
            let t51_code = py_run_loop_body({ let v_value = v_value.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_term = v_term.clone(); let v_theta = v_theta.clone(); let v_total = v_total.clone(); move || {
    cell_store(&v_value, py_aug_assign("+", &cell_load(&v_value, "value"), &v_int(1)));
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_value, "value"), &v_int(10000000)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
    }
    cell_store(&v_term, py_aug_assign("*", &cell_load(&v_term, "term"), &py_bin_op("/", &py_bin_op("-", &py_bin_op("-", &cell_load(&v_value, "value"), &v_int(1)), &cell_load(&v_theta, "theta")), &cell_load(&v_value, "value"))));
    cell_store(&v_total, py_aug_assign("+", &cell_load(&v_total, "total"), &cell_load(&v_term, "term")));
} });
            if t51_code == 1 { break; }
        }
        signal_return(cell_load(&v_value, "value"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_chi")))) {
        cell_store(&v_degrees, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("自由度")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_degrees, "degrees"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の自由度は正の数値で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_result, py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "sqrt"), &vec![py_bin_op("*", &v_float(2.0), &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_gamma_shape"), &vec![py_bin_op("/", &cell_load(&v_degrees, "degrees"), &v_float(2.0))], &Vec::new()))], &Vec::new()));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_log_logistic")))) {
        cell_store(&v_shape, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("形")], &Vec::new()));
        cell_store(&v_scale, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("尺度")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<=", &cell_load(&v_shape, "shape"), &v_int(0))), { let v_scale = v_scale.clone(); move || v_bool(py_compare_op("<", &cell_load(&v_scale, "scale"), &v_int(0))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の形は正、尺度は 0 以上で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_unit, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()));
        while py_truthy(&v_bool(py_eq(&cell_load(&v_unit, "unit"), &v_int(0)))) {
            let t53_code = py_run_loop_body({ let v_unit = v_unit.clone(); let v_self = v_self.clone(); move || {
    cell_store(&v_unit, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()));
} });
            if t53_code == 1 { break; }
        }
        cell_store(&v_result, py_bin_op("*", &cell_load(&v_scale, "scale"), &py_bin_op("**", &py_bin_op("/", &cell_load(&v_unit, "unit"), &py_bin_op("-", &v_float(1.0), &cell_load(&v_unit, "unit"))), &py_bin_op("/", &v_float(1.0), &cell_load(&v_shape, "shape")))));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_birnbaum_saunders")))) {
        cell_store(&v_shape, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("形")], &Vec::new()));
        cell_store(&v_scale, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("尺度")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<=", &cell_load(&v_shape, "shape"), &v_int(0))), { let v_scale = v_scale.clone(); move || v_bool(py_compare_op("<", &cell_load(&v_scale, "scale"), &v_int(0))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の形は正、尺度は 0 以上で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_half, py_bin_op("/", &py_bin_op("*", &cell_load(&v_shape, "shape"), &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_standard_normal"), &Vec::new(), &Vec::new())), &v_float(2.0)));
        cell_store(&v_result, py_bin_op("*", &cell_load(&v_scale, "scale"), &py_bin_op("**", &py_bin_op("+", &cell_load(&v_half, "half"), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "sqrt"), &vec![py_bin_op("+", &py_bin_op("**", &cell_load(&v_half, "half"), &v_int(2)), &v_float(1.0))], &Vec::new())), &v_int(2))));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_raised_cosine")))) {
        cell_store(&v_location, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("位置")], &Vec::new()));
        cell_store(&v_scale, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("尺度")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_scale, "scale"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の尺度は 0 以上で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_unit, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_scale, "scale"), &v_int(0)))) {
            signal_return(cell_load(&v_location, "location"));
        }
        cell_store(&v_lower, py_unary("-", &v_float(1.0)));
        cell_store(&v_upper, v_float(1.0));
        let t54_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(100)], &Vec::new()));
        loop {
            let Some(t56_item) = py_iter_next(&t54_iter) else { break; };
            cell_store(&v__, t56_item);
            let t57_code = py_run_loop_body({ let v_middle = v_middle.clone(); let v_lower = v_lower.clone(); let v_upper = v_upper.clone(); let v_cdf = v_cdf.clone(); let v_unit = v_unit.clone(); move || {
    cell_store(&v_middle, py_bin_op("/", &py_bin_op("+", &cell_load(&v_lower, "lower"), &cell_load(&v_upper, "upper")), &v_float(2.0)));
    cell_store(&v_cdf, py_bin_op("*", &v_float(0.5), &py_bin_op("+", &py_bin_op("+", &v_float(1.0), &cell_load(&v_middle, "middle")), &py_bin_op("/", &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "sin"), &vec![py_bin_op("*", &py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "pi"), &cell_load(&v_middle, "middle"))], &Vec::new()), &py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "pi")))));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_cdf, "cdf"), &cell_load(&v_unit, "unit")))) {
        cell_store(&v_lower, cell_load(&v_middle, "middle"));
    } else {
        cell_store(&v_upper, cell_load(&v_middle, "middle"));
    }
} });
            if t57_code == 1 { break; }
        }
        cell_store(&v_result, py_bin_op("+", &cell_load(&v_location, "location"), &py_bin_op("/", &py_bin_op("*", &cell_load(&v_scale, "scale"), &py_bin_op("+", &cell_load(&v_lower, "lower"), &cell_load(&v_upper, "upper"))), &v_float(2.0))));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(py_call(&py_builtin("max"), &vec![py_bin_op("-", &cell_load(&v_location, "location"), &cell_load(&v_scale, "scale")), py_call(&py_builtin("min"), &vec![py_bin_op("+", &cell_load(&v_location, "location"), &cell_load(&v_scale, "scale")), cell_load(&v_result, "result")], &Vec::new())], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_continuous_bernoulli")))) {
        cell_store(&v_probability, py_call(&py_attr(&cell_load(&v_self, "self"), "_probability"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_unit, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_probability, "probability"), &v_int(0)))) {
            signal_return(v_float(0.0));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_probability, "probability"), &v_int(1)))) {
            signal_return(v_float(1.0));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_probability, "probability"), &v_float(0.5)))) {
            signal_return(cell_load(&v_unit, "unit"));
        }
        cell_store(&v_result, py_bin_op("/", &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log"), &vec![py_bin_op("+", &v_float(1.0), &py_bin_op("/", &py_bin_op("*", &cell_load(&v_unit, "unit"), &py_bin_op("-", &py_bin_op("*", &v_float(2.0), &cell_load(&v_probability, "probability")), &v_float(1.0))), &py_bin_op("-", &v_float(1.0), &cell_load(&v_probability, "probability"))))], &Vec::new()), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log"), &vec![py_bin_op("/", &cell_load(&v_probability, "probability"), &py_bin_op("-", &v_float(1.0), &cell_load(&v_probability, "probability")))], &Vec::new())));
        signal_return(py_call(&py_builtin("max"), &vec![v_float(0.0), py_call(&py_builtin("min"), &vec![v_float(1.0), cell_load(&v_result, "result")], &Vec::new())], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("random_irwin_hall"), v_str("random_bates")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_count, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("個数")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(1))), { let v_count = v_count.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_count, "count"), &v_int(10000))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の個数は 1 から 10000 までの整数で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_total, py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "fsum"), &vec![{ let v_count = v_count.clone(); let v_self = v_self.clone(); {
    let v__ = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_count, "count")], &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t58_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v__ = v__.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t58_pull = t58_pull.clone(); let v_count = v_count.clone(); let v_self = v_self.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t59_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t59_item) = t59_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v__, t59_item);
                return Some(py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()));
            }
        }
        _ => None,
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
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_bates")))) {
            signal_return(py_bin_op("/", &cell_load(&v_total, "total"), &cell_load(&v_count, "count")));
        }
        signal_return(cell_load(&v_total, "total"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_poisson_binomial")))) {
        cell_store(&v_probabilities, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_list"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_probabilities, "probabilities")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の確率は空でないリストで書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_probabilities, "probabilities")], &Vec::new()), &v_int(1000000)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の確率は 1000000 個までで書いてください"]))], &Vec::new()));
        }
        cell_store(&v_checked, { let v_probabilities = v_probabilities.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); {
    let v_probability = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t60_iter = py_iterate(&cell_load(&v_probabilities, "probabilities"));
    loop {
        let Some(t61_item) = py_iter_next(&t60_iter) else { break; };
        cell_store(&v_probability, t61_item);
        items.push(py_call(&py_attr(&cell_load(&v_self, "self"), "_probability"), &vec![cell_load(&v_probability, "probability"), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    }
    v_list(items)
} });
        signal_return(py_call(&py_builtin("sum"), &vec![{ let v_checked = v_checked.clone(); let v_self = v_self.clone(); {
    let v_probability = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_checked, "checked")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t62_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_probability = v_probability.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t62_pull = t62_pull.clone(); let v_checked = v_checked.clone(); let v_self = v_self.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t63_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t63_item) = t63_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_probability, t63_item);
                if !(py_truthy(&v_bool(py_compare_op("<", &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()), &cell_load(&v_probability, "probability"))))) { continue; }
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
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_exponential_power")))) {
        cell_store(&v_shape, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("形")], &Vec::new()));
        cell_store(&v_scale, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("尺度")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<=", &cell_load(&v_shape, "shape"), &v_int(0))), { let v_scale = v_scale.clone(); move || v_bool(py_compare_op("<", &cell_load(&v_scale, "scale"), &v_int(0))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の形は正、尺度は 0 以上で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_magnitude, py_bin_op("*", &cell_load(&v_scale, "scale"), &py_bin_op("**", &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_gamma_shape"), &vec![py_bin_op("/", &v_float(1.0), &cell_load(&v_shape, "shape"))], &Vec::new()), &py_bin_op("/", &v_float(1.0), &cell_load(&v_shape, "shape")))));
        if py_truthy(&v_bool(py_compare_op("<", &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()), &v_float(0.5)))) {
            cell_store(&v_magnitude, py_unary("-", &cell_load(&v_magnitude, "magnitude")));
        }
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite"), &vec![cell_load(&v_magnitude, "magnitude")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_magnitude, "magnitude"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_moyal")))) {
        cell_store(&v_location, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("位置")], &Vec::new()));
        cell_store(&v_scale, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("尺度")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_scale, "scale"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の尺度は 0 以上で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_unit, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()));
        while py_truthy(&v_bool(py_eq(&cell_load(&v_unit, "unit"), &v_int(0)))) {
            let t65_code = py_run_loop_body({ let v_unit = v_unit.clone(); let v_self = v_self.clone(); move || {
    cell_store(&v_unit, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()));
} });
            if t65_code == 1 { break; }
        }
        cell_store(&v_result, py_bin_op("-", &cell_load(&v_location, "location"), &py_bin_op("*", &cell_load(&v_scale, "scale"), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log"), &vec![py_bin_op("*", &py_unary("-", &v_float(2.0)), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log"), &vec![cell_load(&v_unit, "unit")], &Vec::new()))], &Vec::new()))));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_asymmetric_laplace")))) {
        cell_store(&v_location, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("位置")], &Vec::new()));
        cell_store(&v_scale, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("尺度")], &Vec::new()));
        cell_store(&v_skew, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("偏り")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_scale, "scale"), &v_int(0))), { let v_skew = v_skew.clone(); move || v_bool(py_compare_op("<=", &cell_load(&v_skew, "skew"), &v_int(0))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の尺度は 0 以上、偏りは正の数値で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_first, py_unary("-", &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log"), &vec![py_bin_op("-", &v_float(1.0), &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()))], &Vec::new())));
        cell_store(&v_second, py_unary("-", &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log"), &vec![py_bin_op("-", &v_float(1.0), &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()))], &Vec::new())));
        cell_store(&v_result, py_bin_op("+", &cell_load(&v_location, "location"), &py_bin_op("*", &cell_load(&v_scale, "scale"), &py_bin_op("-", &py_bin_op("/", &cell_load(&v_first, "first"), &cell_load(&v_skew, "skew")), &py_bin_op("*", &cell_load(&v_skew, "skew"), &cell_load(&v_second, "second"))))));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_hermite")))) {
        cell_store(&v_first_mean, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("1 つ目の平均")], &Vec::new()));
        cell_store(&v_second_mean, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("2 つ目の平均")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_first_mean, "first_mean"), &v_int(0))), { let v_first_mean = v_first_mean.clone(); let v_second_mean = v_second_mean.clone(); move || py_or(&v_bool(py_compare_op(">", &cell_load(&v_first_mean, "first_mean"), &v_int(100))), { let v_second_mean = v_second_mean.clone(); move || py_or(&v_bool(py_compare_op("<", &cell_load(&v_second_mean, "second_mean"), &v_int(0))), { let v_second_mean = v_second_mean.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_second_mean, "second_mean"), &v_int(100))) }) }) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の平均はどちらも 0 から 100 までで書いてください"]))], &Vec::new()));
        }
        signal_return(py_bin_op("+", &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_poisson_count"), &vec![cell_load(&v_first_mean, "first_mean")], &Vec::new()), &py_bin_op("*", &v_int(2), &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_poisson_count"), &vec![cell_load(&v_second_mean, "second_mean")], &Vec::new()))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_polya_aeppli")))) {
        cell_store(&v_average, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("平均")], &Vec::new()));
        cell_store(&v_probability, py_call(&py_attr(&cell_load(&v_self, "self"), "_probability"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_average, "average"), &v_int(0))), { let v_average = v_average.clone(); let v_probability = v_probability.clone(); move || py_or(&v_bool(py_compare_op(">", &cell_load(&v_average, "average"), &v_int(100))), { let v_probability = v_probability.clone(); move || v_bool(py_eq(&cell_load(&v_probability, "probability"), &v_int(0))) }) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の平均は 0 から 100 まで、確率は 0 より大きく 1 以下で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_total, v_int(0));
        let t66_iter = py_iterate(&py_call(&py_builtin("range"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_random_poisson_count"), &vec![cell_load(&v_average, "average")], &Vec::new())], &Vec::new()));
        loop {
            let Some(t68_item) = py_iter_next(&t66_iter) else { break; };
            cell_store(&v__, t68_item);
            let t69_code = py_run_loop_body({ let v_size = v_size.clone(); let v_self = v_self.clone(); let v_probability = v_probability.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_total = v_total.clone(); move || {
    cell_store(&v_size, v_int(1));
    while py_truthy(&v_bool(py_compare_op(">=", &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()), &cell_load(&v_probability, "probability")))) {
        let t71_code = py_run_loop_body({ let v_size = v_size.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    cell_store(&v_size, py_aug_assign("+", &cell_load(&v_size, "size"), &v_int(1)));
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_size, "size"), &v_int(10000000)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
    }
} });
        if t71_code == 1 { break; }
    }
    cell_store(&v_total, py_aug_assign("+", &cell_load(&v_total, "total"), &cell_load(&v_size, "size")));
} });
            if t69_code == 1 { break; }
        }
        signal_return(cell_load(&v_total, "total"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_neyman_type_a")))) {
        cell_store(&v_average, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("平均")], &Vec::new()));
        cell_store(&v_inner, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("内側の平均")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_average, "average"), &v_int(0))), { let v_average = v_average.clone(); let v_inner = v_inner.clone(); move || py_or(&v_bool(py_compare_op(">", &cell_load(&v_average, "average"), &v_int(100))), { let v_inner = v_inner.clone(); move || py_or(&v_bool(py_compare_op("<", &cell_load(&v_inner, "inner"), &v_int(0))), { let v_inner = v_inner.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_inner, "inner"), &v_int(100))) }) }) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の平均と内側の平均はどちらも 0 から 100 までで書いてください"]))], &Vec::new()));
        }
        signal_return(py_call(&py_builtin("sum"), &vec![{ let v_self = v_self.clone(); let v_average = v_average.clone(); let v_inner = v_inner.clone(); {
    let v__ = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("range"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_random_poisson_count"), &vec![cell_load(&v_average, "average")], &Vec::new())], &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t72_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v__ = v__.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t72_pull = t72_pull.clone(); let v_self = v_self.clone(); let v_average = v_average.clone(); let v_inner = v_inner.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t73_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t73_item) = t73_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v__, t73_item);
                return Some(py_call(&py_attr(&cell_load(&v_self, "self"), "_random_poisson_count"), &vec![cell_load(&v_inner, "inner")], &Vec::new()));
            }
        }
        _ => None,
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
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_discrete_uniform")))) {
        cell_store(&v_low, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("下限")], &Vec::new()));
        cell_store(&v_high, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("上限")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_low, "low"), &cell_load(&v_high, "high")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の下限は上限以下で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_compare_op(">=", &py_bin_op("-", &cell_load(&v_high, "high"), &cell_load(&v_low, "low")), &py_bin_op("<<", &v_int(1), &v_int(64))))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の範囲が大きすぎます"]))], &Vec::new()));
        }
        signal_return(py_bin_op("+", &cell_load(&v_low, "low"), &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_below"), &vec![py_bin_op("+", &py_bin_op("-", &cell_load(&v_high, "high"), &cell_load(&v_low, "low")), &v_int(1))], &Vec::new())));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_truncated_exponential")))) {
        cell_store(&v_rate, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("率")], &Vec::new()));
        cell_store(&v_low, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("下限")], &Vec::new()));
        cell_store(&v_high, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("上限")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_rate, "rate"), &v_int(0))), { let v_low = v_low.clone(); let v_high = v_high.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_low, "low"), &cell_load(&v_high, "high"))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の率は 0 以上、下限は上限以下で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_unit, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()));
        cell_store(&v_width, py_bin_op("-", &cell_load(&v_high, "high"), &cell_load(&v_low, "low")));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite"), &vec![cell_load(&v_width, "width")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の範囲が大きすぎます"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_width, "width"), &v_int(0)))) {
            signal_return(cell_load(&v_low, "low"));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_rate, "rate"), &v_int(0)))) {
            cell_store(&v_result, py_bin_op("+", &cell_load(&v_low, "low"), &py_bin_op("*", &cell_load(&v_width, "width"), &cell_load(&v_unit, "unit"))));
        } else {
            cell_store(&v_span, py_unary("-", &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "expm1"), &vec![py_bin_op("*", &py_unary("-", &cell_load(&v_rate, "rate")), &cell_load(&v_width, "width"))], &Vec::new())));
            cell_store(&v_result, py_bin_op("-", &cell_load(&v_low, "low"), &py_bin_op("/", &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log1p"), &vec![py_bin_op("*", &py_unary("-", &cell_load(&v_unit, "unit")), &cell_load(&v_span, "span"))], &Vec::new()), &cell_load(&v_rate, "rate"))));
        }
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(py_call(&py_builtin("max"), &vec![cell_load(&v_low, "low"), py_call(&py_builtin("min"), &vec![cell_load(&v_high, "high"), cell_load(&v_result, "result")], &Vec::new())], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_lindley")))) {
        cell_store(&v_rate, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("率")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_rate, "rate"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の率は正の数値で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_compare_op("<", &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()), &py_bin_op("/", &cell_load(&v_rate, "rate"), &py_bin_op("+", &v_float(1.0), &cell_load(&v_rate, "rate")))))) {
            cell_store(&v_result, py_bin_op("/", &py_unary("-", &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log"), &vec![py_bin_op("-", &v_float(1.0), &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()))], &Vec::new())), &cell_load(&v_rate, "rate")));
        } else {
            cell_store(&v_result, py_bin_op("/", &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_gamma_shape"), &vec![v_float(2.0)], &Vec::new()), &cell_load(&v_rate, "rate")));
        }
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_pert")))) {
        cell_store(&v_low, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("下限")], &Vec::new()));
        cell_store(&v_mode, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("最頻値")], &Vec::new()));
        cell_store(&v_high, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("上限")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op(">", &cell_load(&v_low, "low"), &cell_load(&v_mode, "mode"))), { let v_mode = v_mode.clone(); let v_high = v_high.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_mode, "mode"), &cell_load(&v_high, "high"))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " は下限 <= 最頻値 <= 上限で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_width, py_bin_op("-", &cell_load(&v_high, "high"), &cell_load(&v_low, "low")));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite"), &vec![cell_load(&v_width, "width")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の範囲が大きすぎます"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_width, "width"), &v_int(0)))) {
            let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new());
            signal_return(cell_load(&v_low, "low"));
        }
        cell_store(&v_first_shape, py_bin_op("+", &v_float(1.0), &py_bin_op("/", &py_bin_op("*", &v_float(4.0), &py_bin_op("-", &cell_load(&v_mode, "mode"), &cell_load(&v_low, "low"))), &cell_load(&v_width, "width"))));
        cell_store(&v_second_shape, py_bin_op("+", &v_float(1.0), &py_bin_op("/", &py_bin_op("*", &v_float(4.0), &py_bin_op("-", &cell_load(&v_high, "high"), &cell_load(&v_mode, "mode"))), &cell_load(&v_width, "width"))));
        cell_store(&v_first, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_gamma_shape"), &vec![cell_load(&v_first_shape, "first_shape")], &Vec::new()));
        cell_store(&v_second, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_gamma_shape"), &vec![cell_load(&v_second_shape, "second_shape")], &Vec::new()));
        cell_store(&v_total, py_bin_op("+", &cell_load(&v_first, "first"), &cell_load(&v_second, "second")));
        if py_truthy(&py_or(&v_bool(py_compare_op("<=", &cell_load(&v_total, "total"), &v_int(0))), { let v_total = v_total.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite"), &vec![cell_load(&v_total, "total")], &Vec::new()))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
        }
        cell_store(&v_result, py_bin_op("+", &cell_load(&v_low, "low"), &py_bin_op("/", &py_bin_op("*", &cell_load(&v_width, "width"), &cell_load(&v_first, "first")), &cell_load(&v_total, "total"))));
        signal_return(py_call(&py_builtin("max"), &vec![cell_load(&v_low, "low"), py_call(&py_builtin("min"), &vec![cell_load(&v_high, "high"), cell_load(&v_result, "result")], &Vec::new())], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_trapezoidal")))) {
        cell_store(&v_low, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("下限")], &Vec::new()));
        cell_store(&v_left_mode, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("左の最頻値")], &Vec::new()));
        cell_store(&v_right_mode, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("右の最頻値")], &Vec::new()));
        cell_store(&v_high, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(3)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("上限")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op(">", &cell_load(&v_low, "low"), &cell_load(&v_left_mode, "left_mode"))), { let v_left_mode = v_left_mode.clone(); let v_right_mode = v_right_mode.clone(); let v_high = v_high.clone(); move || py_or(&v_bool(py_compare_op(">", &cell_load(&v_left_mode, "left_mode"), &cell_load(&v_right_mode, "right_mode"))), { let v_right_mode = v_right_mode.clone(); let v_high = v_high.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_right_mode, "right_mode"), &cell_load(&v_high, "high"))) }) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " は下限 <= 左の最頻値 <= 右の最頻値 <= 上限で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_width, py_bin_op("-", &cell_load(&v_high, "high"), &cell_load(&v_low, "low")));
        cell_store(&v_flat, py_bin_op("-", &cell_load(&v_right_mode, "right_mode"), &cell_load(&v_left_mode, "left_mode")));
        if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite"), &vec![cell_load(&v_width, "width")], &Vec::new()))), { let v_flat = v_flat.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite"), &vec![cell_load(&v_flat, "flat")], &Vec::new()))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の範囲が大きすぎます"]))], &Vec::new()));
        }
        cell_store(&v_unit, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_width, "width"), &v_int(0)))) {
            signal_return(cell_load(&v_low, "low"));
        }
        cell_store(&v_height, py_bin_op("/", &v_float(2.0), &py_bin_op("+", &cell_load(&v_width, "width"), &cell_load(&v_flat, "flat"))));
        cell_store(&v_left_area, py_bin_op("/", &py_bin_op("*", &py_bin_op("-", &cell_load(&v_left_mode, "left_mode"), &cell_load(&v_low, "low")), &cell_load(&v_height, "height")), &v_float(2.0)));
        cell_store(&v_flat_area, py_bin_op("*", &cell_load(&v_flat, "flat"), &cell_load(&v_height, "height")));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_unit, "unit"), &cell_load(&v_left_area, "left_area")))) {
            cell_store(&v_result, py_bin_op("+", &cell_load(&v_low, "low"), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "sqrt"), &vec![py_bin_op("/", &py_bin_op("*", &py_bin_op("*", &v_float(2.0), &cell_load(&v_unit, "unit")), &py_bin_op("-", &cell_load(&v_left_mode, "left_mode"), &cell_load(&v_low, "low"))), &cell_load(&v_height, "height"))], &Vec::new())));
        } else {
            if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_unit, "unit"), &py_bin_op("+", &cell_load(&v_left_area, "left_area"), &cell_load(&v_flat_area, "flat_area"))))) {
                cell_store(&v_result, py_bin_op("+", &cell_load(&v_left_mode, "left_mode"), &py_bin_op("/", &py_bin_op("-", &cell_load(&v_unit, "unit"), &cell_load(&v_left_area, "left_area")), &cell_load(&v_height, "height"))));
            } else {
                cell_store(&v_result, py_bin_op("-", &cell_load(&v_high, "high"), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "sqrt"), &vec![py_bin_op("/", &py_bin_op("*", &py_bin_op("*", &v_float(2.0), &py_bin_op("-", &v_float(1.0), &cell_load(&v_unit, "unit"))), &py_bin_op("-", &cell_load(&v_high, "high"), &cell_load(&v_right_mode, "right_mode"))), &cell_load(&v_height, "height"))], &Vec::new())));
            }
        }
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(py_call(&py_builtin("max"), &vec![cell_load(&v_low, "low"), py_call(&py_builtin("min"), &vec![cell_load(&v_high, "high"), cell_load(&v_result, "result")], &Vec::new())], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_benford")))) {
        cell_store(&v_unit, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()));
        cell_store(&v_running, v_float(0.0));
        let t74_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(1), v_int(10)], &Vec::new()));
        loop {
            let Some(t76_item) = py_iter_next(&t74_iter) else { break; };
            cell_store(&v_digit, t76_item);
            let t77_code = py_run_loop_body({ let v_running = v_running.clone(); let v_digit = v_digit.clone(); let v_unit = v_unit.clone(); move || {
    cell_store(&v_running, py_aug_assign("+", &cell_load(&v_running, "running"), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log10"), &vec![py_bin_op("+", &v_float(1.0), &py_bin_op("/", &v_float(1.0), &cell_load(&v_digit, "digit")))], &Vec::new())));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_unit, "unit"), &cell_load(&v_running, "running")))) {
        signal_return(cell_load(&v_digit, "digit"));
    }
} });
            if t77_code == 1 { break; }
        }
        signal_return(v_int(9));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_discrete_weibull")))) {
        cell_store(&v_survival, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("残る割合")], &Vec::new()));
        cell_store(&v_shape, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("形")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_survival, "survival"), &v_int(0))), { let v_survival = v_survival.clone(); let v_shape = v_shape.clone(); move || py_or(&v_bool(py_compare_op(">=", &cell_load(&v_survival, "survival"), &v_int(1))), { let v_shape = v_shape.clone(); move || v_bool(py_compare_op("<=", &cell_load(&v_shape, "shape"), &v_int(0))) }) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の残る割合は 0 以上 1 未満、形は正の数値で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_unit, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_survival, "survival"), &v_int(0)))) {
            signal_return(v_int(0));
        }
        let t79_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_drawn = v_drawn.clone(); let v_unit = v_unit.clone(); let v_survival = v_survival.clone(); let v_shape = v_shape.clone(); move || {
    cell_store(&v_drawn, py_bin_op("**", &py_bin_op("/", &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log"), &vec![py_bin_op("-", &v_float(1.0), &cell_load(&v_unit, "unit"))], &Vec::new()), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log"), &vec![cell_load(&v_survival, "survival")], &Vec::new())), &py_bin_op("/", &v_float(1.0), &cell_load(&v_shape, "shape"))));
} }));
        match t79_result {
            Ok(()) => {}
            Err(t80_exc) => {
                let t80_exc = match t80_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t81_matched = false;
                if !t81_matched && py_exc_matches(&t80_exc, &py_builtin("OverflowError")) {
                    t81_matched = true;
                    py_current_exc_push(t80_exc.clone());
                    let t82_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t82_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t81_matched {
                    py_raise_value(t80_exc);
                }
            }
        }
        if py_truthy(&py_or(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite"), &vec![cell_load(&v_drawn, "drawn")], &Vec::new()))), { let v_drawn = v_drawn.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_drawn, "drawn"), &v_int(10000000))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(py_call(&py_builtin("int"), &vec![py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "floor"), &vec![cell_load(&v_drawn, "drawn")], &Vec::new())], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_discrete_laplace")))) {
        cell_store(&v_probability, py_call(&py_attr(&cell_load(&v_self, "self"), "_probability"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_probability, "probability"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の確率は 0 より大きく書いてください"]))], &Vec::new()));
        }
        cell_store(&v_counts, v_list(vec![]));
        let t83_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(2)], &Vec::new()));
        loop {
            let Some(t85_item) = py_iter_next(&t83_iter) else { break; };
            cell_store(&v__, t85_item);
            let t86_code = py_run_loop_body({ let v_unit = v_unit.clone(); let v_self = v_self.clone(); let v_probability = v_probability.clone(); let v_counts = v_counts.clone(); let v_drawn = v_drawn.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    cell_store(&v_unit, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_probability, "probability"), &v_int(1)))) {
        let _ = py_call(&py_attr(&cell_load(&v_counts, "counts"), "append"), &vec![v_int(0)], &Vec::new());
    } else {
        cell_store(&v_drawn, py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "floor"), &vec![py_bin_op("/", &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log"), &vec![py_bin_op("-", &v_float(1.0), &cell_load(&v_unit, "unit"))], &Vec::new()), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log"), &vec![py_bin_op("-", &v_float(1.0), &cell_load(&v_probability, "probability"))], &Vec::new()))], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_drawn, "drawn"), &v_int(10000000)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
        }
        let _ = py_call(&py_attr(&cell_load(&v_counts, "counts"), "append"), &vec![py_call(&py_builtin("int"), &vec![cell_load(&v_drawn, "drawn")], &Vec::new())], &Vec::new());
    }
} });
            if t86_code == 1 { break; }
        }
        signal_return(py_bin_op("-", &py_subscript(&cell_load(&v_counts, "counts"), &v_int(0)), &py_subscript(&cell_load(&v_counts, "counts"), &v_int(1))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_folded_normal")))) {
        cell_store(&v_mean, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("平均")], &Vec::new()));
        cell_store(&v_deviation, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("標準偏差")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_deviation, "deviation"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の標準偏差は 0 以上で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_result, py_call(&py_builtin("abs"), &vec![py_bin_op("+", &cell_load(&v_mean, "mean"), &py_bin_op("*", &cell_load(&v_deviation, "deviation"), &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_standard_normal"), &Vec::new(), &Vec::new())))], &Vec::new()));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_truncated_laplace")))) {
        cell_store(&v_location, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("位置")], &Vec::new()));
        cell_store(&v_scale, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("尺度")], &Vec::new()));
        cell_store(&v_low, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("下限")], &Vec::new()));
        cell_store(&v_high, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(3)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("上限")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_scale, "scale"), &v_int(0))), { let v_low = v_low.clone(); let v_high = v_high.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_low, "low"), &cell_load(&v_high, "high"))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の尺度は 0 以上、下限は上限以下で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_width, py_bin_op("-", &cell_load(&v_high, "high"), &cell_load(&v_low, "low")));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite"), &vec![cell_load(&v_width, "width")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の範囲が大きすぎます"]))], &Vec::new()));
        }
        cell_store(&v_unit, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_width, "width"), &v_int(0)))) {
            signal_return(cell_load(&v_low, "low"));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_scale, "scale"), &v_int(0)))) {
            signal_return(py_call(&py_builtin("max"), &vec![cell_load(&v_low, "low"), py_call(&py_builtin("min"), &vec![cell_load(&v_high, "high"), cell_load(&v_location, "location")], &Vec::new())], &Vec::new()));
        }
        if py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_low, "low"), &cell_load(&v_location, "location")))) {
            cell_store(&v_span, py_unary("-", &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "expm1"), &vec![py_bin_op("/", &py_unary("-", &cell_load(&v_width, "width")), &cell_load(&v_scale, "scale"))], &Vec::new())));
            cell_store(&v_result, py_bin_op("-", &cell_load(&v_low, "low"), &py_bin_op("*", &cell_load(&v_scale, "scale"), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log1p"), &vec![py_bin_op("*", &py_unary("-", &cell_load(&v_unit, "unit")), &cell_load(&v_span, "span"))], &Vec::new()))));
        } else {
            if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_high, "high"), &cell_load(&v_location, "location")))) {
                cell_store(&v_span, py_unary("-", &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "expm1"), &vec![py_bin_op("/", &py_unary("-", &cell_load(&v_width, "width")), &cell_load(&v_scale, "scale"))], &Vec::new())));
                cell_store(&v_result, py_bin_op("+", &cell_load(&v_high, "high"), &py_bin_op("*", &cell_load(&v_scale, "scale"), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log1p"), &vec![py_bin_op("*", &py_unary("-", &cell_load(&v_unit, "unit")), &cell_load(&v_span, "span"))], &Vec::new()))));
            } else {
                cell_store(&v_lower, py_bin_op("*", &v_float(0.5), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "exp"), &vec![py_bin_op("/", &py_bin_op("-", &cell_load(&v_low, "low"), &cell_load(&v_location, "location")), &cell_load(&v_scale, "scale"))], &Vec::new())));
                cell_store(&v_upper, py_bin_op("-", &v_float(1.0), &py_bin_op("*", &v_float(0.5), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "exp"), &vec![py_bin_op("/", &py_unary("-", &py_bin_op("-", &cell_load(&v_high, "high"), &cell_load(&v_location, "location"))), &cell_load(&v_scale, "scale"))], &Vec::new()))));
                cell_store(&v_point, py_bin_op("+", &cell_load(&v_lower, "lower"), &py_bin_op("*", &cell_load(&v_unit, "unit"), &py_bin_op("-", &cell_load(&v_upper, "upper"), &cell_load(&v_lower, "lower")))));
                if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_point, "point"), &v_int(0)))) {
                    signal_return(cell_load(&v_low, "low"));
                }
                if py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_point, "point"), &v_int(1)))) {
                    signal_return(cell_load(&v_high, "high"));
                }
                if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_point, "point"), &v_float(0.5)))) {
                    cell_store(&v_result, py_bin_op("+", &cell_load(&v_location, "location"), &py_bin_op("*", &cell_load(&v_scale, "scale"), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log"), &vec![py_bin_op("*", &v_float(2.0), &cell_load(&v_point, "point"))], &Vec::new()))));
                } else {
                    cell_store(&v_result, py_bin_op("-", &cell_load(&v_location, "location"), &py_bin_op("*", &cell_load(&v_scale, "scale"), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log"), &vec![py_bin_op("*", &v_float(2.0), &py_bin_op("-", &v_float(1.0), &cell_load(&v_point, "point")))], &Vec::new()))));
                }
            }
        }
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(py_call(&py_builtin("max"), &vec![cell_load(&v_low, "low"), py_call(&py_builtin("min"), &vec![cell_load(&v_high, "high"), cell_load(&v_result, "result")], &Vec::new())], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_circular_uniform")))) {
        signal_return(py_bin_op("*", &py_bin_op("*", &v_float(2.0), &py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "pi")), &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new())));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_beta_geometric")))) {
        cell_store(&v_alpha, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("α")], &Vec::new()));
        cell_store(&v_beta, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("β")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<=", &cell_load(&v_alpha, "alpha"), &v_int(0))), { let v_beta = v_beta.clone(); move || v_bool(py_compare_op("<=", &cell_load(&v_beta, "beta"), &v_int(0))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の α と β は正の数値で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_first, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_gamma_shape"), &vec![cell_load(&v_alpha, "alpha")], &Vec::new()));
        cell_store(&v_second, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_gamma_shape"), &vec![cell_load(&v_beta, "beta")], &Vec::new()));
        cell_store(&v_total, py_bin_op("+", &cell_load(&v_first, "first"), &cell_load(&v_second, "second")));
        if py_truthy(&py_or(&v_bool(py_compare_op("<=", &cell_load(&v_total, "total"), &v_int(0))), { let v_total = v_total.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite"), &vec![cell_load(&v_total, "total")], &Vec::new()))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
        }
        cell_store(&v_probability, py_bin_op("/", &cell_load(&v_first, "first"), &cell_load(&v_total, "total")));
        cell_store(&v_unit, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()));
        if py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_probability, "probability"), &v_int(1)))) {
            signal_return(v_int(0));
        }
        if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_probability, "probability"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
        }
        cell_store(&v_drawn, py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "floor"), &vec![py_bin_op("/", &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log"), &vec![py_bin_op("-", &v_float(1.0), &cell_load(&v_unit, "unit"))], &Vec::new()), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log"), &vec![py_bin_op("-", &v_float(1.0), &cell_load(&v_probability, "probability"))], &Vec::new()))], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_drawn, "drawn"), &v_int(10000000)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(py_call(&py_builtin("int"), &vec![cell_load(&v_drawn, "drawn")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_exponential_logarithmic")))) {
        cell_store(&v_probability, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("確率")], &Vec::new()));
        cell_store(&v_rate, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("率")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_probability, "probability"), &v_int(0))), { let v_probability = v_probability.clone(); let v_rate = v_rate.clone(); move || py_or(&v_bool(py_compare_op(">=", &cell_load(&v_probability, "probability"), &v_int(1))), { let v_rate = v_rate.clone(); move || v_bool(py_compare_op("<=", &cell_load(&v_rate, "rate"), &v_int(0))) }) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の確率は 0 以上 1 未満、率は正の数値で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_unit, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_probability, "probability"), &v_int(0)))) {
            cell_store(&v_count, v_int(1));
        } else {
            cell_store(&v_factor, py_bin_op("/", &py_unary("-", &v_float(1.0)), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log1p"), &vec![py_unary("-", &cell_load(&v_probability, "probability"))], &Vec::new())));
            cell_store(&v_term, py_bin_op("*", &cell_load(&v_factor, "factor"), &cell_load(&v_probability, "probability")));
            cell_store(&v_running, cell_load(&v_term, "term"));
            cell_store(&v_count, v_int(1));
            while py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_unit, "unit"), &cell_load(&v_running, "running")))) {
                let t88_code = py_run_loop_body({ let v_count = v_count.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_term = v_term.clone(); let v_probability = v_probability.clone(); let v_running = v_running.clone(); move || {
    cell_store(&v_count, py_aug_assign("+", &cell_load(&v_count, "count"), &v_int(1)));
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_count, "count"), &v_int(1000000)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
    }
    cell_store(&v_term, py_aug_assign("*", &cell_load(&v_term, "term"), &py_bin_op("/", &py_bin_op("*", &cell_load(&v_probability, "probability"), &py_bin_op("-", &cell_load(&v_count, "count"), &v_int(1))), &cell_load(&v_count, "count"))));
    cell_store(&v_running, py_aug_assign("+", &cell_load(&v_running, "running"), &cell_load(&v_term, "term")));
} });
                if t88_code == 1 { break; }
            }
        }
        cell_store(&v_result, py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "fsum"), &vec![{ let v_count = v_count.clone(); let v_self = v_self.clone(); let v_rate = v_rate.clone(); {
    let v__ = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_count, "count")], &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t89_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v__ = v__.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t89_pull = t89_pull.clone(); let v_count = v_count.clone(); let v_self = v_self.clone(); let v_rate = v_rate.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t90_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t90_item) = t90_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v__, t90_item);
                return Some(py_bin_op("/", &py_unary("-", &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log"), &vec![py_bin_op("-", &v_float(1.0), &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()))], &Vec::new())), &cell_load(&v_rate, "rate")));
            }
        }
        _ => None,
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
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_galton_watson")))) {
        cell_store(&v_mean, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("平均")], &Vec::new()));
        cell_store(&v_generations, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("世代数")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_mean, "mean"), &v_int(0))), { let v_mean = v_mean.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_mean, "mean"), &v_int(100))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の平均は 0 から 100 までで書いてください"]))], &Vec::new()));
        }
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_generations, "generations"), &v_int(0))), { let v_generations = v_generations.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_generations, "generations"), &v_int(1000))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の世代数は 0 から 1000 までで書いてください"]))], &Vec::new()));
        }
        cell_store(&v_population, v_int(1));
        let t91_iter = py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_generations, "generations")], &Vec::new()));
        loop {
            let Some(t93_item) = py_iter_next(&t91_iter) else { break; };
            cell_store(&v__, t93_item);
            let t94_code = py_run_loop_body({ let v_population = v_population.clone(); let v_self = v_self.clone(); let v_mean = v_mean.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_population, "population"), &v_int(0)))) {
        signal_break();
    }
    cell_store(&v_population, py_call(&py_builtin("sum"), &vec![{ let v_population = v_population.clone(); let v_self = v_self.clone(); let v_mean = v_mean.clone(); {
    let v__ = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_population, "population")], &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t95_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v__ = v__.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t95_pull = t95_pull.clone(); let v_population = v_population.clone(); let v_self = v_self.clone(); let v_mean = v_mean.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t96_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t96_item) = t96_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v__, t96_item);
                return Some(py_call(&py_attr(&cell_load(&v_self, "self"), "_random_poisson_count"), &vec![cell_load(&v_mean, "mean")], &Vec::new()));
            }
        }
        _ => None,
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
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_population, "population"), &v_int(100000)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
    }
} });
            if t94_code == 1 { break; }
        }
        signal_return(cell_load(&v_population, "population"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_compound_poisson")))) {
        cell_store(&v_average, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("平均")], &Vec::new()));
        cell_store(&v_amount_mean, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("金額の平均")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_average, "average"), &v_int(0))), { let v_average = v_average.clone(); let v_amount_mean = v_amount_mean.clone(); move || py_or(&v_bool(py_compare_op(">", &cell_load(&v_average, "average"), &v_int(100))), { let v_amount_mean = v_amount_mean.clone(); move || v_bool(py_compare_op("<=", &cell_load(&v_amount_mean, "amount_mean"), &v_int(0))) }) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の平均は 0 から 100 まで、金額の平均は正の数値で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_count, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_poisson_count"), &vec![cell_load(&v_average, "average")], &Vec::new()));
        cell_store(&v_result, py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "fsum"), &vec![{ let v_count = v_count.clone(); let v_amount_mean = v_amount_mean.clone(); let v_self = v_self.clone(); {
    let v__ = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_count, "count")], &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t97_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v__ = v__.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t97_pull = t97_pull.clone(); let v_count = v_count.clone(); let v_amount_mean = v_amount_mean.clone(); let v_self = v_self.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t98_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t98_item) = t98_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v__, t98_item);
                return Some(py_bin_op("*", &py_unary("-", &cell_load(&v_amount_mean, "amount_mean")), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log"), &vec![py_bin_op("-", &v_float(1.0), &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()))], &Vec::new())));
            }
        }
        _ => None,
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
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_rounded_normal")))) {
        cell_store(&v_mean, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("平均")], &Vec::new()));
        cell_store(&v_deviation, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("標準偏差")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_deviation, "deviation"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の標準偏差は 0 以上で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_drawn, py_bin_op("+", &cell_load(&v_mean, "mean"), &py_bin_op("*", &cell_load(&v_deviation, "deviation"), &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_standard_normal"), &Vec::new(), &Vec::new()))));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite"), &vec![cell_load(&v_drawn, "drawn")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(py_call(&py_builtin("int"), &vec![py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "floor"), &vec![py_bin_op("+", &cell_load(&v_drawn, "drawn"), &v_float(0.5))], &Vec::new())], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("random_delaporte"), v_str("random_zero_inflated_negative_binomial")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_delaporte")))) {
            cell_store(&v_poisson_mean, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("ポアソン平均")], &Vec::new()));
            cell_store(&v_successes, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("成功回数")], &Vec::new()));
            cell_store(&v_probability, py_call(&py_attr(&cell_load(&v_self, "self"), "_probability"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
            if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_poisson_mean, "poisson_mean"), &v_int(0))), { let v_poisson_mean = v_poisson_mean.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_poisson_mean, "poisson_mean"), &v_int(100))) })) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " のポアソン平均は 0 から 100 までで書いてください"]))], &Vec::new()));
            }
            cell_store(&v_base, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_poisson_count"), &vec![cell_load(&v_poisson_mean, "poisson_mean")], &Vec::new()));
        } else {
            cell_store(&v_zero_probability, py_call(&py_attr(&cell_load(&v_self, "self"), "_probability"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("0 の確率")], &Vec::new()));
            cell_store(&v_successes, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("成功回数")], &Vec::new()));
            cell_store(&v_probability, py_call(&py_attr(&cell_load(&v_self, "self"), "_probability"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
            if py_truthy(&v_bool(py_compare_op("<", &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()), &cell_load(&v_zero_probability, "zero_probability")))) {
                if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_successes, "successes"), &v_int(0))), { let v_successes = v_successes.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_successes, "successes"), &v_int(100000))) })) {
                    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の成功回数は 0 から 100000 までで書いてください"]))], &Vec::new()));
                }
                if py_truthy(&v_bool(py_eq(&cell_load(&v_probability, "probability"), &v_int(0)))) {
                    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の確率は 0 より大きく書いてください"]))], &Vec::new()));
                }
                signal_return(v_int(0));
            }
            cell_store(&v_base, v_int(0));
        }
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_successes, "successes"), &v_int(0))), { let v_successes = v_successes.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_successes, "successes"), &v_int(100000))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の成功回数は 0 から 100000 までで書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_probability, "probability"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の確率は 0 より大きく書いてください"]))], &Vec::new()));
        }
        if py_truthy(&py_or(&v_bool(py_eq(&cell_load(&v_successes, "successes"), &v_int(0))), { let v_probability = v_probability.clone(); move || v_bool(py_eq(&cell_load(&v_probability, "probability"), &v_int(1))) })) {
            let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new());
            signal_return(cell_load(&v_base, "base"));
        }
        cell_store(&v_denominator, py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log"), &vec![py_bin_op("-", &v_float(1.0), &cell_load(&v_probability, "probability"))], &Vec::new()));
        cell_store(&v_failures, v_int(0));
        let t99_iter = py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_successes, "successes")], &Vec::new()));
        loop {
            let Some(t101_item) = py_iter_next(&t99_iter) else { break; };
            cell_store(&v__, t101_item);
            let t102_code = py_run_loop_body({ let v_failures = v_failures.clone(); let v_self = v_self.clone(); let v_denominator = v_denominator.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); move || {
    cell_store(&v_failures, py_aug_assign("+", &cell_load(&v_failures, "failures"), &py_call(&py_builtin("int"), &vec![py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "floor"), &vec![py_bin_op("/", &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log"), &vec![py_bin_op("-", &v_float(1.0), &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()))], &Vec::new()), &cell_load(&v_denominator, "denominator"))], &Vec::new())], &Vec::new())));
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_failures, "failures"), &v_int(10000000)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
    }
} });
            if t102_code == 1 { break; }
        }
        signal_return(py_bin_op("+", &cell_load(&v_base, "base"), &cell_load(&v_failures, "failures")));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_multinomial")))) {
        cell_store(&v_trials, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("回数")], &Vec::new()));
        cell_store(&v_probabilities, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_list"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_trials, "trials"), &v_int(0))), { let v_trials = v_trials.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_trials, "trials"), &v_int(1000000))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の回数は 0 から 1000000 までで書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_probabilities, "probabilities")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の確率は空でないリストで書いてください"]))], &Vec::new()));
        }
        cell_store(&v_checked_probabilities, v_list(vec![]));
        let t103_iter = py_iterate(&cell_load(&v_probabilities, "probabilities"));
        loop {
            let Some(t105_item) = py_iter_next(&t103_iter) else { break; };
            cell_store(&v_probability, t105_item);
            let t106_code = py_run_loop_body({ let v_value = v_value.clone(); let v_self = v_self.clone(); let v_probability = v_probability.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_checked_probabilities = v_checked_probabilities.clone(); move || {
    cell_store(&v_value, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![cell_load(&v_probability, "probability"), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("確率")], &Vec::new()));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の確率は 0 以上で書いてください"]))], &Vec::new()));
    }
    let _ = py_call(&py_attr(&cell_load(&v_checked_probabilities, "checked_probabilities"), "append"), &vec![cell_load(&v_value, "value")], &Vec::new());
} });
            if t106_code == 1 { break; }
        }
        cell_store(&v_total_probability, py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "fsum"), &vec![cell_load(&v_checked_probabilities, "checked_probabilities")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<=", &cell_load(&v_total_probability, "total_probability"), &v_int(0))), { let v_total_probability = v_total_probability.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite"), &vec![cell_load(&v_total_probability, "total_probability")], &Vec::new()))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の確率の合計は正の有限の数値で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_counts, py_bin_op("*", &v_list(vec![v_int(0)]), &py_call(&py_builtin("len"), &vec![cell_load(&v_checked_probabilities, "checked_probabilities")], &Vec::new())));
        let t107_iter = py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_trials, "trials")], &Vec::new()));
        loop {
            let Some(t109_item) = py_iter_next(&t107_iter) else { break; };
            cell_store(&v__, t109_item);
            let t110_code = py_run_loop_body({ let v_point = v_point.clone(); let v_self = v_self.clone(); let v_total_probability = v_total_probability.clone(); let v_running = v_running.clone(); let v_index = v_index.clone(); let v_probability = v_probability.clone(); let v_checked_probabilities = v_checked_probabilities.clone(); let v_counts = v_counts.clone(); move || {
    cell_store(&v_point, py_bin_op("*", &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()), &cell_load(&v_total_probability, "total_probability")));
    cell_store(&v_running, v_float(0.0));
    let t111_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_checked_probabilities, "checked_probabilities")], &Vec::new()));
    let mut t112_broke = false;
    loop {
        let Some(t113_item) = py_iter_next(&t111_iter) else { break; };
        let t114_unpack = py_unpack(&t113_item, 2);
        cell_store(&v_index, t114_unpack[0].clone());
        cell_store(&v_probability, t114_unpack[1].clone());
        let t115_code = py_run_loop_body({ let v_running = v_running.clone(); let v_probability = v_probability.clone(); let v_point = v_point.clone(); let v_counts = v_counts.clone(); let v_index = v_index.clone(); move || {
    cell_store(&v_running, py_aug_assign("+", &cell_load(&v_running, "running"), &cell_load(&v_probability, "probability")));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_point, "point"), &cell_load(&v_running, "running")))) {
        let t116_obj = cell_load(&v_counts, "counts");
        let t117_idx = cell_load(&v_index, "index");
        py_set_item(&t116_obj, &t117_idx, &py_aug_assign("+", &py_subscript(&t116_obj, &t117_idx), &v_int(1)));
        signal_break();
    }
} });
        if t115_code == 1 { t112_broke = true; break; }
    }
    if !t112_broke {
        let t118_iter = py_iterate(&py_call(&py_builtin("range"), &vec![py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_checked_probabilities, "checked_probabilities")], &Vec::new()), &v_int(1)), py_unary("-", &v_int(1)), py_unary("-", &v_int(1))], &Vec::new()));
        loop {
            let Some(t120_item) = py_iter_next(&t118_iter) else { break; };
            cell_store(&v_index, t120_item);
            let t121_code = py_run_loop_body({ let v_checked_probabilities = v_checked_probabilities.clone(); let v_index = v_index.clone(); let v_counts = v_counts.clone(); move || {
    if py_truthy(&v_bool(py_compare_op(">", &py_subscript(&cell_load(&v_checked_probabilities, "checked_probabilities"), &cell_load(&v_index, "index")), &v_int(0)))) {
        let t122_obj = cell_load(&v_counts, "counts");
        let t123_idx = cell_load(&v_index, "index");
        py_set_item(&t122_obj, &t123_idx, &py_aug_assign("+", &py_subscript(&t122_obj, &t123_idx), &v_int(1)));
        signal_break();
    }
} });
            if t121_code == 1 { break; }
        }
    }
} });
            if t110_code == 1 { break; }
        }
        signal_return(cell_load(&v_counts, "counts"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_dirichlet")))) {
        cell_store(&v_alphas, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_list"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_alphas, "alphas")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の α は空でないリストで書いてください"]))], &Vec::new()));
        }
        cell_store(&v_checked_alphas, v_list(vec![]));
        let t124_iter = py_iterate(&cell_load(&v_alphas, "alphas"));
        loop {
            let Some(t126_item) = py_iter_next(&t124_iter) else { break; };
            cell_store(&v_alpha, t126_item);
            let t127_code = py_run_loop_body({ let v_value = v_value.clone(); let v_self = v_self.clone(); let v_alpha = v_alpha.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_checked_alphas = v_checked_alphas.clone(); move || {
    cell_store(&v_value, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![cell_load(&v_alpha, "alpha"), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("α")], &Vec::new()));
    if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_value, "value"), &v_int(0)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の α は正の数値で書いてください"]))], &Vec::new()));
    }
    let _ = py_call(&py_attr(&cell_load(&v_checked_alphas, "checked_alphas"), "append"), &vec![cell_load(&v_value, "value")], &Vec::new());
} });
            if t127_code == 1 { break; }
        }
        cell_store(&v_drawn, { let v_checked_alphas = v_checked_alphas.clone(); let v_self = v_self.clone(); {
    let v_alpha = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t128_iter = py_iterate(&cell_load(&v_checked_alphas, "checked_alphas"));
    loop {
        let Some(t129_item) = py_iter_next(&t128_iter) else { break; };
        cell_store(&v_alpha, t129_item);
        items.push(py_call(&py_attr(&cell_load(&v_self, "self"), "_random_gamma_shape"), &vec![cell_load(&v_alpha, "alpha")], &Vec::new()));
    }
    v_list(items)
} });
        cell_store(&v_total_drawn, py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "fsum"), &vec![cell_load(&v_drawn, "drawn")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<=", &cell_load(&v_total_drawn, "total_drawn"), &v_int(0))), { let v_total_drawn = v_total_drawn.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite"), &vec![cell_load(&v_total_drawn, "total_drawn")], &Vec::new()))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return({ let v_drawn = v_drawn.clone(); let v_total_drawn = v_total_drawn.clone(); {
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t130_iter = py_iterate(&cell_load(&v_drawn, "drawn"));
    loop {
        let Some(t131_item) = py_iter_next(&t130_iter) else { break; };
        cell_store(&v_value, t131_item);
        items.push(py_bin_op("/", &cell_load(&v_value, "value"), &cell_load(&v_total_drawn, "total_drawn")));
    }
    v_list(items)
} });
    }
    cell_store(&v_steps, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("歩数")], &Vec::new()));
    if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_steps, "steps"), &v_int(0))), { let v_steps = v_steps.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_steps, "steps"), &v_int(1000000))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_walk の歩数は 0 から 1000000 までで書いてください"]))], &Vec::new()));
    }
    cell_store(&v_position, v_int(0));
    cell_store(&v_walk, v_list(vec![]));
    let t132_iter = py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_steps, "steps")], &Vec::new()));
    loop {
        let Some(t134_item) = py_iter_next(&t132_iter) else { break; };
        cell_store(&v__, t134_item);
        let t135_code = py_run_loop_body({ let v_position = v_position.clone(); let v_self = v_self.clone(); let v_walk = v_walk.clone(); move || {
    cell_store(&v_position, py_aug_assign("+", &cell_load(&v_position, "position"), &py_cond(py_truthy(&v_bool(py_compare_op("<", &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()), &v_float(0.5)))), move || v_int(1), move || py_unary("-", &v_int(1)))));
    let _ = py_call(&py_attr(&cell_load(&v_walk, "walk"), "append"), &vec![cell_load(&v_position, "position")], &Vec::new());
} });
        if t135_code == 1 { break; }
    }
    signal_return(cell_load(&v_walk, "walk"));
} })
})), ("_random_poisson_count", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t136_bound = py_bind("_random_poisson_count", &["average"], vec![], &[], vec![], args, kwargs);
let v_average = cell(t136_bound[0].clone());
let v_self = cell(self_value.clone());
let v_count = cell(v_unbound());
let v_limit = cell(v_unbound());
let v_product = cell(v_unbound());
py_run_func({ let v_average = v_average.clone(); let v_count = v_count.clone(); let v_limit = v_limit.clone(); let v_product = v_product.clone(); let v_self = v_self.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_average, "average"), &v_int(0)))) {
        let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new());
        signal_return(v_int(0));
    }
    cell_store(&v_limit, py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "exp"), &vec![py_unary("-", &cell_load(&v_average, "average"))], &Vec::new()));
    cell_store(&v_count, v_int(0));
    cell_store(&v_product, v_float(1.0));
    while py_truthy(&v_bool(true)) {
        let t138_code = py_run_loop_body({ let v_product = v_product.clone(); let v_self = v_self.clone(); let v_limit = v_limit.clone(); let v_count = v_count.clone(); move || {
    cell_store(&v_product, py_aug_assign("*", &cell_load(&v_product, "product"), &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new())));
    if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_product, "product"), &cell_load(&v_limit, "limit")))) {
        signal_return(cell_load(&v_count, "count"));
    }
    cell_store(&v_count, py_aug_assign("+", &cell_load(&v_count, "count"), &v_int(1)));
} });
        if t138_code == 1 { break; }
    }
} })
})), ("_random_standard_normal", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t139_bound = py_bind("_random_standard_normal", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_first = cell(v_unbound());
let v_second = cell(v_unbound());
py_run_func({ let v_first = v_first.clone(); let v_second = v_second.clone(); let v_self = v_self.clone(); move || {
    cell_store(&v_first, py_bin_op("-", &v_float(1.0), &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new())));
    cell_store(&v_second, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()));
    signal_return(py_bin_op("*", &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "sqrt"), &vec![py_bin_op("*", &py_unary("-", &v_float(2.0)), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log"), &vec![cell_load(&v_first, "first")], &Vec::new()))], &Vec::new()), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "cos"), &vec![py_bin_op("*", &py_bin_op("*", &v_float(2.0), &py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "pi")), &cell_load(&v_second, "second"))], &Vec::new())));
} })
})), ("_random_gamma_shape", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t140_bound = py_bind("_random_gamma_shape", &["shape"], vec![], &[], vec![], args, kwargs);
let v_shape = cell(t140_bound[0].clone());
let v_self = cell(self_value.clone());
let v_adjusted = cell(v_unbound());
let v_base = cell(v_unbound());
let v_cubed = cell(v_unbound());
let v_factor = cell(v_unbound());
let v_standard = cell(v_unbound());
let v_unit = cell(v_unbound());
py_run_func({ let v_adjusted = v_adjusted.clone(); let v_base = v_base.clone(); let v_cubed = v_cubed.clone(); let v_factor = v_factor.clone(); let v_self = v_self.clone(); let v_shape = v_shape.clone(); let v_standard = v_standard.clone(); let v_unit = v_unit.clone(); move || {
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_shape, "shape"), &v_int(1)))) {
        signal_return(py_bin_op("*", &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_gamma_shape"), &vec![py_bin_op("+", &cell_load(&v_shape, "shape"), &v_float(1.0))], &Vec::new()), &py_bin_op("**", &py_bin_op("-", &v_float(1.0), &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new())), &py_bin_op("/", &v_float(1.0), &cell_load(&v_shape, "shape")))));
    }
    cell_store(&v_adjusted, py_bin_op("-", &cell_load(&v_shape, "shape"), &py_bin_op("/", &v_float(1.0), &v_float(3.0))));
    cell_store(&v_factor, py_bin_op("/", &v_float(1.0), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "sqrt"), &vec![py_bin_op("*", &v_float(9.0), &cell_load(&v_adjusted, "adjusted"))], &Vec::new())));
    while py_truthy(&v_bool(true)) {
        let t142_code = py_run_loop_body({ let v_standard = v_standard.clone(); let v_self = v_self.clone(); let v_base = v_base.clone(); let v_factor = v_factor.clone(); let v_cubed = v_cubed.clone(); let v_unit = v_unit.clone(); let v_adjusted = v_adjusted.clone(); move || {
    cell_store(&v_standard, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_standard_normal"), &Vec::new(), &Vec::new()));
    cell_store(&v_base, py_bin_op("+", &v_float(1.0), &py_bin_op("*", &cell_load(&v_factor, "factor"), &cell_load(&v_standard, "standard"))));
    if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_base, "base"), &v_int(0)))) {
        signal_continue();
    }
    cell_store(&v_cubed, py_bin_op("**", &cell_load(&v_base, "base"), &v_int(3)));
    cell_store(&v_unit, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_unit, "unit"), &py_bin_op("-", &v_float(1.0), &py_bin_op("*", &v_float(0.0331), &py_bin_op("**", &cell_load(&v_standard, "standard"), &v_int(4))))))) {
        signal_return(py_bin_op("*", &cell_load(&v_adjusted, "adjusted"), &cell_load(&v_cubed, "cubed")));
    }
    if py_truthy(&v_bool(py_compare_op("<", &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log"), &vec![py_bin_op("-", &v_float(1.0), &cell_load(&v_unit, "unit"))], &Vec::new()), &py_bin_op("+", &py_bin_op("*", &v_float(0.5), &py_bin_op("**", &cell_load(&v_standard, "standard"), &v_int(2))), &py_bin_op("*", &cell_load(&v_adjusted, "adjusted"), &py_bin_op("+", &py_bin_op("-", &v_float(1.0), &cell_load(&v_cubed, "cubed")), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "log"), &vec![cell_load(&v_cubed, "cubed")], &Vec::new()))))))) {
        signal_return(py_bin_op("*", &cell_load(&v_adjusted, "adjusted"), &cell_load(&v_cubed, "cubed")));
    }
} });
        if t142_code == 1 { break; }
    }
} })
})), ("_finite_bound", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t143_bound = py_bind("_finite_bound", &["value", "line", "name", "label"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t143_bound[0].clone());
let v_line = cell(t143_bound[1].clone());
let v_name = cell(t143_bound[2].clone());
let v_label = cell(t143_bound[3].clone());
let v_result = cell(v_unbound());
py_run_func({ let v_label = v_label.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_result = v_result.clone(); let v_value = v_value.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_load_global(&g_get("_evaluator_random_distribution._is_number"), "_is_number"), &vec![cell_load(&v_value, "value")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の", &py_fstr_value(&cell_load(&v_label, "label"), 0, ""), "は数値で書いてください"]))], &Vec::new()));
    }
    let t145_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_result = v_result.clone(); let v_value = v_value.clone(); move || {
    cell_store(&v_result, py_call(&py_builtin("float"), &vec![cell_load(&v_value, "value")], &Vec::new()));
} }));
    match t145_result {
        Ok(()) => {}
        Err(t146_exc) => {
            let t146_exc = match t146_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t147_matched = false;
            if !t147_matched && py_exc_matches(&t146_exc, &py_builtin("OverflowError")) {
                t147_matched = true;
                py_current_exc_push(t146_exc.clone());
                let t148_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); let v_name = v_name.clone(); let v_label = v_label.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の", &py_fstr_value(&cell_load(&v_label, "label"), 0, ""), "が大きすぎます"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                if let Err(payload) = t148_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t147_matched {
                py_raise_value(t146_exc);
            }
        }
    }
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random_distribution.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random_distribution.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の", &py_fstr_value(&cell_load(&v_label, "label"), 0, ""), "は有限の数値で書いてください"]))], &Vec::new()));
    }
    signal_return(cell_load(&v_result, "result"));
} })
})), ("_random_unit", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t149_bound = py_bind("_random_unit", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
py_run_func({ let v_self = v_self.clone(); move || {
    signal_return(py_bin_op("*", &py_bin_op(">>", &py_call(&py_attr(&cell_load(&v_self, "self"), "_next_random"), &Vec::new(), &Vec::new()), &v_int(11)), &py_bin_op("/", &v_float(1.0), &py_bin_op("<<", &v_int(1), &v_int(53)))));
} })
}))], t1_class_vars.clone());
    g_set("_evaluator_random_distribution._RandomDistributionMixin", t150_class);
}
