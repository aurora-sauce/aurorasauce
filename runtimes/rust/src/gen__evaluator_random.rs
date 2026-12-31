// 📌 生成コード: src/asl/_evaluator_random.py から gen.py で変換（手編集しない）
#![allow(unused_variables, unused_mut, dead_code)]
use crate::*;

pub fn asl_init__evaluator_random() {
    g_set("_evaluator_random.hashlib", py_module_of("hashlib"));
    g_set("_evaluator_random.math", py_module_of("math"));
    g_set("_evaluator_random._MASK64", py_load_global(&g_get("_evaluator_common._MASK64"), "_MASK64"));
    g_set("_evaluator_random.AslRuntimeError", py_load_global(&g_get("_evaluator_common.AslRuntimeError"), "AslRuntimeError"));
    g_set("_evaluator_random._is_number", py_load_global(&g_get("_evaluator_common._is_number"), "_is_number"));
    let t1_class_vars: std::rc::Rc<std::cell::RefCell<std::collections::HashMap<String, Value>>> = std::rc::Rc::new(std::cell::RefCell::new(std::collections::HashMap::new()));
    let t229_class = py_make_class("_RandomMixin", vec![], vec![("_random_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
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
py_run_func({ let v_block = v_block.clone(); let v_blocks = v_blocks.clone(); let v_checked = v_checked.clone(); let v_chosen = v_chosen.clone(); let v_chunks = v_chunks.clone(); let v_count = v_count.clone(); let v_cut = v_cut.clone(); let v_cuts = v_cuts.clone(); let v_digest = v_digest.clone(); let v_duplicated = v_duplicated.clone(); let v_end = v_end.clone(); let v_entrants = v_entrants.clone(); let v_first = v_first.clone(); let v_first_index = v_first_index.clone(); let v_first_start = v_first_start.clone(); let v_fixed = v_fixed.clone(); let v_groups = v_groups.clone(); let v_high = v_high.clone(); let v_index = v_index.clone(); let v_inserted = v_inserted.clone(); let v_item = v_item.clone(); let v_items = v_items.clone(); let v_keyed = v_keyed.clone(); let v_keyed_order = v_keyed_order.clone(); let v_length = v_length.clone(); let v_line = v_line.clone(); let v_low = v_low.clone(); let v_merged = v_merged.clone(); let v_middle = v_middle.clone(); let v_moved = v_moved.clone(); let v_name = v_name.clone(); let v_offset = v_offset.clone(); let v_order = v_order.clone(); let v_other = v_other.clone(); let v_others = v_others.clone(); let v_paired = v_paired.clone(); let v_part = v_part.clone(); let v_position = v_position.clone(); let v_positions = v_positions.clone(); let v_positive = v_positive.clone(); let v_probability = v_probability.clone(); let v_remaining_first = v_remaining_first.clone(); let v_remaining_second = v_remaining_second.clone(); let v_removed = v_removed.clone(); let v_removed_set = v_removed_set.clone(); let v_replaced = v_replaced.clone(); let v_rest = v_rest.clone(); let v_result = v_result.clone(); let v_reversed_items = v_reversed_items.clone(); let v_rotated = v_rotated.clone(); let v_second = v_second.clone(); let v_second_index = v_second_index.clone(); let v_seed = v_seed.clone(); let v_segment = v_segment.clone(); let v_self = v_self.clone(); let v_shuffled = v_shuffled.clone(); let v_shuffled_pairs = v_shuffled_pairs.clone(); let v_shuffled_segment = v_shuffled_segment.clone(); let v_size = v_size.clone(); let v_source = v_source.clone(); let v_start = v_start.clone(); let v_step = v_step.clone(); let v_swapped = v_swapped.clone(); let v_taken_positions = v_taken_positions.clone(); let v_taken_set = v_taken_set.clone(); let v_target = v_target.clone(); let v_total = v_total.clone(); let v_triple = v_triple.clone(); let v_triples = v_triples.clone(); let v_unit = v_unit.clone(); let v_value = v_value.clone(); let v_values = v_values.clone(); let v_weights = v_weights.clone(); let v_width = v_width.clone(); let v_winners = v_winners.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("seed")))) {
        cell_store(&v_value, py_subscript(&cell_load(&v_values, "values"), &v_int(0)));
        if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("str")], &Vec::new())) {
            cell_store(&v_digest, py_call(&py_attr(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random.hashlib"), "hashlib"), "sha256"), &vec![py_call(&py_attr(&cell_load(&v_value, "value"), "encode"), &vec![v_str("utf-8")], &Vec::new())], &Vec::new()), "digest"), &Vec::new(), &Vec::new()));
            py_set_attr(&cell_load(&v_self, "self"), "_random_state", py_call(&py_attr(&py_builtin("int"), "from_bytes"), &vec![py_subscript(&cell_load(&v_digest, "digest"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: v_int(8), step: v_none() }))), v_str("big")], &Vec::new()));
            signal_return(cell_load(&v_value, "value"));
        }
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_load_global(&g_get("_evaluator_random._is_number"), "_is_number"), &vec![cell_load(&v_value, "value")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": seed の種は整数か文字列で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_seed, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![cell_load(&v_value, "value"), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("種")], &Vec::new()));
        py_set_attr(&cell_load(&v_self, "self"), "_random_state", py_bin_op("&", &cell_load(&v_seed, "seed"), &py_load_global(&g_get("_evaluator_random._MASK64"), "_MASK64")));
        signal_return(cell_load(&v_seed, "seed"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random")))) {
        cell_store(&v_low, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("下限")], &Vec::new()));
        cell_store(&v_high, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("上限")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_low, "low"), &cell_load(&v_high, "high")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random の下限は上限以下で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_compare_op(">=", &py_bin_op("-", &cell_load(&v_high, "high"), &cell_load(&v_low, "low")), &py_bin_op("<<", &v_int(1), &v_int(64))))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random の範囲が大きすぎます"]))], &Vec::new()));
        }
        signal_return(py_bin_op("+", &cell_load(&v_low, "low"), &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_below"), &vec![py_bin_op("+", &py_bin_op("-", &cell_load(&v_high, "high"), &cell_load(&v_low, "low")), &v_int(1))], &Vec::new())));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_decimal")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_decimal_between")))) {
        cell_store(&v_low, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("下限")], &Vec::new()));
        cell_store(&v_high, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("上限")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_low, "low"), &cell_load(&v_high, "high")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の下限は上限以下で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_width, py_bin_op("-", &cell_load(&v_high, "high"), &cell_load(&v_low, "low")));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random.math"), "math"), "isfinite"), &vec![cell_load(&v_width, "width")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の範囲が大きすぎます"]))], &Vec::new()));
        }
        cell_store(&v_unit, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_width, "width"), &v_int(0)))) {
            signal_return(cell_load(&v_low, "low"));
        }
        cell_store(&v_result, py_bin_op("+", &cell_load(&v_low, "low"), &py_bin_op("*", &cell_load(&v_width, "width"), &cell_load(&v_unit, "unit"))));
        if py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_result, "result"), &cell_load(&v_high, "high")))) {
            cell_store(&v_result, py_call(&py_attr(&py_load_global(&g_get("_evaluator_random.math"), "math"), "nextafter"), &vec![cell_load(&v_high, "high"), cell_load(&v_low, "low")], &Vec::new()));
        }
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_result, "result"), &cell_load(&v_low, "low")))) {
            cell_store(&v_result, cell_load(&v_low, "low"));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("random_chance"), v_str("random_normal"), v_str("random_triangular"), v_str("random_exponential"), v_str("random_poisson"), v_str("random_binomial"), v_str("random_geometric"), v_str("roll_dice"), v_str("random_lottery"), v_str("random_walk"), v_str("random_lognormal"), v_str("random_beta"), v_str("random_gamma"), v_str("random_weibull"), v_str("random_cauchy"), v_str("random_laplace"), v_str("random_negative_binomial"), v_str("random_hypergeometric"), v_str("random_student_t"), v_str("random_chi_squared"), v_str("random_f_distribution"), v_str("random_pareto"), v_str("random_rayleigh"), v_str("random_gumbel"), v_str("random_logistic"), v_str("random_multinomial"), v_str("random_dirichlet"), v_str("random_beta_prime"), v_str("random_burr"), v_str("random_frechet"), v_str("random_gompertz"), v_str("random_power"), v_str("random_von_mises"), v_str("random_inverse_gaussian"), v_str("random_bernoulli"), v_str("random_rademacher"), v_str("random_half_normal"), v_str("random_half_cauchy"), v_str("random_maxwell"), v_str("random_nakagami"), v_str("random_rice"), v_str("random_levy"), v_str("random_log_series"), v_str("random_zipf"), v_str("random_kumaraswamy"), v_str("random_arcsine"), v_str("random_wigner_semicircle"), v_str("random_yule_simon"), v_str("random_borel"), v_str("random_beta_binomial"), v_str("random_zero_inflated_poisson"), v_str("random_truncated_normal"), v_str("random_erlang"), v_str("random_inverse_gamma"), v_str("random_lomax"), v_str("random_hypsecant"), v_str("random_half_logistic"), v_str("random_reciprocal"), v_str("random_skellam"), v_str("random_sibuya"), v_str("random_chi"), v_str("random_log_logistic"), v_str("random_birnbaum_saunders"), v_str("random_raised_cosine"), v_str("random_continuous_bernoulli"), v_str("random_irwin_hall"), v_str("random_bates"), v_str("random_poisson_binomial"), v_str("random_exponential_power"), v_str("random_moyal"), v_str("random_asymmetric_laplace"), v_str("random_hermite"), v_str("random_polya_aeppli"), v_str("random_neyman_type_a"), v_str("random_discrete_uniform"), v_str("random_truncated_exponential"), v_str("random_lindley"), v_str("random_pert"), v_str("random_trapezoidal"), v_str("random_benford"), v_str("random_discrete_weibull"), v_str("random_discrete_laplace"), v_str("random_folded_normal"), v_str("random_truncated_laplace"), v_str("random_circular_uniform"), v_str("random_beta_geometric"), v_str("random_exponential_logarithmic"), v_str("random_galton_watson"), v_str("random_compound_poisson"), v_str("random_rounded_normal"), v_str("random_delaporte"), v_str("random_zero_inflated_negative_binomial")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_random_distribution_builtin"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_order")))) {
        cell_store(&v_count, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("個数")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(0))), { let v_count = v_count.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_count, "count"), &v_int(1000000))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_order の個数は 0 から 1000000 までで書いてください"]))], &Vec::new()));
        }
        cell_store(&v_order, py_call(&py_builtin("list"), &vec![py_call(&py_builtin("range"), &vec![cell_load(&v_count, "count")], &Vec::new())], &Vec::new()));
        let t3_iter = py_iterate(&py_call(&py_builtin("range"), &vec![py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_order, "order")], &Vec::new()), &v_int(1)), v_int(0), py_unary("-", &v_int(1))], &Vec::new()));
        loop {
            let Some(t5_item) = py_iter_next(&t3_iter) else { break; };
            cell_store(&v_index, t5_item);
            let t6_code = py_run_loop_body({ let v_chosen = v_chosen.clone(); let v_self = v_self.clone(); let v_index = v_index.clone(); let v_order = v_order.clone(); move || {
    cell_store(&v_chosen, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_below"), &vec![py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1))], &Vec::new()));
    let t7_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_order, "order"), &cell_load(&v_chosen, "chosen")), py_subscript(&cell_load(&v_order, "order"), &cell_load(&v_index, "index"))]), 2);
    py_set_item(&cell_load(&v_order, "order"), &cell_load(&v_index, "index"), &t7_unpack[0].clone());
    py_set_item(&cell_load(&v_order, "order"), &cell_load(&v_chosen, "chosen"), &t7_unpack[1].clone());
} });
            if t6_code == 1 { break; }
        }
        signal_return(cell_load(&v_order, "order"));
    }
    cell_store(&v_items, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_list"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("weighted_choice"), v_str("weighted_choices"), v_str("weighted_sample"), v_str("weighted_order")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_weights, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_list"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        let t8_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_self, "self"), "_checked_weights"), &vec![cell_load(&v_items, "items"), cell_load(&v_weights, "weights"), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()), 2);
        cell_store(&v_checked, t8_unpack[0].clone());
        cell_store(&v_total, t8_unpack[1].clone());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("weighted_choices")))) {
            cell_store(&v_count, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("個数")], &Vec::new()));
            if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(0))), { let v_count = v_count.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_count, "count"), &v_int(1000000))) })) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": weighted_choices の個数は 0 から 1000000 までで書いてください"]))], &Vec::new()));
            }
            signal_return({ let v_count = v_count.clone(); let v_self = v_self.clone(); let v_items = v_items.clone(); let v_checked = v_checked.clone(); let v_total = v_total.clone(); {
    let v__ = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t9_iter = py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_count, "count")], &Vec::new()));
    loop {
        let Some(t10_item) = py_iter_next(&t9_iter) else { break; };
        cell_store(&v__, t10_item);
        items.push(py_call(&py_attr(&cell_load(&v_self, "self"), "_weighted_pick"), &vec![cell_load(&v_items, "items"), cell_load(&v_checked, "checked"), cell_load(&v_total, "total")], &Vec::new()));
    }
    v_list(items)
} });
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("weighted_sample")))) {
            cell_store(&v_count, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("個数")], &Vec::new()));
            cell_store(&v_positive, py_call(&py_builtin("sum"), &vec![{ let v_checked = v_checked.clone(); {
    let v_weight = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_checked, "checked")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t11_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_weight = v_weight.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t11_pull = t11_pull.clone(); let v_checked = v_checked.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t12_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t12_item) = t12_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_weight, t12_item);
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
} }], &Vec::new()));
            if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(0))), { let v_count = v_count.clone(); let v_positive = v_positive.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_count, "count"), &cell_load(&v_positive, "positive"))) })) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": weighted_sample の個数は 0 から ", &py_fstr_value(&cell_load(&v_positive, "positive"), 0, ""), " までで書いてください"]))], &Vec::new()));
            }
            cell_store(&v_keyed, { let v_items = v_items.clone(); let v_checked = v_checked.clone(); let v_self = v_self.clone(); {
    let v_index = cell(v_unbound());
    let v_item = cell(v_unbound());
    let v_weight = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t13_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![py_call(&py_builtin("zip"), &vec![cell_load(&v_items, "items"), cell_load(&v_checked, "checked")], &py_kwargs(vec![(Some("strict"), v_bool(true))]))], &Vec::new()));
    loop {
        let Some(t14_item) = py_iter_next(&t13_iter) else { break; };
        let t15_unpack = py_unpack(&t14_item, 2);
        cell_store(&v_index, t15_unpack[0].clone());
        let t16_unpack = py_unpack(&t15_unpack[1].clone(), 2);
        cell_store(&v_item, t16_unpack[0].clone());
        cell_store(&v_weight, t16_unpack[1].clone());
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_weight, "weight"), &v_int(0)))) {
            items.push(v_tuple(vec![py_bin_op("/", &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random.math"), "math"), "log"), &vec![py_bin_op("-", &v_float(1.0), &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()))], &Vec::new()), &cell_load(&v_weight, "weight")), cell_load(&v_index, "index"), cell_load(&v_item, "item")]));
        }
    }
    v_list(items)
} });
            let _ = py_call(&py_attr(&cell_load(&v_keyed, "keyed"), "sort"), &Vec::new(), &py_kwargs(vec![(Some("key"), py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t17_bound = py_bind("<lambda>", &["entry"], vec![], &[], vec![], args, kwargs);
let v_entry = cell(t17_bound[0].clone());
py_run_func({ let v_entry = v_entry.clone(); move || {
    signal_return(v_tuple(vec![py_unary("-", &py_subscript(&cell_load(&v_entry, "entry"), &v_int(0))), py_subscript(&cell_load(&v_entry, "entry"), &v_int(1))]));
} })
}))]));
            signal_return({ let v_keyed = v_keyed.clone(); let v_count = v_count.clone(); {
    let v__ = cell(v_unbound());
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t18_iter = py_iterate(&py_subscript(&cell_load(&v_keyed, "keyed"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_count, "count"), step: v_none() }))));
    loop {
        let Some(t19_item) = py_iter_next(&t18_iter) else { break; };
        let t20_unpack = py_unpack(&t19_item, 3);
        cell_store(&v__, t20_unpack[0].clone());
        cell_store(&v__, t20_unpack[1].clone());
        cell_store(&v_item, t20_unpack[2].clone());
        items.push(cell_load(&v_item, "item"));
    }
    v_list(items)
} });
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("weighted_order")))) {
            cell_store(&v_keyed_order, { let v_items = v_items.clone(); let v_checked = v_checked.clone(); let v_self = v_self.clone(); {
    let v_index = cell(v_unbound());
    let v_item = cell(v_unbound());
    let v_weight = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t21_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![py_call(&py_builtin("zip"), &vec![cell_load(&v_items, "items"), cell_load(&v_checked, "checked")], &py_kwargs(vec![(Some("strict"), v_bool(true))]))], &Vec::new()));
    loop {
        let Some(t22_item) = py_iter_next(&t21_iter) else { break; };
        let t23_unpack = py_unpack(&t22_item, 2);
        cell_store(&v_index, t23_unpack[0].clone());
        let t24_unpack = py_unpack(&t23_unpack[1].clone(), 2);
        cell_store(&v_item, t24_unpack[0].clone());
        cell_store(&v_weight, t24_unpack[1].clone());
        items.push(v_tuple(vec![py_cond(py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_weight, "weight"), &v_int(0)))), { let v_self = v_self.clone(); let v_weight = v_weight.clone(); move || py_bin_op("/", &py_call(&py_attr(&py_load_global(&g_get("_evaluator_random.math"), "math"), "log"), &vec![py_bin_op("-", &v_float(1.0), &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()))], &Vec::new()), &cell_load(&v_weight, "weight")) }, move || py_unary("-", &py_attr(&py_load_global(&g_get("_evaluator_random.math"), "math"), "inf"))), cell_load(&v_index, "index"), cell_load(&v_item, "item")]));
    }
    v_list(items)
} });
            let _ = py_call(&py_attr(&cell_load(&v_keyed_order, "keyed_order"), "sort"), &Vec::new(), &py_kwargs(vec![(Some("key"), py_func("<lambda>", move |args: &[Value], kwargs: &Kwargs| -> Value {
let t25_bound = py_bind("<lambda>", &["entry"], vec![], &[], vec![], args, kwargs);
let v_entry = cell(t25_bound[0].clone());
py_run_func({ let v_entry = v_entry.clone(); move || {
    signal_return(v_tuple(vec![py_unary("-", &py_subscript(&cell_load(&v_entry, "entry"), &v_int(0))), py_subscript(&cell_load(&v_entry, "entry"), &v_int(1))]));
} })
}))]));
            signal_return({ let v_keyed_order = v_keyed_order.clone(); {
    let v__ = cell(v_unbound());
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t26_iter = py_iterate(&cell_load(&v_keyed_order, "keyed_order"));
    loop {
        let Some(t27_item) = py_iter_next(&t26_iter) else { break; };
        let t28_unpack = py_unpack(&t27_item, 3);
        cell_store(&v__, t28_unpack[0].clone());
        cell_store(&v__, t28_unpack[1].clone());
        cell_store(&v_item, t28_unpack[2].clone());
        items.push(cell_load(&v_item, "item"));
    }
    v_list(items)
} });
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_weighted_pick"), &vec![cell_load(&v_items, "items"), cell_load(&v_checked, "checked"), cell_load(&v_total, "total")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_pairs")))) {
        cell_store(&v_shuffled_pairs, py_call(&py_builtin("list"), &vec![cell_load(&v_items, "items")], &Vec::new()));
        let t29_iter = py_iterate(&py_call(&py_builtin("range"), &vec![py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_shuffled_pairs, "shuffled_pairs")], &Vec::new()), &v_int(1)), v_int(0), py_unary("-", &v_int(1))], &Vec::new()));
        loop {
            let Some(t31_item) = py_iter_next(&t29_iter) else { break; };
            cell_store(&v_index, t31_item);
            let t32_code = py_run_loop_body({ let v_chosen = v_chosen.clone(); let v_self = v_self.clone(); let v_index = v_index.clone(); let v_shuffled_pairs = v_shuffled_pairs.clone(); move || {
    cell_store(&v_chosen, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_below"), &vec![py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1))], &Vec::new()));
    let t33_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_shuffled_pairs, "shuffled_pairs"), &cell_load(&v_chosen, "chosen")), py_subscript(&cell_load(&v_shuffled_pairs, "shuffled_pairs"), &cell_load(&v_index, "index"))]), 2);
    py_set_item(&cell_load(&v_shuffled_pairs, "shuffled_pairs"), &cell_load(&v_index, "index"), &t33_unpack[0].clone());
    py_set_item(&cell_load(&v_shuffled_pairs, "shuffled_pairs"), &cell_load(&v_chosen, "chosen"), &t33_unpack[1].clone());
} });
            if t32_code == 1 { break; }
        }
        signal_return({ let v_shuffled_pairs = v_shuffled_pairs.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t34_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(0), py_call(&py_builtin("len"), &vec![cell_load(&v_shuffled_pairs, "shuffled_pairs")], &Vec::new()), v_int(2)], &Vec::new()));
    loop {
        let Some(t35_item) = py_iter_next(&t34_iter) else { break; };
        cell_store(&v_index, t35_item);
        items.push(py_subscript(&cell_load(&v_shuffled_pairs, "shuffled_pairs"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_index, "index"), stop: py_bin_op("+", &cell_load(&v_index, "index"), &v_int(2)), step: v_none() }))));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_rotation")))) {
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_items, "items")))) {
            signal_return(v_list(vec![]));
        }
        cell_store(&v_offset, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_below"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new())], &Vec::new()));
        signal_return(py_bin_op("+", &py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_offset, "offset"), stop: v_none(), step: v_none() }))), &py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_offset, "offset"), step: v_none() })))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_interleave")))) {
        cell_store(&v_others, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_list"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_merged, v_list(vec![]));
        cell_store(&v_first_index, v_int(0));
        cell_store(&v_second_index, v_int(0));
        while py_truthy(&py_and(&v_bool(py_compare_op("<", &cell_load(&v_first_index, "first_index"), &py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new()))), { let v_second_index = v_second_index.clone(); let v_others = v_others.clone(); move || v_bool(py_compare_op("<", &cell_load(&v_second_index, "second_index"), &py_call(&py_builtin("len"), &vec![cell_load(&v_others, "others")], &Vec::new()))) })) {
            let t37_code = py_run_loop_body({ let v_remaining_first = v_remaining_first.clone(); let v_items = v_items.clone(); let v_first_index = v_first_index.clone(); let v_remaining_second = v_remaining_second.clone(); let v_others = v_others.clone(); let v_second_index = v_second_index.clone(); let v_self = v_self.clone(); let v_merged = v_merged.clone(); move || {
    cell_store(&v_remaining_first, py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new()), &cell_load(&v_first_index, "first_index")));
    cell_store(&v_remaining_second, py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_others, "others")], &Vec::new()), &cell_load(&v_second_index, "second_index")));
    if py_truthy(&v_bool(py_compare_op("<", &py_bin_op("*", &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()), &py_bin_op("+", &cell_load(&v_remaining_first, "remaining_first"), &cell_load(&v_remaining_second, "remaining_second"))), &cell_load(&v_remaining_first, "remaining_first")))) {
        let _ = py_call(&py_attr(&cell_load(&v_merged, "merged"), "append"), &vec![py_subscript(&cell_load(&v_items, "items"), &cell_load(&v_first_index, "first_index"))], &Vec::new());
        cell_store(&v_first_index, py_aug_assign("+", &cell_load(&v_first_index, "first_index"), &v_int(1)));
    } else {
        let _ = py_call(&py_attr(&cell_load(&v_merged, "merged"), "append"), &vec![py_subscript(&cell_load(&v_others, "others"), &cell_load(&v_second_index, "second_index"))], &Vec::new());
        cell_store(&v_second_index, py_aug_assign("+", &cell_load(&v_second_index, "second_index"), &v_int(1)));
    }
} });
            if t37_code == 1 { break; }
        }
        let _ = py_call(&py_attr(&cell_load(&v_merged, "merged"), "extend"), &vec![py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_first_index, "first_index"), stop: v_none(), step: v_none() })))], &Vec::new());
        let _ = py_call(&py_attr(&cell_load(&v_merged, "merged"), "extend"), &vec![py_subscript(&cell_load(&v_others, "others"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_second_index, "second_index"), stop: v_none(), step: v_none() })))], &Vec::new());
        signal_return(cell_load(&v_merged, "merged"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_subset")))) {
        cell_store(&v_probability, py_cond(py_truthy(&v_bool(py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_values, "values")], &Vec::new()), &v_int(2)))), { let v_self = v_self.clone(); let v_values = v_values.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); move || py_call(&py_attr(&cell_load(&v_self, "self"), "_probability"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()) }, move || v_float(0.5)));
        signal_return({ let v_items = v_items.clone(); let v_self = v_self.clone(); let v_probability = v_probability.clone(); {
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t38_iter = py_iterate(&cell_load(&v_items, "items"));
    loop {
        let Some(t39_item) = py_iter_next(&t38_iter) else { break; };
        cell_store(&v_item, t39_item);
        if py_truthy(&v_bool(py_compare_op("<", &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()), &cell_load(&v_probability, "probability")))) {
            items.push(cell_load(&v_item, "item"));
        }
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_cut")))) {
        cell_store(&v_offset, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_below"), &vec![py_bin_op("+", &py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new()), &v_int(1))], &Vec::new()));
        signal_return(v_list(vec![py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_offset, "offset"), step: v_none() }))), py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_offset, "offset"), stop: v_none(), step: v_none() })))]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_adjacent_swap")))) {
        cell_store(&v_swapped, py_call(&py_builtin("list"), &vec![cell_load(&v_items, "items")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op(">=", &py_call(&py_builtin("len"), &vec![cell_load(&v_swapped, "swapped")], &Vec::new()), &v_int(2)))) {
            cell_store(&v_index, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_below"), &vec![py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_swapped, "swapped")], &Vec::new()), &v_int(1))], &Vec::new()));
            let t40_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_swapped, "swapped"), &py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1))), py_subscript(&cell_load(&v_swapped, "swapped"), &cell_load(&v_index, "index"))]), 2);
            py_set_item(&cell_load(&v_swapped, "swapped"), &cell_load(&v_index, "index"), &t40_unpack[0].clone());
            py_set_item(&cell_load(&v_swapped, "swapped"), &py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1)), &t40_unpack[1].clone());
        }
        signal_return(cell_load(&v_swapped, "swapped"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_reverse_segment")))) {
        cell_store(&v_reversed_items, py_call(&py_builtin("list"), &vec![cell_load(&v_items, "items")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op(">=", &py_call(&py_builtin("len"), &vec![cell_load(&v_reversed_items, "reversed_items")], &Vec::new()), &v_int(2)))) {
            cell_store(&v_start, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_below"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_reversed_items, "reversed_items")], &Vec::new())], &Vec::new()));
            cell_store(&v_end, py_bin_op("+", &cell_load(&v_start, "start"), &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_below"), &vec![py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_reversed_items, "reversed_items")], &Vec::new()), &cell_load(&v_start, "start"))], &Vec::new())));
            py_set_item(&cell_load(&v_reversed_items, "reversed_items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_end, "end"), &v_int(1)), step: v_none() })), &py_call(&py_builtin("reversed"), &vec![py_subscript(&cell_load(&v_reversed_items, "reversed_items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_end, "end"), &v_int(1)), step: v_none() })))], &Vec::new()));
        }
        signal_return(cell_load(&v_reversed_items, "reversed_items"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_swap")))) {
        cell_store(&v_swapped, py_call(&py_builtin("list"), &vec![cell_load(&v_items, "items")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op(">=", &py_call(&py_builtin("len"), &vec![cell_load(&v_swapped, "swapped")], &Vec::new()), &v_int(2)))) {
            cell_store(&v_first, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_below"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_swapped, "swapped")], &Vec::new())], &Vec::new()));
            cell_store(&v_second, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_below"), &vec![py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_swapped, "swapped")], &Vec::new()), &v_int(1))], &Vec::new()));
            if py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_second, "second"), &cell_load(&v_first, "first")))) {
                cell_store(&v_second, py_aug_assign("+", &cell_load(&v_second, "second"), &v_int(1)));
            }
            let t41_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_swapped, "swapped"), &cell_load(&v_second, "second")), py_subscript(&cell_load(&v_swapped, "swapped"), &cell_load(&v_first, "first"))]), 2);
            py_set_item(&cell_load(&v_swapped, "swapped"), &cell_load(&v_first, "first"), &t41_unpack[0].clone());
            py_set_item(&cell_load(&v_swapped, "swapped"), &cell_load(&v_second, "second"), &t41_unpack[1].clone());
        }
        signal_return(cell_load(&v_swapped, "swapped"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_move")))) {
        cell_store(&v_moved, py_call(&py_builtin("list"), &vec![cell_load(&v_items, "items")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op(">=", &py_call(&py_builtin("len"), &vec![cell_load(&v_moved, "moved")], &Vec::new()), &v_int(2)))) {
            cell_store(&v_source, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_below"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_moved, "moved")], &Vec::new())], &Vec::new()));
            cell_store(&v_item, py_call(&py_attr(&cell_load(&v_moved, "moved"), "pop"), &vec![cell_load(&v_source, "source")], &Vec::new()));
            cell_store(&v_target, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_below"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_moved, "moved")], &Vec::new())], &Vec::new()));
            if py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_target, "target"), &cell_load(&v_source, "source")))) {
                cell_store(&v_target, py_aug_assign("+", &cell_load(&v_target, "target"), &v_int(1)));
            }
            let _ = py_call(&py_attr(&cell_load(&v_moved, "moved"), "insert"), &vec![cell_load(&v_target, "target"), cell_load(&v_item, "item")], &Vec::new());
        }
        signal_return(cell_load(&v_moved, "moved"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_insert")))) {
        cell_store(&v_inserted, py_call(&py_builtin("list"), &vec![cell_load(&v_items, "items")], &Vec::new()));
        let _ = py_call(&py_attr(&cell_load(&v_inserted, "inserted"), "insert"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_random_below"), &vec![py_bin_op("+", &py_call(&py_builtin("len"), &vec![cell_load(&v_inserted, "inserted")], &Vec::new()), &v_int(1))], &Vec::new()), py_subscript(&cell_load(&v_values, "values"), &v_int(1))], &Vec::new());
        signal_return(cell_load(&v_inserted, "inserted"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_remove")))) {
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_items, "items")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_remove の空のリストからは取り除けません"]))], &Vec::new()));
        }
        cell_store(&v_removed, py_call(&py_builtin("list"), &vec![cell_load(&v_items, "items")], &Vec::new()));
        let _ = py_call(&py_attr(&cell_load(&v_removed, "removed"), "pop"), &vec![py_call(&py_attr(&cell_load(&v_self, "self"), "_random_below"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_removed, "removed")], &Vec::new())], &Vec::new())], &Vec::new());
        signal_return(cell_load(&v_removed, "removed"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_groups")))) {
        cell_store(&v_groups, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("グループ数")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_groups, "groups"), &v_int(1))), { let v_groups = v_groups.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_groups, "groups"), &v_int(10000))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_groups のグループ数は 1 から 10000 までで書いてください"]))], &Vec::new()));
        }
        cell_store(&v_result, { let v_groups = v_groups.clone(); {
    let v__ = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t42_iter = py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_groups, "groups")], &Vec::new()));
    loop {
        let Some(t43_item) = py_iter_next(&t42_iter) else { break; };
        cell_store(&v__, t43_item);
        items.push(v_list(vec![]));
    }
    v_list(items)
} });
        let t44_iter = py_iterate(&cell_load(&v_items, "items"));
        loop {
            let Some(t46_item) = py_iter_next(&t44_iter) else { break; };
            cell_store(&v_item, t46_item);
            let t47_code = py_run_loop_body({ let v_result = v_result.clone(); let v_self = v_self.clone(); let v_groups = v_groups.clone(); let v_item = v_item.clone(); move || {
    let _ = py_call(&py_attr(&py_subscript(&cell_load(&v_result, "result"), &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_below"), &vec![cell_load(&v_groups, "groups")], &Vec::new())), "append"), &vec![cell_load(&v_item, "item")], &Vec::new());
} });
            if t47_code == 1 { break; }
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_window")))) {
        cell_store(&v_size, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("大きさ")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_size, "size"), &v_int(0))), { let v_size = v_size.clone(); let v_items = v_items.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_size, "size"), &py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new()))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_window の大きさは 0 から ", &py_fstr_value(&py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new()), 0, ""), " までで書いてください"]))], &Vec::new()));
        }
        cell_store(&v_start, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_below"), &vec![py_bin_op("+", &py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new()), &cell_load(&v_size, "size")), &v_int(1))], &Vec::new()));
        signal_return(py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_start, "start"), &cell_load(&v_size, "size")), step: v_none() }))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_chunks")))) {
        cell_store(&v_count, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("個数")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(1))), { let v_count = v_count.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_count, "count"), &v_int(10000))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_chunks の個数は 1 から 10000 までで書いてください"]))], &Vec::new()));
        }
        cell_store(&v_cuts, py_call(&py_builtin("sorted"), &vec![{ let v_count = v_count.clone(); let v_self = v_self.clone(); let v_items = v_items.clone(); {
    let v__ = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("range"), &vec![py_bin_op("-", &cell_load(&v_count, "count"), &v_int(1))], &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t48_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v__ = v__.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t48_pull = t48_pull.clone(); let v_count = v_count.clone(); let v_self = v_self.clone(); let v_items = v_items.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t49_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t49_item) = t49_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v__, t49_item);
                return Some(py_call(&py_attr(&cell_load(&v_self, "self"), "_random_below"), &vec![py_bin_op("+", &py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new()), &v_int(1))], &Vec::new()));
            }
        }
        _ => None,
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
        cell_store(&v_chunks, v_list(vec![]));
        cell_store(&v_start, v_int(0));
        let t50_iter = py_iterate(&cell_load(&v_cuts, "cuts"));
        loop {
            let Some(t52_item) = py_iter_next(&t50_iter) else { break; };
            cell_store(&v_cut, t52_item);
            let t53_code = py_run_loop_body({ let v_chunks = v_chunks.clone(); let v_items = v_items.clone(); let v_start = v_start.clone(); let v_cut = v_cut.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_chunks, "chunks"), "append"), &vec![py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: cell_load(&v_cut, "cut"), step: v_none() })))], &Vec::new());
    cell_store(&v_start, cell_load(&v_cut, "cut"));
} });
            if t53_code == 1 { break; }
        }
        let _ = py_call(&py_attr(&cell_load(&v_chunks, "chunks"), "append"), &vec![py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: v_none(), step: v_none() })))], &Vec::new());
        signal_return(cell_load(&v_chunks, "chunks"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_replace")))) {
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_items, "items")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_replace の空のリストでは置き換えられません"]))], &Vec::new()));
        }
        cell_store(&v_replaced, py_call(&py_builtin("list"), &vec![cell_load(&v_items, "items")], &Vec::new()));
        py_set_item(&cell_load(&v_replaced, "replaced"), &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_below"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_replaced, "replaced")], &Vec::new())], &Vec::new()), &py_subscript(&cell_load(&v_values, "values"), &v_int(1)));
        signal_return(cell_load(&v_replaced, "replaced"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_duplicate")))) {
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_items, "items")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_duplicate の空のリストからは複製できません"]))], &Vec::new()));
        }
        cell_store(&v_duplicated, py_call(&py_builtin("list"), &vec![cell_load(&v_items, "items")], &Vec::new()));
        cell_store(&v_index, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_below"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_duplicated, "duplicated")], &Vec::new())], &Vec::new()));
        let _ = py_call(&py_attr(&cell_load(&v_duplicated, "duplicated"), "insert"), &vec![py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1)), py_subscript(&cell_load(&v_duplicated, "duplicated"), &cell_load(&v_index, "index"))], &Vec::new());
        signal_return(cell_load(&v_duplicated, "duplicated"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_shuffle_segment")))) {
        cell_store(&v_shuffled_segment, py_call(&py_builtin("list"), &vec![cell_load(&v_items, "items")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op(">=", &py_call(&py_builtin("len"), &vec![cell_load(&v_shuffled_segment, "shuffled_segment")], &Vec::new()), &v_int(2)))) {
            cell_store(&v_start, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_below"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_shuffled_segment, "shuffled_segment")], &Vec::new())], &Vec::new()));
            cell_store(&v_end, py_bin_op("+", &cell_load(&v_start, "start"), &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_below"), &vec![py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_shuffled_segment, "shuffled_segment")], &Vec::new()), &cell_load(&v_start, "start"))], &Vec::new())));
            cell_store(&v_segment, py_subscript(&cell_load(&v_shuffled_segment, "shuffled_segment"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_end, "end"), &v_int(1)), step: v_none() }))));
            let t54_iter = py_iterate(&py_call(&py_builtin("range"), &vec![py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_segment, "segment")], &Vec::new()), &v_int(1)), v_int(0), py_unary("-", &v_int(1))], &Vec::new()));
            loop {
                let Some(t56_item) = py_iter_next(&t54_iter) else { break; };
                cell_store(&v_index, t56_item);
                let t57_code = py_run_loop_body({ let v_chosen = v_chosen.clone(); let v_self = v_self.clone(); let v_index = v_index.clone(); let v_segment = v_segment.clone(); move || {
    cell_store(&v_chosen, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_below"), &vec![py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1))], &Vec::new()));
    let t58_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_segment, "segment"), &cell_load(&v_chosen, "chosen")), py_subscript(&cell_load(&v_segment, "segment"), &cell_load(&v_index, "index"))]), 2);
    py_set_item(&cell_load(&v_segment, "segment"), &cell_load(&v_index, "index"), &t58_unpack[0].clone());
    py_set_item(&cell_load(&v_segment, "segment"), &cell_load(&v_chosen, "chosen"), &t58_unpack[1].clone());
} });
                if t57_code == 1 { break; }
            }
            py_set_item(&cell_load(&v_shuffled_segment, "shuffled_segment"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_end, "end"), &v_int(1)), step: v_none() })), &cell_load(&v_segment, "segment"));
        }
        signal_return(cell_load(&v_shuffled_segment, "shuffled_segment"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_prefix")))) {
        cell_store(&v_length, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_below"), &vec![py_bin_op("+", &py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new()), &v_int(1))], &Vec::new()));
        signal_return(py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_length, "length"), step: v_none() }))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_suffix")))) {
        cell_store(&v_length, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_below"), &vec![py_bin_op("+", &py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new()), &v_int(1))], &Vec::new()));
        signal_return(py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new()), &cell_load(&v_length, "length")), stop: v_none(), step: v_none() }))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_extract")))) {
        cell_store(&v_count, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("個数")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(0))), { let v_count = v_count.clone(); let v_items = v_items.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_count, "count"), &py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new()))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_extract の個数は 0 から ", &py_fstr_value(&py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new()), 0, ""), " までで書いてください"]))], &Vec::new()));
        }
        cell_store(&v_positions, py_call(&py_builtin("list"), &vec![py_call(&py_builtin("range"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new())], &Vec::new())], &Vec::new()));
        let t59_iter = py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_count, "count")], &Vec::new()));
        loop {
            let Some(t61_item) = py_iter_next(&t59_iter) else { break; };
            cell_store(&v_index, t61_item);
            let t62_code = py_run_loop_body({ let v_chosen = v_chosen.clone(); let v_index = v_index.clone(); let v_self = v_self.clone(); let v_items = v_items.clone(); let v_positions = v_positions.clone(); move || {
    cell_store(&v_chosen, py_bin_op("+", &cell_load(&v_index, "index"), &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_below"), &vec![py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new()), &cell_load(&v_index, "index"))], &Vec::new())));
    let t63_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_positions, "positions"), &cell_load(&v_chosen, "chosen")), py_subscript(&cell_load(&v_positions, "positions"), &cell_load(&v_index, "index"))]), 2);
    py_set_item(&cell_load(&v_positions, "positions"), &cell_load(&v_index, "index"), &t63_unpack[0].clone());
    py_set_item(&cell_load(&v_positions, "positions"), &cell_load(&v_chosen, "chosen"), &t63_unpack[1].clone());
} });
            if t62_code == 1 { break; }
        }
        cell_store(&v_taken_positions, py_subscript(&cell_load(&v_positions, "positions"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_count, "count"), step: v_none() }))));
        cell_store(&v_taken_set, py_call(&py_builtin("set"), &vec![cell_load(&v_taken_positions, "taken_positions")], &Vec::new()));
        signal_return(v_list(vec![{ let v_taken_positions = v_taken_positions.clone(); let v_items = v_items.clone(); {
    let v_position = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t64_iter = py_iterate(&cell_load(&v_taken_positions, "taken_positions"));
    loop {
        let Some(t65_item) = py_iter_next(&t64_iter) else { break; };
        cell_store(&v_position, t65_item);
        items.push(py_subscript(&cell_load(&v_items, "items"), &cell_load(&v_position, "position")));
    }
    v_list(items)
} }, { let v_items = v_items.clone(); let v_taken_set = v_taken_set.clone(); {
    let v_index = cell(v_unbound());
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t66_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_items, "items")], &Vec::new()));
    loop {
        let Some(t67_item) = py_iter_next(&t66_iter) else { break; };
        let t68_unpack = py_unpack(&t67_item, 2);
        cell_store(&v_index, t68_unpack[0].clone());
        cell_store(&v_item, t68_unpack[1].clone());
        if py_truthy(&v_bool((!py_contains(&cell_load(&v_taken_set, "taken_set"), &cell_load(&v_index, "index"))))) {
            items.push(cell_load(&v_item, "item"));
        }
    }
    v_list(items)
} }]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_remove_many")))) {
        cell_store(&v_count, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("個数")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(0))), { let v_count = v_count.clone(); let v_items = v_items.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_count, "count"), &py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new()))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_remove_many の個数は 0 から ", &py_fstr_value(&py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new()), 0, ""), " までで書いてください"]))], &Vec::new()));
        }
        cell_store(&v_positions, py_call(&py_builtin("list"), &vec![py_call(&py_builtin("range"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new())], &Vec::new())], &Vec::new()));
        let t69_iter = py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_count, "count")], &Vec::new()));
        loop {
            let Some(t71_item) = py_iter_next(&t69_iter) else { break; };
            cell_store(&v_index, t71_item);
            let t72_code = py_run_loop_body({ let v_chosen = v_chosen.clone(); let v_index = v_index.clone(); let v_self = v_self.clone(); let v_items = v_items.clone(); let v_positions = v_positions.clone(); move || {
    cell_store(&v_chosen, py_bin_op("+", &cell_load(&v_index, "index"), &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_below"), &vec![py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new()), &cell_load(&v_index, "index"))], &Vec::new())));
    let t73_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_positions, "positions"), &cell_load(&v_chosen, "chosen")), py_subscript(&cell_load(&v_positions, "positions"), &cell_load(&v_index, "index"))]), 2);
    py_set_item(&cell_load(&v_positions, "positions"), &cell_load(&v_index, "index"), &t73_unpack[0].clone());
    py_set_item(&cell_load(&v_positions, "positions"), &cell_load(&v_chosen, "chosen"), &t73_unpack[1].clone());
} });
            if t72_code == 1 { break; }
        }
        cell_store(&v_removed_set, py_call(&py_builtin("set"), &vec![py_subscript(&cell_load(&v_positions, "positions"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_count, "count"), step: v_none() })))], &Vec::new()));
        signal_return({ let v_items = v_items.clone(); let v_removed_set = v_removed_set.clone(); {
    let v_index = cell(v_unbound());
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t74_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_items, "items")], &Vec::new()));
    loop {
        let Some(t75_item) = py_iter_next(&t74_iter) else { break; };
        let t76_unpack = py_unpack(&t75_item, 2);
        cell_store(&v_index, t76_unpack[0].clone());
        cell_store(&v_item, t76_unpack[1].clone());
        if py_truthy(&v_bool((!py_contains(&cell_load(&v_removed_set, "removed_set"), &cell_load(&v_index, "index"))))) {
            items.push(cell_load(&v_item, "item"));
        }
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_rotate_segment")))) {
        cell_store(&v_rotated, py_call(&py_builtin("list"), &vec![cell_load(&v_items, "items")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op(">=", &py_call(&py_builtin("len"), &vec![cell_load(&v_rotated, "rotated")], &Vec::new()), &v_int(2)))) {
            cell_store(&v_start, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_below"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_rotated, "rotated")], &Vec::new())], &Vec::new()));
            cell_store(&v_end, py_bin_op("+", &cell_load(&v_start, "start"), &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_below"), &vec![py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_rotated, "rotated")], &Vec::new()), &cell_load(&v_start, "start"))], &Vec::new())));
            cell_store(&v_segment, py_subscript(&cell_load(&v_rotated, "rotated"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_end, "end"), &v_int(1)), step: v_none() }))));
            if py_truthy(&v_bool(py_compare_op(">=", &py_call(&py_builtin("len"), &vec![cell_load(&v_segment, "segment")], &Vec::new()), &v_int(2)))) {
                cell_store(&v_offset, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_below"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_segment, "segment")], &Vec::new())], &Vec::new()));
                cell_store(&v_segment, py_bin_op("+", &py_subscript(&cell_load(&v_segment, "segment"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_offset, "offset"), stop: v_none(), step: v_none() }))), &py_subscript(&cell_load(&v_segment, "segment"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_offset, "offset"), step: v_none() })))));
                py_set_item(&cell_load(&v_rotated, "rotated"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_end, "end"), &v_int(1)), step: v_none() })), &cell_load(&v_segment, "segment"));
            }
        }
        signal_return(cell_load(&v_rotated, "rotated"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_segment")))) {
        cell_store(&v_start, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_below"), &vec![py_bin_op("+", &py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new()), &v_int(1))], &Vec::new()));
        cell_store(&v_length, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_below"), &vec![py_bin_op("+", &py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new()), &cell_load(&v_start, "start")), &v_int(1))], &Vec::new()));
        signal_return(py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_start, "start"), &cell_load(&v_length, "length")), step: v_none() }))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_drop_segment")))) {
        cell_store(&v_start, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_below"), &vec![py_bin_op("+", &py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new()), &v_int(1))], &Vec::new()));
        cell_store(&v_length, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_below"), &vec![py_bin_op("+", &py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new()), &cell_load(&v_start, "start")), &v_int(1))], &Vec::new()));
        signal_return(py_bin_op("+", &py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_start, "start"), step: v_none() }))), &py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: py_bin_op("+", &cell_load(&v_start, "start"), &cell_load(&v_length, "length")), stop: v_none(), step: v_none() })))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_stride")))) {
        cell_store(&v_step, py_bin_op("+", &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_below"), &vec![py_call(&py_builtin("max"), &vec![v_int(1), py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new())], &Vec::new())], &Vec::new()), &v_int(1)));
        cell_store(&v_offset, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_below"), &vec![cell_load(&v_step, "step")], &Vec::new()));
        signal_return(py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_offset, "offset"), stop: v_none(), step: cell_load(&v_step, "step") }))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_reverse_prefix")))) {
        cell_store(&v_length, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_below"), &vec![py_bin_op("+", &py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new()), &v_int(1))], &Vec::new()));
        signal_return(py_bin_op("+", &py_call(&py_builtin("list"), &vec![py_call(&py_builtin("reversed"), &vec![py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_length, "length"), step: v_none() })))], &Vec::new())], &Vec::new()), &py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_length, "length"), stop: v_none(), step: v_none() })))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_reverse_suffix")))) {
        cell_store(&v_length, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_below"), &vec![py_bin_op("+", &py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new()), &v_int(1))], &Vec::new()));
        cell_store(&v_start, py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new()), &cell_load(&v_length, "length")));
        signal_return(py_bin_op("+", &py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_start, "start"), step: v_none() }))), &py_call(&py_builtin("list"), &vec![py_call(&py_builtin("reversed"), &vec![py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: v_none(), step: v_none() })))], &Vec::new())], &Vec::new())));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("random_shuffle_prefix"), v_str("random_shuffle_suffix"), v_str("random_rotate_prefix"), v_str("random_rotate_suffix")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_length, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_below"), &vec![py_bin_op("+", &py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new()), &v_int(1))], &Vec::new()));
        if py_truthy(&py_call(&py_attr(&cell_load(&v_name, "name"), "endswith"), &vec![v_str("_prefix")], &Vec::new())) {
            cell_store(&v_part, py_call(&py_builtin("list"), &vec![py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_length, "length"), step: v_none() })))], &Vec::new()));
            cell_store(&v_rest, py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_length, "length"), stop: v_none(), step: v_none() }))));
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_shuffle_prefix")))) {
                let t77_iter = py_iterate(&py_call(&py_builtin("range"), &vec![py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_part, "part")], &Vec::new()), &v_int(1)), v_int(0), py_unary("-", &v_int(1))], &Vec::new()));
                loop {
                    let Some(t79_item) = py_iter_next(&t77_iter) else { break; };
                    cell_store(&v_index, t79_item);
                    let t80_code = py_run_loop_body({ let v_chosen = v_chosen.clone(); let v_self = v_self.clone(); let v_index = v_index.clone(); let v_part = v_part.clone(); move || {
    cell_store(&v_chosen, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_below"), &vec![py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1))], &Vec::new()));
    let t81_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_part, "part"), &cell_load(&v_chosen, "chosen")), py_subscript(&cell_load(&v_part, "part"), &cell_load(&v_index, "index"))]), 2);
    py_set_item(&cell_load(&v_part, "part"), &cell_load(&v_index, "index"), &t81_unpack[0].clone());
    py_set_item(&cell_load(&v_part, "part"), &cell_load(&v_chosen, "chosen"), &t81_unpack[1].clone());
} });
                    if t80_code == 1 { break; }
                }
            } else {
                if py_truthy(&v_bool(py_compare_op(">=", &py_call(&py_builtin("len"), &vec![cell_load(&v_part, "part")], &Vec::new()), &v_int(2)))) {
                    cell_store(&v_offset, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_below"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_part, "part")], &Vec::new())], &Vec::new()));
                    cell_store(&v_part, py_bin_op("+", &py_subscript(&cell_load(&v_part, "part"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_offset, "offset"), stop: v_none(), step: v_none() }))), &py_subscript(&cell_load(&v_part, "part"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_offset, "offset"), step: v_none() })))));
                }
            }
            signal_return(py_bin_op("+", &cell_load(&v_part, "part"), &cell_load(&v_rest, "rest")));
        }
        cell_store(&v_start, py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new()), &cell_load(&v_length, "length")));
        cell_store(&v_part, py_call(&py_builtin("list"), &vec![py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: v_none(), step: v_none() })))], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_shuffle_suffix")))) {
            let t82_iter = py_iterate(&py_call(&py_builtin("range"), &vec![py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_part, "part")], &Vec::new()), &v_int(1)), v_int(0), py_unary("-", &v_int(1))], &Vec::new()));
            loop {
                let Some(t84_item) = py_iter_next(&t82_iter) else { break; };
                cell_store(&v_index, t84_item);
                let t85_code = py_run_loop_body({ let v_chosen = v_chosen.clone(); let v_self = v_self.clone(); let v_index = v_index.clone(); let v_part = v_part.clone(); move || {
    cell_store(&v_chosen, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_below"), &vec![py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1))], &Vec::new()));
    let t86_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_part, "part"), &cell_load(&v_chosen, "chosen")), py_subscript(&cell_load(&v_part, "part"), &cell_load(&v_index, "index"))]), 2);
    py_set_item(&cell_load(&v_part, "part"), &cell_load(&v_index, "index"), &t86_unpack[0].clone());
    py_set_item(&cell_load(&v_part, "part"), &cell_load(&v_chosen, "chosen"), &t86_unpack[1].clone());
} });
                if t85_code == 1 { break; }
            }
        } else {
            if py_truthy(&v_bool(py_compare_op(">=", &py_call(&py_builtin("len"), &vec![cell_load(&v_part, "part")], &Vec::new()), &v_int(2)))) {
                cell_store(&v_offset, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_below"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_part, "part")], &Vec::new())], &Vec::new()));
                cell_store(&v_part, py_bin_op("+", &py_subscript(&cell_load(&v_part, "part"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_offset, "offset"), stop: v_none(), step: v_none() }))), &py_subscript(&cell_load(&v_part, "part"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_offset, "offset"), step: v_none() })))));
            }
        }
        signal_return(py_bin_op("+", &py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_start, "start"), step: v_none() }))), &cell_load(&v_part, "part")));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_interleave_halves")))) {
        cell_store(&v_first_start, v_bool(py_compare_op("<", &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()), &v_float(0.5))));
        cell_store(&v_middle, py_bin_op("//", &py_bin_op("+", &py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new()), &v_int(1)), &v_int(2)));
        cell_store(&v_first, py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_middle, "middle"), step: v_none() }))));
        cell_store(&v_second, py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_middle, "middle"), stop: v_none(), step: v_none() }))));
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_first_start, "first_start")))) {
            let t87_unpack = py_unpack(&v_tuple(vec![cell_load(&v_second, "second"), cell_load(&v_first, "first")]), 2);
            cell_store(&v_first, t87_unpack[0].clone());
            cell_store(&v_second, t87_unpack[1].clone());
        }
        cell_store(&v_result, v_list(vec![]));
        let t88_iter = py_iterate(&py_call(&py_builtin("range"), &vec![py_call(&py_builtin("max"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_first, "first")], &Vec::new()), py_call(&py_builtin("len"), &vec![cell_load(&v_second, "second")], &Vec::new())], &Vec::new())], &Vec::new()));
        loop {
            let Some(t90_item) = py_iter_next(&t88_iter) else { break; };
            cell_store(&v_index, t90_item);
            let t91_code = py_run_loop_body({ let v_index = v_index.clone(); let v_first = v_first.clone(); let v_result = v_result.clone(); let v_second = v_second.clone(); move || {
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_index, "index"), &py_call(&py_builtin("len"), &vec![cell_load(&v_first, "first")], &Vec::new())))) {
        let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![py_subscript(&cell_load(&v_first, "first"), &cell_load(&v_index, "index"))], &Vec::new());
    }
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_index, "index"), &py_call(&py_builtin("len"), &vec![cell_load(&v_second, "second")], &Vec::new())))) {
        let _ = py_call(&py_attr(&cell_load(&v_result, "result"), "append"), &vec![py_subscript(&cell_load(&v_second, "second"), &cell_load(&v_index, "index"))], &Vec::new());
    }
} });
            if t91_code == 1 { break; }
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("random_shuffle_even"), v_str("random_shuffle_odd")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_offset, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_shuffle_even")))), move || v_int(0), move || v_int(1)));
        cell_store(&v_positions, py_call(&py_builtin("list"), &vec![py_call(&py_builtin("range"), &vec![cell_load(&v_offset, "offset"), py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new()), v_int(2)], &Vec::new())], &Vec::new()));
        cell_store(&v_part, { let v_positions = v_positions.clone(); let v_items = v_items.clone(); {
    let v_position = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t92_iter = py_iterate(&cell_load(&v_positions, "positions"));
    loop {
        let Some(t93_item) = py_iter_next(&t92_iter) else { break; };
        cell_store(&v_position, t93_item);
        items.push(py_subscript(&cell_load(&v_items, "items"), &cell_load(&v_position, "position")));
    }
    v_list(items)
} });
        let t94_iter = py_iterate(&py_call(&py_builtin("range"), &vec![py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_part, "part")], &Vec::new()), &v_int(1)), v_int(0), py_unary("-", &v_int(1))], &Vec::new()));
        loop {
            let Some(t96_item) = py_iter_next(&t94_iter) else { break; };
            cell_store(&v_index, t96_item);
            let t97_code = py_run_loop_body({ let v_chosen = v_chosen.clone(); let v_self = v_self.clone(); let v_index = v_index.clone(); let v_part = v_part.clone(); move || {
    cell_store(&v_chosen, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_below"), &vec![py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1))], &Vec::new()));
    let t98_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_part, "part"), &cell_load(&v_chosen, "chosen")), py_subscript(&cell_load(&v_part, "part"), &cell_load(&v_index, "index"))]), 2);
    py_set_item(&cell_load(&v_part, "part"), &cell_load(&v_index, "index"), &t98_unpack[0].clone());
    py_set_item(&cell_load(&v_part, "part"), &cell_load(&v_chosen, "chosen"), &t98_unpack[1].clone());
} });
            if t97_code == 1 { break; }
        }
        cell_store(&v_shuffled, py_call(&py_builtin("list"), &vec![cell_load(&v_items, "items")], &Vec::new()));
        let t99_iter = py_iterate(&py_call(&py_builtin("zip"), &vec![cell_load(&v_positions, "positions"), cell_load(&v_part, "part")], &py_kwargs(vec![(Some("strict"), v_bool(true))])));
        loop {
            let Some(t101_item) = py_iter_next(&t99_iter) else { break; };
            let t102_unpack = py_unpack(&t101_item, 2);
            cell_store(&v_position, t102_unpack[0].clone());
            cell_store(&v_item, t102_unpack[1].clone());
            let t103_code = py_run_loop_body({ let v_shuffled = v_shuffled.clone(); let v_position = v_position.clone(); let v_item = v_item.clone(); move || {
    py_set_item(&cell_load(&v_shuffled, "shuffled"), &cell_load(&v_position, "position"), &cell_load(&v_item, "item"));
} });
            if t103_code == 1 { break; }
        }
        signal_return(cell_load(&v_shuffled, "shuffled"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_shuffle_pairs")))) {
        cell_store(&v_paired, py_call(&py_builtin("list"), &vec![cell_load(&v_items, "items")], &Vec::new()));
        let t104_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(0), py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_paired, "paired")], &Vec::new()), &v_int(1)), v_int(2)], &Vec::new()));
        loop {
            let Some(t106_item) = py_iter_next(&t104_iter) else { break; };
            cell_store(&v_index, t106_item);
            let t107_code = py_run_loop_body({ let v_self = v_self.clone(); let v_paired = v_paired.clone(); let v_index = v_index.clone(); move || {
    if py_truthy(&v_bool(py_compare_op("<", &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()), &v_float(0.5)))) {
        let t108_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_paired, "paired"), &py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1))), py_subscript(&cell_load(&v_paired, "paired"), &cell_load(&v_index, "index"))]), 2);
        py_set_item(&cell_load(&v_paired, "paired"), &cell_load(&v_index, "index"), &t108_unpack[0].clone());
        py_set_item(&cell_load(&v_paired, "paired"), &py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1)), &t108_unpack[1].clone());
    }
} });
            if t107_code == 1 { break; }
        }
        signal_return(cell_load(&v_paired, "paired"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_permute_blocks")))) {
        cell_store(&v_size, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("大きさ")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_size, "size"), &v_int(1)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の大きさは 1 以上で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_blocks, { let v_items = v_items.clone(); let v_size = v_size.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t109_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(0), py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new()), cell_load(&v_size, "size")], &Vec::new()));
    loop {
        let Some(t110_item) = py_iter_next(&t109_iter) else { break; };
        cell_store(&v_index, t110_item);
        items.push(py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_index, "index"), stop: py_bin_op("+", &cell_load(&v_index, "index"), &cell_load(&v_size, "size")), step: v_none() }))));
    }
    v_list(items)
} });
        let t111_iter = py_iterate(&py_call(&py_builtin("range"), &vec![py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_blocks, "blocks")], &Vec::new()), &v_int(1)), v_int(0), py_unary("-", &v_int(1))], &Vec::new()));
        loop {
            let Some(t113_item) = py_iter_next(&t111_iter) else { break; };
            cell_store(&v_index, t113_item);
            let t114_code = py_run_loop_body({ let v_chosen = v_chosen.clone(); let v_self = v_self.clone(); let v_index = v_index.clone(); let v_blocks = v_blocks.clone(); move || {
    cell_store(&v_chosen, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_below"), &vec![py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1))], &Vec::new()));
    let t115_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_blocks, "blocks"), &cell_load(&v_chosen, "chosen")), py_subscript(&cell_load(&v_blocks, "blocks"), &cell_load(&v_index, "index"))]), 2);
    py_set_item(&cell_load(&v_blocks, "blocks"), &cell_load(&v_index, "index"), &t115_unpack[0].clone());
    py_set_item(&cell_load(&v_blocks, "blocks"), &cell_load(&v_chosen, "chosen"), &t115_unpack[1].clone());
} });
            if t114_code == 1 { break; }
        }
        signal_return({ let v_blocks = v_blocks.clone(); {
    let v_block = cell(v_unbound());
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t116_iter = py_iterate(&cell_load(&v_blocks, "blocks"));
    loop {
        let Some(t117_item) = py_iter_next(&t116_iter) else { break; };
        cell_store(&v_block, t117_item);
        let t118_iter = py_iterate(&cell_load(&v_block, "block"));
        loop {
            let Some(t119_item) = py_iter_next(&t118_iter) else { break; };
            cell_store(&v_item, t119_item);
            items.push(cell_load(&v_item, "item"));
        }
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_tournament")))) {
        cell_store(&v_entrants, py_call(&py_builtin("list"), &vec![cell_load(&v_items, "items")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &py_call(&py_builtin("len"), &vec![cell_load(&v_entrants, "entrants")], &Vec::new()), &v_int(2)))) {
            signal_return(cell_load(&v_entrants, "entrants"));
        }
        let t120_iter = py_iterate(&py_call(&py_builtin("range"), &vec![py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_entrants, "entrants")], &Vec::new()), &v_int(1)), v_int(0), py_unary("-", &v_int(1))], &Vec::new()));
        loop {
            let Some(t122_item) = py_iter_next(&t120_iter) else { break; };
            cell_store(&v_index, t122_item);
            let t123_code = py_run_loop_body({ let v_chosen = v_chosen.clone(); let v_self = v_self.clone(); let v_index = v_index.clone(); let v_entrants = v_entrants.clone(); move || {
    cell_store(&v_chosen, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_below"), &vec![py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1))], &Vec::new()));
    let t124_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_entrants, "entrants"), &cell_load(&v_chosen, "chosen")), py_subscript(&cell_load(&v_entrants, "entrants"), &cell_load(&v_index, "index"))]), 2);
    py_set_item(&cell_load(&v_entrants, "entrants"), &cell_load(&v_index, "index"), &t124_unpack[0].clone());
    py_set_item(&cell_load(&v_entrants, "entrants"), &cell_load(&v_chosen, "chosen"), &t124_unpack[1].clone());
} });
            if t123_code == 1 { break; }
        }
        cell_store(&v_winners, v_list(vec![]));
        let t125_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(0), py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_entrants, "entrants")], &Vec::new()), &v_int(1)), v_int(2)], &Vec::new()));
        loop {
            let Some(t127_item) = py_iter_next(&t125_iter) else { break; };
            cell_store(&v_index, t127_item);
            let t128_code = py_run_loop_body({ let v_self = v_self.clone(); let v_winners = v_winners.clone(); let v_entrants = v_entrants.clone(); let v_index = v_index.clone(); move || {
    if py_truthy(&v_bool(py_compare_op("<", &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()), &v_float(0.5)))) {
        let _ = py_call(&py_attr(&cell_load(&v_winners, "winners"), "append"), &vec![py_subscript(&cell_load(&v_entrants, "entrants"), &cell_load(&v_index, "index"))], &Vec::new());
    } else {
        let _ = py_call(&py_attr(&cell_load(&v_winners, "winners"), "append"), &vec![py_subscript(&cell_load(&v_entrants, "entrants"), &py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1)))], &Vec::new());
    }
} });
            if t128_code == 1 { break; }
        }
        if py_truthy(&v_bool(py_eq(&py_bin_op("%", &py_call(&py_builtin("len"), &vec![cell_load(&v_entrants, "entrants")], &Vec::new()), &v_int(2)), &v_int(1)))) {
            let _ = py_call(&py_attr(&cell_load(&v_winners, "winners"), "append"), &vec![py_subscript(&cell_load(&v_entrants, "entrants"), &py_unary("-", &v_int(1)))], &Vec::new());
        }
        signal_return(cell_load(&v_winners, "winners"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_partition")))) {
        cell_store(&v_groups, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("グループ数")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_groups, "groups"), &v_int(1))), { let v_groups = v_groups.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_groups, "groups"), &v_int(10000))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_partition のグループ数は 1 から 10000 までで書いてください"]))], &Vec::new()));
        }
        cell_store(&v_shuffled, py_call(&py_builtin("list"), &vec![cell_load(&v_items, "items")], &Vec::new()));
        let t129_iter = py_iterate(&py_call(&py_builtin("range"), &vec![py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_shuffled, "shuffled")], &Vec::new()), &v_int(1)), v_int(0), py_unary("-", &v_int(1))], &Vec::new()));
        loop {
            let Some(t131_item) = py_iter_next(&t129_iter) else { break; };
            cell_store(&v_index, t131_item);
            let t132_code = py_run_loop_body({ let v_chosen = v_chosen.clone(); let v_self = v_self.clone(); let v_index = v_index.clone(); let v_shuffled = v_shuffled.clone(); move || {
    cell_store(&v_chosen, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_below"), &vec![py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1))], &Vec::new()));
    let t133_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_shuffled, "shuffled"), &cell_load(&v_chosen, "chosen")), py_subscript(&cell_load(&v_shuffled, "shuffled"), &cell_load(&v_index, "index"))]), 2);
    py_set_item(&cell_load(&v_shuffled, "shuffled"), &cell_load(&v_index, "index"), &t133_unpack[0].clone());
    py_set_item(&cell_load(&v_shuffled, "shuffled"), &cell_load(&v_chosen, "chosen"), &t133_unpack[1].clone());
} });
            if t132_code == 1 { break; }
        }
        cell_store(&v_result, { let v_groups = v_groups.clone(); {
    let v__ = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t134_iter = py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_groups, "groups")], &Vec::new()));
    loop {
        let Some(t135_item) = py_iter_next(&t134_iter) else { break; };
        cell_store(&v__, t135_item);
        items.push(v_list(vec![]));
    }
    v_list(items)
} });
        let t136_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_shuffled, "shuffled")], &Vec::new()));
        loop {
            let Some(t138_item) = py_iter_next(&t136_iter) else { break; };
            let t139_unpack = py_unpack(&t138_item, 2);
            cell_store(&v_index, t139_unpack[0].clone());
            cell_store(&v_item, t139_unpack[1].clone());
            let t140_code = py_run_loop_body({ let v_result = v_result.clone(); let v_index = v_index.clone(); let v_groups = v_groups.clone(); let v_item = v_item.clone(); move || {
    let _ = py_call(&py_attr(&py_subscript(&cell_load(&v_result, "result"), &py_bin_op("%", &cell_load(&v_index, "index"), &cell_load(&v_groups, "groups"))), "append"), &vec![cell_load(&v_item, "item")], &Vec::new());
} });
            if t140_code == 1 { break; }
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_derangement")))) {
        if py_truthy(&v_bool(py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new()), &v_int(1)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_derangement は要素が 1 個のリストでは元の位置を避けられません"]))], &Vec::new()));
        }
        cell_store(&v_positions, py_call(&py_builtin("list"), &vec![py_call(&py_builtin("range"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new())], &Vec::new())], &Vec::new()));
        let t141_iter = py_iterate(&py_call(&py_builtin("range"), &vec![py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_positions, "positions")], &Vec::new()), &v_int(1)), v_int(0), py_unary("-", &v_int(1))], &Vec::new()));
        loop {
            let Some(t143_item) = py_iter_next(&t141_iter) else { break; };
            cell_store(&v_index, t143_item);
            let t144_code = py_run_loop_body({ let v_chosen = v_chosen.clone(); let v_self = v_self.clone(); let v_index = v_index.clone(); let v_positions = v_positions.clone(); move || {
    cell_store(&v_chosen, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_below"), &vec![py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1))], &Vec::new()));
    let t145_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_positions, "positions"), &cell_load(&v_chosen, "chosen")), py_subscript(&cell_load(&v_positions, "positions"), &cell_load(&v_index, "index"))]), 2);
    py_set_item(&cell_load(&v_positions, "positions"), &cell_load(&v_index, "index"), &t145_unpack[0].clone());
    py_set_item(&cell_load(&v_positions, "positions"), &cell_load(&v_chosen, "chosen"), &t145_unpack[1].clone());
} });
            if t144_code == 1 { break; }
        }
        cell_store(&v_fixed, { let v_positions = v_positions.clone(); {
    let v_index = cell(v_unbound());
    let v_position = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t146_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_positions, "positions")], &Vec::new()));
    loop {
        let Some(t147_item) = py_iter_next(&t146_iter) else { break; };
        let t148_unpack = py_unpack(&t147_item, 2);
        cell_store(&v_index, t148_unpack[0].clone());
        cell_store(&v_position, t148_unpack[1].clone());
        if py_truthy(&v_bool(py_eq(&cell_load(&v_index, "index"), &cell_load(&v_position, "position")))) {
            items.push(cell_load(&v_index, "index"));
        }
    }
    v_list(items)
} });
        if py_truthy(&v_bool(py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_fixed, "fixed")], &Vec::new()), &v_int(1)))) {
            cell_store(&v_target, py_subscript(&cell_load(&v_fixed, "fixed"), &v_int(0)));
            cell_store(&v_other, py_cond(py_truthy(&v_bool((!py_eq(&cell_load(&v_target, "target"), &v_int(0))))), move || v_int(0), move || v_int(1)));
            let t149_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_positions, "positions"), &cell_load(&v_other, "other")), py_subscript(&cell_load(&v_positions, "positions"), &cell_load(&v_target, "target"))]), 2);
            py_set_item(&cell_load(&v_positions, "positions"), &cell_load(&v_target, "target"), &t149_unpack[0].clone());
            py_set_item(&cell_load(&v_positions, "positions"), &cell_load(&v_other, "other"), &t149_unpack[1].clone());
        } else {
            if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_fixed, "fixed")], &Vec::new()), &v_int(1)))) {
                cell_store(&v_rotated, py_bin_op("+", &py_subscript(&cell_load(&v_fixed, "fixed"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))), &py_subscript(&cell_load(&v_fixed, "fixed"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: v_int(1), step: v_none() })))));
                let t150_iter = py_iterate(&py_call(&py_builtin("zip"), &vec![cell_load(&v_fixed, "fixed"), cell_load(&v_rotated, "rotated")], &py_kwargs(vec![(Some("strict"), v_bool(true))])));
                loop {
                    let Some(t152_item) = py_iter_next(&t150_iter) else { break; };
                    let t153_unpack = py_unpack(&t152_item, 2);
                    cell_store(&v_index, t153_unpack[0].clone());
                    cell_store(&v_position, t153_unpack[1].clone());
                    let t154_code = py_run_loop_body({ let v_positions = v_positions.clone(); let v_index = v_index.clone(); let v_position = v_position.clone(); move || {
    py_set_item(&cell_load(&v_positions, "positions"), &cell_load(&v_index, "index"), &cell_load(&v_position, "position"));
} });
                    if t154_code == 1 { break; }
                }
            }
        }
        signal_return({ let v_positions = v_positions.clone(); let v_items = v_items.clone(); {
    let v_position = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t155_iter = py_iterate(&cell_load(&v_positions, "positions"));
    loop {
        let Some(t156_item) = py_iter_next(&t155_iter) else { break; };
        cell_store(&v_position, t156_item);
        items.push(py_subscript(&cell_load(&v_items, "items"), &cell_load(&v_position, "position")));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("random_shuffle_blocks"), v_str("random_reverse_blocks"), v_str("random_rotate_blocks")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_size, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("大きさ")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_size, "size"), &v_int(1)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の大きさは 1 以上で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_blocks, { let v_items = v_items.clone(); let v_size = v_size.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t157_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(0), py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new()), cell_load(&v_size, "size")], &Vec::new()));
    loop {
        let Some(t158_item) = py_iter_next(&t157_iter) else { break; };
        cell_store(&v_index, t158_item);
        items.push(py_call(&py_builtin("list"), &vec![py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_index, "index"), stop: py_bin_op("+", &cell_load(&v_index, "index"), &cell_load(&v_size, "size")), step: v_none() })))], &Vec::new()));
    }
    v_list(items)
} });
        let t159_iter = py_iterate(&cell_load(&v_blocks, "blocks"));
        loop {
            let Some(t161_item) = py_iter_next(&t159_iter) else { break; };
            cell_store(&v_block, t161_item);
            let t162_code = py_run_loop_body({ let v_name = v_name.clone(); let v_index = v_index.clone(); let v_block = v_block.clone(); let v_chosen = v_chosen.clone(); let v_self = v_self.clone(); let v_offset = v_offset.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_shuffle_blocks")))) {
        let t163_iter = py_iterate(&py_call(&py_builtin("range"), &vec![py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_block, "block")], &Vec::new()), &v_int(1)), v_int(0), py_unary("-", &v_int(1))], &Vec::new()));
        loop {
            let Some(t165_item) = py_iter_next(&t163_iter) else { break; };
            cell_store(&v_index, t165_item);
            let t166_code = py_run_loop_body({ let v_chosen = v_chosen.clone(); let v_self = v_self.clone(); let v_index = v_index.clone(); let v_block = v_block.clone(); move || {
    cell_store(&v_chosen, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_below"), &vec![py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1))], &Vec::new()));
    let t167_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_block, "block"), &cell_load(&v_chosen, "chosen")), py_subscript(&cell_load(&v_block, "block"), &cell_load(&v_index, "index"))]), 2);
    py_set_item(&cell_load(&v_block, "block"), &cell_load(&v_index, "index"), &t167_unpack[0].clone());
    py_set_item(&cell_load(&v_block, "block"), &cell_load(&v_chosen, "chosen"), &t167_unpack[1].clone());
} });
            if t166_code == 1 { break; }
        }
    } else {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_reverse_blocks")))) {
            if py_truthy(&v_bool(py_compare_op("<", &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()), &v_float(0.5)))) {
                let _ = py_call(&py_attr(&cell_load(&v_block, "block"), "reverse"), &Vec::new(), &Vec::new());
            }
        } else {
            cell_store(&v_offset, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_below"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_block, "block")], &Vec::new())], &Vec::new()));
            py_set_item(&cell_load(&v_block, "block"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: v_none(), step: v_none() })), &py_bin_op("+", &py_subscript(&cell_load(&v_block, "block"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_offset, "offset"), stop: v_none(), step: v_none() }))), &py_subscript(&cell_load(&v_block, "block"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_offset, "offset"), step: v_none() })))));
        }
    }
} });
            if t162_code == 1 { break; }
        }
        signal_return({ let v_blocks = v_blocks.clone(); {
    let v_block = cell(v_unbound());
    let v_item = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t168_iter = py_iterate(&cell_load(&v_blocks, "blocks"));
    loop {
        let Some(t169_item) = py_iter_next(&t168_iter) else { break; };
        cell_store(&v_block, t169_item);
        let t170_iter = py_iterate(&cell_load(&v_block, "block"));
        loop {
            let Some(t171_item) = py_iter_next(&t170_iter) else { break; };
            cell_store(&v_item, t171_item);
            items.push(cell_load(&v_item, "item"));
        }
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_shuffle_triples")))) {
        cell_store(&v_triples, { let v_items = v_items.clone(); {
    let v_index = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t172_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(0), py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new()), v_int(3)], &Vec::new()));
    loop {
        let Some(t173_item) = py_iter_next(&t172_iter) else { break; };
        cell_store(&v_index, t173_item);
        items.push(py_call(&py_builtin("list"), &vec![py_subscript(&cell_load(&v_items, "items"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_index, "index"), stop: py_bin_op("+", &cell_load(&v_index, "index"), &v_int(3)), step: v_none() })))], &Vec::new()));
    }
    v_list(items)
} });
        let t174_iter = py_iterate(&cell_load(&v_triples, "triples"));
        loop {
            let Some(t176_item) = py_iter_next(&t174_iter) else { break; };
            cell_store(&v_triple, t176_item);
            let t177_code = py_run_loop_body({ let v_index = v_index.clone(); let v_triple = v_triple.clone(); let v_chosen = v_chosen.clone(); let v_self = v_self.clone(); move || {
    let t178_iter = py_iterate(&py_call(&py_builtin("range"), &vec![py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_triple, "triple")], &Vec::new()), &v_int(1)), v_int(0), py_unary("-", &v_int(1))], &Vec::new()));
    loop {
        let Some(t180_item) = py_iter_next(&t178_iter) else { break; };
        cell_store(&v_index, t180_item);
        let t181_code = py_run_loop_body({ let v_chosen = v_chosen.clone(); let v_self = v_self.clone(); let v_index = v_index.clone(); let v_triple = v_triple.clone(); move || {
    cell_store(&v_chosen, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_below"), &vec![py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1))], &Vec::new()));
    let t182_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_triple, "triple"), &cell_load(&v_chosen, "chosen")), py_subscript(&cell_load(&v_triple, "triple"), &cell_load(&v_index, "index"))]), 2);
    py_set_item(&cell_load(&v_triple, "triple"), &cell_load(&v_index, "index"), &t182_unpack[0].clone());
    py_set_item(&cell_load(&v_triple, "triple"), &cell_load(&v_chosen, "chosen"), &t182_unpack[1].clone());
} });
        if t181_code == 1 { break; }
    }
} });
            if t177_code == 1 { break; }
        }
        signal_return({ let v_triples = v_triples.clone(); {
    let v_item = cell(v_unbound());
    let v_triple = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t183_iter = py_iterate(&cell_load(&v_triples, "triples"));
    loop {
        let Some(t184_item) = py_iter_next(&t183_iter) else { break; };
        cell_store(&v_triple, t184_item);
        let t185_iter = py_iterate(&cell_load(&v_triple, "triple"));
        loop {
            let Some(t186_item) = py_iter_next(&t185_iter) else { break; };
            cell_store(&v_item, t186_item);
            items.push(cell_load(&v_item, "item"));
        }
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_knockout")))) {
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_items, "items")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_knockout の空のリストからは選べません"]))], &Vec::new()));
        }
        cell_store(&v_entrants, py_call(&py_builtin("list"), &vec![cell_load(&v_items, "items")], &Vec::new()));
        let t187_iter = py_iterate(&py_call(&py_builtin("range"), &vec![py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_entrants, "entrants")], &Vec::new()), &v_int(1)), v_int(0), py_unary("-", &v_int(1))], &Vec::new()));
        loop {
            let Some(t189_item) = py_iter_next(&t187_iter) else { break; };
            cell_store(&v_index, t189_item);
            let t190_code = py_run_loop_body({ let v_chosen = v_chosen.clone(); let v_self = v_self.clone(); let v_index = v_index.clone(); let v_entrants = v_entrants.clone(); move || {
    cell_store(&v_chosen, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_below"), &vec![py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1))], &Vec::new()));
    let t191_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_entrants, "entrants"), &cell_load(&v_chosen, "chosen")), py_subscript(&cell_load(&v_entrants, "entrants"), &cell_load(&v_index, "index"))]), 2);
    py_set_item(&cell_load(&v_entrants, "entrants"), &cell_load(&v_index, "index"), &t191_unpack[0].clone());
    py_set_item(&cell_load(&v_entrants, "entrants"), &cell_load(&v_chosen, "chosen"), &t191_unpack[1].clone());
} });
            if t190_code == 1 { break; }
        }
        while py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_entrants, "entrants")], &Vec::new()), &v_int(1)))) {
            let t193_code = py_run_loop_body({ let v_winners = v_winners.clone(); let v_index = v_index.clone(); let v_entrants = v_entrants.clone(); let v_self = v_self.clone(); move || {
    cell_store(&v_winners, v_list(vec![]));
    let t194_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(0), py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_entrants, "entrants")], &Vec::new()), &v_int(1)), v_int(2)], &Vec::new()));
    loop {
        let Some(t196_item) = py_iter_next(&t194_iter) else { break; };
        cell_store(&v_index, t196_item);
        let t197_code = py_run_loop_body({ let v_self = v_self.clone(); let v_winners = v_winners.clone(); let v_entrants = v_entrants.clone(); let v_index = v_index.clone(); move || {
    if py_truthy(&v_bool(py_compare_op("<", &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()), &v_float(0.5)))) {
        let _ = py_call(&py_attr(&cell_load(&v_winners, "winners"), "append"), &vec![py_subscript(&cell_load(&v_entrants, "entrants"), &cell_load(&v_index, "index"))], &Vec::new());
    } else {
        let _ = py_call(&py_attr(&cell_load(&v_winners, "winners"), "append"), &vec![py_subscript(&cell_load(&v_entrants, "entrants"), &py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1)))], &Vec::new());
    }
} });
        if t197_code == 1 { break; }
    }
    if py_truthy(&v_bool(py_eq(&py_bin_op("%", &py_call(&py_builtin("len"), &vec![cell_load(&v_entrants, "entrants")], &Vec::new()), &v_int(2)), &v_int(1)))) {
        let _ = py_call(&py_attr(&cell_load(&v_winners, "winners"), "append"), &vec![py_subscript(&cell_load(&v_entrants, "entrants"), &py_unary("-", &v_int(1)))], &Vec::new());
    }
    cell_store(&v_entrants, cell_load(&v_winners, "winners"));
} });
            if t193_code == 1 { break; }
        }
        signal_return(py_subscript(&cell_load(&v_entrants, "entrants"), &v_int(0)));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_choices")))) {
        cell_store(&v_count, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("個数")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(0))), { let v_count = v_count.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_count, "count"), &v_int(1000000))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_choices の個数は 0 から 1000000 までで書いてください"]))], &Vec::new()));
        }
        if py_truthy(&py_and(&cell_load(&v_count, "count"), { let v_items = v_items.clone(); move || v_bool(!py_truthy(&cell_load(&v_items, "items"))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_choices の空のリストからは選べません"]))], &Vec::new()));
        }
        signal_return({ let v_count = v_count.clone(); let v_items = v_items.clone(); let v_self = v_self.clone(); {
    let v__ = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t198_iter = py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_count, "count")], &Vec::new()));
    loop {
        let Some(t199_item) = py_iter_next(&t198_iter) else { break; };
        cell_store(&v__, t199_item);
        items.push(py_subscript(&cell_load(&v_items, "items"), &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_below"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new())], &Vec::new())));
    }
    v_list(items)
} });
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_choice")))) {
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_items, "items")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_choice の空のリストからは選べません"]))], &Vec::new()));
        }
        signal_return(py_subscript(&cell_load(&v_items, "items"), &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_below"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new())], &Vec::new())));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("random_sample")))) {
        cell_store(&v_count, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("個数")], &Vec::new()));
        if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_count, "count"), &v_int(0))), { let v_count = v_count.clone(); let v_items = v_items.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_count, "count"), &py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new()))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": random_sample の個数は 0 から ", &py_fstr_value(&py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new()), 0, ""), " までで書いてください"]))], &Vec::new()));
        }
        cell_store(&v_positions, py_call(&py_builtin("list"), &vec![py_call(&py_builtin("range"), &vec![py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new())], &Vec::new())], &Vec::new()));
        let t200_iter = py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_count, "count")], &Vec::new()));
        loop {
            let Some(t202_item) = py_iter_next(&t200_iter) else { break; };
            cell_store(&v_index, t202_item);
            let t203_code = py_run_loop_body({ let v_chosen = v_chosen.clone(); let v_index = v_index.clone(); let v_self = v_self.clone(); let v_items = v_items.clone(); let v_positions = v_positions.clone(); move || {
    cell_store(&v_chosen, py_bin_op("+", &cell_load(&v_index, "index"), &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_below"), &vec![py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new()), &cell_load(&v_index, "index"))], &Vec::new())));
    let t204_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_positions, "positions"), &cell_load(&v_chosen, "chosen")), py_subscript(&cell_load(&v_positions, "positions"), &cell_load(&v_index, "index"))]), 2);
    py_set_item(&cell_load(&v_positions, "positions"), &cell_load(&v_index, "index"), &t204_unpack[0].clone());
    py_set_item(&cell_load(&v_positions, "positions"), &cell_load(&v_chosen, "chosen"), &t204_unpack[1].clone());
} });
            if t203_code == 1 { break; }
        }
        signal_return({ let v_positions = v_positions.clone(); let v_count = v_count.clone(); let v_items = v_items.clone(); {
    let v_position = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t205_iter = py_iterate(&py_subscript(&cell_load(&v_positions, "positions"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: cell_load(&v_count, "count"), step: v_none() }))));
    loop {
        let Some(t206_item) = py_iter_next(&t205_iter) else { break; };
        cell_store(&v_position, t206_item);
        items.push(py_subscript(&cell_load(&v_items, "items"), &cell_load(&v_position, "position")));
    }
    v_list(items)
} });
    }
    cell_store(&v_shuffled, py_call(&py_builtin("list"), &vec![cell_load(&v_items, "items")], &Vec::new()));
    let t207_iter = py_iterate(&py_call(&py_builtin("range"), &vec![py_bin_op("-", &py_call(&py_builtin("len"), &vec![cell_load(&v_shuffled, "shuffled")], &Vec::new()), &v_int(1)), v_int(0), py_unary("-", &v_int(1))], &Vec::new()));
    loop {
        let Some(t209_item) = py_iter_next(&t207_iter) else { break; };
        cell_store(&v_index, t209_item);
        let t210_code = py_run_loop_body({ let v_chosen = v_chosen.clone(); let v_self = v_self.clone(); let v_index = v_index.clone(); let v_shuffled = v_shuffled.clone(); move || {
    cell_store(&v_chosen, py_call(&py_attr(&cell_load(&v_self, "self"), "_random_below"), &vec![py_bin_op("+", &cell_load(&v_index, "index"), &v_int(1))], &Vec::new()));
    let t211_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_shuffled, "shuffled"), &cell_load(&v_chosen, "chosen")), py_subscript(&cell_load(&v_shuffled, "shuffled"), &cell_load(&v_index, "index"))]), 2);
    py_set_item(&cell_load(&v_shuffled, "shuffled"), &cell_load(&v_index, "index"), &t211_unpack[0].clone());
    py_set_item(&cell_load(&v_shuffled, "shuffled"), &cell_load(&v_chosen, "chosen"), &t211_unpack[1].clone());
} });
        if t210_code == 1 { break; }
    }
    signal_return(cell_load(&v_shuffled, "shuffled"));
} })
})), ("_checked_weights", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t212_bound = py_bind("_checked_weights", &["items", "weights", "line", "name"], vec![], &[], vec![], args, kwargs);
let v_items = cell(t212_bound[0].clone());
let v_weights = cell(t212_bound[1].clone());
let v_line = cell(t212_bound[2].clone());
let v_name = cell(t212_bound[3].clone());
let v_self = cell(self_value.clone());
let v_checked = cell(v_unbound());
let v_total = cell(v_unbound());
let v_value = cell(v_unbound());
let v_weight = cell(v_unbound());
py_run_func({ let v_checked = v_checked.clone(); let v_items = v_items.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_self = v_self.clone(); let v_total = v_total.clone(); let v_value = v_value.clone(); let v_weight = v_weight.clone(); let v_weights = v_weights.clone(); move || {
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_items, "items")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の空のリストからは選べません"]))], &Vec::new()));
    }
    if py_truthy(&v_bool((!py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_weights, "weights")], &Vec::new()), &py_call(&py_builtin("len"), &vec![cell_load(&v_items, "items")], &Vec::new()))))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の重みは候補と同じ個数で書いてください"]))], &Vec::new()));
    }
    cell_store(&v_checked, v_list(vec![]));
    let t213_iter = py_iterate(&cell_load(&v_weights, "weights"));
    loop {
        let Some(t215_item) = py_iter_next(&t213_iter) else { break; };
        cell_store(&v_weight, t215_item);
        let t216_code = py_run_loop_body({ let v_value = v_value.clone(); let v_self = v_self.clone(); let v_weight = v_weight.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_checked = v_checked.clone(); move || {
    cell_store(&v_value, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![cell_load(&v_weight, "weight"), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("重み")], &Vec::new()));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の重みは0 以上で書いてください"]))], &Vec::new()));
    }
    let _ = py_call(&py_attr(&cell_load(&v_checked, "checked"), "append"), &vec![cell_load(&v_value, "value")], &Vec::new());
} });
        if t216_code == 1 { break; }
    }
    cell_store(&v_total, py_call(&py_attr(&py_load_global(&g_get("_evaluator_random.math"), "math"), "fsum"), &vec![cell_load(&v_checked, "checked")], &Vec::new()));
    if py_truthy(&py_or(&v_bool(py_compare_op("<=", &cell_load(&v_total, "total"), &v_int(0))), { let v_total = v_total.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_random.math"), "math"), "isfinite"), &vec![cell_load(&v_total, "total")], &Vec::new()))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の重みの合計は正の有限の数値で書いてください"]))], &Vec::new()));
    }
    signal_return(v_tuple(vec![cell_load(&v_checked, "checked"), cell_load(&v_total, "total")]));
} })
})), ("_weighted_pick", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t217_bound = py_bind("_weighted_pick", &["items", "checked", "total"], vec![], &[], vec![], args, kwargs);
let v_items = cell(t217_bound[0].clone());
let v_checked = cell(t217_bound[1].clone());
let v_total = cell(t217_bound[2].clone());
let v_self = cell(self_value.clone());
let v_item = cell(v_unbound());
let v_point = cell(v_unbound());
let v_running = cell(v_unbound());
let v_weight = cell(v_unbound());
py_run_func({ let v_checked = v_checked.clone(); let v_item = v_item.clone(); let v_items = v_items.clone(); let v_point = v_point.clone(); let v_running = v_running.clone(); let v_self = v_self.clone(); let v_total = v_total.clone(); let v_weight = v_weight.clone(); move || {
    cell_store(&v_point, py_bin_op("*", &py_call(&py_attr(&cell_load(&v_self, "self"), "_random_unit"), &Vec::new(), &Vec::new()), &cell_load(&v_total, "total")));
    cell_store(&v_running, v_float(0.0));
    let t218_iter = py_iterate(&py_call(&py_builtin("zip"), &vec![cell_load(&v_items, "items"), cell_load(&v_checked, "checked")], &py_kwargs(vec![(Some("strict"), v_bool(true))])));
    loop {
        let Some(t220_item) = py_iter_next(&t218_iter) else { break; };
        let t221_unpack = py_unpack(&t220_item, 2);
        cell_store(&v_item, t221_unpack[0].clone());
        cell_store(&v_weight, t221_unpack[1].clone());
        let t222_code = py_run_loop_body({ let v_running = v_running.clone(); let v_weight = v_weight.clone(); let v_point = v_point.clone(); let v_item = v_item.clone(); move || {
    cell_store(&v_running, py_aug_assign("+", &cell_load(&v_running, "running"), &cell_load(&v_weight, "weight")));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_point, "point"), &cell_load(&v_running, "running")))) {
        signal_return(cell_load(&v_item, "item"));
    }
} });
        if t222_code == 1 { break; }
    }
    let t223_iter = py_iterate(&py_call(&py_builtin("zip"), &vec![py_call(&py_builtin("reversed"), &vec![cell_load(&v_items, "items")], &Vec::new()), py_call(&py_builtin("reversed"), &vec![cell_load(&v_checked, "checked")], &Vec::new())], &py_kwargs(vec![(Some("strict"), v_bool(true))])));
    loop {
        let Some(t225_item) = py_iter_next(&t223_iter) else { break; };
        let t226_unpack = py_unpack(&t225_item, 2);
        cell_store(&v_item, t226_unpack[0].clone());
        cell_store(&v_weight, t226_unpack[1].clone());
        let t227_code = py_run_loop_body({ let v_weight = v_weight.clone(); let v_item = v_item.clone(); move || {
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_weight, "weight"), &v_int(0)))) {
        signal_return(cell_load(&v_item, "item"));
    }
} });
        if t227_code == 1 { break; }
    }
    py_raise_obj(&py_call(&py_builtin("AssertionError"), &vec![v_str("unreachable")], &Vec::new()));
} })
})), ("_probability", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t228_bound = py_bind("_probability", &["value", "line", "name", "label"], vec![v_str("確率")], &[], vec![], args, kwargs);
let v_value = cell(t228_bound[0].clone());
let v_line = cell(t228_bound[1].clone());
let v_name = cell(t228_bound[2].clone());
let v_label = cell(t228_bound[3].clone());
let v_self = cell(self_value.clone());
let v_result = cell(v_unbound());
py_run_func({ let v_label = v_label.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_result = v_result.clone(); let v_self = v_self.clone(); let v_value = v_value.clone(); move || {
    cell_store(&v_result, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_bound"), &vec![cell_load(&v_value, "value"), cell_load(&v_line, "line"), cell_load(&v_name, "name"), cell_load(&v_label, "label")], &Vec::new()));
    if py_truthy(&py_or(&v_bool(py_compare_op("<", &cell_load(&v_result, "result"), &v_int(0))), { let v_result = v_result.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_result, "result"), &v_int(1))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_random.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の", &py_fstr_value(&cell_load(&v_label, "label"), 0, ""), "は 0 から 1 までで書いてください"]))], &Vec::new()));
    }
    signal_return(cell_load(&v_result, "result"));
} })
}))], t1_class_vars.clone());
    g_set("_evaluator_random._RandomMixin", t229_class);
}
