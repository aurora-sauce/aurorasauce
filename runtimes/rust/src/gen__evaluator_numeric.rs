// 📌 生成コード: src/asl/_evaluator_numeric.py から gen.py で変換（手編集しない）
#![allow(unused_variables, unused_mut, dead_code, clippy::type_complexity, clippy::never_loop, clippy::needless_return)]
use crate::*;

pub fn asl_init__evaluator_numeric() {
    g_set("_evaluator_numeric.math", py_module_of("math"));
    g_set("_evaluator_numeric.ROUND_HALF_UP", py_attr(&py_module_of("decimal"), "ROUND_HALF_UP"));
    g_set("_evaluator_numeric.Decimal", py_attr(&py_module_of("decimal"), "Decimal"));
    g_set("_evaluator_numeric.localcontext", py_attr(&py_module_of("decimal"), "localcontext"));
    g_set("_evaluator_numeric._NUMBER_TEXT", py_load_global(&g_get("_evaluator_common._NUMBER_TEXT"), "_NUMBER_TEXT"));
    g_set("_evaluator_numeric.AslRuntimeError", py_load_global(&g_get("_evaluator_common.AslRuntimeError"), "AslRuntimeError"));
    g_set("_evaluator_numeric._is_number", py_load_global(&g_get("_evaluator_common._is_number"), "_is_number"));
    let t1_class_vars: std::rc::Rc<std::cell::RefCell<std::collections::HashMap<String, Value>>> = std::rc::Rc::new(std::cell::RefCell::new(std::collections::HashMap::new()));
    let t102_class = py_make_class("_NumericMixin", vec![], vec![("_to_number", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t2_bound = py_bind("_to_number", &["value", "line"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t2_bound[0].clone());
let v_line = cell(t2_bound[1].clone());
let v_result = cell(v_unbound());
let v_text = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric._is_number"), "_is_number"), &[cell_load(&v_value, "value")])) {
    return cell_load(&v_value, "value");
}
if py_truthy(&v_bool(!py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("str")])))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": number に渡せるのは文字列か数値だけです"]))]));
}
cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_value, "value"), "strip", &[]));
if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric._NUMBER_TEXT"), "_NUMBER_TEXT"), "fullmatch", &[cell_load(&v_text, "text")])))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": '", &py_fstr_value(&cell_load(&v_value, "value"), 0, ""), "' を数値に変換できません"]))]));
}
let t4_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_result = v_result.clone(); let v_text = v_text.clone(); move || {
    cell_store(&v_result, py_cond(py_truthy(&v_bool(py_contains(&cell_load(&v_text, "text"), &v_str(".")))), { let v_text = v_text.clone(); move || py_call_no_kw(&py_builtin("float"), &[cell_load(&v_text, "text")]) }, { let v_text = v_text.clone(); move || py_call_no_kw(&py_builtin("int"), &[cell_load(&v_text, "text")]) }));
} }));
match t4_result {
    Ok(()) => {}
    Err(t5_exc) => {
        let t5_exc = match t5_exc.downcast::<Value>() {
            Ok(boxed) => *boxed,
            Err(payload) => std::panic::resume_unwind(payload),
        };
        let mut t6_matched = false;
        if !t6_matched && py_exc_matches(&t5_exc, &py_builtin("ValueError")) {
            t6_matched = true;
            py_current_exc_push(t5_exc.clone());
            let t7_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 数値が大きすぎます"]))]));
} }));
            py_current_exc_pop();
            if let Err(payload) = t7_hresult {
                std::panic::resume_unwind(payload);
            }
        }
        if !t6_matched {
            py_raise_value(t5_exc);
        }
    }
}
if py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_result, "result"), py_builtin("float")]), { let v_result = v_result.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "isfinite", &[cell_load(&v_result, "result")]))) })) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 数値が大きすぎます"]))]));
}
return cell_load(&v_result, "result");
})), ("_numeric_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t8_bound = py_bind("_numeric_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t8_bound[0].clone());
let v_values = cell(t8_bound[1].clone());
let v_line = cell(t8_bound[2].clone());
let v_self = cell(self_value.clone());
let v_base = cell(v_unbound());
let v_exponent = cell(v_unbound());
let v_left = cell(v_unbound());
let v_right = cell(v_unbound());
let v_value = cell(v_unbound());
py_run_func({ let v_base = v_base.clone(); let v_exponent = v_exponent.clone(); let v_left = v_left.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_right = v_right.clone(); let v_self = v_self.clone(); let v_value = v_value.clone(); let v_values = v_values.clone(); move || {
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_henicosagonal_number"), v_str("is_docosagonal_number"), v_str("is_kaprekar_number"), v_str("henicosagonal_number"), v_str("docosagonal_number"), v_str("decagonal_pyramidal_number"), v_str("derangement_number"), v_str("euler_up_down_number"), v_str("ratio_to_parts_per_sextillion"), v_str("parts_per_sextillion_to_ratio"), v_str("percent_to_parts_per_sextillion"), v_str("parts_per_sextillion_to_percent"), v_str("fraction_to_parts_per_sextillion")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_integer_percent14_builtin", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_nonadecagonal_number"), v_str("is_icosagonal_number"), v_str("is_powerful_number"), v_str("nonadecagonal_number"), v_str("icosagonal_number"), v_str("nonagonal_pyramidal_number"), v_str("hofstadter_q_number"), v_str("integer_partition_number"), v_str("ratio_to_parts_per_quintillion"), v_str("parts_per_quintillion_to_ratio"), v_str("percent_to_parts_per_quintillion"), v_str("parts_per_quintillion_to_percent"), v_str("fraction_to_parts_per_quintillion")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_integer_percent13_builtin", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_heptadecagonal_number"), v_str("is_octadecagonal_number"), v_str("is_composite_number"), v_str("heptadecagonal_number"), v_str("octadecagonal_number"), v_str("octagonal_pyramidal_number"), v_str("narayana_number"), v_str("recaman_number"), v_str("ratio_to_parts_per_quadrillion"), v_str("parts_per_quadrillion_to_ratio"), v_str("percent_to_parts_per_quadrillion"), v_str("parts_per_quadrillion_to_percent"), v_str("fraction_to_parts_per_quadrillion")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_integer_percent12_builtin", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("divide_trunc"), v_str("sign"), v_str("clamp"), v_str("between"), v_str("lerp"), v_str("inverse_lerp"), v_str("map_range"), v_str("gcd"), v_str("lcm"), v_str("is_even"), v_str("is_odd"), v_str("round_to")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_number_expansion_builtin", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_perfect_square"), v_str("is_perfect_cube"), v_str("integer_sqrt"), v_str("next_prime"), v_str("prev_prime"), v_str("prime_count"), v_str("to_base"), v_str("from_base"), v_str("digits_of"), v_str("from_digits"), v_str("simplify_fraction"), v_str("percent_to_fraction"), v_str("compound_percent"), v_str("is_triangular_number"), v_str("triangular_number"), v_str("combinations"), v_str("permutations"), v_str("totient"), v_str("divisor_count"), v_str("divisor_sum"), v_str("is_perfect_number"), v_str("digital_root"), v_str("reverse_digits"), v_str("is_palindrome_number"), v_str("fraction_to_percent"), v_str("percent_difference"), v_str("is_abundant_number"), v_str("is_deficient_number"), v_str("aliquot_sum"), v_str("mobius_function"), v_str("liouville_function"), v_str("integer_log2"), v_str("bit_count"), v_str("bit_length"), v_str("trailing_zeros"), v_str("one_bit_ratio"), v_str("percent_point_change"), v_str("percent_to_ratio"), v_str("remaining_percent"), v_str("is_fibonacci_number"), v_str("is_harshad_number"), v_str("is_armstrong_number"), v_str("is_squarefree"), v_str("fibonacci_number"), v_str("catalan_number"), v_str("double_factorial"), v_str("primorial"), v_str("partition_count"), v_str("ratio_to_percent"), v_str("percent_of_percent"), v_str("add_fractions"), v_str("multiply_fractions"), v_str("is_pentagonal_number"), v_str("is_hexagonal_number"), v_str("is_pronic_number"), v_str("pentagonal_number"), v_str("hexagonal_number"), v_str("lucas_number"), v_str("bell_number"), v_str("derangement_count"), v_str("subtract_fractions"), v_str("divide_fractions"), v_str("compare_fractions"), v_str("percent_to_per_mille"), v_str("per_mille_to_percent"), v_str("is_heptagonal_number"), v_str("is_octagonal_number"), v_str("is_sphenic_number"), v_str("heptagonal_number"), v_str("octagonal_number"), v_str("tetrahedral_number"), v_str("lazy_caterer_number"), v_str("cake_number"), v_str("percent_to_basis_points"), v_str("basis_points_to_percent"), v_str("ratio_to_per_mille"), v_str("per_mille_to_ratio"), v_str("per_mille_to_fraction"), v_str("is_nonagonal_number"), v_str("is_decagonal_number"), v_str("is_semiprime_number"), v_str("nonagonal_number"), v_str("decagonal_number"), v_str("square_pyramidal_number"), v_str("jacobsthal_number"), v_str("pell_number"), v_str("ratio_to_basis_points"), v_str("basis_points_to_ratio"), v_str("basis_points_to_fraction"), v_str("fraction_to_per_mille"), v_str("fraction_to_basis_points"), v_str("is_hendecagonal_number"), v_str("is_dodecagonal_number"), v_str("is_practical_number"), v_str("hendecagonal_number"), v_str("dodecagonal_number"), v_str("pentagonal_pyramidal_number"), v_str("jacobsthal_lucas_number"), v_str("pell_lucas_number"), v_str("ratio_to_parts_per_million"), v_str("parts_per_million_to_ratio"), v_str("percent_to_parts_per_million"), v_str("parts_per_million_to_percent"), v_str("fraction_to_parts_per_million"), v_str("is_tridecagonal_number"), v_str("is_tetradecagonal_number"), v_str("is_smith_number"), v_str("tridecagonal_number"), v_str("tetradecagonal_number"), v_str("hexagonal_pyramidal_number"), v_str("tribonacci_number"), v_str("padovan_number"), v_str("ratio_to_parts_per_billion"), v_str("parts_per_billion_to_ratio"), v_str("percent_to_parts_per_billion"), v_str("parts_per_billion_to_percent"), v_str("fraction_to_parts_per_billion"), v_str("is_pentadecagonal_number"), v_str("is_hexadecagonal_number"), v_str("is_happy_number"), v_str("pentadecagonal_number"), v_str("hexadecagonal_number"), v_str("heptagonal_pyramidal_number"), v_str("perrin_number"), v_str("motzkin_number"), v_str("ratio_to_parts_per_trillion"), v_str("parts_per_trillion_to_ratio"), v_str("percent_to_parts_per_trillion"), v_str("parts_per_trillion_to_percent"), v_str("fraction_to_parts_per_trillion")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_integer_percent_builtin", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("factorial"), v_str("is_prime"), v_str("divisors"), v_str("prime_factors"), v_str("digit_sum"), v_str("digit_count"), v_str("is_multiple_of"), v_str("is_coprime"), v_str("percent_of"), v_str("percent_change"), v_str("increase_by_percent"), v_str("decrease_by_percent"), v_str("is_perfect_square"), v_str("is_perfect_cube"), v_str("integer_sqrt"), v_str("next_prime"), v_str("prev_prime"), v_str("prime_count"), v_str("to_base"), v_str("from_base"), v_str("digits_of"), v_str("from_digits"), v_str("simplify_fraction"), v_str("percent_to_fraction"), v_str("compound_percent"), v_str("is_triangular_number"), v_str("triangular_number"), v_str("combinations"), v_str("permutations"), v_str("totient"), v_str("divisor_count"), v_str("divisor_sum"), v_str("is_perfect_number"), v_str("digital_root"), v_str("reverse_digits"), v_str("is_palindrome_number"), v_str("fraction_to_percent"), v_str("percent_difference")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_number_expansion3_builtin", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("min"), v_str("max")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_left, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_number", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_right, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_number", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("min")))) {
            signal_return(py_cond(py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_left, "left"), &cell_load(&v_right, "right")))), { let v_left = v_left.clone(); move || cell_load(&v_left, "left") }, { let v_right = v_right.clone(); move || cell_load(&v_right, "right") }));
        }
        signal_return(py_cond(py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_left, "left"), &cell_load(&v_right, "right")))), { let v_left = v_left.clone(); move || cell_load(&v_left, "left") }, { let v_right = v_right.clone(); move || cell_load(&v_right, "right") }));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("power")))) {
        cell_store(&v_base, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_number", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        cell_store(&v_exponent, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_number", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_power", &[cell_load(&v_base, "base"), cell_load(&v_exponent, "exponent"), cell_load(&v_line, "line")]));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pi"), v_str("e"), v_str("tau")]), &cell_load(&v_name, "name")))) {
        signal_return(py_subscript(&py_dict_literal(vec![(Some(v_str("pi")), py_attr(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "pi")), (Some(v_str("e")), py_attr(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "e")), (Some(v_str("tau")), py_attr(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "tau"))]), &cell_load(&v_name, "name")));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("sin"), v_str("cos"), v_str("tan"), v_str("asin"), v_str("acos"), v_str("atan"), v_str("atan2"), v_str("hypot"), v_str("degrees"), v_str("radians"), v_str("exp"), v_str("log"), v_str("log10"), v_str("log2")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call_method_no_kw(&cell_load(&v_self, "self"), "_math_builtin", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]));
    }
    cell_store(&v_value, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_number", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("abs")))) {
        signal_return(py_call_no_kw(&py_builtin("abs"), &[cell_load(&v_value, "value")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("sqrt")))) {
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": sqrt に負の数は渡せません"]))]));
        }
        let t10_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_value = v_value.clone(); move || {
    signal_return(py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "sqrt", &[cell_load(&v_value, "value")]));
} }));
        match t10_result {
            Ok(()) => {}
            Err(t11_exc) => {
                let t11_exc = match t11_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t12_matched = false;
                if !t12_matched && py_exc_matches(&t11_exc, &py_builtin("OverflowError")) {
                    t12_matched = true;
                    py_current_exc_push(t11_exc.clone());
                    let t13_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 数値が大きすぎます"]))]));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t13_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t12_matched {
                    py_raise_value(t11_exc);
                }
            }
        }
    }
    if py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("int")])) {
        signal_return(cell_load(&v_value, "value"));
    }
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "isfinite", &[cell_load(&v_value, "value")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 数値が大きすぎます"]))]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("floor")))) {
        signal_return(py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "floor", &[cell_load(&v_value, "value")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("ceil")))) {
        signal_return(py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "ceil", &[cell_load(&v_value, "value")]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("trunc")))) {
        signal_return(py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "trunc", &[cell_load(&v_value, "value")]));
    }
    signal_return(py_cond(py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_value, "value"), &v_int(0)))), { let v_value = v_value.clone(); move || py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "floor", &[py_bin_op("+", &cell_load(&v_value, "value"), &v_float(0.5))]) }, { let v_value = v_value.clone(); move || py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "ceil", &[py_bin_op("-", &cell_load(&v_value, "value"), &v_float(0.5))]) }));
} })
})), ("_number_expansion_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t14_bound = py_bind("_number_expansion_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t14_bound[0].clone());
let v_values = cell(t14_bound[1].clone());
let v_line = cell(t14_bound[2].clone());
let v_self = cell(self_value.clone());
let v_context = cell(v_unbound());
let v_decimal_value = cell(v_unbound());
let v_digits = cell(v_unbound());
let v_divisor = cell(v_unbound());
let v_end = cell(v_unbound());
let v_in_lower = cell(v_unbound());
let v_in_upper = cell(v_unbound());
let v_left = cell(v_unbound());
let v_lower = cell(v_unbound());
let v_out_lower = cell(v_unbound());
let v_out_upper = cell(v_unbound());
let v_precision = cell(v_unbound());
let v_quotient = cell(v_unbound());
let v_result = cell(v_unbound());
let v_right = cell(v_unbound());
let v_rounded = cell(v_unbound());
let v_start = cell(v_unbound());
let v_third = cell(v_unbound());
let v_upper = cell(v_unbound());
let v_value = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("divide_trunc")))) {
    cell_store(&v_left, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_number", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    cell_store(&v_right, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_number", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_right, "right"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 0 で割ることはできません"]))]));
    }
    if py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_left, "left"), py_builtin("int")]), { let v_right = v_right.clone(); move || py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_right, "right"), py_builtin("int")]) })) {
        cell_store(&v_quotient, py_bin_op("//", &py_call_no_kw(&py_builtin("abs"), &[cell_load(&v_left, "left")]), &py_call_no_kw(&py_builtin("abs"), &[cell_load(&v_right, "right")])));
        return py_cond(py_truthy(&v_bool(!py_eq(&v_bool(py_compare_op("<", &cell_load(&v_left, "left"), &v_int(0))), &v_bool(py_compare_op("<", &cell_load(&v_right, "right"), &v_int(0)))))), { let v_quotient = v_quotient.clone(); move || py_unary("-", &cell_load(&v_quotient, "quotient")) }, { let v_quotient = v_quotient.clone(); move || cell_load(&v_quotient, "quotient") });
    }
    let t16_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_quotient = v_quotient.clone(); let v_left = v_left.clone(); let v_right = v_right.clone(); move || {
    cell_store(&v_quotient, py_bin_op("/", &py_call_no_kw(&py_builtin("float"), &[cell_load(&v_left, "left")]), &py_call_no_kw(&py_builtin("float"), &[cell_load(&v_right, "right")])));
} }));
    match t16_result {
        Ok(()) => {}
        Err(t17_exc) => {
            let t17_exc = match t17_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t18_matched = false;
            if !t18_matched && py_exc_matches(&t17_exc, &py_builtin("OverflowError")) {
                t18_matched = true;
                py_current_exc_push(t17_exc.clone());
                let t19_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 数値が大きすぎます"]))]));
} }));
                py_current_exc_pop();
                if let Err(payload) = t19_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t18_matched {
                py_raise_value(t17_exc);
            }
        }
    }
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "isfinite", &[cell_load(&v_quotient, "quotient")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
    }
    return py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "trunc", &[cell_load(&v_quotient, "quotient")]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("sign")))) {
    cell_store(&v_value, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_number", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_value, "value"), &v_int(0)))) {
        return v_int(1);
    }
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
        return py_unary("-", &v_int(1));
    }
    return v_int(0);
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("clamp"), v_str("between")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_value, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_number", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    cell_store(&v_lower, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_number", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    cell_store(&v_upper, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_number", &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_lower, "lower"), &cell_load(&v_upper, "upper")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の下限は上限以下で書いてください"]))]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("between")))) {
        return {
    let t20_cmp = cell_load(&v_lower, "lower");
    let mut t21_cmp_result = true;
    let t22_cmp = if t21_cmp_result { cell_load(&v_value, "value") } else { v_none() };
    if t21_cmp_result && !py_compare_op("<=", &t20_cmp, &t22_cmp) { t21_cmp_result = false; }
    let t23_cmp = if t21_cmp_result { cell_load(&v_upper, "upper") } else { v_none() };
    if t21_cmp_result && !py_compare_op("<=", &t22_cmp, &t23_cmp) { t21_cmp_result = false; }
    v_bool(t21_cmp_result)
};
    }
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &cell_load(&v_lower, "lower")))) {
        return cell_load(&v_lower, "lower");
    }
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_value, "value"), &cell_load(&v_upper, "upper")))) {
        return cell_load(&v_upper, "upper");
    }
    return cell_load(&v_value, "value");
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("lerp"), v_str("inverse_lerp")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_start, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_number", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    cell_store(&v_end, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_number", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    cell_store(&v_third, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_number", &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    if py_truthy(&py_and(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("inverse_lerp"))), { let v_start = v_start.clone(); let v_end = v_end.clone(); move || v_bool(py_eq(&cell_load(&v_start, "start"), &cell_load(&v_end, "end"))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": inverse_lerp の開始と終了は違う数値で書いてください"]))]));
    }
    cell_store(&v_result, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("lerp")))), { let v_start = v_start.clone(); let v_end = v_end.clone(); let v_third = v_third.clone(); move || py_bin_op("+", &cell_load(&v_start, "start"), &py_bin_op("*", &py_bin_op("-", &cell_load(&v_end, "end"), &cell_load(&v_start, "start")), &cell_load(&v_third, "third"))) }, { let v_third = v_third.clone(); let v_start = v_start.clone(); let v_end = v_end.clone(); move || py_bin_op("/", &py_bin_op("-", &cell_load(&v_third, "third"), &cell_load(&v_start, "start")), &py_bin_op("-", &cell_load(&v_end, "end"), &cell_load(&v_start, "start"))) }));
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("map_range")))) {
    let t26_unpack = py_unpack(&{ let v_values = v_values.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); {
    let v_item = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_values, "values")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t24_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_item = v_item.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t24_pull = t24_pull.clone(); let v_values = v_values.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t25_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t25_item) = t25_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_item, t25_item);
                return Some(py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_number", &[cell_load(&v_item, "item"), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
            }
        }
        _ => None,
        }
    } }));
    let pull_for_iter = pull.borrow().as_ref().unwrap().clone();
    Value::Iter(std::rc::Rc::new(std::cell::RefCell::new(move || {
        if done.get() { return None; }
        let value = pull_for_iter(0);
        if value.is_none() { done.set(true); }
        value
    })))
} }, 5);
    cell_store(&v_value, t26_unpack[0].clone());
    cell_store(&v_in_lower, t26_unpack[1].clone());
    cell_store(&v_in_upper, t26_unpack[2].clone());
    cell_store(&v_out_lower, t26_unpack[3].clone());
    cell_store(&v_out_upper, t26_unpack[4].clone());
    if py_truthy(&v_bool(py_eq(&cell_load(&v_in_lower, "in_lower"), &cell_load(&v_in_upper, "in_upper")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": map_range の変換前の下限と上限は違う数値で書いてください"]))]));
    }
    cell_store(&v_result, py_bin_op("+", &cell_load(&v_out_lower, "out_lower"), &py_bin_op("/", &py_bin_op("*", &py_bin_op("-", &cell_load(&v_value, "value"), &cell_load(&v_in_lower, "in_lower")), &py_bin_op("-", &cell_load(&v_out_upper, "out_upper"), &cell_load(&v_out_lower, "out_lower"))), &py_bin_op("-", &cell_load(&v_in_upper, "in_upper"), &cell_load(&v_in_lower, "in_lower")))));
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("gcd"), v_str("lcm")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_left, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("1 つ目")]));
    cell_store(&v_right, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("2 つ目")]));
    cell_store(&v_divisor, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "gcd", &[cell_load(&v_left, "left"), cell_load(&v_right, "right")]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("gcd")))) {
        return cell_load(&v_divisor, "divisor");
    }
    if py_truthy(&py_or(&v_bool(py_eq(&cell_load(&v_left, "left"), &v_int(0))), { let v_right = v_right.clone(); move || v_bool(py_eq(&cell_load(&v_right, "right"), &v_int(0))) })) {
        return v_int(0);
    }
    return py_call_no_kw(&py_builtin("abs"), &[py_bin_op("*", &py_bin_op("//", &cell_load(&v_left, "left"), &cell_load(&v_divisor, "divisor")), &cell_load(&v_right, "right"))]);
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_even"), v_str("is_odd")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_value, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("値")]));
    return py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_even")))), { let v_value = v_value.clone(); move || v_bool(py_eq(&py_bin_op("%", &cell_load(&v_value, "value"), &v_int(2)), &v_int(0))) }, { let v_value = v_value.clone(); move || v_bool(!py_eq(&py_bin_op("%", &cell_load(&v_value, "value"), &v_int(2)), &v_int(0))) });
}
cell_store(&v_value, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_number", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
cell_store(&v_digits, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("桁数")]));
if py_truthy(&v_bool(!py_truthy(&{
    let t27_cmp = py_unary("-", &v_int(100));
    let mut t28_cmp_result = true;
    let t29_cmp = if t28_cmp_result { cell_load(&v_digits, "digits") } else { v_none() };
    if t28_cmp_result && !py_compare_op("<=", &t27_cmp, &t29_cmp) { t28_cmp_result = false; }
    let t30_cmp = if t28_cmp_result { v_int(100) } else { v_none() };
    if t28_cmp_result && !py_compare_op("<=", &t29_cmp, &t30_cmp) { t28_cmp_result = false; }
    v_bool(t28_cmp_result)
}))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": round_to の桁数は -100 から 100 までで書いてください"]))]));
}
if py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("float")]), { let v_value = v_value.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "isfinite", &[cell_load(&v_value, "value")]))) })) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 数値が大きすぎます"]))]));
}
if py_truthy(&py_and(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("int")]), { let v_digits = v_digits.clone(); move || v_bool(py_compare_op(">=", &cell_load(&v_digits, "digits"), &v_int(0))) })) {
    return cell_load(&v_value, "value");
}
cell_store(&v_decimal_value, py_cond(py_truthy(&py_call_no_kw(&py_builtin("isinstance"), &[cell_load(&v_value, "value"), py_builtin("int")])), { let v_value = v_value.clone(); move || py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric.Decimal"), "Decimal"), &[cell_load(&v_value, "value")]) }, { let v_value = v_value.clone(); move || py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric.Decimal"), "Decimal"), &[py_call_no_kw(&py_builtin("str"), &[cell_load(&v_value, "value")])]) }));
cell_store(&v_precision, py_call_no_kw(&py_builtin("max"), &[v_int(50), py_bin_op("+", &py_bin_op("+", &py_call_no_kw(&py_builtin("len"), &[py_attr(&py_call_method_no_kw(&cell_load(&v_decimal_value, "decimal_value"), "as_tuple", &[]), "digits")]), &py_call_no_kw(&py_builtin("abs"), &[cell_load(&v_digits, "digits")])), &v_int(10)), py_cond(py_truthy(&cell_load(&v_decimal_value, "decimal_value")), { let v_decimal_value = v_decimal_value.clone(); let v_digits = v_digits.clone(); move || py_bin_op("+", &py_bin_op("+", &py_call_method_no_kw(&cell_load(&v_decimal_value, "decimal_value"), "adjusted", &[]), &py_call_no_kw(&py_builtin("abs"), &[cell_load(&v_digits, "digits")])), &v_int(10)) }, move || v_int(50))]));
let t31_mgr = py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric.localcontext"), "localcontext"), &[]);
let t32_entered = py_with_enter(&t31_mgr);
cell_store(&v_context, t32_entered);
let t33_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_context = v_context.clone(); let v_precision = v_precision.clone(); let v_rounded = v_rounded.clone(); let v_decimal_value = v_decimal_value.clone(); let v_digits = v_digits.clone(); move || {
    py_set_attr(&cell_load(&v_context, "context"), "prec", cell_load(&v_precision, "precision"));
    cell_store(&v_rounded, py_call_method(&cell_load(&v_decimal_value, "decimal_value"), "quantize", &[py_call_method_no_kw(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric.Decimal"), "Decimal"), &[v_int(1)]), "scaleb", &[py_unary("-", &cell_load(&v_digits, "digits"))])], &py_kwargs(vec![(Some("rounding"), py_load_global(&g_get("_evaluator_numeric.ROUND_HALF_UP"), "ROUND_HALF_UP"))])));
} }));
match t33_result {
    Ok(()) => { py_with_exit(&t31_mgr, None); }
    Err(t34_payload) => {
        match t34_payload.downcast::<Value>() {
            Ok(boxed) => {
                if !py_with_exit(&t31_mgr, Some(&*boxed)) {
                    py_raise_value(*boxed);
                }
            }
            Err(payload) => {
                py_with_exit(&t31_mgr, None);
                std::panic::resume_unwind(payload);
            }
        }
    }
}
if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_digits, "digits"), &v_int(0)))) {
    return py_call_no_kw(&py_builtin("int"), &[cell_load(&v_rounded, "rounded")]);
}
cell_store(&v_result, py_call_no_kw(&py_builtin("float"), &[cell_load(&v_rounded, "rounded")]));
if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
}
return cell_load(&v_result, "result");
})), ("_number_expansion3_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t35_bound = py_bind("_number_expansion3_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t35_bound[0].clone());
let v_values = cell(t35_bound[1].clone());
let v_line = cell(t35_bound[2].clone());
let v_self = cell(self_value.clone());
let v_digits = cell(v_unbound());
let v_divisor = cell(v_unbound());
let v_factors = cell(v_unbound());
let v_label = cell(v_unbound());
let v_large = cell(v_unbound());
let v_left = cell(v_unbound());
let v_rest = cell(v_unbound());
let v_result = cell(v_unbound());
let v_right = cell(v_unbound());
let v_small = cell(v_unbound());
let v_target = cell(v_unbound());
let v_value = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("percent_of"), v_str("percent_change"), v_str("increase_by_percent"), v_str("decrease_by_percent")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_left, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_number", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    cell_store(&v_right, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_number", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    if py_truthy(&py_and(&v_bool(py_contains(&v_tuple(vec![v_str("percent_of"), v_str("percent_change")]), &cell_load(&v_name, "name"))), { let v_left = v_left.clone(); move || v_bool(py_eq(&cell_load(&v_left, "left"), &v_int(0))) })) {
        cell_store(&v_label, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("percent_of")))), move || v_str("全体"), move || v_str("もとの値")));
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の", &py_fstr_value(&cell_load(&v_label, "label"), 0, ""), "に 0 は渡せません"]))]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("percent_of")))) {
        cell_store(&v_result, py_bin_op("*", &py_bin_op("/", &cell_load(&v_right, "right"), &cell_load(&v_left, "left")), &v_int(100)));
    } else {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("percent_change")))) {
            cell_store(&v_result, py_bin_op("*", &py_bin_op("/", &py_bin_op("-", &cell_load(&v_right, "right"), &cell_load(&v_left, "left")), &py_call_no_kw(&py_builtin("abs"), &[cell_load(&v_left, "left")])), &v_int(100)));
        } else {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("increase_by_percent")))) {
                cell_store(&v_result, py_bin_op("*", &cell_load(&v_left, "left"), &py_bin_op("+", &v_int(1), &py_bin_op("/", &cell_load(&v_right, "right"), &v_int(100)))));
            } else {
                cell_store(&v_result, py_bin_op("*", &cell_load(&v_left, "left"), &py_bin_op("-", &v_int(1), &py_bin_op("/", &cell_load(&v_right, "right"), &v_int(100)))));
            }
        }
    }
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_multiple_of"), v_str("is_coprime")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_left, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("1 つ目")]));
    cell_store(&v_right, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("2 つ目")]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_coprime")))) {
        return v_bool(py_eq(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "gcd", &[cell_load(&v_left, "left"), cell_load(&v_right, "right")]), &v_int(1)));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_right, "right"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": is_multiple_of の 2 つ目に 0 は渡せません"]))]));
    }
    return v_bool(py_eq(&py_bin_op("%", &cell_load(&v_left, "left"), &cell_load(&v_right, "right")), &v_int(0)));
}
cell_store(&v_value, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("値")]));
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("factorial")))) {
    if py_truthy(&v_bool(!py_truthy(&{
    let t36_cmp = v_int(0);
    let mut t37_cmp_result = true;
    let t38_cmp = if t37_cmp_result { cell_load(&v_value, "value") } else { v_none() };
    if t37_cmp_result && !py_compare_op("<=", &t36_cmp, &t38_cmp) { t37_cmp_result = false; }
    let t39_cmp = if t37_cmp_result { v_int(1000) } else { v_none() };
    if t37_cmp_result && !py_compare_op("<=", &t38_cmp, &t39_cmp) { t37_cmp_result = false; }
    v_bool(t37_cmp_result)
}))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": factorial の値は 0 から 1000 までで書いてください"]))]));
    }
    return py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "factorial", &[cell_load(&v_value, "value")]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_prime")))) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_is_prime", &[cell_load(&v_value, "value")]);
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("digit_sum"), v_str("digit_count")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_digits, py_call_no_kw(&py_builtin("str"), &[py_call_no_kw(&py_builtin("abs"), &[cell_load(&v_value, "value")])]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("digit_count")))) {
        return py_call_no_kw(&py_builtin("len"), &[cell_load(&v_digits, "digits")]);
    }
    return py_call_no_kw(&py_builtin("sum"), &[{ let v_digits = v_digits.clone(); {
    let v_digit = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_digits, "digits")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t40_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_digit = v_digit.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t40_pull = t40_pull.clone(); let v_digits = v_digits.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t41_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t41_item) = t41_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_digit, t41_item);
                return Some(py_call_no_kw(&py_builtin("int"), &[cell_load(&v_digit, "digit")]));
            }
        }
        _ => None,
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
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("divisors")))) {
    if py_truthy(&py_or(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0))), { let v_value = v_value.clone(); move || v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("abs"), &[cell_load(&v_value, "value")]), &py_bin_op("**", &v_int(10), &v_int(12)))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": divisors の値は 0 でない1000000000000 以下の整数で書いてください"]))]));
    }
    cell_store(&v_target, py_call_no_kw(&py_builtin("abs"), &[cell_load(&v_value, "value")]));
    cell_store(&v_small, v_list(vec![]));
    cell_store(&v_large, v_list(vec![]));
    cell_store(&v_divisor, v_int(1));
    while py_truthy(&v_bool(py_compare_op("<=", &py_bin_op("*", &cell_load(&v_divisor, "divisor"), &cell_load(&v_divisor, "divisor")), &cell_load(&v_target, "target")))) {
        if py_truthy(&v_bool(py_eq(&py_bin_op("%", &cell_load(&v_target, "target"), &cell_load(&v_divisor, "divisor")), &v_int(0)))) {
            let _ = py_call_method_no_kw(&cell_load(&v_small, "small"), "append", &[cell_load(&v_divisor, "divisor")]);
            if py_truthy(&v_bool(!py_eq(&py_bin_op("*", &cell_load(&v_divisor, "divisor"), &cell_load(&v_divisor, "divisor")), &cell_load(&v_target, "target")))) {
                let _ = py_call_method_no_kw(&cell_load(&v_large, "large"), "append", &[py_bin_op("//", &cell_load(&v_target, "target"), &cell_load(&v_divisor, "divisor"))]);
            }
        }
        cell_store(&v_divisor, py_aug_assign("+", &cell_load(&v_divisor, "divisor"), &v_int(1)));
    }
    return py_bin_op("+", &cell_load(&v_small, "small"), &py_subscript(&cell_load(&v_large, "large"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: v_none(), step: py_unary("-", &v_int(1)) }))));
}
if py_truthy(&v_bool(!py_truthy(&{
    let t43_cmp = v_int(1);
    let mut t44_cmp_result = true;
    let t45_cmp = if t44_cmp_result { cell_load(&v_value, "value") } else { v_none() };
    if t44_cmp_result && !py_compare_op("<=", &t43_cmp, &t45_cmp) { t44_cmp_result = false; }
    let t46_cmp = if t44_cmp_result { py_bin_op("**", &v_int(10), &v_int(12)) } else { v_none() };
    if t44_cmp_result && !py_compare_op("<=", &t45_cmp, &t46_cmp) { t44_cmp_result = false; }
    v_bool(t44_cmp_result)
}))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": prime_factors の値は 1 から1000000000000 までで書いてください"]))]));
}
cell_store(&v_factors, v_list(vec![]));
cell_store(&v_rest, cell_load(&v_value, "value"));
cell_store(&v_divisor, v_int(2));
while py_truthy(&v_bool(py_compare_op("<=", &py_bin_op("*", &cell_load(&v_divisor, "divisor"), &cell_load(&v_divisor, "divisor")), &cell_load(&v_rest, "rest")))) {
    while py_truthy(&v_bool(py_eq(&py_bin_op("%", &cell_load(&v_rest, "rest"), &cell_load(&v_divisor, "divisor")), &v_int(0)))) {
        let _ = py_call_method_no_kw(&cell_load(&v_factors, "factors"), "append", &[cell_load(&v_divisor, "divisor")]);
        cell_store(&v_rest, py_aug_assign("//", &cell_load(&v_rest, "rest"), &cell_load(&v_divisor, "divisor")));
    }
    cell_store(&v_divisor, py_aug_assign("+", &cell_load(&v_divisor, "divisor"), &py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_divisor, "divisor"), &v_int(2)))), move || v_int(1), move || v_int(2))));
}
if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_rest, "rest"), &v_int(1)))) {
    let _ = py_call_method_no_kw(&cell_load(&v_factors, "factors"), "append", &[cell_load(&v_rest, "rest")]);
}
return cell_load(&v_factors, "factors");
})), ("_integer_percent_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t49_bound = py_bind("_integer_percent_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t49_bound[0].clone());
let v_values = cell(t49_bound[1].clone());
let v_line = cell(t49_bound[2].clone());
let v_self = cell(self_value.clone());
let v_base = cell(v_unbound());
let v_candidate = cell(v_unbound());
let v_decimal_value = cell(v_unbound());
let v_denominator = cell(v_unbound());
let v_digit = cell(v_unbound());
let v_digits = cell(v_unbound());
let v_divisor = cell(v_unbound());
let v_left = cell(v_unbound());
let v_numerator = cell(v_unbound());
let v_percent = cell(v_unbound());
let v_result = cell(v_unbound());
let v_right = cell(v_unbound());
let v_root = cell(v_unbound());
let v_symbols = cell(v_unbound());
let v_text = cell(v_unbound());
let v_times = cell(v_unbound());
let v_value = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_abundant_number"), v_str("is_deficient_number"), v_str("aliquot_sum"), v_str("mobius_function"), v_str("liouville_function"), v_str("integer_log2"), v_str("bit_count"), v_str("bit_length"), v_str("trailing_zeros"), v_str("one_bit_ratio"), v_str("percent_point_change"), v_str("percent_to_ratio"), v_str("remaining_percent"), v_str("is_fibonacci_number"), v_str("is_harshad_number"), v_str("is_armstrong_number"), v_str("is_squarefree"), v_str("fibonacci_number"), v_str("catalan_number"), v_str("double_factorial"), v_str("primorial"), v_str("partition_count"), v_str("ratio_to_percent"), v_str("percent_of_percent"), v_str("add_fractions"), v_str("multiply_fractions"), v_str("is_pentagonal_number"), v_str("is_hexagonal_number"), v_str("is_pronic_number"), v_str("pentagonal_number"), v_str("hexagonal_number"), v_str("lucas_number"), v_str("bell_number"), v_str("derangement_count"), v_str("subtract_fractions"), v_str("divide_fractions"), v_str("compare_fractions"), v_str("percent_to_per_mille"), v_str("per_mille_to_percent"), v_str("is_heptagonal_number"), v_str("is_octagonal_number"), v_str("is_sphenic_number"), v_str("heptagonal_number"), v_str("octagonal_number"), v_str("tetrahedral_number"), v_str("lazy_caterer_number"), v_str("cake_number"), v_str("percent_to_basis_points"), v_str("basis_points_to_percent"), v_str("ratio_to_per_mille"), v_str("per_mille_to_ratio"), v_str("per_mille_to_fraction"), v_str("is_nonagonal_number"), v_str("is_decagonal_number"), v_str("is_semiprime_number"), v_str("nonagonal_number"), v_str("decagonal_number"), v_str("square_pyramidal_number"), v_str("jacobsthal_number"), v_str("pell_number"), v_str("ratio_to_basis_points"), v_str("basis_points_to_ratio"), v_str("basis_points_to_fraction"), v_str("fraction_to_per_mille"), v_str("fraction_to_basis_points"), v_str("is_hendecagonal_number"), v_str("is_dodecagonal_number"), v_str("is_practical_number"), v_str("hendecagonal_number"), v_str("dodecagonal_number"), v_str("pentagonal_pyramidal_number"), v_str("jacobsthal_lucas_number"), v_str("pell_lucas_number"), v_str("ratio_to_parts_per_million"), v_str("parts_per_million_to_ratio"), v_str("percent_to_parts_per_million"), v_str("parts_per_million_to_percent"), v_str("fraction_to_parts_per_million"), v_str("is_tridecagonal_number"), v_str("is_tetradecagonal_number"), v_str("is_smith_number"), v_str("tridecagonal_number"), v_str("tetradecagonal_number"), v_str("hexagonal_pyramidal_number"), v_str("tribonacci_number"), v_str("padovan_number"), v_str("ratio_to_parts_per_billion"), v_str("parts_per_billion_to_ratio"), v_str("percent_to_parts_per_billion"), v_str("parts_per_billion_to_percent"), v_str("fraction_to_parts_per_billion"), v_str("is_pentadecagonal_number"), v_str("is_hexadecagonal_number"), v_str("is_happy_number"), v_str("pentadecagonal_number"), v_str("hexadecagonal_number"), v_str("heptagonal_pyramidal_number"), v_str("perrin_number"), v_str("motzkin_number"), v_str("ratio_to_parts_per_trillion"), v_str("parts_per_trillion_to_ratio"), v_str("percent_to_parts_per_trillion"), v_str("parts_per_trillion_to_percent"), v_str("fraction_to_parts_per_trillion")]), &cell_load(&v_name, "name")))) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_integer_percent4_builtin", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]);
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_triangular_number"), v_str("triangular_number"), v_str("combinations"), v_str("permutations"), v_str("totient"), v_str("divisor_count"), v_str("divisor_sum"), v_str("is_perfect_number"), v_str("digital_root"), v_str("reverse_digits"), v_str("is_palindrome_number"), v_str("fraction_to_percent"), v_str("percent_difference")]), &cell_load(&v_name, "name")))) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_integer_percent3_builtin", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("compound_percent")))) {
    cell_store(&v_value, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_number", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    cell_store(&v_percent, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_number", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    cell_store(&v_times, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("回数")]));
    if py_truthy(&v_bool(!py_truthy(&{
    let t50_cmp = v_int(0);
    let mut t51_cmp_result = true;
    let t52_cmp = if t51_cmp_result { cell_load(&v_times, "times") } else { v_none() };
    if t51_cmp_result && !py_compare_op("<=", &t50_cmp, &t52_cmp) { t51_cmp_result = false; }
    let t53_cmp = if t51_cmp_result { v_int(100000) } else { v_none() };
    if t51_cmp_result && !py_compare_op("<=", &t52_cmp, &t53_cmp) { t51_cmp_result = false; }
    v_bool(t51_cmp_result)
}))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": compound_percent の回数は 0 から 100000 までで書いてください"]))]));
    }
    let t55_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_result = v_result.clone(); let v_value = v_value.clone(); let v_percent = v_percent.clone(); let v_times = v_times.clone(); move || {
    cell_store(&v_result, py_bin_op("*", &cell_load(&v_value, "value"), &py_bin_op("**", &py_bin_op("+", &v_int(1), &py_bin_op("/", &cell_load(&v_percent, "percent"), &v_int(100))), &cell_load(&v_times, "times"))));
} }));
    match t55_result {
        Ok(()) => {}
        Err(t56_exc) => {
            let t56_exc = match t56_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t57_matched = false;
            if !t57_matched && py_exc_matches(&t56_exc, &py_builtin("OverflowError")) {
                t57_matched = true;
                py_current_exc_push(t56_exc.clone());
                let t58_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
} }));
                py_current_exc_pop();
                if let Err(payload) = t58_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t57_matched {
                py_raise_value(t56_exc);
            }
        }
    }
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("percent_to_fraction")))) {
    cell_store(&v_percent, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_number", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    cell_store(&v_decimal_value, py_bin_op("/", &py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric.Decimal"), "Decimal"), &[py_call_no_kw(&py_builtin("str"), &[cell_load(&v_percent, "percent")])]), &v_int(100)));
    let t59_unpack = py_unpack(&py_call_method_no_kw(&cell_load(&v_decimal_value, "decimal_value"), "as_integer_ratio", &[]), 2);
    cell_store(&v_numerator, t59_unpack[0].clone());
    cell_store(&v_denominator, t59_unpack[1].clone());
    cell_store(&v_divisor, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "gcd", &[cell_load(&v_numerator, "numerator"), cell_load(&v_denominator, "denominator")]));
    return v_list(vec![py_bin_op("//", &cell_load(&v_numerator, "numerator"), &cell_load(&v_divisor, "divisor")), py_bin_op("//", &cell_load(&v_denominator, "denominator"), &cell_load(&v_divisor, "divisor"))]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("from_base")))) {
    cell_store(&v_text, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_string", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    cell_store(&v_base, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_base", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_from_base_text", &[cell_load(&v_text, "text"), cell_load(&v_base, "base"), cell_load(&v_line, "line")]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("from_digits")))) {
    cell_store(&v_digits, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_list", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    cell_store(&v_base, py_cond(py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_values, "values")]), &v_int(1)))), { let v_self = v_self.clone(); let v_values = v_values.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); move || py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_base", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]) }, move || v_int(10)));
    if py_truthy(&v_bool(!py_truthy(&cell_load(&v_digits, "digits")))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": from_digits のリストは空にできません"]))]));
    }
    if py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_digits, "digits")]), &v_int(10000)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": from_digits の桁は 10000 個までで書いてください"]))]));
    }
    cell_store(&v_result, v_int(0));
    let t60_iter = py_iterate(&cell_load(&v_digits, "digits"));
    loop {
        let Some(t62_item) = py_iter_next(&t60_iter) else { break; };
        cell_store(&v_digit, t62_item);
        cell_store(&v_value, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[cell_load(&v_digit, "digit"), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("桁")]));
        if py_truthy(&v_bool(!py_truthy(&{
    let t63_cmp = v_int(0);
    let mut t64_cmp_result = true;
    let t65_cmp = if t64_cmp_result { cell_load(&v_value, "value") } else { v_none() };
    if t64_cmp_result && !py_compare_op("<=", &t63_cmp, &t65_cmp) { t64_cmp_result = false; }
    let t66_cmp = if t64_cmp_result { cell_load(&v_base, "base") } else { v_none() };
    if t64_cmp_result && !py_compare_op("<", &t65_cmp, &t66_cmp) { t64_cmp_result = false; }
    v_bool(t64_cmp_result)
}))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": from_digits の桁は 0 から ", &py_fstr_value(&py_bin_op("-", &cell_load(&v_base, "base"), &v_int(1)), 0, ""), " までで書いてください"]))]));
        }
        cell_store(&v_result, py_bin_op("+", &py_bin_op("*", &cell_load(&v_result, "result"), &cell_load(&v_base, "base")), &cell_load(&v_value, "value")));
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("to_base"), v_str("digits_of"), v_str("simplify_fraction")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_left, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("1 つ目")]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("simplify_fraction")))) {
        cell_store(&v_right, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("2 つ目")]));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_right, "right"), &v_int(0)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": simplify_fraction の分母に 0 は渡せません"]))]));
        }
        cell_store(&v_divisor, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "gcd", &[cell_load(&v_left, "left"), cell_load(&v_right, "right")]));
        cell_store(&v_numerator, py_bin_op("//", &cell_load(&v_left, "left"), &cell_load(&v_divisor, "divisor")));
        cell_store(&v_denominator, py_bin_op("//", &cell_load(&v_right, "right"), &cell_load(&v_divisor, "divisor")));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_denominator, "denominator"), &v_int(0)))) {
            cell_store(&v_numerator, py_unary("-", &cell_load(&v_numerator, "numerator")));
            cell_store(&v_denominator, py_unary("-", &cell_load(&v_denominator, "denominator")));
        }
        return v_list(vec![cell_load(&v_numerator, "numerator"), cell_load(&v_denominator, "denominator")]);
    }
    cell_store(&v_base, py_cond(py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_values, "values")]), &v_int(1)))), { let v_self = v_self.clone(); let v_values = v_values.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); move || py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_base", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]) }, move || v_int(10)));
    cell_store(&v_digits, py_call_method_no_kw(&cell_load(&v_self, "self"), "_digits_in_base", &[py_call_no_kw(&py_builtin("abs"), &[cell_load(&v_left, "left")]), cell_load(&v_base, "base")]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("digits_of")))) {
        return cell_load(&v_digits, "digits");
    }
    cell_store(&v_symbols, v_str("0123456789abcdefghijklmnopqrstuvwxyz"));
    cell_store(&v_text, py_call_method_no_kw(&v_str(""), "join", &[{ let v_digits = v_digits.clone(); let v_symbols = v_symbols.clone(); {
    let v_digit = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_digits, "digits")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t67_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_digit = v_digit.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t67_pull = t67_pull.clone(); let v_digits = v_digits.clone(); let v_symbols = v_symbols.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t68_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t68_item) = t68_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_digit, t68_item);
                return Some(py_subscript(&cell_load(&v_symbols, "symbols"), &cell_load(&v_digit, "digit")));
            }
        }
        _ => None,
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
    return py_cond(py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_left, "left"), &v_int(0)))), { let v_text = v_text.clone(); move || v_string(py_fstr(&["-", &py_fstr_value(&cell_load(&v_text, "text"), 0, "")])) }, { let v_text = v_text.clone(); move || cell_load(&v_text, "text") });
}
cell_store(&v_value, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("値")]));
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_perfect_square")))) {
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
        return v_bool(false);
    }
    cell_store(&v_root, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "isqrt", &[cell_load(&v_value, "value")]));
    return v_bool(py_eq(&py_bin_op("*", &cell_load(&v_root, "root"), &cell_load(&v_root, "root")), &cell_load(&v_value, "value")));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_perfect_cube")))) {
    cell_store(&v_root, py_call_method_no_kw(&cell_load(&v_self, "self"), "_integer_cbrt", &[py_call_no_kw(&py_builtin("abs"), &[cell_load(&v_value, "value")])]));
    return v_bool(py_eq(&py_bin_op("**", &cell_load(&v_root, "root"), &v_int(3)), &py_call_no_kw(&py_builtin("abs"), &[cell_load(&v_value, "value")])));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("integer_sqrt")))) {
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": integer_sqrt の値は 0 以上で書いてください"]))]));
    }
    return py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "isqrt", &[cell_load(&v_value, "value")]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("prime_count")))) {
    if py_truthy(&v_bool(!py_truthy(&{
    let t69_cmp = v_int(0);
    let mut t70_cmp_result = true;
    let t71_cmp = if t70_cmp_result { cell_load(&v_value, "value") } else { v_none() };
    if t70_cmp_result && !py_compare_op("<=", &t69_cmp, &t71_cmp) { t70_cmp_result = false; }
    let t72_cmp = if t70_cmp_result { v_int(10000000) } else { v_none() };
    if t70_cmp_result && !py_compare_op("<=", &t71_cmp, &t72_cmp) { t70_cmp_result = false; }
    v_bool(t70_cmp_result)
}))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": prime_count の値は 0 から 10000000 までで書いてください"]))]));
    }
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_prime_count", &[cell_load(&v_value, "value")]);
}
if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_value, "value"), &py_bin_op("**", &v_int(10), &v_int(12))))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の値は 1000000000000 以下で書いてください"]))]));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("next_prime")))) {
    cell_store(&v_candidate, py_call_no_kw(&py_builtin("max"), &[py_bin_op("+", &cell_load(&v_value, "value"), &v_int(1)), v_int(2)]));
    while py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_is_prime", &[cell_load(&v_candidate, "candidate")])))) {
        cell_store(&v_candidate, py_aug_assign("+", &cell_load(&v_candidate, "candidate"), &v_int(1)));
    }
    return cell_load(&v_candidate, "candidate");
}
cell_store(&v_candidate, py_bin_op("-", &cell_load(&v_value, "value"), &v_int(1)));
while py_truthy(&py_and(&v_bool(py_compare_op(">=", &cell_load(&v_candidate, "candidate"), &v_int(2))), { let v_self = v_self.clone(); let v_candidate = v_candidate.clone(); move || v_bool(!py_truthy(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_is_prime", &[cell_load(&v_candidate, "candidate")]))) })) {
    cell_store(&v_candidate, py_aug_assign("-", &cell_load(&v_candidate, "candidate"), &v_int(1)));
}
return py_cond(py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_candidate, "candidate"), &v_int(2)))), { let v_candidate = v_candidate.clone(); move || cell_load(&v_candidate, "candidate") }, v_none);
})), ("_integer_percent3_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t75_bound = py_bind("_integer_percent3_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t75_bound[0].clone());
let v_values = cell(t75_bound[1].clone());
let v_line = cell(t75_bound[2].clone());
let v_self = cell(self_value.clone());
let v_average = cell(v_unbound());
let v_chosen = cell(v_unbound());
let v_count = cell(v_unbound());
let v_digits = cell(v_unbound());
let v_divisor = cell(v_unbound());
let v_left = cell(v_unbound());
let v_rest = cell(v_unbound());
let v_result = cell(v_unbound());
let v_reversed_text = cell(v_unbound());
let v_right = cell(v_unbound());
let v_root = cell(v_unbound());
let v_target = cell(v_unbound());
let v_text = cell(v_unbound());
let v_total = cell(v_unbound());
let v_value = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("fraction_to_percent"), v_str("percent_difference")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_left, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_number", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    cell_store(&v_right, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_number", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("fraction_to_percent")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_right, "right"), &v_int(0)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": fraction_to_percent の分母に 0 は渡せません"]))]));
        }
        cell_store(&v_result, py_bin_op("*", &py_bin_op("/", &cell_load(&v_left, "left"), &cell_load(&v_right, "right")), &v_int(100)));
    } else {
        cell_store(&v_average, py_bin_op("/", &py_bin_op("+", &py_call_no_kw(&py_builtin("abs"), &[cell_load(&v_left, "left")]), &py_call_no_kw(&py_builtin("abs"), &[cell_load(&v_right, "right")])), &v_int(2)));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_average, "average"), &v_int(0)))) {
            return v_float(0.0);
        }
        cell_store(&v_result, py_bin_op("*", &py_bin_op("/", &py_call_no_kw(&py_builtin("abs"), &[py_bin_op("-", &cell_load(&v_left, "left"), &cell_load(&v_right, "right"))]), &cell_load(&v_average, "average")), &v_int(100)));
    }
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
    }
    return cell_load(&v_result, "result");
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("combinations"), v_str("permutations")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_total, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("全体")]));
    cell_store(&v_chosen, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("選ぶ個数")]));
    if py_truthy(&v_bool(!py_truthy(&{
    let t76_cmp = v_int(0);
    let mut t77_cmp_result = true;
    let t78_cmp = if t77_cmp_result { cell_load(&v_chosen, "chosen") } else { v_none() };
    if t77_cmp_result && !py_compare_op("<=", &t76_cmp, &t78_cmp) { t77_cmp_result = false; }
    let t79_cmp = if t77_cmp_result { cell_load(&v_total, "total") } else { v_none() };
    if t77_cmp_result && !py_compare_op("<=", &t78_cmp, &t79_cmp) { t77_cmp_result = false; }
    let t80_cmp = if t77_cmp_result { v_int(1000) } else { v_none() };
    if t77_cmp_result && !py_compare_op("<=", &t79_cmp, &t80_cmp) { t77_cmp_result = false; }
    v_bool(t77_cmp_result)
}))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " は全体を 0 から 1000 まで、選ぶ個数を 0 から全体までで書いてください"]))]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("combinations")))) {
        return py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "comb", &[cell_load(&v_total, "total"), cell_load(&v_chosen, "chosen")]);
    }
    return py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "perm", &[cell_load(&v_total, "total"), cell_load(&v_chosen, "chosen")]);
}
cell_store(&v_value, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("値")]));
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_triangular_number")))) {
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
        return v_bool(false);
    }
    cell_store(&v_root, py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "isqrt", &[py_bin_op("+", &py_bin_op("*", &v_int(8), &cell_load(&v_value, "value")), &v_int(1))]));
    return v_bool(py_eq(&py_bin_op("*", &cell_load(&v_root, "root"), &cell_load(&v_root, "root")), &py_bin_op("+", &py_bin_op("*", &v_int(8), &cell_load(&v_value, "value")), &v_int(1))));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("triangular_number")))) {
    if py_truthy(&v_bool(!py_truthy(&{
    let t81_cmp = v_int(0);
    let mut t82_cmp_result = true;
    let t83_cmp = if t82_cmp_result { cell_load(&v_value, "value") } else { v_none() };
    if t82_cmp_result && !py_compare_op("<=", &t81_cmp, &t83_cmp) { t82_cmp_result = false; }
    let t84_cmp = if t82_cmp_result { v_int(1000000) } else { v_none() };
    if t82_cmp_result && !py_compare_op("<=", &t83_cmp, &t84_cmp) { t82_cmp_result = false; }
    v_bool(t82_cmp_result)
}))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": triangular_number の値は 0 から 1000000 までで書いてください"]))]));
    }
    return py_bin_op("//", &py_bin_op("*", &cell_load(&v_value, "value"), &py_bin_op("+", &cell_load(&v_value, "value"), &v_int(1))), &v_int(2));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("digital_root")))) {
    cell_store(&v_digits, py_call_no_kw(&py_builtin("str"), &[py_call_no_kw(&py_builtin("abs"), &[cell_load(&v_value, "value")])]));
    while py_truthy(&v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("len"), &[cell_load(&v_digits, "digits")]), &v_int(1)))) {
        cell_store(&v_digits, py_call_no_kw(&py_builtin("str"), &[py_call_no_kw(&py_builtin("sum"), &[{ let v_digits = v_digits.clone(); {
    let v_digit = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_digits, "digits")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t86_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_digit = v_digit.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t86_pull = t86_pull.clone(); let v_digits = v_digits.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t87_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t87_item) = t87_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_digit, t87_item);
                return Some(py_call_no_kw(&py_builtin("int"), &[cell_load(&v_digit, "digit")]));
            }
        }
        _ => None,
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
    }
    return py_call_no_kw(&py_builtin("int"), &[cell_load(&v_digits, "digits")]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("reverse_digits")))) {
    cell_store(&v_reversed_text, py_subscript(&py_call_no_kw(&py_builtin("str"), &[py_call_no_kw(&py_builtin("abs"), &[cell_load(&v_value, "value")])]), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: v_none(), step: py_unary("-", &v_int(1)) }))));
    cell_store(&v_result, py_call_no_kw(&py_builtin("int"), &[cell_load(&v_reversed_text, "reversed_text")]));
    return py_cond(py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))), { let v_result = v_result.clone(); move || py_unary("-", &cell_load(&v_result, "result")) }, { let v_result = v_result.clone(); move || cell_load(&v_result, "result") });
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_palindrome_number")))) {
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
        return v_bool(false);
    }
    cell_store(&v_text, py_call_no_kw(&py_builtin("str"), &[cell_load(&v_value, "value")]));
    return v_bool(py_eq(&cell_load(&v_text, "text"), &py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: v_none(), step: py_unary("-", &v_int(1)) })))));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_perfect_number")))) {
    if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_value, "value"), &v_int(0)))) {
        return v_bool(false);
    }
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_value, "value"), &py_bin_op("**", &v_int(10), &v_int(12))))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": is_perfect_number の値は 1000000000000 以下で書いてください"]))]));
    }
    return v_bool(py_eq(&py_call_method_no_kw(&cell_load(&v_self, "self"), "_divisor_sum", &[cell_load(&v_value, "value")]), &py_bin_op("*", &v_int(2), &cell_load(&v_value, "value"))));
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("divisor_count"), v_str("divisor_sum")]), &cell_load(&v_name, "name")))) {
    if py_truthy(&py_or(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0))), { let v_value = v_value.clone(); move || v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("abs"), &[cell_load(&v_value, "value")]), &py_bin_op("**", &v_int(10), &v_int(12)))) })) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の値は 0 でない 1000000000000 以下の整数で書いてください"]))]));
    }
    cell_store(&v_target, py_call_no_kw(&py_builtin("abs"), &[cell_load(&v_value, "value")]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("divisor_sum")))) {
        return py_call_method_no_kw(&cell_load(&v_self, "self"), "_divisor_sum", &[cell_load(&v_target, "target")]);
    }
    cell_store(&v_count, v_int(0));
    cell_store(&v_divisor, v_int(1));
    while py_truthy(&v_bool(py_compare_op("<=", &py_bin_op("*", &cell_load(&v_divisor, "divisor"), &cell_load(&v_divisor, "divisor")), &cell_load(&v_target, "target")))) {
        if py_truthy(&v_bool(py_eq(&py_bin_op("%", &cell_load(&v_target, "target"), &cell_load(&v_divisor, "divisor")), &v_int(0)))) {
            cell_store(&v_count, py_aug_assign("+", &cell_load(&v_count, "count"), &py_cond(py_truthy(&v_bool(py_eq(&py_bin_op("*", &cell_load(&v_divisor, "divisor"), &cell_load(&v_divisor, "divisor")), &cell_load(&v_target, "target")))), move || v_int(1), move || v_int(2))));
        }
        cell_store(&v_divisor, py_aug_assign("+", &cell_load(&v_divisor, "divisor"), &v_int(1)));
    }
    return cell_load(&v_count, "count");
}
if py_truthy(&v_bool(!py_truthy(&{
    let t89_cmp = v_int(1);
    let mut t90_cmp_result = true;
    let t91_cmp = if t90_cmp_result { cell_load(&v_value, "value") } else { v_none() };
    if t90_cmp_result && !py_compare_op("<=", &t89_cmp, &t91_cmp) { t90_cmp_result = false; }
    let t92_cmp = if t90_cmp_result { py_bin_op("**", &v_int(10), &v_int(12)) } else { v_none() };
    if t90_cmp_result && !py_compare_op("<=", &t91_cmp, &t92_cmp) { t90_cmp_result = false; }
    v_bool(t90_cmp_result)
}))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": totient の値は 1 から 1000000000000 までで書いてください"]))]));
}
cell_store(&v_result, cell_load(&v_value, "value"));
cell_store(&v_rest, cell_load(&v_value, "value"));
cell_store(&v_divisor, v_int(2));
while py_truthy(&v_bool(py_compare_op("<=", &py_bin_op("*", &cell_load(&v_divisor, "divisor"), &cell_load(&v_divisor, "divisor")), &cell_load(&v_rest, "rest")))) {
    if py_truthy(&v_bool(py_eq(&py_bin_op("%", &cell_load(&v_rest, "rest"), &cell_load(&v_divisor, "divisor")), &v_int(0)))) {
        while py_truthy(&v_bool(py_eq(&py_bin_op("%", &cell_load(&v_rest, "rest"), &cell_load(&v_divisor, "divisor")), &v_int(0)))) {
            cell_store(&v_rest, py_aug_assign("//", &cell_load(&v_rest, "rest"), &cell_load(&v_divisor, "divisor")));
        }
        cell_store(&v_result, py_aug_assign("-", &cell_load(&v_result, "result"), &py_bin_op("//", &cell_load(&v_result, "result"), &cell_load(&v_divisor, "divisor"))));
    }
    cell_store(&v_divisor, py_aug_assign("+", &cell_load(&v_divisor, "divisor"), &py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_divisor, "divisor"), &v_int(2)))), move || v_int(1), move || v_int(2))));
}
if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_rest, "rest"), &v_int(1)))) {
    cell_store(&v_result, py_aug_assign("-", &cell_load(&v_result, "result"), &py_bin_op("//", &cell_load(&v_result, "result"), &cell_load(&v_rest, "rest"))));
}
return cell_load(&v_result, "result");
})), ("_integer_percent4_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t95_bound = py_bind("_integer_percent4_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t95_bound[0].clone());
let v_values = cell(t95_bound[1].clone());
let v_line = cell(t95_bound[2].clone());
let v_self = cell(self_value.clone());
let v_distinct = cell(v_unbound());
let v_divisor = cell(v_unbound());
let v_left = cell(v_unbound());
let v_percent = cell(v_unbound());
let v_proper = cell(v_unbound());
let v_rest = cell(v_unbound());
let v_result = cell(v_unbound());
let v_right = cell(v_unbound());
let v_target = cell(v_unbound());
let v_total = cell(v_unbound());
let v_value = cell(v_unbound());
let _py_depth = PyDepthGuard::enter();
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_fibonacci_number"), v_str("is_harshad_number"), v_str("is_armstrong_number"), v_str("is_squarefree"), v_str("fibonacci_number"), v_str("catalan_number"), v_str("double_factorial"), v_str("primorial"), v_str("partition_count"), v_str("ratio_to_percent"), v_str("percent_of_percent"), v_str("add_fractions"), v_str("multiply_fractions")]), &cell_load(&v_name, "name")))) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_integer_percent5_builtin", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]);
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_pentagonal_number"), v_str("is_hexagonal_number"), v_str("is_pronic_number"), v_str("pentagonal_number"), v_str("hexagonal_number"), v_str("lucas_number"), v_str("bell_number"), v_str("derangement_count"), v_str("subtract_fractions"), v_str("divide_fractions"), v_str("compare_fractions"), v_str("percent_to_per_mille"), v_str("per_mille_to_percent"), v_str("is_heptagonal_number"), v_str("is_octagonal_number"), v_str("is_sphenic_number"), v_str("heptagonal_number"), v_str("octagonal_number"), v_str("tetrahedral_number"), v_str("lazy_caterer_number"), v_str("cake_number"), v_str("percent_to_basis_points"), v_str("basis_points_to_percent"), v_str("ratio_to_per_mille"), v_str("per_mille_to_ratio"), v_str("per_mille_to_fraction"), v_str("is_nonagonal_number"), v_str("is_decagonal_number"), v_str("is_semiprime_number"), v_str("nonagonal_number"), v_str("decagonal_number"), v_str("square_pyramidal_number"), v_str("jacobsthal_number"), v_str("pell_number"), v_str("ratio_to_basis_points"), v_str("basis_points_to_ratio"), v_str("basis_points_to_fraction"), v_str("fraction_to_per_mille"), v_str("fraction_to_basis_points"), v_str("is_hendecagonal_number"), v_str("is_dodecagonal_number"), v_str("is_practical_number"), v_str("hendecagonal_number"), v_str("dodecagonal_number"), v_str("pentagonal_pyramidal_number"), v_str("jacobsthal_lucas_number"), v_str("pell_lucas_number"), v_str("ratio_to_parts_per_million"), v_str("parts_per_million_to_ratio"), v_str("percent_to_parts_per_million"), v_str("parts_per_million_to_percent"), v_str("fraction_to_parts_per_million"), v_str("is_tridecagonal_number"), v_str("is_tetradecagonal_number"), v_str("is_smith_number"), v_str("tridecagonal_number"), v_str("tetradecagonal_number"), v_str("hexagonal_pyramidal_number"), v_str("tribonacci_number"), v_str("padovan_number"), v_str("ratio_to_parts_per_billion"), v_str("parts_per_billion_to_ratio"), v_str("percent_to_parts_per_billion"), v_str("parts_per_billion_to_percent"), v_str("fraction_to_parts_per_billion"), v_str("is_pentadecagonal_number"), v_str("is_hexadecagonal_number"), v_str("is_happy_number"), v_str("pentadecagonal_number"), v_str("hexadecagonal_number"), v_str("heptagonal_pyramidal_number"), v_str("perrin_number"), v_str("motzkin_number"), v_str("ratio_to_parts_per_trillion"), v_str("parts_per_trillion_to_ratio"), v_str("percent_to_parts_per_trillion"), v_str("parts_per_trillion_to_percent"), v_str("fraction_to_parts_per_trillion")]), &cell_load(&v_name, "name")))) {
    return py_call_method_no_kw(&cell_load(&v_self, "self"), "_integer_percent6_builtin", &[cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")]);
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("percent_to_ratio")))) {
    cell_store(&v_percent, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_number", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    return py_bin_op("/", &cell_load(&v_percent, "percent"), &v_int(100));
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("percent_point_change"), v_str("remaining_percent")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_left, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_number", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    cell_store(&v_right, py_call_method_no_kw(&cell_load(&v_self, "self"), "_finite_number", &[py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("percent_point_change")))) {
        cell_store(&v_result, py_bin_op("-", &cell_load(&v_right, "right"), &cell_load(&v_left, "left")));
    } else {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_right, "right"), &v_int(0)))) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": remaining_percent の全体に 0 は渡せません"]))]));
        }
        cell_store(&v_result, py_bin_op("*", &py_bin_op("/", &py_bin_op("-", &cell_load(&v_right, "right"), &cell_load(&v_left, "left")), &cell_load(&v_right, "right")), &v_int(100)));
    }
    if py_truthy(&v_bool(!py_truthy(&py_call_method_no_kw(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "isfinite", &[cell_load(&v_result, "result")])))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))]));
    }
    return cell_load(&v_result, "result");
}
cell_store(&v_value, py_call_method_no_kw(&cell_load(&v_self, "self"), "_require_integer", &[py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("値")]));
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("integer_log2")))) {
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(1)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": integer_log2 の値は 1 以上で書いてください"]))]));
    }
    return py_bin_op("-", &py_call_method_no_kw(&cell_load(&v_value, "value"), "bit_length", &[]), &v_int(1));
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("bit_count"), v_str("bit_length"), v_str("one_bit_ratio")]), &cell_load(&v_name, "name")))) {
    cell_store(&v_target, py_call_no_kw(&py_builtin("abs"), &[cell_load(&v_value, "value")]));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("bit_count")))) {
        return py_call_method_no_kw(&cell_load(&v_target, "target"), "bit_count", &[]);
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("bit_length")))) {
        return py_call_method_no_kw(&cell_load(&v_target, "target"), "bit_length", &[]);
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_target, "target"), &v_int(0)))) {
        return v_float(0.0);
    }
    return py_bin_op("/", &py_call_method_no_kw(&cell_load(&v_target, "target"), "bit_count", &[]), &py_call_method_no_kw(&cell_load(&v_target, "target"), "bit_length", &[]));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("trailing_zeros")))) {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0)))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": trailing_zeros に 0 は渡せません"]))]));
    }
    cell_store(&v_target, py_call_no_kw(&py_builtin("abs"), &[cell_load(&v_value, "value")]));
    return py_bin_op("-", &py_call_method_no_kw(&py_bin_op("&", &cell_load(&v_target, "target"), &py_unary("-", &cell_load(&v_target, "target"))), "bit_length", &[]), &v_int(1));
}
if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_abundant_number"), v_str("is_deficient_number"), v_str("aliquot_sum")]), &cell_load(&v_name, "name")))) {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("aliquot_sum")))) {
        if py_truthy(&py_or(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0))), { let v_value = v_value.clone(); move || v_bool(py_compare_op(">", &py_call_no_kw(&py_builtin("abs"), &[cell_load(&v_value, "value")]), &py_bin_op("**", &v_int(10), &v_int(12)))) })) {
            py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": aliquot_sum の値は 0 でない 1000000000000 以下の整数で書いてください"]))]));
        }
        cell_store(&v_target, py_call_no_kw(&py_builtin("abs"), &[cell_load(&v_value, "value")]));
        return py_bin_op("-", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_divisor_sum", &[cell_load(&v_target, "target")]), &cell_load(&v_target, "target"));
    }
    if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_value, "value"), &v_int(0)))) {
        return v_bool(false);
    }
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_value, "value"), &py_bin_op("**", &v_int(10), &v_int(12))))) {
        py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の値は 1000000000000 以下で書いてください"]))]));
    }
    cell_store(&v_proper, py_bin_op("-", &py_call_method_no_kw(&cell_load(&v_self, "self"), "_divisor_sum", &[cell_load(&v_value, "value")]), &cell_load(&v_value, "value")));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_abundant_number")))) {
        return v_bool(py_compare_op(">", &cell_load(&v_proper, "proper"), &cell_load(&v_value, "value")));
    }
    return v_bool(py_compare_op("<", &cell_load(&v_proper, "proper"), &cell_load(&v_value, "value")));
}
if py_truthy(&v_bool(!py_truthy(&{
    let t96_cmp = v_int(1);
    let mut t97_cmp_result = true;
    let t98_cmp = if t97_cmp_result { cell_load(&v_value, "value") } else { v_none() };
    if t97_cmp_result && !py_compare_op("<=", &t96_cmp, &t98_cmp) { t97_cmp_result = false; }
    let t99_cmp = if t97_cmp_result { py_bin_op("**", &v_int(10), &v_int(12)) } else { v_none() };
    if t97_cmp_result && !py_compare_op("<=", &t98_cmp, &t99_cmp) { t97_cmp_result = false; }
    v_bool(t97_cmp_result)
}))) {
    py_raise_obj(&py_call_no_kw(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &[v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の値は 1 から 1000000000000 までで書いてください"]))]));
}
cell_store(&v_rest, cell_load(&v_value, "value"));
cell_store(&v_divisor, v_int(2));
cell_store(&v_distinct, v_int(0));
cell_store(&v_total, v_int(0));
while py_truthy(&v_bool(py_compare_op("<=", &py_bin_op("*", &cell_load(&v_divisor, "divisor"), &cell_load(&v_divisor, "divisor")), &cell_load(&v_rest, "rest")))) {
    if py_truthy(&v_bool(py_eq(&py_bin_op("%", &cell_load(&v_rest, "rest"), &cell_load(&v_divisor, "divisor")), &v_int(0)))) {
        cell_store(&v_distinct, py_aug_assign("+", &cell_load(&v_distinct, "distinct"), &v_int(1)));
        while py_truthy(&v_bool(py_eq(&py_bin_op("%", &cell_load(&v_rest, "rest"), &cell_load(&v_divisor, "divisor")), &v_int(0)))) {
            cell_store(&v_rest, py_aug_assign("//", &cell_load(&v_rest, "rest"), &cell_load(&v_divisor, "divisor")));
            cell_store(&v_total, py_aug_assign("+", &cell_load(&v_total, "total"), &v_int(1)));
            if py_truthy(&py_and(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("mobius_function"))), { let v_total = v_total.clone(); let v_distinct = v_distinct.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_total, "total"), &cell_load(&v_distinct, "distinct"))) })) {
                return v_int(0);
            }
        }
    }
    cell_store(&v_divisor, py_aug_assign("+", &cell_load(&v_divisor, "divisor"), &py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_divisor, "divisor"), &v_int(2)))), move || v_int(1), move || v_int(2))));
}
if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_rest, "rest"), &v_int(1)))) {
    cell_store(&v_distinct, py_aug_assign("+", &cell_load(&v_distinct, "distinct"), &v_int(1)));
    cell_store(&v_total, py_aug_assign("+", &cell_load(&v_total, "total"), &v_int(1)));
}
if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("mobius_function")))) {
    return py_cond(py_truthy(&py_bin_op("%", &cell_load(&v_distinct, "distinct"), &v_int(2))), move || py_unary("-", &v_int(1)), move || v_int(1));
}
return py_cond(py_truthy(&py_bin_op("%", &cell_load(&v_total, "total"), &v_int(2))), move || py_unary("-", &v_int(1)), move || v_int(1));
}))], t1_class_vars.clone());
    g_set("_evaluator_numeric._NumericMixin", t102_class);
}
