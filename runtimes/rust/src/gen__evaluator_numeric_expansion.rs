// 📌 生成コード: src/asl/_evaluator_numeric_expansion.py から gen.py で変換（手編集しない）
#![allow(unused_variables, unused_mut, dead_code)]
use crate::*;

pub fn asl_init__evaluator_numeric_expansion() {
    g_set("_evaluator_numeric_expansion.math", py_module_of("math"));
    g_set("_evaluator_numeric_expansion.Decimal", py_attr(&py_module_of("decimal"), "Decimal"));
    g_set("_evaluator_numeric_expansion._MASK64", py_load_global(&g_get("_evaluator_common._MASK64"), "_MASK64"));
    g_set("_evaluator_numeric_expansion.AslRuntimeError", py_load_global(&g_get("_evaluator_common.AslRuntimeError"), "AslRuntimeError"));
    let t1_class_vars: std::rc::Rc<std::cell::RefCell<std::collections::HashMap<String, Value>>> = std::rc::Rc::new(std::cell::RefCell::new(std::collections::HashMap::new()));
    let t315_class = py_make_class("_NumericExpansionMixin", vec![], vec![("_integer_percent5_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t2_bound = py_bind("_integer_percent5_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t2_bound[0].clone());
let v_values = cell(t2_bound[1].clone());
let v_line = cell(t2_bound[2].clone());
let v_self = cell(self_value.clone());
let v__ = cell(v_unbound());
let v_candidate = cell(v_unbound());
let v_counts = cell(v_unbound());
let v_current = cell(v_unbound());
let v_denominator = cell(v_unbound());
let v_digits = cell(v_unbound());
let v_divisor = cell(v_unbound());
let v_factor = cell(v_unbound());
let v_first_denominator = cell(v_unbound());
let v_first_numerator = cell(v_unbound());
let v_left = cell(v_unbound());
let v_limit = cell(v_unbound());
let v_limits = cell(v_unbound());
let v_numbers = cell(v_unbound());
let v_numerator = cell(v_unbound());
let v_part = cell(v_unbound());
let v_power = cell(v_unbound());
let v_previous = cell(v_unbound());
let v_rest = cell(v_unbound());
let v_result = cell(v_unbound());
let v_right = cell(v_unbound());
let v_root = cell(v_unbound());
let v_second_denominator = cell(v_unbound());
let v_second_numerator = cell(v_unbound());
let v_total = cell(v_unbound());
let v_value = cell(v_unbound());
py_run_func({ let v__ = v__.clone(); let v_candidate = v_candidate.clone(); let v_counts = v_counts.clone(); let v_current = v_current.clone(); let v_denominator = v_denominator.clone(); let v_digits = v_digits.clone(); let v_divisor = v_divisor.clone(); let v_factor = v_factor.clone(); let v_first_denominator = v_first_denominator.clone(); let v_first_numerator = v_first_numerator.clone(); let v_left = v_left.clone(); let v_limit = v_limit.clone(); let v_limits = v_limits.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_numbers = v_numbers.clone(); let v_numerator = v_numerator.clone(); let v_part = v_part.clone(); let v_power = v_power.clone(); let v_previous = v_previous.clone(); let v_rest = v_rest.clone(); let v_result = v_result.clone(); let v_right = v_right.clone(); let v_root = v_root.clone(); let v_second_denominator = v_second_denominator.clone(); let v_second_numerator = v_second_numerator.clone(); let v_self = v_self.clone(); let v_total = v_total.clone(); let v_value = v_value.clone(); let v_values = v_values.clone(); move || {
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("ratio_to_percent"), v_str("percent_of_percent")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_left, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_number"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("ratio_to_percent")))) {
            cell_store(&v_result, py_bin_op("*", &cell_load(&v_left, "left"), &v_int(100)));
        } else {
            cell_store(&v_right, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_number"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
            cell_store(&v_result, py_bin_op("/", &py_bin_op("*", &cell_load(&v_left, "left"), &cell_load(&v_right, "right")), &v_int(100)));
        }
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("add_fractions"), v_str("multiply_fractions")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_numbers, { let v_values = v_values.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); {
    let v_index = cell(v_unbound());
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t3_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_values, "values")], &py_kwargs(vec![(Some("start"), v_int(1))])));
    loop {
        let Some(t4_item) = py_iter_next(&t3_iter) else { break; };
        let t5_unpack = py_unpack(&t4_item, 2);
        cell_store(&v_index, t5_unpack[0].clone());
        cell_store(&v_value, t5_unpack[1].clone());
        items.push(py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![cell_load(&v_value, "value"), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_string(py_fstr(&[&py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " つ目"]))], &Vec::new()));
    }
    v_list(items)
} });
        let t6_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_numbers, "numbers"), &v_int(0)), py_subscript(&cell_load(&v_numbers, "numbers"), &v_int(1))]), 2);
        cell_store(&v_first_numerator, t6_unpack[0].clone());
        cell_store(&v_first_denominator, t6_unpack[1].clone());
        let t7_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_numbers, "numbers"), &v_int(2)), py_subscript(&cell_load(&v_numbers, "numbers"), &v_int(3))]), 2);
        cell_store(&v_second_numerator, t7_unpack[0].clone());
        cell_store(&v_second_denominator, t7_unpack[1].clone());
        if py_truthy(&py_or(&v_bool(py_eq(&cell_load(&v_first_denominator, "first_denominator"), &v_int(0))), { let v_second_denominator = v_second_denominator.clone(); move || v_bool(py_eq(&cell_load(&v_second_denominator, "second_denominator"), &v_int(0))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の分母に 0 は渡せません"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("add_fractions")))) {
            cell_store(&v_numerator, py_bin_op("+", &py_bin_op("*", &cell_load(&v_first_numerator, "first_numerator"), &cell_load(&v_second_denominator, "second_denominator")), &py_bin_op("*", &cell_load(&v_second_numerator, "second_numerator"), &cell_load(&v_first_denominator, "first_denominator"))));
            cell_store(&v_denominator, py_bin_op("*", &cell_load(&v_first_denominator, "first_denominator"), &cell_load(&v_second_denominator, "second_denominator")));
        } else {
            cell_store(&v_numerator, py_bin_op("*", &cell_load(&v_first_numerator, "first_numerator"), &cell_load(&v_second_numerator, "second_numerator")));
            cell_store(&v_denominator, py_bin_op("*", &cell_load(&v_first_denominator, "first_denominator"), &cell_load(&v_second_denominator, "second_denominator")));
        }
        cell_store(&v_divisor, py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "gcd"), &vec![cell_load(&v_numerator, "numerator"), cell_load(&v_denominator, "denominator")], &Vec::new()));
        cell_store(&v_numerator, py_aug_assign("//", &cell_load(&v_numerator, "numerator"), &cell_load(&v_divisor, "divisor")));
        cell_store(&v_denominator, py_aug_assign("//", &cell_load(&v_denominator, "denominator"), &cell_load(&v_divisor, "divisor")));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_denominator, "denominator"), &v_int(0)))) {
            cell_store(&v_numerator, py_unary("-", &cell_load(&v_numerator, "numerator")));
            cell_store(&v_denominator, py_unary("-", &cell_load(&v_denominator, "denominator")));
        }
        signal_return(v_list(vec![cell_load(&v_numerator, "numerator"), cell_load(&v_denominator, "denominator")]));
    }
    cell_store(&v_value, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("値")], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_fibonacci_number")))) {
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
            signal_return(v_bool(false));
        }
        let t8_iter = py_iterate(&v_tuple(vec![py_bin_op("+", &py_bin_op("*", &py_bin_op("*", &v_int(5), &cell_load(&v_value, "value")), &cell_load(&v_value, "value")), &v_int(4)), py_bin_op("-", &py_bin_op("*", &py_bin_op("*", &v_int(5), &cell_load(&v_value, "value")), &cell_load(&v_value, "value")), &v_int(4))]));
        loop {
            let Some(t10_item) = py_iter_next(&t8_iter) else { break; };
            cell_store(&v_candidate, t10_item);
            let t11_code = py_run_loop_body({ let v_candidate = v_candidate.clone(); let v_root = v_root.clone(); move || {
    if py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_candidate, "candidate"), &v_int(0)))) {
        cell_store(&v_root, py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isqrt"), &vec![cell_load(&v_candidate, "candidate")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&py_bin_op("*", &cell_load(&v_root, "root"), &cell_load(&v_root, "root")), &cell_load(&v_candidate, "candidate")))) {
            signal_return(v_bool(true));
        }
    }
} });
            if t11_code == 1 { break; }
        }
        signal_return(v_bool(false));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_harshad_number")))) {
        if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_value, "value"), &v_int(0)))) {
            signal_return(v_bool(false));
        }
        signal_return(v_bool(py_eq(&py_bin_op("%", &cell_load(&v_value, "value"), &py_call(&py_builtin("sum"), &vec![{ let v_value = v_value.clone(); {
    let v_digit = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("str"), &vec![cell_load(&v_value, "value")], &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t12_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_digit = v_digit.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t12_pull = t12_pull.clone(); let v_value = v_value.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t13_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t13_item) = t13_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_digit, t13_item);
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
} }], &Vec::new())), &v_int(0))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_armstrong_number")))) {
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
            signal_return(v_bool(false));
        }
        cell_store(&v_digits, py_call(&py_builtin("str"), &vec![cell_load(&v_value, "value")], &Vec::new()));
        cell_store(&v_power, py_call(&py_builtin("len"), &vec![cell_load(&v_digits, "digits")], &Vec::new()));
        signal_return(v_bool(py_eq(&py_call(&py_builtin("sum"), &vec![{ let v_digits = v_digits.clone(); let v_power = v_power.clone(); {
    let v_digit = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&cell_load(&v_digits, "digits")));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t14_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_digit = v_digit.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t14_pull = t14_pull.clone(); let v_digits = v_digits.clone(); let v_power = v_power.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t15_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t15_item) = t15_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_digit, t15_item);
                return Some(py_bin_op("**", &py_call(&py_builtin("int"), &vec![cell_load(&v_digit, "digit")], &Vec::new()), &cell_load(&v_power, "power")));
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
} }], &Vec::new()), &cell_load(&v_value, "value"))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_squarefree")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0)))) {
            signal_return(v_bool(false));
        }
        if py_truthy(&v_bool(py_compare_op(">", &py_call(&py_builtin("abs"), &vec![cell_load(&v_value, "value")], &Vec::new()), &py_bin_op("**", &v_int(10), &v_int(12))))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": is_squarefree の値は絶対値が 1000000000000 以下で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_rest, py_call(&py_builtin("abs"), &vec![cell_load(&v_value, "value")], &Vec::new()));
        cell_store(&v_divisor, v_int(2));
        while py_truthy(&v_bool(py_compare_op("<=", &py_bin_op("*", &cell_load(&v_divisor, "divisor"), &cell_load(&v_divisor, "divisor")), &cell_load(&v_rest, "rest")))) {
            let t17_code = py_run_loop_body({ let v_rest = v_rest.clone(); let v_divisor = v_divisor.clone(); move || {
    if py_truthy(&v_bool(py_eq(&py_bin_op("%", &cell_load(&v_rest, "rest"), &cell_load(&v_divisor, "divisor")), &v_int(0)))) {
        cell_store(&v_rest, py_aug_assign("//", &cell_load(&v_rest, "rest"), &cell_load(&v_divisor, "divisor")));
        if py_truthy(&v_bool(py_eq(&py_bin_op("%", &cell_load(&v_rest, "rest"), &cell_load(&v_divisor, "divisor")), &v_int(0)))) {
            signal_return(v_bool(false));
        }
    }
    cell_store(&v_divisor, py_aug_assign("+", &cell_load(&v_divisor, "divisor"), &py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_divisor, "divisor"), &v_int(2)))), move || v_int(1), move || v_int(2))));
} });
            if t17_code == 1 { break; }
        }
        signal_return(v_bool(true));
    }
    cell_store(&v_limits, py_dict_literal(vec![(Some(v_str("fibonacci_number")), v_int(10000)), (Some(v_str("catalan_number")), v_int(1000)), (Some(v_str("double_factorial")), v_int(1000)), (Some(v_str("primorial")), v_int(100)), (Some(v_str("partition_count")), v_int(500))]));
    cell_store(&v_limit, py_subscript(&cell_load(&v_limits, "limits"), &cell_load(&v_name, "name")));
    if py_truthy(&v_bool(!py_truthy(&{
    let t18_cmp = v_int(0);
    let mut t19_cmp_result = true;
    let t20_cmp = if t19_cmp_result { cell_load(&v_value, "value") } else { v_none() };
    if t19_cmp_result && !py_compare_op("<=", &t18_cmp, &t20_cmp) { t19_cmp_result = false; }
    let t21_cmp = if t19_cmp_result { cell_load(&v_limit, "limit") } else { v_none() };
    if t19_cmp_result && !py_compare_op("<=", &t20_cmp, &t21_cmp) { t19_cmp_result = false; }
    v_bool(t19_cmp_result)
}))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の値は 0 から ", &py_fstr_value(&cell_load(&v_limit, "limit"), 0, ""), " までで書いてください"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("fibonacci_number")))) {
        let t22_unpack = py_unpack(&v_tuple(vec![v_int(0), v_int(1)]), 2);
        cell_store(&v_previous, t22_unpack[0].clone());
        cell_store(&v_current, t22_unpack[1].clone());
        let t23_iter = py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_value, "value")], &Vec::new()));
        loop {
            let Some(t25_item) = py_iter_next(&t23_iter) else { break; };
            cell_store(&v__, t25_item);
            let t26_code = py_run_loop_body({ let v_previous = v_previous.clone(); let v_current = v_current.clone(); move || {
    let t27_unpack = py_unpack(&v_tuple(vec![cell_load(&v_current, "current"), py_bin_op("+", &cell_load(&v_previous, "previous"), &cell_load(&v_current, "current"))]), 2);
    cell_store(&v_previous, t27_unpack[0].clone());
    cell_store(&v_current, t27_unpack[1].clone());
} });
            if t26_code == 1 { break; }
        }
        signal_return(cell_load(&v_previous, "previous"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("catalan_number")))) {
        signal_return(py_bin_op("//", &py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "comb"), &vec![py_bin_op("*", &v_int(2), &cell_load(&v_value, "value")), cell_load(&v_value, "value")], &Vec::new()), &py_bin_op("+", &cell_load(&v_value, "value"), &v_int(1))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("double_factorial")))) {
        cell_store(&v_result, v_int(1));
        let t28_iter = py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_value, "value"), v_int(1), py_unary("-", &v_int(2))], &Vec::new()));
        loop {
            let Some(t30_item) = py_iter_next(&t28_iter) else { break; };
            cell_store(&v_factor, t30_item);
            let t31_code = py_run_loop_body({ let v_result = v_result.clone(); let v_factor = v_factor.clone(); move || {
    cell_store(&v_result, py_aug_assign("*", &cell_load(&v_result, "result"), &cell_load(&v_factor, "factor")));
} });
            if t31_code == 1 { break; }
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("primorial")))) {
        cell_store(&v_result, v_int(1));
        let t32_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(2), py_bin_op("+", &cell_load(&v_value, "value"), &v_int(1))], &Vec::new()));
        loop {
            let Some(t34_item) = py_iter_next(&t32_iter) else { break; };
            cell_store(&v_candidate, t34_item);
            let t35_code = py_run_loop_body({ let v_self = v_self.clone(); let v_candidate = v_candidate.clone(); let v_result = v_result.clone(); move || {
    if py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_is_prime"), &vec![cell_load(&v_candidate, "candidate")], &Vec::new())) {
        cell_store(&v_result, py_aug_assign("*", &cell_load(&v_result, "result"), &cell_load(&v_candidate, "candidate")));
    }
} });
            if t35_code == 1 { break; }
        }
        signal_return(cell_load(&v_result, "result"));
    }
    cell_store(&v_counts, py_bin_op("*", &v_list(vec![v_int(0)]), &py_bin_op("+", &cell_load(&v_value, "value"), &v_int(1))));
    py_set_item(&cell_load(&v_counts, "counts"), &v_int(0), &v_int(1));
    let t36_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(1), py_bin_op("+", &cell_load(&v_value, "value"), &v_int(1))], &Vec::new()));
    loop {
        let Some(t38_item) = py_iter_next(&t36_iter) else { break; };
        cell_store(&v_part, t38_item);
        let t39_code = py_run_loop_body({ let v_total = v_total.clone(); let v_part = v_part.clone(); let v_value = v_value.clone(); let v_counts = v_counts.clone(); move || {
    let t40_iter = py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_part, "part"), py_bin_op("+", &cell_load(&v_value, "value"), &v_int(1))], &Vec::new()));
    loop {
        let Some(t42_item) = py_iter_next(&t40_iter) else { break; };
        cell_store(&v_total, t42_item);
        let t43_code = py_run_loop_body({ let v_counts = v_counts.clone(); let v_total = v_total.clone(); let v_part = v_part.clone(); move || {
    let t44_obj = cell_load(&v_counts, "counts");
    let t45_idx = cell_load(&v_total, "total");
    py_set_item(&t44_obj, &t45_idx, &py_aug_assign("+", &py_subscript(&t44_obj, &t45_idx), &py_subscript(&cell_load(&v_counts, "counts"), &py_bin_op("-", &cell_load(&v_total, "total"), &cell_load(&v_part, "part")))));
} });
        if t43_code == 1 { break; }
    }
} });
        if t39_code == 1 { break; }
    }
    signal_return(py_subscript(&cell_load(&v_counts, "counts"), &cell_load(&v_value, "value")));
} })
})), ("_integer_percent6_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t46_bound = py_bind("_integer_percent6_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t46_bound[0].clone());
let v_values = cell(t46_bound[1].clone());
let v_line = cell(t46_bound[2].clone());
let v_self = cell(self_value.clone());
let v__ = cell(v_unbound());
let v_count = cell(v_unbound());
let v_current = cell(v_unbound());
let v_denominator = cell(v_unbound());
let v_divisor = cell(v_unbound());
let v_first_denominator = cell(v_unbound());
let v_first_numerator = cell(v_unbound());
let v_item = cell(v_unbound());
let v_left = cell(v_unbound());
let v_limit = cell(v_unbound());
let v_limits = cell(v_unbound());
let v_next_row = cell(v_unbound());
let v_numbers = cell(v_unbound());
let v_numerator = cell(v_unbound());
let v_previous = cell(v_unbound());
let v_result = cell(v_unbound());
let v_right = cell(v_unbound());
let v_root = cell(v_unbound());
let v_row = cell(v_unbound());
let v_second_denominator = cell(v_unbound());
let v_second_numerator = cell(v_unbound());
let v_value = cell(v_unbound());
py_run_func({ let v__ = v__.clone(); let v_count = v_count.clone(); let v_current = v_current.clone(); let v_denominator = v_denominator.clone(); let v_divisor = v_divisor.clone(); let v_first_denominator = v_first_denominator.clone(); let v_first_numerator = v_first_numerator.clone(); let v_item = v_item.clone(); let v_left = v_left.clone(); let v_limit = v_limit.clone(); let v_limits = v_limits.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_next_row = v_next_row.clone(); let v_numbers = v_numbers.clone(); let v_numerator = v_numerator.clone(); let v_previous = v_previous.clone(); let v_result = v_result.clone(); let v_right = v_right.clone(); let v_root = v_root.clone(); let v_row = v_row.clone(); let v_second_denominator = v_second_denominator.clone(); let v_second_numerator = v_second_numerator.clone(); let v_self = v_self.clone(); let v_value = v_value.clone(); let v_values = v_values.clone(); move || {
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_heptagonal_number"), v_str("is_octagonal_number"), v_str("is_sphenic_number"), v_str("heptagonal_number"), v_str("octagonal_number"), v_str("tetrahedral_number"), v_str("lazy_caterer_number"), v_str("cake_number"), v_str("percent_to_basis_points"), v_str("basis_points_to_percent"), v_str("ratio_to_per_mille"), v_str("per_mille_to_ratio"), v_str("per_mille_to_fraction"), v_str("is_nonagonal_number"), v_str("is_decagonal_number"), v_str("is_semiprime_number"), v_str("nonagonal_number"), v_str("decagonal_number"), v_str("square_pyramidal_number"), v_str("jacobsthal_number"), v_str("pell_number"), v_str("ratio_to_basis_points"), v_str("basis_points_to_ratio"), v_str("basis_points_to_fraction"), v_str("fraction_to_per_mille"), v_str("fraction_to_basis_points"), v_str("is_hendecagonal_number"), v_str("is_dodecagonal_number"), v_str("is_practical_number"), v_str("hendecagonal_number"), v_str("dodecagonal_number"), v_str("pentagonal_pyramidal_number"), v_str("jacobsthal_lucas_number"), v_str("pell_lucas_number"), v_str("ratio_to_parts_per_million"), v_str("parts_per_million_to_ratio"), v_str("percent_to_parts_per_million"), v_str("parts_per_million_to_percent"), v_str("fraction_to_parts_per_million"), v_str("is_tridecagonal_number"), v_str("is_tetradecagonal_number"), v_str("is_smith_number"), v_str("tridecagonal_number"), v_str("tetradecagonal_number"), v_str("hexagonal_pyramidal_number"), v_str("tribonacci_number"), v_str("padovan_number"), v_str("ratio_to_parts_per_billion"), v_str("parts_per_billion_to_ratio"), v_str("percent_to_parts_per_billion"), v_str("parts_per_billion_to_percent"), v_str("fraction_to_parts_per_billion"), v_str("is_pentadecagonal_number"), v_str("is_hexadecagonal_number"), v_str("is_happy_number"), v_str("pentadecagonal_number"), v_str("hexadecagonal_number"), v_str("heptagonal_pyramidal_number"), v_str("perrin_number"), v_str("motzkin_number"), v_str("ratio_to_parts_per_trillion"), v_str("parts_per_trillion_to_ratio"), v_str("percent_to_parts_per_trillion"), v_str("parts_per_trillion_to_percent"), v_str("fraction_to_parts_per_trillion")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_integer_percent7_builtin"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("percent_to_per_mille"), v_str("per_mille_to_percent")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_value, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_number"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("percent_to_per_mille")))) {
            cell_store(&v_result, py_bin_op("*", &cell_load(&v_value, "value"), &v_int(10)));
        } else {
            cell_store(&v_result, py_bin_op("/", &cell_load(&v_value, "value"), &v_int(10)));
        }
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("subtract_fractions"), v_str("divide_fractions"), v_str("compare_fractions")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_numbers, { let v_values = v_values.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); {
    let v_index = cell(v_unbound());
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t47_iter = py_iterate(&py_call(&py_builtin("enumerate"), &vec![cell_load(&v_values, "values")], &py_kwargs(vec![(Some("start"), v_int(1))])));
    loop {
        let Some(t48_item) = py_iter_next(&t47_iter) else { break; };
        let t49_unpack = py_unpack(&t48_item, 2);
        cell_store(&v_index, t49_unpack[0].clone());
        cell_store(&v_value, t49_unpack[1].clone());
        items.push(py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![cell_load(&v_value, "value"), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_string(py_fstr(&[&py_fstr_value(&cell_load(&v_index, "index"), 0, ""), " つ目"]))], &Vec::new()));
    }
    v_list(items)
} });
        let t50_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_numbers, "numbers"), &v_int(0)), py_subscript(&cell_load(&v_numbers, "numbers"), &v_int(1))]), 2);
        cell_store(&v_first_numerator, t50_unpack[0].clone());
        cell_store(&v_first_denominator, t50_unpack[1].clone());
        let t51_unpack = py_unpack(&v_tuple(vec![py_subscript(&cell_load(&v_numbers, "numbers"), &v_int(2)), py_subscript(&cell_load(&v_numbers, "numbers"), &v_int(3))]), 2);
        cell_store(&v_second_numerator, t51_unpack[0].clone());
        cell_store(&v_second_denominator, t51_unpack[1].clone());
        if py_truthy(&py_or(&v_bool(py_eq(&cell_load(&v_first_denominator, "first_denominator"), &v_int(0))), { let v_second_denominator = v_second_denominator.clone(); move || v_bool(py_eq(&cell_load(&v_second_denominator, "second_denominator"), &v_int(0))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の分母に 0 は渡せません"]))], &Vec::new()));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("compare_fractions")))) {
            cell_store(&v_left, py_bin_op("*", &cell_load(&v_first_numerator, "first_numerator"), &cell_load(&v_second_denominator, "second_denominator")));
            cell_store(&v_right, py_bin_op("*", &cell_load(&v_second_numerator, "second_numerator"), &cell_load(&v_first_denominator, "first_denominator")));
            if py_truthy(&v_bool(py_compare_op("<", &py_bin_op("*", &cell_load(&v_first_denominator, "first_denominator"), &cell_load(&v_second_denominator, "second_denominator")), &v_int(0)))) {
                let t52_unpack = py_unpack(&v_tuple(vec![cell_load(&v_right, "right"), cell_load(&v_left, "left")]), 2);
                cell_store(&v_left, t52_unpack[0].clone());
                cell_store(&v_right, t52_unpack[1].clone());
            }
            if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_left, "left"), &cell_load(&v_right, "right")))) {
                signal_return(py_unary("-", &v_int(1)));
            }
            signal_return(py_cond(py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_left, "left"), &cell_load(&v_right, "right")))), move || v_int(1), move || v_int(0)));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("subtract_fractions")))) {
            cell_store(&v_numerator, py_bin_op("-", &py_bin_op("*", &cell_load(&v_first_numerator, "first_numerator"), &cell_load(&v_second_denominator, "second_denominator")), &py_bin_op("*", &cell_load(&v_second_numerator, "second_numerator"), &cell_load(&v_first_denominator, "first_denominator"))));
            cell_store(&v_denominator, py_bin_op("*", &cell_load(&v_first_denominator, "first_denominator"), &cell_load(&v_second_denominator, "second_denominator")));
        } else {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_second_numerator, "second_numerator"), &v_int(0)))) {
                py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": divide_fractions の割る分数の分子に 0 は渡せません"]))], &Vec::new()));
            }
            cell_store(&v_numerator, py_bin_op("*", &cell_load(&v_first_numerator, "first_numerator"), &cell_load(&v_second_denominator, "second_denominator")));
            cell_store(&v_denominator, py_bin_op("*", &cell_load(&v_first_denominator, "first_denominator"), &cell_load(&v_second_numerator, "second_numerator")));
        }
        cell_store(&v_divisor, py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "gcd"), &vec![cell_load(&v_numerator, "numerator"), cell_load(&v_denominator, "denominator")], &Vec::new()));
        cell_store(&v_numerator, py_aug_assign("//", &cell_load(&v_numerator, "numerator"), &cell_load(&v_divisor, "divisor")));
        cell_store(&v_denominator, py_aug_assign("//", &cell_load(&v_denominator, "denominator"), &cell_load(&v_divisor, "divisor")));
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_denominator, "denominator"), &v_int(0)))) {
            cell_store(&v_numerator, py_unary("-", &cell_load(&v_numerator, "numerator")));
            cell_store(&v_denominator, py_unary("-", &cell_load(&v_denominator, "denominator")));
        }
        signal_return(v_list(vec![cell_load(&v_numerator, "numerator"), cell_load(&v_denominator, "denominator")]));
    }
    cell_store(&v_value, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("値")], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_pentagonal_number")))) {
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
            signal_return(v_bool(false));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0)))) {
            signal_return(v_bool(true));
        }
        cell_store(&v_root, py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isqrt"), &vec![py_bin_op("+", &py_bin_op("*", &v_int(24), &cell_load(&v_value, "value")), &v_int(1))], &Vec::new()));
        signal_return(py_and(&v_bool(py_eq(&py_bin_op("*", &cell_load(&v_root, "root"), &cell_load(&v_root, "root")), &py_bin_op("+", &py_bin_op("*", &v_int(24), &cell_load(&v_value, "value")), &v_int(1)))), { let v_root = v_root.clone(); move || v_bool(py_eq(&py_bin_op("%", &cell_load(&v_root, "root"), &v_int(6)), &v_int(5))) }));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_hexagonal_number")))) {
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
            signal_return(v_bool(false));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0)))) {
            signal_return(v_bool(true));
        }
        cell_store(&v_root, py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isqrt"), &vec![py_bin_op("+", &py_bin_op("*", &v_int(8), &cell_load(&v_value, "value")), &v_int(1))], &Vec::new()));
        signal_return(py_and(&v_bool(py_eq(&py_bin_op("*", &cell_load(&v_root, "root"), &cell_load(&v_root, "root")), &py_bin_op("+", &py_bin_op("*", &v_int(8), &cell_load(&v_value, "value")), &v_int(1)))), { let v_root = v_root.clone(); move || v_bool(py_eq(&py_bin_op("%", &cell_load(&v_root, "root"), &v_int(4)), &v_int(3))) }));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_pronic_number")))) {
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
            signal_return(v_bool(false));
        }
        cell_store(&v_root, py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isqrt"), &vec![py_bin_op("+", &py_bin_op("*", &v_int(4), &cell_load(&v_value, "value")), &v_int(1))], &Vec::new()));
        signal_return(v_bool(py_eq(&py_bin_op("*", &cell_load(&v_root, "root"), &cell_load(&v_root, "root")), &py_bin_op("+", &py_bin_op("*", &v_int(4), &cell_load(&v_value, "value")), &v_int(1)))));
    }
    cell_store(&v_limits, py_dict_literal(vec![(Some(v_str("pentagonal_number")), v_int(1000000)), (Some(v_str("hexagonal_number")), v_int(1000000)), (Some(v_str("lucas_number")), v_int(10000)), (Some(v_str("bell_number")), v_int(200)), (Some(v_str("derangement_count")), v_int(1000))]));
    cell_store(&v_limit, py_subscript(&cell_load(&v_limits, "limits"), &cell_load(&v_name, "name")));
    if py_truthy(&v_bool(!py_truthy(&{
    let t53_cmp = v_int(0);
    let mut t54_cmp_result = true;
    let t55_cmp = if t54_cmp_result { cell_load(&v_value, "value") } else { v_none() };
    if t54_cmp_result && !py_compare_op("<=", &t53_cmp, &t55_cmp) { t54_cmp_result = false; }
    let t56_cmp = if t54_cmp_result { cell_load(&v_limit, "limit") } else { v_none() };
    if t54_cmp_result && !py_compare_op("<=", &t55_cmp, &t56_cmp) { t54_cmp_result = false; }
    v_bool(t54_cmp_result)
}))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の値は 0 から ", &py_fstr_value(&cell_load(&v_limit, "limit"), 0, ""), " までで書いてください"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pentagonal_number")))) {
        signal_return(py_bin_op("//", &py_bin_op("*", &cell_load(&v_value, "value"), &py_bin_op("-", &py_bin_op("*", &v_int(3), &cell_load(&v_value, "value")), &v_int(1))), &v_int(2)));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("hexagonal_number")))) {
        signal_return(py_bin_op("*", &cell_load(&v_value, "value"), &py_bin_op("-", &py_bin_op("*", &v_int(2), &cell_load(&v_value, "value")), &v_int(1))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("lucas_number")))) {
        let t57_unpack = py_unpack(&v_tuple(vec![v_int(2), v_int(1)]), 2);
        cell_store(&v_previous, t57_unpack[0].clone());
        cell_store(&v_current, t57_unpack[1].clone());
        let t58_iter = py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_value, "value")], &Vec::new()));
        loop {
            let Some(t60_item) = py_iter_next(&t58_iter) else { break; };
            cell_store(&v__, t60_item);
            let t61_code = py_run_loop_body({ let v_previous = v_previous.clone(); let v_current = v_current.clone(); move || {
    let t62_unpack = py_unpack(&v_tuple(vec![cell_load(&v_current, "current"), py_bin_op("+", &cell_load(&v_previous, "previous"), &cell_load(&v_current, "current"))]), 2);
    cell_store(&v_previous, t62_unpack[0].clone());
    cell_store(&v_current, t62_unpack[1].clone());
} });
            if t61_code == 1 { break; }
        }
        signal_return(cell_load(&v_previous, "previous"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("bell_number")))) {
        cell_store(&v_row, v_list(vec![v_int(1)]));
        let t63_iter = py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_value, "value")], &Vec::new()));
        loop {
            let Some(t65_item) = py_iter_next(&t63_iter) else { break; };
            cell_store(&v__, t65_item);
            let t66_code = py_run_loop_body({ let v_next_row = v_next_row.clone(); let v_row = v_row.clone(); let v_item = v_item.clone(); move || {
    cell_store(&v_next_row, v_list(vec![py_subscript(&cell_load(&v_row, "row"), &py_unary("-", &v_int(1)))]));
    let t67_iter = py_iterate(&cell_load(&v_row, "row"));
    loop {
        let Some(t69_item) = py_iter_next(&t67_iter) else { break; };
        cell_store(&v_item, t69_item);
        let t70_code = py_run_loop_body({ let v_next_row = v_next_row.clone(); let v_item = v_item.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_next_row, "next_row"), "append"), &vec![py_bin_op("+", &py_subscript(&cell_load(&v_next_row, "next_row"), &py_unary("-", &v_int(1))), &cell_load(&v_item, "item"))], &Vec::new());
} });
        if t70_code == 1 { break; }
    }
    cell_store(&v_row, cell_load(&v_next_row, "next_row"));
} });
            if t66_code == 1 { break; }
        }
        signal_return(py_subscript(&cell_load(&v_row, "row"), &v_int(0)));
    }
    let t71_unpack = py_unpack(&v_tuple(vec![v_int(1), v_int(0)]), 2);
    cell_store(&v_previous, t71_unpack[0].clone());
    cell_store(&v_current, t71_unpack[1].clone());
    if py_truthy(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0)))) {
        signal_return(cell_load(&v_previous, "previous"));
    }
    let t72_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(2), py_bin_op("+", &cell_load(&v_value, "value"), &v_int(1))], &Vec::new()));
    loop {
        let Some(t74_item) = py_iter_next(&t72_iter) else { break; };
        cell_store(&v_count, t74_item);
        let t75_code = py_run_loop_body({ let v_previous = v_previous.clone(); let v_current = v_current.clone(); let v_count = v_count.clone(); move || {
    let t76_unpack = py_unpack(&v_tuple(vec![cell_load(&v_current, "current"), py_bin_op("*", &py_bin_op("-", &cell_load(&v_count, "count"), &v_int(1)), &py_bin_op("+", &cell_load(&v_current, "current"), &cell_load(&v_previous, "previous")))]), 2);
    cell_store(&v_previous, t76_unpack[0].clone());
    cell_store(&v_current, t76_unpack[1].clone());
} });
        if t75_code == 1 { break; }
    }
    signal_return(cell_load(&v_current, "current"));
} })
})), ("_integer_percent7_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t77_bound = py_bind("_integer_percent7_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t77_bound[0].clone());
let v_values = cell(t77_bound[1].clone());
let v_line = cell(t77_bound[2].clone());
let v_self = cell(self_value.clone());
let v_decimal_value = cell(v_unbound());
let v_denominator = cell(v_unbound());
let v_distinct = cell(v_unbound());
let v_divisor = cell(v_unbound());
let v_limit = cell(v_unbound());
let v_limits = cell(v_unbound());
let v_numerator = cell(v_unbound());
let v_rest = cell(v_unbound());
let v_result = cell(v_unbound());
let v_root = cell(v_unbound());
let v_value = cell(v_unbound());
py_run_func({ let v_decimal_value = v_decimal_value.clone(); let v_denominator = v_denominator.clone(); let v_distinct = v_distinct.clone(); let v_divisor = v_divisor.clone(); let v_limit = v_limit.clone(); let v_limits = v_limits.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_numerator = v_numerator.clone(); let v_rest = v_rest.clone(); let v_result = v_result.clone(); let v_root = v_root.clone(); let v_self = v_self.clone(); let v_value = v_value.clone(); let v_values = v_values.clone(); move || {
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_nonagonal_number"), v_str("is_decagonal_number"), v_str("is_semiprime_number"), v_str("nonagonal_number"), v_str("decagonal_number"), v_str("square_pyramidal_number"), v_str("jacobsthal_number"), v_str("pell_number"), v_str("ratio_to_basis_points"), v_str("basis_points_to_ratio"), v_str("basis_points_to_fraction"), v_str("fraction_to_per_mille"), v_str("fraction_to_basis_points"), v_str("is_hendecagonal_number"), v_str("is_dodecagonal_number"), v_str("is_practical_number"), v_str("hendecagonal_number"), v_str("dodecagonal_number"), v_str("pentagonal_pyramidal_number"), v_str("jacobsthal_lucas_number"), v_str("pell_lucas_number"), v_str("ratio_to_parts_per_million"), v_str("parts_per_million_to_ratio"), v_str("percent_to_parts_per_million"), v_str("parts_per_million_to_percent"), v_str("fraction_to_parts_per_million"), v_str("is_tridecagonal_number"), v_str("is_tetradecagonal_number"), v_str("is_smith_number"), v_str("tridecagonal_number"), v_str("tetradecagonal_number"), v_str("hexagonal_pyramidal_number"), v_str("tribonacci_number"), v_str("padovan_number"), v_str("ratio_to_parts_per_billion"), v_str("parts_per_billion_to_ratio"), v_str("percent_to_parts_per_billion"), v_str("parts_per_billion_to_percent"), v_str("fraction_to_parts_per_billion"), v_str("is_pentadecagonal_number"), v_str("is_hexadecagonal_number"), v_str("is_happy_number"), v_str("pentadecagonal_number"), v_str("hexadecagonal_number"), v_str("heptagonal_pyramidal_number"), v_str("perrin_number"), v_str("motzkin_number"), v_str("ratio_to_parts_per_trillion"), v_str("parts_per_trillion_to_ratio"), v_str("percent_to_parts_per_trillion"), v_str("parts_per_trillion_to_percent"), v_str("fraction_to_parts_per_trillion")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_integer_percent8_builtin"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("percent_to_basis_points"), v_str("basis_points_to_percent"), v_str("ratio_to_per_mille"), v_str("per_mille_to_ratio"), v_str("per_mille_to_fraction")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_value, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_number"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("per_mille_to_fraction")))) {
            cell_store(&v_decimal_value, py_bin_op("/", &py_call(&py_load_global(&g_get("_evaluator_numeric_expansion.Decimal"), "Decimal"), &vec![py_call(&py_builtin("str"), &vec![cell_load(&v_value, "value")], &Vec::new())], &Vec::new()), &v_int(1000)));
            let t78_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_decimal_value, "decimal_value"), "as_integer_ratio"), &Vec::new(), &Vec::new()), 2);
            cell_store(&v_numerator, t78_unpack[0].clone());
            cell_store(&v_denominator, t78_unpack[1].clone());
            cell_store(&v_divisor, py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "gcd"), &vec![cell_load(&v_numerator, "numerator"), cell_load(&v_denominator, "denominator")], &Vec::new()));
            signal_return(v_list(vec![py_bin_op("//", &cell_load(&v_numerator, "numerator"), &cell_load(&v_divisor, "divisor")), py_bin_op("//", &cell_load(&v_denominator, "denominator"), &cell_load(&v_divisor, "divisor"))]));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("percent_to_basis_points")))) {
            cell_store(&v_result, py_bin_op("*", &cell_load(&v_value, "value"), &v_int(100)));
        } else {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("basis_points_to_percent")))) {
                cell_store(&v_result, py_bin_op("/", &cell_load(&v_value, "value"), &v_int(100)));
            } else {
                if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("ratio_to_per_mille")))) {
                    cell_store(&v_result, py_bin_op("*", &cell_load(&v_value, "value"), &v_int(1000)));
                } else {
                    cell_store(&v_result, py_bin_op("/", &cell_load(&v_value, "value"), &v_int(1000)));
                }
            }
        }
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    cell_store(&v_value, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("値")], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_heptagonal_number")))) {
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
            signal_return(v_bool(false));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0)))) {
            signal_return(v_bool(true));
        }
        cell_store(&v_root, py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isqrt"), &vec![py_bin_op("+", &py_bin_op("*", &v_int(40), &cell_load(&v_value, "value")), &v_int(9))], &Vec::new()));
        signal_return(py_and(&v_bool(py_eq(&py_bin_op("*", &cell_load(&v_root, "root"), &cell_load(&v_root, "root")), &py_bin_op("+", &py_bin_op("*", &v_int(40), &cell_load(&v_value, "value")), &v_int(9)))), { let v_root = v_root.clone(); move || v_bool(py_eq(&py_bin_op("%", &cell_load(&v_root, "root"), &v_int(10)), &v_int(7))) }));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_octagonal_number")))) {
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
            signal_return(v_bool(false));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0)))) {
            signal_return(v_bool(true));
        }
        cell_store(&v_root, py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isqrt"), &vec![py_bin_op("+", &py_bin_op("*", &v_int(12), &cell_load(&v_value, "value")), &v_int(4))], &Vec::new()));
        signal_return(py_and(&v_bool(py_eq(&py_bin_op("*", &cell_load(&v_root, "root"), &cell_load(&v_root, "root")), &py_bin_op("+", &py_bin_op("*", &v_int(12), &cell_load(&v_value, "value")), &v_int(4)))), { let v_root = v_root.clone(); move || v_bool(py_eq(&py_bin_op("%", &cell_load(&v_root, "root"), &v_int(6)), &v_int(4))) }));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_sphenic_number")))) {
        if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_value, "value"), &v_int(0)))) {
            signal_return(v_bool(false));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_value, "value"), &py_bin_op("**", &v_int(10), &v_int(12))))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": is_sphenic_number の値は 1000000000000 以下で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_rest, cell_load(&v_value, "value"));
        cell_store(&v_distinct, v_int(0));
        cell_store(&v_divisor, v_int(2));
        while py_truthy(&v_bool(py_compare_op("<=", &py_bin_op("*", &cell_load(&v_divisor, "divisor"), &cell_load(&v_divisor, "divisor")), &cell_load(&v_rest, "rest")))) {
            let t80_code = py_run_loop_body({ let v_rest = v_rest.clone(); let v_divisor = v_divisor.clone(); let v_distinct = v_distinct.clone(); move || {
    if py_truthy(&v_bool(py_eq(&py_bin_op("%", &cell_load(&v_rest, "rest"), &cell_load(&v_divisor, "divisor")), &v_int(0)))) {
        cell_store(&v_distinct, py_aug_assign("+", &cell_load(&v_distinct, "distinct"), &v_int(1)));
        cell_store(&v_rest, py_aug_assign("//", &cell_load(&v_rest, "rest"), &cell_load(&v_divisor, "divisor")));
        if py_truthy(&v_bool(py_eq(&py_bin_op("%", &cell_load(&v_rest, "rest"), &cell_load(&v_divisor, "divisor")), &v_int(0)))) {
            signal_return(v_bool(false));
        }
    }
    cell_store(&v_divisor, py_aug_assign("+", &cell_load(&v_divisor, "divisor"), &py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_divisor, "divisor"), &v_int(2)))), move || v_int(1), move || v_int(2))));
} });
            if t80_code == 1 { break; }
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_rest, "rest"), &v_int(1)))) {
            cell_store(&v_distinct, py_aug_assign("+", &cell_load(&v_distinct, "distinct"), &v_int(1)));
        }
        signal_return(v_bool(py_eq(&cell_load(&v_distinct, "distinct"), &v_int(3))));
    }
    cell_store(&v_limits, py_dict_literal(vec![(Some(v_str("heptagonal_number")), v_int(1000000)), (Some(v_str("octagonal_number")), v_int(1000000)), (Some(v_str("tetrahedral_number")), v_int(1000000)), (Some(v_str("lazy_caterer_number")), v_int(1000000)), (Some(v_str("cake_number")), v_int(1000000))]));
    cell_store(&v_limit, py_subscript(&cell_load(&v_limits, "limits"), &cell_load(&v_name, "name")));
    if py_truthy(&v_bool(!py_truthy(&{
    let t81_cmp = v_int(0);
    let mut t82_cmp_result = true;
    let t83_cmp = if t82_cmp_result { cell_load(&v_value, "value") } else { v_none() };
    if t82_cmp_result && !py_compare_op("<=", &t81_cmp, &t83_cmp) { t82_cmp_result = false; }
    let t84_cmp = if t82_cmp_result { cell_load(&v_limit, "limit") } else { v_none() };
    if t82_cmp_result && !py_compare_op("<=", &t83_cmp, &t84_cmp) { t82_cmp_result = false; }
    v_bool(t82_cmp_result)
}))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の値は 0 から ", &py_fstr_value(&cell_load(&v_limit, "limit"), 0, ""), " までで書いてください"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("heptagonal_number")))) {
        signal_return(py_bin_op("//", &py_bin_op("*", &cell_load(&v_value, "value"), &py_bin_op("-", &py_bin_op("*", &v_int(5), &cell_load(&v_value, "value")), &v_int(3))), &v_int(2)));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("octagonal_number")))) {
        signal_return(py_bin_op("*", &cell_load(&v_value, "value"), &py_bin_op("-", &py_bin_op("*", &v_int(3), &cell_load(&v_value, "value")), &v_int(2))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("tetrahedral_number")))) {
        signal_return(py_bin_op("//", &py_bin_op("*", &py_bin_op("*", &cell_load(&v_value, "value"), &py_bin_op("+", &cell_load(&v_value, "value"), &v_int(1))), &py_bin_op("+", &cell_load(&v_value, "value"), &v_int(2))), &v_int(6)));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("lazy_caterer_number")))) {
        signal_return(py_bin_op("+", &py_bin_op("//", &py_bin_op("*", &cell_load(&v_value, "value"), &py_bin_op("+", &cell_load(&v_value, "value"), &v_int(1))), &v_int(2)), &v_int(1)));
    }
    signal_return(py_bin_op("//", &py_bin_op("+", &py_bin_op("+", &py_bin_op("**", &cell_load(&v_value, "value"), &v_int(3)), &py_bin_op("*", &v_int(5), &cell_load(&v_value, "value"))), &v_int(6)), &v_int(6)));
} })
})), ("_integer_percent8_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t85_bound = py_bind("_integer_percent8_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t85_bound[0].clone());
let v_values = cell(t85_bound[1].clone());
let v_line = cell(t85_bound[2].clone());
let v_self = cell(self_value.clone());
let v__ = cell(v_unbound());
let v_current = cell(v_unbound());
let v_decimal_value = cell(v_unbound());
let v_denominator = cell(v_unbound());
let v_divisor = cell(v_unbound());
let v_factors = cell(v_unbound());
let v_limit = cell(v_unbound());
let v_limits = cell(v_unbound());
let v_numerator = cell(v_unbound());
let v_previous = cell(v_unbound());
let v_rest = cell(v_unbound());
let v_result = cell(v_unbound());
let v_root = cell(v_unbound());
let v_scale = cell(v_unbound());
let v_value = cell(v_unbound());
py_run_func({ let v__ = v__.clone(); let v_current = v_current.clone(); let v_decimal_value = v_decimal_value.clone(); let v_denominator = v_denominator.clone(); let v_divisor = v_divisor.clone(); let v_factors = v_factors.clone(); let v_limit = v_limit.clone(); let v_limits = v_limits.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_numerator = v_numerator.clone(); let v_previous = v_previous.clone(); let v_rest = v_rest.clone(); let v_result = v_result.clone(); let v_root = v_root.clone(); let v_scale = v_scale.clone(); let v_self = v_self.clone(); let v_value = v_value.clone(); let v_values = v_values.clone(); move || {
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_hendecagonal_number"), v_str("is_dodecagonal_number"), v_str("is_practical_number"), v_str("hendecagonal_number"), v_str("dodecagonal_number"), v_str("pentagonal_pyramidal_number"), v_str("jacobsthal_lucas_number"), v_str("pell_lucas_number"), v_str("ratio_to_parts_per_million"), v_str("parts_per_million_to_ratio"), v_str("percent_to_parts_per_million"), v_str("parts_per_million_to_percent"), v_str("fraction_to_parts_per_million"), v_str("is_tridecagonal_number"), v_str("is_tetradecagonal_number"), v_str("is_smith_number"), v_str("tridecagonal_number"), v_str("tetradecagonal_number"), v_str("hexagonal_pyramidal_number"), v_str("tribonacci_number"), v_str("padovan_number"), v_str("ratio_to_parts_per_billion"), v_str("parts_per_billion_to_ratio"), v_str("percent_to_parts_per_billion"), v_str("parts_per_billion_to_percent"), v_str("fraction_to_parts_per_billion"), v_str("is_pentadecagonal_number"), v_str("is_hexadecagonal_number"), v_str("is_happy_number"), v_str("pentadecagonal_number"), v_str("hexadecagonal_number"), v_str("heptagonal_pyramidal_number"), v_str("perrin_number"), v_str("motzkin_number"), v_str("ratio_to_parts_per_trillion"), v_str("parts_per_trillion_to_ratio"), v_str("percent_to_parts_per_trillion"), v_str("parts_per_trillion_to_percent"), v_str("fraction_to_parts_per_trillion")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_integer_percent9_builtin"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("fraction_to_per_mille"), v_str("fraction_to_basis_points")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_numerator, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_number"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_denominator, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_number"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_denominator, "denominator"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の分母に 0 は渡せません"]))], &Vec::new()));
        }
        cell_store(&v_scale, py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("fraction_to_per_mille")))), move || v_int(1000), move || v_int(10000)));
        cell_store(&v_result, py_bin_op("*", &py_bin_op("/", &cell_load(&v_numerator, "numerator"), &cell_load(&v_denominator, "denominator")), &cell_load(&v_scale, "scale")));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("ratio_to_basis_points"), v_str("basis_points_to_ratio"), v_str("basis_points_to_fraction")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_value, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_number"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("basis_points_to_fraction")))) {
            cell_store(&v_decimal_value, py_bin_op("/", &py_call(&py_load_global(&g_get("_evaluator_numeric_expansion.Decimal"), "Decimal"), &vec![py_call(&py_builtin("str"), &vec![cell_load(&v_value, "value")], &Vec::new())], &Vec::new()), &v_int(10000)));
            let t86_unpack = py_unpack(&py_call(&py_attr(&cell_load(&v_decimal_value, "decimal_value"), "as_integer_ratio"), &Vec::new(), &Vec::new()), 2);
            cell_store(&v_numerator, t86_unpack[0].clone());
            cell_store(&v_denominator, t86_unpack[1].clone());
            cell_store(&v_divisor, py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "gcd"), &vec![cell_load(&v_numerator, "numerator"), cell_load(&v_denominator, "denominator")], &Vec::new()));
            signal_return(v_list(vec![py_bin_op("//", &cell_load(&v_numerator, "numerator"), &cell_load(&v_divisor, "divisor")), py_bin_op("//", &cell_load(&v_denominator, "denominator"), &cell_load(&v_divisor, "divisor"))]));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("ratio_to_basis_points")))) {
            cell_store(&v_result, py_bin_op("*", &cell_load(&v_value, "value"), &v_int(10000)));
        } else {
            cell_store(&v_result, py_bin_op("/", &cell_load(&v_value, "value"), &v_int(10000)));
        }
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    cell_store(&v_value, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("値")], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_nonagonal_number")))) {
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
            signal_return(v_bool(false));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0)))) {
            signal_return(v_bool(true));
        }
        cell_store(&v_root, py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isqrt"), &vec![py_bin_op("+", &py_bin_op("*", &v_int(56), &cell_load(&v_value, "value")), &v_int(25))], &Vec::new()));
        signal_return(py_and(&v_bool(py_eq(&py_bin_op("*", &cell_load(&v_root, "root"), &cell_load(&v_root, "root")), &py_bin_op("+", &py_bin_op("*", &v_int(56), &cell_load(&v_value, "value")), &v_int(25)))), { let v_root = v_root.clone(); move || v_bool(py_eq(&py_bin_op("%", &py_bin_op("+", &cell_load(&v_root, "root"), &v_int(5)), &v_int(14)), &v_int(0))) }));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_decagonal_number")))) {
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
            signal_return(v_bool(false));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0)))) {
            signal_return(v_bool(true));
        }
        cell_store(&v_root, py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isqrt"), &vec![py_bin_op("+", &py_bin_op("*", &v_int(16), &cell_load(&v_value, "value")), &v_int(9))], &Vec::new()));
        signal_return(py_and(&v_bool(py_eq(&py_bin_op("*", &cell_load(&v_root, "root"), &cell_load(&v_root, "root")), &py_bin_op("+", &py_bin_op("*", &v_int(16), &cell_load(&v_value, "value")), &v_int(9)))), { let v_root = v_root.clone(); move || v_bool(py_eq(&py_bin_op("%", &py_bin_op("+", &cell_load(&v_root, "root"), &v_int(3)), &v_int(8)), &v_int(0))) }));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_semiprime_number")))) {
        if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_value, "value"), &v_int(1)))) {
            signal_return(v_bool(false));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_value, "value"), &py_bin_op("**", &v_int(10), &v_int(12))))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": is_semiprime_number の値は 1000000000000 以下で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_rest, cell_load(&v_value, "value"));
        cell_store(&v_factors, v_int(0));
        cell_store(&v_divisor, v_int(2));
        while py_truthy(&v_bool(py_compare_op("<=", &py_bin_op("*", &cell_load(&v_divisor, "divisor"), &cell_load(&v_divisor, "divisor")), &cell_load(&v_rest, "rest")))) {
            let t88_code = py_run_loop_body({ let v_rest = v_rest.clone(); let v_divisor = v_divisor.clone(); let v_factors = v_factors.clone(); move || {
    while py_truthy(&v_bool(py_eq(&py_bin_op("%", &cell_load(&v_rest, "rest"), &cell_load(&v_divisor, "divisor")), &v_int(0)))) {
        let t90_code = py_run_loop_body({ let v_factors = v_factors.clone(); let v_rest = v_rest.clone(); let v_divisor = v_divisor.clone(); move || {
    cell_store(&v_factors, py_aug_assign("+", &cell_load(&v_factors, "factors"), &v_int(1)));
    cell_store(&v_rest, py_aug_assign("//", &cell_load(&v_rest, "rest"), &cell_load(&v_divisor, "divisor")));
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_factors, "factors"), &v_int(2)))) {
        signal_return(v_bool(false));
    }
} });
        if t90_code == 1 { break; }
    }
    cell_store(&v_divisor, py_aug_assign("+", &cell_load(&v_divisor, "divisor"), &py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_divisor, "divisor"), &v_int(2)))), move || v_int(1), move || v_int(2))));
} });
            if t88_code == 1 { break; }
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_rest, "rest"), &v_int(1)))) {
            cell_store(&v_factors, py_aug_assign("+", &cell_load(&v_factors, "factors"), &v_int(1)));
        }
        signal_return(v_bool(py_eq(&cell_load(&v_factors, "factors"), &v_int(2))));
    }
    cell_store(&v_limits, py_dict_literal(vec![(Some(v_str("nonagonal_number")), v_int(1000000)), (Some(v_str("decagonal_number")), v_int(1000000)), (Some(v_str("square_pyramidal_number")), v_int(1000000)), (Some(v_str("jacobsthal_number")), v_int(10000)), (Some(v_str("pell_number")), v_int(10000))]));
    cell_store(&v_limit, py_subscript(&cell_load(&v_limits, "limits"), &cell_load(&v_name, "name")));
    if py_truthy(&v_bool(!py_truthy(&{
    let t91_cmp = v_int(0);
    let mut t92_cmp_result = true;
    let t93_cmp = if t92_cmp_result { cell_load(&v_value, "value") } else { v_none() };
    if t92_cmp_result && !py_compare_op("<=", &t91_cmp, &t93_cmp) { t92_cmp_result = false; }
    let t94_cmp = if t92_cmp_result { cell_load(&v_limit, "limit") } else { v_none() };
    if t92_cmp_result && !py_compare_op("<=", &t93_cmp, &t94_cmp) { t92_cmp_result = false; }
    v_bool(t92_cmp_result)
}))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の値は 0 から ", &py_fstr_value(&cell_load(&v_limit, "limit"), 0, ""), " までで書いてください"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("nonagonal_number")))) {
        signal_return(py_bin_op("//", &py_bin_op("*", &cell_load(&v_value, "value"), &py_bin_op("-", &py_bin_op("*", &v_int(7), &cell_load(&v_value, "value")), &v_int(5))), &v_int(2)));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("decagonal_number")))) {
        signal_return(py_bin_op("*", &cell_load(&v_value, "value"), &py_bin_op("-", &py_bin_op("*", &v_int(4), &cell_load(&v_value, "value")), &v_int(3))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("square_pyramidal_number")))) {
        signal_return(py_bin_op("//", &py_bin_op("*", &py_bin_op("*", &cell_load(&v_value, "value"), &py_bin_op("+", &cell_load(&v_value, "value"), &v_int(1))), &py_bin_op("+", &py_bin_op("*", &v_int(2), &cell_load(&v_value, "value")), &v_int(1))), &v_int(6)));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("jacobsthal_number")))) {
        let t95_unpack = py_unpack(&v_tuple(vec![v_int(0), v_int(1)]), 2);
        cell_store(&v_previous, t95_unpack[0].clone());
        cell_store(&v_current, t95_unpack[1].clone());
        let t96_iter = py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_value, "value")], &Vec::new()));
        loop {
            let Some(t98_item) = py_iter_next(&t96_iter) else { break; };
            cell_store(&v__, t98_item);
            let t99_code = py_run_loop_body({ let v_previous = v_previous.clone(); let v_current = v_current.clone(); move || {
    let t100_unpack = py_unpack(&v_tuple(vec![cell_load(&v_current, "current"), py_bin_op("+", &cell_load(&v_current, "current"), &py_bin_op("*", &v_int(2), &cell_load(&v_previous, "previous")))]), 2);
    cell_store(&v_previous, t100_unpack[0].clone());
    cell_store(&v_current, t100_unpack[1].clone());
} });
            if t99_code == 1 { break; }
        }
        signal_return(cell_load(&v_previous, "previous"));
    }
    let t101_unpack = py_unpack(&v_tuple(vec![v_int(0), v_int(1)]), 2);
    cell_store(&v_previous, t101_unpack[0].clone());
    cell_store(&v_current, t101_unpack[1].clone());
    let t102_iter = py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_value, "value")], &Vec::new()));
    loop {
        let Some(t104_item) = py_iter_next(&t102_iter) else { break; };
        cell_store(&v__, t104_item);
        let t105_code = py_run_loop_body({ let v_previous = v_previous.clone(); let v_current = v_current.clone(); move || {
    let t106_unpack = py_unpack(&v_tuple(vec![cell_load(&v_current, "current"), py_bin_op("+", &py_bin_op("*", &v_int(2), &cell_load(&v_current, "current")), &cell_load(&v_previous, "previous"))]), 2);
    cell_store(&v_previous, t106_unpack[0].clone());
    cell_store(&v_current, t106_unpack[1].clone());
} });
        if t105_code == 1 { break; }
    }
    signal_return(cell_load(&v_previous, "previous"));
} })
})), ("_integer_percent9_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t107_bound = py_bind("_integer_percent9_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t107_bound[0].clone());
let v_values = cell(t107_bound[1].clone());
let v_line = cell(t107_bound[2].clone());
let v_self = cell(self_value.clone());
let v__ = cell(v_unbound());
let v_current = cell(v_unbound());
let v_denominator = cell(v_unbound());
let v_divisor = cell(v_unbound());
let v_divisor_sum = cell(v_unbound());
let v_limit = cell(v_unbound());
let v_limits = cell(v_unbound());
let v_numerator = cell(v_unbound());
let v_power = cell(v_unbound());
let v_power_sum = cell(v_unbound());
let v_previous = cell(v_unbound());
let v_rest = cell(v_unbound());
let v_result = cell(v_unbound());
let v_root = cell(v_unbound());
let v_value = cell(v_unbound());
py_run_func({ let v__ = v__.clone(); let v_current = v_current.clone(); let v_denominator = v_denominator.clone(); let v_divisor = v_divisor.clone(); let v_divisor_sum = v_divisor_sum.clone(); let v_limit = v_limit.clone(); let v_limits = v_limits.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_numerator = v_numerator.clone(); let v_power = v_power.clone(); let v_power_sum = v_power_sum.clone(); let v_previous = v_previous.clone(); let v_rest = v_rest.clone(); let v_result = v_result.clone(); let v_root = v_root.clone(); let v_self = v_self.clone(); let v_value = v_value.clone(); let v_values = v_values.clone(); move || {
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_tridecagonal_number"), v_str("is_tetradecagonal_number"), v_str("is_smith_number"), v_str("tridecagonal_number"), v_str("tetradecagonal_number"), v_str("hexagonal_pyramidal_number"), v_str("tribonacci_number"), v_str("padovan_number"), v_str("ratio_to_parts_per_billion"), v_str("parts_per_billion_to_ratio"), v_str("percent_to_parts_per_billion"), v_str("parts_per_billion_to_percent"), v_str("fraction_to_parts_per_billion"), v_str("is_pentadecagonal_number"), v_str("is_hexadecagonal_number"), v_str("is_happy_number"), v_str("pentadecagonal_number"), v_str("hexadecagonal_number"), v_str("heptagonal_pyramidal_number"), v_str("perrin_number"), v_str("motzkin_number"), v_str("ratio_to_parts_per_trillion"), v_str("parts_per_trillion_to_ratio"), v_str("percent_to_parts_per_trillion"), v_str("parts_per_trillion_to_percent"), v_str("fraction_to_parts_per_trillion")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_integer_percent10_builtin"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("fraction_to_parts_per_million")))) {
        cell_store(&v_numerator, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_number"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_denominator, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_number"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_denominator, "denominator"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の分母に 0 は渡せません"]))], &Vec::new()));
        }
        cell_store(&v_result, py_bin_op("*", &py_bin_op("/", &cell_load(&v_numerator, "numerator"), &cell_load(&v_denominator, "denominator")), &v_int(1000000)));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("ratio_to_parts_per_million"), v_str("parts_per_million_to_ratio"), v_str("percent_to_parts_per_million"), v_str("parts_per_million_to_percent")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_value, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_number"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("ratio_to_parts_per_million")))) {
            cell_store(&v_result, py_bin_op("*", &cell_load(&v_value, "value"), &v_int(1000000)));
        } else {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("parts_per_million_to_ratio")))) {
                cell_store(&v_result, py_bin_op("/", &cell_load(&v_value, "value"), &v_int(1000000)));
            } else {
                if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("percent_to_parts_per_million")))) {
                    cell_store(&v_result, py_bin_op("*", &cell_load(&v_value, "value"), &v_int(10000)));
                } else {
                    cell_store(&v_result, py_bin_op("/", &cell_load(&v_value, "value"), &v_int(10000)));
                }
            }
        }
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    cell_store(&v_value, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("値")], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_hendecagonal_number")))) {
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
            signal_return(v_bool(false));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0)))) {
            signal_return(v_bool(true));
        }
        cell_store(&v_root, py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isqrt"), &vec![py_bin_op("+", &py_bin_op("*", &v_int(72), &cell_load(&v_value, "value")), &v_int(49))], &Vec::new()));
        signal_return(py_and(&v_bool(py_eq(&py_bin_op("*", &cell_load(&v_root, "root"), &cell_load(&v_root, "root")), &py_bin_op("+", &py_bin_op("*", &v_int(72), &cell_load(&v_value, "value")), &v_int(49)))), { let v_root = v_root.clone(); move || v_bool(py_eq(&py_bin_op("%", &py_bin_op("+", &cell_load(&v_root, "root"), &v_int(7)), &v_int(18)), &v_int(0))) }));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_dodecagonal_number")))) {
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
            signal_return(v_bool(false));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0)))) {
            signal_return(v_bool(true));
        }
        cell_store(&v_root, py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isqrt"), &vec![py_bin_op("+", &py_bin_op("*", &v_int(5), &cell_load(&v_value, "value")), &v_int(4))], &Vec::new()));
        signal_return(py_and(&v_bool(py_eq(&py_bin_op("*", &cell_load(&v_root, "root"), &cell_load(&v_root, "root")), &py_bin_op("+", &py_bin_op("*", &v_int(5), &cell_load(&v_value, "value")), &v_int(4)))), { let v_root = v_root.clone(); move || v_bool(py_eq(&py_bin_op("%", &py_bin_op("+", &cell_load(&v_root, "root"), &v_int(2)), &v_int(5)), &v_int(0))) }));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_practical_number")))) {
        if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_value, "value"), &v_int(0)))) {
            signal_return(v_bool(false));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_value, "value"), &py_bin_op("**", &v_int(10), &v_int(12))))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": is_practical_number の値は 1000000000000 以下で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_rest, cell_load(&v_value, "value"));
        cell_store(&v_divisor_sum, v_int(1));
        cell_store(&v_divisor, v_int(2));
        while py_truthy(&v_bool(py_compare_op("<=", &py_bin_op("*", &cell_load(&v_divisor, "divisor"), &cell_load(&v_divisor, "divisor")), &cell_load(&v_rest, "rest")))) {
            let t109_code = py_run_loop_body({ let v_rest = v_rest.clone(); let v_divisor = v_divisor.clone(); let v_divisor_sum = v_divisor_sum.clone(); let v_power_sum = v_power_sum.clone(); let v_power = v_power.clone(); move || {
    if py_truthy(&v_bool(py_eq(&py_bin_op("%", &cell_load(&v_rest, "rest"), &cell_load(&v_divisor, "divisor")), &v_int(0)))) {
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_divisor, "divisor"), &py_bin_op("+", &cell_load(&v_divisor_sum, "divisor_sum"), &v_int(1))))) {
            signal_return(v_bool(false));
        }
        cell_store(&v_power_sum, v_int(1));
        cell_store(&v_power, v_int(1));
        while py_truthy(&v_bool(py_eq(&py_bin_op("%", &cell_load(&v_rest, "rest"), &cell_load(&v_divisor, "divisor")), &v_int(0)))) {
            let t111_code = py_run_loop_body({ let v_rest = v_rest.clone(); let v_divisor = v_divisor.clone(); let v_power = v_power.clone(); let v_power_sum = v_power_sum.clone(); move || {
    cell_store(&v_rest, py_aug_assign("//", &cell_load(&v_rest, "rest"), &cell_load(&v_divisor, "divisor")));
    cell_store(&v_power, py_aug_assign("*", &cell_load(&v_power, "power"), &cell_load(&v_divisor, "divisor")));
    cell_store(&v_power_sum, py_aug_assign("+", &cell_load(&v_power_sum, "power_sum"), &cell_load(&v_power, "power")));
} });
            if t111_code == 1 { break; }
        }
        cell_store(&v_divisor_sum, py_aug_assign("*", &cell_load(&v_divisor_sum, "divisor_sum"), &cell_load(&v_power_sum, "power_sum")));
    }
    cell_store(&v_divisor, py_aug_assign("+", &cell_load(&v_divisor, "divisor"), &py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_divisor, "divisor"), &v_int(2)))), move || v_int(1), move || v_int(2))));
} });
            if t109_code == 1 { break; }
        }
        if py_truthy(&py_and(&v_bool(py_compare_op(">", &cell_load(&v_rest, "rest"), &v_int(1))), { let v_rest = v_rest.clone(); let v_divisor_sum = v_divisor_sum.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_rest, "rest"), &py_bin_op("+", &cell_load(&v_divisor_sum, "divisor_sum"), &v_int(1)))) })) {
            signal_return(v_bool(false));
        }
        signal_return(v_bool(true));
    }
    cell_store(&v_limits, py_dict_literal(vec![(Some(v_str("hendecagonal_number")), v_int(1000000)), (Some(v_str("dodecagonal_number")), v_int(1000000)), (Some(v_str("pentagonal_pyramidal_number")), v_int(1000000)), (Some(v_str("jacobsthal_lucas_number")), v_int(10000)), (Some(v_str("pell_lucas_number")), v_int(10000))]));
    cell_store(&v_limit, py_subscript(&cell_load(&v_limits, "limits"), &cell_load(&v_name, "name")));
    if py_truthy(&v_bool(!py_truthy(&{
    let t112_cmp = v_int(0);
    let mut t113_cmp_result = true;
    let t114_cmp = if t113_cmp_result { cell_load(&v_value, "value") } else { v_none() };
    if t113_cmp_result && !py_compare_op("<=", &t112_cmp, &t114_cmp) { t113_cmp_result = false; }
    let t115_cmp = if t113_cmp_result { cell_load(&v_limit, "limit") } else { v_none() };
    if t113_cmp_result && !py_compare_op("<=", &t114_cmp, &t115_cmp) { t113_cmp_result = false; }
    v_bool(t113_cmp_result)
}))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の値は 0 から ", &py_fstr_value(&cell_load(&v_limit, "limit"), 0, ""), " までで書いてください"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("hendecagonal_number")))) {
        signal_return(py_bin_op("//", &py_bin_op("*", &cell_load(&v_value, "value"), &py_bin_op("-", &py_bin_op("*", &v_int(9), &cell_load(&v_value, "value")), &v_int(7))), &v_int(2)));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("dodecagonal_number")))) {
        signal_return(py_bin_op("*", &cell_load(&v_value, "value"), &py_bin_op("-", &py_bin_op("*", &v_int(5), &cell_load(&v_value, "value")), &v_int(4))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pentagonal_pyramidal_number")))) {
        signal_return(py_bin_op("//", &py_bin_op("*", &py_bin_op("*", &cell_load(&v_value, "value"), &cell_load(&v_value, "value")), &py_bin_op("+", &cell_load(&v_value, "value"), &v_int(1))), &v_int(2)));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("jacobsthal_lucas_number")))) {
        let t116_unpack = py_unpack(&v_tuple(vec![v_int(2), v_int(1)]), 2);
        cell_store(&v_previous, t116_unpack[0].clone());
        cell_store(&v_current, t116_unpack[1].clone());
        let t117_iter = py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_value, "value")], &Vec::new()));
        loop {
            let Some(t119_item) = py_iter_next(&t117_iter) else { break; };
            cell_store(&v__, t119_item);
            let t120_code = py_run_loop_body({ let v_previous = v_previous.clone(); let v_current = v_current.clone(); move || {
    let t121_unpack = py_unpack(&v_tuple(vec![cell_load(&v_current, "current"), py_bin_op("+", &cell_load(&v_current, "current"), &py_bin_op("*", &v_int(2), &cell_load(&v_previous, "previous")))]), 2);
    cell_store(&v_previous, t121_unpack[0].clone());
    cell_store(&v_current, t121_unpack[1].clone());
} });
            if t120_code == 1 { break; }
        }
        signal_return(cell_load(&v_previous, "previous"));
    }
    let t122_unpack = py_unpack(&v_tuple(vec![v_int(2), v_int(2)]), 2);
    cell_store(&v_previous, t122_unpack[0].clone());
    cell_store(&v_current, t122_unpack[1].clone());
    let t123_iter = py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_value, "value")], &Vec::new()));
    loop {
        let Some(t125_item) = py_iter_next(&t123_iter) else { break; };
        cell_store(&v__, t125_item);
        let t126_code = py_run_loop_body({ let v_previous = v_previous.clone(); let v_current = v_current.clone(); move || {
    let t127_unpack = py_unpack(&v_tuple(vec![cell_load(&v_current, "current"), py_bin_op("+", &py_bin_op("*", &v_int(2), &cell_load(&v_current, "current")), &cell_load(&v_previous, "previous"))]), 2);
    cell_store(&v_previous, t127_unpack[0].clone());
    cell_store(&v_current, t127_unpack[1].clone());
} });
        if t126_code == 1 { break; }
    }
    signal_return(cell_load(&v_previous, "previous"));
} })
})), ("_integer_percent10_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t128_bound = py_bind("_integer_percent10_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t128_bound[0].clone());
let v_values = cell(t128_bound[1].clone());
let v_line = cell(t128_bound[2].clone());
let v_self = cell(self_value.clone());
let v__ = cell(v_unbound());
let v_denominator = cell(v_unbound());
let v_divisor = cell(v_unbound());
let v_factor_digit_sum = cell(v_unbound());
let v_factors = cell(v_unbound());
let v_first = cell(v_unbound());
let v_limit = cell(v_unbound());
let v_limits = cell(v_unbound());
let v_numerator = cell(v_unbound());
let v_rest = cell(v_unbound());
let v_result = cell(v_unbound());
let v_root = cell(v_unbound());
let v_second = cell(v_unbound());
let v_third = cell(v_unbound());
let v_value = cell(v_unbound());
py_run_func({ let v__ = v__.clone(); let v_denominator = v_denominator.clone(); let v_divisor = v_divisor.clone(); let v_factor_digit_sum = v_factor_digit_sum.clone(); let v_factors = v_factors.clone(); let v_first = v_first.clone(); let v_limit = v_limit.clone(); let v_limits = v_limits.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_numerator = v_numerator.clone(); let v_rest = v_rest.clone(); let v_result = v_result.clone(); let v_root = v_root.clone(); let v_second = v_second.clone(); let v_self = v_self.clone(); let v_third = v_third.clone(); let v_value = v_value.clone(); let v_values = v_values.clone(); move || {
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("is_pentadecagonal_number"), v_str("is_hexadecagonal_number"), v_str("is_happy_number"), v_str("pentadecagonal_number"), v_str("hexadecagonal_number"), v_str("heptagonal_pyramidal_number"), v_str("perrin_number"), v_str("motzkin_number"), v_str("ratio_to_parts_per_trillion"), v_str("parts_per_trillion_to_ratio"), v_str("percent_to_parts_per_trillion"), v_str("parts_per_trillion_to_percent"), v_str("fraction_to_parts_per_trillion")]), &cell_load(&v_name, "name")))) {
        signal_return(py_call(&py_attr(&cell_load(&v_self, "self"), "_integer_percent11_builtin"), &vec![cell_load(&v_name, "name"), cell_load(&v_values, "values"), cell_load(&v_line, "line")], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("fraction_to_parts_per_billion")))) {
        cell_store(&v_numerator, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_number"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_denominator, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_number"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_denominator, "denominator"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の分母に 0 は渡せません"]))], &Vec::new()));
        }
        cell_store(&v_result, py_bin_op("*", &py_bin_op("/", &cell_load(&v_numerator, "numerator"), &cell_load(&v_denominator, "denominator")), &v_int(1000000000)));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("ratio_to_parts_per_billion"), v_str("parts_per_billion_to_ratio"), v_str("percent_to_parts_per_billion"), v_str("parts_per_billion_to_percent")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_value, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_number"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("ratio_to_parts_per_billion")))) {
            cell_store(&v_result, py_bin_op("*", &cell_load(&v_value, "value"), &v_int(1000000000)));
        } else {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("parts_per_billion_to_ratio")))) {
                cell_store(&v_result, py_bin_op("/", &cell_load(&v_value, "value"), &v_int(1000000000)));
            } else {
                if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("percent_to_parts_per_billion")))) {
                    cell_store(&v_result, py_bin_op("*", &cell_load(&v_value, "value"), &v_int(10000000)));
                } else {
                    cell_store(&v_result, py_bin_op("/", &cell_load(&v_value, "value"), &v_int(10000000)));
                }
            }
        }
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    cell_store(&v_value, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("値")], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_tridecagonal_number")))) {
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
            signal_return(v_bool(false));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0)))) {
            signal_return(v_bool(true));
        }
        cell_store(&v_root, py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isqrt"), &vec![py_bin_op("+", &py_bin_op("*", &v_int(88), &cell_load(&v_value, "value")), &v_int(81))], &Vec::new()));
        signal_return(py_and(&v_bool(py_eq(&py_bin_op("*", &cell_load(&v_root, "root"), &cell_load(&v_root, "root")), &py_bin_op("+", &py_bin_op("*", &v_int(88), &cell_load(&v_value, "value")), &v_int(81)))), { let v_root = v_root.clone(); move || v_bool(py_eq(&py_bin_op("%", &py_bin_op("+", &cell_load(&v_root, "root"), &v_int(9)), &v_int(22)), &v_int(0))) }));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_tetradecagonal_number")))) {
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
            signal_return(v_bool(false));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0)))) {
            signal_return(v_bool(true));
        }
        cell_store(&v_root, py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isqrt"), &vec![py_bin_op("+", &py_bin_op("*", &v_int(24), &cell_load(&v_value, "value")), &v_int(25))], &Vec::new()));
        signal_return(py_and(&v_bool(py_eq(&py_bin_op("*", &cell_load(&v_root, "root"), &cell_load(&v_root, "root")), &py_bin_op("+", &py_bin_op("*", &v_int(24), &cell_load(&v_value, "value")), &v_int(25)))), { let v_root = v_root.clone(); move || v_bool(py_eq(&py_bin_op("%", &py_bin_op("+", &cell_load(&v_root, "root"), &v_int(5)), &v_int(12)), &v_int(0))) }));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_smith_number")))) {
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(4)))) {
            signal_return(v_bool(false));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_value, "value"), &py_bin_op("**", &v_int(10), &v_int(12))))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": is_smith_number の値は 1000000000000 以下で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_rest, cell_load(&v_value, "value"));
        cell_store(&v_factor_digit_sum, v_int(0));
        cell_store(&v_factors, v_int(0));
        cell_store(&v_divisor, v_int(2));
        while py_truthy(&v_bool(py_compare_op("<=", &py_bin_op("*", &cell_load(&v_divisor, "divisor"), &cell_load(&v_divisor, "divisor")), &cell_load(&v_rest, "rest")))) {
            let t130_code = py_run_loop_body({ let v_rest = v_rest.clone(); let v_divisor = v_divisor.clone(); let v_factors = v_factors.clone(); let v_factor_digit_sum = v_factor_digit_sum.clone(); move || {
    while py_truthy(&v_bool(py_eq(&py_bin_op("%", &cell_load(&v_rest, "rest"), &cell_load(&v_divisor, "divisor")), &v_int(0)))) {
        let t132_code = py_run_loop_body({ let v_rest = v_rest.clone(); let v_divisor = v_divisor.clone(); let v_factors = v_factors.clone(); let v_factor_digit_sum = v_factor_digit_sum.clone(); move || {
    cell_store(&v_rest, py_aug_assign("//", &cell_load(&v_rest, "rest"), &cell_load(&v_divisor, "divisor")));
    cell_store(&v_factors, py_aug_assign("+", &cell_load(&v_factors, "factors"), &v_int(1)));
    cell_store(&v_factor_digit_sum, py_aug_assign("+", &cell_load(&v_factor_digit_sum, "factor_digit_sum"), &py_call(&py_builtin("sum"), &vec![{ let v_divisor = v_divisor.clone(); {
    let v_digit = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("str"), &vec![cell_load(&v_divisor, "divisor")], &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t133_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_digit = v_digit.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t133_pull = t133_pull.clone(); let v_divisor = v_divisor.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t134_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t134_item) = t134_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_digit, t134_item);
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
} }], &Vec::new())));
} });
        if t132_code == 1 { break; }
    }
    cell_store(&v_divisor, py_aug_assign("+", &cell_load(&v_divisor, "divisor"), &py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_divisor, "divisor"), &v_int(2)))), move || v_int(1), move || v_int(2))));
} });
            if t130_code == 1 { break; }
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_rest, "rest"), &v_int(1)))) {
            cell_store(&v_factors, py_aug_assign("+", &cell_load(&v_factors, "factors"), &v_int(1)));
            cell_store(&v_factor_digit_sum, py_aug_assign("+", &cell_load(&v_factor_digit_sum, "factor_digit_sum"), &py_call(&py_builtin("sum"), &vec![{ let v_rest = v_rest.clone(); {
    let v_digit = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("str"), &vec![cell_load(&v_rest, "rest")], &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t135_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_digit = v_digit.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t135_pull = t135_pull.clone(); let v_rest = v_rest.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t136_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t136_item) = t136_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_digit, t136_item);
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
} }], &Vec::new())));
        }
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_factors, "factors"), &v_int(2)))) {
            signal_return(v_bool(false));
        }
        signal_return(v_bool(py_eq(&cell_load(&v_factor_digit_sum, "factor_digit_sum"), &py_call(&py_builtin("sum"), &vec![{ let v_value = v_value.clone(); {
    let v_digit = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("str"), &vec![cell_load(&v_value, "value")], &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t137_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_digit = v_digit.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t137_pull = t137_pull.clone(); let v_value = v_value.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t138_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t138_item) = t138_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_digit, t138_item);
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
} }], &Vec::new()))));
    }
    cell_store(&v_limits, py_dict_literal(vec![(Some(v_str("tridecagonal_number")), v_int(1000000)), (Some(v_str("tetradecagonal_number")), v_int(1000000)), (Some(v_str("hexagonal_pyramidal_number")), v_int(1000000)), (Some(v_str("tribonacci_number")), v_int(10000)), (Some(v_str("padovan_number")), v_int(10000))]));
    cell_store(&v_limit, py_subscript(&cell_load(&v_limits, "limits"), &cell_load(&v_name, "name")));
    if py_truthy(&v_bool(!py_truthy(&{
    let t139_cmp = v_int(0);
    let mut t140_cmp_result = true;
    let t141_cmp = if t140_cmp_result { cell_load(&v_value, "value") } else { v_none() };
    if t140_cmp_result && !py_compare_op("<=", &t139_cmp, &t141_cmp) { t140_cmp_result = false; }
    let t142_cmp = if t140_cmp_result { cell_load(&v_limit, "limit") } else { v_none() };
    if t140_cmp_result && !py_compare_op("<=", &t141_cmp, &t142_cmp) { t140_cmp_result = false; }
    v_bool(t140_cmp_result)
}))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の値は 0 から ", &py_fstr_value(&cell_load(&v_limit, "limit"), 0, ""), " までで書いてください"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("tridecagonal_number")))) {
        signal_return(py_bin_op("//", &py_bin_op("*", &cell_load(&v_value, "value"), &py_bin_op("-", &py_bin_op("*", &v_int(11), &cell_load(&v_value, "value")), &v_int(9))), &v_int(2)));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("tetradecagonal_number")))) {
        signal_return(py_bin_op("*", &cell_load(&v_value, "value"), &py_bin_op("-", &py_bin_op("*", &v_int(6), &cell_load(&v_value, "value")), &v_int(5))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("hexagonal_pyramidal_number")))) {
        signal_return(py_bin_op("//", &py_bin_op("*", &py_bin_op("*", &cell_load(&v_value, "value"), &py_bin_op("+", &cell_load(&v_value, "value"), &v_int(1))), &py_bin_op("-", &py_bin_op("*", &v_int(4), &cell_load(&v_value, "value")), &v_int(1))), &v_int(6)));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("tribonacci_number")))) {
        let t143_unpack = py_unpack(&v_tuple(vec![v_int(0), v_int(0), v_int(1)]), 3);
        cell_store(&v_first, t143_unpack[0].clone());
        cell_store(&v_second, t143_unpack[1].clone());
        cell_store(&v_third, t143_unpack[2].clone());
        let t144_iter = py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_value, "value")], &Vec::new()));
        loop {
            let Some(t146_item) = py_iter_next(&t144_iter) else { break; };
            cell_store(&v__, t146_item);
            let t147_code = py_run_loop_body({ let v_first = v_first.clone(); let v_second = v_second.clone(); let v_third = v_third.clone(); move || {
    let t148_unpack = py_unpack(&v_tuple(vec![cell_load(&v_second, "second"), cell_load(&v_third, "third"), py_bin_op("+", &py_bin_op("+", &cell_load(&v_first, "first"), &cell_load(&v_second, "second")), &cell_load(&v_third, "third"))]), 3);
    cell_store(&v_first, t148_unpack[0].clone());
    cell_store(&v_second, t148_unpack[1].clone());
    cell_store(&v_third, t148_unpack[2].clone());
} });
            if t147_code == 1 { break; }
        }
        signal_return(cell_load(&v_first, "first"));
    }
    let t149_unpack = py_unpack(&v_tuple(vec![v_int(1), v_int(1), v_int(1)]), 3);
    cell_store(&v_first, t149_unpack[0].clone());
    cell_store(&v_second, t149_unpack[1].clone());
    cell_store(&v_third, t149_unpack[2].clone());
    let t150_iter = py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_value, "value")], &Vec::new()));
    loop {
        let Some(t152_item) = py_iter_next(&t150_iter) else { break; };
        cell_store(&v__, t152_item);
        let t153_code = py_run_loop_body({ let v_first = v_first.clone(); let v_second = v_second.clone(); let v_third = v_third.clone(); move || {
    let t154_unpack = py_unpack(&v_tuple(vec![cell_load(&v_second, "second"), cell_load(&v_third, "third"), py_bin_op("+", &cell_load(&v_first, "first"), &cell_load(&v_second, "second"))]), 3);
    cell_store(&v_first, t154_unpack[0].clone());
    cell_store(&v_second, t154_unpack[1].clone());
    cell_store(&v_third, t154_unpack[2].clone());
} });
        if t153_code == 1 { break; }
    }
    signal_return(cell_load(&v_first, "first"));
} })
})), ("_integer_percent11_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t155_bound = py_bind("_integer_percent11_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t155_bound[0].clone());
let v_values = cell(t155_bound[1].clone());
let v_line = cell(t155_bound[2].clone());
let v_self = cell(self_value.clone());
let v__ = cell(v_unbound());
let v_current = cell(v_unbound());
let v_denominator = cell(v_unbound());
let v_first = cell(v_unbound());
let v_index = cell(v_unbound());
let v_limit = cell(v_unbound());
let v_limits = cell(v_unbound());
let v_numerator = cell(v_unbound());
let v_previous = cell(v_unbound());
let v_result = cell(v_unbound());
let v_root = cell(v_unbound());
let v_second = cell(v_unbound());
let v_seen = cell(v_unbound());
let v_third = cell(v_unbound());
let v_value = cell(v_unbound());
py_run_func({ let v__ = v__.clone(); let v_current = v_current.clone(); let v_denominator = v_denominator.clone(); let v_first = v_first.clone(); let v_index = v_index.clone(); let v_limit = v_limit.clone(); let v_limits = v_limits.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_numerator = v_numerator.clone(); let v_previous = v_previous.clone(); let v_result = v_result.clone(); let v_root = v_root.clone(); let v_second = v_second.clone(); let v_seen = v_seen.clone(); let v_self = v_self.clone(); let v_third = v_third.clone(); let v_value = v_value.clone(); let v_values = v_values.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("fraction_to_parts_per_trillion")))) {
        cell_store(&v_numerator, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_number"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_denominator, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_number"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_denominator, "denominator"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の分母に 0 は渡せません"]))], &Vec::new()));
        }
        cell_store(&v_result, py_bin_op("*", &py_bin_op("/", &cell_load(&v_numerator, "numerator"), &cell_load(&v_denominator, "denominator")), &v_int(1000000000000)));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("ratio_to_parts_per_trillion"), v_str("parts_per_trillion_to_ratio"), v_str("percent_to_parts_per_trillion"), v_str("parts_per_trillion_to_percent")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_value, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_number"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("ratio_to_parts_per_trillion")))) {
            cell_store(&v_result, py_bin_op("*", &cell_load(&v_value, "value"), &v_int(1000000000000)));
        } else {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("parts_per_trillion_to_ratio")))) {
                cell_store(&v_result, py_bin_op("/", &cell_load(&v_value, "value"), &v_int(1000000000000)));
            } else {
                if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("percent_to_parts_per_trillion")))) {
                    cell_store(&v_result, py_bin_op("*", &cell_load(&v_value, "value"), &v_int(10000000000)));
                } else {
                    cell_store(&v_result, py_bin_op("/", &cell_load(&v_value, "value"), &v_int(10000000000)));
                }
            }
        }
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    cell_store(&v_value, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("値")], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_pentadecagonal_number")))) {
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
            signal_return(v_bool(false));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0)))) {
            signal_return(v_bool(true));
        }
        cell_store(&v_root, py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isqrt"), &vec![py_bin_op("+", &py_bin_op("*", &v_int(104), &cell_load(&v_value, "value")), &v_int(121))], &Vec::new()));
        signal_return(py_and(&v_bool(py_eq(&py_bin_op("*", &cell_load(&v_root, "root"), &cell_load(&v_root, "root")), &py_bin_op("+", &py_bin_op("*", &v_int(104), &cell_load(&v_value, "value")), &v_int(121)))), { let v_root = v_root.clone(); move || v_bool(py_eq(&py_bin_op("%", &py_bin_op("+", &cell_load(&v_root, "root"), &v_int(11)), &v_int(26)), &v_int(0))) }));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_hexadecagonal_number")))) {
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
            signal_return(v_bool(false));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0)))) {
            signal_return(v_bool(true));
        }
        cell_store(&v_root, py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isqrt"), &vec![py_bin_op("+", &py_bin_op("*", &v_int(112), &cell_load(&v_value, "value")), &v_int(144))], &Vec::new()));
        signal_return(py_and(&v_bool(py_eq(&py_bin_op("*", &cell_load(&v_root, "root"), &cell_load(&v_root, "root")), &py_bin_op("+", &py_bin_op("*", &v_int(112), &cell_load(&v_value, "value")), &v_int(144)))), { let v_root = v_root.clone(); move || v_bool(py_eq(&py_bin_op("%", &py_bin_op("+", &cell_load(&v_root, "root"), &v_int(12)), &v_int(28)), &v_int(0))) }));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_happy_number")))) {
        if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_value, "value"), &v_int(0)))) {
            signal_return(v_bool(false));
        }
        cell_store(&v_seen, py_call(&py_builtin("set"), &Vec::new(), &Vec::new()));
        cell_store(&v_current, cell_load(&v_value, "value"));
        while py_truthy(&py_and(&v_bool((!py_eq(&cell_load(&v_current, "current"), &v_int(1)))), { let v_current = v_current.clone(); let v_seen = v_seen.clone(); move || v_bool((!py_contains(&cell_load(&v_seen, "seen"), &cell_load(&v_current, "current")))) })) {
            let t157_code = py_run_loop_body({ let v_seen = v_seen.clone(); let v_current = v_current.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_seen, "seen"), "add"), &vec![cell_load(&v_current, "current")], &Vec::new());
    cell_store(&v_current, py_call(&py_builtin("sum"), &vec![{ let v_current = v_current.clone(); {
    let v_digit = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("str"), &vec![cell_load(&v_current, "current")], &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t158_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_digit = v_digit.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t158_pull = t158_pull.clone(); let v_current = v_current.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t159_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t159_item) = t159_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_digit, t159_item);
                return Some(py_bin_op("*", &py_call(&py_builtin("int"), &vec![cell_load(&v_digit, "digit")], &Vec::new()), &py_call(&py_builtin("int"), &vec![cell_load(&v_digit, "digit")], &Vec::new())));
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
} });
            if t157_code == 1 { break; }
        }
        signal_return(v_bool(py_eq(&cell_load(&v_current, "current"), &v_int(1))));
    }
    cell_store(&v_limits, py_dict_literal(vec![(Some(v_str("pentadecagonal_number")), v_int(1000000)), (Some(v_str("hexadecagonal_number")), v_int(1000000)), (Some(v_str("heptagonal_pyramidal_number")), v_int(1000000)), (Some(v_str("perrin_number")), v_int(10000)), (Some(v_str("motzkin_number")), v_int(10000))]));
    cell_store(&v_limit, py_subscript(&cell_load(&v_limits, "limits"), &cell_load(&v_name, "name")));
    if py_truthy(&v_bool(!py_truthy(&{
    let t160_cmp = v_int(0);
    let mut t161_cmp_result = true;
    let t162_cmp = if t161_cmp_result { cell_load(&v_value, "value") } else { v_none() };
    if t161_cmp_result && !py_compare_op("<=", &t160_cmp, &t162_cmp) { t161_cmp_result = false; }
    let t163_cmp = if t161_cmp_result { cell_load(&v_limit, "limit") } else { v_none() };
    if t161_cmp_result && !py_compare_op("<=", &t162_cmp, &t163_cmp) { t161_cmp_result = false; }
    v_bool(t161_cmp_result)
}))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の値は 0 から ", &py_fstr_value(&cell_load(&v_limit, "limit"), 0, ""), " までで書いてください"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("pentadecagonal_number")))) {
        signal_return(py_bin_op("//", &py_bin_op("*", &cell_load(&v_value, "value"), &py_bin_op("-", &py_bin_op("*", &v_int(13), &cell_load(&v_value, "value")), &v_int(11))), &v_int(2)));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("hexadecagonal_number")))) {
        signal_return(py_bin_op("*", &cell_load(&v_value, "value"), &py_bin_op("-", &py_bin_op("*", &v_int(7), &cell_load(&v_value, "value")), &v_int(6))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("heptagonal_pyramidal_number")))) {
        signal_return(py_bin_op("//", &py_bin_op("*", &py_bin_op("*", &cell_load(&v_value, "value"), &py_bin_op("+", &cell_load(&v_value, "value"), &v_int(1))), &py_bin_op("-", &py_bin_op("*", &v_int(5), &cell_load(&v_value, "value")), &v_int(2))), &v_int(6)));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("perrin_number")))) {
        let t164_unpack = py_unpack(&v_tuple(vec![v_int(3), v_int(0), v_int(2)]), 3);
        cell_store(&v_first, t164_unpack[0].clone());
        cell_store(&v_second, t164_unpack[1].clone());
        cell_store(&v_third, t164_unpack[2].clone());
        let t165_iter = py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_value, "value")], &Vec::new()));
        loop {
            let Some(t167_item) = py_iter_next(&t165_iter) else { break; };
            cell_store(&v__, t167_item);
            let t168_code = py_run_loop_body({ let v_first = v_first.clone(); let v_second = v_second.clone(); let v_third = v_third.clone(); move || {
    let t169_unpack = py_unpack(&v_tuple(vec![cell_load(&v_second, "second"), cell_load(&v_third, "third"), py_bin_op("+", &cell_load(&v_first, "first"), &cell_load(&v_second, "second"))]), 3);
    cell_store(&v_first, t169_unpack[0].clone());
    cell_store(&v_second, t169_unpack[1].clone());
    cell_store(&v_third, t169_unpack[2].clone());
} });
            if t168_code == 1 { break; }
        }
        signal_return(cell_load(&v_first, "first"));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0)))) {
        signal_return(v_int(1));
    }
    let t170_unpack = py_unpack(&v_tuple(vec![v_int(1), v_int(1)]), 2);
    cell_store(&v_previous, t170_unpack[0].clone());
    cell_store(&v_current, t170_unpack[1].clone());
    let t171_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(1), cell_load(&v_value, "value")], &Vec::new()));
    loop {
        let Some(t173_item) = py_iter_next(&t171_iter) else { break; };
        cell_store(&v_index, t173_item);
        let t174_code = py_run_loop_body({ let v_previous = v_previous.clone(); let v_current = v_current.clone(); let v_index = v_index.clone(); move || {
    let t175_unpack = py_unpack(&v_tuple(vec![cell_load(&v_current, "current"), py_bin_op("//", &py_bin_op("+", &py_bin_op("*", &py_bin_op("+", &py_bin_op("*", &v_int(2), &cell_load(&v_index, "index")), &v_int(3)), &cell_load(&v_current, "current")), &py_bin_op("*", &py_bin_op("*", &v_int(3), &cell_load(&v_index, "index")), &cell_load(&v_previous, "previous"))), &py_bin_op("+", &cell_load(&v_index, "index"), &v_int(3)))]), 2);
    cell_store(&v_previous, t175_unpack[0].clone());
    cell_store(&v_current, t175_unpack[1].clone());
} });
        if t174_code == 1 { break; }
    }
    signal_return(cell_load(&v_current, "current"));
} })
})), ("_integer_percent14_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t176_bound = py_bind("_integer_percent14_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t176_bound[0].clone());
let v_values = cell(t176_bound[1].clone());
let v_line = cell(t176_bound[2].clone());
let v_self = cell(self_value.clone());
let v_current = cell(v_unbound());
let v_denominator = cell(v_unbound());
let v_divisor = cell(v_unbound());
let v_index = cell(v_unbound());
let v_left = cell(v_unbound());
let v_limit = cell(v_unbound());
let v_limits = cell(v_unbound());
let v_numerator = cell(v_unbound());
let v_previous = cell(v_unbound());
let v_result = cell(v_unbound());
let v_right = cell(v_unbound());
let v_root = cell(v_unbound());
let v_sequence = cell(v_unbound());
let v_square = cell(v_unbound());
let v_value = cell(v_unbound());
py_run_func({ let v_current = v_current.clone(); let v_denominator = v_denominator.clone(); let v_divisor = v_divisor.clone(); let v_index = v_index.clone(); let v_left = v_left.clone(); let v_limit = v_limit.clone(); let v_limits = v_limits.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_numerator = v_numerator.clone(); let v_previous = v_previous.clone(); let v_result = v_result.clone(); let v_right = v_right.clone(); let v_root = v_root.clone(); let v_self = v_self.clone(); let v_sequence = v_sequence.clone(); let v_square = v_square.clone(); let v_value = v_value.clone(); let v_values = v_values.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("fraction_to_parts_per_sextillion")))) {
        cell_store(&v_numerator, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_number"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_denominator, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_number"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_denominator, "denominator"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の分母に 0 は渡せません"]))], &Vec::new()));
        }
        cell_store(&v_result, py_bin_op("*", &py_bin_op("/", &cell_load(&v_numerator, "numerator"), &cell_load(&v_denominator, "denominator")), &v_int_str("1000000000000000000000")));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("ratio_to_parts_per_sextillion"), v_str("parts_per_sextillion_to_ratio"), v_str("percent_to_parts_per_sextillion"), v_str("parts_per_sextillion_to_percent")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_value, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_number"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("ratio_to_parts_per_sextillion")))) {
            cell_store(&v_result, py_bin_op("*", &cell_load(&v_value, "value"), &v_int_str("1000000000000000000000")));
        } else {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("parts_per_sextillion_to_ratio")))) {
                cell_store(&v_result, py_bin_op("/", &cell_load(&v_value, "value"), &v_int_str("1000000000000000000000")));
            } else {
                if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("percent_to_parts_per_sextillion")))) {
                    cell_store(&v_result, py_bin_op("*", &cell_load(&v_value, "value"), &v_int_str("10000000000000000000")));
                } else {
                    cell_store(&v_result, py_bin_op("/", &cell_load(&v_value, "value"), &v_int_str("10000000000000000000")));
                }
            }
        }
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    cell_store(&v_value, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("値")], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_henicosagonal_number")))) {
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
            signal_return(v_bool(false));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0)))) {
            signal_return(v_bool(true));
        }
        cell_store(&v_root, py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isqrt"), &vec![py_bin_op("+", &py_bin_op("*", &v_int(152), &cell_load(&v_value, "value")), &v_int(289))], &Vec::new()));
        signal_return(py_and(&v_bool(py_eq(&py_bin_op("*", &cell_load(&v_root, "root"), &cell_load(&v_root, "root")), &py_bin_op("+", &py_bin_op("*", &v_int(152), &cell_load(&v_value, "value")), &v_int(289)))), { let v_root = v_root.clone(); move || v_bool(py_eq(&py_bin_op("%", &py_bin_op("+", &cell_load(&v_root, "root"), &v_int(17)), &v_int(38)), &v_int(0))) }));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_docosagonal_number")))) {
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
            signal_return(v_bool(false));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0)))) {
            signal_return(v_bool(true));
        }
        cell_store(&v_root, py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isqrt"), &vec![py_bin_op("+", &py_bin_op("*", &v_int(160), &cell_load(&v_value, "value")), &v_int(324))], &Vec::new()));
        signal_return(py_and(&v_bool(py_eq(&py_bin_op("*", &cell_load(&v_root, "root"), &cell_load(&v_root, "root")), &py_bin_op("+", &py_bin_op("*", &v_int(160), &cell_load(&v_value, "value")), &v_int(324)))), { let v_root = v_root.clone(); move || v_bool(py_eq(&py_bin_op("%", &py_bin_op("+", &cell_load(&v_root, "root"), &v_int(18)), &v_int(40)), &v_int(0))) }));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_kaprekar_number")))) {
        if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_value, "value"), &v_int(0)))) {
            signal_return(v_bool(false));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(1)))) {
            signal_return(v_bool(true));
        }
        cell_store(&v_square, py_bin_op("*", &cell_load(&v_value, "value"), &cell_load(&v_value, "value")));
        cell_store(&v_divisor, v_int(10));
        while py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_divisor, "divisor"), &cell_load(&v_square, "square")))) {
            let t178_code = py_run_loop_body({ let v_left = v_left.clone(); let v_right = v_right.clone(); let v_square = v_square.clone(); let v_divisor = v_divisor.clone(); let v_value = v_value.clone(); move || {
    let t179_unpack = py_unpack(&py_call(&py_builtin("divmod"), &vec![cell_load(&v_square, "square"), cell_load(&v_divisor, "divisor")], &Vec::new()), 2);
    cell_store(&v_left, t179_unpack[0].clone());
    cell_store(&v_right, t179_unpack[1].clone());
    if py_truthy(&py_and(&v_bool(py_compare_op(">", &cell_load(&v_right, "right"), &v_int(0))), { let v_left = v_left.clone(); let v_right = v_right.clone(); let v_value = v_value.clone(); move || v_bool(py_eq(&py_bin_op("+", &cell_load(&v_left, "left"), &cell_load(&v_right, "right")), &cell_load(&v_value, "value"))) })) {
        signal_return(v_bool(true));
    }
    cell_store(&v_divisor, py_aug_assign("*", &cell_load(&v_divisor, "divisor"), &v_int(10)));
} });
            if t178_code == 1 { break; }
        }
        signal_return(v_bool(false));
    }
    cell_store(&v_limits, py_dict_literal(vec![(Some(v_str("henicosagonal_number")), v_int(1000000)), (Some(v_str("docosagonal_number")), v_int(1000000)), (Some(v_str("decagonal_pyramidal_number")), v_int(1000000)), (Some(v_str("derangement_number")), v_int(10000)), (Some(v_str("euler_up_down_number")), v_int(1000))]));
    cell_store(&v_limit, py_subscript(&cell_load(&v_limits, "limits"), &cell_load(&v_name, "name")));
    if py_truthy(&v_bool(!py_truthy(&{
    let t180_cmp = v_int(0);
    let mut t181_cmp_result = true;
    let t182_cmp = if t181_cmp_result { cell_load(&v_value, "value") } else { v_none() };
    if t181_cmp_result && !py_compare_op("<=", &t180_cmp, &t182_cmp) { t181_cmp_result = false; }
    let t183_cmp = if t181_cmp_result { cell_load(&v_limit, "limit") } else { v_none() };
    if t181_cmp_result && !py_compare_op("<=", &t182_cmp, &t183_cmp) { t181_cmp_result = false; }
    v_bool(t181_cmp_result)
}))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の値は 0 から ", &py_fstr_value(&cell_load(&v_limit, "limit"), 0, ""), " までで書いてください"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("henicosagonal_number")))) {
        signal_return(py_bin_op("//", &py_bin_op("*", &cell_load(&v_value, "value"), &py_bin_op("-", &py_bin_op("*", &v_int(19), &cell_load(&v_value, "value")), &v_int(17))), &v_int(2)));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("docosagonal_number")))) {
        signal_return(py_bin_op("*", &cell_load(&v_value, "value"), &py_bin_op("-", &py_bin_op("*", &v_int(10), &cell_load(&v_value, "value")), &v_int(9))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("decagonal_pyramidal_number")))) {
        signal_return(py_bin_op("//", &py_bin_op("*", &py_bin_op("*", &cell_load(&v_value, "value"), &py_bin_op("+", &cell_load(&v_value, "value"), &v_int(1))), &py_bin_op("-", &py_bin_op("*", &v_int(8), &cell_load(&v_value, "value")), &v_int(5))), &v_int(6)));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("derangement_number")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0)))) {
            signal_return(v_int(1));
        }
        let t184_unpack = py_unpack(&v_tuple(vec![v_int(1), v_int(0)]), 2);
        cell_store(&v_previous, t184_unpack[0].clone());
        cell_store(&v_current, t184_unpack[1].clone());
        let t185_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(2), py_bin_op("+", &cell_load(&v_value, "value"), &v_int(1))], &Vec::new()));
        loop {
            let Some(t187_item) = py_iter_next(&t185_iter) else { break; };
            cell_store(&v_index, t187_item);
            let t188_code = py_run_loop_body({ let v_previous = v_previous.clone(); let v_current = v_current.clone(); let v_index = v_index.clone(); move || {
    let t189_unpack = py_unpack(&v_tuple(vec![cell_load(&v_current, "current"), py_bin_op("*", &py_bin_op("-", &cell_load(&v_index, "index"), &v_int(1)), &py_bin_op("+", &cell_load(&v_current, "current"), &cell_load(&v_previous, "previous")))]), 2);
    cell_store(&v_previous, t189_unpack[0].clone());
    cell_store(&v_current, t189_unpack[1].clone());
} });
            if t188_code == 1 { break; }
        }
        signal_return(cell_load(&v_current, "current"));
    }
    cell_store(&v_sequence, v_list(vec![v_int(1)]));
    let t190_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(1), py_bin_op("+", &cell_load(&v_value, "value"), &v_int(1))], &Vec::new()));
    loop {
        let Some(t192_item) = py_iter_next(&t190_iter) else { break; };
        cell_store(&v_index, t192_item);
        let t193_code = py_run_loop_body({ let v_sequence = v_sequence.clone(); let v_index = v_index.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_sequence, "sequence"), "append"), &vec![py_call(&py_builtin("sum"), &vec![{ let v_index = v_index.clone(); let v_sequence = v_sequence.clone(); {
    let v_step = cell(v_unbound());
    let it0: std::rc::Rc<std::cell::RefCell<Option<Value>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let inner_active0: std::rc::Rc<std::cell::Cell<bool>> = std::rc::Rc::new(std::cell::Cell::new(false));
    *it0.borrow_mut() = Some(py_iterate(&py_call(&py_builtin("range"), &vec![v_int(0), cell_load(&v_index, "index"), v_int(2)], &Vec::new())));
    let done = std::rc::Rc::new(std::cell::Cell::new(false));
    let pull: std::rc::Rc<std::cell::RefCell<Option<std::rc::Rc<dyn Fn(usize) -> Option<Value>>>>> = std::rc::Rc::new(std::cell::RefCell::new(None));
    let t194_pull = pull.clone();
    *pull.borrow_mut() = Some(std::rc::Rc::new({ let v_step = v_step.clone(); let it0 = it0.clone(); let inner_active0 = inner_active0.clone(); let t194_pull = t194_pull.clone(); let v_index = v_index.clone(); let v_sequence = v_sequence.clone(); move |level: usize| -> Option<Value> {
        match level {
        0 => {
            loop {
                let t195_item = { let iter_value = it0.borrow().clone().unwrap(); py_iter_next(&iter_value) };
                let Some(t195_item) = t195_item else {
                    *it0.borrow_mut() = None;
                    return None;
                };
                cell_store(&v_step, t195_item);
                return Some(py_bin_op("*", &py_bin_op("*", &py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "comb"), &vec![py_bin_op("-", &cell_load(&v_index, "index"), &v_int(1)), cell_load(&v_step, "step")], &Vec::new()), &py_subscript(&cell_load(&v_sequence, "sequence"), &cell_load(&v_step, "step"))), &py_subscript(&cell_load(&v_sequence, "sequence"), &py_bin_op("-", &py_bin_op("-", &cell_load(&v_index, "index"), &v_int(1)), &cell_load(&v_step, "step")))));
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
} }], &Vec::new())], &Vec::new());
} });
        if t193_code == 1 { break; }
    }
    signal_return(py_subscript(&cell_load(&v_sequence, "sequence"), &cell_load(&v_value, "value")));
} })
})), ("_integer_percent13_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t196_bound = py_bind("_integer_percent13_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t196_bound[0].clone());
let v_values = cell(t196_bound[1].clone());
let v_line = cell(t196_bound[2].clone());
let v_self = cell(self_value.clone());
let v_denominator = cell(v_unbound());
let v_divisor = cell(v_unbound());
let v_first = cell(v_unbound());
let v_index = cell(v_unbound());
let v_limit = cell(v_unbound());
let v_limits = cell(v_unbound());
let v_numerator = cell(v_unbound());
let v_partitions = cell(v_unbound());
let v_rest = cell(v_unbound());
let v_result = cell(v_unbound());
let v_root = cell(v_unbound());
let v_second = cell(v_unbound());
let v_sequence = cell(v_unbound());
let v_sign = cell(v_unbound());
let v_step = cell(v_unbound());
let v_total = cell(v_unbound());
let v_value = cell(v_unbound());
py_run_func({ let v_denominator = v_denominator.clone(); let v_divisor = v_divisor.clone(); let v_first = v_first.clone(); let v_index = v_index.clone(); let v_limit = v_limit.clone(); let v_limits = v_limits.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_numerator = v_numerator.clone(); let v_partitions = v_partitions.clone(); let v_rest = v_rest.clone(); let v_result = v_result.clone(); let v_root = v_root.clone(); let v_second = v_second.clone(); let v_self = v_self.clone(); let v_sequence = v_sequence.clone(); let v_sign = v_sign.clone(); let v_step = v_step.clone(); let v_total = v_total.clone(); let v_value = v_value.clone(); let v_values = v_values.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("fraction_to_parts_per_quintillion")))) {
        cell_store(&v_numerator, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_number"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_denominator, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_number"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_denominator, "denominator"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の分母に 0 は渡せません"]))], &Vec::new()));
        }
        cell_store(&v_result, py_bin_op("*", &py_bin_op("/", &cell_load(&v_numerator, "numerator"), &cell_load(&v_denominator, "denominator")), &v_int(1000000000000000000)));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("ratio_to_parts_per_quintillion"), v_str("parts_per_quintillion_to_ratio"), v_str("percent_to_parts_per_quintillion"), v_str("parts_per_quintillion_to_percent")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_value, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_number"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("ratio_to_parts_per_quintillion")))) {
            cell_store(&v_result, py_bin_op("*", &cell_load(&v_value, "value"), &v_int(1000000000000000000)));
        } else {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("parts_per_quintillion_to_ratio")))) {
                cell_store(&v_result, py_bin_op("/", &cell_load(&v_value, "value"), &v_int(1000000000000000000)));
            } else {
                if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("percent_to_parts_per_quintillion")))) {
                    cell_store(&v_result, py_bin_op("*", &cell_load(&v_value, "value"), &v_int(10000000000000000)));
                } else {
                    cell_store(&v_result, py_bin_op("/", &cell_load(&v_value, "value"), &v_int(10000000000000000)));
                }
            }
        }
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    cell_store(&v_value, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("値")], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_nonadecagonal_number")))) {
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
            signal_return(v_bool(false));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0)))) {
            signal_return(v_bool(true));
        }
        cell_store(&v_root, py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isqrt"), &vec![py_bin_op("+", &py_bin_op("*", &v_int(136), &cell_load(&v_value, "value")), &v_int(225))], &Vec::new()));
        signal_return(py_and(&v_bool(py_eq(&py_bin_op("*", &cell_load(&v_root, "root"), &cell_load(&v_root, "root")), &py_bin_op("+", &py_bin_op("*", &v_int(136), &cell_load(&v_value, "value")), &v_int(225)))), { let v_root = v_root.clone(); move || v_bool(py_eq(&py_bin_op("%", &py_bin_op("+", &cell_load(&v_root, "root"), &v_int(15)), &v_int(34)), &v_int(0))) }));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_icosagonal_number")))) {
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
            signal_return(v_bool(false));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0)))) {
            signal_return(v_bool(true));
        }
        cell_store(&v_root, py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isqrt"), &vec![py_bin_op("+", &py_bin_op("*", &v_int(144), &cell_load(&v_value, "value")), &v_int(256))], &Vec::new()));
        signal_return(py_and(&v_bool(py_eq(&py_bin_op("*", &cell_load(&v_root, "root"), &cell_load(&v_root, "root")), &py_bin_op("+", &py_bin_op("*", &v_int(144), &cell_load(&v_value, "value")), &v_int(256)))), { let v_root = v_root.clone(); move || v_bool(py_eq(&py_bin_op("%", &py_bin_op("+", &cell_load(&v_root, "root"), &v_int(16)), &v_int(36)), &v_int(0))) }));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_powerful_number")))) {
        if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_value, "value"), &v_int(0)))) {
            signal_return(v_bool(false));
        }
        if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_value, "value"), &py_bin_op("**", &v_int(10), &v_int(12))))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": is_powerful_number の値は 1000000000000 以下で書いてください"]))], &Vec::new()));
        }
        cell_store(&v_rest, cell_load(&v_value, "value"));
        cell_store(&v_divisor, v_int(2));
        while py_truthy(&v_bool(py_compare_op("<=", &py_bin_op("*", &cell_load(&v_divisor, "divisor"), &cell_load(&v_divisor, "divisor")), &cell_load(&v_rest, "rest")))) {
            let t198_code = py_run_loop_body({ let v_rest = v_rest.clone(); let v_divisor = v_divisor.clone(); move || {
    if py_truthy(&v_bool(py_eq(&py_bin_op("%", &cell_load(&v_rest, "rest"), &cell_load(&v_divisor, "divisor")), &v_int(0)))) {
        cell_store(&v_rest, py_aug_assign("//", &cell_load(&v_rest, "rest"), &cell_load(&v_divisor, "divisor")));
        if py_truthy(&v_bool((!py_eq(&py_bin_op("%", &cell_load(&v_rest, "rest"), &cell_load(&v_divisor, "divisor")), &v_int(0))))) {
            signal_return(v_bool(false));
        }
        while py_truthy(&v_bool(py_eq(&py_bin_op("%", &cell_load(&v_rest, "rest"), &cell_load(&v_divisor, "divisor")), &v_int(0)))) {
            let t200_code = py_run_loop_body({ let v_rest = v_rest.clone(); let v_divisor = v_divisor.clone(); move || {
    cell_store(&v_rest, py_aug_assign("//", &cell_load(&v_rest, "rest"), &cell_load(&v_divisor, "divisor")));
} });
            if t200_code == 1 { break; }
        }
    }
    cell_store(&v_divisor, py_aug_assign("+", &cell_load(&v_divisor, "divisor"), &py_cond(py_truthy(&v_bool(py_eq(&cell_load(&v_divisor, "divisor"), &v_int(2)))), move || v_int(1), move || v_int(2))));
} });
            if t198_code == 1 { break; }
        }
        signal_return(v_bool(py_eq(&cell_load(&v_rest, "rest"), &v_int(1))));
    }
    cell_store(&v_limits, py_dict_literal(vec![(Some(v_str("nonadecagonal_number")), v_int(1000000)), (Some(v_str("icosagonal_number")), v_int(1000000)), (Some(v_str("nonagonal_pyramidal_number")), v_int(1000000)), (Some(v_str("hofstadter_q_number")), v_int(10000)), (Some(v_str("integer_partition_number")), v_int(10000))]));
    cell_store(&v_limit, py_subscript(&cell_load(&v_limits, "limits"), &cell_load(&v_name, "name")));
    if py_truthy(&v_bool(!py_truthy(&{
    let t201_cmp = v_int(0);
    let mut t202_cmp_result = true;
    let t203_cmp = if t202_cmp_result { cell_load(&v_value, "value") } else { v_none() };
    if t202_cmp_result && !py_compare_op("<=", &t201_cmp, &t203_cmp) { t202_cmp_result = false; }
    let t204_cmp = if t202_cmp_result { cell_load(&v_limit, "limit") } else { v_none() };
    if t202_cmp_result && !py_compare_op("<=", &t203_cmp, &t204_cmp) { t202_cmp_result = false; }
    v_bool(t202_cmp_result)
}))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の値は 0 から ", &py_fstr_value(&cell_load(&v_limit, "limit"), 0, ""), " までで書いてください"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("nonadecagonal_number")))) {
        signal_return(py_bin_op("//", &py_bin_op("*", &cell_load(&v_value, "value"), &py_bin_op("-", &py_bin_op("*", &v_int(17), &cell_load(&v_value, "value")), &v_int(15))), &v_int(2)));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("icosagonal_number")))) {
        signal_return(py_bin_op("*", &cell_load(&v_value, "value"), &py_bin_op("-", &py_bin_op("*", &v_int(9), &cell_load(&v_value, "value")), &v_int(8))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("nonagonal_pyramidal_number")))) {
        signal_return(py_bin_op("//", &py_bin_op("*", &py_bin_op("*", &cell_load(&v_value, "value"), &py_bin_op("+", &cell_load(&v_value, "value"), &v_int(1))), &py_bin_op("-", &py_bin_op("*", &v_int(7), &cell_load(&v_value, "value")), &v_int(4))), &v_int(6)));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("hofstadter_q_number")))) {
        if py_truthy(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0)))) {
            signal_return(v_int(0));
        }
        cell_store(&v_sequence, v_list(vec![v_int(0), v_int(1), v_int(1)]));
        let t205_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(3), py_bin_op("+", &cell_load(&v_value, "value"), &v_int(1))], &Vec::new()));
        loop {
            let Some(t207_item) = py_iter_next(&t205_iter) else { break; };
            cell_store(&v_index, t207_item);
            let t208_code = py_run_loop_body({ let v_sequence = v_sequence.clone(); let v_index = v_index.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_sequence, "sequence"), "append"), &vec![py_bin_op("+", &py_subscript(&cell_load(&v_sequence, "sequence"), &py_bin_op("-", &cell_load(&v_index, "index"), &py_subscript(&cell_load(&v_sequence, "sequence"), &py_bin_op("-", &cell_load(&v_index, "index"), &v_int(1))))), &py_subscript(&cell_load(&v_sequence, "sequence"), &py_bin_op("-", &cell_load(&v_index, "index"), &py_subscript(&cell_load(&v_sequence, "sequence"), &py_bin_op("-", &cell_load(&v_index, "index"), &v_int(2))))))], &Vec::new());
} });
            if t208_code == 1 { break; }
        }
        signal_return(py_subscript(&cell_load(&v_sequence, "sequence"), &cell_load(&v_value, "value")));
    }
    cell_store(&v_partitions, py_bin_op("*", &v_list(vec![v_int(0)]), &py_bin_op("+", &cell_load(&v_value, "value"), &v_int(1))));
    py_set_item(&cell_load(&v_partitions, "partitions"), &v_int(0), &v_int(1));
    let t209_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(1), py_bin_op("+", &cell_load(&v_value, "value"), &v_int(1))], &Vec::new()));
    loop {
        let Some(t211_item) = py_iter_next(&t209_iter) else { break; };
        cell_store(&v_total, t211_item);
        let t212_code = py_run_loop_body({ let v_result = v_result.clone(); let v_step = v_step.clone(); let v_first = v_first.clone(); let v_second = v_second.clone(); let v_total = v_total.clone(); let v_sign = v_sign.clone(); let v_partitions = v_partitions.clone(); move || {
    cell_store(&v_result, v_int(0));
    cell_store(&v_step, v_int(1));
    while py_truthy(&v_bool(true)) {
        let t214_code = py_run_loop_body({ let v_first = v_first.clone(); let v_step = v_step.clone(); let v_second = v_second.clone(); let v_total = v_total.clone(); let v_sign = v_sign.clone(); let v_result = v_result.clone(); let v_partitions = v_partitions.clone(); move || {
    cell_store(&v_first, py_bin_op("//", &py_bin_op("*", &cell_load(&v_step, "step"), &py_bin_op("-", &py_bin_op("*", &v_int(3), &cell_load(&v_step, "step")), &v_int(1))), &v_int(2)));
    cell_store(&v_second, py_bin_op("//", &py_bin_op("*", &cell_load(&v_step, "step"), &py_bin_op("+", &py_bin_op("*", &v_int(3), &cell_load(&v_step, "step")), &v_int(1))), &v_int(2)));
    if py_truthy(&py_and(&v_bool(py_compare_op(">", &cell_load(&v_first, "first"), &cell_load(&v_total, "total"))), { let v_second = v_second.clone(); let v_total = v_total.clone(); move || v_bool(py_compare_op(">", &cell_load(&v_second, "second"), &cell_load(&v_total, "total"))) })) {
        signal_break();
    }
    cell_store(&v_sign, py_cond(py_truthy(&py_bin_op("%", &cell_load(&v_step, "step"), &v_int(2))), move || v_int(1), move || py_unary("-", &v_int(1))));
    if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_first, "first"), &cell_load(&v_total, "total")))) {
        cell_store(&v_result, py_aug_assign("+", &cell_load(&v_result, "result"), &py_bin_op("*", &cell_load(&v_sign, "sign"), &py_subscript(&cell_load(&v_partitions, "partitions"), &py_bin_op("-", &cell_load(&v_total, "total"), &cell_load(&v_first, "first"))))));
    }
    if py_truthy(&v_bool(py_compare_op("<=", &cell_load(&v_second, "second"), &cell_load(&v_total, "total")))) {
        cell_store(&v_result, py_aug_assign("+", &cell_load(&v_result, "result"), &py_bin_op("*", &cell_load(&v_sign, "sign"), &py_subscript(&cell_load(&v_partitions, "partitions"), &py_bin_op("-", &cell_load(&v_total, "total"), &cell_load(&v_second, "second"))))));
    }
    cell_store(&v_step, py_aug_assign("+", &cell_load(&v_step, "step"), &v_int(1)));
} });
        if t214_code == 1 { break; }
    }
    py_set_item(&cell_load(&v_partitions, "partitions"), &cell_load(&v_total, "total"), &cell_load(&v_result, "result"));
} });
        if t212_code == 1 { break; }
    }
    signal_return(py_subscript(&cell_load(&v_partitions, "partitions"), &cell_load(&v_value, "value")));
} })
})), ("_integer_percent12_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t215_bound = py_bind("_integer_percent12_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t215_bound[0].clone());
let v_values = cell(t215_bound[1].clone());
let v_line = cell(t215_bound[2].clone());
let v_self = cell(self_value.clone());
let v__ = cell(v_unbound());
let v_candidate = cell(v_unbound());
let v_current = cell(v_unbound());
let v_denominator = cell(v_unbound());
let v_first = cell(v_unbound());
let v_limit = cell(v_unbound());
let v_limits = cell(v_unbound());
let v_numerator = cell(v_unbound());
let v_result = cell(v_unbound());
let v_root = cell(v_unbound());
let v_second = cell(v_unbound());
let v_seen = cell(v_unbound());
let v_step = cell(v_unbound());
let v_third = cell(v_unbound());
let v_value = cell(v_unbound());
py_run_func({ let v__ = v__.clone(); let v_candidate = v_candidate.clone(); let v_current = v_current.clone(); let v_denominator = v_denominator.clone(); let v_first = v_first.clone(); let v_limit = v_limit.clone(); let v_limits = v_limits.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_numerator = v_numerator.clone(); let v_result = v_result.clone(); let v_root = v_root.clone(); let v_second = v_second.clone(); let v_seen = v_seen.clone(); let v_self = v_self.clone(); let v_step = v_step.clone(); let v_third = v_third.clone(); let v_value = v_value.clone(); let v_values = v_values.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("fraction_to_parts_per_quadrillion")))) {
        cell_store(&v_numerator, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_number"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        cell_store(&v_denominator, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_number"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(1)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_denominator, "denominator"), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の分母に 0 は渡せません"]))], &Vec::new()));
        }
        cell_store(&v_result, py_bin_op("*", &py_bin_op("/", &cell_load(&v_numerator, "numerator"), &cell_load(&v_denominator, "denominator")), &v_int(1000000000000000)));
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("ratio_to_parts_per_quadrillion"), v_str("parts_per_quadrillion_to_ratio"), v_str("percent_to_parts_per_quadrillion"), v_str("parts_per_quadrillion_to_percent")]), &cell_load(&v_name, "name")))) {
        cell_store(&v_value, py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_number"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
        if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("ratio_to_parts_per_quadrillion")))) {
            cell_store(&v_result, py_bin_op("*", &cell_load(&v_value, "value"), &v_int(1000000000000000)));
        } else {
            if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("parts_per_quadrillion_to_ratio")))) {
                cell_store(&v_result, py_bin_op("/", &cell_load(&v_value, "value"), &v_int(1000000000000000)));
            } else {
                if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("percent_to_parts_per_quadrillion")))) {
                    cell_store(&v_result, py_bin_op("*", &cell_load(&v_value, "value"), &v_int(10000000000000)));
                } else {
                    cell_store(&v_result, py_bin_op("/", &cell_load(&v_value, "value"), &v_int(10000000000000)));
                }
            }
        }
        if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(cell_load(&v_result, "result"));
    }
    cell_store(&v_value, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![py_subscript(&cell_load(&v_values, "values"), &v_int(0)), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("値")], &Vec::new()));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_heptadecagonal_number")))) {
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
            signal_return(v_bool(false));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0)))) {
            signal_return(v_bool(true));
        }
        cell_store(&v_root, py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isqrt"), &vec![py_bin_op("+", &py_bin_op("*", &v_int(120), &cell_load(&v_value, "value")), &v_int(169))], &Vec::new()));
        signal_return(py_and(&v_bool(py_eq(&py_bin_op("*", &cell_load(&v_root, "root"), &cell_load(&v_root, "root")), &py_bin_op("+", &py_bin_op("*", &v_int(120), &cell_load(&v_value, "value")), &v_int(169)))), { let v_root = v_root.clone(); move || v_bool(py_eq(&py_bin_op("%", &py_bin_op("+", &cell_load(&v_root, "root"), &v_int(13)), &v_int(30)), &v_int(0))) }));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_octadecagonal_number")))) {
        if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(0)))) {
            signal_return(v_bool(false));
        }
        if py_truthy(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0)))) {
            signal_return(v_bool(true));
        }
        cell_store(&v_root, py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isqrt"), &vec![py_bin_op("+", &py_bin_op("*", &v_int(128), &cell_load(&v_value, "value")), &v_int(196))], &Vec::new()));
        signal_return(py_and(&v_bool(py_eq(&py_bin_op("*", &cell_load(&v_root, "root"), &cell_load(&v_root, "root")), &py_bin_op("+", &py_bin_op("*", &v_int(128), &cell_load(&v_value, "value")), &v_int(196)))), { let v_root = v_root.clone(); move || v_bool(py_eq(&py_bin_op("%", &py_bin_op("+", &cell_load(&v_root, "root"), &v_int(14)), &v_int(32)), &v_int(0))) }));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("is_composite_number")))) {
        signal_return(py_and(&v_bool(py_compare_op(">", &cell_load(&v_value, "value"), &v_int(1))), { let v_self = v_self.clone(); let v_value = v_value.clone(); move || v_bool(!py_truthy(&py_call(&py_attr(&cell_load(&v_self, "self"), "_is_prime"), &vec![cell_load(&v_value, "value")], &Vec::new()))) }));
    }
    cell_store(&v_limits, py_dict_literal(vec![(Some(v_str("heptadecagonal_number")), v_int(1000000)), (Some(v_str("octadecagonal_number")), v_int(1000000)), (Some(v_str("octagonal_pyramidal_number")), v_int(1000000)), (Some(v_str("narayana_number")), v_int(10000)), (Some(v_str("recaman_number")), v_int(10000))]));
    cell_store(&v_limit, py_subscript(&cell_load(&v_limits, "limits"), &cell_load(&v_name, "name")));
    if py_truthy(&v_bool(!py_truthy(&{
    let t216_cmp = v_int(0);
    let mut t217_cmp_result = true;
    let t218_cmp = if t217_cmp_result { cell_load(&v_value, "value") } else { v_none() };
    if t217_cmp_result && !py_compare_op("<=", &t216_cmp, &t218_cmp) { t217_cmp_result = false; }
    let t219_cmp = if t217_cmp_result { cell_load(&v_limit, "limit") } else { v_none() };
    if t217_cmp_result && !py_compare_op("<=", &t218_cmp, &t219_cmp) { t217_cmp_result = false; }
    v_bool(t217_cmp_result)
}))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の値は 0 から ", &py_fstr_value(&cell_load(&v_limit, "limit"), 0, ""), " までで書いてください"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("heptadecagonal_number")))) {
        signal_return(py_bin_op("//", &py_bin_op("*", &cell_load(&v_value, "value"), &py_bin_op("-", &py_bin_op("*", &v_int(15), &cell_load(&v_value, "value")), &v_int(13))), &v_int(2)));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("octadecagonal_number")))) {
        signal_return(py_bin_op("*", &cell_load(&v_value, "value"), &py_bin_op("-", &py_bin_op("*", &v_int(8), &cell_load(&v_value, "value")), &v_int(7))));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("octagonal_pyramidal_number")))) {
        signal_return(py_bin_op("//", &py_bin_op("*", &py_bin_op("*", &cell_load(&v_value, "value"), &py_bin_op("+", &cell_load(&v_value, "value"), &v_int(1))), &py_bin_op("-", &py_bin_op("*", &v_int(2), &cell_load(&v_value, "value")), &v_int(1))), &v_int(2)));
    }
    if py_truthy(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("narayana_number")))) {
        let t220_unpack = py_unpack(&v_tuple(vec![v_int(1), v_int(1), v_int(1)]), 3);
        cell_store(&v_first, t220_unpack[0].clone());
        cell_store(&v_second, t220_unpack[1].clone());
        cell_store(&v_third, t220_unpack[2].clone());
        let t221_iter = py_iterate(&py_call(&py_builtin("range"), &vec![cell_load(&v_value, "value")], &Vec::new()));
        loop {
            let Some(t223_item) = py_iter_next(&t221_iter) else { break; };
            cell_store(&v__, t223_item);
            let t224_code = py_run_loop_body({ let v_first = v_first.clone(); let v_second = v_second.clone(); let v_third = v_third.clone(); move || {
    let t225_unpack = py_unpack(&v_tuple(vec![cell_load(&v_second, "second"), cell_load(&v_third, "third"), py_bin_op("+", &cell_load(&v_first, "first"), &cell_load(&v_third, "third"))]), 3);
    cell_store(&v_first, t225_unpack[0].clone());
    cell_store(&v_second, t225_unpack[1].clone());
    cell_store(&v_third, t225_unpack[2].clone());
} });
            if t224_code == 1 { break; }
        }
        signal_return(cell_load(&v_first, "first"));
    }
    cell_store(&v_current, v_int(0));
    cell_store(&v_seen, py_set_literal(vec![v_int(0)]));
    let t226_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(1), py_bin_op("+", &cell_load(&v_value, "value"), &v_int(1))], &Vec::new()));
    loop {
        let Some(t228_item) = py_iter_next(&t226_iter) else { break; };
        cell_store(&v_step, t228_item);
        let t229_code = py_run_loop_body({ let v_candidate = v_candidate.clone(); let v_current = v_current.clone(); let v_step = v_step.clone(); let v_seen = v_seen.clone(); move || {
    cell_store(&v_candidate, py_bin_op("-", &cell_load(&v_current, "current"), &cell_load(&v_step, "step")));
    if py_truthy(&py_or(&v_bool(py_compare_op("<=", &cell_load(&v_candidate, "candidate"), &v_int(0))), { let v_candidate = v_candidate.clone(); let v_seen = v_seen.clone(); move || v_bool(py_contains(&cell_load(&v_seen, "seen"), &cell_load(&v_candidate, "candidate"))) })) {
        cell_store(&v_candidate, py_bin_op("+", &cell_load(&v_current, "current"), &cell_load(&v_step, "step")));
    }
    cell_store(&v_current, cell_load(&v_candidate, "candidate"));
    let _ = py_call(&py_attr(&cell_load(&v_seen, "seen"), "add"), &vec![cell_load(&v_current, "current")], &Vec::new());
} });
        if t229_code == 1 { break; }
    }
    signal_return(cell_load(&v_current, "current"));
} })
})), ("_divisor_sum", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t230_bound = py_bind("_divisor_sum", &["target"], vec![], &[], vec![], args, kwargs);
let v_target = cell(t230_bound[0].clone());
let v_divisor = cell(v_unbound());
let v_total = cell(v_unbound());
py_run_func({ let v_divisor = v_divisor.clone(); let v_target = v_target.clone(); let v_total = v_total.clone(); move || {
    cell_store(&v_total, v_int(0));
    cell_store(&v_divisor, v_int(1));
    while py_truthy(&v_bool(py_compare_op("<=", &py_bin_op("*", &cell_load(&v_divisor, "divisor"), &cell_load(&v_divisor, "divisor")), &cell_load(&v_target, "target")))) {
        let t232_code = py_run_loop_body({ let v_target = v_target.clone(); let v_divisor = v_divisor.clone(); let v_total = v_total.clone(); move || {
    if py_truthy(&v_bool(py_eq(&py_bin_op("%", &cell_load(&v_target, "target"), &cell_load(&v_divisor, "divisor")), &v_int(0)))) {
        cell_store(&v_total, py_aug_assign("+", &cell_load(&v_total, "total"), &cell_load(&v_divisor, "divisor")));
        if py_truthy(&v_bool((!py_eq(&py_bin_op("*", &cell_load(&v_divisor, "divisor"), &cell_load(&v_divisor, "divisor")), &cell_load(&v_target, "target"))))) {
            cell_store(&v_total, py_aug_assign("+", &cell_load(&v_total, "total"), &py_bin_op("//", &cell_load(&v_target, "target"), &cell_load(&v_divisor, "divisor"))));
        }
    }
    cell_store(&v_divisor, py_aug_assign("+", &cell_load(&v_divisor, "divisor"), &v_int(1)));
} });
        if t232_code == 1 { break; }
    }
    signal_return(cell_load(&v_total, "total"));
} })
})), ("_require_base", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t233_bound = py_bind("_require_base", &["value", "line", "name"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t233_bound[0].clone());
let v_line = cell(t233_bound[1].clone());
let v_name = cell(t233_bound[2].clone());
let v_self = cell(self_value.clone());
let v_base = cell(v_unbound());
py_run_func({ let v_base = v_base.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_self = v_self.clone(); let v_value = v_value.clone(); move || {
    cell_store(&v_base, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_integer"), &vec![cell_load(&v_value, "value"), cell_load(&v_line, "line"), cell_load(&v_name, "name"), v_str("進数")], &Vec::new()));
    if py_truthy(&v_bool(!py_truthy(&{
    let t234_cmp = v_int(2);
    let mut t235_cmp_result = true;
    let t236_cmp = if t235_cmp_result { cell_load(&v_base, "base") } else { v_none() };
    if t235_cmp_result && !py_compare_op("<=", &t234_cmp, &t236_cmp) { t235_cmp_result = false; }
    let t237_cmp = if t235_cmp_result { v_int(36) } else { v_none() };
    if t235_cmp_result && !py_compare_op("<=", &t236_cmp, &t237_cmp) { t235_cmp_result = false; }
    v_bool(t235_cmp_result)
}))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " の進数は 2 から 36 までで書いてください"]))], &Vec::new()));
    }
    signal_return(cell_load(&v_base, "base"));
} })
})), ("_digits_in_base", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t238_bound = py_bind("_digits_in_base", &["value", "base"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t238_bound[0].clone());
let v_base = cell(t238_bound[1].clone());
let v_digits = cell(v_unbound());
py_run_func({ let v_base = v_base.clone(); let v_digits = v_digits.clone(); let v_value = v_value.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0)))) {
        signal_return(v_list(vec![v_int(0)]));
    }
    cell_store(&v_digits, v_list(vec![]));
    while py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_value, "value"), &v_int(0)))) {
        let t240_code = py_run_loop_body({ let v_digits = v_digits.clone(); let v_value = v_value.clone(); let v_base = v_base.clone(); move || {
    let _ = py_call(&py_attr(&cell_load(&v_digits, "digits"), "append"), &vec![py_bin_op("%", &cell_load(&v_value, "value"), &cell_load(&v_base, "base"))], &Vec::new());
    cell_store(&v_value, py_aug_assign("//", &cell_load(&v_value, "value"), &cell_load(&v_base, "base")));
} });
        if t240_code == 1 { break; }
    }
    signal_return(py_subscript(&cell_load(&v_digits, "digits"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: v_none(), step: py_unary("-", &v_int(1)) }))));
} })
})), ("_from_base_text", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t241_bound = py_bind("_from_base_text", &["text", "base", "line"], vec![], &[], vec![], args, kwargs);
let v_text = cell(t241_bound[0].clone());
let v_base = cell(t241_bound[1].clone());
let v_line = cell(t241_bound[2].clone());
let v_body = cell(v_unbound());
let v_character = cell(v_unbound());
let v_digit = cell(v_unbound());
let v_result = cell(v_unbound());
py_run_func({ let v_base = v_base.clone(); let v_body = v_body.clone(); let v_character = v_character.clone(); let v_digit = v_digit.clone(); let v_line = v_line.clone(); let v_result = v_result.clone(); let v_text = v_text.clone(); move || {
    cell_store(&v_body, py_cond(py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("+"), v_str("-")]), &py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: v_int(1), step: v_none() })))))), { let v_text = v_text.clone(); move || py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(1), stop: v_none(), step: v_none() }))) }, { let v_text = v_text.clone(); move || cell_load(&v_text, "text") }));
    if py_truthy(&py_or(&v_bool(!py_truthy(&cell_load(&v_body, "body"))), { let v_body = v_body.clone(); move || v_bool(py_compare_op(">", &py_call(&py_builtin("len"), &vec![cell_load(&v_body, "body")], &Vec::new()), &v_int(10000))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": from_base の文字列は 1 文字から 10000 文字までの数字・英字で書いてください"]))], &Vec::new()));
    }
    cell_store(&v_result, v_int(0));
    let t242_iter = py_iterate(&cell_load(&v_body, "body"));
    loop {
        let Some(t244_item) = py_iter_next(&t242_iter) else { break; };
        cell_store(&v_character, t244_item);
        let t245_code = py_run_loop_body({ let v_character = v_character.clone(); let v_digit = v_digit.clone(); let v_base = v_base.clone(); let v_line = v_line.clone(); let v_result = v_result.clone(); move || {
    if py_truthy(&{
    let t246_cmp = v_str("0");
    let mut t247_cmp_result = true;
    let t248_cmp = if t247_cmp_result { cell_load(&v_character, "character") } else { v_none() };
    if t247_cmp_result && !py_compare_op("<=", &t246_cmp, &t248_cmp) { t247_cmp_result = false; }
    let t249_cmp = if t247_cmp_result { v_str("9") } else { v_none() };
    if t247_cmp_result && !py_compare_op("<=", &t248_cmp, &t249_cmp) { t247_cmp_result = false; }
    v_bool(t247_cmp_result)
}) {
        cell_store(&v_digit, py_bin_op("-", &py_call(&py_builtin("ord"), &vec![cell_load(&v_character, "character")], &Vec::new()), &py_call(&py_builtin("ord"), &vec![v_str("0")], &Vec::new())));
    } else {
        if py_truthy(&{
    let t250_cmp = v_str("a");
    let mut t251_cmp_result = true;
    let t252_cmp = if t251_cmp_result { cell_load(&v_character, "character") } else { v_none() };
    if t251_cmp_result && !py_compare_op("<=", &t250_cmp, &t252_cmp) { t251_cmp_result = false; }
    let t253_cmp = if t251_cmp_result { v_str("z") } else { v_none() };
    if t251_cmp_result && !py_compare_op("<=", &t252_cmp, &t253_cmp) { t251_cmp_result = false; }
    v_bool(t251_cmp_result)
}) {
            cell_store(&v_digit, py_bin_op("+", &py_bin_op("-", &py_call(&py_builtin("ord"), &vec![cell_load(&v_character, "character")], &Vec::new()), &py_call(&py_builtin("ord"), &vec![v_str("a")], &Vec::new())), &v_int(10)));
        } else {
            if py_truthy(&{
    let t254_cmp = v_str("A");
    let mut t255_cmp_result = true;
    let t256_cmp = if t255_cmp_result { cell_load(&v_character, "character") } else { v_none() };
    if t255_cmp_result && !py_compare_op("<=", &t254_cmp, &t256_cmp) { t255_cmp_result = false; }
    let t257_cmp = if t255_cmp_result { v_str("Z") } else { v_none() };
    if t255_cmp_result && !py_compare_op("<=", &t256_cmp, &t257_cmp) { t255_cmp_result = false; }
    v_bool(t255_cmp_result)
}) {
                cell_store(&v_digit, py_bin_op("+", &py_bin_op("-", &py_call(&py_builtin("ord"), &vec![cell_load(&v_character, "character")], &Vec::new()), &py_call(&py_builtin("ord"), &vec![v_str("A")], &Vec::new())), &v_int(10)));
            } else {
                cell_store(&v_digit, cell_load(&v_base, "base"));
            }
        }
    }
    if py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_digit, "digit"), &cell_load(&v_base, "base")))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": from_base の文字列に ", &py_fstr_value(&cell_load(&v_base, "base"), 0, ""), " 進数で使えない文字があります"]))], &Vec::new()));
    }
    cell_store(&v_result, py_bin_op("+", &py_bin_op("*", &cell_load(&v_result, "result"), &cell_load(&v_base, "base")), &cell_load(&v_digit, "digit")));
} });
        if t245_code == 1 { break; }
    }
    signal_return(py_cond(py_truthy(&v_bool(py_eq(&py_subscript(&cell_load(&v_text, "text"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_none(), stop: v_int(1), step: v_none() }))), &v_str("-")))), { let v_result = v_result.clone(); move || py_unary("-", &cell_load(&v_result, "result")) }, { let v_result = v_result.clone(); move || cell_load(&v_result, "result") }));
} })
})), ("_prime_count", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t258_bound = py_bind("_prime_count", &["limit"], vec![], &[], vec![], args, kwargs);
let v_limit = cell(t258_bound[0].clone());
let v_candidate = cell(v_unbound());
let v_sieve = cell(v_unbound());
let v_start = cell(v_unbound());
let v_step = cell(v_unbound());
py_run_func({ let v_candidate = v_candidate.clone(); let v_limit = v_limit.clone(); let v_sieve = v_sieve.clone(); let v_start = v_start.clone(); let v_step = v_step.clone(); move || {
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_limit, "limit"), &v_int(2)))) {
        signal_return(v_int(0));
    }
    cell_store(&v_sieve, py_bin_op("*", &py_call(&py_builtin("bytearray"), &vec![v_bytes(vec![1])], &Vec::new()), &py_bin_op("+", &cell_load(&v_limit, "limit"), &v_int(1))));
    py_set_item(&cell_load(&v_sieve, "sieve"), &Value::Slice(std::rc::Rc::new(SliceData { start: v_int(0), stop: v_int(2), step: v_none() })), &v_bytes(vec![0, 0]));
    let t259_iter = py_iterate(&py_call(&py_builtin("range"), &vec![v_int(2), py_bin_op("+", &py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isqrt"), &vec![cell_load(&v_limit, "limit")], &Vec::new()), &v_int(1))], &Vec::new()));
    loop {
        let Some(t261_item) = py_iter_next(&t259_iter) else { break; };
        cell_store(&v_candidate, t261_item);
        let t262_code = py_run_loop_body({ let v_sieve = v_sieve.clone(); let v_candidate = v_candidate.clone(); let v_step = v_step.clone(); let v_start = v_start.clone(); let v_limit = v_limit.clone(); move || {
    if py_truthy(&py_subscript(&cell_load(&v_sieve, "sieve"), &cell_load(&v_candidate, "candidate"))) {
        cell_store(&v_step, cell_load(&v_candidate, "candidate"));
        cell_store(&v_start, py_bin_op("*", &cell_load(&v_candidate, "candidate"), &cell_load(&v_candidate, "candidate")));
        py_set_item(&cell_load(&v_sieve, "sieve"), &Value::Slice(std::rc::Rc::new(SliceData { start: cell_load(&v_start, "start"), stop: py_bin_op("+", &cell_load(&v_limit, "limit"), &v_int(1)), step: cell_load(&v_step, "step") })), &py_bin_op("*", &v_bytes(vec![0]), &py_bin_op("+", &py_bin_op("//", &py_bin_op("-", &cell_load(&v_limit, "limit"), &cell_load(&v_start, "start")), &cell_load(&v_step, "step")), &v_int(1))));
    }
} });
        if t262_code == 1 { break; }
    }
    signal_return(py_call(&py_builtin("sum"), &vec![cell_load(&v_sieve, "sieve")], &Vec::new()));
} })
})), ("_integer_cbrt", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t263_bound = py_bind("_integer_cbrt", &["value"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t263_bound[0].clone());
let v_next_root = cell(v_unbound());
let v_root = cell(v_unbound());
py_run_func({ let v_next_root = v_next_root.clone(); let v_root = v_root.clone(); let v_value = v_value.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_value, "value"), &v_int(0)))) {
        signal_return(v_int(0));
    }
    cell_store(&v_root, py_bin_op("<<", &v_int(1), &py_bin_op("//", &py_bin_op("+", &py_call(&py_attr(&cell_load(&v_value, "value"), "bit_length"), &Vec::new(), &Vec::new()), &v_int(2)), &v_int(3))));
    while py_truthy(&v_bool(true)) {
        let t265_code = py_run_loop_body({ let v_next_root = v_next_root.clone(); let v_root = v_root.clone(); let v_value = v_value.clone(); move || {
    cell_store(&v_next_root, py_bin_op("//", &py_bin_op("+", &py_bin_op("*", &v_int(2), &cell_load(&v_root, "root")), &py_bin_op("//", &cell_load(&v_value, "value"), &py_bin_op("*", &cell_load(&v_root, "root"), &cell_load(&v_root, "root")))), &v_int(3)));
    if py_truthy(&v_bool(py_compare_op(">=", &cell_load(&v_next_root, "next_root"), &cell_load(&v_root, "root")))) {
        signal_return(cell_load(&v_root, "root"));
    }
    cell_store(&v_root, cell_load(&v_next_root, "next_root"));
} });
        if t265_code == 1 { break; }
    }
} })
})), ("_is_prime", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t266_bound = py_bind("_is_prime", &["value"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t266_bound[0].clone());
let v__ = cell(v_unbound());
let v_base = cell(v_unbound());
let v_odd_part = cell(v_unbound());
let v_prime = cell(v_unbound());
let v_result = cell(v_unbound());
let v_shifts = cell(v_unbound());
let v_small_primes = cell(v_unbound());
py_run_func({ let v__ = v__.clone(); let v_base = v_base.clone(); let v_odd_part = v_odd_part.clone(); let v_prime = v_prime.clone(); let v_result = v_result.clone(); let v_shifts = v_shifts.clone(); let v_small_primes = v_small_primes.clone(); let v_value = v_value.clone(); move || {
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &v_int(2)))) {
        signal_return(v_bool(false));
    }
    cell_store(&v_small_primes, v_tuple(vec![v_int(2), v_int(3), v_int(5), v_int(7), v_int(11), v_int(13), v_int(17), v_int(19), v_int(23), v_int(29), v_int(31), v_int(37)]));
    let t267_iter = py_iterate(&cell_load(&v_small_primes, "small_primes"));
    loop {
        let Some(t269_item) = py_iter_next(&t267_iter) else { break; };
        cell_store(&v_prime, t269_item);
        let t270_code = py_run_loop_body({ let v_value = v_value.clone(); let v_prime = v_prime.clone(); move || {
    if py_truthy(&v_bool(py_eq(&py_bin_op("%", &cell_load(&v_value, "value"), &cell_load(&v_prime, "prime")), &v_int(0)))) {
        signal_return(v_bool(py_eq(&cell_load(&v_value, "value"), &cell_load(&v_prime, "prime"))));
    }
} });
        if t270_code == 1 { break; }
    }
    cell_store(&v_odd_part, py_bin_op("-", &cell_load(&v_value, "value"), &v_int(1)));
    cell_store(&v_shifts, v_int(0));
    while py_truthy(&v_bool(py_eq(&py_bin_op("%", &cell_load(&v_odd_part, "odd_part"), &v_int(2)), &v_int(0)))) {
        let t272_code = py_run_loop_body({ let v_odd_part = v_odd_part.clone(); let v_shifts = v_shifts.clone(); move || {
    cell_store(&v_odd_part, py_aug_assign("//", &cell_load(&v_odd_part, "odd_part"), &v_int(2)));
    cell_store(&v_shifts, py_aug_assign("+", &cell_load(&v_shifts, "shifts"), &v_int(1)));
} });
        if t272_code == 1 { break; }
    }
    let t273_iter = py_iterate(&v_tuple(vec![v_int(2), v_int(325), v_int(9375), v_int(28178), v_int(450775), v_int(9780504), v_int(1795265022)]));
    loop {
        let Some(t275_item) = py_iter_next(&t273_iter) else { break; };
        cell_store(&v_base, t275_item);
        let t276_code = py_run_loop_body({ let v_base = v_base.clone(); let v_value = v_value.clone(); let v_result = v_result.clone(); let v_odd_part = v_odd_part.clone(); let v__ = v__.clone(); let v_shifts = v_shifts.clone(); move || {
    if py_truthy(&v_bool(py_eq(&py_bin_op("%", &cell_load(&v_base, "base"), &cell_load(&v_value, "value")), &v_int(0)))) {
        signal_continue();
    }
    cell_store(&v_result, py_call(&py_builtin("pow"), &vec![cell_load(&v_base, "base"), cell_load(&v_odd_part, "odd_part"), cell_load(&v_value, "value")], &Vec::new()));
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_int(1), py_bin_op("-", &cell_load(&v_value, "value"), &v_int(1))]), &cell_load(&v_result, "result")))) {
        signal_continue();
    }
    let t277_iter = py_iterate(&py_call(&py_builtin("range"), &vec![py_bin_op("-", &cell_load(&v_shifts, "shifts"), &v_int(1))], &Vec::new()));
    let mut t278_broke = false;
    loop {
        let Some(t279_item) = py_iter_next(&t277_iter) else { break; };
        cell_store(&v__, t279_item);
        let t280_code = py_run_loop_body({ let v_result = v_result.clone(); let v_value = v_value.clone(); move || {
    cell_store(&v_result, py_bin_op("%", &py_bin_op("*", &cell_load(&v_result, "result"), &cell_load(&v_result, "result")), &cell_load(&v_value, "value")));
    if py_truthy(&v_bool(py_eq(&cell_load(&v_result, "result"), &py_bin_op("-", &cell_load(&v_value, "value"), &v_int(1))))) {
        signal_break();
    }
} });
        if t280_code == 1 { t278_broke = true; break; }
    }
    if !t278_broke {
        signal_return(v_bool(false));
    }
} });
        if t276_code == 1 { break; }
    }
    signal_return(v_bool(true));
} })
})), ("_math_builtin", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t281_bound = py_bind("_math_builtin", &["name", "values", "line"], vec![], &[], vec![], args, kwargs);
let v_name = cell(t281_bound[0].clone());
let v_values = cell(t281_bound[1].clone());
let v_line = cell(t281_bound[2].clone());
let v_self = cell(self_value.clone());
let v_functions = cell(v_unbound());
let v_numbers = cell(v_unbound());
let v_result = cell(v_unbound());
py_run_func({ let v_functions = v_functions.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); let v_numbers = v_numbers.clone(); let v_result = v_result.clone(); let v_self = v_self.clone(); let v_values = v_values.clone(); move || {
    cell_store(&v_numbers, { let v_values = v_values.clone(); let v_self = v_self.clone(); let v_line = v_line.clone(); let v_name = v_name.clone(); {
    let v_value = cell(v_unbound());
    let mut items: Vec<Value> = Vec::new();
    let t282_iter = py_iterate(&cell_load(&v_values, "values"));
    loop {
        let Some(t283_item) = py_iter_next(&t282_iter) else { break; };
        cell_store(&v_value, t283_item);
        items.push(py_call(&py_attr(&cell_load(&v_self, "self"), "_finite_number"), &vec![cell_load(&v_value, "value"), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    }
    v_list(items)
} });
    if py_truthy(&py_and(&v_bool(py_contains(&v_tuple(vec![v_str("asin"), v_str("acos")]), &cell_load(&v_name, "name"))), { let v_numbers = v_numbers.clone(); move || v_bool(!py_truthy(&{
    let t284_cmp = py_unary("-", &v_int(1));
    let mut t285_cmp_result = true;
    let t286_cmp = if t285_cmp_result { py_subscript(&cell_load(&v_numbers, "numbers"), &v_int(0)) } else { v_none() };
    if t285_cmp_result && !py_compare_op("<=", &t284_cmp, &t286_cmp) { t285_cmp_result = false; }
    let t287_cmp = if t285_cmp_result { v_int(1) } else { v_none() };
    if t285_cmp_result && !py_compare_op("<=", &t286_cmp, &t287_cmp) { t285_cmp_result = false; }
    v_bool(t285_cmp_result)
})) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " に渡せるのは -1 から 1 までです"]))], &Vec::new()));
    }
    if py_truthy(&v_bool(py_contains(&v_tuple(vec![v_str("log"), v_str("log10"), v_str("log2")]), &cell_load(&v_name, "name")))) {
        if py_truthy(&v_bool(py_compare_op("<=", &py_subscript(&cell_load(&v_numbers, "numbers"), &v_int(0)), &v_int(0)))) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": ", &py_fstr_value(&cell_load(&v_name, "name"), 0, ""), " に渡せるのは正の数だけです"]))], &Vec::new()));
        }
        if py_truthy(&py_and(&v_bool(py_eq(&cell_load(&v_name, "name"), &v_str("log"))), { let v_numbers = v_numbers.clone(); move || py_and(&v_bool(py_eq(&py_call(&py_builtin("len"), &vec![cell_load(&v_numbers, "numbers")], &Vec::new()), &v_int(2))), { let v_numbers = v_numbers.clone(); move || py_or(&v_bool(py_compare_op("<=", &py_subscript(&cell_load(&v_numbers, "numbers"), &v_int(1)), &v_int(0))), { let v_numbers = v_numbers.clone(); move || v_bool(py_eq(&py_subscript(&cell_load(&v_numbers, "numbers"), &v_int(1)), &v_int(1))) }) }) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": log の底は 1 でない正の数で書いてください"]))], &Vec::new()));
        }
    }
    cell_store(&v_functions, py_dict_literal(vec![(Some(v_str("sin")), py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "sin")), (Some(v_str("cos")), py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "cos")), (Some(v_str("tan")), py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "tan")), (Some(v_str("asin")), py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "asin")), (Some(v_str("acos")), py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "acos")), (Some(v_str("atan")), py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "atan")), (Some(v_str("atan2")), py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "atan2")), (Some(v_str("hypot")), py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "hypot")), (Some(v_str("degrees")), py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "degrees")), (Some(v_str("radians")), py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "radians")), (Some(v_str("exp")), py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "exp")), (Some(v_str("log")), py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "log")), (Some(v_str("log10")), py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "log10")), (Some(v_str("log2")), py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "log2"))]));
    let t289_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_result = v_result.clone(); let v_functions = v_functions.clone(); let v_name = v_name.clone(); let v_numbers = v_numbers.clone(); move || {
    cell_store(&v_result, py_call(&py_subscript(&cell_load(&v_functions, "functions"), &cell_load(&v_name, "name")), &py_arg_list(vec![ArgPart::Star(cell_load(&v_numbers, "numbers"))]), &Vec::new()));
} }));
    match t289_result {
        Ok(()) => {}
        Err(t290_exc) => {
            let t290_exc = match t290_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t291_matched = false;
            if !t291_matched && py_exc_matches(&t290_exc, &v_tuple(vec![py_builtin("OverflowError"), py_builtin("ValueError")])) {
                t291_matched = true;
                py_current_exc_push(t290_exc.clone());
                let t292_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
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
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
    }
    signal_return(cell_load(&v_result, "result"));
} })
})), ("_finite_number", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t293_bound = py_bind("_finite_number", &["value", "line", "name"], vec![], &[], vec![], args, kwargs);
let v_value = cell(t293_bound[0].clone());
let v_line = cell(t293_bound[1].clone());
let v_name = cell(t293_bound[2].clone());
let v_self = cell(self_value.clone());
let v_number = cell(v_unbound());
let v_result = cell(v_unbound());
py_run_func({ let v_line = v_line.clone(); let v_name = v_name.clone(); let v_number = v_number.clone(); let v_result = v_result.clone(); let v_self = v_self.clone(); let v_value = v_value.clone(); move || {
    cell_store(&v_number, py_call(&py_attr(&cell_load(&v_self, "self"), "_require_number"), &vec![cell_load(&v_value, "value"), cell_load(&v_line, "line"), cell_load(&v_name, "name")], &Vec::new()));
    let t295_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_result = v_result.clone(); let v_number = v_number.clone(); move || {
    cell_store(&v_result, py_call(&py_builtin("float"), &vec![cell_load(&v_number, "number")], &Vec::new()));
} }));
    match t295_result {
        Ok(()) => {}
        Err(t296_exc) => {
            let t296_exc = match t296_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t297_matched = false;
            if !t297_matched && py_exc_matches(&t296_exc, &py_builtin("OverflowError")) {
                t297_matched = true;
                py_current_exc_push(t296_exc.clone());
                let t298_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 数値が大きすぎます"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                if let Err(payload) = t298_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t297_matched {
                py_raise_value(t296_exc);
            }
        }
    }
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 数値が大きすぎます"]))], &Vec::new()));
    }
    signal_return(cell_load(&v_result, "result"));
} })
})), ("_power", py_method("static", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t299_bound = py_bind("_power", &["base", "exponent", "line"], vec![], &[], vec![], args, kwargs);
let v_base = cell(t299_bound[0].clone());
let v_exponent = cell(t299_bound[1].clone());
let v_line = cell(t299_bound[2].clone());
let v_result = cell(v_unbound());
py_run_func({ let v_base = v_base.clone(); let v_exponent = v_exponent.clone(); let v_line = v_line.clone(); let v_result = v_result.clone(); move || {
    if py_truthy(&py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_base, "base"), py_builtin("int")], &Vec::new()), { let v_exponent = v_exponent.clone(); move || py_and(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_exponent, "exponent"), py_builtin("int")], &Vec::new()), { let v_exponent = v_exponent.clone(); move || v_bool(py_compare_op(">=", &cell_load(&v_exponent, "exponent"), &v_int(0))) }) })) {
        if py_truthy(&py_and(&v_bool(py_compare_op(">", &py_call(&py_builtin("abs"), &vec![cell_load(&v_base, "base")], &Vec::new()), &v_int(1))), { let v_exponent = v_exponent.clone(); let v_base = v_base.clone(); move || v_bool(py_compare_op(">", &py_bin_op("*", &cell_load(&v_exponent, "exponent"), &py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "log10"), &vec![py_call(&py_builtin("abs"), &vec![cell_load(&v_base, "base")], &Vec::new())], &Vec::new())), &v_int(10000))) })) {
            py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
        }
        signal_return(py_bin_op("**", &cell_load(&v_base, "base"), &cell_load(&v_exponent, "exponent")));
    }
    if py_truthy(&py_and(&v_bool(py_eq(&cell_load(&v_base, "base"), &v_int(0))), { let v_exponent = v_exponent.clone(); move || v_bool(py_compare_op("<", &cell_load(&v_exponent, "exponent"), &v_int(0))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 0 を負の数で累乗することはできません"]))], &Vec::new()));
    }
    if py_truthy(&py_and(&v_bool(py_compare_op("<", &cell_load(&v_base, "base"), &v_int(0))), { let v_exponent = v_exponent.clone(); move || v_bool(!py_truthy(&py_or(&py_call(&py_builtin("isinstance"), &vec![cell_load(&v_exponent, "exponent"), py_builtin("int")], &Vec::new()), { let v_exponent = v_exponent.clone(); move || py_call(&py_attr(&cell_load(&v_exponent, "exponent"), "is_integer"), &Vec::new(), &Vec::new()) }))) })) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 負の数を小数で累乗することはできません"]))], &Vec::new()));
    }
    let t301_result = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_result = v_result.clone(); let v_base = v_base.clone(); let v_exponent = v_exponent.clone(); move || {
    cell_store(&v_result, py_bin_op("**", &py_call(&py_builtin("float"), &vec![cell_load(&v_base, "base")], &Vec::new()), &py_call(&py_builtin("float"), &vec![cell_load(&v_exponent, "exponent")], &Vec::new())));
} }));
    match t301_result {
        Ok(()) => {}
        Err(t302_exc) => {
            let t302_exc = match t302_exc.downcast::<Value>() {
                Ok(boxed) => *boxed,
                Err(payload) => std::panic::resume_unwind(payload),
            };
            let mut t303_matched = false;
            if !t303_matched && py_exc_matches(&t302_exc, &py_builtin("OverflowError")) {
                t303_matched = true;
                py_current_exc_push(t302_exc.clone());
                let t304_hresult = std::panic::catch_unwind(std::panic::AssertUnwindSafe({ let v_line = v_line.clone(); move || {
    py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
} }));
                py_current_exc_pop();
                if let Err(payload) = t304_hresult {
                    std::panic::resume_unwind(payload);
                }
            }
            if !t303_matched {
                py_raise_value(t302_exc);
            }
        }
    }
    if py_truthy(&v_bool(!py_truthy(&py_call(&py_attr(&py_load_global(&g_get("_evaluator_numeric_expansion.math"), "math"), "isfinite"), &vec![cell_load(&v_result, "result")], &Vec::new())))) {
        py_raise_obj(&py_call(&py_load_global(&g_get("_evaluator_numeric_expansion.AslRuntimeError"), "AslRuntimeError"), &vec![v_string(py_fstr(&["line ", &py_fstr_value(&cell_load(&v_line, "line"), 0, ""), ": 計算結果が大きすぎます"]))], &Vec::new()));
    }
    signal_return(cell_load(&v_result, "result"));
} })
})), ("_random_below", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t305_bound = py_bind("_random_below", &["count"], vec![], &[], vec![], args, kwargs);
let v_count = cell(t305_bound[0].clone());
let v_self = cell(self_value.clone());
let v__ = cell(v_unbound());
let v_bits = cell(v_unbound());
let v_limit = cell(v_unbound());
let v_value = cell(v_unbound());
py_run_func({ let v__ = v__.clone(); let v_bits = v_bits.clone(); let v_count = v_count.clone(); let v_limit = v_limit.clone(); let v_self = v_self.clone(); let v_value = v_value.clone(); move || {
    if py_truthy(&v_bool(py_eq(&cell_load(&v_count, "count"), &v_int(1)))) {
        let _ = py_call(&py_attr(&cell_load(&v_self, "self"), "_next_random"), &Vec::new(), &Vec::new());
        signal_return(v_int(0));
    }
    if py_truthy(&v_bool(py_compare_op(">", &cell_load(&v_count, "count"), &py_bin_op("<<", &v_int(1), &v_int(64))))) {
        cell_store(&v_bits, py_call(&py_attr(&cell_load(&v_count, "count"), "bit_length"), &Vec::new(), &Vec::new()));
        while py_truthy(&v_bool(true)) {
            let t307_code = py_run_loop_body({ let v_value = v_value.clone(); let v__ = v__.clone(); let v_bits = v_bits.clone(); let v_self = v_self.clone(); let v_count = v_count.clone(); move || {
    cell_store(&v_value, v_int(0));
    let t308_iter = py_iterate(&py_call(&py_builtin("range"), &vec![py_bin_op("//", &py_bin_op("+", &cell_load(&v_bits, "bits"), &v_int(63)), &v_int(64))], &Vec::new()));
    loop {
        let Some(t310_item) = py_iter_next(&t308_iter) else { break; };
        cell_store(&v__, t310_item);
        let t311_code = py_run_loop_body({ let v_value = v_value.clone(); let v_self = v_self.clone(); move || {
    cell_store(&v_value, py_bin_op("|", &py_bin_op("<<", &cell_load(&v_value, "value"), &v_int(64)), &py_call(&py_attr(&cell_load(&v_self, "self"), "_next_random"), &Vec::new(), &Vec::new())));
} });
        if t311_code == 1 { break; }
    }
    cell_store(&v_value, py_aug_assign(">>", &cell_load(&v_value, "value"), &py_bin_op("-", &py_bin_op("*", &py_bin_op("//", &py_bin_op("+", &cell_load(&v_bits, "bits"), &v_int(63)), &v_int(64)), &v_int(64)), &cell_load(&v_bits, "bits"))));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &cell_load(&v_count, "count")))) {
        signal_return(cell_load(&v_value, "value"));
    }
} });
            if t307_code == 1 { break; }
        }
    }
    cell_store(&v_limit, py_bin_op("-", &py_bin_op("<<", &v_int(1), &v_int(64)), &py_bin_op("%", &py_bin_op("<<", &v_int(1), &v_int(64)), &cell_load(&v_count, "count"))));
    while py_truthy(&v_bool(true)) {
        let t313_code = py_run_loop_body({ let v_value = v_value.clone(); let v_self = v_self.clone(); let v_limit = v_limit.clone(); let v_count = v_count.clone(); move || {
    cell_store(&v_value, py_call(&py_attr(&cell_load(&v_self, "self"), "_next_random"), &Vec::new(), &Vec::new()));
    if py_truthy(&v_bool(py_compare_op("<", &cell_load(&v_value, "value"), &cell_load(&v_limit, "limit")))) {
        signal_return(py_bin_op("%", &cell_load(&v_value, "value"), &cell_load(&v_count, "count")));
    }
} });
        if t313_code == 1 { break; }
    }
} })
})), ("_next_random", py_method("instance", move |self_value: Value, args: &[Value], kwargs: &Kwargs| -> Value {
let t314_bound = py_bind("_next_random", &[], vec![], &[], vec![], args, kwargs);
let v_self = cell(self_value.clone());
let v_value = cell(v_unbound());
py_run_func({ let v_self = v_self.clone(); let v_value = v_value.clone(); move || {
    py_set_attr(&cell_load(&v_self, "self"), "_random_state", py_bin_op("&", &py_bin_op("+", &py_attr(&cell_load(&v_self, "self"), "_random_state"), &v_int_str("11400714819323198485")), &py_load_global(&g_get("_evaluator_numeric_expansion._MASK64"), "_MASK64")));
    cell_store(&v_value, py_attr(&cell_load(&v_self, "self"), "_random_state"));
    cell_store(&v_value, py_bin_op("&", &py_bin_op("*", &py_bin_op("^", &cell_load(&v_value, "value"), &py_bin_op(">>", &cell_load(&v_value, "value"), &v_int(30))), &v_int_str("13787848793156543929")), &py_load_global(&g_get("_evaluator_numeric_expansion._MASK64"), "_MASK64")));
    cell_store(&v_value, py_bin_op("&", &py_bin_op("*", &py_bin_op("^", &cell_load(&v_value, "value"), &py_bin_op(">>", &cell_load(&v_value, "value"), &v_int(27))), &v_int_str("10723151780598845931")), &py_load_global(&g_get("_evaluator_numeric_expansion._MASK64"), "_MASK64")));
    signal_return(py_bin_op("^", &cell_load(&v_value, "value"), &py_bin_op(">>", &cell_load(&v_value, "value"), &v_int(31))));
} })
}))], t1_class_vars.clone());
    g_set("_evaluator_numeric_expansion._NumericExpansionMixin", t315_class);
}
