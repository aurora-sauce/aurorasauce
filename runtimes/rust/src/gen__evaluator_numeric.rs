// 📌 生成コード: src/asl/_evaluator_numeric.py から gen.py で変換（手編集しない）
#![allow(unused_variables, unused_mut, dead_code)]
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
    let t114_class = py_make_class("_NumericMixin", vec![], vec![("_to_number", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t2_bound = py_bind("_to_number", &["value", "line"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t2_bound[0].clone());
let v_line = cell(t2_bound[1].clone());
let v_result = cell(v_unbound());
let v_text = cell(v_unbound());
py_run_func({ let v_line = v_line.clone(); let v_result = v_result.clone(); let v_text = v_text.clone(); let v_value = v_value.clone(); move || {
    if py_truthy(&py_call(&py_load_global(&g_get("_evaluator_numeric._is_number"), "_is_number"), &vec![cell_load(&v_value, "value")], &Vec::new())) {
        signal_return(cell_load(&v_value, "value"));
    }
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("str")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": number に渡せるのは文字列か数値だけです"]))], &Vec::new()));
    }
    cell_store(&v_text, py_call(&py_attr(&cell_load(&v_value, "value"), "strip"), &Vec::new(), &Vec::new()));
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric._NUMBER_TEXT"), "_NUMBER_TEXT"), "fullmatch"), &vec![cell_load(&v_text, "text")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": '", &py_fstr_value(&cell_load(&v_value, "value"), 0, ""), "' を数値に変換できません"]))], &Vec::new()));
    }
    let t4_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_result = v_result.clone(); let v_text = v_text.clone(); move || {
    cell_store(&v_result, py_cond(py_truthy(&v_bool(py_contains(&cell_load(&v_text, "text"), &v_str(".")))), { let v_text = v_text.clone(); move || py_call(&py_builtin("float"), &vec![cell_load(&v_text, "text")], &Vec::new()) }, { let v_text = v_text.clone(); move || py_call(&py_builtin("int"), &vec![cell_load(&v_text, "text")], &Vec::new()) }));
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
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 数値が大きすぎます"]))], &Vec::new()));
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
    if py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_result, "result"), py_builtin("float")], &Vec::new()), { let v_result = v_result.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new()))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 数値が大きすぎます"]))], &Vec::new()));
    }
    signal_return(cell_load(&v_result, "result"));
} })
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
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_integer_percent14_builtin"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_nonadecagonal_number"), v_str("is_icosagonal_number"), v_str("is_powerful_number"), v_str("nonadecagonal_number"), v_str("icosagonal_number"), v_str("nonagonal_pyramidal_number"), v_str("hofstadter_q_number"), v_str("integer_partition_number"), v_str("ratio_to_parts_per_quintillion"), v_str("parts_per_quintillion_to_ratio"), v_str("percent_to_parts_per_quintillion"), v_str("parts_per_quintillion_to_percent"), v_str("fraction_to_parts_per_quintillion")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_integer_percent13_builtin"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_heptadecagonal_number"), v_str("is_octadecagonal_number"), v_str("is_composite_number"), v_str("heptadecagonal_number"), v_str("octadecagonal_number"), v_str("octagonal_pyramidal_number"), v_str("narayana_number"), v_str("recaman_number"), v_str("ratio_to_parts_per_quadrillion"), v_str("parts_per_quadrillion_to_ratio"), v_str("percent_to_parts_per_quadrillion"), v_str("parts_per_quadrillion_to_percent"), v_str("fraction_to_parts_per_quadrillion")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_integer_percent12_builtin"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("divide_trunc"), v_str("sign"), v_str("clamp"), v_str("between"), v_str("lerp"), v_str("inverse_lerp"), v_str("map_range"), v_str("gcd"), v_str("lcm"), v_str("is_even"), v_str("is_odd"), v_str("round_to")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_number_expansion_builtin"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_perfect_square"), v_str("is_perfect_cube"), v_str("integer_sqrt"), v_str("next_prime"), v_str("prev_prime"), v_str("prime_count"), v_str("to_base"), v_str("from_base"), v_str("digits_of"), v_str("from_digits"), v_str("simplify_fraction"), v_str("percent_to_fraction"), v_str("compound_percent"), v_str("is_triangular_number"), v_str("triangular_number"), v_str("combinations"), v_str("permutations"), v_str("totient"), v_str("divisor_count"), v_str("divisor_sum"), v_str("is_perfect_number"), v_str("digital_root"), v_str("reverse_digits"), v_str("is_palindrome_number"), v_str("fraction_to_percent"), v_str("percent_difference"), v_str("is_abundant_number"), v_str("is_deficient_number"), v_str("aliquot_sum"), v_str("mobius_function"), v_str("liouville_function"), v_str("integer_log2"), v_str("bit_count"), v_str("bit_length"), v_str("trailing_zeros"), v_str("one_bit_ratio"), v_str("percent_point_change"), v_str("percent_to_ratio"), v_str("remaining_percent"), v_str("is_fibonacci_number"), v_str("is_harshad_number"), v_str("is_armstrong_number"), v_str("is_squarefree"), v_str("fibonacci_number"), v_str("catalan_number"), v_str("double_factorial"), v_str("primorial"), v_str("partition_count"), v_str("ratio_to_percent"), v_str("percent_of_percent"), v_str("add_fractions"), v_str("multiply_fractions"), v_str("is_pentagonal_number"), v_str("is_hexagonal_number"), v_str("is_pronic_number"), v_str("pentagonal_number"), v_str("hexagonal_number"), v_str("lucas_number"), v_str("bell_number"), v_str("derangement_count"), v_str("subtract_fractions"), v_str("divide_fractions"), v_str("compare_fractions"), v_str("percent_to_per_mille"), v_str("per_mille_to_percent"), v_str("is_heptagonal_number"), v_str("is_octagonal_number"), v_str("is_sphenic_number"), v_str("heptagonal_number"), v_str("octagonal_number"), v_str("tetrahedral_number"), v_str("lazy_caterer_number"), v_str("cake_number"), v_str("percent_to_basis_points"), v_str("basis_points_to_percent"), v_str("ratio_to_per_mille"), v_str("per_mille_to_ratio"), v_str("per_mille_to_fraction"), v_str("is_nonagonal_number"), v_str("is_decagonal_number"), v_str("is_semiprime_number"), v_str("nonagonal_number"), v_str("decagonal_number"), v_str("square_pyramidal_number"), v_str("jacobsthal_number"), v_str("pell_number"), v_str("ratio_to_basis_points"), v_str("basis_points_to_ratio"), v_str("basis_points_to_fraction"), v_str("fraction_to_per_mille"), v_str("fraction_to_basis_points"), v_str("is_hendecagonal_number"), v_str("is_dodecagonal_number"), v_str("is_practical_number"), v_str("hendecagonal_number"), v_str("dodecagonal_number"), v_str("pentagonal_pyramidal_number"), v_str("jacobsthal_lucas_number"), v_str("pell_lucas_number"), v_str("ratio_to_parts_per_million"), v_str("parts_per_million_to_ratio"), v_str("percent_to_parts_per_million"), v_str("parts_per_million_to_percent"), v_str("fraction_to_parts_per_million"), v_str("is_tridecagonal_number"), v_str("is_tetradecagonal_number"), v_str("is_smith_number"), v_str("tridecagonal_number"), v_str("tetradecagonal_number"), v_str("hexagonal_pyramidal_number"), v_str("tribonacci_number"), v_str("padovan_number"), v_str("ratio_to_parts_per_billion"), v_str("parts_per_billion_to_ratio"), v_str("percent_to_parts_per_billion"), v_str("parts_per_billion_to_percent"), v_str("fraction_to_parts_per_billion"), v_str("is_pentadecagonal_number"), v_str("is_hexadecagonal_number"), v_str("is_happy_number"), v_str("pentadecagonal_number"), v_str("hexadecagonal_number"), v_str("heptagonal_pyramidal_number"), v_str("perrin_number"), v_str("motzkin_number"), v_str("ratio_to_parts_per_trillion"), v_str("parts_per_trillion_to_ratio"), v_str("percent_to_parts_per_trillion"), v_str("parts_per_trillion_to_percent"), v_str("fraction_to_parts_per_trillion")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_integer_percent_builtin"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("factorial"), v_str("is_prime"), v_str("divisors"), v_str("prime_factors"), v_str("digit_sum"), v_str("digit_count"), v_str("is_multiple_of"), v_str("is_coprime"), v_str("percent_of"), v_str("percent_change"), v_str("increase_by_percent"), v_str("decrease_by_percent"), v_str("is_perfect_square"), v_str("is_perfect_cube"), v_str("integer_sqrt"), v_str("next_prime"), v_str("prev_prime"), v_str("prime_count"), v_str("to_base"), v_str("from_base"), v_str("digits_of"), v_str("from_digits"), v_str("simplify_fraction"), v_str("percent_to_fraction"), v_str("compound_percent"), v_str("is_triangular_number"), v_str("triangular_number"), v_str("combinations"), v_str("permutations"), v_str("totient"), v_str("divisor_count"), v_str("divisor_sum"), v_str("is_perfect_number"), v_str("digital_root"), v_str("reverse_digits"), v_str("is_palindrome_number"), v_str("fraction_to_percent"), v_str("percent_difference")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_number_expansion3_builtin"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("min"), v_str("max")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_left, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_number"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_right, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_number"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("min")))) {
            signal_return(py_cond(py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_left, "left"), &cell_load(&v_right, "right")))), { let v_left = v_left.clone(); move || cell_load(&v_left, "left") }, { let v_right = v_right.clone(); move || cell_load(&v_right, "right") }));
        }
        signal_return(py_cond(py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_left, "left"), &cell_load(&v_right, "right")))), { let v_left = v_left.clone(); move || cell_load(&v_left, "left") }, { let v_right = v_right.clone(); move || cell_load(&v_right, "right") }));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("power")))) {
        cell_store(&v_base, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_number"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_exponent, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_number"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_power"), &vec![cell_load(&v_base, "base"), cell_load(&v_exponent, "exponent"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("pi"), v_str("e"), v_str("tau")]), &cell_load(&v_name, "name")))) {
        signal_return(py_subscript(&py_dict_literal(vec![(Some(v_str("pi")), py_attr(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "pi")), (Some(v_str("e")), py_attr(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "e")), (Some(v_str("tau")), py_attr(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "tau"))]), &cell_load(&v_name, "name")));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("sin"), v_str("cos"), v_str("tan"), v_str("asin"), v_str("acos"), v_str("atan"), v_str("atan2"), v_str("hypot"), v_str("degrees"), v_str("radians"), v_str("exp"), v_str("log"), v_str("log10"), v_str("log2")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_math_builtin"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    cell_store(&v_value, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_number"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("abs")))) {
        signal_return(py_call(&py_builtin("abs"), &vec![cell_load(&v_value, "value")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("sqrt")))) {
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": sqrt に負の数は渡せません"]))], &Vec::new()));
        }
        let t10_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_value = v_value.clone(); move || {
    signal_return(py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "sqrt"), &vec![cell_load(&v_value, "value")], &Vec::new()));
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
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 数値が大きすぎます"]))], &Vec::new()));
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
    if py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("int")], &Vec::new())) {
        signal_return(cell_load(&v_value, "value"));
    }
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "isfinite"), &vec![cell_load(&v_value, "value")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 数値が大きすぎます"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("floor")))) {
        signal_return(py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "floor"), &vec![cell_load(&v_value, "value")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("ceil")))) {
        signal_return(py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "ceil"), &vec![cell_load(&v_value, "value")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("trunc")))) {
        signal_return(py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "trunc"), &vec![cell_load(&v_value, "value")], &Vec::new()));
    }
    signal_return(py_cond(py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_value, "value"), &v_int(0)))), { let v_value = v_value.clone(); move || py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "floor"), &vec![py_bin_op("+", &cell_load(&v_value, "value"), &v_float(0.5))], &Vec::new()) }, { let v_value = v_value.clone(); move || py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "ceil"), &vec![py_bin_op("-", &cell_load(&v_value, "value"), &v_float(0.5))], &Vec::new()) }));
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
py_run_func({ let v_context = v_context.clone(); let v_decimal_value = v_decimal_value.clone(); let v_digits = v_digits.clone(); let v_divisor = v_divisor.clone(); let v_end = v_end.clone(); let v_in_lower = v_in_lower.clone(); let v_in_upper = v_in_upper.clone(); let v_left = v_left.clone(); let v_line = v_line.clone(); let v_lower = v_lower.clone(); let v_name = v_name.clone(); let v_out_lower = v_out_lower.clone(); let v_out_upper = v_out_upper.clone(); let v_precision = v_precision.clone(); let v_quotient = v_quotient.clone(); let v_result = v_result.clone(); let v_right = v_right.clone(); let v_rounded = v_rounded.clone(); let v_self = v_self.clone(); let v_start = v_start.clone(); let v_third = v_third.clone(); let v_upper = v_upper.clone(); let v_value = v_value.clone(); let v_values = v_values.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("divide_trunc")))) {
        cell_store(&v_left, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_number"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_right, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_number"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_right, "right"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 0 で割ることはできません"]))], &Vec::new()));
        }
        if py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_left, "left"), py_builtin("int")], &Vec::new()), { let v_right = v_right.clone(); move || py_call(&py_builtin("isinstance"), &vec![cell_load(&v_right, "right"), py_builtin("int")], &Vec::new()) })) {
            cell_store(&v_quotient, py_bin_op("//", &py_call(&py_builtin("abs"), &vec![cell_load(&v_left, "left")], &Vec::new()), &py_call(&py_builtin("abs"), &vec![cell_load(&v_right, "right")], &Vec::new())));
            signal_return(py_cond(py_truthy(&v_bool((!py_eq(&v_bool(py_compare_op("<", &cell_load(&v_left, "left"), &v_int(0))), &v_bool(py_compare_op("<", &cell_load(&v_right, "right"), &v_int(0))))))), { let v_quotient = v_quotient.clone(); move || py_unary("-", &cell_load(&v_quotient, "quotient")) }, { let v_quotient = v_quotient.clone(); move || cell_load(&v_quotient, "quotient") }));
        }
        let t16_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_quotient = v_quotient.clone(); let v_left = v_left.clone(); let v_right = v_right.clone(); move || {
    cell_store(&v_quotient, py_bin_op("/", &py_call(&py_builtin("float"), &vec![cell_load(&v_left, "left")], &Vec::new()), &py_call(&py_builtin("float"), &vec![cell_load(&v_right, "right")], &Vec::new())));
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
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 数値が大きすぎます"]))], &Vec::new()));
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
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "isfinite"), &vec![cell_load(&v_quotient, "quotient")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "trunc"), &vec![cell_load(&v_quotient, "quotient")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("sign")))) {
        cell_store(&v_value, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_number"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_value, "value"), &v_int(0)))) {
            signal_return(v_int(1));
        }
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
            signal_return(py_unary("-", &v_int(1)));
        }
        signal_return(v_int(0));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("clamp"), v_str("between")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_value, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_number"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_lower, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_number"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_upper, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_number"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_lower, "lower"), &cell_load(&v_upper, "upper")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の下限は上限以下で書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("between")))) {
            signal_return({
    let t20_cmp = cell_load(&v_lower, "lower");
    let mut t21_cmp_result = true;
    let t22_cmp = if t21_cmp_result { cell_load(&v_value, "value") } else { v_none() };
    if t21_cmp_result && !py_compare_op("<=", &t20_cmp, &t22_cmp) { t21_cmp_result = false; }
    let t23_cmp = if t21_cmp_result { cell_load(&v_upper, "upper") } else { v_none() };
    if t21_cmp_result && !py_compare_op("<=", &t22_cmp, &t23_cmp) { t21_cmp_result = false; }
    v_bool(t21_cmp_result)
});
        }
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &cell_load(&v_lower, "lower")))) {
            signal_return(cell_load(&v_lower, "lower"));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_value, "value"), &cell_load(&v_upper, "upper")))) {
            signal_return(cell_load(&v_upper, "upper"));
        }
        signal_return(cell_load(&v_value, "value"));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("lerp"), v_str("inverse_lerp")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_start, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_number"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_end, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_number"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_third, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_number"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&py_and(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("inverse_lerp"))), { let v_start = v_start.clone(); let v_end = v_end.clone(); move || v_bool(py_eq(&cell_load(&v_start, "start"), &cell_load(&v_end, "end"))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": inverse_lerp の開始と終了は違う数値で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_result, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("lerp")))), { let v_start = v_start.clone(); let v_end = v_end.clone(); let v_third = v_third.clone(); move || py_bin_op("+", &cell_load(&v_start, "start"), &py_bin_op("*", &py_bin_op("-", &cell_load(&v_end, "end"), &cell_load(&v_start, "start")), &cell_load(&v_third, "third"))) }, { let v_third = v_third.clone(); let v_start = v_start.clone(); let v_end = v_end.clone(); move || py_bin_op("/", &py_bin_op("-", &cell_load(&v_third, "third"), &cell_load(&v_start, "start")), &py_bin_op("-", &cell_load(&v_end, "end"), &cell_load(&v_start, "start"))) }));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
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
                return Some(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_number"), &vec![cell_load(&v_item, "item"), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
            }
        }
        _ => None,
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
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": map_range の変換前の下限と上限は違う数値で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_result, py_bin_op("+", &cell_load(&v_out_lower, "out_lower"), &py_bin_op("/", &py_bin_op("*", &py_bin_op("-", &cell_load(&v_value, "value"), &cell_load(&v_in_lower, "in_lower")), &py_bin_op("-", &cell_load(&v_out_upper, "out_upper"), &cell_load(&v_out_lower, "out_lower"))), &py_bin_op("-", &cell_load(&v_in_upper, "in_upper"), &cell_load(&v_in_lower, "in_lower")))));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("gcd"), v_str("lcm")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_left, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("1 つ目")], &Vec::new()));
        cell_store(&v_right, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("2 つ目")], &Vec::new()));
        cell_store(&v_divisor, py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "gcd"), &vec![cell_load(&v_left, "left"), cell_load(&v_right, "right")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("gcd")))) {
            signal_return(cell_load(&v_divisor, "divisor"));
        }
        if py_truthy(&py_or(&v_bool(py_eq(&cell_load(&v_left, "left"), &v_int(0))), { let v_right = v_right.clone(); move || v_bool(py_eq(&cell_load(&v_right, "right"), &v_int(0))) })) {
            signal_return(v_int(0));
        }
        signal_return(py_call(&py_builtin("abs"), &vec![py_bin_op("*", &py_bin_op("//", &cell_load(&v_left, "left"), &cell_load(&v_divisor, "divisor")), &cell_load(&v_right, "right"))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_even"), v_str("is_odd")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_value, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("値")], &Vec::new()));
        signal_return(py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_even")))), { let v_value = v_value.clone(); move || v_bool(py_eq(&py_bin_op("%", &cell_load(&v_value, "value"), &v_int(2)), &v_int(0))) }, { let v_value = v_value.clone(); move || v_bool((!py_eq(&py_bin_op("%", &cell_load(&v_value, "value"), &v_int(2)), &v_int(0)))) }));
    }
    cell_store(&v_value, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_number"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    cell_store(&v_digits, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("桁数")], &Vec::new()));
    if py_truthy(&v_bool(!py_truthy(&{
    let t27_cmp = py_unary("-", &v_int(100));
    let mut t28_cmp_result = true;
    let t29_cmp = if t28_cmp_result { cell_load(&v_digits, "digits") } else { v_none() };
    if t28_cmp_result && !py_compare_op("<=", &t27_cmp, &t29_cmp) { t28_cmp_result = false; }
    let t30_cmp = if t28_cmp_result { v_int(100) } else { v_none() };
    if t28_cmp_result && !py_compare_op("<=", &t29_cmp, &t30_cmp) { t28_cmp_result = false; }
    v_bool(t28_cmp_result)
}))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": round_to の桁数は -100 から 100 までで書いてください"]))], &Vec::new()));
    }
    if py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("float")], &Vec::new()), { let v_value = v_value.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "isfinite"), &vec![cell_load(&v_value, "value")], &Vec::new()))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 数値が大きすぎます"]))], &Vec::new()));
    }
    if py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("int")], &Vec::new()), { let v_digits = v_digits.clone(); move || v_bool(py_compare_op(">=", &cell_load(&v_digits, "digits"), &v_int(0))) })) {
        signal_return(cell_load(&v_value, "value"));
    }
    cell_store(&v_decimal_value, py_cond(py_truthy(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_value, "value"), py_builtin("int")], &Vec::new())), { let v_value = v_value.clone(); move || py_call(&py_load_global(&g_get("_evaluator_numeric.Decimal"), "Decimal"), &vec![cell_load(&v_value, "value")], &Vec::new()) }, { let v_value = v_value.clone(); move || py_call(&py_load_global(&g_get("_evaluator_numeric.Decimal"), "Decimal"), &vec![py_call(&py_builtin("str"), &vec![cell_load(&v_value, "value")], &Vec::new())], &Vec::new()) }));
    cell_store(&v_precision, py_call(&py_builtin("max"), &vec![v_int(50), py_bin_op("+", &py_bin_op("+", &py_call(&py_builtin("len"), &vec![py_attr(&py_call(&py_attr(&cell_load(&v_decimal_value, "decimal_value"), "as_tuple"), &Vec::new(), &Vec::new()), "digits")], &Vec::new()), &py_call(&py_builtin("abs"), &vec![cell_load(&v_digits, "digits")], &Vec::new())), &v_int(10)), py_cond(py_truthy(&cell_load(&v_decimal_value, "decimal_value")), { let v_decimal_value = v_decimal_value.clone(); let v_digits = v_digits.clone(); move || py_bin_op("+", &py_bin_op("+", &py_call(&py_attr(&cell_load(&v_decimal_value, "decimal_value"), "adjusted"), &Vec::new(), &Vec::new()), &py_call(&py_builtin("abs"), &vec![cell_load(&v_digits, "digits")], &Vec::new())), &v_int(10)) }, move || v_int(50))], &Vec::new()));
    let t31_mgr = py_call(&py_load_global(&g_get("_evaluator_numeric.localcontext"), "localcontext"), &Vec::new(), &Vec::new());
    let t32_entered = py_with_enter(&t31_mgr);
    cell_store(&v_context, t32_entered);
    let t33_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_context = v_context.clone(); let v_precision = v_precision.clone(); let v_rounded = v_rounded.clone(); let v_decimal_value = v_decimal_value.clone(); let v_digits = v_digits.clone(); move || {
    py_set_attr(&cell_load(&v_context, "context"), "prec", cell_load(&v_precision, "precision"));
    cell_store(&v_rounded, py_call(&py_attr(&cell_load(&v_decimal_value, "decimal_value"), "quantize"), &vec![py_call(&py_attr(&py_call(&py_load_global(&g_get("_evaluator_numeric.Decimal"), "Decimal"), &vec![v_int(1)], &Vec::new()), "scaleb"), &vec![py_unary("-", &cell_load(&v_digits, "digits"))], &Vec::new())], &py_kwargs(vec![(Some("rounding"), py_load_global(&g_get("_evaluator_numeric.ROUND_HALF_UP"), "ROUND_HALF_UP"))])));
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
        signal_return(py_call(&py_builtin("int"), &vec![cell_load(&v_rounded, "rounded")], &Vec::new()));
    }
    cell_store(&v_result, py_call(&py_builtin("float"), &vec![cell_load(&v_rounded, "rounded")], &Vec::new()));
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
    }
    signal_return(cell_load(&v_result, "result"));
} })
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
py_run_func({ let v_digits = v_digits.clone(); let v_divisor = v_divisor.clone(); let v_factors = v_factors.clone(); let v_label = v_label.clone(); let v_large = v_large.clone(); let v_left = v_left.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_rest = v_rest.clone(); let v_result = v_result.clone(); let v_right = v_right.clone(); let v_self = v_self.clone(); let v_small = v_small.clone(); let v_target = v_target.clone(); let v_value = v_value.clone(); let v_values = v_values.clone(); move || {
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("percent_of"), v_str("percent_change"), v_str("increase_by_percent"), v_str("decrease_by_percent")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_left, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_number"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_right, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_number"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&py_and(&v_bool(py_contains(&v_tuple(vec![v_str("percent_of"), v_str("percent_change")]), &cell_load(&v_name, "name"))), { let v_left = v_left.clone(); move || v_bool(py_eq(&cell_load(&v_left, "left"), &v_int(0))) })) {
            cell_store(&v_label, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("percent_of")))), move || v_str("全体"), move || v_str("もとの値")));
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の", &py_fstr_value(&cell_load(&v_label, "label"), 0, ""), "に 0 は渡せません"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("percent_of")))) {
            cell_store(&v_result, py_bin_op("*", &py_bin_op("/", &cell_load(&v_right, "right"), &cell_load(&v_left, "left")), &v_int(100)));
        } else {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("percent_change")))) {
                cell_store(&v_result, py_bin_op("*", &py_bin_op("/", &py_bin_op("-", &cell_load(&v_right, "right"), &cell_load(&v_left, "left")), &py_call(&py_builtin("abs"), &vec![cell_load(&v_left, "left")], &Vec::new())), &v_int(100)));
            } else {
                if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("increase_by_percent")))) {
                    cell_store(&v_result, py_bin_op("*", &cell_load(&v_left, "left"), &py_bin_op("+", &v_int(1), &py_bin_op("/", &cell_load(&v_right, "right"), &v_int(100)))));
                } else {
                    cell_store(&v_result, py_bin_op("*", &cell_load(&v_left, "left"), &py_bin_op("-", &v_int(1), &py_bin_op("/", &cell_load(&v_right, "right"), &v_int(100)))));
                }
            }
        }
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_multiple_of"), v_str("is_coprime")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_left, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("1 つ目")], &Vec::new()));
        cell_store(&v_right, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("2 つ目")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_coprime")))) {
            signal_return(v_bool(py_eq(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "gcd"), &vec![cell_load(&v_left, "left"), cell_load(&v_right, "right")], &Vec::new()), &v_int(1))));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_right, "right"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": is_multiple_of の 2 つ目に 0 は渡せません"]))], &Vec::new()));
        }
        signal_return(v_bool(py_eq(&py_bin_op("%", &cell_load(&v_left, "left"), &cell_load(&v_right, "right")), &v_int(0))));
    }
    cell_store(&v_value, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("値")], &Vec::new()));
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
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": factorial の値は 0 から 1000 までで書いてください"]))], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "factorial"), &vec![cell_load(&v_value, "value")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_prime")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_is_prime"), &vec![cell_load(&v_value, "value")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("digit_sum"), v_str("digit_count")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_digits, py_call(&py_builtin("str"), &vec![py_call(&py_builtin("abs"), &vec![cell_load(&v_value, "value")], &Vec::new())], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("digit_count")))) {
            signal_return(py_call(&py_builtin("len"), &vec![cell_load(&v_digits, "digits")], &Vec::new()));
        }
        signal_return(py_call(&py_builtin("sum"), &vec![{ let v_digits = v_digits.clone(); {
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
                return Some(py_call(&py_builtin("int"), &vec![cell_load(&v_digit, "digit")], &Vec::new()));
            }
        }
        _ => None,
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
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("divisors")))) {
        if py_truthy(&py_or(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0))), { let v_value = v_value.clone(); move || v_bool(py_compare_op(">", &py_call(&py_builtin("abs"), &vec![cell_load(&v_value, "value")], &Vec::new()), &py_bin_op("**", &v_int(10), &v_int(12)))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": divisors の値は 0 でない1000000000000 以下の整数で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_target, py_call(&py_builtin("abs"), &vec![cell_load(&v_value, "value")], &Vec::new()));
        cell_store(&v_small, v_list(vec![]));
        cell_store(&v_large, v_list(vec![]));
        cell_store(&v_divisor, v_int(1));
        while py_truthy(&v_bool(py_compare_op("<=", &py_bin_op("*", &cell_load(&v_divisor, "divisor"), &cell_load(&v_divisor, "divisor")), &cell_load(&v_target, "target")))) {
            let t43_code = py_run_loop_body({ let v_target = v_target.clone(); let v_divisor = v_divisor.clone(); let v_small = v_small.clone(); let v_large = v_large.clone(); move || {
    if py_truthy(&v_bool(py_eq(&py_bin_op("%", &cell_load(&v_target, "target"), &cell_load(&v_divisor, "divisor")), &v_int(0)))) {
        let _ = py_call(&py_attr(&cell_load(&v_small, "small"), "append"), &vec![cell_load(&v_divisor, "divisor")], &Vec::new());
        if py_truthy(&v_bool((!py_eq(&py_bin_op("*", &cell_load(&v_divisor, "divisor"), &cell_load(&v_divisor, "divisor")), &cell_load(&v_target, "target"))))) {
            let _ = py_call(&py_attr(&cell_load(&v_large, "large"), "append"), &vec![py_bin_op("//", &cell_load(&v_target, "target"), &cell_load(&v_divisor, "divisor"))], &Vec::new());
        }
    }
    cell_store(&v_divisor, py_aug_assign("+", &cell_load(&v_divisor, "divisor"), &v_int(1)));
} });
            if t43_code == 1 { break; }
        }
        signal_return(py_bin_op("+", &cell_load(&v_small, "small"), &py_subscript(&cell_load(&v_large, "large"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: v_none(), step: py_unary("-", &v_int(1)) })))));
    }
    if py_truthy(&v_bool(!py_truthy(&{
    let t44_cmp = v_int(1);
    let mut t45_cmp_result = true;
    let t46_cmp = if t45_cmp_result { cell_load(&v_value, "value") } else { v_none() };
    if t45_cmp_result && !py_compare_op("<=", &t44_cmp, &t46_cmp) { t45_cmp_result = false; }
    let t47_cmp = if t45_cmp_result { py_bin_op("**", &v_int(10), &v_int(12)) } else { v_none() };
    if t45_cmp_result && !py_compare_op("<=", &t46_cmp, &t47_cmp) { t45_cmp_result = false; }
    v_bool(t45_cmp_result)
}))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": prime_factors の値は 1 から1000000000000 までで書いてください"]))], &Vec::new()));
    }
    cell_store(&v_factors, v_list(vec![]));
    cell_store(&v_rest, cell_load(&v_value, "value"));
    cell_store(&v_divisor, v_int(2));
    while py_truthy(&v_bool(py_compare_op("<=", &py_bin_op("*", &cell_load(&v_divisor, "divisor"), &cell_load(&v_divisor, "divisor")), &cell_load(&v_rest, "rest")))) {
        let t49_code = py_run_loop_body({ let v_rest = v_rest.clone(); let v_divisor = v_divisor.clone(); let v_factors = v_factors.clone(); move || {
    while py_truthy(&v_bool(py_eq(&py_bin_op("%", &cell_load(&v_rest, "rest"), &cell_load(&v_divisor, "divisor")), &v_int(0)))) {
        let t51_code = py_run_loop_body({ let v_factors = v_factors.clone(); let v_divisor = v_divisor.clone(); let v_rest = v_rest.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_factors, "factors"), "append"), &vec![cell_load(&v_divisor, "divisor")], &Vec::new());
    cell_store(&v_rest, py_aug_assign("//", &cell_load(&v_rest, "rest"), &cell_load(&v_divisor, "divisor")));
} });
        if t51_code == 1 { break; }
    }
    cell_store(&v_divisor, py_aug_assign("+", &cell_load(&v_divisor, "divisor"), &py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_divisor, "divisor"), &v_int(2)))), move || v_int(1), move || v_int(2))));
} });
        if t49_code == 1 { break; }
    }
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_rest, "rest"), &v_int(1)))) {
        let _ = py_call(&py_attr(&cell_load(&v_factors, "factors"), "append"), &vec![cell_load(&v_rest, "rest")], &Vec::new());
    }
    signal_return(cell_load(&v_factors, "factors"));
} })
})), ("_integer_percent_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t52_bound = py_bind("_integer_percent_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t52_bound[0].clone());
let v_values = cell(t52_bound[1].clone());
let v_line = cell(t52_bound[2].clone());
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
py_run_func({ let v_base = v_base.clone(); let v_candidate = v_candidate.clone(); let v_decimal_value = v_decimal_value.clone(); let v_denominator = v_denominator.clone(); let v_digit = v_digit.clone(); let v_digits = v_digits.clone(); let v_divisor = v_divisor.clone(); let v_left = v_left.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_numerator = v_numerator.clone(); let v_percent = v_percent.clone(); let v_result = v_result.clone(); let v_right = v_right.clone(); let v_root = v_root.clone(); let v_self = v_self.clone(); let v_symbols = v_symbols.clone(); let v_text = v_text.clone(); let v_times = v_times.clone(); let v_value = v_value.clone(); let v_values = v_values.clone(); move || {
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_abundant_number"), v_str("is_deficient_number"), v_str("aliquot_sum"), v_str("mobius_function"), v_str("liouville_function"), v_str("integer_log2"), v_str("bit_count"), v_str("bit_length"), v_str("trailing_zeros"), v_str("one_bit_ratio"), v_str("percent_point_change"), v_str("percent_to_ratio"), v_str("remaining_percent"), v_str("is_fibonacci_number"), v_str("is_harshad_number"), v_str("is_armstrong_number"), v_str("is_squarefree"), v_str("fibonacci_number"), v_str("catalan_number"), v_str("double_factorial"), v_str("primorial"), v_str("partition_count"), v_str("ratio_to_percent"), v_str("percent_of_percent"), v_str("add_fractions"), v_str("multiply_fractions"), v_str("is_pentagonal_number"), v_str("is_hexagonal_number"), v_str("is_pronic_number"), v_str("pentagonal_number"), v_str("hexagonal_number"), v_str("lucas_number"), v_str("bell_number"), v_str("derangement_count"), v_str("subtract_fractions"), v_str("divide_fractions"), v_str("compare_fractions"), v_str("percent_to_per_mille"), v_str("per_mille_to_percent"), v_str("is_heptagonal_number"), v_str("is_octagonal_number"), v_str("is_sphenic_number"), v_str("heptagonal_number"), v_str("octagonal_number"), v_str("tetrahedral_number"), v_str("lazy_caterer_number"), v_str("cake_number"), v_str("percent_to_basis_points"), v_str("basis_points_to_percent"), v_str("ratio_to_per_mille"), v_str("per_mille_to_ratio"), v_str("per_mille_to_fraction"), v_str("is_nonagonal_number"), v_str("is_decagonal_number"), v_str("is_semiprime_number"), v_str("nonagonal_number"), v_str("decagonal_number"), v_str("square_pyramidal_number"), v_str("jacobsthal_number"), v_str("pell_number"), v_str("ratio_to_basis_points"), v_str("basis_points_to_ratio"), v_str("basis_points_to_fraction"), v_str("fraction_to_per_mille"), v_str("fraction_to_basis_points"), v_str("is_hendecagonal_number"), v_str("is_dodecagonal_number"), v_str("is_practical_number"), v_str("hendecagonal_number"), v_str("dodecagonal_number"), v_str("pentagonal_pyramidal_number"), v_str("jacobsthal_lucas_number"), v_str("pell_lucas_number"), v_str("ratio_to_parts_per_million"), v_str("parts_per_million_to_ratio"), v_str("percent_to_parts_per_million"), v_str("parts_per_million_to_percent"), v_str("fraction_to_parts_per_million"), v_str("is_tridecagonal_number"), v_str("is_tetradecagonal_number"), v_str("is_smith_number"), v_str("tridecagonal_number"), v_str("tetradecagonal_number"), v_str("hexagonal_pyramidal_number"), v_str("tribonacci_number"), v_str("padovan_number"), v_str("ratio_to_parts_per_billion"), v_str("parts_per_billion_to_ratio"), v_str("percent_to_parts_per_billion"), v_str("parts_per_billion_to_percent"), v_str("fraction_to_parts_per_billion"), v_str("is_pentadecagonal_number"), v_str("is_hexadecagonal_number"), v_str("is_happy_number"), v_str("pentadecagonal_number"), v_str("hexadecagonal_number"), v_str("heptagonal_pyramidal_number"), v_str("perrin_number"), v_str("motzkin_number"), v_str("ratio_to_parts_per_trillion"), v_str("parts_per_trillion_to_ratio"), v_str("percent_to_parts_per_trillion"), v_str("parts_per_trillion_to_percent"), v_str("fraction_to_parts_per_trillion")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_integer_percent4_builtin"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_triangular_number"), v_str("triangular_number"), v_str("combinations"), v_str("permutations"), v_str("totient"), v_str("divisor_count"), v_str("divisor_sum"), v_str("is_perfect_number"), v_str("digital_root"), v_str("reverse_digits"), v_str("is_palindrome_number"), v_str("fraction_to_percent"), v_str("percent_difference")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_integer_percent3_builtin"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("compound_percent")))) {
        cell_store(&v_value, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_number"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_percent, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_number"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_times, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(2)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("回数")], &Vec::new()));
        if py_truthy(&v_bool(!py_truthy(&{
    let t53_cmp = v_int(0);
    let mut t54_cmp_result = true;
    let t55_cmp = if t54_cmp_result { cell_load(&v_times, "times") } else { v_none() };
    if t54_cmp_result && !py_compare_op("<=", &t53_cmp, &t55_cmp) { t54_cmp_result = false; }
    let t56_cmp = if t54_cmp_result { v_int(100000) } else { v_none() };
    if t54_cmp_result && !py_compare_op("<=", &t55_cmp, &t56_cmp) { t54_cmp_result = false; }
    v_bool(t54_cmp_result)
}))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": compound_percent の回数は 0 から 100000 までで書いてください"]))], &Vec::new()));
        }
        let t58_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_result = v_result.clone(); let v_value = v_value.clone(); let v_percent = v_percent.clone(); let v_times = v_times.clone(); move || {
    cell_store(&v_result, py_bin_op("*", &cell_load(&v_value, "value"), &py_bin_op("**", &py_bin_op("+", &v_int(1), &py_bin_op("/", &cell_load(&v_percent, "percent"), &v_int(100))), &cell_load(&v_times, "times"))));
} }));
        match t58_result {
            Ok(()) => {}
            Err(t59_exc) => {
                let t59_exc = match t59_exc.downcast::<Value>() {
                    Ok(boxed) => *boxed,
                    Err(payload) => std::panic::resume_unwind(payload),
                };
                let mut t60_matched = false;
                if !t60_matched && py_exc_matches(&t59_exc, &py_builtin("OverflowError")) {
                    t60_matched = true;
                    py_current_exc_push(t59_exc.clone());
                    let t61_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
} }));
                    py_current_exc_pop();
                    if let Err(payload) = t61_hresult {
                        std::panic::resume_unwind(payload);
                    }
                }
                if !t60_matched {
                    py_raise_value(t59_exc);
                }
            }
        }
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("percent_to_fraction")))) {
        cell_store(&v_percent, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_number"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_decimal_value, py_bin_op("/", &py_call(&py_load_global(&g_get("_evaluator_numeric.Decimal"), "Decimal"), &vec![py_call(&py_builtin("str"), &vec![cell_load(&v_percent, "percent")], &Vec::new())], &Vec::new()), &v_int(100)));
        let t62_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_decimal_value, "decimal_value"), "as_integer_ratio"), &Vec::new(), &Vec::new()), 2);
        cell_store(&v_numerator, t62_unpack[0].clone());
        cell_store(&v_denominator, t62_unpack[1].clone());
        cell_store(&v_divisor, py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "gcd"), &vec![cell_load(&v_numerator, "numerator"), cell_load(&v_denominator, "denominator")], &Vec::new()));
        signal_return(v_list(vec![py_bin_op("//", &cell_load(&v_numerator, "numerator"), &cell_load(&v_divisor, "divisor")), py_bin_op("//", &cell_load(&v_denominator, "denominator"), &cell_load(&v_divisor, "divisor"))]));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("from_base")))) {
        cell_store(&v_text, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_string"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_base, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_base"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_from_base_text"), &vec![cell_load(&v_text, "text"), cell_load(&v_base, "base"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("from_digits")))) {
        cell_store(&v_digits, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_list"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_base, py_cond(py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_values, "values")], &Vec::new()), &v_int(1)))), { let v_self = v_self.clone(); let v_values = v_values.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); move || py_call(&py_attr(&cell_load(&v_self, "self"), "_require_base"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()) }, move || v_int(10)));
        if py_truthy(&v_bool(!py_truthy(&cell_load(&v_digits, "digits")))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": from_digits のリストは空にできません"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_digits, "digits")], &Vec::new()), &v_int(10000)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": from_digits の桁は 10000 個までで書いてください"]))], &Vec::new()));
        }
        cell_store(&v_result, v_int(0));
        let t63_iter = py_iterate(&cell_load(&v_digits, "digits"));
        loop {
            let Some(t65_item) = py_iter_next(&t63_iter) else { break; };
            cell_store(&v_digit, t65_item);
            let t66_code = py_run_loop_body({ let v_value = v_value.clone(); let v_self = v_self.clone(); let v_digit = v_digit.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_base = v_base.clone(); let v_result = v_result.clone(); move || {
    cell_store(&v_value, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![cell_load(&v_digit, "digit"), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("桁")], &Vec::new()));
    if py_truthy(&v_bool(!py_truthy(&{
    let t67_cmp = v_int(0);
    let mut t68_cmp_result = true;
    let t69_cmp = if t68_cmp_result { cell_load(&v_value, "value") } else { v_none() };
    if t68_cmp_result && !py_compare_op("<=", &t67_cmp, &t69_cmp) { t68_cmp_result = false; }
    let t70_cmp = if t68_cmp_result { cell_load(&v_base, "base") } else { v_none() };
    if t68_cmp_result && !py_compare_op("<", &t69_cmp, &t70_cmp) { t68_cmp_result = false; }
    v_bool(t68_cmp_result)
}))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": from_digits の桁は 0 から ", &py_fstr_value(&py_bin_op("-", &cell_load(&v_base, "base"), &v_int(1)), 0, ""), " までで書いてください"]))], &Vec::new()));
    }
    cell_store(&v_result, py_bin_op("+", &py_bin_op("*", &cell_load(&v_result, "result"), &cell_load(&v_base, "base")), &cell_load(&v_value, "value")));
} });
            if t66_code == 1 { break; }
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("to_base"), v_str("digits_of"), v_str("simplify_fraction")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_left, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("1 つ目")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("simplify_fraction")))) {
            cell_store(&v_right, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("2 つ目")], &Vec::new()));
            if py_truthy(&v_bool(py_eq(&cell_load(&v_right, "right"), &v_int(0)))) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": simplify_fraction の分母に 0 は渡せません"]))], &Vec::new()));
            }
            cell_store(&v_divisor, py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "gcd"), &vec![cell_load(&v_left, "left"), cell_load(&v_right, "right")], &Vec::new()));
            cell_store(&v_numerator, py_bin_op("//", &cell_load(&v_left, "left"), &cell_load(&v_divisor, "divisor")));
            cell_store(&v_denominator, py_bin_op("//", &cell_load(&v_right, "right"), &cell_load(&v_divisor, "divisor")));
            if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_denominator, "denominator"), &v_int(0)))) {
                cell_store(&v_numerator, py_unary("-", &cell_load(&v_numerator, "numerator")));
                cell_store(&v_denominator, py_unary("-", &cell_load(&v_denominator, "denominator")));
            }
            signal_return(v_list(vec![cell_load(&v_numerator, "numerator"), cell_load(&v_denominator, "denominator")]));
        }
        cell_store(&v_base, py_cond(py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_values, "values")], &Vec::new()), &v_int(1)))), { let v_self = v_self.clone(); let v_values = v_values.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); move || py_call(&py_attr(&cell_load(&v_self, "self"), "_require_base"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()) }, move || v_int(10)));
        cell_store(&v_digits, py_call(&py_attr(&cell_load(&v_self, "self"), "_digits_in_base"), &vec![py_call(&py_builtin("abs"), &vec![cell_load(&v_left, "left")], &Vec::new()), cell_load(&v_base, "base")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("digits_of")))) {
            signal_return(cell_load(&v_digits, "digits"));
        }
        cell_store(&v_symbols, v_str("0123456789abcdefghijklmnopqrstuvwxyz"));
        cell_store(&v_text, py_call(&py_attr(&v_str(""), "join"), &vec![{ let v_digits = v_digits.clone(); let v_symbols = v_symbols.clone(); {
    let v_digit = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_digits, "digits")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t71_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_digit = v_digit.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t71_pull = t71_pull.clone(); let v_digits = v_digits.clone(); let v_symbols = v_symbols.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t72_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t72_item) = t72_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_digit, t72_item);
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
} }], &Vec::new()));
        signal_return(py_cond(py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_left, "left"), &v_int(0)))), { let v_text = v_text.clone(); move || v_string(py_fstr(&["-", &py_fstr_value(&cell_load(&v_text, "text"), 0, "")])) }, { let v_text = v_text.clone(); move || cell_load(&v_text, "text") }));
    }
    cell_store(&v_value, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("値")], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_perfect_square")))) {
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
            signal_return(v_bool(false));
        }
        cell_store(&v_root, py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "isqrt"), &vec![cell_load(&v_value, "value")], &Vec::new()));
        signal_return(v_bool(py_eq(&py_bin_op("*", &cell_load(&v_root, "root"), &cell_load(&v_root, "root")), &cell_load(&v_value, "value"))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_perfect_cube")))) {
        cell_store(&v_root, py_call(&py_attr(&cell_load(&v_self, "self"), "_integer_cbrt"), &vec![py_call(&py_builtin("abs"), &vec![cell_load(&v_value, "value")], &Vec::new())], &Vec::new()));
        signal_return(v_bool(py_eq(&py_bin_op("**", &cell_load(&v_root, "root"), &v_int(3)), &py_call(&py_builtin("abs"), &vec![cell_load(&v_value, "value")], &Vec::new()))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("integer_sqrt")))) {
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": integer_sqrt の値は 0 以上で書いてください"]))], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "isqrt"), &vec![cell_load(&v_value, "value")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("prime_count")))) {
        if py_truthy(&v_bool(!py_truthy(&{
    let t73_cmp = v_int(0);
    let mut t74_cmp_result = true;
    let t75_cmp = if t74_cmp_result { cell_load(&v_value, "value") } else { v_none() };
    if t74_cmp_result && !py_compare_op("<=", &t73_cmp, &t75_cmp) { t74_cmp_result = false; }
    let t76_cmp = if t74_cmp_result { v_int(10000000) } else { v_none() };
    if t74_cmp_result && !py_compare_op("<=", &t75_cmp, &t76_cmp) { t74_cmp_result = false; }
    v_bool(t74_cmp_result)
}))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": prime_count の値は 0 から 10000000 までで書いてください"]))], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_prime_count"), &vec![cell_load(&v_value, "value")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_value, "value"), &py_bin_op("**", &v_int(10), &v_int(12))))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の値は 1000000000000 以下で書いてください"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("next_prime")))) {
        cell_store(&v_candidate, py_call(&py_builtin("max"), &vec![py_bin_op("+", &cell_load(&v_value, "value"), &v_int(1)), v_int(2)], &Vec::new()));
        while py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_is_prime"), &vec![cell_load(&v_candidate, "candidate")], &Vec::new())))) {
            let t78_code = py_run_loop_body({ let v_candidate = v_candidate.clone(); move || {
    cell_store(&v_candidate, py_aug_assign("+", &cell_load(&v_candidate, "candidate"), &v_int(1)));
} });
            if t78_code == 1 { break; }
        }
        signal_return(cell_load(&v_candidate, "candidate"));
    }
    cell_store(&v_candidate, py_bin_op("-", &cell_load(&v_value, "value"), &v_int(1)));
    while py_truthy(&py_and(&v_bool(py_compare_op(">=", &cell_load(&v_candidate, "candidate"), &v_int(2))), { let v_self = v_self.clone(); let v_candidate = v_candidate.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_is_prime"), &vec![cell_load(&v_candidate, "candidate")], &Vec::new()))) })) {
        let t80_code = py_run_loop_body({ let v_candidate = v_candidate.clone(); move || {
    cell_store(&v_candidate, py_aug_assign("-", &cell_load(&v_candidate, "candidate"), &v_int(1)));
} });
        if t80_code == 1 { break; }
    }
    signal_return(py_cond(py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_candidate, "candidate"), &v_int(2)))), { let v_candidate = v_candidate.clone(); move || cell_load(&v_candidate, "candidate") }, move || v_none()));
} })
})), ("_integer_percent3_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t81_bound = py_bind("_integer_percent3_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t81_bound[0].clone());
let v_values = cell(t81_bound[1].clone());
let v_line = cell(t81_bound[2].clone());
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
py_run_func({ let v_average = v_average.clone(); let v_chosen = v_chosen.clone(); let v_count = v_count.clone(); let v_digits = v_digits.clone(); let v_divisor = v_divisor.clone(); let v_left = v_left.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_rest = v_rest.clone(); let v_result = v_result.clone(); let v_reversed_text = v_reversed_text.clone(); let v_right = v_right.clone(); let v_root = v_root.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_text = v_text.clone(); let v_total = v_total.clone(); let v_value = v_value.clone(); let v_values = v_values.clone(); move || {
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("fraction_to_percent"), v_str("percent_difference")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_left, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_number"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_right, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_number"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("fraction_to_percent")))) {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_right, "right"), &v_int(0)))) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": fraction_to_percent の分母に 0 は渡せません"]))], &Vec::new()));
            }
            cell_store(&v_result, py_bin_op("*", &py_bin_op("/", &cell_load(&v_left, "left"), &cell_load(&v_right, "right")), &v_int(100)));
        } else {
            cell_store(&v_average, py_bin_op("/", &py_bin_op("+", &py_call(&py_builtin("abs"), &vec![cell_load(&v_left, "left")], &Vec::new()), &py_call(&py_builtin("abs"), &vec![cell_load(&v_right, "right")], &Vec::new())), &v_int(2)));
            if py_truthy(&v_bool(py_eq(&cell_load(&v_average, "average"), &v_int(0)))) {
                signal_return(v_float(0.0));
            }
            cell_store(&v_result, py_bin_op("*", &py_bin_op("/", &py_call(&py_builtin("abs"), &vec![py_bin_op("-", &cell_load(&v_left, "left"), &cell_load(&v_right, "right"))], &Vec::new()), &cell_load(&v_average, "average")), &v_int(100)));
        }
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("combinations"), v_str("permutations")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_total, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("全体")], &Vec::new()));
        cell_store(&v_chosen, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("選ぶ個数")], &Vec::new()));
        if py_truthy(&v_bool(!py_truthy(&{
    let t82_cmp = v_int(0);
    let mut t83_cmp_result = true;
    let t84_cmp = if t83_cmp_result { cell_load(&v_chosen, "chosen") } else { v_none() };
    if t83_cmp_result && !py_compare_op("<=", &t82_cmp, &t84_cmp) { t83_cmp_result = false; }
    let t85_cmp = if t83_cmp_result { cell_load(&v_total, "total") } else { v_none() };
    if t83_cmp_result && !py_compare_op("<=", &t84_cmp, &t85_cmp) { t83_cmp_result = false; }
    let t86_cmp = if t83_cmp_result { v_int(1000) } else { v_none() };
    if t83_cmp_result && !py_compare_op("<=", &t85_cmp, &t86_cmp) { t83_cmp_result = false; }
    v_bool(t83_cmp_result)
}))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " は全体を 0 から 1000 まで、選ぶ個数を 0 から全体までで書いてください"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("combinations")))) {
            signal_return(py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "comb"), &vec![cell_load(&v_total, "total"), cell_load(&v_chosen, "chosen")], &Vec::new()));
        }
        signal_return(py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "perm"), &vec![cell_load(&v_total, "total"), cell_load(&v_chosen, "chosen")], &Vec::new()));
    }
    cell_store(&v_value, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("値")], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_triangular_number")))) {
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
            signal_return(v_bool(false));
        }
        cell_store(&v_root, py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "isqrt"), &vec![py_bin_op("+", &py_bin_op("*", &v_int(8), &cell_load(&v_value, "value")), &v_int(1))], &Vec::new()));
        signal_return(v_bool(py_eq(&py_bin_op("*", &cell_load(&v_root, "root"), &cell_load(&v_root, "root")), &py_bin_op("+", &py_bin_op("*", &v_int(8), &cell_load(&v_value, "value")), &v_int(1)))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("triangular_number")))) {
        if py_truthy(&v_bool(!py_truthy(&{
    let t87_cmp = v_int(0);
    let mut t88_cmp_result = true;
    let t89_cmp = if t88_cmp_result { cell_load(&v_value, "value") } else { v_none() };
    if t88_cmp_result && !py_compare_op("<=", &t87_cmp, &t89_cmp) { t88_cmp_result = false; }
    let t90_cmp = if t88_cmp_result { v_int(1000000) } else { v_none() };
    if t88_cmp_result && !py_compare_op("<=", &t89_cmp, &t90_cmp) { t88_cmp_result = false; }
    v_bool(t88_cmp_result)
}))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": triangular_number の値は 0 から 1000000 までで書いてください"]))], &Vec::new()));
        }
        signal_return(py_bin_op("//", &py_bin_op("*", &cell_load(&v_value, "value"), &py_bin_op("+", &cell_load(&v_value, "value"), &v_int(1))), &v_int(2)));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("digital_root")))) {
        cell_store(&v_digits, py_call(&py_builtin("str"), &vec![py_call(&py_builtin("abs"), &vec![cell_load(&v_value, "value")], &Vec::new())], &Vec::new()));
        while py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_digits, "digits")], &Vec::new()), &v_int(1)))) {
            let t92_code = py_run_loop_body({ let v_digits = v_digits.clone(); move || {
    cell_store(&v_digits, py_call(&py_builtin("str"), &vec![py_call(&py_builtin("sum"), &vec![{ let v_digits = v_digits.clone(); {
    let v_digit = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_digits, "digits")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t93_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_digit = v_digit.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t93_pull = t93_pull.clone(); let v_digits = v_digits.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t94_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t94_item) = t94_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_digit, t94_item);
                return Some(py_call(&py_builtin("int"), &vec![cell_load(&v_digit, "digit")], &Vec::new()));
            }
        }
        _ => None,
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
} });
            if t92_code == 1 { break; }
        }
        signal_return(py_call(&py_builtin("int"), &vec![cell_load(&v_digits, "digits")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("reverse_digits")))) {
        cell_store(&v_reversed_text, py_subscript(&py_call(&py_builtin("str"), &vec![py_call(&py_builtin("abs"), &vec![cell_load(&v_value, "value")], &Vec::new())], &Vec::new()), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: v_none(), step: py_unary("-", &v_int(1)) }))));
        cell_store(&v_result, py_call(&py_builtin("int"), &vec![cell_load(&v_reversed_text, "reversed_text")], &Vec::new()));
        signal_return(py_cond(py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))), { let v_result = v_result.clone(); move || py_unary("-", &cell_load(&v_result, "result")) }, { let v_result = v_result.clone(); move || cell_load(&v_result, "result") }));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_palindrome_number")))) {
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
            signal_return(v_bool(false));
        }
        cell_store(&v_text, py_call(&py_builtin("str"), &vec![cell_load(&v_value, "value")], &Vec::new()));
        signal_return(v_bool(py_eq(&cell_load(&v_text, "text"), &py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: v_none(), step: py_unary("-", &v_int(1)) }))))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_perfect_number")))) {
        if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_value, "value"), &v_int(0)))) {
            signal_return(v_bool(false));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_value, "value"), &py_bin_op("**", &v_int(10), &v_int(12))))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": is_perfect_number の値は 1000000000000 以下で書いてください"]))], &Vec::new()));
        }
        signal_return(v_bool(py_eq(&py_call(&py_attr(&cell_load(&v_self, "self"), "_divisor_sum"), &vec![cell_load(&v_value, "value")], &Vec::new()), &py_bin_op("*", &v_int(2), &cell_load(&v_value, "value")))));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("divisor_count"), v_str("divisor_sum")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&py_or(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0))), { let v_value = v_value.clone(); move || v_bool(py_compare_op(">", &py_call(&py_builtin("abs"), &vec![cell_load(&v_value, "value")], &Vec::new()), &py_bin_op("**", &v_int(10), &v_int(12)))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の値は 0 でない 1000000000000 以下の整数で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_target, py_call(&py_builtin("abs"), &vec![cell_load(&v_value, "value")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("divisor_sum")))) {
            signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_divisor_sum"), &vec![cell_load(&v_target, "target")], &Vec::new()));
        }
        cell_store(&v_count, v_int(0));
        cell_store(&v_divisor, v_int(1));
        while py_truthy(&v_bool(py_compare_op("<=", &py_bin_op("*", &cell_load(&v_divisor, "divisor"), &cell_load(&v_divisor, "divisor")), &cell_load(&v_target, "target")))) {
            let t96_code = py_run_loop_body({ let v_target = v_target.clone(); let v_divisor = v_divisor.clone(); let v_count = v_count.clone(); move || {
    if py_truthy(&v_bool(py_eq(&py_bin_op("%", &cell_load(&v_target, "target"), &cell_load(&v_divisor, "divisor")), &v_int(0)))) {
        cell_store(&v_count, py_aug_assign("+", &cell_load(&v_count, "count"), &py_cond(py_truthy(&v_bool(py_eq(&py_bin_op("*", &cell_load(&v_divisor, "divisor"), &cell_load(&v_divisor, "divisor")), &cell_load(&v_target, "target")))), move || v_int(1), move || v_int(2))));
    }
    cell_store(&v_divisor, py_aug_assign("+", &cell_load(&v_divisor, "divisor"), &v_int(1)));
} });
            if t96_code == 1 { break; }
        }
        signal_return(cell_load(&v_count, "count"));
    }
    if py_truthy(&v_bool(!py_truthy(&{
    let t97_cmp = v_int(1);
    let mut t98_cmp_result = true;
    let t99_cmp = if t98_cmp_result { cell_load(&v_value, "value") } else { v_none() };
    if t98_cmp_result && !py_compare_op("<=", &t97_cmp, &t99_cmp) { t98_cmp_result = false; }
    let t100_cmp = if t98_cmp_result { py_bin_op("**", &v_int(10), &v_int(12)) } else { v_none() };
    if t98_cmp_result && !py_compare_op("<=", &t99_cmp, &t100_cmp) { t98_cmp_result = false; }
    v_bool(t98_cmp_result)
}))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": totient の値は 1 から 1000000000000 までで書いてください"]))], &Vec::new()));
    }
    cell_store(&v_result, cell_load(&v_value, "value"));
    cell_store(&v_rest, cell_load(&v_value, "value"));
    cell_store(&v_divisor, v_int(2));
    while py_truthy(&v_bool(py_compare_op("<=", &py_bin_op("*", &cell_load(&v_divisor, "divisor"), &cell_load(&v_divisor, "divisor")), &cell_load(&v_rest, "rest")))) {
        let t102_code = py_run_loop_body({ let v_rest = v_rest.clone(); let v_divisor = v_divisor.clone(); let v_result = v_result.clone(); move || {
    if py_truthy(&v_bool(py_eq(&py_bin_op("%", &cell_load(&v_rest, "rest"), &cell_load(&v_divisor, "divisor")), &v_int(0)))) {
        while py_truthy(&v_bool(py_eq(&py_bin_op("%", &cell_load(&v_rest, "rest"), &cell_load(&v_divisor, "divisor")), &v_int(0)))) {
            let t104_code = py_run_loop_body({ let v_rest = v_rest.clone(); let v_divisor = v_divisor.clone(); move || {
    cell_store(&v_rest, py_aug_assign("//", &cell_load(&v_rest, "rest"), &cell_load(&v_divisor, "divisor")));
} });
            if t104_code == 1 { break; }
        }
        cell_store(&v_result, py_aug_assign("-", &cell_load(&v_result, "result"), &py_bin_op("//", &cell_load(&v_result, "result"), &cell_load(&v_divisor, "divisor"))));
    }
    cell_store(&v_divisor, py_aug_assign("+", &cell_load(&v_divisor, "divisor"), &py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_divisor, "divisor"), &v_int(2)))), move || v_int(1), move || v_int(2))));
} });
        if t102_code == 1 { break; }
    }
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_rest, "rest"), &v_int(1)))) {
        cell_store(&v_result, py_aug_assign("-", &cell_load(&v_result, "result"), &py_bin_op("//", &cell_load(&v_result, "result"), &cell_load(&v_rest, "rest"))));
    }
    signal_return(cell_load(&v_result, "result"));
} })
})), ("_integer_percent4_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t105_bound = py_bind("_integer_percent4_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t105_bound[0].clone());
let v_values = cell(t105_bound[1].clone());
let v_line = cell(t105_bound[2].clone());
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
py_run_func({ let v_distinct = v_distinct.clone(); let v_divisor = v_divisor.clone(); let v_left = v_left.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_percent = v_percent.clone(); let v_proper = v_proper.clone(); let v_rest = v_rest.clone(); let v_result = v_result.clone(); let v_right = v_right.clone(); let v_self = v_self.clone(); let v_target = v_target.clone(); let v_total = v_total.clone(); let v_value = v_value.clone(); let v_values = v_values.clone(); move || {
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_fibonacci_number"), v_str("is_harshad_number"), v_str("is_armstrong_number"), v_str("is_squarefree"), v_str("fibonacci_number"), v_str("catalan_number"), v_str("double_factorial"), v_str("primorial"), v_str("partition_count"), v_str("ratio_to_percent"), v_str("percent_of_percent"), v_str("add_fractions"), v_str("multiply_fractions")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_integer_percent5_builtin"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_pentagonal_number"), v_str("is_hexagonal_number"), v_str("is_pronic_number"), v_str("pentagonal_number"), v_str("hexagonal_number"), v_str("lucas_number"), v_str("bell_number"), v_str("derangement_count"), v_str("subtract_fractions"), v_str("divide_fractions"), v_str("compare_fractions"), v_str("percent_to_per_mille"), v_str("per_mille_to_percent"), v_str("is_heptagonal_number"), v_str("is_octagonal_number"), v_str("is_sphenic_number"), v_str("heptagonal_number"), v_str("octagonal_number"), v_str("tetrahedral_number"), v_str("lazy_caterer_number"), v_str("cake_number"), v_str("percent_to_basis_points"), v_str("basis_points_to_percent"), v_str("ratio_to_per_mille"), v_str("per_mille_to_ratio"), v_str("per_mille_to_fraction"), v_str("is_nonagonal_number"), v_str("is_decagonal_number"), v_str("is_semiprime_number"), v_str("nonagonal_number"), v_str("decagonal_number"), v_str("square_pyramidal_number"), v_str("jacobsthal_number"), v_str("pell_number"), v_str("ratio_to_basis_points"), v_str("basis_points_to_ratio"), v_str("basis_points_to_fraction"), v_str("fraction_to_per_mille"), v_str("fraction_to_basis_points"), v_str("is_hendecagonal_number"), v_str("is_dodecagonal_number"), v_str("is_practical_number"), v_str("hendecagonal_number"), v_str("dodecagonal_number"), v_str("pentagonal_pyramidal_number"), v_str("jacobsthal_lucas_number"), v_str("pell_lucas_number"), v_str("ratio_to_parts_per_million"), v_str("parts_per_million_to_ratio"), v_str("percent_to_parts_per_million"), v_str("parts_per_million_to_percent"), v_str("fraction_to_parts_per_million"), v_str("is_tridecagonal_number"), v_str("is_tetradecagonal_number"), v_str("is_smith_number"), v_str("tridecagonal_number"), v_str("tetradecagonal_number"), v_str("hexagonal_pyramidal_number"), v_str("tribonacci_number"), v_str("padovan_number"), v_str("ratio_to_parts_per_billion"), v_str("parts_per_billion_to_ratio"), v_str("percent_to_parts_per_billion"), v_str("parts_per_billion_to_percent"), v_str("fraction_to_parts_per_billion"), v_str("is_pentadecagonal_number"), v_str("is_hexadecagonal_number"), v_str("is_happy_number"), v_str("pentadecagonal_number"), v_str("hexadecagonal_number"), v_str("heptagonal_pyramidal_number"), v_str("perrin_number"), v_str("motzkin_number"), v_str("ratio_to_parts_per_trillion"), v_str("parts_per_trillion_to_ratio"), v_str("percent_to_parts_per_trillion"), v_str("parts_per_trillion_to_percent"), v_str("fraction_to_parts_per_trillion")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_integer_percent6_builtin"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("percent_to_ratio")))) {
        cell_store(&v_percent, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_number"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        signal_return(py_bin_op("/", &cell_load(&v_percent, "percent"), &v_int(100)));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("percent_point_change"), v_str("remaining_percent")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_left, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_number"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_right, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_number"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("percent_point_change")))) {
            cell_store(&v_result, py_bin_op("-", &cell_load(&v_right, "right"), &cell_load(&v_left, "left")));
        } else {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_right, "right"), &v_int(0)))) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": remaining_percent の全体に 0 は渡せません"]))], &Vec::new()));
            }
            cell_store(&v_result, py_bin_op("*", &py_bin_op("/", &py_bin_op("-", &cell_load(&v_right, "right"), &cell_load(&v_left, "left")), &cell_load(&v_right, "right")), &v_int(100)));
        }
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    cell_store(&v_value, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("値")], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("integer_log2")))) {
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(1)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": integer_log2 の値は 1 以上で書いてください"]))], &Vec::new()));
        }
        signal_return(py_bin_op("-", &py_call(&py_attr(&cell_load(&v_value, "value"), "bit_length"), &Vec::new(), &Vec::new()), &v_int(1)));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("bit_count"), v_str("bit_length"), v_str("one_bit_ratio")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_target, py_call(&py_builtin("abs"), &vec![cell_load(&v_value, "value")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("bit_count")))) {
            signal_return(py_call(&py_attr(&cell_load(&v_target, "target"), "bit_count"), &Vec::new(), &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("bit_length")))) {
            signal_return(py_call(&py_attr(&cell_load(&v_target, "target"), "bit_length"), &Vec::new(), &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_target, "target"), &v_int(0)))) {
            signal_return(v_float(0.0));
        }
        signal_return(py_bin_op("/", &py_call(&py_attr(&cell_load(&v_target, "target"), "bit_count"), &Vec::new(), &Vec::new()), &py_call(&py_attr(&cell_load(&v_target, "target"), "bit_length"), &Vec::new(), &Vec::new())));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("trailing_zeros")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": trailing_zeros に 0 は渡せません"]))], &Vec::new()));
        }
        cell_store(&v_target, py_call(&py_builtin("abs"), &vec![cell_load(&v_value, "value")], &Vec::new()));
        signal_return(py_bin_op("-", &py_call(&py_attr(&py_bin_op("&", &cell_load(&v_target, "target"), &py_unary("-", &cell_load(&v_target, "target"))), "bit_length"), &Vec::new(), &Vec::new()), &v_int(1)));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_abundant_number"), v_str("is_deficient_number"), v_str("aliquot_sum")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("aliquot_sum")))) {
            if py_truthy(&py_or(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0))), { let v_value = v_value.clone(); move || v_bool(py_compare_op(">", &py_call(&py_builtin("abs"), &vec![cell_load(&v_value, "value")], &Vec::new()), &py_bin_op("**", &v_int(10), &v_int(12)))) })) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": aliquot_sum の値は 0 でない 1000000000000 以下の整数で書いてください"]))], &Vec::new()));
            }
            cell_store(&v_target, py_call(&py_builtin("abs"), &vec![cell_load(&v_value, "value")], &Vec::new()));
            signal_return(py_bin_op("-", &py_call(&py_attr(&cell_load(&v_self, "self"), "_divisor_sum"), &vec![cell_load(&v_target, "target")], &Vec::new()), &cell_load(&v_target, "target")));
        }
        if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_value, "value"), &v_int(0)))) {
            signal_return(v_bool(false));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_value, "value"), &py_bin_op("**", &v_int(10), &v_int(12))))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の値は 1000000000000 以下で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_proper, py_bin_op("-", &py_call(&py_attr(&cell_load(&v_self, "self"), "_divisor_sum"), &vec![cell_load(&v_value, "value")], &Vec::new()), &cell_load(&v_value, "value")));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_abundant_number")))) {
            signal_return(v_bool(py_compare_op(">", &cell_load(&v_proper, "proper"), &cell_load(&v_value, "value"))));
        }
        signal_return(v_bool(py_compare_op("<", &cell_load(&v_proper, "proper"), &cell_load(&v_value, "value"))));
    }
    if py_truthy(&v_bool(!py_truthy(&{
    let t106_cmp = v_int(1);
    let mut t107_cmp_result = true;
    let t108_cmp = if t107_cmp_result { cell_load(&v_value, "value") } else { v_none() };
    if t107_cmp_result && !py_compare_op("<=", &t106_cmp, &t108_cmp) { t107_cmp_result = false; }
    let t109_cmp = if t107_cmp_result { py_bin_op("**", &v_int(10), &v_int(12)) } else { v_none() };
    if t107_cmp_result && !py_compare_op("<=", &t108_cmp, &t109_cmp) { t107_cmp_result = false; }
    v_bool(t107_cmp_result)
}))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の値は 1 から 1000000000000 までで書いてください"]))], &Vec::new()));
    }
    cell_store(&v_rest, cell_load(&v_value, "value"));
    cell_store(&v_divisor, v_int(2));
    cell_store(&v_distinct, v_int(0));
    cell_store(&v_total, v_int(0));
    while py_truthy(&v_bool(py_compare_op("<=", &py_bin_op("*", &cell_load(&v_divisor, "divisor"), &cell_load(&v_divisor, "divisor")), &cell_load(&v_rest, "rest")))) {
        let t111_code = py_run_loop_body({ let v_rest = v_rest.clone(); let v_divisor = v_divisor.clone(); let v_distinct = v_distinct.clone(); let v_total = v_total.clone(); let v_name = v_name.clone(); move || {
    if py_truthy(&v_bool(py_eq(&py_bin_op("%", &cell_load(&v_rest, "rest"), &cell_load(&v_divisor, "divisor")), &v_int(0)))) {
        cell_store(&v_distinct, py_aug_assign("+", &cell_load(&v_distinct, "distinct"), &v_int(1)));
        while py_truthy(&v_bool(py_eq(&py_bin_op("%", &cell_load(&v_rest, "rest"), &cell_load(&v_divisor, "divisor")), &v_int(0)))) {
            let t113_code = py_run_loop_body({ let v_rest = v_rest.clone(); let v_divisor = v_divisor.clone(); let v_total = v_total.clone(); let v_name = v_name.clone(); let v_distinct = v_distinct.clone(); move || {
    cell_store(&v_rest, py_aug_assign("//", &cell_load(&v_rest, "rest"), &cell_load(&v_divisor, "divisor")));
    cell_store(&v_total, py_aug_assign("+", &cell_load(&v_total, "total"), &v_int(1)));
    if py_truthy(&py_and(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("mobius_function"))), { let v_total = v_total.clone(); let v_distinct = v_distinct.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_total, "total"), &cell_load(&v_distinct, "distinct"))) })) {
        signal_return(v_int(0));
    }
} });
            if t113_code == 1 { break; }
        }
    }
    cell_store(&v_divisor, py_aug_assign("+", &cell_load(&v_divisor, "divisor"), &py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_divisor, "divisor"), &v_int(2)))), move || v_int(1), move || v_int(2))));
} });
        if t111_code == 1 { break; }
    }
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_rest, "rest"), &v_int(1)))) {
        cell_store(&v_distinct, py_aug_assign("+", &cell_load(&v_distinct, "distinct"), &v_int(1)));
        cell_store(&v_total, py_aug_assign("+", &cell_load(&v_total, "total"), &v_int(1)));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("mobius_function")))) {
        signal_return(py_cond(py_truthy(&py_bin_op("%", &cell_load(&v_distinct, "distinct"), &v_int(2))), move || py_unary("-", &v_int(1)), move || v_int(1)));
    }
    signal_return(py_cond(py_truthy(&py_bin_op("%", &cell_load(&v_total, "total"), &v_int(2))), move || py_unary("-", &v_int(1)), move || v_int(1)));
} })
}))], t1_class_vars.clone());
    g_set("_evaluator_numeric._NumericMixin", t114_class);
}
