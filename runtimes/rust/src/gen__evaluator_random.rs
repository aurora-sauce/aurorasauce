// 📌 生成コード: src/asl/_evaluator_random.py から gen.py で変換（手編集しない）
#![allow(unused_variables, unused_mut, dead_code, clippy::type_complexity, clippy::never_loop, clippy::needless_return)]
use crate::*;

pub fn asl_init__evaluator_random() {
    g_set("_evaluator_random.hashlib", py_module_of("hashlib"));
    g_set("_evaluator_random.math", py_module_of("math"));
    g_set("_evaluator_random._MASK64", py_load_global(&g_get("_evaluator_common._MASK64"), "_MASK64"));
    g_set("_evaluator_random.AslRuntimeError", py_load_global(&g_get("_evaluator_common.AslRuntimeError"), "AslRuntimeError"));
    g_set("_evaluator_random._is_number", py_load_global(&g_get("_evaluator_common._is_number"), "_is_number"));
    let t1_class_vars: std::rc::Rc<std::cell::RefCell<std::collections::HashMap<String, Value>>> = std::rc::Rc::new(std::cell::RefCell::new(std::collections::HashMap::new()));
    let t196_class = py_make_class("_RandomMixin", vec![], vec![("_random_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t2_bound = py_bind("_random_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t2_bound[0].clone());
let v_values = cell(t2_bound[1].clone());
let v_line = cell(t2_bound[2].clone());
let v_self = cell(self_value.clone());
let v_block = cell(v_unbound());
let v_blocks = cell(v_unbound());
let v_checked = cell(v_unbound());
let v_chosen = cell(v_unbound());
let v_chunks = cell(v_unbound());
let v_count = cell(v_unbound());
let v_cut = cell(v_unbound());
let v_cuts = cell(v_unbound());
let v_digest = cell(v_unbound());
let v_duplicated = cell(v_unbound());
let v_end = cell(v_unbound());
let v_entrants = cell(v_unbound());
let v_first = cell(v_unbound());
let v_first_index = cell(v_unbound());
let v_first_start = cell(v_unbound());
let v_fixed = cell(v_unbound());
let v_groups = cell(v_unbound());
let v_high = cell(v_unbound());
let v_index = cell(v_unbound());
let v_inserted = cell(v_unbound());
let v_item = cell(v_unbound());
let v_items = cell(v_unbound());
let v_keyed = cell(v_unbound());
let v_keyed_order = cell(v_unbound());
let v_length = cell(v_unbound());
let v_low = cell(v_unbound());
let v_merged = cell(v_unbound());
let v_middle = cell(v_unbound());
let v_moved = cell(v_unbound());
let v_offset = cell(v_unbound());
let v_order = cell(v_unbound());
let v_other = cell(v_unbound());
let v_others = cell(v_unbound());
let v_paired = cell(v_unbound());
let v_part = cell(v_unbound());
let v_position = cell(v_unbound());
let v_positions = cell(v_unbound());
let v_positive = cell(v_unbound());
let v_probability = cell(v_unbound());
let v_remaining_first = cell(v_unbound());
let v_remaining_second = cell(v_unbound());
let v_removed = cell(v_unbound());
let v_removed_set = cell(v_unbound());
let v_replaced = cell(v_unbound());
let v_rest = cell(v_unbound());
let v_result = cell(v_unbound());
let v_reversed_items = cell(v_unbound());
let v_rotated = cell(v_unbound());
let v_second = cell(v_unbound());
let v_second_index = cell(v_unbound());
let v_seed = cell(v_unbound());
let v_segment = cell(v_unbound());
let v_shuffled = cell(v_unbound());
let v_shuffled_pairs = cell(v_unbound());
let v_shuffled_segment = cell(v_unbound());
let v_size = cell(v_unbound());
let v_source = cell(v_unbound());
let v_start = cell(v_unbound());
let v_step = cell(v_unbound());
let v_swapped = cell(v_unbound());
let v_taken_positions = cell(v_unbound());
let v_taken_set = cell(v_unbound());
let v_target = cell(v_unbound());
let v_total = cell(v_unbound());
let v_triple = cell(v_unbound());
let v_triples = cell(v_unbound());
let v_unit = cell(v_unbound());
let v_value = cell(v_unbound());
let v_weights = cell(v_unbound());
let v_width = cell(v_unbound());
let v_winners = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("seed")))) {
    cell_store(&v_value, py_subscript(&cell_load(&v_values, "values"), &v_int(0)));
    if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("str")])) {
        cell_store(&v_digest, py_call_method_no_kw(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random.hashlib"), "hashlib"), "sha256", &[py_call_method_no_kw(&cell_load(&v_value, "value"), "encode", &[v_str("utf-8")])]), "digest", &[]));
        py_set_attr(&cell_load(&v_self, "self"), "_random_state", py_call_method_no_kw(&py_builtin("int"), "from_bytes", &[py_subscript(&cell_load(&v_digest, "digest"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: v_int(8), step: v_none() }))), v_str("big")]));
        return cell_load(&v_value, "value");
    }
    if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random._is_number"), "_is_number"), &[cell_load(&v_value, "value")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": seed の種は整数か文字列で書いてください"]))]));
    }
    cell_store(&v_seed, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[cell_load(&v_value, "value"), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("種")]));
    py_set_attr(&cell_load(&v_self, "self"), "_random_state", py_bin_op("&", &cell_load(&v_seed, "seed"), &py_load_global(&g_get("_evaluator_random._MASK64"), "_MASK64")));
    return cell_load(&v_seed, "seed");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random")))) {
    cell_store(&v_low, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("下限")]));
    cell_store(&v_high, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("上限")]));
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_low, "low"), &cell_load(&v_high, "high")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random の下限は上限以下で書いてください"]))]));
    }
    if py_truthy(&v_bool(py_compare_op(">=", &py_bin_op("-", &cell_load(&v_high, "high"), &cell_load(&v_low, "low")), &py_bin_op("<<", &v_int(1), &v_int(64))))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random の範囲が大きすぎます"]))]));
    }
    return py_bin_op("+", &cell_load(&v_low, "low"), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_below", &[py_bin_op("+", &py_bin_op("-", &cell_load(&v_high, "high"), &cell_load(&v_low, "low")), &v_int(1))]));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_decimal")))) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_decimal_between")))) {
    cell_store(&v_low, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("下限")]));
    cell_store(&v_high, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("上限")]));
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_low, "low"), &cell_load(&v_high, "high")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の下限は上限以下で書いてください"]))]));
    }
    cell_store(&v_width, py_bin_op("-", &cell_load(&v_high, "high"), &cell_load(&v_low, "low")));
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random.math"), "math"), "isfinite", &[cell_load(&v_width, "width")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の範囲が大きすぎます"]))]));
    }
    cell_store(&v_unit, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_width, "width"), &v_int(0)))) {
        return cell_load(&v_low, "low");
    }
    cell_store(&v_result, py_bin_op("+", &cell_load(&v_low, "low"), &py_bin_op("*", &cell_load(&v_width, "width"), &cell_load(&v_unit, "unit"))));
    if py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_result, "result"), &cell_load(&v_high, "high")))) {
        cell_store(&v_result, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random.math"), "math"), "nextafter", &[cell_load(&v_high, "high"), cell_load(&v_low, "low")]));
    }
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_result, "result"), &cell_load(&v_low, "low")))) {
        cell_store(&v_result, cell_load(&v_low, "low"));
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("random_chance"), v_str("random_normal"), v_str("random_triangular"), v_str("random_exponential"), v_str("random_poisson"), v_str("random_binomial"), v_str("random_geometric"), v_str("roll_dice"), v_str("random_lottery"), v_str("random_walk"), v_str("random_lognormal"), v_str("random_beta"), v_str("random_gamma"), v_str("random_weibull"), v_str("random_cauchy"), v_str("random_laplace"), v_str("random_negative_binomial"), v_str("random_hypergeometric"), v_str("random_student_t"), v_str("random_chi_squared"), v_str("random_f_distribution"), v_str("random_pareto"), v_str("random_rayleigh"), v_str("random_gumbel"), v_str("random_logistic"), v_str("random_multinomial"), v_str("random_dirichlet"), v_str("random_beta_prime"), v_str("random_burr"), v_str("random_frechet"), v_str("random_gompertz"), v_str("random_power"), v_str("random_von_mises"), v_str("random_inverse_gaussian"), v_str("random_bernoulli"), v_str("random_rademacher"), v_str("random_half_normal"), v_str("random_half_cauchy"), v_str("random_maxwell"), v_str("random_nakagami"), v_str("random_rice"), v_str("random_levy"), v_str("random_log_series"), v_str("random_zipf"), v_str("random_kumaraswamy"), v_str("random_arcsine"), v_str("random_wigner_semicircle"), v_str("random_yule_simon"), v_str("random_borel"), v_str("random_beta_binomial"), v_str("random_zero_inflated_poisson"), v_str("random_truncated_normal"), v_str("random_erlang"), v_str("random_inverse_gamma"), v_str("random_lomax"), v_str("random_hypsecant"), v_str("random_half_logistic"), v_str("random_reciprocal"), v_str("random_skellam"), v_str("random_sibuya"), v_str("random_chi"), v_str("random_log_logistic"), v_str("random_birnbaum_saunders"), v_str("random_raised_cosine"), v_str("random_continuous_bernoulli"), v_str("random_irwin_hall"), v_str("random_bates"), v_str("random_poisson_binomial"), v_str("random_exponential_power"), v_str("random_moyal"), v_str("random_asymmetric_laplace"), v_str("random_hermite"), v_str("random_polya_aeppli"), v_str("random_neyman_type_a"), v_str("random_discrete_uniform"), v_str("random_truncated_exponential"), v_str("random_lindley"), v_str("random_pert"), v_str("random_trapezoidal"), v_str("random_benford"), v_str("random_discrete_weibull"), v_str("random_discrete_laplace"), v_str("random_folded_normal"), v_str("random_truncated_laplace"), v_str("random_circular_uniform"), v_str("random_beta_geometric"), v_str("random_exponential_logarithmic"), v_str("random_galton_watson"), v_str("random_compound_poisson"), v_str("random_rounded_normal"), v_str("random_delaporte"), v_str("random_zero_inflated_negative_binomial")]), &cell_load(&v_name, "name")))) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_distribution_builtin", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_order")))) {
    cell_store(&v_count, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("個数")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(0))), { let v_count = v_count.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_count, "count"), &v_int(1000000))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_order の個数は 0 から 1000000 までで書いてください"]))]));
    }
    cell_store(&v_order, py_call_no_kw(&py_builtin("list"), &[py_call_no_kw(&py_builtin("range"), &[cell_load(&v_count, "count")])]));
    let t3_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_order, "order")]), &v_int(1)), v_int(0), py_unary("-", &v_int(1))]));
    loop {
        let Some(t5_item) = py_iter_next(&t3_iter) else { break; };
        cell_store(&v_index, t5_item);
        cell_store(&v_chosen, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_below", &[py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1))]));
        let t6_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_order, "order"), &cell_load(&v_chosen, "chosen")), py_subscript(&cell_load(&v_order, "order"), &cell_load(&v_index, "index"))]), 2);
        py_set_item(&cell_load(&v_order, "order"), &cell_load(&v_index, "index"), &t6_unpack[0].clone());
        py_set_item(&cell_load(&v_order, "order"), &cell_load(&v_chosen, "chosen"), &t6_unpack[1].clone());
    }
    return cell_load(&v_order, "order");
}
cell_store(&v_items, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_list", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("weighted_choice"), v_str("weighted_choices"), v_str("weighted_sample"), v_str("weighted_order")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_weights, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_list", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    let t7_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_checked_weights", &[cell_load(&v_items, "items"), cell_load(&v_weights, "weights"), cell_load(&v_line, "line"), cell_load(&v_name, "name")]), 2);
    cell_store(&v_checked, t7_unpack[0].clone());
    cell_store(&v_total, t7_unpack[1].clone());
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("weighted_choices")))) {
        cell_store(&v_count, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("個数")]));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(0))), { let v_count = v_count.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_count, "count"), &v_int(1000000))) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": weighted_choices の個数は 0 から 1000000 までで書いてください"]))]));
        }
        return { let v_count = v_count.clone(); let v_self = v_self.clone(); let v_items = v_items.clone(); let v_checked = v_checked.clone(); let v_total = v_total.clone(); {
    let v__ = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t8_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_count, "count")]));
    loop {
        let Some(t9_item) = py_iter_next(&t8_iter) else { break; };
        cell_store(&v__, t9_item);
        items.push(py_call_method_no_kw(&cell_load(&v_self, "self"), "_weighted_pick", &[cell_load(&v_items, "items"), cell_load(&v_checked, "checked"), cell_load(&v_total, "total")]));
    }
    v_list(items)
} };
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("weighted_sample")))) {
        cell_store(&v_count, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("個数")]));
        cell_store(&v_positive, py_call_no_kw(&py_builtin("sum"), &[{ let v_checked = v_checked.clone(); {
    let v_weight = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_checked, "checked")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t10_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_weight = v_weight.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t10_pull = t10_pull.clone(); let v_checked = v_checked.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t11_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t11_item) = t11_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_weight, t11_item);
                if !(py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_weight, "weight"), &v_int(0))))) { continue; }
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
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(0))), { let v_count = v_count.clone(); let v_positive = v_positive.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_count, "count"), &cell_load(&v_positive, "positive"))) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": weighted_sample の個数は 0 から ", &py_fstr_value(&cell_load(&v_positive, "positive"), 0, ""), " までで書いてください"]))]));
        }
        cell_store(&v_keyed, { let v_items = v_items.clone(); let v_checked = v_checked.clone(); let v_self = v_self.clone(); {
    let v_index = cell(v_unbound());
    let v_item = cell(v_unbound());
    let v_weight = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t12_iter = py_iterate(&py_call_no_kw(&py_builtin("enumerate"), &[py_call(&py_builtin("zip"), &[cell_load(&v_items, "items"), cell_load(&v_checked, "checked")], &py_kwargs(vec![(Some("strict"), v_bool(true))]))]));
    loop {
        let Some(t13_item) = py_iter_next(&t12_iter) else { break; };
        let t14_unpack = py_unpack(&t13_item, 2);
        cell_store(&v_index, t14_unpack[0].clone());
        let t15_unpack = py_unpack(&t14_unpack[1].clone(), 2);
        cell_store(&v_item, t15_unpack[0].clone());
        cell_store(&v_weight, t15_unpack[1].clone());
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_weight, "weight"), &v_int(0)))) {
            items.push(v_tuple(vec![py_bin_op("/", &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random.math"), "math"), "log", &[py_bin_op("-", &v_float(1.0), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]))]), &cell_load(&v_weight, "weight")), cell_load(&v_index, "index"), cell_load(&v_item, "item")]));
        }
    }
    v_list(items)
} });
        let _ = py_call_method(&cell_load(&v_keyed, "keyed"), "sort", &[], &py_kwargs(vec![(Some("key"), py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t16_bound = py_bind("<lambda>", &["entry"], vec![], &[], vec![], args, kwargs);
let v_entry = cell(t16_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
return v_tuple(vec![py_unary("-", &py_subscript(&cell_load(&v_entry, "entry"), &v_int(0))), py_subscript(&cell_load(&v_entry, "entry"), &v_int(1))]);
}))]));
        return { let v_keyed = v_keyed.clone(); let v_count = v_count.clone(); {
    let v__ = cell(v_unbound());
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t17_iter = py_iterate(&py_subscript(&cell_load(&v_keyed, "keyed"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_count, "count"), step: v_none() }))));
    loop {
        let Some(t18_item) = py_iter_next(&t17_iter) else { break; };
        let t19_unpack = py_unpack(&t18_item, 3);
        cell_store(&v__, t19_unpack[0].clone());
        cell_store(&v__, t19_unpack[1].clone());
        cell_store(&v_item, t19_unpack[2].clone());
        items.push(cell_load(&v_item, "item"));
    }
    v_list(items)
} };
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("weighted_order")))) {
        cell_store(&v_keyed_order, { let v_items = v_items.clone(); let v_checked = v_checked.clone(); let v_self = v_self.clone(); {
    let v_index = cell(v_unbound());
    let v_item = cell(v_unbound());
    let v_weight = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t20_iter = py_iterate(&py_call_no_kw(&py_builtin("enumerate"), &[py_call(&py_builtin("zip"), &[cell_load(&v_items, "items"), cell_load(&v_checked, "checked")], &py_kwargs(vec![(Some("strict"), v_bool(true))]))]));
    loop {
        let Some(t21_item) = py_iter_next(&t20_iter) else { break; };
        let t22_unpack = py_unpack(&t21_item, 2);
        cell_store(&v_index, t22_unpack[0].clone());
        let t23_unpack = py_unpack(&t22_unpack[1].clone(), 2);
        cell_store(&v_item, t23_unpack[0].clone());
        cell_store(&v_weight, t23_unpack[1].clone());
        items.push(v_tuple(vec![py_cond(py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_weight, "weight"), &v_int(0)))), { let v_self = v_self.clone(); let v_weight = v_weight.clone(); move || py_bin_op("/", &py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random.math"), "math"), "log", &[py_bin_op("-", &v_float(1.0), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]))]), &cell_load(&v_weight, "weight")) }, move || py_unary("-", &py_attr(&py_load_global(&g_get("_evaluator_random.math"), "math"), "inf"))), cell_load(&v_index, "index"), cell_load(&v_item, "item")]));
    }
    v_list(items)
} });
        let _ = py_call_method(&cell_load(&v_keyed_order, "keyed_order"), "sort", &[], &py_kwargs(vec![(Some("key"), py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t24_bound = py_bind("<lambda>", &["entry"], vec![], &[], vec![], args, kwargs);
let v_entry = cell(t24_bound[0].clone());
let _py_depth = PyDepthGuard::enter();
return v_tuple(vec![py_unary("-", &py_subscript(&cell_load(&v_entry, "entry"), &v_int(0))), py_subscript(&cell_load(&v_entry, "entry"), &v_int(1))]);
}))]));
        return { let v_keyed_order = v_keyed_order.clone(); {
    let v__ = cell(v_unbound());
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t25_iter = py_iterate(&cell_load(&v_keyed_order, "keyed_order"));
    loop {
        let Some(t26_item) = py_iter_next(&t25_iter) else { break; };
        let t27_unpack = py_unpack(&t26_item, 3);
        cell_store(&v__, t27_unpack[0].clone());
        cell_store(&v__, t27_unpack[1].clone());
        cell_store(&v_item, t27_unpack[2].clone());
        items.push(cell_load(&v_item, "item"));
    }
    v_list(items)
} };
    }
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_weighted_pick", &[cell_load(&v_items, "items"), cell_load(&v_checked, "checked"), cell_load(&v_total, "total")]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_pairs")))) {
    cell_store(&v_shuffled_pairs, py_call_no_kw(&py_builtin("list"), &[cell_load(&v_items, "items")]));
    let t28_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_shuffled_pairs, "shuffled_pairs")]), &v_int(1)), v_int(0), py_unary("-", &v_int(1))]));
    loop {
        let Some(t30_item) = py_iter_next(&t28_iter) else { break; };
        cell_store(&v_index, t30_item);
        cell_store(&v_chosen, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_below", &[py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1))]));
        let t31_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_shuffled_pairs, "shuffled_pairs"), &cell_load(&v_chosen, "chosen")), py_subscript(&cell_load(&v_shuffled_pairs, "shuffled_pairs"), &cell_load(&v_index, "index"))]), 2);
        py_set_item(&cell_load(&v_shuffled_pairs, "shuffled_pairs"), &cell_load(&v_index, "index"), &t31_unpack[0].clone());
        py_set_item(&cell_load(&v_shuffled_pairs, "shuffled_pairs"), &cell_load(&v_chosen, "chosen"), &t31_unpack[1].clone());
    }
    return { let v_shuffled_pairs = v_shuffled_pairs.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t32_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(0), py_call_no_kw(&py_builtin("len"), &[cell_load(&v_shuffled_pairs, "shuffled_pairs")]), v_int(2)]));
    loop {
        let Some(t33_item) = py_iter_next(&t32_iter) else { break; };
        cell_store(&v_index, t33_item);
        items.push(py_subscript(&cell_load(&v_shuffled_pairs, "shuffled_pairs"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_index, "index"), stop: py_bin_op("+", &cell_load(&v_index, "index"), &v_int(2)), step: v_none() }))));
    }
    v_list(items)
} };
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_rotation")))) {
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_items, "items")))) {
        return v_list(vec![]);
    }
    cell_store(&v_offset, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_below", &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")])]));
    return py_bin_op("+", &py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_offset, "offset"), stop: v_none(), step: v_none() }))), &py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_offset, "offset"), step: v_none() }))));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_interleave")))) {
    cell_store(&v_others, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_list", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    cell_store(&v_merged, v_list(vec![]));
    cell_store(&v_first_index, v_int(0));
    cell_store(&v_second_index, v_int(0));
    while py_truthy(&py_and(&v_bool(py_compare_op("<", &cell_load(&v_first_index, "first_index"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")]))), { let v_second_index = v_second_index.clone(); let v_others = v_others.clone(); move || v_bool(py_compare_op("<", &cell_load(&v_second_index, "second_index"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_others, "others")]))) })) {
        cell_store(&v_remaining_first, py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")]), &cell_load(&v_first_index, "first_index")));
        cell_store(&v_remaining_second, py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_others, "others")]), &cell_load(&v_second_index, "second_index")));
        if py_truthy(&v_bool(py_compare_op("<", &py_bin_op("*", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]), &py_bin_op("+", &cell_load(&v_remaining_first, "remaining_first"), &cell_load(&v_remaining_second, "remaining_second"))), &cell_load(&v_remaining_first, "remaining_first")))) {
            let _ = py_call_method_no_kw(&cell_load(&v_merged, "merged"), "append", &[py_subscript(&cell_load(&v_items, "items"), &cell_load(&v_first_index, "first_index"))]);
            cell_store(&v_first_index, py_aug_assign("+", &cell_load(&v_first_index, "first_index"), &v_int(1)));
        } else {
            let _ = py_call_method_no_kw(&cell_load(&v_merged, "merged"), "append", &[py_subscript(&cell_load(&v_others, "others"), &cell_load(&v_second_index, "second_index"))]);
            cell_store(&v_second_index, py_aug_assign("+", &cell_load(&v_second_index, "second_index"), &v_int(1)));
        }
    }
    let _ = py_call_method_no_kw(&cell_load(&v_merged, "merged"), "extend", &[py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_first_index, "first_index"), stop: v_none(), step: v_none() })))]);
    let _ = py_call_method_no_kw(&cell_load(&v_merged, "merged"), "extend", &[py_subscript(&cell_load(&v_others, "others"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_second_index, "second_index"), stop: v_none(), step: v_none() })))]);
    return cell_load(&v_merged, "merged");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_subset")))) {
    cell_store(&v_probability, py_cond(py_truthy(&v_bool(py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_values, "values")]), &v_int(2)))), { let v_self = v_self.clone(); let v_values = v_values.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); move || py_call_method_no_kw(&cell_load(&v_self, "self"), "_probability", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]) }, move || v_float(0.5)));
    return { let v_items = v_items.clone(); let v_self = v_self.clone(); let v_probability = v_probability.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t35_iter = py_iterate(&cell_load(&v_items, "items"));
    loop {
        let Some(t36_item) = py_iter_next(&t35_iter) else { break; };
        cell_store(&v_item, t36_item);
        if py_truthy(&v_bool(py_compare_op("<", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]), &cell_load(&v_probability, "probability")))) {
            items.push(cell_load(&v_item, "item"));
        }
    }
    v_list(items)
} };
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_cut")))) {
    cell_store(&v_offset, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_below", &[py_bin_op("+", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")]), &v_int(1))]));
    return v_list(vec![py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_offset, "offset"), step: v_none() }))), py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_offset, "offset"), stop: v_none(), step: v_none() })))]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_adjacent_swap")))) {
    cell_store(&v_swapped, py_call_no_kw(&py_builtin("list"), &[cell_load(&v_items, "items")]));
    if py_truthy(&v_bool(py_compare_op(">=", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_swapped, "swapped")]), &v_int(2)))) {
        cell_store(&v_index, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_below", &[py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_swapped, "swapped")]), &v_int(1))]));
        let t37_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_swapped, "swapped"), &py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1))), py_subscript(&cell_load(&v_swapped, "swapped"), &cell_load(&v_index, "index"))]), 2);
        py_set_item(&cell_load(&v_swapped, "swapped"), &cell_load(&v_index, "index"), &t37_unpack[0].clone());
        py_set_item(&cell_load(&v_swapped, "swapped"), &py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1)), &t37_unpack[1].clone());
    }
    return cell_load(&v_swapped, "swapped");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_reverse_segment")))) {
    cell_store(&v_reversed_items, py_call_no_kw(&py_builtin("list"), &[cell_load(&v_items, "items")]));
    if py_truthy(&v_bool(py_compare_op(">=", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_reversed_items, "reversed_items")]), &v_int(2)))) {
        cell_store(&v_start, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_below", &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_reversed_items, "reversed_items")])]));
        cell_store(&v_end, py_bin_op("+", &cell_load(&v_start, "start"), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_below", &[py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_reversed_items, "reversed_items")]), &cell_load(&v_start, "start"))])));
        py_set_item(&cell_load(&v_reversed_items, "reversed_items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_end, "end"), &v_int(1)), step: v_none() })), &py_call_no_kw(&py_builtin("reversed"), &[py_subscript(&cell_load(&v_reversed_items, "reversed_items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_end, "end"), &v_int(1)), step: v_none() })))]));
    }
    return cell_load(&v_reversed_items, "reversed_items");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_swap")))) {
    cell_store(&v_swapped, py_call_no_kw(&py_builtin("list"), &[cell_load(&v_items, "items")]));
    if py_truthy(&v_bool(py_compare_op(">=", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_swapped, "swapped")]), &v_int(2)))) {
        cell_store(&v_first, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_below", &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_swapped, "swapped")])]));
        cell_store(&v_second, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_below", &[py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_swapped, "swapped")]), &v_int(1))]));
        if py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_second, "second"), &cell_load(&v_first, "first")))) {
            cell_store(&v_second, py_aug_assign("+", &cell_load(&v_second, "second"), &v_int(1)));
        }
        let t38_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_swapped, "swapped"), &cell_load(&v_second, "second")), py_subscript(&cell_load(&v_swapped, "swapped"), &cell_load(&v_first, "first"))]), 2);
        py_set_item(&cell_load(&v_swapped, "swapped"), &cell_load(&v_first, "first"), &t38_unpack[0].clone());
        py_set_item(&cell_load(&v_swapped, "swapped"), &cell_load(&v_second, "second"), &t38_unpack[1].clone());
    }
    return cell_load(&v_swapped, "swapped");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_move")))) {
    cell_store(&v_moved, py_call_no_kw(&py_builtin("list"), &[cell_load(&v_items, "items")]));
    if py_truthy(&v_bool(py_compare_op(">=", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_moved, "moved")]), &v_int(2)))) {
        cell_store(&v_source, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_below", &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_moved, "moved")])]));
        cell_store(&v_item, py_call_method_no_kw(&cell_load(&v_moved, "moved"), "pop", &[cell_load(&v_source, "source")]));
        cell_store(&v_target, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_below", &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_moved, "moved")])]));
        if py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_target, "target"), &cell_load(&v_source, "source")))) {
            cell_store(&v_target, py_aug_assign("+", &cell_load(&v_target, "target"), &v_int(1)));
        }
        let _ = py_call_method_no_kw(&cell_load(&v_moved, "moved"), "insert", &[cell_load(&v_target, "target"), cell_load(&v_item, "item")]);
    }
    return cell_load(&v_moved, "moved");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_insert")))) {
    cell_store(&v_inserted, py_call_no_kw(&py_builtin("list"), &[cell_load(&v_items, "items")]));
    let _ = py_call_method_no_kw(&cell_load(&v_inserted, "inserted"), "insert", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_below", &[py_bin_op("+", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_inserted, "inserted")]), &v_int(1))]), py_subscript(&cell_load(&v_values, "values"), &v_int(1))]);
    return cell_load(&v_inserted, "inserted");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_remove")))) {
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_items, "items")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_remove の空のリストからは取り除けません"]))]));
    }
    cell_store(&v_removed, py_call_no_kw(&py_builtin("list"), &[cell_load(&v_items, "items")]));
    let _ = py_call_method_no_kw(&cell_load(&v_removed, "removed"), "pop", &[py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_below", &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_removed, "removed")])])]);
    return cell_load(&v_removed, "removed");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_groups")))) {
    cell_store(&v_groups, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("グループ数")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_groups, "groups"), &v_int(1))), { let v_groups = v_groups.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_groups, "groups"), &v_int(10000))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_groups のグループ数は 1 から 10000 までで書いてください"]))]));
    }
    cell_store(&v_result, { let v_groups = v_groups.clone(); {
    let v__ = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t39_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_groups, "groups")]));
    loop {
        let Some(t40_item) = py_iter_next(&t39_iter) else { break; };
        cell_store(&v__, t40_item);
        items.push(v_list(vec![]));
    }
    v_list(items)
} });
    let t41_iter = py_iterate(&cell_load(&v_items, "items"));
    loop {
        let Some(t43_item) = py_iter_next(&t41_iter) else { break; };
        cell_store(&v_item, t43_item);
        let _ = py_call_method_no_kw(&py_subscript(&cell_load(&v_result, "result"), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_below", &[cell_load(&v_groups, "groups")])), "append", &[cell_load(&v_item, "item")]);
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_window")))) {
    cell_store(&v_size, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("大きさ")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_size, "size"), &v_int(0))), { let v_size = v_size.clone(); let v_items = v_items.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_size, "size"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")]))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_window の大きさは 0 から ", &py_fstr_value(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")]), 0, ""), " までで書いてください"]))]));
    }
    cell_store(&v_start, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_below", &[py_bin_op("+", &py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")]), &cell_load(&v_size, "size")), &v_int(1))]));
    return py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_start, "start"), &cell_load(&v_size, "size")), step: v_none() })));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_chunks")))) {
    cell_store(&v_count, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("個数")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(1))), { let v_count = v_count.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_count, "count"), &v_int(10000))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_chunks の個数は 1 から 10000 までで書いてください"]))]));
    }
    cell_store(&v_cuts, py_call_no_kw(&py_builtin("sorted"), &[{ let v_count = v_count.clone(); let v_self = v_self.clone(); let v_items = v_items.clone(); {
    let v__ = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call_no_kw(&py_builtin("range"), &[py_bin_op("-", &cell_load(&v_count, "count"), &v_int(1))])));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t44_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v__ = v__.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t44_pull = t44_pull.clone(); let v_count = v_count.clone(); let v_self = v_self.clone(); let v_items = v_items.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t45_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t45_item) = t45_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v__, t45_item);
                return Some(py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_below", &[py_bin_op("+", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")]), &v_int(1))]));
            }
        }
        _ => None,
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
    cell_store(&v_chunks, v_list(vec![]));
    cell_store(&v_start, v_int(0));
    let t46_iter = py_iterate(&cell_load(&v_cuts, "cuts"));
    loop {
        let Some(t48_item) = py_iter_next(&t46_iter) else { break; };
        cell_store(&v_cut, t48_item);
        let _ = py_call_method_no_kw(&cell_load(&v_chunks, "chunks"), "append", &[py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: cell_load(&v_cut, "cut"), step: v_none() })))]);
        cell_store(&v_start, cell_load(&v_cut, "cut"));
    }
    let _ = py_call_method_no_kw(&cell_load(&v_chunks, "chunks"), "append", &[py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: v_none(), step: v_none() })))]);
    return cell_load(&v_chunks, "chunks");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_replace")))) {
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_items, "items")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_replace の空のリストでは置き換えられません"]))]));
    }
    cell_store(&v_replaced, py_call_no_kw(&py_builtin("list"), &[cell_load(&v_items, "items")]));
    py_set_item(&cell_load(&v_replaced, "replaced"), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_below", &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_replaced, "replaced")])]), &py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
    return cell_load(&v_replaced, "replaced");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_duplicate")))) {
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_items, "items")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_duplicate の空のリストからは複製できません"]))]));
    }
    cell_store(&v_duplicated, py_call_no_kw(&py_builtin("list"), &[cell_load(&v_items, "items")]));
    cell_store(&v_index, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_below", &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_duplicated, "duplicated")])]));
    let _ = py_call_method_no_kw(&cell_load(&v_duplicated, "duplicated"), "insert", &[py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1)), py_subscript(&cell_load(&v_duplicated, "duplicated"), &cell_load(&v_index, "index"))]);
    return cell_load(&v_duplicated, "duplicated");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_shuffle_segment")))) {
    cell_store(&v_shuffled_segment, py_call_no_kw(&py_builtin("list"), &[cell_load(&v_items, "items")]));
    if py_truthy(&v_bool(py_compare_op(">=", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_shuffled_segment, "shuffled_segment")]), &v_int(2)))) {
        cell_store(&v_start, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_below", &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_shuffled_segment, "shuffled_segment")])]));
        cell_store(&v_end, py_bin_op("+", &cell_load(&v_start, "start"), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_below", &[py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_shuffled_segment, "shuffled_segment")]), &cell_load(&v_start, "start"))])));
        cell_store(&v_segment, py_subscript(&cell_load(&v_shuffled_segment, "shuffled_segment"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_end, "end"), &v_int(1)), step: v_none() }))));
        let t49_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_segment, "segment")]), &v_int(1)), v_int(0), py_unary("-", &v_int(1))]));
        loop {
            let Some(t51_item) = py_iter_next(&t49_iter) else { break; };
            cell_store(&v_index, t51_item);
            cell_store(&v_chosen, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_below", &[py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1))]));
            let t52_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_segment, "segment"), &cell_load(&v_chosen, "chosen")), py_subscript(&cell_load(&v_segment, "segment"), &cell_load(&v_index, "index"))]), 2);
            py_set_item(&cell_load(&v_segment, "segment"), &cell_load(&v_index, "index"), &t52_unpack[0].clone());
            py_set_item(&cell_load(&v_segment, "segment"), &cell_load(&v_chosen, "chosen"), &t52_unpack[1].clone());
        }
        py_set_item(&cell_load(&v_shuffled_segment, "shuffled_segment"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_end, "end"), &v_int(1)), step: v_none() })), &cell_load(&v_segment, "segment"));
    }
    return cell_load(&v_shuffled_segment, "shuffled_segment");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_prefix")))) {
    cell_store(&v_length, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_below", &[py_bin_op("+", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")]), &v_int(1))]));
    return py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_length, "length"), step: v_none() })));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_suffix")))) {
    cell_store(&v_length, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_below", &[py_bin_op("+", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")]), &v_int(1))]));
    return py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")]), &cell_load(&v_length, "length")), stop: v_none(), step: v_none() })));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_extract")))) {
    cell_store(&v_count, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("個数")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(0))), { let v_count = v_count.clone(); let v_items = v_items.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_count, "count"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")]))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_extract の個数は 0 から ", &py_fstr_value(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")]), 0, ""), " までで書いてください"]))]));
    }
    cell_store(&v_positions, py_call_no_kw(&py_builtin("list"), &[py_call_no_kw(&py_builtin("range"), &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")])])]));
    let t53_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_count, "count")]));
    loop {
        let Some(t55_item) = py_iter_next(&t53_iter) else { break; };
        cell_store(&v_index, t55_item);
        cell_store(&v_chosen, py_bin_op("+", &cell_load(&v_index, "index"), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_below", &[py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")]), &cell_load(&v_index, "index"))])));
        let t56_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_positions, "positions"), &cell_load(&v_chosen, "chosen")), py_subscript(&cell_load(&v_positions, "positions"), &cell_load(&v_index, "index"))]), 2);
        py_set_item(&cell_load(&v_positions, "positions"), &cell_load(&v_index, "index"), &t56_unpack[0].clone());
        py_set_item(&cell_load(&v_positions, "positions"), &cell_load(&v_chosen, "chosen"), &t56_unpack[1].clone());
    }
    cell_store(&v_taken_positions, py_subscript(&cell_load(&v_positions, "positions"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_count, "count"), step: v_none() }))));
    cell_store(&v_taken_set, py_call_no_kw(&py_builtin("set"), &[cell_load(&v_taken_positions, "taken_positions")]));
    return v_list(vec![{ let v_taken_positions = v_taken_positions.clone(); let v_items = v_items.clone(); {
    let v_position = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t57_iter = py_iterate(&cell_load(&v_taken_positions, "taken_positions"));
    loop {
        let Some(t58_item) = py_iter_next(&t57_iter) else { break; };
        cell_store(&v_position, t58_item);
        items.push(py_subscript(&cell_load(&v_items, "items"), &cell_load(&v_position, "position")));
    }
    v_list(items)
} }, { let v_items = v_items.clone(); let v_taken_set = v_taken_set.clone(); {
    let v_index = cell(v_unbound());
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t59_iter = py_iterate(&py_call_no_kw(&py_builtin("enumerate"), &[cell_load(&v_items, "items")]));
    loop {
        let Some(t60_item) = py_iter_next(&t59_iter) else { break; };
        let t61_unpack = py_unpack(&t60_item, 2);
        cell_store(&v_index, t61_unpack[0].clone());
        cell_store(&v_item, t61_unpack[1].clone());
        if py_truthy(&v_bool(!py_contains(&cell_load(&v_taken_set, "taken_set"), &cell_load(&v_index, "index")))) {
            items.push(cell_load(&v_item, "item"));
        }
    }
    v_list(items)
} }]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_remove_many")))) {
    cell_store(&v_count, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("個数")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(0))), { let v_count = v_count.clone(); let v_items = v_items.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_count, "count"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")]))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_remove_many の個数は 0 から ", &py_fstr_value(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")]), 0, ""), " までで書いてください"]))]));
    }
    cell_store(&v_positions, py_call_no_kw(&py_builtin("list"), &[py_call_no_kw(&py_builtin("range"), &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")])])]));
    let t62_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_count, "count")]));
    loop {
        let Some(t64_item) = py_iter_next(&t62_iter) else { break; };
        cell_store(&v_index, t64_item);
        cell_store(&v_chosen, py_bin_op("+", &cell_load(&v_index, "index"), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_below", &[py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")]), &cell_load(&v_index, "index"))])));
        let t65_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_positions, "positions"), &cell_load(&v_chosen, "chosen")), py_subscript(&cell_load(&v_positions, "positions"), &cell_load(&v_index, "index"))]), 2);
        py_set_item(&cell_load(&v_positions, "positions"), &cell_load(&v_index, "index"), &t65_unpack[0].clone());
        py_set_item(&cell_load(&v_positions, "positions"), &cell_load(&v_chosen, "chosen"), &t65_unpack[1].clone());
    }
    cell_store(&v_removed_set, py_call_no_kw(&py_builtin("set"), &[py_subscript(&cell_load(&v_positions, "positions"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_count, "count"), step: v_none() })))]));
    return { let v_items = v_items.clone(); let v_removed_set = v_removed_set.clone(); {
    let v_index = cell(v_unbound());
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t66_iter = py_iterate(&py_call_no_kw(&py_builtin("enumerate"), &[cell_load(&v_items, "items")]));
    loop {
        let Some(t67_item) = py_iter_next(&t66_iter) else { break; };
        let t68_unpack = py_unpack(&t67_item, 2);
        cell_store(&v_index, t68_unpack[0].clone());
        cell_store(&v_item, t68_unpack[1].clone());
        if py_truthy(&v_bool(!py_contains(&cell_load(&v_removed_set, "removed_set"), &cell_load(&v_index, "index")))) {
            items.push(cell_load(&v_item, "item"));
        }
    }
    v_list(items)
} };
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_rotate_segment")))) {
    cell_store(&v_rotated, py_call_no_kw(&py_builtin("list"), &[cell_load(&v_items, "items")]));
    if py_truthy(&v_bool(py_compare_op(">=", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_rotated, "rotated")]), &v_int(2)))) {
        cell_store(&v_start, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_below", &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_rotated, "rotated")])]));
        cell_store(&v_end, py_bin_op("+", &cell_load(&v_start, "start"), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_below", &[py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_rotated, "rotated")]), &cell_load(&v_start, "start"))])));
        cell_store(&v_segment, py_subscript(&cell_load(&v_rotated, "rotated"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_end, "end"), &v_int(1)), step: v_none() }))));
        if py_truthy(&v_bool(py_compare_op(">=", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_segment, "segment")]), &v_int(2)))) {
            cell_store(&v_offset, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_below", &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_segment, "segment")])]));
            cell_store(&v_segment, py_bin_op("+", &py_subscript(&cell_load(&v_segment, "segment"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_offset, "offset"), stop: v_none(), step: v_none() }))), &py_subscript(&cell_load(&v_segment, "segment"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_offset, "offset"), step: v_none() })))));
            py_set_item(&cell_load(&v_rotated, "rotated"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_end, "end"), &v_int(1)), step: v_none() })), &cell_load(&v_segment, "segment"));
        }
    }
    return cell_load(&v_rotated, "rotated");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_segment")))) {
    cell_store(&v_start, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_below", &[py_bin_op("+", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")]), &v_int(1))]));
    cell_store(&v_length, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_below", &[py_bin_op("+", &py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")]), &cell_load(&v_start, "start")), &v_int(1))]));
    return py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_start, "start"), &cell_load(&v_length, "length")), step: v_none() })));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_drop_segment")))) {
    cell_store(&v_start, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_below", &[py_bin_op("+", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")]), &v_int(1))]));
    cell_store(&v_length, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_below", &[py_bin_op("+", &py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")]), &cell_load(&v_start, "start")), &v_int(1))]));
    return py_bin_op("+", &py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_start, "start"), step: v_none() }))), &py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_bin_op("+", &cell_load(&v_start, "start"), &cell_load(&v_length, "length")), stop: v_none(), step: v_none() }))));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_stride")))) {
    cell_store(&v_step, py_bin_op("+", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_below", &[py_call_no_kw(&py_builtin("max"), &[v_int(1), py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")])])]), &v_int(1)));
    cell_store(&v_offset, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_below", &[cell_load(&v_step, "step")]));
    return py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_offset, "offset"), stop: v_none(), step: cell_load(&v_step, "step") })));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_reverse_prefix")))) {
    cell_store(&v_length, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_below", &[py_bin_op("+", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")]), &v_int(1))]));
    return py_bin_op("+", &py_call_no_kw(&py_builtin("list"), &[py_call_no_kw(&py_builtin("reversed"), &[py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_length, "length"), step: v_none() })))])]), &py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_length, "length"), stop: v_none(), step: v_none() }))));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_reverse_suffix")))) {
    cell_store(&v_length, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_below", &[py_bin_op("+", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")]), &v_int(1))]));
    cell_store(&v_start, py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")]), &cell_load(&v_length, "length")));
    return py_bin_op("+", &py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_start, "start"), step: v_none() }))), &py_call_no_kw(&py_builtin("list"), &[py_call_no_kw(&py_builtin("reversed"), &[py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: v_none(), step: v_none() })))])]));
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("random_shuffle_prefix"), v_str("random_shuffle_suffix"), v_str("random_rotate_prefix"), v_str("random_rotate_suffix")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_length, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_below", &[py_bin_op("+", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")]), &v_int(1))]));
    if py_truthy(&py_call_method_no_kw(&cell_load(&v_name, "name"), "endswith", &[v_str("_prefix")])) {
        cell_store(&v_part, py_call_no_kw(&py_builtin("list"), &[py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_length, "length"), step: v_none() })))]));
        cell_store(&v_rest, py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_length, "length"), stop: v_none(), step: v_none() }))));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_shuffle_prefix")))) {
            let t69_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_part, "part")]), &v_int(1)), v_int(0), py_unary("-", &v_int(1))]));
            loop {
                let Some(t71_item) = py_iter_next(&t69_iter) else { break; };
                cell_store(&v_index, t71_item);
                cell_store(&v_chosen, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_below", &[py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1))]));
                let t72_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_part, "part"), &cell_load(&v_chosen, "chosen")), py_subscript(&cell_load(&v_part, "part"), &cell_load(&v_index, "index"))]), 2);
                py_set_item(&cell_load(&v_part, "part"), &cell_load(&v_index, "index"), &t72_unpack[0].clone());
                py_set_item(&cell_load(&v_part, "part"), &cell_load(&v_chosen, "chosen"), &t72_unpack[1].clone());
            }
        } else {
            if py_truthy(&v_bool(py_compare_op(">=", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_part, "part")]), &v_int(2)))) {
                cell_store(&v_offset, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_below", &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_part, "part")])]));
                cell_store(&v_part, py_bin_op("+", &py_subscript(&cell_load(&v_part, "part"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_offset, "offset"), stop: v_none(), step: v_none() }))), &py_subscript(&cell_load(&v_part, "part"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_offset, "offset"), step: v_none() })))));
            }
        }
        return py_bin_op("+", &cell_load(&v_part, "part"), &cell_load(&v_rest, "rest"));
    }
    cell_store(&v_start, py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")]), &cell_load(&v_length, "length")));
    cell_store(&v_part, py_call_no_kw(&py_builtin("list"), &[py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: v_none(), step: v_none() })))]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_shuffle_suffix")))) {
        let t73_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_part, "part")]), &v_int(1)), v_int(0), py_unary("-", &v_int(1))]));
        loop {
            let Some(t75_item) = py_iter_next(&t73_iter) else { break; };
            cell_store(&v_index, t75_item);
            cell_store(&v_chosen, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_below", &[py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1))]));
            let t76_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_part, "part"), &cell_load(&v_chosen, "chosen")), py_subscript(&cell_load(&v_part, "part"), &cell_load(&v_index, "index"))]), 2);
            py_set_item(&cell_load(&v_part, "part"), &cell_load(&v_index, "index"), &t76_unpack[0].clone());
            py_set_item(&cell_load(&v_part, "part"), &cell_load(&v_chosen, "chosen"), &t76_unpack[1].clone());
        }
    } else {
        if py_truthy(&v_bool(py_compare_op(">=", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_part, "part")]), &v_int(2)))) {
            cell_store(&v_offset, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_below", &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_part, "part")])]));
            cell_store(&v_part, py_bin_op("+", &py_subscript(&cell_load(&v_part, "part"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_offset, "offset"), stop: v_none(), step: v_none() }))), &py_subscript(&cell_load(&v_part, "part"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_offset, "offset"), step: v_none() })))));
        }
    }
    return py_bin_op("+", &py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_start, "start"), step: v_none() }))), &cell_load(&v_part, "part"));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_interleave_halves")))) {
    cell_store(&v_first_start, v_bool(py_compare_op("<", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]), &v_float(0.5))));
    cell_store(&v_middle, py_bin_op("//", &py_bin_op("+", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")]), &v_int(1)), &v_int(2)));
    cell_store(&v_first, py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_middle, "middle"), step: v_none() }))));
    cell_store(&v_second, py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_middle, "middle"), stop: v_none(), step: v_none() }))));
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_first_start, "first_start")))) {
        let t77_unpack = py_unpack(&v_tuple(vec![cell_load(&v_second, "second"), cell_load(&v_first, "first")]), 2);
        cell_store(&v_first, t77_unpack[0].clone());
        cell_store(&v_second, t77_unpack[1].clone());
    }
    cell_store(&v_result, v_list(vec![]));
    let t78_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[py_call_no_kw(&py_builtin("max"), &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_first, "first")]), py_call_no_kw(&py_builtin("len"), &[cell_load(&v_second, "second")])])]));
    loop {
        let Some(t80_item) = py_iter_next(&t78_iter) else { break; };
        cell_store(&v_index, t80_item);
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_index, "index"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_first, "first")])))) {
            let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[py_subscript(&cell_load(&v_first, "first"), &cell_load(&v_index, "index"))]);
        }
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_index, "index"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_second, "second")])))) {
            let _ = py_call_method_no_kw(&cell_load(&v_result, "result"), "append", &[py_subscript(&cell_load(&v_second, "second"), &cell_load(&v_index, "index"))]);
        }
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("random_shuffle_even"), v_str("random_shuffle_odd")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_offset, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_shuffle_even")))), move || v_int(0), move || v_int(1)));
    cell_store(&v_positions, py_call_no_kw(&py_builtin("list"), &[py_call_no_kw(&py_builtin("range"), &[cell_load(&v_offset, "offset"), py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")]), v_int(2)])]));
    cell_store(&v_part, { let v_positions = v_positions.clone(); let v_items = v_items.clone(); {
    let v_position = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t81_iter = py_iterate(&cell_load(&v_positions, "positions"));
    loop {
        let Some(t82_item) = py_iter_next(&t81_iter) else { break; };
        cell_store(&v_position, t82_item);
        items.push(py_subscript(&cell_load(&v_items, "items"), &cell_load(&v_position, "position")));
    }
    v_list(items)
} });
    let t83_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_part, "part")]), &v_int(1)), v_int(0), py_unary("-", &v_int(1))]));
    loop {
        let Some(t85_item) = py_iter_next(&t83_iter) else { break; };
        cell_store(&v_index, t85_item);
        cell_store(&v_chosen, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_below", &[py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1))]));
        let t86_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_part, "part"), &cell_load(&v_chosen, "chosen")), py_subscript(&cell_load(&v_part, "part"), &cell_load(&v_index, "index"))]), 2);
        py_set_item(&cell_load(&v_part, "part"), &cell_load(&v_index, "index"), &t86_unpack[0].clone());
        py_set_item(&cell_load(&v_part, "part"), &cell_load(&v_chosen, "chosen"), &t86_unpack[1].clone());
    }
    cell_store(&v_shuffled, py_call_no_kw(&py_builtin("list"), &[cell_load(&v_items, "items")]));
    let t87_iter = py_iterate(&py_call(&py_builtin("zip"), &[cell_load(&v_positions, "positions"), cell_load(&v_part, "part")], &py_kwargs(vec![(Some("strict"), v_bool(true))])));
    loop {
        let Some(t89_item) = py_iter_next(&t87_iter) else { break; };
        let t90_unpack = py_unpack(&t89_item, 2);
        cell_store(&v_position, t90_unpack[0].clone());
        cell_store(&v_item, t90_unpack[1].clone());
        py_set_item(&cell_load(&v_shuffled, "shuffled"), &cell_load(&v_position, "position"), &cell_load(&v_item, "item"));
    }
    return cell_load(&v_shuffled, "shuffled");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_shuffle_pairs")))) {
    cell_store(&v_paired, py_call_no_kw(&py_builtin("list"), &[cell_load(&v_items, "items")]));
    let t91_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(0), py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_paired, "paired")]), &v_int(1)), v_int(2)]));
    loop {
        let Some(t93_item) = py_iter_next(&t91_iter) else { break; };
        cell_store(&v_index, t93_item);
        if py_truthy(&v_bool(py_compare_op("<", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]), &v_float(0.5)))) {
            let t94_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_paired, "paired"), &py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1))), py_subscript(&cell_load(&v_paired, "paired"), &cell_load(&v_index, "index"))]), 2);
            py_set_item(&cell_load(&v_paired, "paired"), &cell_load(&v_index, "index"), &t94_unpack[0].clone());
            py_set_item(&cell_load(&v_paired, "paired"), &py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1)), &t94_unpack[1].clone());
        }
    }
    return cell_load(&v_paired, "paired");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_permute_blocks")))) {
    cell_store(&v_size, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("大きさ")]));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_size, "size"), &v_int(1)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の大きさは 1 以上で書いてください"]))]));
    }
    cell_store(&v_blocks, { let v_items = v_items.clone(); let v_size = v_size.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t95_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(0), py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")]), cell_load(&v_size, "size")]));
    loop {
        let Some(t96_item) = py_iter_next(&t95_iter) else { break; };
        cell_store(&v_index, t96_item);
        items.push(py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_index, "index"), stop: py_bin_op("+", &cell_load(&v_index, "index"), &cell_load(&v_size, "size")), step: v_none() }))));
    }
    v_list(items)
} });
    let t97_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_blocks, "blocks")]), &v_int(1)), v_int(0), py_unary("-", &v_int(1))]));
    loop {
        let Some(t99_item) = py_iter_next(&t97_iter) else { break; };
        cell_store(&v_index, t99_item);
        cell_store(&v_chosen, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_below", &[py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1))]));
        let t100_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_blocks, "blocks"), &cell_load(&v_chosen, "chosen")), py_subscript(&cell_load(&v_blocks, "blocks"), &cell_load(&v_index, "index"))]), 2);
        py_set_item(&cell_load(&v_blocks, "blocks"), &cell_load(&v_index, "index"), &t100_unpack[0].clone());
        py_set_item(&cell_load(&v_blocks, "blocks"), &cell_load(&v_chosen, "chosen"), &t100_unpack[1].clone());
    }
    return { let v_blocks = v_blocks.clone(); {
    let v_block = cell(v_unbound());
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t101_iter = py_iterate(&cell_load(&v_blocks, "blocks"));
    loop {
        let Some(t102_item) = py_iter_next(&t101_iter) else { break; };
        cell_store(&v_block, t102_item);
        let t103_iter = py_iterate(&cell_load(&v_block, "block"));
        loop {
            let Some(t104_item) = py_iter_next(&t103_iter) else { break; };
            cell_store(&v_item, t104_item);
            items.push(cell_load(&v_item, "item"));
        }
    }
    v_list(items)
} };
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_tournament")))) {
    cell_store(&v_entrants, py_call_no_kw(&py_builtin("list"), &[cell_load(&v_items, "items")]));
    if py_truthy(&v_bool(py_compare_op("<", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_entrants, "entrants")]), &v_int(2)))) {
        return cell_load(&v_entrants, "entrants");
    }
    let t105_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_entrants, "entrants")]), &v_int(1)), v_int(0), py_unary("-", &v_int(1))]));
    loop {
        let Some(t107_item) = py_iter_next(&t105_iter) else { break; };
        cell_store(&v_index, t107_item);
        cell_store(&v_chosen, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_below", &[py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1))]));
        let t108_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_entrants, "entrants"), &cell_load(&v_chosen, "chosen")), py_subscript(&cell_load(&v_entrants, "entrants"), &cell_load(&v_index, "index"))]), 2);
        py_set_item(&cell_load(&v_entrants, "entrants"), &cell_load(&v_index, "index"), &t108_unpack[0].clone());
        py_set_item(&cell_load(&v_entrants, "entrants"), &cell_load(&v_chosen, "chosen"), &t108_unpack[1].clone());
    }
    cell_store(&v_winners, v_list(vec![]));
    let t109_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(0), py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_entrants, "entrants")]), &v_int(1)), v_int(2)]));
    loop {
        let Some(t111_item) = py_iter_next(&t109_iter) else { break; };
        cell_store(&v_index, t111_item);
        if py_truthy(&v_bool(py_compare_op("<", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]), &v_float(0.5)))) {
            let _ = py_call_method_no_kw(&cell_load(&v_winners, "winners"), "append", &[py_subscript(&cell_load(&v_entrants, "entrants"), &cell_load(&v_index, "index"))]);
        } else {
            let _ = py_call_method_no_kw(&cell_load(&v_winners, "winners"), "append", &[py_subscript(&cell_load(&v_entrants, "entrants"), &py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1)))]);
        }
    }
    if py_truthy(&v_bool(py_eq(&py_bin_op("%", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_entrants, "entrants")]), &v_int(2)), &v_int(1)))) {
        let _ = py_call_method_no_kw(&cell_load(&v_winners, "winners"), "append", &[py_subscript(&cell_load(&v_entrants, "entrants"), &py_unary("-", &v_int(1)))]);
    }
    return cell_load(&v_winners, "winners");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_partition")))) {
    cell_store(&v_groups, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("グループ数")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_groups, "groups"), &v_int(1))), { let v_groups = v_groups.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_groups, "groups"), &v_int(10000))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_partition のグループ数は 1 から 10000 までで書いてください"]))]));
    }
    cell_store(&v_shuffled, py_call_no_kw(&py_builtin("list"), &[cell_load(&v_items, "items")]));
    let t112_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_shuffled, "shuffled")]), &v_int(1)), v_int(0), py_unary("-", &v_int(1))]));
    loop {
        let Some(t114_item) = py_iter_next(&t112_iter) else { break; };
        cell_store(&v_index, t114_item);
        cell_store(&v_chosen, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_below", &[py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1))]));
        let t115_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_shuffled, "shuffled"), &cell_load(&v_chosen, "chosen")), py_subscript(&cell_load(&v_shuffled, "shuffled"), &cell_load(&v_index, "index"))]), 2);
        py_set_item(&cell_load(&v_shuffled, "shuffled"), &cell_load(&v_index, "index"), &t115_unpack[0].clone());
        py_set_item(&cell_load(&v_shuffled, "shuffled"), &cell_load(&v_chosen, "chosen"), &t115_unpack[1].clone());
    }
    cell_store(&v_result, { let v_groups = v_groups.clone(); {
    let v__ = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t116_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_groups, "groups")]));
    loop {
        let Some(t117_item) = py_iter_next(&t116_iter) else { break; };
        cell_store(&v__, t117_item);
        items.push(v_list(vec![]));
    }
    v_list(items)
} });
    let t118_iter = py_iterate(&py_call_no_kw(&py_builtin("enumerate"), &[cell_load(&v_shuffled, "shuffled")]));
    loop {
        let Some(t120_item) = py_iter_next(&t118_iter) else { break; };
        let t121_unpack = py_unpack(&t120_item, 2);
        cell_store(&v_index, t121_unpack[0].clone());
        cell_store(&v_item, t121_unpack[1].clone());
        let _ = py_call_method_no_kw(&py_subscript(&cell_load(&v_result, "result"), &py_bin_op("%", &cell_load(&v_index, "index"), &cell_load(&v_groups, "groups"))), "append", &[cell_load(&v_item, "item")]);
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_derangement")))) {
    if py_truthy(&v_bool(py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")]), &v_int(1)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_derangement は要素が 1 個のリストでは元の位置を避けられません"]))]));
    }
    cell_store(&v_positions, py_call_no_kw(&py_builtin("list"), &[py_call_no_kw(&py_builtin("range"), &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")])])]));
    let t122_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_positions, "positions")]), &v_int(1)), v_int(0), py_unary("-", &v_int(1))]));
    loop {
        let Some(t124_item) = py_iter_next(&t122_iter) else { break; };
        cell_store(&v_index, t124_item);
        cell_store(&v_chosen, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_below", &[py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1))]));
        let t125_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_positions, "positions"), &cell_load(&v_chosen, "chosen")), py_subscript(&cell_load(&v_positions, "positions"), &cell_load(&v_index, "index"))]), 2);
        py_set_item(&cell_load(&v_positions, "positions"), &cell_load(&v_index, "index"), &t125_unpack[0].clone());
        py_set_item(&cell_load(&v_positions, "positions"), &cell_load(&v_chosen, "chosen"), &t125_unpack[1].clone());
    }
    cell_store(&v_fixed, { let v_positions = v_positions.clone(); {
    let v_index = cell(v_unbound());
    let v_position = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t126_iter = py_iterate(&py_call_no_kw(&py_builtin("enumerate"), &[cell_load(&v_positions, "positions")]));
    loop {
        let Some(t127_item) = py_iter_next(&t126_iter) else { break; };
        let t128_unpack = py_unpack(&t127_item, 2);
        cell_store(&v_index, t128_unpack[0].clone());
        cell_store(&v_position, t128_unpack[1].clone());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_index, "index"), &cell_load(&v_position, "position")))) {
            items.push(cell_load(&v_index, "index"));
        }
    }
    v_list(items)
} });
    if py_truthy(&v_bool(py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_fixed, "fixed")]), &v_int(1)))) {
        cell_store(&v_target, py_subscript(&cell_load(&v_fixed, "fixed"), &v_int(0)));
        cell_store(&v_other, py_cond(py_truthy(&v_bool(!py_eq(&cell_load(&v_target, "target"), &v_int(0)))), move || v_int(0), move || v_int(1)));
        let t129_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_positions, "positions"), &cell_load(&v_other, "other")), py_subscript(&cell_load(&v_positions, "positions"), &cell_load(&v_target, "target"))]), 2);
        py_set_item(&cell_load(&v_positions, "positions"), &cell_load(&v_target, "target"), &t129_unpack[0].clone());
        py_set_item(&cell_load(&v_positions, "positions"), &cell_load(&v_other, "other"), &t129_unpack[1].clone());
    } else {
        if py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_fixed, "fixed")]), &v_int(1)))) {
            cell_store(&v_rotated, py_bin_op("+", &py_subscript(&cell_load(&v_fixed, "fixed"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))), &py_subscript(&cell_load(&v_fixed, "fixed"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: v_int(1), step: v_none() })))));
            let t130_iter = py_iterate(&py_call(&py_builtin("zip"), &[cell_load(&v_fixed, "fixed"), cell_load(&v_rotated, "rotated")], &py_kwargs(vec![(Some("strict"), v_bool(true))])));
            loop {
                let Some(t132_item) = py_iter_next(&t130_iter) else { break; };
                let t133_unpack = py_unpack(&t132_item, 2);
                cell_store(&v_index, t133_unpack[0].clone());
                cell_store(&v_position, t133_unpack[1].clone());
                py_set_item(&cell_load(&v_positions, "positions"), &cell_load(&v_index, "index"), &cell_load(&v_position, "position"));
            }
        }
    }
    return { let v_positions = v_positions.clone(); let v_items = v_items.clone(); {
    let v_position = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t134_iter = py_iterate(&cell_load(&v_positions, "positions"));
    loop {
        let Some(t135_item) = py_iter_next(&t134_iter) else { break; };
        cell_store(&v_position, t135_item);
        items.push(py_subscript(&cell_load(&v_items, "items"), &cell_load(&v_position, "position")));
    }
    v_list(items)
} };
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("random_shuffle_blocks"), v_str("random_reverse_blocks"), v_str("random_rotate_blocks")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_size, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("大きさ")]));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_size, "size"), &v_int(1)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の大きさは 1 以上で書いてください"]))]));
    }
    cell_store(&v_blocks, { let v_items = v_items.clone(); let v_size = v_size.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t136_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(0), py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")]), cell_load(&v_size, "size")]));
    loop {
        let Some(t137_item) = py_iter_next(&t136_iter) else { break; };
        cell_store(&v_index, t137_item);
        items.push(py_call_no_kw(&py_builtin("list"), &[py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_index, "index"), stop: py_bin_op("+", &cell_load(&v_index, "index"), &cell_load(&v_size, "size")), step: v_none() })))]));
    }
    v_list(items)
} });
    let t138_iter = py_iterate(&cell_load(&v_blocks, "blocks"));
    loop {
        let Some(t140_item) = py_iter_next(&t138_iter) else { break; };
        cell_store(&v_block, t140_item);
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_shuffle_blocks")))) {
            let t141_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_block, "block")]), &v_int(1)), v_int(0), py_unary("-", &v_int(1))]));
            loop {
                let Some(t143_item) = py_iter_next(&t141_iter) else { break; };
                cell_store(&v_index, t143_item);
                cell_store(&v_chosen, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_below", &[py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1))]));
                let t144_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_block, "block"), &cell_load(&v_chosen, "chosen")), py_subscript(&cell_load(&v_block, "block"), &cell_load(&v_index, "index"))]), 2);
                py_set_item(&cell_load(&v_block, "block"), &cell_load(&v_index, "index"), &t144_unpack[0].clone());
                py_set_item(&cell_load(&v_block, "block"), &cell_load(&v_chosen, "chosen"), &t144_unpack[1].clone());
            }
        } else {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_reverse_blocks")))) {
                if py_truthy(&v_bool(py_compare_op("<", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]), &v_float(0.5)))) {
                    let _ = py_call_method_no_kw(&cell_load(&v_block, "block"), "reverse", &[]);
                }
            } else {
                cell_store(&v_offset, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_below", &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_block, "block")])]));
                py_set_item(&cell_load(&v_block, "block"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: v_none(), step: v_none() })), &py_bin_op("+", &py_subscript(&cell_load(&v_block, "block"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_offset, "offset"), stop: v_none(), step: v_none() }))), &py_subscript(&cell_load(&v_block, "block"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_offset, "offset"), step: v_none() })))));
            }
        }
    }
    return { let v_blocks = v_blocks.clone(); {
    let v_block = cell(v_unbound());
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t145_iter = py_iterate(&cell_load(&v_blocks, "blocks"));
    loop {
        let Some(t146_item) = py_iter_next(&t145_iter) else { break; };
        cell_store(&v_block, t146_item);
        let t147_iter = py_iterate(&cell_load(&v_block, "block"));
        loop {
            let Some(t148_item) = py_iter_next(&t147_iter) else { break; };
            cell_store(&v_item, t148_item);
            items.push(cell_load(&v_item, "item"));
        }
    }
    v_list(items)
} };
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_shuffle_triples")))) {
    cell_store(&v_triples, { let v_items = v_items.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t149_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(0), py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")]), v_int(3)]));
    loop {
        let Some(t150_item) = py_iter_next(&t149_iter) else { break; };
        cell_store(&v_index, t150_item);
        items.push(py_call_no_kw(&py_builtin("list"), &[py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_index, "index"), stop: py_bin_op("+", &cell_load(&v_index, "index"), &v_int(3)), step: v_none() })))]));
    }
    v_list(items)
} });
    let t151_iter = py_iterate(&cell_load(&v_triples, "triples"));
    loop {
        let Some(t153_item) = py_iter_next(&t151_iter) else { break; };
        cell_store(&v_triple, t153_item);
        let t154_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_triple, "triple")]), &v_int(1)), v_int(0), py_unary("-", &v_int(1))]));
        loop {
            let Some(t156_item) = py_iter_next(&t154_iter) else { break; };
            cell_store(&v_index, t156_item);
            cell_store(&v_chosen, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_below", &[py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1))]));
            let t157_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_triple, "triple"), &cell_load(&v_chosen, "chosen")), py_subscript(&cell_load(&v_triple, "triple"), &cell_load(&v_index, "index"))]), 2);
            py_set_item(&cell_load(&v_triple, "triple"), &cell_load(&v_index, "index"), &t157_unpack[0].clone());
            py_set_item(&cell_load(&v_triple, "triple"), &cell_load(&v_chosen, "chosen"), &t157_unpack[1].clone());
        }
    }
    return { let v_triples = v_triples.clone(); {
    let v_item = cell(v_unbound());
    let v_triple = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t158_iter = py_iterate(&cell_load(&v_triples, "triples"));
    loop {
        let Some(t159_item) = py_iter_next(&t158_iter) else { break; };
        cell_store(&v_triple, t159_item);
        let t160_iter = py_iterate(&cell_load(&v_triple, "triple"));
        loop {
            let Some(t161_item) = py_iter_next(&t160_iter) else { break; };
            cell_store(&v_item, t161_item);
            items.push(cell_load(&v_item, "item"));
        }
    }
    v_list(items)
} };
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_knockout")))) {
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_items, "items")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_knockout の空のリストからは選べません"]))]));
    }
    cell_store(&v_entrants, py_call_no_kw(&py_builtin("list"), &[cell_load(&v_items, "items")]));
    let t162_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_entrants, "entrants")]), &v_int(1)), v_int(0), py_unary("-", &v_int(1))]));
    loop {
        let Some(t164_item) = py_iter_next(&t162_iter) else { break; };
        cell_store(&v_index, t164_item);
        cell_store(&v_chosen, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_below", &[py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1))]));
        let t165_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_entrants, "entrants"), &cell_load(&v_chosen, "chosen")), py_subscript(&cell_load(&v_entrants, "entrants"), &cell_load(&v_index, "index"))]), 2);
        py_set_item(&cell_load(&v_entrants, "entrants"), &cell_load(&v_index, "index"), &t165_unpack[0].clone());
        py_set_item(&cell_load(&v_entrants, "entrants"), &cell_load(&v_chosen, "chosen"), &t165_unpack[1].clone());
    }
    while py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_entrants, "entrants")]), &v_int(1)))) {
        cell_store(&v_winners, v_list(vec![]));
        let t167_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[v_int(0), py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_entrants, "entrants")]), &v_int(1)), v_int(2)]));
        loop {
            let Some(t169_item) = py_iter_next(&t167_iter) else { break; };
            cell_store(&v_index, t169_item);
            if py_truthy(&v_bool(py_compare_op("<", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]), &v_float(0.5)))) {
                let _ = py_call_method_no_kw(&cell_load(&v_winners, "winners"), "append", &[py_subscript(&cell_load(&v_entrants, "entrants"), &cell_load(&v_index, "index"))]);
            } else {
                let _ = py_call_method_no_kw(&cell_load(&v_winners, "winners"), "append", &[py_subscript(&cell_load(&v_entrants, "entrants"), &py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1)))]);
            }
        }
        if py_truthy(&v_bool(py_eq(&py_bin_op("%", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_entrants, "entrants")]), &v_int(2)), &v_int(1)))) {
            let _ = py_call_method_no_kw(&cell_load(&v_winners, "winners"), "append", &[py_subscript(&cell_load(&v_entrants, "entrants"), &py_unary("-", &v_int(1)))]);
        }
        cell_store(&v_entrants, cell_load(&v_winners, "winners"));
    }
    return py_subscript(&cell_load(&v_entrants, "entrants"), &v_int(0));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_choices")))) {
    cell_store(&v_count, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("個数")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(0))), { let v_count = v_count.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_count, "count"), &v_int(1000000))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_choices の個数は 0 から 1000000 までで書いてください"]))]));
    }
    if py_truthy(&py_and(&cell_load(&v_count, "count"), { let v_items = v_items.clone(); move || v_bool(!py_truthy(&cell_load(&v_items, "items"))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_choices の空のリストからは選べません"]))]));
    }
    return { let v_count = v_count.clone(); let v_items = v_items.clone(); let v_self = v_self.clone(); {
    let v__ = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t170_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_count, "count")]));
    loop {
        let Some(t171_item) = py_iter_next(&t170_iter) else { break; };
        cell_store(&v__, t171_item);
        items.push(py_subscript(&cell_load(&v_items, "items"), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_below", &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")])])));
    }
    v_list(items)
} };
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_choice")))) {
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_items, "items")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_choice の空のリストからは選べません"]))]));
    }
    return py_subscript(&cell_load(&v_items, "items"), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_below", &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")])]));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_sample")))) {
    cell_store(&v_count, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("個数")]));
    if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(0))), { let v_count = v_count.clone(); let v_items = v_items.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_count, "count"), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")]))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_sample の個数は 0 から ", &py_fstr_value(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")]), 0, ""), " までで書いてください"]))]));
    }
    cell_store(&v_positions, py_call_no_kw(&py_builtin("list"), &[py_call_no_kw(&py_builtin("range"), &[py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")])])]));
    let t172_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[cell_load(&v_count, "count")]));
    loop {
        let Some(t174_item) = py_iter_next(&t172_iter) else { break; };
        cell_store(&v_index, t174_item);
        cell_store(&v_chosen, py_bin_op("+", &cell_load(&v_index, "index"), &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_below", &[py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")]), &cell_load(&v_index, "index"))])));
        let t175_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_positions, "positions"), &cell_load(&v_chosen, "chosen")), py_subscript(&cell_load(&v_positions, "positions"), &cell_load(&v_index, "index"))]), 2);
        py_set_item(&cell_load(&v_positions, "positions"), &cell_load(&v_index, "index"), &t175_unpack[0].clone());
        py_set_item(&cell_load(&v_positions, "positions"), &cell_load(&v_chosen, "chosen"), &t175_unpack[1].clone());
    }
    return { let v_positions = v_positions.clone(); let v_count = v_count.clone(); let v_items = v_items.clone(); {
    let v_position = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t176_iter = py_iterate(&py_subscript(&cell_load(&v_positions, "positions"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_count, "count"), step: v_none() }))));
    loop {
        let Some(t177_item) = py_iter_next(&t176_iter) else { break; };
        cell_store(&v_position, t177_item);
        items.push(py_subscript(&cell_load(&v_items, "items"), &cell_load(&v_position, "position")));
    }
    v_list(items)
} };
}
cell_store(&v_shuffled, py_call_no_kw(&py_builtin("list"), &[cell_load(&v_items, "items")]));
let t178_iter = py_iterate(&py_call_no_kw(&py_builtin("range"), &[py_bin_op("-", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_shuffled, "shuffled")]), &v_int(1)), v_int(0), py_unary("-", &v_int(1))]));
loop {
    let Some(t180_item) = py_iter_next(&t178_iter) else { break; };
    cell_store(&v_index, t180_item);
    cell_store(&v_chosen, py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_below", &[py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1))]));
    let t181_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_shuffled, "shuffled"), &cell_load(&v_chosen, "chosen")), py_subscript(&cell_load(&v_shuffled, "shuffled"), &cell_load(&v_index, "index"))]), 2);
    py_set_item(&cell_load(&v_shuffled, "shuffled"), &cell_load(&v_index, "index"), &t181_unpack[0].clone());
    py_set_item(&cell_load(&v_shuffled, "shuffled"), &cell_load(&v_chosen, "chosen"), &t181_unpack[1].clone());
}
return cell_load(&v_shuffled, "shuffled");
})), ("_checked_weights", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t182_bound = py_bind("_checked_weights", &["items", "weights", "line", "name"], vec![], &[], vec![], args, kwargs);
let v_items = cell(t182_bound[0].clone());
let v_weights = cell(t182_bound[1].clone());
let v_line = cell(t182_bound[2].clone());
let v_name = cell(t182_bound[3].clone());
let v_self = cell(self_value.clone());
let v_checked = cell(v_unbound());
let v_total = cell(v_unbound());
let v_value = cell(v_unbound());
let v_weight = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(!py_truthy(&cell_load(&v_items, "items")))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の空のリストからは選べません"]))]));
}
if py_truthy(&v_bool(!py_eq(&py_call_no_kw(&py_builtin("len"), &[cell_load(&v_weights, "weights")]), &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_items, "items")])))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の重みは候補と同じ個数で書いてください"]))]));
}
cell_store(&v_checked, v_list(vec![]));
let t183_iter = py_iterate(&cell_load(&v_weights, "weights"));
loop {
    let Some(t185_item) = py_iter_next(&t183_iter) else { break; };
    cell_store(&v_weight, t185_item);
    cell_store(&v_value, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[cell_load(&v_weight, "weight"), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("重み")]));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の重みは0 以上で書いてください"]))]));
    }
    let _ = py_call_method_no_kw(&cell_load(&v_checked, "checked"), "append", &[cell_load(&v_value, "value")]);
}
cell_store(&v_total, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random.math"), "math"), "fsum", &[cell_load(&v_checked, "checked")]));
if py_truthy(&py_or(&v_bool(py_compare_op("<=", &cell_load(&v_total, "total"), &v_int(0))), { let v_total = v_total.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_random.math"), "math"), "isfinite", &[cell_load(&v_total, "total")]))) })) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の重みの合計は正の有限の数値で書いてください"]))]));
}
return v_tuple(vec![cell_load(&v_checked, "checked"), cell_load(&v_total, "total")]);
})), ("_weighted_pick", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t186_bound = py_bind("_weighted_pick", &["items", "checked", "total"], vec![], &[], vec![], args, kwargs);
let v_items = cell(t186_bound[0].clone());
let v_checked = cell(t186_bound[1].clone());
let v_total = cell(t186_bound[2].clone());
let v_self = cell(self_value.clone());
let v_item = cell(v_unbound());
let v_point = cell(v_unbound());
let v_running = cell(v_unbound());
let v_weight = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_point, py_bin_op("*", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_random_unit", &[]), &cell_load(&v_total, "total")));
cell_store(&v_running, v_float(0.0));
let t187_iter = py_iterate(&py_call(&py_builtin("zip"), &[cell_load(&v_items, "items"), cell_load(&v_checked, "checked")], &py_kwargs(vec![(Some("strict"), v_bool(true))])));
loop {
    let Some(t189_item) = py_iter_next(&t187_iter) else { break; };
    let t190_unpack = py_unpack(&t189_item, 2);
    cell_store(&v_item, t190_unpack[0].clone());
    cell_store(&v_weight, t190_unpack[1].clone());
    cell_store(&v_running, py_aug_assign("+", &cell_load(&v_running, "running"), &cell_load(&v_weight, "weight")));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_point, "point"), &cell_load(&v_running, "running")))) {
        return cell_load(&v_item, "item");
    }
}
let t191_iter = py_iterate(&py_call(&py_builtin("zip"), &[py_call_no_kw(&py_builtin("reversed"), &[cell_load(&v_items, "items")]), py_call_no_kw(&py_builtin("reversed"), &[cell_load(&v_checked, "checked")])], &py_kwargs(vec![(Some("strict"), v_bool(true))])));
loop {
    let Some(t193_item) = py_iter_next(&t191_iter) else { break; };
    let t194_unpack = py_unpack(&t193_item, 2);
    cell_store(&v_item, t194_unpack[0].clone());
    cell_store(&v_weight, t194_unpack[1].clone());
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_weight, "weight"), &v_int(0)))) {
        return cell_load(&v_item, "item");
    }
}
py_raise_obj(&py_call_no_kw(&py_builtin("AssertionError"), &[v_str("unreachable")]));
})), ("_probability", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t195_bound = py_bind("_probability", &["value", "line", "name", "label"], vec![v_str("確率")], &[], vec![], args, kwargs);
let v_value = cell(t195_bound[0].clone());
let v_line = cell(t195_bound[1].clone());
let v_name = cell(t195_bound[2].clone());
let v_label = cell(t195_bound[3].clone());
let v_self = cell(self_value.clone());
let v_result = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
cell_store(&v_result, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_bound", &[cell_load(&v_value, "value"), cell_load(&v_line, "line"), cell_load(&v_name, "name"), cell_load(&v_label, "label")]));
if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_result, "result"), &v_int(0))), { let v_result = v_result.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_result, "result"), &v_int(1))) })) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_random.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の", &py_fstr_value(&cell_load(&v_label, "label"), 0, ""), "は 0 から 1 までで書いてください"]))]));
}
return cell_load(&v_result, "result");
}))], t1_class_vars.clone());
    g_set("_evaluator_random._RandomMixin", t196_class);
}
